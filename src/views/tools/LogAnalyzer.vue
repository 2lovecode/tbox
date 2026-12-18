<template>
  <div class="tool-container">
    <PageHeader
      title="日志分析工具"
      description="支持本地日志文件导入、正则匹配、错误统计、过滤、级别分布、重复日志与综合报告"
      :show-back="true"
    />

    <div class="toolbar">
      <input
        ref="fileInputRef"
        type="file"
        accept=".log,.txt,.out,.json,text/*"
        style="display: none"
        @change="onLogFileChange"
      />
      <button type="button" class="btn-secondary" @click="fileInputRef?.click()">
        <i class="fas fa-file-upload"></i> 导入日志文件
      </button>
      <button type="button" class="btn-secondary" @click="loadSampleLogs">
        <i class="fas fa-code"></i> 加载示例日志
      </button>
      <button type="button" class="btn-secondary" @click="sharedLog = ''">
        <i class="fas fa-trash"></i> 清空
      </button>
    </div>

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
      <!-- 共享日志输入框 -->
      <textarea
        v-model="sharedLog"
        placeholder="粘贴或导入日志内容..."
        class="text-input"
      ></textarea>

      <!-- 正则分析 -->
      <div v-if="activeTab === 'analyze'" class="log-view">
        <div class="inline-row">
          <input v-model="analyzePattern" type="text" class="text-field grow" placeholder="正则表达式，例如 ERROR|WARN" />
          <button type="button" @click="analyzeLogs" class="btn-action">分析匹配</button>
        </div>
        <div v-if="analyzeResult" class="result">
          <div class="result-head">
            <span>匹配 {{ analyzeResult.total_matches }} 行（展示前 {{ Math.min(500, analyzeResult.matches.length) }} 行）</span>
            <CopyButton
              :text="analyzeResult.matches.slice(0, 500).map((m: any) => `${m.line}: ${m.content}`).join('\n')"
              label="复制匹配行"
              variant="action"
            />
          </div>
          <div class="matches-list">
            <div class="match-item" v-for="(match, i) in analyzeResult.matches.slice(0, 500)" :key="i">
              <span class="line-number">L{{ match.line }}</span>
              <span class="line-content">{{ match.content }}</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 错误统计 -->
      <div v-else-if="activeTab === 'errors'" class="log-view">
        <button type="button" @click="countErrors" class="btn-action">统计错误</button>
        <div v-if="errorResult" class="result">
          <div class="stats-summary">
            <span class="stat-pill error">总错误/异常行: {{ errorResult.total_errors }}</span>
          </div>
          <div v-if="errorResult.error_types?.length" class="error-types">
            <div class="error-type-item" v-for="(t, i) in errorResult.error_types" :key="i">
              <span class="error-name">{{ t[0] }}</span>
              <span class="error-count">{{ t[1] }} 次</span>
            </div>
          </div>
          <div v-if="errorResult.errors?.length" class="matches-list">
            <div class="match-item" v-for="(err, i) in errorResult.errors" :key="i">
              <span class="line-number">L{{ err.line }}</span>
              <span class="line-content">{{ err.content }}</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 日志过滤 -->
      <div v-else-if="activeTab === 'filter'" class="log-view">
        <div class="inline-row">
          <input v-model="filterKeyword" type="text" class="text-field grow" placeholder="关键词，例如 ERROR" />
          <label class="chk"><input v-model="filterCaseSensitive" type="checkbox" /> 区分大小写</label>
          <label class="chk"><input v-model="filterInvert" type="checkbox" /> 反向匹配</label>
          <button type="button" @click="filterLogs" class="btn-action">过滤</button>
        </div>
        <div v-if="filterOutput" class="result">
          <div class="result-head">
            <span>过滤结果</span>
            <CopyButton :text="filterOutput" label="复制结果" variant="action" />
          </div>
          <pre>{{ filterOutput }}</pre>
        </div>
      </div>

      <!-- 日志级别 -->
      <div v-else-if="activeTab === 'levels'" class="log-view">
        <button type="button" @click="extractLevels" class="btn-action">提取级别分布</button>
        <div v-if="levelResult" class="levels-grid">
          <div class="level-item" v-for="(count, level) in levelResult.levels" :key="level">
            <span class="level-badge" :class="String(level).toLowerCase()">{{ level }}</span>
            <span class="level-count">{{ count }} 次</span>
          </div>
        </div>
      </div>

      <!-- 重复日志 -->
      <div v-else-if="activeTab === 'duplicates'" class="log-view">
        <button type="button" @click="findDuplicates" class="btn-action">查找重复日志</button>
        <div v-if="duplicateResult" class="result">
          <div v-if="duplicateResult.duplicates.length === 0" class="empty-tip">未发现重复日志行</div>
          <div v-else class="matches-list">
            <div class="match-item" v-for="(dup, i) in duplicateResult.duplicates" :key="i">
              <span class="line-number">{{ dup.count }}x</span>
              <span class="line-content">{{ dup.content }}</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 综合报告 -->
      <div v-else class="log-view">
        <button type="button" @click="generateReport" class="btn-action">生成综合报告</button>
        <div v-if="reportResult" class="result">
          <div class="report-cards">
            <div class="report-card">
              <span>总行数</span>
              <strong>{{ reportResult.total_lines }}</strong>
            </div>
            <div class="report-card">
              <span>已识别级别数</span>
              <strong>{{ reportResult.levels?.total ?? 0 }}</strong>
            </div>
            <div class="report-card">
              <span>错误/异常行数</span>
              <strong>{{ reportResult.errors?.total_errors ?? 0 }}</strong>
            </div>
          </div>
          <div class="levels-grid" v-if="reportResult.levels?.levels">
            <div class="level-item" v-for="(count, level) in reportResult.levels.levels" :key="level">
              <span class="level-badge" :class="String(level).toLowerCase()">{{ level }}</span>
              <span class="level-count">{{ count }} 次</span>
            </div>
          </div>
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
import { useToast } from '@/composables/useToast'
import { useToolShortcuts } from '@/composables/useToolShortcuts'

const toast = useToast()
const fileInputRef = ref<HTMLInputElement | null>(null)
const activeTab = ref<'analyze' | 'errors' | 'filter' | 'levels' | 'duplicates' | 'report'>('analyze')
const tabs = [
  { key: 'analyze' as const, name: '正则分析', icon: 'fas fa-search' },
  { key: 'errors' as const, name: '错误统计', icon: 'fas fa-exclamation-triangle' },
  { key: 'filter' as const, name: '过滤', icon: 'fas fa-filter' },
  { key: 'levels' as const, name: '日志级别', icon: 'fas fa-layer-group' },
  { key: 'duplicates' as const, name: '重复日志', icon: 'fas fa-clone' },
  { key: 'report' as const, name: '综合报告', icon: 'fas fa-chart-pie' },
]

const sharedLog = ref('')
const analyzePattern = ref('ERROR|WARN')
const analyzeResult = ref<any>(null)
const errorResult = ref<any>(null)
const filterKeyword = ref('ERROR')
const filterCaseSensitive = ref(false)
const filterInvert = ref(false)
const filterOutput = ref('')
const levelResult = ref<any>(null)
const duplicateResult = ref<{ duplicates: Array<{ content: string; count: number }> } | null>(null)
const reportResult = ref<any>(null)

useToolShortcuts(
  '/log-analyzer',
  {
    run: () => {
      if (activeTab.value === 'analyze') void analyzeLogs()
      else if (activeTab.value === 'errors') void countErrors()
      else if (activeTab.value === 'filter') void filterLogs()
      else if (activeTab.value === 'levels') void extractLevels()
      else if (activeTab.value === 'duplicates') void findDuplicates()
      else void generateReport()
    },
  },
  [{ id: 'log-run', group: '工具', description: '执行当前分析', spec: { key: 'Enter', meta: true } }],
)

function onLogFileChange(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0]
  if (!file) return
  const reader = new FileReader()
  reader.onload = () => {
    sharedLog.value = String(reader.result ?? '')
    toast.success(`已导入 ${file.name}`)
  }
  reader.readAsText(file)
}

function loadSampleLogs() {
  sharedLog.value = [
    '2026-12-18 10:00:01 INFO  [main] Server started on :8080',
    '2026-12-18 10:00:05 DEBUG [db] Pool initialized (size=10)',
    '2026-12-18 10:00:09 WARN  [cache] Redis latency high: 185ms',
    '2026-12-18 10:00:12 ERROR [auth] NullPointerException: missing session token',
    '2026-12-18 10:00:14 ERROR [auth] NullPointerException: missing session token',
    '2026-12-18 10:00:20 INFO  [http] GET /api/health 200 3ms',
  ].join('\n')
}

async function analyzeLogs() {
  try {
    analyzeResult.value = await invoke('analyze_logs', {
      logContent: sharedLog.value,
      pattern: analyzePattern.value,
    })
  } catch (e) {
    toast.error(`分析失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function countErrors() {
  try {
    errorResult.value = await invoke('count_errors', { logContent: sharedLog.value })
  } catch (e) {
    toast.error(`统计失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function filterLogs() {
  try {
    filterOutput.value = await invoke<string>('filter_logs', {
      logContent: sharedLog.value,
      keyword: filterKeyword.value,
      caseSensitive: filterCaseSensitive.value,
      invert: filterInvert.value,
    })
  } catch (e) {
    toast.error(`过滤失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function extractLevels() {
  try {
    levelResult.value = await invoke('extract_log_levels', { logContent: sharedLog.value })
  } catch (e) {
    toast.error(`提取失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function findDuplicates() {
  try {
    duplicateResult.value = await invoke('find_duplicate_logs', { logContent: sharedLog.value })
  } catch (e) {
    toast.error(`查找失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function generateReport() {
  try {
    reportResult.value = await invoke('generate_log_report', { logContent: sharedLog.value })
  } catch (e) {
    toast.error(`生成报告失败：${e instanceof Error ? e.message : String(e)}`)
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

.toolbar {
  display: flex;
  gap: 10px;
  margin-bottom: 14px;
  flex-wrap: wrap;
}

.tabs {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
  flex-wrap: wrap;
}

.tab {
  padding: 9px 16px;
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 10px;
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-secondary);
  font-size: 13.5px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 7px;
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
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.text-input {
  width: 100%;
  min-height: 170px;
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

.inline-row {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  margin-bottom: 12px;
}

.grow {
  flex: 1;
  min-width: 200px;
}

.text-field {
  padding: 9px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 13px;
}

.chk {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 13px;
  color: var(--text-secondary);
}

.btn-action,
.btn-secondary {
  padding: 9px 16px;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.btn-action {
  background: var(--primary);
  color: white;
  border: none;
}

.btn-secondary {
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-primary);
  border: 1px solid var(--border-color);
}

.result {
  margin-top: 12px;
  padding: 14px;
  background: var(--bg-secondary);
  border-radius: 8px;
}

.result-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 10px;
  font-size: 13px;
  color: var(--text-secondary);
}

.result pre {
  margin: 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12.5px;
  color: var(--text-primary);
  white-space: pre-wrap;
  max-height: 360px;
  overflow: auto;
}

.matches-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 360px;
  overflow-y: auto;
}

.match-item {
  display: flex;
  gap: 10px;
  padding: 7px 10px;
  background: var(--surface-elevated, var(--bg-primary));
  border-radius: 6px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12.5px;
}

.line-number {
  color: var(--primary);
  font-weight: 600;
  min-width: 44px;
}

.line-content {
  color: var(--text-primary);
  word-break: break-all;
}

.stats-summary,
.error-types {
  margin-bottom: 10px;
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.stat-pill.error,
.error-type-item {
  padding: 6px 12px;
  border-radius: 6px;
  background: color-mix(in srgb, var(--danger, #dc2626) 14%, transparent);
  color: var(--danger, #dc2626);
  font-size: 13px;
  font-weight: 600;
  display: inline-flex;
  gap: 8px;
}

.levels-grid,
.report-cards {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 12px;
  margin-top: 12px;
}

.level-item,
.report-card {
  padding: 12px 14px;
  background: var(--bg-secondary);
  border-radius: 8px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  color: var(--text-primary);
}

.level-badge {
  padding: 3px 10px;
  border-radius: 6px;
  font-weight: 700;
  font-size: 12px;
}

.level-badge.error { background: #ef4444; color: white; }
.level-badge.warn { background: #f59e0b; color: white; }
.level-badge.info { background: #3b82f6; color: white; }
.level-badge.debug { background: #6b7280; color: white; }
.level-badge.trace { background: #8b5cf6; color: white; }

.empty-tip {
  color: var(--text-secondary);
  font-size: 13px;
}
</style>
