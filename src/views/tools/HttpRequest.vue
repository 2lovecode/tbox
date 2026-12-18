<template>
  <div class="tool-container">
    <PageHeader
      title="HTTP 请求工具"
      description="支持 Query 参数同步、Header 预设、响应头查看、JSON 美化与请求历史"
      :show-back="true"
    />

    <div class="tool-content">
      <div class="request-section">
        <div class="request-line">
          <select v-model="requestMethod" class="method-select">
            <option>GET</option>
            <option>POST</option>
            <option>PUT</option>
            <option>DELETE</option>
            <option>PATCH</option>
            <option>HEAD</option>
          </select>
          <input
            v-model="requestUrl"
            type="text"
            placeholder="https://httpbin.org/anything"
            class="url-input"
            @blur="syncParamsFromUrl"
          />
          <div class="timeout-box" title="请求超时时间（秒）">
            <input v-model.number="timeoutSecs" type="number" min="1" max="120" class="timeout-input" />
            <span>s</span>
          </div>
          <button type="button" @click="sendRequest" :disabled="isSending" class="btn-send">
            <i class="fas" :class="isSending ? 'fa-spinner fa-spin' : 'fa-paper-plane'"></i>
            {{ isSending ? '发送中...' : '发送' }}
          </button>
        </div>

        <div class="req-tabs">
          <button
            type="button"
            :class="['req-tab', { active: reqTab === 'params' }]"
            @click="reqTab = 'params'"
          >
            Query Params ({{ queryParams.filter((p) => p.key.trim()).length }})
          </button>
          <button
            type="button"
            :class="['req-tab', { active: reqTab === 'headers' }]"
            @click="reqTab = 'headers'"
          >
            Headers ({{ headers.filter((h) => h.key.trim()).length }})
          </button>
          <button
            type="button"
            :class="['req-tab', { active: reqTab === 'body' }]"
            @click="reqTab = 'body'"
          >
            Body
          </button>
        </div>

        <!-- Query Params -->
        <div v-if="reqTab === 'params'" class="kv-panel">
          <div v-for="(param, index) in queryParams" :key="index" class="kv-row">
            <input v-model="param.key" placeholder="参数名" @input="syncUrlFromParams" />
            <input v-model="param.value" placeholder="参数值" @input="syncUrlFromParams" />
            <button type="button" @click="removeParam(index)" class="btn-remove" aria-label="删除">×</button>
          </div>
          <button type="button" @click="addParam" class="btn-add">+ 添加 Query 参数</button>
        </div>

        <!-- Headers -->
        <div v-if="reqTab === 'headers'" class="kv-panel">
          <div class="preset-row">
            <button type="button" class="preset-btn" @click="applyHeaderPreset('Content-Type', 'application/json')">
              + Content-Type: application/json
            </button>
            <button type="button" class="preset-btn" @click="applyHeaderPreset('Authorization', 'Bearer ')">
              + Authorization: Bearer
            </button>
            <button type="button" class="preset-btn" @click="applyHeaderPreset('Accept', 'application/json')">
              + Accept: application/json
            </button>
          </div>
          <div v-for="(header, index) in headers" :key="index" class="kv-row">
            <input v-model="header.key" placeholder="Header 名称" />
            <input v-model="header.value" placeholder="Header 值" />
            <button type="button" @click="removeHeader(index)" class="btn-remove" aria-label="删除">×</button>
          </div>
          <button type="button" @click="addHeader" class="btn-add">+ 添加 Header</button>
        </div>

        <!-- Body -->
        <div v-if="reqTab === 'body'" class="body-panel">
          <div class="body-actions">
            <button type="button" class="preset-btn" @click="formatRequestBody">格式化 JSON</button>
            <button type="button" class="preset-btn" @click="loadBodyExample">填充示例</button>
          </div>
          <textarea
            v-model="requestBody"
            class="body-textarea"
            placeholder='{"key": "value"}'
          ></textarea>
        </div>
      </div>

      <!-- 响应区域 -->
      <div class="response-section" v-if="response">
        <div class="response-header">
          <div class="response-info">
            <span class="status-badge" :class="getStatusClass(response.statusCode)">
              {{ response.statusCode }} {{ response.statusText }}
            </span>
            <span class="meta-chip">{{ response.duration }} ms</span>
            <span class="meta-chip">{{ responseByteSize }} bytes</span>
          </div>
          <div class="resp-controls">
            <button
              type="button"
              :class="['resp-tab', { active: respTab === 'body' }]"
              @click="respTab = 'body'"
            >
              响应体
            </button>
            <button
              type="button"
              :class="['resp-tab', { active: respTab === 'headers' }]"
              @click="respTab = 'headers'"
            >
              响应头 ({{ responseHeaderEntries.length }})
            </button>
            <button
              v-if="respTab === 'body' && isJsonResponse"
              type="button"
              class="preset-btn"
              @click="prettyResponse = !prettyResponse"
            >
              {{ prettyResponse ? '原始' : '美化 JSON' }}
            </button>
            <CopyButton
              :text="respTab === 'body' ? formattedResponseBody : formattedResponseHeaders"
              label="复制"
              variant="action"
            />
          </div>
        </div>

        <div v-if="respTab === 'body'" class="response-body">
          <pre>{{ formattedResponseBody }}</pre>
        </div>
        <div v-else class="headers-table-wrap">
          <table class="headers-table">
            <thead>
              <tr>
                <th>Header</th>
                <th>Value</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="[k, v] in responseHeaderEntries" :key="k">
                <td class="hdr-key">{{ k }}</td>
                <td class="hdr-val">{{ v }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- 请求历史 -->
      <div v-if="history.length > 0" class="history-section">
        <div class="history-head">
          <span>最近请求 ({{ history.length }})</span>
          <button type="button" class="preset-btn" @click="clearHistory">清空历史</button>
        </div>
        <div class="history-list">
          <button
            v-for="(item, idx) in history"
            :key="idx"
            type="button"
            class="history-item"
            @click="restoreHistory(item)"
          >
            <span class="hist-method">{{ item.method }}</span>
            <span class="hist-url">{{ item.url }}</span>
            <span class="hist-status">{{ item.statusCode }} · {{ item.duration }}ms</span>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PageHeader from '@/components/PageHeader.vue'
import CopyButton from '@/components/CopyButton.vue'
import { useToast } from '@/composables/useToast'
import { useClipboard } from '@/composables/useClipboard'
import { useToolShortcuts } from '@/composables/useToolShortcuts'

interface HttpResponseData {
  statusCode: number
  statusText: string
  headers: Record<string, string>
  body: string
  duration: number
}

interface HttpHistoryItem {
  method: string
  url: string
  headers: Array<{ key: string; value: string }>
  body: string
  statusCode: number
  duration: number
}

const HISTORY_KEY = 'tbox.http.history'

function loadHistory(): HttpHistoryItem[] {
  try {
    const raw = localStorage.getItem(HISTORY_KEY)
    const parsed = raw ? JSON.parse(raw) : []
    return Array.isArray(parsed) ? parsed : []
  } catch {
    return []
  }
}

const toast = useToast()
const { copy } = useClipboard()

const requestMethod = ref('GET')
const requestUrl = ref('')
const timeoutSecs = ref(30)
const reqTab = ref<'params' | 'headers' | 'body'>('headers')
const respTab = ref<'body' | 'headers'>('body')
const prettyResponse = ref(true)
const isSending = ref(false)

const queryParams = ref<Array<{ key: string; value: string }>>([])
const headers = ref<Array<{ key: string; value: string }>>([])
const requestBody = ref('')
const response = ref<HttpResponseData | null>(null)
const history = ref<HttpHistoryItem[]>(loadHistory())

useToolShortcuts(
  '/http-request',
  {
    run: () => { void sendRequest() },
    copy: () => {
      if (response.value) void copy(formattedResponseBody.value)
    },
    clear: () => {
      requestUrl.value = ''
      queryParams.value = []
      headers.value = []
      requestBody.value = ''
      response.value = null
    },
  },
  [
    { id: 'http-run', group: '工具', description: '发送请求', spec: { key: 'Enter', meta: true } },
    { id: 'http-copy', group: '结果', description: '复制响应体', spec: { key: 'C', meta: true, shift: true } },
    { id: 'http-clear', group: '工具', description: '清空请求与响应', spec: { key: 'L', meta: true } },
  ],
)

const isJsonResponse = computed(() => {
  if (!response.value?.body) return false
  try {
    JSON.parse(response.value.body)
    return true
  } catch {
    return false
  }
})

const formattedResponseBody = computed(() => {
  if (!response.value) return ''
  if (prettyResponse.value && isJsonResponse.value) {
    try {
      return JSON.stringify(JSON.parse(response.value.body), null, 2)
    } catch {
      return response.value.body
    }
  }
  return response.value.body
})

const responseHeaderEntries = computed(() =>
  Object.entries(response.value?.headers ?? {}).sort(([a], [b]) => a.localeCompare(b)),
)

const formattedResponseHeaders = computed(() =>
  responseHeaderEntries.value.map(([k, v]) => `${k}: ${v}`).join('\n'),
)

const responseByteSize = computed(() => {
  if (!response.value?.body) return 0
  return new TextEncoder().encode(response.value.body).length
})

function syncParamsFromUrl() {
  const raw = requestUrl.value.trim()
  if (!raw) return
  try {
    const u = new URL(raw)
    const entries: Array<{ key: string; value: string }> = []
    u.searchParams.forEach((value, key) => entries.push({ key, value }))
    queryParams.value = entries
  } catch {
    /* URL 尚未完整时不覆盖 */
  }
}

function syncUrlFromParams() {
  const raw = requestUrl.value.trim()
  if (!raw) return
  try {
    const u = new URL(raw)
    u.search = ''
    for (const p of queryParams.value) {
      if (p.key.trim()) u.searchParams.append(p.key.trim(), p.value)
    }
    requestUrl.value = u.toString()
  } catch {
    /* ignore */
  }
}

function addParam() {
  queryParams.value.push({ key: '', value: '' })
}

function removeParam(index: number) {
  queryParams.value.splice(index, 1)
  syncUrlFromParams()
}

function addHeader() {
  headers.value.push({ key: '', value: '' })
}

function removeHeader(index: number) {
  headers.value.splice(index, 1)
}

function applyHeaderPreset(key: string, value: string) {
  const existing = headers.value.find((h) => h.key.toLowerCase() === key.toLowerCase())
  if (existing) {
    existing.value = value
  } else {
    headers.value.push({ key, value })
  }
}

function formatRequestBody() {
  if (!requestBody.value.trim()) return
  try {
    requestBody.value = JSON.stringify(JSON.parse(requestBody.value), null, 2)
  } catch (e) {
    toast.error(`Body 不是有效 JSON：${e instanceof Error ? e.message : String(e)}`)
  }
}

function loadBodyExample() {
  requestBody.value = JSON.stringify({ name: 'tbox', version: 1, active: true }, null, 2)
}

function saveHistory() {
  try {
    localStorage.setItem(HISTORY_KEY, JSON.stringify(history.value))
  } catch {
    /* ignore */
  }
}

function clearHistory() {
  history.value = []
  saveHistory()
}

function restoreHistory(item: HttpHistoryItem) {
  requestMethod.value = item.method
  requestUrl.value = item.url
  headers.value = item.headers.map((h) => ({ ...h }))
  requestBody.value = item.body
  syncParamsFromUrl()
}

async function sendRequest() {
  if (!requestUrl.value.trim()) {
    toast.warning('请输入请求 URL')
    return
  }

  const headersObj: Record<string, string> = {}
  for (const h of headers.value) {
    if (h.key.trim()) headersObj[h.key.trim()] = h.value
  }

  isSending.value = true
  try {
    const result = await invoke<HttpResponseData>('http_request', {
      method: requestMethod.value,
      url: requestUrl.value.trim(),
      headers: headersObj,
      body: requestBody.value || null,
      timeout: timeoutSecs.value || 30,
    })
    response.value = result
    history.value.unshift({
      method: requestMethod.value,
      url: requestUrl.value.trim(),
      headers: headers.value.filter((h) => h.key.trim()).map((h) => ({ ...h })),
      body: requestBody.value,
      statusCode: result.statusCode,
      duration: result.duration,
    })
    if (history.value.length > 15) history.value.pop()
    saveHistory()
  } catch (e) {
    toast.error(`请求失败：${e instanceof Error ? e.message : String(e)}`)
  } finally {
    isSending.value = false
  }
}

function getStatusClass(statusCode: number) {
  if (statusCode >= 200 && statusCode < 300) return 'success'
  if (statusCode >= 300 && statusCode < 400) return 'redirect'
  if (statusCode >= 400 && statusCode < 500) return 'client-error'
  return 'server-error'
}
</script>

<style scoped>
.tool-container {
  height: 100%;
  overflow-y: auto;
  width: min(1400px, 100%);
  margin: 0 auto;
  padding: 20px;
  box-sizing: border-box;
}

.tool-content {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.request-section,
.response-section,
.history-section {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 20px;
  box-shadow: var(--shadow);
}

.request-line {
  display: flex;
  gap: 10px;
  align-items: center;
  flex-wrap: wrap;
}

.method-select {
  padding: 10px 14px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-weight: 600;
  font-size: 13px;
}

.url-input {
  flex: 1;
  min-width: 240px;
  padding: 10px 14px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 14px;
}

.timeout-box {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0 10px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-secondary);
  font-size: 13px;
}

.timeout-input {
  width: 44px;
  padding: 9px 2px;
  border: none;
  background: transparent;
  color: var(--text-primary);
  text-align: center;
  outline: none;
}

.btn-send {
  padding: 10px 22px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 8px;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.btn-send:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.req-tabs {
  display: flex;
  gap: 8px;
  margin: 16px 0 12px;
  border-bottom: 1px solid var(--shell-divider, var(--border-color));
  padding-bottom: 10px;
}

.req-tab,
.resp-tab {
  padding: 6px 14px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 13px;
  cursor: pointer;
}

.req-tab.active,
.resp-tab.active {
  background: color-mix(in srgb, var(--primary) 12%, transparent);
  color: var(--primary);
  font-weight: 600;
}

.kv-panel {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.preset-row,
.body-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  margin-bottom: 6px;
}

.preset-btn,
.btn-add {
  padding: 6px 12px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 12px;
  cursor: pointer;
  align-self: flex-start;
}

.preset-btn:hover,
.btn-add:hover {
  border-color: var(--primary);
  color: var(--primary);
}

.kv-row {
  display: flex;
  gap: 8px;
}

.kv-row input {
  flex: 1;
  padding: 8px 12px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 13px;
}

.btn-remove {
  width: 34px;
  background: color-mix(in srgb, var(--danger, #dc2626) 15%, transparent);
  color: var(--danger, #dc2626);
  border: none;
  border-radius: 6px;
  cursor: pointer;
  font-size: 16px;
}

.body-textarea {
  width: 100%;
  min-height: 150px;
  padding: 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  resize: vertical;
  background: var(--bg-secondary);
  color: var(--text-primary);
  box-sizing: border-box;
}

.response-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
  margin-bottom: 12px;
}

.response-info,
.resp-controls {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.status-badge {
  padding: 4px 10px;
  border-radius: 6px;
  font-weight: 600;
  font-size: 13px;
}

.status-badge.success { background: #10b981; color: white; }
.status-badge.redirect { background: #3b82f6; color: white; }
.status-badge.client-error { background: #f59e0b; color: white; }
.status-badge.server-error { background: #ef4444; color: white; }

.meta-chip {
  font-size: 12px;
  color: var(--text-secondary);
  background: var(--bg-secondary);
  padding: 4px 8px;
  border-radius: 6px;
}

.response-body {
  padding: 14px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  max-height: 440px;
  overflow: auto;
}

.response-body pre {
  margin: 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  color: var(--text-primary);
  white-space: pre-wrap;
  word-break: break-all;
}

.headers-table-wrap {
  max-height: 360px;
  overflow: auto;
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.headers-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 13px;
}

.headers-table th,
.headers-table td {
  padding: 8px 12px;
  border-bottom: 1px solid var(--border-color);
  text-align: left;
}

.headers-table th {
  background: var(--bg-secondary);
  color: var(--text-secondary);
  font-weight: 600;
}

.hdr-key {
  font-weight: 500;
  color: var(--primary);
  white-space: nowrap;
}

.hdr-val {
  color: var(--text-primary);
  word-break: break-all;
}

.history-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 10px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
}

.history-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.history-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  cursor: pointer;
  text-align: left;
}

.history-item:hover {
  border-color: var(--primary);
}

.hist-method {
  font-weight: 700;
  font-size: 12px;
  color: var(--primary);
  min-width: 52px;
}

.hist-url {
  flex: 1;
  font-size: 13px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.hist-status {
  font-size: 12px;
  color: var(--text-secondary);
}
</style>
