<script lang="ts" setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import { useToast } from '@/composables/useToast'

export interface VideoProbeInfo {
  path: string
  fileName: string
  sizeBytes: number
  formatName: string | null
  durationSecs: number | null
  width: number | null
  height: number | null
  videoCodec: string | null
  audioCodec: string | null
  fps: number | null
  bitrateKbps: number | null
  probeSource: 'ffprobe' | 'ffmpeg' | 'none'
}

export interface PlaybackSession {
  mediaId: string
  path: string
  fileName: string
  mode: 'direct' | 'remux' | 'transcode'
  engine: 'native' | 'server'
  reason: string
  streamUrl: string
  transcodeUrl: string
  ffmpegReady: boolean
  mimeType: string
  probe: VideoProbeInfo
}

const props = withDefaults(
  defineProps<{
    filePath: string | null
    autoplay?: boolean
    compact?: boolean
    active?: boolean
    showOpenExternal?: boolean
    showRevealDir?: boolean
    showOpenStandalone?: boolean
  }>(),
  {
    autoplay: true,
    compact: false,
    active: true,
    showOpenExternal: true,
    showRevealDir: true,
    showOpenStandalone: false,
  },
)

const emit = defineEmits<{
  (e: 'ended'): void
  (e: 'session-ready', session: PlaybackSession): void
  (e: 'error', message: string): void
  (e: 'open-standalone', path: string): void
}>()

const router = useRouter()
const toast = useToast()

const rootRef = ref<HTMLDivElement | null>(null)
const videoRef = ref<HTMLVideoElement | null>(null)
const progressTrackRef = ref<HTMLDivElement | null>(null)

const session = ref<PlaybackSession | null>(null)
const currentMode = ref<'direct' | 'remux' | 'transcode'>('direct')
const loading = ref(false)
const buffering = ref(false)
const playing = ref(false)
const errorMessage = ref('')
const needFfmpeg = ref(false)

const seekOffset = ref(0)
const rawCurrentTime = ref(0)
const rawDuration = ref(0)
const bufferedEnd = ref(0)
const volume = ref(1)
const muted = ref(false)
const playbackRate = ref(1)
const isFullscreen = ref(false)
const controlsVisible = ref(true)

const hoverRatio = ref<number | null>(null)
const isScrubbing = ref(false)

const rates = [0.5, 0.75, 1, 1.25, 1.5, 2]

let activeAbort: AbortController | null = null
let activeObjectUrl: string | null = null
let activeMediaSource: MediaSource | null = null
let hideTimer: ReturnType<typeof setTimeout> | null = null
let streamEpoch = 0

const isAudioOnly = computed(() => {
  const s = session.value
  if (!s) return false
  return s.probe.videoCodec === null
})

const totalDuration = computed(() => {
  const probed = session.value?.probe.durationSecs
  if (probed && Number.isFinite(probed) && probed > 0) return probed
  if (Number.isFinite(rawDuration.value) && rawDuration.value > 0) {
    return seekOffset.value + rawDuration.value
  }
  return 0
})

const displayTime = computed(() => {
  const t = seekOffset.value + rawCurrentTime.value
  if (!Number.isFinite(t) || t < 0) return 0
  return totalDuration.value > 0 ? Math.min(t, totalDuration.value) : t
})

const playedPercent = computed(() => {
  if (totalDuration.value <= 0) return 0
  return Math.min(100, Math.max(0, (displayTime.value / totalDuration.value) * 100))
})

const bufferedPercent = computed(() => {
  if (totalDuration.value <= 0) return 0
  const b = seekOffset.value + bufferedEnd.value
  return Math.min(100, Math.max(0, (b / totalDuration.value) * 100))
})

const hoverTimeText = computed(() => {
  if (hoverRatio.value === null || totalDuration.value <= 0) return ''
  return formatTime(hoverRatio.value * totalDuration.value)
})

const modeBadge = computed(() => {
  switch (currentMode.value) {
    case 'direct':
      return { label: '直放', cls: 'direct' }
    case 'remux':
      return { label: '无损转流', cls: 'remux' }
    default:
      return { label: '实时转码', cls: 'transcode' }
  }
})

const techSummary = computed(() => {
  const p = session.value?.probe
  if (!p) return ''
  const parts: string[] = []
  if (p.width && p.height) parts.push(`${p.width}×${p.height}`)
  if (p.videoCodec) parts.push(p.videoCodec.toUpperCase())
  if (p.audioCodec) parts.push(p.audioCodec.toUpperCase())
  if (p.fps) parts.push(`${p.fps}fps`)
  return parts.join(' · ')
})

function formatTime(secs: number): string {
  if (!Number.isFinite(secs) || secs < 0) return '00:00'
  const s = Math.floor(secs)
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const rem = s % 60
  if (h > 0) {
    return `${h}:${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`
  }
  return `${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`
}

function scheduleHideControls() {
  if (hideTimer) clearTimeout(hideTimer)
  controlsVisible.value = true
  if (!playing.value || isAudioOnly.value || errorMessage.value) return
  hideTimer = setTimeout(() => {
    if (playing.value && !isScrubbing.value) {
      controlsVisible.value = false
    }
  }, 2400)
}

function abortActiveStreamOnly() {
  streamEpoch++
  if (activeAbort) {
    activeAbort.abort()
    activeAbort = null
  }
  if (activeMediaSource && activeMediaSource.readyState === 'open') {
    try {
      activeMediaSource.endOfStream()
    } catch {
      // ignore
    }
  }
  activeMediaSource = null
  if (activeObjectUrl) {
    URL.revokeObjectURL(activeObjectUrl)
    activeObjectUrl = null
  }
}

async function releaseCurrentSession() {
  abortActiveStreamOnly()
  const v = videoRef.value
  if (v) {
    v.pause()
    v.removeAttribute('src')
    v.load()
  }
  const prev = session.value
  session.value = null
  playing.value = false
  rawCurrentTime.value = 0
  rawDuration.value = 0
  bufferedEnd.value = 0
  seekOffset.value = 0
  if (prev?.mediaId) {
    try {
      await invoke('release_video_playback', { mediaId: prev.mediaId })
    } catch {
      // ignore
    }
  }
}

function selectMseMimeType(hasVideo: boolean): string | null {
  if (typeof MediaSource === 'undefined') return null
  const candidates = hasVideo
    ? [
        'video/mp4; codecs="avc1.64001f, mp4a.40.2"',
        'video/mp4; codecs="avc1.4d401f, mp4a.40.2"',
        'video/mp4; codecs="avc1.42E01E, mp4a.40.2"',
        'video/mp4; codecs="avc1.64001f"',
        'video/mp4; codecs="avc1.42E01E"',
      ]
    : ['audio/mp4; codecs="mp4a.40.2"', 'video/mp4; codecs="mp4a.40.2"']
  for (const mime of candidates) {
    if (MediaSource.isTypeSupported(mime)) {
      return mime
    }
  }
  return null
}

function buildStreamUrlWithStart(baseUrl: string, mode: 'remux' | 'transcode', startSecs: number): string {
  const url = new URL(baseUrl)
  url.searchParams.set('mode', mode)
  if (startSecs > 0.05) {
    url.searchParams.set('start', startSecs.toFixed(3))
  } else {
    url.searchParams.delete('start')
  }
  return url.toString()
}

function appendBufferAsync(sb: SourceBuffer, chunk: Uint8Array): Promise<void> {
  return new Promise((resolve, reject) => {
    const onEnd = () => {
      cleanup()
      resolve()
    }
    const onErr = () => {
      cleanup()
      reject(new Error('SourceBuffer 写入失败'))
    }
    const cleanup = () => {
      sb.removeEventListener('updateend', onEnd)
      sb.removeEventListener('error', onErr)
    }
    sb.addEventListener('updateend', onEnd)
    sb.addEventListener('error', onErr)
    try {
      sb.appendBuffer(chunk as BufferSource)
    } catch (e) {
      cleanup()
      reject(e)
    }
  })
}

function removeBufferRangeAsync(sb: SourceBuffer, start: number, end: number): Promise<void> {
  return new Promise((resolve) => {
    const onEnd = () => {
      sb.removeEventListener('updateend', onEnd)
      resolve()
    }
    sb.addEventListener('updateend', onEnd)
    try {
      sb.remove(start, end)
    } catch {
      sb.removeEventListener('updateend', onEnd)
      resolve()
    }
  })
}

async function startMseStream(s: PlaybackSession, mode: 'remux' | 'transcode', startSecs: number) {
  abortActiveStreamOnly()
  const myEpoch = streamEpoch
  const v = videoRef.value
  if (!v) return

  const hasVideo = s.probe.videoCodec !== null
  const mime = selectMseMimeType(hasVideo)
  const targetUrl = buildStreamUrlWithStart(
    mode === 'remux' ? s.streamUrl : s.transcodeUrl,
    mode,
    startSecs,
  )

  seekOffset.value = startSecs
  rawCurrentTime.value = 0
  bufferedEnd.value = 0
  loading.value = true
  errorMessage.value = ''

  if (!mime || typeof MediaSource === 'undefined') {
    // 极少数不支持 MSE 的环境回退直连 URL
    v.src = targetUrl
    v.playbackRate = playbackRate.value
    v.volume = volume.value
    v.muted = muted.value
    if (props.autoplay) {
      v.play().catch(() => {})
    }
    return
  }

  const ms = new MediaSource()
  activeMediaSource = ms
  const objUrl = URL.createObjectURL(ms)
  activeObjectUrl = objUrl
  const abortCtrl = new AbortController()
  activeAbort = abortCtrl

  v.src = objUrl
  v.playbackRate = playbackRate.value
  v.volume = volume.value
  v.muted = muted.value

  ms.addEventListener(
    'sourceopen',
    async () => {
      if (myEpoch !== streamEpoch || abortCtrl.signal.aborted) return
      let sb: SourceBuffer
      try {
        sb = ms.addSourceBuffer(mime)
      } catch (e) {
        if (myEpoch === streamEpoch) {
          handlePlaybackFailure(`媒体容器初始化失败: ${e instanceof Error ? e.message : String(e)}`)
        }
        return
      }

      if (props.autoplay) {
        v.play().catch(() => {})
      }

      try {
        const resp = await fetch(targetUrl, { signal: abortCtrl.signal })
        if (!resp.ok || !resp.body) {
          throw new Error(`流服务返回 HTTP ${resp.status}`)
        }
        const reader = resp.body.getReader()
        let firstChunk = true

        while (true) {
          if (myEpoch !== streamEpoch || abortCtrl.signal.aborted) break

          // 25s 前瞻背压：避免浏览器无上限缓存导致内存暴涨
          while (
            myEpoch === streamEpoch &&
            !abortCtrl.signal.aborted &&
            sb.buffered.length > 0 &&
            sb.buffered.end(sb.buffered.length - 1) - v.currentTime > 25
          ) {
            await new Promise((r) => setTimeout(r, 200))
          }

          if (myEpoch !== streamEpoch || abortCtrl.signal.aborted) break

          // 15s 滑窗清理已播放旧缓冲
          if (!sb.updating && sb.buffered.length > 0 && v.currentTime > 20) {
            const bufStart = sb.buffered.start(0)
            const pruneTo = v.currentTime - 15
            if (pruneTo - bufStart > 5) {
              await removeBufferRangeAsync(sb, bufStart, pruneTo)
            }
          }

          const { value, done } = await reader.read()
          if (done) break
          if (!value || value.byteLength === 0) continue

          if (firstChunk) {
            firstChunk = false
            loading.value = false
          }

          if (ms.readyState !== 'open') break
          await appendBufferAsync(sb, value)

          if (sb.buffered.length > 0) {
            bufferedEnd.value = sb.buffered.end(sb.buffered.length - 1)
          }
        }

        if (myEpoch === streamEpoch && !abortCtrl.signal.aborted && ms.readyState === 'open' && !sb.updating) {
          try {
            ms.endOfStream()
          } catch {
            // ignore
          }
        }
      } catch (e) {
        if (abortCtrl.signal.aborted || myEpoch !== streamEpoch) return
        handlePlaybackFailure(e instanceof Error ? e.message : String(e))
      } finally {
        if (myEpoch === streamEpoch) {
          loading.value = false
        }
      }
    },
    { once: true },
  )
}

async function loadMedia(path: string | null) {
  await releaseCurrentSession()
  errorMessage.value = ''
  needFfmpeg.value = false

  if (!path) return

  loading.value = true
  try {
    const res = await invoke<PlaybackSession>('prepare_video_playback', {
      path,
      forceTranscode: false,
    })
    session.value = res
    currentMode.value = res.mode
    emit('session-ready', res)

    if (res.mode === 'direct') {
      const v = videoRef.value
      if (!v) return
      seekOffset.value = 0
      v.src = res.streamUrl
      v.playbackRate = playbackRate.value
      v.volume = volume.value
      v.muted = muted.value
      if (props.autoplay) {
        v.play().catch(() => {})
      }
    } else {
      if (!res.ffmpegReady) {
        loading.value = false
        needFfmpeg.value = true
        errorMessage.value = '当前视频格式需要 FFmpeg 实时转流，尚未检测到可用 FFmpeg。'
        return
      }
      await startMseStream(res, res.mode, 0)
    }
  } catch (e) {
    loading.value = false
    const msg = e instanceof Error ? e.message : String(e)
    errorMessage.value = msg
    emit('error', msg)
  }
}

function handlePlaybackFailure(msg: string) {
  const s = session.value
  if (s && s.ffmpegReady && currentMode.value !== 'transcode') {
    const resumeAt = displayTime.value
    const prevMode = currentMode.value
    currentMode.value = 'transcode'
    toast.info(prevMode === 'direct' ? '原生解码受限，已自动切换为 FFmpeg 实时转流' : '无损换封装受限，已自动降级为实时转码')
    void startMseStream(s, 'transcode', resumeAt)
    return
  }
  loading.value = false
  buffering.value = false
  playing.value = false
  errorMessage.value = msg
  emit('error', msg)
}

function onVideoError() {
  if (!session.value) return
  handlePlaybackFailure('浏览器无法解码当前视频流，可尝试使用系统播放器打开。')
}

function onLoadedMetadata() {
  loading.value = false
  const v = videoRef.value
  if (v && Number.isFinite(v.duration)) {
    rawDuration.value = v.duration
  }
}

function onTimeUpdate() {
  const v = videoRef.value
  if (!v) return
  rawCurrentTime.value = v.currentTime
  if (v.buffered.length > 0) {
    bufferedEnd.value = v.buffered.end(v.buffered.length - 1)
  }
}

function onVideoEnded() {
  playing.value = false
  controlsVisible.value = true
  emit('ended')
}

function togglePlay() {
  const v = videoRef.value
  if (!v || !session.value || errorMessage.value) return
  if (v.paused) {
    v.play().catch(() => {})
  } else {
    v.pause()
  }
  scheduleHideControls()
}

function seekTo(targetSecs: number) {
  const s = session.value
  const v = videoRef.value
  if (!s || !v) return

  const clamped = totalDuration.value > 0
    ? Math.max(0, Math.min(targetSecs, totalDuration.value - 0.1))
    : Math.max(0, targetSecs)

  if (currentMode.value === 'direct') {
    v.currentTime = clamped
    rawCurrentTime.value = clamped
  } else if (s.ffmpegReady) {
    void startMseStream(s, currentMode.value, clamped)
  }
  scheduleHideControls()
}

function seekRelative(delta: number) {
  seekTo(displayTime.value + delta)
}

function setRate(rate: number) {
  playbackRate.value = rate
  if (videoRef.value) {
    videoRef.value.playbackRate = rate
  }
}

function toggleMute() {
  muted.value = !muted.value
  if (videoRef.value) {
    videoRef.value.muted = muted.value
  }
}

function onVolumeChange(e: Event) {
  const val = Number((e.target as HTMLInputElement).value)
  volume.value = val
  muted.value = val === 0
  if (videoRef.value) {
    videoRef.value.volume = val
    videoRef.value.muted = muted.value
  }
}

async function toggleFullscreen() {
  const el = rootRef.value
  if (!el) return
  try {
    if (document.fullscreenElement) {
      await document.exitFullscreen()
    } else {
      await el.requestFullscreen()
    }
  } catch {
    // ignore
  }
}

function ratioFromPointer(e: MouseEvent): number {
  const track = progressTrackRef.value
  if (!track) return 0
  const rect = track.getBoundingClientRect()
  if (rect.width <= 0) return 0
  return Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width))
}

function onProgressMouseMove(e: MouseEvent) {
  hoverRatio.value = ratioFromPointer(e)
}

function onProgressMouseDown(e: MouseEvent) {
  if (totalDuration.value <= 0) return
  isScrubbing.value = true
  const ratio = ratioFromPointer(e)
  const onMove = (ev: MouseEvent) => {
    hoverRatio.value = ratioFromPointer(ev)
  }
  const onUp = (ev: MouseEvent) => {
    window.removeEventListener('mousemove', onMove)
    window.removeEventListener('mouseup', onUp)
    isScrubbing.value = false
    seekTo(ratioFromPointer(ev) * totalDuration.value)
  }
  window.addEventListener('mousemove', onMove)
  window.addEventListener('mouseup', onUp)
  hoverRatio.value = ratio
}

async function openExternalPlayer() {
  if (!props.filePath) return
  try {
    await invoke('open_video_file', { path: props.filePath })
  } catch (e) {
    toast.error(e instanceof Error ? e.message : String(e))
  }
}

async function revealInFolder() {
  if (!props.filePath) return
  try {
    await invoke('reveal_video_file', { path: props.filePath })
  } catch (e) {
    toast.error(e instanceof Error ? e.message : String(e))
  }
}

function goConfigureFfmpeg() {
  void router.push('/video-converter')
}

function onFullscreenChange() {
  isFullscreen.value = document.fullscreenElement === rootRef.value
}

function onKeydown(e: KeyboardEvent) {
  if (!props.active || !session.value) return
  const target = e.target as HTMLElement | null
  const tag = target?.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return

  if (e.code === 'Space') {
    e.preventDefault()
    togglePlay()
  } else if (e.key === 'ArrowLeft') {
    e.preventDefault()
    seekRelative(-5)
  } else if (e.key === 'ArrowRight') {
    e.preventDefault()
    seekRelative(5)
  } else if (e.key === 'ArrowUp') {
    e.preventDefault()
    const next = Math.min(1, Math.round((volume.value + 0.1) * 10) / 10)
    volume.value = next
    muted.value = false
    if (videoRef.value) {
      videoRef.value.volume = next
      videoRef.value.muted = false
    }
  } else if (e.key === 'ArrowDown') {
    e.preventDefault()
    const next = Math.max(0, Math.round((volume.value - 0.1) * 10) / 10)
    volume.value = next
    muted.value = next === 0
    if (videoRef.value) {
      videoRef.value.volume = next
      videoRef.value.muted = muted.value
    }
  } else if (e.key.toLowerCase() === 'm') {
    e.preventDefault()
    toggleMute()
  } else if (e.key.toLowerCase() === 'f') {
    e.preventDefault()
    void toggleFullscreen()
  }
}

watch(
  () => props.filePath,
  (nextPath) => {
    void loadMedia(nextPath)
  },
  { immediate: true },
)

onMounted(() => {
  document.addEventListener('fullscreenchange', onFullscreenChange)
  window.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  document.removeEventListener('fullscreenchange', onFullscreenChange)
  window.removeEventListener('keydown', onKeydown)
  if (hideTimer) clearTimeout(hideTimer)
  void releaseCurrentSession()
})
</script>

<template>
  <div
    ref="rootRef"
    class="player-surface"
    :class="{ compact, 'controls-hidden': !controlsVisible && playing && !isAudioOnly }"
    @mousemove="scheduleHideControls"
    @mouseleave="playing && !isAudioOnly && (controlsVisible = false)"
  >
    <video
      ref="videoRef"
      class="video-el"
      :class="{ hidden: isAudioOnly }"
      playsinline
      @click="togglePlay"
      @dblclick="toggleFullscreen"
      @loadedmetadata="onLoadedMetadata"
      @timeupdate="onTimeUpdate"
      @play="playing = true; scheduleHideControls()"
      @pause="playing = false; controlsVisible = true"
      @waiting="buffering = true"
      @playing="buffering = false; loading = false"
      @ended="onVideoEnded"
      @error="onVideoError"
    ></video>

    <!-- 纯音频视觉卡片 -->
    <div v-if="isAudioOnly && !errorMessage" class="audio-card" @click="togglePlay">
      <div class="audio-disc" :class="{ spinning: playing }">
        <i class="fas fa-music"></i>
      </div>
      <div class="audio-title">{{ session?.fileName }}</div>
      <div class="audio-sub">{{ session?.probe.audioCodec?.toUpperCase() || 'AUDIO' }} · {{ formatTime(totalDuration) }}</div>
    </div>

    <!-- 缓冲/加载态 -->
    <div v-if="(loading || buffering) && !errorMessage" class="center-spinner">
      <div class="spinner-ring"></div>
      <span v-if="loading">{{ currentMode === 'direct' ? '正在加载…' : '正在启动 FFmpeg 流…' }}</span>
    </div>

    <!-- 错误 / 缺少 FFmpeg 提示 -->
    <div v-if="errorMessage" class="error-overlay">
      <i class="fas fa-circle-exclamation error-icon"></i>
      <p class="error-msg">{{ errorMessage }}</p>
      <div class="error-actions">
        <button v-if="needFfmpeg" type="button" class="surface-btn primary" @click="goConfigureFfmpeg">
          去集成 FFmpeg
        </button>
        <button v-if="showOpenExternal" type="button" class="surface-btn" @click="openExternalPlayer">
          使用系统播放器打开
        </button>
      </div>
    </div>

    <!-- 顶部悬浮信息条 -->
    <div v-if="session" class="top-hud" :class="{ visible: controlsVisible || !playing || isAudioOnly }">
      <div class="top-hud-left">
        <span class="hud-filename" :title="session.path">{{ session.fileName }}</span>
        <span class="mode-badge" :class="modeBadge.cls" :title="session.reason">{{ modeBadge.label }}</span>
        <span v-if="techSummary" class="hud-tech">{{ techSummary }}</span>
      </div>

      <div class="top-hud-right">
        <button v-if="showRevealDir" type="button" class="hud-btn" title="在文件夹中显示" @click="revealInFolder">
          <i class="fas fa-folder-open"></i>
          <span>目录</span>
        </button>
        <button v-if="showOpenExternal" type="button" class="hud-btn" title="使用系统播放器打开" @click="openExternalPlayer">
          <i class="fas fa-up-right-from-square"></i>
          <span>系统打开</span>
        </button>
        <button
          v-if="showOpenStandalone && filePath"
          type="button"
          class="hud-btn"
          title="在独立视频播放器中打开"
          @click="emit('open-standalone', filePath)"
        >
          <i class="fas fa-expand-arrows-alt"></i>
          <span>独立播放器</span>
        </button>
      </div>
    </div>

    <!-- 底部悬浮控制条 -->
    <div v-if="session && !errorMessage" class="bottom-hud" :class="{ visible: controlsVisible || !playing || isAudioOnly }">
      <!-- 进度条 -->
      <div
        ref="progressTrackRef"
        class="progress-wrap"
        @mousemove="onProgressMouseMove"
        @mouseleave="hoverRatio = null"
        @mousedown="onProgressMouseDown"
      >
        <div v-if="hoverRatio !== null && totalDuration > 0" class="hover-tooltip" :style="{ left: `${hoverRatio * 100}%` }">
          {{ hoverTimeText }}
        </div>
        <div class="progress-rail">
          <div class="progress-buf" :style="{ width: `${bufferedPercent}%` }"></div>
          <div class="progress-played" :style="{ width: `${playedPercent}%` }"></div>
          <div class="progress-thumb" :style="{ left: `${playedPercent}%` }"></div>
        </div>
      </div>

      <div class="controls-row">
        <div class="controls-left">
          <button type="button" class="ctrl-btn main" :title="playing ? '暂停 (Space)' : '播放 (Space)'" @click="togglePlay">
            <i class="fas" :class="playing ? 'fa-pause' : 'fa-play'"></i>
          </button>
          <button type="button" class="ctrl-btn" title="快退 5 秒 (←)" @click="seekRelative(-5)">
            <i class="fas fa-rotate-left"></i>
          </button>
          <button type="button" class="ctrl-btn" title="快进 5 秒 (→)" @click="seekRelative(5)">
            <i class="fas fa-rotate-right"></i>
          </button>
          <span class="time-text">
            {{ formatTime(displayTime) }} / {{ totalDuration > 0 ? formatTime(totalDuration) : '--:--' }}
          </span>
        </div>

        <div class="controls-right">
          <div class="vol-group">
            <button type="button" class="ctrl-btn" title="静音 (M)" @click="toggleMute">
              <i class="fas" :class="muted || volume === 0 ? 'fa-volume-xmark' : volume < 0.5 ? 'fa-volume-low' : 'fa-volume-high'"></i>
            </button>
            <input
              type="range"
              min="0"
              max="1"
              step="0.05"
              :value="muted ? 0 : volume"
              class="vol-slider"
              aria-label="音量"
              @input="onVolumeChange"
            />
          </div>

          <select
            :value="playbackRate"
            class="rate-select"
            aria-label="播放倍速"
            @change="setRate(Number(($event.target as HTMLSelectElement).value))"
          >
            <option v-for="r in rates" :key="r" :value="r">{{ r }}x</option>
          </select>

          <button v-if="!isAudioOnly" type="button" class="ctrl-btn" title="全屏 (F)" @click="toggleFullscreen">
            <i class="fas" :class="isFullscreen ? 'fa-compress' : 'fa-expand'"></i>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.player-surface {
  position: relative;
  width: 100%;
  height: 100%;
  min-height: 260px;
  background: #0b0d12;
  color: #f1f5f9;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  user-select: none;
}

.player-surface.compact {
  border-radius: 10px;
}

.player-surface.controls-hidden {
  cursor: none;
}

.video-el {
  width: 100%;
  height: 100%;
  object-fit: contain;
  display: block;
}

.video-el.hidden {
  display: none;
}

.audio-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  cursor: pointer;
}

.audio-disc {
  width: 84px;
  height: 84px;
  border-radius: 50%;
  background: linear-gradient(135deg, rgba(67, 97, 238, 0.35), rgba(247, 37, 133, 0.35));
  border: 1px solid rgba(255, 255, 255, 0.16);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 30px;
  color: #ffffff;
}

.audio-disc.spinning {
  animation: disc-spin 8s linear infinite;
}

@keyframes disc-spin {
  to {
    transform: rotate(360deg);
  }
}

.audio-title {
  font-size: 15px;
  font-weight: 600;
  max-width: 80%;
  text-align: center;
}

.audio-sub {
  font-size: 12px;
  color: #94a3b8;
}

.center-spinner {
  position: absolute;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  font-size: 12.5px;
  color: #e2e8f0;
  pointer-events: none;
}

.spinner-ring {
  width: 34px;
  height: 34px;
  border: 3px solid rgba(255, 255, 255, 0.18);
  border-top-color: var(--primary, #4361ee);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

.error-overlay {
  position: absolute;
  inset: 0;
  background: rgba(11, 13, 18, 0.9);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  padding: 24px;
  text-align: center;
}

.error-icon {
  font-size: 32px;
  color: #f87171;
}

.error-msg {
  margin: 0;
  max-width: 460px;
  font-size: 13.5px;
  color: #e2e8f0;
  line-height: 1.5;
}

.error-actions {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
}

.surface-btn {
  height: 32px;
  padding: 0 14px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.2);
  background: rgba(255, 255, 255, 0.08);
  color: #ffffff;
  font-size: 12.5px;
  cursor: pointer;
}

.surface-btn.primary {
  background: var(--primary, #4361ee);
  border-color: transparent;
}

/* 顶部悬浮栏 */
.top-hud {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  padding: 12px 14px 22px;
  background: linear-gradient(180deg, rgba(0, 0, 0, 0.72), transparent);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.18s ease;
}

.top-hud.visible {
  opacity: 1;
  pointer-events: auto;
}

.top-hud-left {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.hud-filename {
  font-size: 13px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mode-badge {
  flex: none;
  font-size: 10.5px;
  font-weight: 600;
  padding: 2px 7px;
  border-radius: 999px;
}

.mode-badge.direct {
  background: rgba(34, 197, 94, 0.22);
  color: #4ade80;
}

.mode-badge.remux {
  background: rgba(56, 189, 248, 0.22);
  color: #38bdf8;
}

.mode-badge.transcode {
  background: rgba(251, 191, 36, 0.22);
  color: #fbbf24;
}

.hud-tech {
  flex: none;
  font-size: 11px;
  color: #cbd5e1;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}

.top-hud-right {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.hud-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 26px;
  padding: 0 9px;
  border-radius: 6px;
  border: 1px solid rgba(255, 255, 255, 0.18);
  background: rgba(15, 23, 42, 0.6);
  color: #e2e8f0;
  font-size: 11.5px;
  cursor: pointer;
}

.hud-btn:hover {
  background: rgba(255, 255, 255, 0.16);
}

/* 底部悬浮控制条 */
.bottom-hud {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  padding: 24px 14px 10px;
  background: linear-gradient(0deg, rgba(0, 0, 0, 0.82), transparent);
  display: flex;
  flex-direction: column;
  gap: 6px;
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.18s ease;
}

.bottom-hud.visible {
  opacity: 1;
  pointer-events: auto;
}

.progress-wrap {
  position: relative;
  padding: 6px 0;
  cursor: pointer;
}

.hover-tooltip {
  position: absolute;
  bottom: 18px;
  transform: translateX(-50%);
  background: rgba(15, 23, 42, 0.92);
  color: #f8fafc;
  font-size: 11px;
  padding: 2px 6px;
  border-radius: 4px;
  pointer-events: none;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}

.progress-rail {
  position: relative;
  height: 4px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.22);
  transition: height 0.12s ease;
}

.progress-wrap:hover .progress-rail {
  height: 6px;
}

.progress-buf {
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.32);
}

.progress-played {
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  border-radius: 999px;
  background: var(--primary, #4361ee);
}

.progress-thumb {
  position: absolute;
  top: 50%;
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: #ffffff;
  transform: translate(-50%, -50%) scale(0);
  transition: transform 0.12s ease;
}

.progress-wrap:hover .progress-thumb {
  transform: translate(-50%, -50%) scale(1);
}

.controls-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.controls-left,
.controls-right {
  display: flex;
  align-items: center;
  gap: 6px;
}

.ctrl-btn {
  width: 30px;
  height: 30px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: #f1f5f9;
  font-size: 13px;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.ctrl-btn:hover {
  background: rgba(255, 255, 255, 0.14);
}

.ctrl-btn.main {
  font-size: 15px;
}

.time-text {
  font-size: 12px;
  color: #cbd5e1;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  margin-left: 4px;
}

.vol-group {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.vol-slider {
  width: 66px;
  accent-color: var(--primary, #4361ee);
  cursor: pointer;
}

.rate-select {
  height: 26px;
  padding: 0 6px;
  border-radius: 6px;
  border: 1px solid rgba(255, 255, 255, 0.18);
  background: rgba(15, 23, 42, 0.72);
  color: #f8fafc;
  font-size: 11.5px;
  cursor: pointer;
}
</style>
