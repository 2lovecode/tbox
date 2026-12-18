<script lang="ts" setup>
import { computed, nextTick, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import VideoPlayerSurface from '@/components/VideoPlayerSurface.vue'
import { useToast } from '@/composables/useToast'

defineOptions({ name: 'VideoConverter' })

interface FfmpegStatus {
  ready: boolean
  activeSource: 'system' | 'managed' | 'bundled' | 'custom' | null
  activePath: string | null
  version: string | null
  hasFfprobe: boolean
  sourceMode: 'auto' | 'system' | 'managed' | 'custom'
  customPath: string | null
  systemDetected: boolean
  systemPath: string | null
  systemVersion: string | null
  managedInstalled: boolean
  managedPath: string
  managedVersion: string | null
  bundledDetected: boolean
  bundledPath: string | null
  platformLabel: string
  error: string | null
}

interface FfmpegDownloadProgress {
  stage: 'downloading' | 'extracting' | 'verifying'
  received: number
  total: number
  url: string
}

interface VideoProbeInfo {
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

interface ConvertVideoResult {
  jobId: string
  inputPath: string
  outputPath: string
  inputSizeBytes: number
  outputSizeBytes: number
  durationMs: number
  engineSource: string
}

interface ConvertProgressEvent {
  jobId: string
  percent: number
  outTimeSecs: number
  durationSecs: number | null
  speed: string | null
  status: string
}

type TaskStatus = 'pending' | 'converting' | 'done' | 'error' | 'cancelled'

interface VideoTask {
  jobId: string
  path: string
  name: string
  probe: VideoProbeInfo | null
  probing: boolean
  status: TaskStatus
  percent: number
  speed: string | null
  outTimeSecs: number
  result: ConvertVideoResult | null
  error: string | null
}

const router = useRouter()
const toast = useToast()

const ffmpegStatus = ref<FfmpegStatus | null>(null)
const checkingEngine = ref(false)
const showEngineModal = ref(false)
const editSourceMode = ref<'auto' | 'system' | 'managed' | 'custom'>('auto')
const editCustomPath = ref('')
const customDownloadUrl = ref('')
const savingEngine = ref(false)

const downloadingFfmpeg = ref(false)
const downloadProgress = ref<FfmpegDownloadProgress | null>(null)
const downloadError = ref('')

const tasks = ref<VideoTask[]>([])
const showManualPath = ref(false)
const manualPathInput = ref('')
const manualInputRef = ref<HTMLInputElement | null>(null)
const isDragOver = ref(false)

const outputFormat = ref('mp4')
const quality = ref<'copy' | 'high' | 'medium' | 'low'>('medium')
const outputDir = ref<string | null>(null)
const showAdvanced = ref(false)
const maxHeight = ref<number | null>(null)
const targetFps = ref<number | null>(null)
const removeAudio = ref(false)
const overwriteExisting = ref(false)

const isBatchRunning = ref(false)
const activeJobId = ref<string | null>(null)
const batchCancelRequested = ref(false)
const previewPath = ref<string | null>(null)

const supportedFormats = [
  { value: 'mp4', label: 'MP4', desc: 'H.264 + AAC · 通用兼容' },
  { value: 'mov', label: 'MOV', desc: 'QuickTime · Apple 生态' },
  { value: 'mkv', label: 'MKV', desc: 'Matroska · 高兼容封装' },
  { value: 'webm', label: 'WebM', desc: 'VP9 + Opus · 网页优先' },
  { value: 'avi', label: 'AVI', desc: 'MPEG-4 · 传统兼容' },
  { value: 'gif', label: 'GIF', desc: '动图导出 · 自动调色板' },
  { value: 'mp3', label: 'MP3', desc: '提取音频 · 通用音频' },
  { value: 'm4a', label: 'M4A', desc: '提取音频 · AAC 编码' },
]

const qualityOptions = [
  { value: 'copy', short: '无损', label: '无损快速封装', desc: '不重编码，秒级完成封装转换' },
  { value: 'high', short: '高', label: '高质量', desc: '高画质/高码率，输出体积较大' },
  { value: 'medium', short: '中', label: '中等质量（推荐）', desc: '画质与体积均衡，适合日常使用' },
  { value: 'low', short: '小体积', label: '高压缩', desc: '更小体积，适合社交/网页分享' },
] as const

const currentFormatInfo = computed(
  () => supportedFormats.find((f) => f.value === outputFormat.value) ?? supportedFormats[0],
)
const currentQualityInfo = computed(
  () => qualityOptions.find((q) => q.value === quality.value) ?? qualityOptions[2],
)

const isAudioOnly = computed(() => ['mp3', 'm4a'].includes(outputFormat.value))
const isCopyDisabled = computed(
  () =>
    ['gif', 'mp3', 'm4a'].includes(outputFormat.value) ||
    maxHeight.value !== null ||
    targetFps.value !== null,
)

watch(isCopyDisabled, (disabled) => {
  if (disabled && quality.value === 'copy') {
    quality.value = 'medium'
  }
})

const advancedModifiedCount = computed(() => {
  let count = 0
  if (!isAudioOnly.value && maxHeight.value !== null) count++
  if (!isAudioOnly.value && targetFps.value !== null) count++
  if (!isAudioOnly.value && removeAudio.value) count++
  if (overwriteExisting.value) count++
  return count
})

const pendingCount = computed(
  () =>
    tasks.value.filter(
      (t) => t.status === 'pending' || t.status === 'error' || t.status === 'cancelled',
    ).length,
)
const doneCount = computed(() => tasks.value.filter((t) => t.status === 'done').length)
const activeTask = computed(() => tasks.value.find((t) => t.jobId === activeJobId.value) ?? null)

const canRerunAll = computed(
  () => !isBatchRunning.value && pendingCount.value === 0 && doneCount.value > 0,
)

const sourceBadgeLabel = computed(() => {
  switch (ffmpegStatus.value?.activeSource) {
    case 'system':
      return '系统 FFmpeg'
    case 'managed':
      return '内置 FFmpeg'
    case 'bundled':
      return '应用内置版'
    case 'custom':
      return '自定义 FFmpeg'
    default:
      return '未就绪'
  }
})

const enginePillTitle = computed(() => {
  const s = ffmpegStatus.value
  if (!s) return '正在检测 FFmpeg 引擎'
  if (!s.ready) return s.error || '未检测到 FFmpeg，点击配置或一键下载'
  const parts = [sourceBadgeLabel.value]
  if (s.version) parts.push(`版本 ${s.version}`)
  if (s.activePath) parts.push(s.activePath)
  return parts.join(' · ')
})

const downloadPercent = computed(() => {
  const p = downloadProgress.value
  if (!p || !p.total) return 0
  return Math.min(100, Math.round((p.received / p.total) * 100))
})

const downloadStageText = computed(() => {
  const p = downloadProgress.value
  if (!p) return '准备下载…'
  if (p.stage === 'extracting') return '正在解压二进制…'
  if (p.stage === 'verifying') return '正在校验 FFmpeg…'
  if (p.total > 0) {
    return `下载中 ${formatFileSize(p.received)} / ${formatFileSize(p.total)} (${downloadPercent.value}%)`
  }
  return `下载中 ${formatFileSize(p.received)}…`
})

const actionSummaryText = computed(() => {
  if (!ffmpegStatus.value?.ready) {
    return '请先配置或下载 FFmpeg 引擎'
  }
  if (isBatchRunning.value && activeTask.value) {
    const doneOrCurrent = tasks.value.filter((t) => t.status === 'done').length + 1
    return `转换中 ${doneOrCurrent} / ${tasks.value.length} · ${activeTask.value.percent.toFixed(0)}%`
  }
  if (tasks.value.length === 0) {
    return `目标：${currentFormatInfo.value.label} · ${currentQualityInfo.value.short}`
  }
  if (pendingCount.value > 0) {
    return `${pendingCount.value} 个待转换 → ${currentFormatInfo.value.label} · ${currentQualityInfo.value.short}`
  }
  return `全部 ${doneCount.value} 个已完成 · 可调参数重转`
})

function goBack() {
  if (window.history.length > 1) {
    router.back()
  } else {
    void router.push('/')
  }
}

function formatFileSize(bytes: number): string {
  if (!bytes || bytes <= 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.min(sizes.length - 1, Math.floor(Math.log(bytes) / Math.log(k)))
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(i === 0 ? 0 : 2))} ${sizes[i]}`
}

function formatDuration(secs: number | null | undefined): string {
  if (secs === null || secs === undefined || !Number.isFinite(secs)) return ''
  const s = Math.max(0, Math.round(secs))
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const rem = s % 60
  if (h > 0) {
    return `${h}:${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`
  }
  return `${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`
}

function formatSizeDelta(inBytes: number, outBytes: number): string {
  if (!inBytes) return ''
  const diff = ((outBytes - inBytes) / inBytes) * 100
  const rounded = Math.round(diff)
  return rounded > 0 ? `+${rounded}%` : `${rounded}%`
}

function extractFileName(path: string): string {
  const parts = path.split(/[/\\]/)
  return parts[parts.length - 1] || path
}

function createJobId(): string {
  return `vjob_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`
}

function toggleManualPathInput() {
  showManualPath.value = !showManualPath.value
  if (showManualPath.value) {
    void nextTick(() => {
      manualInputRef.value?.focus()
    })
  }
}

async function refreshFfmpegStatus() {
  checkingEngine.value = true
  try {
    const status = await invoke<FfmpegStatus>('get_ffmpeg_status')
    ffmpegStatus.value = status
    editSourceMode.value = status.sourceMode
    editCustomPath.value = status.customPath ?? ''
  } catch (e) {
    toast.error(`检测 FFmpeg 失败：${e instanceof Error ? e.message : String(e)}`)
  } finally {
    checkingEngine.value = false
  }
}

async function saveEnginePrefs() {
  savingEngine.value = true
  try {
    const status = await invoke<FfmpegStatus>('save_ffmpeg_prefs', {
      sourceMode: editSourceMode.value,
      customPath: editCustomPath.value.trim() || null,
    })
    ffmpegStatus.value = status
    showEngineModal.value = false
    toast.success('FFmpeg 引擎配置已保存')
  } catch (e) {
    toast.error(e instanceof Error ? e.message : String(e))
  } finally {
    savingEngine.value = false
  }
}

async function pickCustomFfmpeg() {
  try {
    const picked = await invoke<string | null>('pick_ffmpeg_binary')
    if (picked) {
      editCustomPath.value = picked
      editSourceMode.value = 'custom'
      await saveEnginePrefs()
    }
  } catch (e) {
    toast.error(e instanceof Error ? e.message : String(e))
  }
}

async function startDownloadFfmpeg() {
  downloadingFfmpeg.value = true
  downloadError.value = ''
  downloadProgress.value = null
  try {
    await invoke('download_managed_ffmpeg', {
      customUrl: customDownloadUrl.value.trim() || null,
    })
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    downloadError.value = msg
    downloadingFfmpeg.value = false
  }
}

async function cancelDownloadFfmpeg() {
  try {
    await invoke('cancel_ffmpeg_download')
  } catch {
    // 忽略取消指令异常
  }
}

async function removeManagedFfmpeg() {
  try {
    const status = await invoke<FfmpegStatus>('remove_managed_ffmpeg')
    ffmpegStatus.value = status
    toast.success('已移除内置 FFmpeg')
  } catch (e) {
    toast.error(e instanceof Error ? e.message : String(e))
  }
}

async function addVideoPaths(paths: string[]) {
  const cleaned = paths.map((p) => p.trim()).filter((p) => p.length > 0)
  if (!cleaned.length) return

  const newTasks: VideoTask[] = []
  for (const p of cleaned) {
    if (tasks.value.some((t) => t.path === p)) {
      continue
    }
    const task: VideoTask = {
      jobId: createJobId(),
      path: p,
      name: extractFileName(p),
      probe: null,
      probing: true,
      status: 'pending',
      percent: 0,
      speed: null,
      outTimeSecs: 0,
      result: null,
      error: null,
    }
    tasks.value.push(task)
    newTasks.push(task)
  }

  for (const task of newTasks) {
    try {
      const info = await invoke<VideoProbeInfo>('probe_video_file', { path: task.path })
      const target = tasks.value.find((t) => t.jobId === task.jobId)
      if (target) {
        target.probe = info
        target.name = info.fileName
      }
    } catch (e) {
      const target = tasks.value.find((t) => t.jobId === task.jobId)
      if (target) {
        target.error = e instanceof Error ? e.message : String(e)
      }
    } finally {
      const target = tasks.value.find((t) => t.jobId === task.jobId)
      if (target) {
        target.probing = false
      }
    }
  }
}

async function triggerPickVideos() {
  try {
    const files = await invoke<string[]>('pick_video_files')
    if (files.length) {
      await addVideoPaths(files)
    }
  } catch (e) {
    toast.error(`选择文件失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function addManualPath() {
  const raw = manualPathInput.value.trim()
  if (!raw) return
  manualPathInput.value = ''
  showManualPath.value = false
  await addVideoPaths([raw])
}

async function chooseOutputDir() {
  try {
    const dir = await invoke<string | null>('pick_output_directory')
    if (dir) {
      outputDir.value = dir
    }
  } catch (e) {
    toast.error(`选择目录失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

function removeTask(jobId: string) {
  if (activeJobId.value === jobId) return
  tasks.value = tasks.value.filter((t) => t.jobId !== jobId)
}

function clearCompleted() {
  tasks.value = tasks.value.filter((t) => t.status !== 'done')
}

function clearAllTasks() {
  if (isBatchRunning.value) return
  tasks.value = []
}

async function runSingleTask(task: VideoTask) {
  task.status = 'converting'
  task.percent = 0
  task.speed = null
  task.outTimeSecs = 0
  task.error = null
  task.result = null
  activeJobId.value = task.jobId

  try {
    const res = await invoke<ConvertVideoResult>('convert_video', {
      request: {
        jobId: task.jobId,
        inputPath: task.path,
        outputFormat: outputFormat.value,
        quality: quality.value,
        outputDir: outputDir.value,
        outputPath: null,
        maxHeight: isAudioOnly.value ? null : maxHeight.value,
        fps: isAudioOnly.value ? null : targetFps.value,
        removeAudio: isAudioOnly.value ? false : removeAudio.value,
        overwrite: overwriteExisting.value,
      },
    })
    task.status = 'done'
    task.percent = 100
    task.result = res
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    if (msg.includes('已取消')) {
      task.status = 'cancelled'
      task.error = '已取消'
    } else {
      task.status = 'error'
      task.error = msg
    }
  } finally {
    if (activeJobId.value === task.jobId) {
      activeJobId.value = null
    }
  }
}

async function convertSingleNow(task: VideoTask) {
  if (!ffmpegStatus.value?.ready) {
    toast.warning('请先确保 FFmpeg 引擎就绪')
    return
  }
  if (isBatchRunning.value) return
  isBatchRunning.value = true
  batchCancelRequested.value = false
  try {
    await runSingleTask(task)
    if (task.status === 'done') {
      toast.success(`已完成 ${task.name}`)
    }
  } finally {
    isBatchRunning.value = false
    batchCancelRequested.value = false
  }
}

async function startBatchConvert(rerunAll = false) {
  if (!ffmpegStatus.value?.ready) {
    toast.warning('请先确保 FFmpeg 引擎就绪')
    return
  }
  if (rerunAll) {
    for (const t of tasks.value) {
      t.status = 'pending'
      t.percent = 0
      t.speed = null
      t.error = null
      t.result = null
    }
  }

  const runnable = tasks.value.filter(
    (t) => t.status === 'pending' || t.status === 'error' || t.status === 'cancelled',
  )
  if (!runnable.length) {
    toast.info('队列中没有待转换的视频')
    return
  }

  isBatchRunning.value = true
  batchCancelRequested.value = false
  let okCount = 0

  try {
    for (const task of runnable) {
      if (batchCancelRequested.value) break
      await runSingleTask(task)
      if (task.status === 'done') okCount++
    }
    if (batchCancelRequested.value) {
      toast.info('已停止批量转换')
    } else if (okCount > 0) {
      toast.success(`已完成 ${okCount} 个文件转换`)
    }
  } finally {
    isBatchRunning.value = false
    batchCancelRequested.value = false
  }
}

function handlePrimaryAction() {
  if (isBatchRunning.value) {
    void cancelCurrentConversion()
    return
  }
  if (canRerunAll.value) {
    void startBatchConvert(true)
    return
  }
  void startBatchConvert(false)
}

async function cancelCurrentConversion() {
  batchCancelRequested.value = true
  const jid = activeJobId.value
  if (!jid) return
  try {
    await invoke('cancel_video_conversion', { jobId: jid })
  } catch {
    // 忽略取消异常
  }
}

async function revealOutput(path: string) {
  try {
    await invoke('reveal_video_file', { path })
  } catch (e) {
    toast.error(e instanceof Error ? e.message : String(e))
  }
}

function openOutput(path: string) {
  previewPath.value = path
}

function openInStandalonePlayer(path: string) {
  previewPath.value = null
  void router.push({ path: '/video-player', query: { path } })
}

// ---------------------------------------------------------------------------
// 拖拽、事件与快捷键生命周期
// ---------------------------------------------------------------------------

const unlisteners: UnlistenFn[] = []
let unlistenDragDrop: UnlistenFn | null = null
let keydownBound = false

function onWindowKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') {
    if (previewPath.value) {
      event.preventDefault()
      previewPath.value = null
      return
    }
    if (showEngineModal.value) {
      event.preventDefault()
      showEngineModal.value = false
      return
    }
    if (showManualPath.value) {
      event.preventDefault()
      showManualPath.value = false
      return
    }
    return
  }

  if (previewPath.value || showEngineModal.value) return

  const target = event.target as HTMLElement | null
  const tag = target?.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return

  const mod = event.metaKey || event.ctrlKey
  if (!mod) return

  if (event.key.toLowerCase() === 'o' && !isBatchRunning.value) {
    event.preventDefault()
    void triggerPickVideos()
  } else if (
    event.key === 'Enter' &&
    !isBatchRunning.value &&
    ffmpegStatus.value?.ready &&
    (pendingCount.value > 0 || canRerunAll.value)
  ) {
    event.preventDefault()
    handlePrimaryAction()
  }
}

function attachKeydown() {
  if (keydownBound || typeof window === 'undefined') return
  window.addEventListener('keydown', onWindowKeydown)
  keydownBound = true
}

function detachKeydown() {
  if (!keydownBound || typeof window === 'undefined') return
  window.removeEventListener('keydown', onWindowKeydown)
  keydownBound = false
}

async function attachDragDrop() {
  if (unlistenDragDrop) return
  try {
    unlistenDragDrop = await getCurrentWebview().onDragDropEvent((event) => {
      const payload = event.payload
      if (payload.type === 'enter' || payload.type === 'over') {
        isDragOver.value = true
      } else if (payload.type === 'leave') {
        isDragOver.value = false
      } else if (payload.type === 'drop') {
        isDragOver.value = false
        if (payload.paths?.length) {
          void addVideoPaths(payload.paths)
        }
      }
    })
  } catch {
    // 纯浏览器预览环境下无 WebView 拖拽事件
  }
}

function detachDragDrop() {
  if (unlistenDragDrop) {
    unlistenDragDrop()
    unlistenDragDrop = null
  }
  isDragOver.value = false
}

onMounted(async () => {
  await refreshFfmpegStatus()
  await attachDragDrop()
  attachKeydown()

  try {
    unlisteners.push(
      await listen<ConvertProgressEvent>('video://convert-progress', (e) => {
        const p = e.payload
        const task = tasks.value.find((t) => t.jobId === p.jobId)
        if (!task) return
        task.percent = Math.round(p.percent * 10) / 10
        task.outTimeSecs = p.outTimeSecs
        if (p.speed) task.speed = p.speed
      }),
    )
    unlisteners.push(
      await listen<FfmpegDownloadProgress>('video://ffmpeg-download-progress', (e) => {
        downloadProgress.value = e.payload
      }),
    )
    unlisteners.push(
      await listen<FfmpegStatus>('video://ffmpeg-download-succeeded', (e) => {
        ffmpegStatus.value = e.payload
        downloadingFfmpeg.value = false
        downloadProgress.value = null
        downloadError.value = ''
        toast.success('FFmpeg 下载并集成成功')
      }),
    )
    unlisteners.push(
      await listen<{ message: string }>('video://ffmpeg-download-failed', (e) => {
        downloadingFfmpeg.value = false
        downloadProgress.value = null
        downloadError.value = e.payload.message
        if (!e.payload.message.includes('已取消')) {
          toast.error(`FFmpeg 集成失败：${e.payload.message}`)
        } else {
          toast.info('已取消 FFmpeg 下载')
        }
      }),
    )
  } catch {
    // 忽略纯浏览器环境事件监听失败
  }
})

onActivated(() => {
  void attachDragDrop()
  attachKeydown()
})

onDeactivated(() => {
  detachDragDrop()
  detachKeydown()
})

onBeforeUnmount(() => {
  detachDragDrop()
  detachKeydown()
  for (const fn of unlisteners) {
    fn()
  }
  unlisteners.length = 0
})
</script>

<template>
  <div class="video-converter">
    <!-- 紧凑单行顶部工具栏 -->
    <header class="vc-topbar">
      <div class="vc-topbar-left">
        <button type="button" class="back-btn" aria-label="返回" @click="goBack">
          <i class="fas fa-arrow-left" aria-hidden="true"></i>
          <span>返回</span>
        </button>
        <h1>视频格式转换</h1>
      </div>

      <button
        type="button"
        class="engine-pill"
        :class="{ ok: ffmpegStatus?.ready, warn: ffmpegStatus && !ffmpegStatus.ready }"
        :title="enginePillTitle"
        @click="showEngineModal = true"
      >
        <span class="pill-dot" :class="{ ok: ffmpegStatus?.ready }"></span>
        <span>{{ ffmpegStatus ? sourceBadgeLabel : '检测引擎…' }}</span>
        <span v-if="ffmpegStatus?.version" class="pill-ver">{{ ffmpegStatus.version }}</span>
        <i class="fas fa-sliders pill-gear" aria-hidden="true"></i>
      </button>
    </header>

    <!-- 引擎未就绪 / 下载中轻提示条 -->
    <div v-if="(ffmpegStatus && !ffmpegStatus.ready) || downloadingFfmpeg" class="setup-banner">
      <div v-if="downloadingFfmpeg" class="banner-download">
        <div class="banner-download-head">
          <span>{{ downloadStageText }}</span>
          <button type="button" class="btn-link danger" @click="cancelDownloadFfmpeg">取消下载</button>
        </div>
        <div class="progress-bar">
          <div class="progress-fill" :style="{ width: `${downloadPercent}%` }"></div>
        </div>
      </div>

      <div v-else class="banner-row">
        <div class="banner-msg">
          <i class="fas fa-triangle-exclamation"></i>
          <span>{{ ffmpegStatus?.error || '未检测到 FFmpeg，可一键下载集成到 ~/.toolbox/bin 或手动指定路径' }}</span>
        </div>
        <div class="banner-actions">
          <button type="button" class="btn-primary btn-sm" @click="startDownloadFfmpeg">
            <i class="fas fa-download"></i>
            一键下载集成
          </button>
          <button type="button" class="btn-secondary btn-sm" @click="pickCustomFfmpeg">
            选择本地路径
          </button>
          <button type="button" class="btn-ghost btn-sm" :disabled="checkingEngine" @click="refreshFfmpegStatus">
            <i class="fas fa-rotate" :class="{ 'fa-spin': checkingEngine }"></i>
          </button>
        </div>
      </div>
      <p v-if="downloadError" class="banner-error">{{ downloadError }}</p>
    </div>

    <!-- 主工作区：左队列 + 右侧固定底栏参数面板 -->
    <div class="vc-workspace">
      <!-- 左侧主舞台 -->
      <section class="stage-pane">
        <!-- 拖拽悬停蒙层 -->
        <div v-if="isDragOver" class="drag-overlay">
          <i class="fas fa-cloud-arrow-up"></i>
          <p>松开即可添加到转换队列</p>
        </div>

        <!-- 空态 -->
        <div v-if="tasks.length === 0" class="empty-stage">
          <div class="empty-card" @click="triggerPickVideos">
            <div class="empty-icon">
              <i class="fas fa-film"></i>
            </div>
            <h2>拖入视频文件开始转换</h2>
            <p class="empty-sub">支持 MP4、MOV、MKV、AVI、WebM、FLV 等，可一次添加多个文件</p>
            <button type="button" class="btn-primary" @click.stop="triggerPickVideos">
              <i class="fas fa-plus"></i>
              选择视频文件
              <kbd>⌘O</kbd>
            </button>
          </div>

          <div class="manual-toggle-wrap">
            <button v-if="!showManualPath" type="button" class="btn-link subtle" @click="toggleManualPathInput">
              或粘贴本地文件路径…
            </button>
            <div v-else class="manual-inline-bar">
              <input
                ref="manualInputRef"
                v-model="manualPathInput"
                type="text"
                placeholder="输入或粘贴本地视频路径，按 Enter 添加…"
                @keyup.enter="addManualPath"
              />
              <button type="button" class="btn-secondary btn-sm" :disabled="!manualPathInput.trim()" @click="addManualPath">
                添加
              </button>
              <button type="button" class="btn-ghost btn-sm" @click="showManualPath = false">
                收起
              </button>
            </div>
          </div>
        </div>

        <!-- 队列态 -->
        <template v-else>
          <div class="queue-bar">
            <div class="queue-bar-left">
              <span class="queue-title">队列 · {{ tasks.length }} 个</span>
              <span v-if="doneCount > 0" class="queue-done-pill">{{ doneCount }} 已完成</span>
            </div>
            <div class="queue-bar-actions">
              <button type="button" class="btn-secondary btn-sm" :disabled="isBatchRunning" @click="triggerPickVideos">
                <i class="fas fa-plus"></i>
                添加视频
              </button>
              <button
                type="button"
                class="icon-action-btn"
                title="粘贴文件路径"
                @click="toggleManualPathInput"
              >
                <i class="fas fa-link"></i>
              </button>
              <button v-if="doneCount > 0" type="button" class="btn-link" @click="clearCompleted">
                清空已完成
              </button>
              <button
                type="button"
                class="btn-link danger"
                :disabled="isBatchRunning"
                @click="clearAllTasks"
              >
                清空
              </button>
            </div>
          </div>

          <div v-if="showManualPath" class="manual-queue-bar">
            <input
              ref="manualInputRef"
              v-model="manualPathInput"
              type="text"
              placeholder="输入或粘贴本地视频路径，按 Enter 添加…"
              @keyup.enter="addManualPath"
            />
            <button type="button" class="btn-secondary btn-sm" :disabled="!manualPathInput.trim()" @click="addManualPath">
              添加
            </button>
          </div>

          <div class="task-list">
            <div v-for="task in tasks" :key="task.jobId" class="task-row" :class="task.status">
              <div class="task-row-main">
                <div class="task-status-icon" :class="task.status">
                  <i v-if="task.status === 'converting'" class="fas fa-spinner fa-spin"></i>
                  <i v-else-if="task.status === 'done'" class="fas fa-check-circle"></i>
                  <i v-else-if="task.status === 'error'" class="fas fa-circle-exclamation"></i>
                  <i v-else-if="task.status === 'cancelled'" class="fas fa-ban"></i>
                  <i v-else class="fas fa-file-video"></i>
                </div>

                <div class="task-info">
                  <div class="task-name-line">
                    <span class="task-name" :title="task.path">{{ task.name }}</span>
                    <span v-if="task.status === 'pending'" class="target-chip">→ {{ outputFormat.toUpperCase() }}</span>
                  </div>

                  <div class="task-meta-line">
                    <template v-if="task.probing">正在探测媒体信息…</template>
                    <template v-else-if="task.status === 'done' && task.result">
                      <span class="meta-strong">{{ formatFileSize(task.result.inputSizeBytes) }} → {{ formatFileSize(task.result.outputSizeBytes) }}</span>
                      <span class="delta-badge">{{ formatSizeDelta(task.result.inputSizeBytes, task.result.outputSizeBytes) }}</span>
                      <span>· {{ (task.result.durationMs / 1000).toFixed(1) }}s</span>
                      <span class="meta-path" :title="task.result.outputPath">· {{ extractFileName(task.result.outputPath) }}</span>
                    </template>
                    <template v-else-if="task.status === 'error' && task.error">
                      <span class="error-inline" :title="task.error">{{ task.error }}</span>
                    </template>
                    <template v-else-if="task.probe">
                      <span>{{ formatFileSize(task.probe.sizeBytes) }}</span>
                      <span v-if="task.probe.durationSecs !== null"> · {{ formatDuration(task.probe.durationSecs) }}</span>
                      <span v-if="task.probe.height"> · {{ task.probe.height }}p</span>
                      <span v-if="task.probe.videoCodec"> · {{ task.probe.videoCodec }}<template v-if="task.probe.audioCodec">/{{ task.probe.audioCodec }}</template></span>
                    </template>
                    <template v-else>{{ task.path }}</template>
                  </div>
                </div>

                <div class="task-actions">
                  <template v-if="task.status === 'converting'">
                    <span class="progress-badge">
                      {{ task.percent.toFixed(1) }}%<template v-if="task.speed"> · {{ task.speed }}</template>
                    </span>
                    <button type="button" class="btn-ghost btn-xs danger" @click="cancelCurrentConversion">
                      取消
                    </button>
                  </template>

                  <template v-else-if="task.status === 'done' && task.result">
                    <button type="button" class="icon-action-btn" title="打开所在目录" @click="revealOutput(task.result.outputPath)">
                      <i class="fas fa-folder-open"></i>
                    </button>
                    <button type="button" class="icon-action-btn" title="播放输出文件" @click="openOutput(task.result.outputPath)">
                      <i class="fas fa-play"></i>
                    </button>
                    <button
                      type="button"
                      class="btn-ghost btn-xs"
                      :disabled="isBatchRunning || !ffmpegStatus?.ready"
                      @click="convertSingleNow(task)"
                    >
                      重转
                    </button>
                  </template>

                  <template v-else-if="task.status === 'error' || task.status === 'cancelled'">
                    <button type="button" class="icon-action-btn" title="内置预览源视频" @click="openOutput(task.path)">
                      <i class="fas fa-eye"></i>
                    </button>
                    <button
                      type="button"
                      class="btn-ghost btn-xs"
                      :disabled="isBatchRunning || !ffmpegStatus?.ready"
                      @click="convertSingleNow(task)"
                    >
                      重试
                    </button>
                  </template>

                  <template v-else>
                    <button type="button" class="icon-action-btn" title="内置预览源视频" @click="openOutput(task.path)">
                      <i class="fas fa-eye"></i>
                    </button>
                    <button
                      type="button"
                      class="btn-ghost btn-xs"
                      :disabled="isBatchRunning || !ffmpegStatus?.ready"
                      @click="convertSingleNow(task)"
                    >
                      转换
                    </button>
                  </template>

                  <button
                    v-if="task.status !== 'converting'"
                    type="button"
                    class="icon-action-btn remove"
                    title="移除"
                    @click="removeTask(task.jobId)"
                  >
                    <i class="fas fa-times"></i>
                  </button>
                </div>
              </div>

              <div v-if="task.status === 'converting'" class="row-progress-track">
                <div class="row-progress-fill" :style="{ width: `${task.percent}%` }"></div>
              </div>
            </div>
          </div>
        </template>
      </section>

      <!-- 右侧紧凑参数检查器 + 固定底栏 -->
      <aside class="inspector-pane">
        <div class="inspector-scroll">
          <!-- 1. 输出格式 -->
          <div class="inspector-section">
            <div class="section-head">
              <span class="section-label">输出格式</span>
              <span class="section-sub">{{ currentFormatInfo.desc }}</span>
            </div>
            <div class="format-pills">
              <button
                v-for="fmt in supportedFormats"
                :key="fmt.value"
                type="button"
                class="fmt-pill"
                :class="{ active: outputFormat === fmt.value }"
                :disabled="isBatchRunning"
                @click="outputFormat = fmt.value"
              >
                {{ fmt.label }}
              </button>
            </div>
          </div>

          <!-- 2. 质量模式 -->
          <div class="inspector-section">
            <div class="section-head">
              <span class="section-label">质量模式</span>
            </div>
            <div class="segmented" role="radiogroup" aria-label="质量模式">
              <button
                v-for="opt in qualityOptions"
                :key="opt.value"
                type="button"
                class="seg-item"
                :class="{ active: quality === opt.value }"
                :disabled="isBatchRunning || (opt.value === 'copy' && isCopyDisabled)"
                @click="quality = opt.value"
              >
                {{ opt.short }}
              </button>
            </div>
            <p class="section-hint" :class="{ warn: isCopyDisabled }">
              {{
                isCopyDisabled
                  ? '当前格式或分辨率/帧率调整需重编码，已禁用「无损」'
                  : currentQualityInfo.desc
              }}
            </p>
          </div>

          <!-- 3. 输出位置 -->
          <div class="inspector-section">
            <div class="section-head">
              <span class="section-label">输出目录</span>
              <button v-if="outputDir" type="button" class="btn-link" :disabled="isBatchRunning" @click="outputDir = null">
                恢复默认
              </button>
            </div>
            <button
              type="button"
              class="dir-picker-btn"
              :disabled="isBatchRunning"
              :title="outputDir || '点击选择输出目录，默认保存在源文件同目录'"
              @click="chooseOutputDir"
            >
              <i class="fas fa-folder"></i>
              <span class="dir-text">{{ outputDir || '与源文件同目录（防覆盖）' }}</span>
              <i class="fas fa-chevron-right dir-arrow"></i>
            </button>
          </div>

          <!-- 4. 高级参数 -->
          <div class="inspector-section">
            <button type="button" class="advanced-head" @click="showAdvanced = !showAdvanced">
              <span class="advanced-head-left">
                <i class="fas" :class="showAdvanced ? 'fa-chevron-down' : 'fa-chevron-right'"></i>
                <span>高级参数</span>
                <span v-if="advancedModifiedCount > 0" class="mod-badge">已设 {{ advancedModifiedCount }} 项</span>
              </span>
            </button>

            <div v-if="showAdvanced" class="advanced-body">
              <div class="adv-two-col">
                <label class="adv-field">
                  <span>分辨率</span>
                  <select v-model="maxHeight" :disabled="isBatchRunning || isAudioOnly">
                    <option :value="null">原分辨率</option>
                    <option :value="1080">最大 1080p</option>
                    <option :value="720">最大 720p</option>
                    <option :value="480">最大 480p</option>
                  </select>
                </label>

                <label class="adv-field">
                  <span>帧率</span>
                  <select v-model="targetFps" :disabled="isBatchRunning || isAudioOnly">
                    <option :value="null">原帧率</option>
                    <option :value="60">60 fps</option>
                    <option :value="30">30 fps</option>
                    <option :value="24">24 fps</option>
                    <option :value="15">15 fps</option>
                  </select>
                </label>
              </div>

              <label class="checkbox-row">
                <input v-model="removeAudio" type="checkbox" :disabled="isBatchRunning || isAudioOnly" />
                <span>去除音频轨道（静音导出）</span>
              </label>

              <label class="checkbox-row">
                <input v-model="overwriteExisting" type="checkbox" :disabled="isBatchRunning" />
                <span>覆盖已存在的目标文件</span>
              </label>
            </div>
          </div>
        </div>

        <!-- 固定底部主操作栏 -->
        <div class="inspector-footer">
          <div class="footer-summary">{{ actionSummaryText }}</div>
          <button
            v-if="isBatchRunning"
            type="button"
            class="btn-danger cta-btn"
            @click="cancelCurrentConversion"
          >
            <i class="fas fa-stop"></i>
            停止转换
          </button>
          <button
            v-else-if="canRerunAll"
            type="button"
            class="btn-primary cta-btn"
            :disabled="!ffmpegStatus?.ready"
            @click="startBatchConvert(true)"
          >
            <i class="fas fa-rotate-right"></i>
            全部重新转换
            <kbd>⌘↵</kbd>
          </button>
          <button
            v-else
            type="button"
            class="btn-primary cta-btn"
            :disabled="!ffmpegStatus?.ready || pendingCount === 0"
            @click="startBatchConvert(false)"
          >
            <i class="fas fa-bolt"></i>
            {{ pendingCount > 1 ? `开始转换（${pendingCount} 个文件）` : '开始转换' }}
            <kbd>⌘↵</kbd>
          </button>
        </div>
      </aside>
    </div>

    <!-- FFmpeg 引擎设置模态框 -->
    <Teleport to="body">
      <div
        v-if="showEngineModal"
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-label="FFmpeg 引擎设置"
        @click.self="showEngineModal = false"
      >
        <div class="modal-panel">
          <header class="modal-header">
            <div class="modal-title-group">
              <span class="pill-dot" :class="{ ok: ffmpegStatus?.ready }"></span>
              <h3>FFmpeg 引擎设置</h3>
            </div>
            <button type="button" class="icon-action-btn" aria-label="关闭" @click="showEngineModal = false">
              <i class="fas fa-times"></i>
            </button>
          </header>

          <div class="modal-body">
            <div class="engine-status-summary">
              <div class="summary-row">
                <span class="summary-label">当前状态</span>
                <span>{{ ffmpegStatus?.ready ? `${sourceBadgeLabel}（${ffmpegStatus.version ?? '未知版本'}）` : '未就绪' }}</span>
              </div>
              <div v-if="ffmpegStatus?.activePath" class="summary-row">
                <span class="summary-label">执行路径</span>
                <span class="mono-text">{{ ffmpegStatus.activePath }}</span>
              </div>
              <div v-if="ffmpegStatus?.ready && !ffmpegStatus.hasFfprobe" class="summary-note">
                无独立 ffprobe，已自动使用 ffmpeg 内置探测。
              </div>
            </div>

            <div class="modal-field">
              <label>引擎选择模式</label>
              <select v-model="editSourceMode">
                <option value="auto">自动（优先系统 FFmpeg，回退内置）</option>
                <option value="system">仅使用系统 FFmpeg</option>
                <option value="managed">优先使用 TBox 内置 FFmpeg</option>
                <option value="custom">自定义可执行文件路径</option>
              </select>
            </div>

            <div v-if="editSourceMode === 'custom'" class="modal-field">
              <label>自定义 FFmpeg 路径</label>
              <div class="input-row">
                <input v-model="editCustomPath" type="text" placeholder="例如 /opt/ffmpeg 或 C:\ffmpeg\bin\ffmpeg.exe" />
                <button type="button" class="btn-secondary btn-sm" @click="pickCustomFfmpeg">浏览</button>
              </div>
            </div>

            <div class="modal-field">
              <label>内置 FFmpeg 托管（{{ ffmpegStatus?.managedInstalled ? '已安装' : '未安装' }}）</label>
              <div class="managed-box">
                <span class="mono-text">{{ ffmpegStatus?.managedPath }}</span>
                <button
                  v-if="downloadingFfmpeg"
                  type="button"
                  class="btn-ghost btn-sm danger"
                  @click="cancelDownloadFfmpeg"
                >
                  取消下载
                </button>
                <button
                  v-else-if="!ffmpegStatus?.managedInstalled"
                  type="button"
                  class="btn-secondary btn-sm"
                  @click="startDownloadFfmpeg"
                >
                  下载内置版
                </button>
                <button
                  v-else
                  type="button"
                  class="btn-ghost btn-sm danger"
                  @click="removeManagedFfmpeg"
                >
                  移除
                </button>
              </div>
              <div v-if="downloadingFfmpeg" class="modal-dl-progress">
                <div class="progress-bar">
                  <div class="progress-fill" :style="{ width: `${downloadPercent}%` }"></div>
                </div>
                <span class="summary-note">{{ downloadStageText }}</span>
              </div>
              <p v-if="downloadError" class="error-inline">{{ downloadError }}</p>
            </div>

            <div class="modal-field">
              <label>自定义镜像 / 下载地址（可选）</label>
              <input
                v-model="customDownloadUrl"
                type="text"
                placeholder="留空自动尝试 GitHub 与 npmmirror"
              />
            </div>

            <div class="install-hints">
              <span>系统安装参考：</span>
              <code>brew install ffmpeg</code>
              <code>winget install Gyan.FFmpeg</code>
              <code>sudo apt install ffmpeg</code>
            </div>
          </div>

          <footer class="modal-footer">
            <button type="button" class="btn-ghost" :disabled="checkingEngine" @click="refreshFfmpegStatus">
              <i class="fas fa-rotate" :class="{ 'fa-spin': checkingEngine }"></i>
              重新检测
            </button>
            <div class="modal-footer-right">
              <button type="button" class="btn-ghost" @click="showEngineModal = false">关闭</button>
              <button type="button" class="btn-primary" :disabled="savingEngine" @click="saveEnginePrefs">
                {{ savingEngine ? '保存中…' : '保存设置' }}
              </button>
            </div>
          </footer>
        </div>
      </div>

      <!-- 内置视频预览弹窗 -->
      <div
        v-if="previewPath"
        class="modal-backdrop"
        role="dialog"
        aria-modal="true"
        aria-label="内置视频预览"
        @click.self="previewPath = null"
      >
        <div class="preview-modal-panel">
          <div class="preview-modal-head">
            <span class="preview-title">视频预览</span>
            <button type="button" class="icon-action-btn" aria-label="关闭预览" @click="previewPath = null">
              <i class="fas fa-times"></i>
            </button>
          </div>
          <div class="preview-player-wrap">
            <VideoPlayerSurface
              :file-path="previewPath"
              :active="!!previewPath"
              :autoplay="true"
              compact
              show-open-external
              show-reveal-dir
              show-open-standalone
              @open-standalone="openInStandalonePlayer"
            />
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.video-converter {
  height: 100%;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  width: 100%;
  color: var(--text-primary);
  box-sizing: border-box;
}

/* ---- 顶部紧凑工具栏 ---- */
.vc-topbar {
  flex: none;
  height: 48px;
  padding: 0 var(--shell-gutter, 16px);
  border-bottom: 1px solid var(--shell-divider);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.vc-topbar-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.vc-topbar-left h1 {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
  white-space: nowrap;
}

.back-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 30px;
  padding: 0 10px;
  border: 1px solid var(--shell-divider);
  background: transparent;
  color: var(--text-secondary);
  border-radius: var(--control-radius, 8px);
  cursor: pointer;
  font-family: inherit;
  font-size: 12px;
  transition: background 0.15s ease, color 0.15s ease;
}

.back-btn:hover {
  background: color-mix(in srgb, var(--bg-tertiary) 35%, transparent);
  color: var(--text-primary);
}

.engine-pill {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 28px;
  padding: 0 10px;
  border-radius: 999px;
  border: 1px solid var(--shell-divider);
  background: var(--surface-2);
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  transition: border-color 0.15s ease, color 0.15s ease, background 0.15s ease;
}

.engine-pill:hover {
  border-color: color-mix(in srgb, var(--primary) 45%, var(--shell-divider));
  color: var(--text-primary);
}

.engine-pill.warn {
  border-color: color-mix(in srgb, var(--warning) 45%, var(--shell-divider));
  color: var(--warning);
}

.pill-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--warning);
}

.pill-dot.ok {
  background: var(--success);
}

.pill-ver {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 11px;
  opacity: 0.78;
  max-width: 140px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.pill-gear {
  font-size: 11px;
  opacity: 0.7;
}

/* ---- 未就绪 / 下载提示条 ---- */
.setup-banner {
  flex: none;
  padding: 10px var(--shell-gutter, 16px);
  border-bottom: 1px solid var(--shell-divider);
  background: color-mix(in srgb, var(--warning) 8%, var(--surface-1));
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.banner-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.banner-msg {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
  color: var(--text-primary);
}

.banner-msg i {
  color: var(--warning);
}

.banner-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.banner-download {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.banner-download-head {
  display: flex;
  justify-content: space-between;
  font-size: 12.5px;
  color: var(--text-primary);
}

.banner-error {
  margin: 0;
  font-size: 12px;
  color: var(--danger);
}

/* ---- 主工作区 ---- */
.vc-workspace {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 320px;
  overflow: hidden;
}

/* ---- 左侧舞台 ---- */
.stage-pane {
  position: relative;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  padding: 16px var(--shell-gutter, 16px);
  overflow: hidden;
}

.drag-overlay {
  position: absolute;
  inset: 12px;
  z-index: 20;
  border-radius: var(--border-radius, 12px);
  border: 2px dashed var(--primary);
  background: color-mix(in srgb, var(--primary) 12%, var(--bg-primary));
  backdrop-filter: blur(4px);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  color: var(--primary);
  pointer-events: none;
}

.drag-overlay i {
  font-size: 36px;
}

.drag-overlay p {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
}

/* 空态 */
.empty-stage {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 14px;
}

.empty-card {
  width: min(460px, 100%);
  padding: 40px 28px;
  border: 1.5px dashed color-mix(in srgb, var(--primary) 42%, var(--shell-divider));
  border-radius: 14px;
  background: color-mix(in srgb, var(--primary) 3%, var(--surface-1));
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 10px;
  cursor: pointer;
  transition: border-color 0.15s ease, background 0.15s ease;
}

.empty-card:hover {
  border-color: var(--primary);
  background: color-mix(in srgb, var(--primary) 7%, var(--surface-1));
}

.empty-icon {
  width: 52px;
  height: 52px;
  border-radius: 12px;
  background: color-mix(in srgb, var(--primary) 12%, transparent);
  color: var(--primary);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 22px;
  margin-bottom: 4px;
}

.empty-card h2 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
}

.empty-sub {
  margin: 0 0 8px;
  font-size: 12.5px;
  color: var(--text-secondary);
  line-height: 1.5;
}

.manual-toggle-wrap {
  width: min(460px, 100%);
  display: flex;
  justify-content: center;
}

.manual-inline-bar,
.manual-queue-bar {
  width: 100%;
  display: flex;
  gap: 8px;
  align-items: center;
}

.manual-queue-bar {
  margin-bottom: 10px;
}

.manual-inline-bar input,
.manual-queue-bar input {
  flex: 1;
  height: 32px;
  padding: 0 10px;
  border-radius: var(--control-radius, 8px);
  border: 1px solid var(--shell-divider);
  background: var(--surface-2);
  color: var(--text-primary);
  font-size: 12.5px;
}

/* 队列态 */
.queue-bar {
  flex: none;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 10px;
}

.queue-bar-left {
  display: flex;
  align-items: center;
  gap: 8px;
}

.queue-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.queue-done-pill {
  font-size: 11px;
  padding: 1px 7px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--success) 16%, transparent);
  color: var(--success);
  font-weight: 500;
}

.queue-bar-actions {
  display: flex;
  align-items: center;
  gap: 10px;
}

.task-list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-right: 2px;
}

.task-row {
  position: relative;
  border: 1px solid var(--shell-divider);
  background: var(--surface-1);
  border-radius: 10px;
  overflow: hidden;
  transition: border-color 0.15s ease;
}

.task-row.converting {
  border-color: color-mix(in srgb, var(--primary) 50%, var(--shell-divider));
}

.task-row.error {
  border-color: color-mix(in srgb, var(--danger) 42%, var(--shell-divider));
}

.task-row-main {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
}

.task-status-icon {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  background: var(--surface-2);
  color: var(--text-secondary);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
  flex-shrink: 0;
}

.task-status-icon.converting {
  background: color-mix(in srgb, var(--primary) 14%, transparent);
  color: var(--primary);
}

.task-status-icon.done {
  background: color-mix(in srgb, var(--success) 15%, transparent);
  color: var(--success);
}

.task-status-icon.error {
  background: color-mix(in srgb, var(--danger) 15%, transparent);
  color: var(--danger);
}

.task-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.task-name-line {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.task-name {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.target-chip {
  flex: none;
  font-size: 10.5px;
  font-weight: 600;
  padding: 1px 6px;
  border-radius: 4px;
  background: color-mix(in srgb, var(--primary) 12%, transparent);
  color: var(--primary);
}

.task-meta-line {
  font-size: 11.5px;
  color: var(--text-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  display: flex;
  align-items: center;
  gap: 4px;
}

.meta-strong {
  color: var(--text-primary);
  font-weight: 500;
}

.delta-badge {
  color: var(--success);
  font-weight: 600;
}

.meta-path {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.task-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.progress-badge {
  font-size: 11.5px;
  font-weight: 600;
  color: var(--primary);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}

.row-progress-track {
  height: 3px;
  width: 100%;
  background: color-mix(in srgb, var(--primary) 12%, transparent);
}

.row-progress-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--primary), var(--accent));
  transition: width 0.15s ease;
}

/* ---- 右侧参数检查器 ---- */
.inspector-pane {
  border-left: 1px solid var(--shell-divider);
  background: var(--surface-1);
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow: hidden;
}

.inspector-scroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.inspector-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--shell-divider);
}

.inspector-section:last-child {
  border-bottom: none;
  padding-bottom: 0;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.section-label {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-primary);
}

.section-sub {
  font-size: 11px;
  color: var(--text-secondary);
}

.format-pills {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 6px;
}

.fmt-pill {
  height: 32px;
  border-radius: var(--control-radius, 8px);
  border: 1px solid var(--shell-divider);
  background: var(--surface-2);
  color: var(--text-primary);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: border-color 0.15s ease, background 0.15s ease, color 0.15s ease;
}

.fmt-pill:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--primary) 50%, var(--shell-divider));
}

.fmt-pill.active {
  border-color: var(--primary);
  background: color-mix(in srgb, var(--primary) 14%, var(--surface-2));
  color: var(--primary);
}

.fmt-pill:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.segmented {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 3px;
  padding: 3px;
  border-radius: 9px;
  background: color-mix(in srgb, var(--text-secondary) 10%, transparent);
}

.seg-item {
  height: 28px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: background 0.15s ease, color 0.15s ease;
}

.seg-item.active {
  background: var(--surface-elevated);
  color: var(--primary);
  font-weight: 600;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
}

.seg-item:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.section-hint {
  margin: 0;
  font-size: 11.5px;
  color: var(--text-secondary);
  line-height: 1.4;
}

.section-hint.warn {
  color: var(--warning);
}

.dir-picker-btn {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 34px;
  padding: 0 10px;
  border-radius: var(--control-radius, 8px);
  border: 1px solid var(--shell-divider);
  background: var(--surface-2);
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
  text-align: left;
  transition: border-color 0.15s ease, color 0.15s ease;
}

.dir-picker-btn:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--primary) 45%, var(--shell-divider));
  color: var(--text-primary);
}

.dir-text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dir-arrow {
  font-size: 10px;
  opacity: 0.65;
}

.advanced-head {
  background: transparent;
  border: none;
  padding: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  color: var(--text-secondary);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.advanced-head:hover {
  color: var(--text-primary);
}

.advanced-head-left {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.mod-badge {
  font-size: 10.5px;
  font-weight: 500;
  padding: 1px 6px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--primary) 14%, transparent);
  color: var(--primary);
}

.advanced-body {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-top: 4px;
}

.adv-two-col {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.adv-field {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 11.5px;
  color: var(--text-secondary);
}

.adv-field select {
  height: 30px;
  padding: 0 8px;
  border-radius: var(--control-radius, 8px);
  border: 1px solid var(--shell-divider);
  background: var(--surface-2);
  color: var(--text-primary);
  font-size: 12px;
}

.checkbox-row {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--text-primary);
  cursor: pointer;
}

/* 固定底部操作栏 */
.inspector-footer {
  flex: none;
  padding: 12px 16px 14px;
  border-top: 1px solid var(--shell-divider);
  background: var(--surface-1);
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.footer-summary {
  font-size: 11.5px;
  color: var(--text-secondary);
  text-align: center;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.cta-btn {
  width: 100%;
  height: 40px;
  font-size: 13.5px;
  font-weight: 600;
}

/* ---- 通用按钮 & 控件 ---- */
.btn-primary,
.btn-secondary,
.btn-ghost,
.btn-danger {
  border-radius: var(--control-radius, 8px);
  padding: 0 14px;
  height: 34px;
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border: 1px solid transparent;
  transition: opacity 0.15s ease, background 0.15s ease, border-color 0.15s ease;
}

.btn-sm {
  height: 28px;
  padding: 0 10px;
  font-size: 12px;
}

.btn-xs {
  height: 24px;
  padding: 0 8px;
  font-size: 11.5px;
}

.btn-primary {
  background: var(--primary);
  color: #ffffff;
}

.btn-secondary {
  background: var(--surface-2);
  border-color: var(--shell-divider);
  color: var(--text-primary);
}

.btn-ghost {
  background: transparent;
  border-color: var(--shell-divider);
  color: var(--text-secondary);
}

.btn-ghost:hover:not(:disabled) {
  color: var(--text-primary);
  background: color-mix(in srgb, var(--text-secondary) 8%, transparent);
}

.btn-danger {
  background: var(--danger);
  color: #ffffff;
}

.btn-primary:disabled,
.btn-secondary:disabled,
.btn-ghost:disabled,
.btn-danger:disabled {
  opacity: 0.48;
  cursor: not-allowed;
}

.btn-link {
  background: transparent;
  border: none;
  padding: 0;
  color: var(--primary);
  font-size: 12px;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.btn-link.subtle {
  color: var(--text-secondary);
}

.btn-link.subtle:hover {
  color: var(--primary);
}

.btn-link.danger,
.btn-ghost.danger {
  color: var(--danger);
}

.icon-action-btn {
  width: 26px;
  height: 26px;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 12px;
}

.icon-action-btn:hover {
  background: color-mix(in srgb, var(--text-secondary) 12%, transparent);
  color: var(--text-primary);
}

.icon-action-btn.remove:hover {
  color: var(--danger);
}

kbd {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 10.5px;
  padding: 1px 5px;
  border-radius: 4px;
  background: rgba(255, 255, 255, 0.18);
  border: 1px solid rgba(255, 255, 255, 0.28);
}

.progress-bar {
  width: 100%;
  height: 6px;
  background: color-mix(in srgb, var(--text-secondary) 16%, transparent);
  border-radius: 999px;
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--primary), var(--accent));
  transition: width 0.15s ease;
}

.error-inline {
  color: var(--danger);
  font-size: 11.5px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* ---- 引擎设置模态框 ---- */
.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 9500;
  background: rgba(15, 23, 42, 0.55);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.modal-panel {
  width: min(520px, 100%);
  max-height: 86vh;
  overflow-y: auto;
  background: var(--bg-primary);
  color: var(--text-primary);
  border: 1px solid var(--shell-divider);
  border-radius: 12px;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.28);
  display: flex;
  flex-direction: column;
}

.modal-header {
  padding: 14px 18px;
  border-bottom: 1px solid var(--shell-divider);
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.modal-title-group {
  display: flex;
  align-items: center;
  gap: 8px;
}

.modal-title-group h3 {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
}

.modal-body {
  padding: 16px 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.engine-status-summary {
  padding: 10px 12px;
  border-radius: 8px;
  background: var(--surface-2);
  border: 1px solid var(--shell-divider);
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 12px;
}

.summary-row {
  display: flex;
  gap: 10px;
  align-items: baseline;
}

.summary-label {
  color: var(--text-secondary);
  flex-shrink: 0;
}

.summary-note {
  font-size: 11.5px;
  color: var(--text-secondary);
}

.mono-text {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  word-break: break-all;
}

.modal-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.modal-field label {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
}

.modal-field select,
.modal-field input {
  height: 34px;
  padding: 0 10px;
  border-radius: var(--control-radius, 8px);
  border: 1px solid var(--shell-divider);
  background: var(--surface-2);
  color: var(--text-primary);
  font-size: 12.5px;
}

.input-row,
.managed-box {
  display: flex;
  align-items: center;
  gap: 8px;
}

.input-row input,
.managed-box .mono-text {
  flex: 1;
  font-size: 12px;
}

.modal-dl-progress {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.install-hints {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  font-size: 11.5px;
  color: var(--text-secondary);
}

.install-hints code {
  background: var(--surface-2);
  border: 1px solid var(--shell-divider);
  padding: 2px 6px;
  border-radius: 5px;
  color: var(--text-primary);
}

.modal-footer {
  padding: 12px 18px;
  border-top: 1px solid var(--shell-divider);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.modal-footer-right {
  display: flex;
  gap: 8px;
}

.preview-modal-panel {
  width: min(920px, 92vw);
  height: min(620px, 84vh);
  background: var(--bg-primary);
  border: 1px solid var(--shell-divider);
  border-radius: 12px;
  box-shadow: 0 24px 64px rgba(0, 0, 0, 0.45);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.preview-modal-head {
  flex: none;
  height: 40px;
  padding: 0 12px 0 16px;
  border-bottom: 1px solid var(--shell-divider);
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.preview-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-primary);
}

.preview-player-wrap {
  flex: 1;
  min-height: 0;
  padding: 10px;
  background: #0b0d12;
}

/* ---- 窄屏回退 ---- */
@media (max-width: 820px) {
  .video-converter {
    overflow-y: auto;
  }

  .vc-workspace {
    grid-template-columns: 1fr;
    overflow: visible;
  }

  .stage-pane {
    overflow: visible;
  }

  .inspector-pane {
    border-left: none;
    border-top: 1px solid var(--shell-divider);
    overflow: visible;
  }

  .inspector-scroll {
    overflow: visible;
  }
}
</style>
