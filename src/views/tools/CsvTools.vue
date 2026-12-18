<template>
  <div class="tool-container">
    <PageHeader
      title="CSV 工具"
      description="CSV 与 JSON 互转（支持数值/布尔类型）、分隔符格式化与行列统计"
      :show-back="true"
    />

    <div class="tabs">
      <button
        v-for="tab in tabs"
        :key="tab.key"
        type="button"
        :class="['tab', { active: activeTab === tab.key }]"
        @click="activeTab = tab.key"
      >
        <i :class="tab.icon"></i> {{ tab.name }}
      </button>
    </div>

    <div class="tab-content">
      <ResizableSplit v-if="activeTab === 'to-json'" storage-key="csv-tools-to-json">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 CSV</span>
              <div class="pane-actions">
                <label class="chk"><input v-model="hasHeader" type="checkbox" /> 包含表头</label>
                <button type="button" class="btn-ghost" @click="loadSample('csv')">示例</button>
                <button type="button" class="btn-action" @click="csvToJson">CSV 转 JSON</button>
              </div>
            </div>
            <textarea v-model="csvInput" placeholder="输入 CSV 数据" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>JSON 结果</span>
              <CopyButton :text="jsonOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ jsonOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <ResizableSplit v-else-if="activeTab === 'from-json'" storage-key="csv-tools-from-json">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 JSON 数组</span>
              <div class="pane-actions">
                <label class="chk"><input v-model="includeHeader" type="checkbox" /> 包含表头</label>
                <button type="button" class="btn-ghost" @click="loadSample('json')">示例</button>
                <button type="button" class="btn-action" @click="jsonToCsv">JSON 转 CSV</button>
              </div>
            </div>
            <textarea v-model="jsonInput" placeholder="输入 JSON 数组" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>CSV 结果</span>
              <CopyButton :text="csvOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ csvOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <ResizableSplit v-else-if="activeTab === 'format'" storage-key="csv-tools-format">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 CSV 数据</span>
              <div class="pane-actions">
                <label class="chk">分隔符：<input v-model="delimiter" type="text" class="delim-input" maxlength="1" /></label>
                <button type="button" class="btn-action" @click="formatCsv">格式化</button>
              </div>
            </div>
            <textarea v-model="formatInput" placeholder="输入 CSV 数据" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>格式化结果</span>
              <CopyButton :text="formatOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ formatOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <div v-else class="stats-view">
        <textarea v-model="statsInput" placeholder="输入 CSV 数据" class="text-input"></textarea>
        <div class="pane-actions">
          <button type="button" @click="getCsvStats" class="btn-action">统计信息</button>
          <button type="button" @click="loadSample('stats')" class="btn-ghost">示例</button>
        </div>
        <div v-if="csvStats" class="stats-grid">
          <div class="stat-item"><span class="stat-label">列数</span><span class="stat-value">{{ csvStats.columns }}</span></div>
          <div class="stat-item"><span class="stat-label">行数</span><span class="stat-value">{{ csvStats.rows }}</span></div>
          <div class="stat-item"><span class="stat-label">总单元格</span><span class="stat-value">{{ csvStats.total_cells }}</span></div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PageHeader from '@/components/PageHeader.vue'
import CopyButton from '@/components/CopyButton.vue'
import ResizableSplit from '@/components/ResizableSplit.vue'
import { useToast } from '@/composables/useToast'
import { useClipboard } from '@/composables/useClipboard'
import { useToolShortcuts } from '@/composables/useToolShortcuts'

const toast = useToast()
const { copy } = useClipboard()
const activeTab = ref<'to-json' | 'from-json' | 'format' | 'stats'>('to-json')
const tabs = [
  { key: 'to-json' as const, name: 'CSV 转 JSON', icon: 'fas fa-exchange-alt' },
  { key: 'from-json' as const, name: 'JSON 转 CSV', icon: 'fas fa-exchange-alt' },
  { key: 'format' as const, name: '格式化', icon: 'fas fa-code' },
  { key: 'stats' as const, name: '统计', icon: 'fas fa-chart-bar' },
]

const csvInput = ref('')
const jsonOutput = ref('')
const hasHeader = ref(true)
const jsonInput = ref('')
const csvOutput = ref('')
const includeHeader = ref(true)
const formatInput = ref('')
const formatOutput = ref('')
const delimiter = ref(',')
const statsInput = ref('')
const csvStats = ref<any>(null)

useToolShortcuts(
  '/csv-tools',
  {
    run: () => {
      if (activeTab.value === 'to-json') void csvToJson()
      else if (activeTab.value === 'from-json') void jsonToCsv()
      else if (activeTab.value === 'format') void formatCsv()
      else void getCsvStats()
    },
    copy: () => {
      const out = activeTab.value === 'to-json' ? jsonOutput.value : activeTab.value === 'from-json' ? csvOutput.value : formatOutput.value
      if (out) void copy(out)
    },
  },
  [
    { id: 'csv-run', group: '工具', description: '执行当前操作', spec: { key: 'Enter', meta: true } },
    { id: 'csv-copy', group: '结果', description: '复制输出结果', spec: { key: 'C', meta: true, shift: true } },
  ],
)

function loadSample(kind: 'csv' | 'json' | 'stats') {
  const sampleCsv = 'name,age,role\nAlice,30,backend\nBob,28,qa'
  if (kind === 'csv') csvInput.value = sampleCsv
  else if (kind === 'stats') statsInput.value = sampleCsv
  else jsonInput.value = JSON.stringify([{ name: 'Alice', age: 30, active: true }, { name: 'Bob', age: 28, active: false }], null, 2)
}

async function csvToJson() {
  try {
    jsonOutput.value = await invoke<string>('csv_to_json', { input: csvInput.value, hasHeader: hasHeader.value })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function jsonToCsv() {
  try {
    csvOutput.value = await invoke<string>('json_to_csv', { input: jsonInput.value, hasHeader: includeHeader.value })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function formatCsv() {
  try {
    formatOutput.value = await invoke<string>('format_csv', { input: formatInput.value, delimiter: delimiter.value })
  } catch (e) {
    toast.error(`格式化失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function getCsvStats() {
  try {
    csvStats.value = await invoke('csv_stats', { input: statsInput.value })
  } catch (e) {
    toast.error(`统计失败：${e instanceof Error ? e.message : String(e)}`)
  }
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

.tabs {
  display: flex;
  gap: 10px;
  margin-bottom: 18px;
  flex-wrap: wrap;
}

.tab {
  padding: 10px 18px;
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 10px;
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-secondary);
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.tab.active {
  background: var(--primary);
  border-color: var(--primary);
  color: white;
}

.tab-content {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 20px;
  box-shadow: var(--shadow);
}

.pane-box {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.pane-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  font-size: 13px;
  color: var(--text-secondary);
}

.pane-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.chk {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 13px;
  color: var(--text-secondary);
}

.delim-input {
  width: 36px;
  padding: 4px 6px;
  text-align: center;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
}

.btn-action,
.btn-ghost {
  padding: 6px 14px;
  border-radius: 8px;
  font-size: 13px;
  cursor: pointer;
}

.btn-action {
  background: var(--primary);
  color: white;
  border: none;
  font-weight: 500;
}

.btn-ghost {
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
}

.pane-textarea,
.pane-output,
.text-input {
  flex: 1;
  min-height: 0;
  width: 100%;
  margin: 0;
  padding: 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  box-sizing: border-box;
  overflow: auto;
  resize: none;
  white-space: pre-wrap;
  word-break: break-all;
}

.text-input {
  min-height: 180px;
  resize: vertical;
  margin-bottom: 12px;
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 12px;
  margin-top: 14px;
}

.stat-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 14px;
  background: var(--bg-secondary);
  border-radius: 8px;
}

.stat-label {
  color: var(--text-secondary);
  font-weight: 500;
}

.stat-value {
  color: var(--primary);
  font-size: 18px;
  font-weight: 700;
}
</style>
