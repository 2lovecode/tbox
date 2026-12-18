<script lang="ts" setup>
import { ref, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PageHeader from '@/components/PageHeader.vue'
import { useToast } from '@/composables/useToast'

interface SpeedHistoryRecord {
  date: string
  download: number
  upload: number
  ping: number
  jitter: number
  endpoint: string
}

const HISTORY_KEY = 'tbox.speedtest.history'

function loadHistory(): SpeedHistoryRecord[] {
  try {
    const raw = localStorage.getItem(HISTORY_KEY)
    const parsed = raw ? JSON.parse(raw) : []
    return Array.isArray(parsed) ? parsed : []
  } catch {
    return []
  }
}

const toast = useToast()
const isTesting = ref(false)
const testProgress = ref(0)
const currentPhase = ref<'idle' | 'ping' | 'download' | 'upload'>('idle')
const downloadSpeed = ref(0)
const uploadSpeed = ref(0)
const ping = ref(0)
const jitter = ref(0)
const downloadBytesPreset = ref(10_000_000)
const customBaseUrl = ref('')
const testHistory = ref<SpeedHistoryRecord[]>(loadHistory())

let cancelled = false

function saveHistory() {
  try {
    localStorage.setItem(HISTORY_KEY, JSON.stringify(testHistory.value))
  } catch {
    /* ignore storage quota errors */
  }
}

function clearHistory() {
  testHistory.value = []
  saveHistory()
}

function getPhaseText(): string {
  switch (currentPhase.value) {
    case 'ping':
      return '正在采样真实延迟与抖动...'
    case 'download':
      return '正在进行流式下载测速...'
    case 'upload':
      return '正在进行上传带宽测速...'
    default:
      return ''
  }
}

function formatSpeed(mbps: number): string {
  if (!Number.isFinite(mbps) || mbps <= 0) return '0.00 Mbps'
  if (mbps >= 1000) return `${(mbps / 1000).toFixed(2)} Gbps`
  return `${mbps.toFixed(2)} Mbps`
}

async function startSpeedTest() {
  if (isTesting.value) return
  cancelled = false
  isTesting.value = true
  testProgress.value = 5
  downloadSpeed.value = 0
  uploadSpeed.value = 0
  ping.value = 0
  jitter.value = 0

  const customUrl = customBaseUrl.value.trim() || null

  try {
    currentPhase.value = 'ping'
    testProgress.value = 15
    const pingRes = await invoke<{
      ping_ms: number
      jitter_ms: number
      endpoint: string
    }>('speedtest_ping', { url: customUrl, samples: 5 })
    if (cancelled) return

    ping.value = pingRes.ping_ms
    jitter.value = pingRes.jitter_ms
    testProgress.value = 35

    currentPhase.value = 'download'
    const dlRes = await invoke<{ mbps: number; bytes: number; endpoint: string }>(
      'speedtest_download',
      { url: customUrl, bytes: downloadBytesPreset.value },
    )
    if (cancelled) return

    downloadSpeed.value = dlRes.mbps
    testProgress.value = 70

    currentPhase.value = 'upload'
    const ulRes = await invoke<{ mbps: number; bytes: number; endpoint: string }>(
      'speedtest_upload',
      { url: customUrl, bytes: 2_000_000 },
    )
    if (cancelled) return

    uploadSpeed.value = ulRes.mbps
    testProgress.value = 100

    testHistory.value.unshift({
      date: new Date().toLocaleString(),
      download: downloadSpeed.value,
      upload: uploadSpeed.value,
      ping: ping.value,
      jitter: jitter.value,
      endpoint: customUrl ?? 'Cloudflare Speed',
    })
    if (testHistory.value.length > 15) {
      testHistory.value.pop()
    }
    saveHistory()
    toast.success('网络测速完成')
  } catch (e) {
    if (!cancelled) {
      toast.error(`测速失败：${e instanceof Error ? e.message : String(e)}`)
    }
  } finally {
    isTesting.value = false
    currentPhase.value = 'idle'
  }
}

onUnmounted(() => {
  cancelled = true
})
</script>

<template>
  <div class="network-speed-test">
    <PageHeader
      title="网络测速"
      description="通过真实 HTTP 延迟采样、流式下载与上传测量当前网络带宽"
      :show-back="true"
    />

    <div class="config-bar">
      <div class="config-field">
        <label>下载测速体量</label>
        <select v-model.number="downloadBytesPreset" :disabled="isTesting">
          <option :value="5_000_000">5 MB（快速）</option>
          <option :value="10_000_000">10 MB（标准）</option>
          <option :value="25_000_000">25 MB（高精度）</option>
        </select>
      </div>
      <div class="config-field grow">
        <label>自定义测速端点（可选，留空默认 Cloudflare）</label>
        <input
          v-model="customBaseUrl"
          type="text"
          :disabled="isTesting"
          placeholder="https://speed.cloudflare.com/__down?bytes=10000000"
        />
      </div>
    </div>

    <div class="test-section">
      <button
        type="button"
        @click="startSpeedTest"
        :disabled="isTesting"
        class="test-btn"
      >
        <i class="fas" :class="isTesting ? 'fa-spinner fa-spin' : 'fa-play'"></i>
        {{ isTesting ? '测速中...' : '开始测速' }}
      </button>

      <div v-if="isTesting" class="progress-info">
        <div class="progress-bar">
          <div class="progress-fill" :style="{ width: testProgress + '%' }"></div>
        </div>
        <p class="progress-text">{{ getPhaseText() }} ({{ Math.round(testProgress) }}%)</p>
      </div>
    </div>

    <div class="results-grid">
      <div class="result-card">
        <div class="result-icon download">
          <i class="fas fa-download"></i>
        </div>
        <div class="result-content">
          <h3>下载速度</h3>
          <p class="result-value">{{ formatSpeed(downloadSpeed) }}</p>
        </div>
      </div>

      <div class="result-card">
        <div class="result-icon upload">
          <i class="fas fa-upload"></i>
        </div>
        <div class="result-content">
          <h3>上传速度</h3>
          <p class="result-value">{{ formatSpeed(uploadSpeed) }}</p>
        </div>
      </div>

      <div class="result-card">
        <div class="result-icon ping">
          <i class="fas fa-signal"></i>
        </div>
        <div class="result-content">
          <h3>延迟 (Ping)</h3>
          <p class="result-value">{{ ping.toFixed(0) }} ms</p>
        </div>
      </div>

      <div class="result-card">
        <div class="result-icon jitter">
          <i class="fas fa-wave-square"></i>
        </div>
        <div class="result-content">
          <h3>抖动 (Jitter)</h3>
          <p class="result-value">{{ jitter.toFixed(1) }} ms</p>
        </div>
      </div>
    </div>

    <div v-if="testHistory.length > 0" class="history-section">
      <div class="history-head">
        <h2>测试历史</h2>
        <button type="button" class="clear-btn" @click="clearHistory">清空历史</button>
      </div>
      <div class="history-list">
        <div
          v-for="(record, index) in testHistory"
          :key="index"
          class="history-item"
        >
          <div class="history-meta">
            <span class="history-date">{{ record.date }}</span>
            <span class="history-endpoint">{{ record.endpoint }}</span>
          </div>
          <div class="history-stats">
            <span class="stat">
              <i class="fas fa-download"></i>
              {{ formatSpeed(record.download) }}
            </span>
            <span class="stat">
              <i class="fas fa-upload"></i>
              {{ formatSpeed(record.upload) }}
            </span>
            <span class="stat">
              <i class="fas fa-signal"></i>
              {{ record.ping.toFixed(0) }} ms
            </span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.network-speed-test {
  height: 100%;
  overflow-y: auto;
  width: min(1400px, 100%);
  margin: 0 auto;
  padding: 20px;
  box-sizing: border-box;
}

.config-bar {
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
  margin-bottom: 18px;
  padding: 14px 16px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
}

.config-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.config-field.grow {
  flex: 1;
  min-width: 240px;
}

.config-field label {
  font-size: 12px;
  font-weight: 500;
  color: var(--text-secondary);
}

.config-field select,
.config-field input {
  padding: 8px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 13px;
}

.test-section {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 26px;
  box-shadow: var(--shadow);
  text-align: center;
  margin-bottom: 20px;
}

.test-btn {
  padding: 14px 36px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 999px;
  font-size: 16px;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 10px;
  transition: var(--transition);
}

.test-btn:hover:not(:disabled) {
  background: var(--secondary);
  transform: translateY(-1px);
}

.test-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.progress-info {
  margin-top: 18px;
}

.progress-bar {
  width: 100%;
  height: 8px;
  background: var(--bg-tertiary, var(--bg-secondary));
  border-radius: 4px;
  overflow: hidden;
  margin-bottom: 8px;
}

.progress-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--primary), var(--accent));
  transition: width 0.3s ease;
}

.progress-text {
  color: var(--text-secondary);
  font-size: 13px;
  margin: 0;
}

.results-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 16px;
  margin-bottom: 20px;
}

.result-card {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 20px;
  box-shadow: var(--shadow);
  display: flex;
  align-items: center;
  gap: 16px;
}

.result-icon {
  width: 52px;
  height: 52px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 22px;
  color: white;
  flex-shrink: 0;
}

.result-icon.download { background: linear-gradient(135deg, #4361ee, #4895ef); }
.result-icon.upload { background: linear-gradient(135deg, #2ec4b6, #06ffa5); }
.result-icon.ping { background: linear-gradient(135deg, #f72585, #b5179e); }
.result-icon.jitter { background: linear-gradient(135deg, #ff9e00, #ff5400); }

.result-content h3 {
  font-size: 13px;
  color: var(--text-secondary);
  margin: 0 0 4px 0;
}

.result-value {
  font-size: 22px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0;
}

.history-section {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 20px;
  box-shadow: var(--shadow);
}

.history-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 14px;
}

.history-head h2 {
  font-size: 16px;
  color: var(--text-primary);
  margin: 0;
}

.clear-btn {
  padding: 6px 12px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-secondary);
  font-size: 12px;
  cursor: pointer;
}

.history-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.history-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
  padding: 10px 14px;
  background: var(--bg-secondary);
  border-radius: 8px;
}

.history-meta {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.history-date {
  font-size: 13px;
  color: var(--text-primary);
}

.history-endpoint {
  font-size: 11px;
  color: var(--text-secondary);
}

.history-stats {
  display: flex;
  gap: 16px;
  flex-wrap: wrap;
}

.stat {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: var(--primary);
  font-weight: 500;
}
</style>
