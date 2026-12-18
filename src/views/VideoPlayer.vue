<script lang="ts" setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import { type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import VideoPlayerSurface, { type PlaybackSession } from '@/components/VideoPlayerSurface.vue'
import { useToast } from '@/composables/useToast'

defineOptions({ name: 'VideoPlayer' })

interface PlaylistItem {
  id: string
  path: string
  name: string
  durationSecs: number | null
  modeLabel: string | null
}

const route = useRoute()
const router = useRouter()
const toast = useToast()

const playlist = ref<PlaylistItem[]>([])
const activeId = ref<string | null>(null)
const showPlaylist = ref(false)
const isDragOver = ref(false)
const showManualPath = ref(false)
const manualPathInput = ref('')
const manualInputRef = ref<HTMLInputElement | null>(null)

const activeItem = computed(() => playlist.value.find((i) => i.id === activeId.value) ?? null)

function goBack() {
  if (window.history.length > 1) {
    router.back()
  } else {
    void router.push('/')
  }
}

function extractName(path: string): string {
  const parts = path.split(/[/\\]/)
  return parts[parts.length - 1] || path
}

function formatDuration(secs: number | null): string {
  if (secs === null || !Number.isFinite(secs) || secs <= 0) return ''
  const s = Math.floor(secs)
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const rem = s % 60
  if (h > 0) return `${h}:${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`
  return `${String(m).padStart(2, '0')}:${String(rem).padStart(2, '0')}`
}

function addPaths(paths: string[], selectFirst = true) {
  const cleaned = paths.map((p) => p.trim()).filter(Boolean)
  if (!cleaned.length) return

  let firstAddedId: string | null = null
  for (const p of cleaned) {
    const existing = playlist.value.find((i) => i.path === p)
    if (existing) {
      if (!firstAddedId) firstAddedId = existing.id
      continue
    }
    const id = `vp_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`
    playlist.value.push({
      id,
      path: p,
      name: extractName(p),
      durationSecs: null,
      modeLabel: null,
    })
    if (!firstAddedId) firstAddedId = id
  }

  if (playlist.value.length > 1) {
    showPlaylist.value = true
  }
  if ((selectFirst || !activeId.value) && firstAddedId) {
    activeId.value = firstAddedId
  }
}

async function pickMediaFiles() {
  try {
    const files = await invoke<string[]>('pick_playable_media_files')
    if (files.length) {
      addPaths(files, true)
    }
  } catch (e) {
    toast.error(`打开文件失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

function toggleManualPath() {
  showManualPath.value = !showManualPath.value
  if (showManualPath.value) {
    void nextTick(() => {
      manualInputRef.value?.focus()
    })
  }
}

function submitManualPath() {
  const raw = manualPathInput.value.trim()
  if (!raw) return
  manualPathInput.value = ''
  showManualPath.value = false
  addPaths([raw], true)
}

function removeFromPlaylist(id: string) {
  const idx = playlist.value.findIndex((i) => i.id === id)
  if (idx === -1) return
  playlist.value.splice(idx, 1)
  if (activeId.value === id) {
    const next = playlist.value[idx] ?? playlist.value[idx - 1] ?? null
    activeId.value = next ? next.id : null
  }
}

function clearPlaylist() {
  playlist.value = []
  activeId.value = null
}

function onSessionReady(s: PlaybackSession) {
  const item = playlist.value.find((i) => i.path === s.path)
  if (!item) return
  item.name = s.fileName
  item.durationSecs = s.probe.durationSecs
  item.modeLabel = s.mode === 'direct' ? '直放' : s.mode === 'remux' ? '无损' : '转码'
}

function onMediaEnded() {
  if (playlist.value.length <= 1 || !activeId.value) return
  const idx = playlist.value.findIndex((i) => i.id === activeId.value)
  if (idx >= 0 && idx + 1 < playlist.value.length) {
    activeId.value = playlist.value[idx + 1].id
  }
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape' && showManualPath.value) {
    e.preventDefault()
    showManualPath.value = false
    return
  }
  const target = e.target as HTMLElement | null
  const tag = target?.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'o') {
    e.preventDefault()
    void pickMediaFiles()
  }
}

let unlistenDrag: UnlistenFn | null = null

watch(
  () => route.query.path,
  (q) => {
    if (typeof q === 'string' && q.trim()) {
      addPaths([q], true)
    }
  },
  { immediate: true },
)

onMounted(async () => {
  window.addEventListener('keydown', onKeydown)
  try {
    unlistenDrag = await getCurrentWebview().onDragDropEvent((event) => {
      const p = event.payload
      if (p.type === 'enter' || p.type === 'over') {
        isDragOver.value = true
      } else if (p.type === 'leave') {
        isDragOver.value = false
      } else if (p.type === 'drop') {
        isDragOver.value = false
        if (p.paths?.length) {
          addPaths(p.paths, true)
        }
      }
    })
  } catch {
    // 忽略纯浏览器预览无 WebView 拖拽
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown)
  if (unlistenDrag) {
    unlistenDrag()
    unlistenDrag = null
  }
})
</script>

<template>
  <div class="video-player-page">
    <!-- 顶部紧凑工具栏 -->
    <header class="vp-topbar">
      <div class="vp-topbar-left">
        <button type="button" class="back-btn" aria-label="返回" @click="goBack">
          <i class="fas fa-arrow-left" aria-hidden="true"></i>
          <span>返回</span>
        </button>
        <h1>视频播放器</h1>
        <span v-if="activeItem" class="vp-current-name" :title="activeItem.path">{{ activeItem.name }}</span>
      </div>

      <div class="vp-topbar-actions">
        <button type="button" class="btn-primary btn-sm" @click="pickMediaFiles">
          <i class="fas fa-folder-open"></i>
          打开视频
          <kbd>⌘O</kbd>
        </button>
        <button
          v-if="playlist.length > 0"
          type="button"
          class="btn-ghost btn-sm"
          :class="{ active: showPlaylist }"
          @click="showPlaylist = !showPlaylist"
        >
          <i class="fas fa-list"></i>
          列表 ({{ playlist.length }})
        </button>
      </div>
    </header>

    <!-- 主体区 -->
    <div class="vp-body">
      <section class="vp-stage">
        <div v-if="isDragOver" class="drag-overlay">
          <i class="fas fa-cloud-arrow-up"></i>
          <p>松开即可添加到播放列表</p>
        </div>

        <!-- 空态 -->
        <div v-if="!activeItem" class="empty-stage">
          <div class="empty-card" @click="pickMediaFiles">
            <div class="empty-icon">
              <i class="fas fa-circle-play"></i>
            </div>
            <h2>打开本地视频或音频</h2>
            <p class="empty-sub">
              MP4 / MOV / M4V / MP3 / M4A 原生秒开直放；MKV / AVI / FLV / WMV / TS 自动借助 FFmpeg 实时兼容播放
            </p>
            <button type="button" class="btn-primary" @click.stop="pickMediaFiles">
              <i class="fas fa-plus"></i>
              选择媒体文件
              <kbd>⌘O</kbd>
            </button>
          </div>

          <div class="manual-wrap">
            <button v-if="!showManualPath" type="button" class="btn-link subtle" @click="toggleManualPath">
              或粘贴本地文件路径…
            </button>
            <div v-else class="manual-bar">
              <input
                ref="manualInputRef"
                v-model="manualPathInput"
                type="text"
                placeholder="输入或粘贴本地视频路径，按 Enter 播放…"
                @keyup.enter="submitManualPath"
              />
              <button type="button" class="btn-secondary btn-sm" :disabled="!manualPathInput.trim()" @click="submitManualPath">
                播放
              </button>
              <button type="button" class="btn-ghost btn-sm" @click="showManualPath = false">收起</button>
            </div>
          </div>
        </div>

        <!-- 播放舞台 -->
        <VideoPlayerSurface
          v-else
          :file-path="activeItem.path"
          :autoplay="true"
          :active="true"
          @session-ready="onSessionReady"
          @ended="onMediaEnded"
        />
      </section>

      <!-- 可折叠右侧播放列表 -->
      <aside v-if="showPlaylist && playlist.length > 0" class="playlist-pane">
        <div class="playlist-head">
          <span>播放列表 ({{ playlist.length }})</span>
          <button type="button" class="btn-link danger" @click="clearPlaylist">清空</button>
        </div>
        <div class="playlist-items">
          <div
            v-for="item in playlist"
            :key="item.id"
            class="pl-item"
            :class="{ active: item.id === activeId }"
            @click="activeId = item.id"
          >
            <i class="fas" :class="item.id === activeId ? 'fa-volume-high pl-icon active' : 'fa-film pl-icon'"></i>
            <div class="pl-meta">
              <div class="pl-name" :title="item.path">{{ item.name }}</div>
              <div class="pl-sub">
                <span v-if="item.durationSecs">{{ formatDuration(item.durationSecs) }}</span>
                <span v-if="item.modeLabel"> · {{ item.modeLabel }}</span>
              </div>
            </div>
            <button
              type="button"
              class="pl-remove"
              title="移除"
              @click.stop="removeFromPlaylist(item.id)"
            >
              <i class="fas fa-times"></i>
            </button>
          </div>
        </div>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.video-player-page {
  height: 100%;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  width: 100%;
  color: var(--text-primary);
}

.vp-topbar {
  flex: none;
  height: 48px;
  padding: 0 var(--shell-gutter, 16px);
  border-bottom: 1px solid var(--shell-divider);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.vp-topbar-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.vp-topbar-left h1 {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  white-space: nowrap;
}

.vp-current-name {
  font-size: 12.5px;
  color: var(--text-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.vp-topbar-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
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
}

.back-btn:hover {
  background: color-mix(in srgb, var(--bg-tertiary) 35%, transparent);
  color: var(--text-primary);
}

.vp-body {
  flex: 1;
  min-height: 0;
  display: flex;
  overflow: hidden;
}

.vp-stage {
  position: relative;
  flex: 1;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.drag-overlay {
  position: absolute;
  inset: 12px;
  z-index: 30;
  border-radius: 12px;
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

.empty-stage {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 20px;
  gap: 14px;
}

.empty-card {
  width: min(480px, 100%);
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
  font-size: 24px;
}

.empty-card h2 {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
}

.empty-sub {
  margin: 0 0 8px;
  font-size: 12.5px;
  color: var(--text-secondary);
  line-height: 1.5;
}

.manual-wrap {
  width: min(480px, 100%);
  display: flex;
  justify-content: center;
}

.manual-bar {
  width: 100%;
  display: flex;
  gap: 8px;
}

.manual-bar input {
  flex: 1;
  height: 32px;
  padding: 0 10px;
  border-radius: var(--control-radius, 8px);
  border: 1px solid var(--shell-divider);
  background: var(--surface-2);
  color: var(--text-primary);
  font-size: 12.5px;
}

/* 播放列表侧栏 */
.playlist-pane {
  width: 280px;
  flex-shrink: 0;
  border-left: 1px solid var(--shell-divider);
  background: var(--surface-1);
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.playlist-head {
  flex: none;
  padding: 12px 14px;
  border-bottom: 1px solid var(--shell-divider);
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 12.5px;
  font-weight: 600;
}

.playlist-items {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.pl-item {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 8px 10px;
  border-radius: 8px;
  cursor: pointer;
  transition: background 0.15s ease;
}

.pl-item:hover {
  background: var(--surface-2);
}

.pl-item.active {
  background: color-mix(in srgb, var(--primary) 12%, var(--surface-2));
}

.pl-icon {
  font-size: 13px;
  color: var(--text-secondary);
  flex-shrink: 0;
}

.pl-icon.active {
  color: var(--primary);
}

.pl-meta {
  flex: 1;
  min-width: 0;
}

.pl-name {
  font-size: 12.5px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.pl-sub {
  font-size: 11px;
  color: var(--text-secondary);
  margin-top: 2px;
}

.pl-remove {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  cursor: pointer;
  padding: 4px;
  opacity: 0.7;
}

.pl-remove:hover {
  opacity: 1;
  color: var(--danger);
}

.btn-primary,
.btn-secondary,
.btn-ghost {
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
}

.btn-sm {
  height: 28px;
  padding: 0 10px;
  font-size: 12px;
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

.btn-ghost.active {
  border-color: var(--primary);
  color: var(--primary);
}

.btn-link {
  background: transparent;
  border: none;
  padding: 0;
  color: var(--primary);
  font-size: 12px;
  cursor: pointer;
}

.btn-link.subtle {
  color: var(--text-secondary);
}

.btn-link.danger {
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

@media (max-width: 820px) {
  .vp-body {
    flex-direction: column;
  }

  .playlist-pane {
    width: 100%;
    height: 180px;
    border-left: none;
    border-top: 1px solid var(--shell-divider);
  }
}
</style>
