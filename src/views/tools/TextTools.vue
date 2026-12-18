<template>
  <div class="tool-container">
    <PageHeader
      title="文本处理工具"
      description="行级对比、去重、排序与反转、命名/大小写转换与文本统计"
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
      <!-- 文本对比 -->
      <div v-if="activeTab === 'compare'" class="compare-view">
        <div class="inputs-grid">
          <textarea v-model="compare.text1" placeholder="输入原始文本 1" class="text-input"></textarea>
          <textarea v-model="compare.text2" placeholder="输入目标文本 2" class="text-input"></textarea>
        </div>
        <div class="action-bar">
          <button type="button" @click="doCompare" class="btn-action">开始对比</button>
          <button type="button" @click="loadCompareExample" class="btn-ghost">示例</button>
        </div>

        <div v-if="compareResult" class="diff-section">
          <div class="diff-stats">
            <span class="stat-badge add">新增 {{ compareResult.added.length }}</span>
            <span class="stat-badge del">删除 {{ compareResult.removed.length }}</span>
            <span class="stat-badge mod">修改 {{ compareResult.modified.length }}</span>
            <span class="stat-badge same">未变 {{ compareResult.unchanged.length }}</span>
          </div>
          <div class="diff-list">
            <div v-for="([ln, oldTxt, newTxt], i) in compareResult.modified" :key="`m-${i}`" class="diff-row mod">
              <span class="diff-ln">L{{ ln }}</span>
              <span class="diff-txt">- {{ oldTxt }} → + {{ newTxt }}</span>
            </div>
            <div v-for="([ln, txt], i) in compareResult.added" :key="`a-${i}`" class="diff-row add">
              <span class="diff-ln">+L{{ ln }}</span>
              <span class="diff-txt">{{ txt }}</span>
            </div>
            <div v-for="([ln, txt], i) in compareResult.removed" :key="`r-${i}`" class="diff-row del">
              <span class="diff-ln">-L{{ ln }}</span>
              <span class="diff-txt">{{ txt }}</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 去重 -->
      <ResizableSplit v-else-if="activeTab === 'dedup'" storage-key="text-tools-dedup">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入文本（每行一条）</span>
              <div class="pane-actions">
                <label class="chk"><input type="checkbox" v-model="dedupIgnoreCase" /> 忽略大小写</label>
                <button type="button" @click="doDedup" class="btn-action btn-sm">去重</button>
              </div>
            </div>
            <textarea v-model="dedupText" placeholder="输入多行文本..." class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>结果（{{ dedupLineDiff }}）</span>
              <CopyButton :text="dedupResult" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ dedupResult }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <!-- 排序与反转 -->
      <ResizableSplit v-else-if="activeTab === 'sort'" storage-key="text-tools-sort">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入文本</span>
              <div class="pane-actions">
                <select v-model="sortOrder" class="select-sm">
                  <option value="asc">升序</option>
                  <option value="desc">降序</option>
                </select>
                <label class="chk"><input type="checkbox" v-model="sortIgnoreCase" /> 忽略大小写</label>
                <button type="button" @click="doSort" class="btn-action btn-sm">排序</button>
                <button type="button" @click="doReverse('line')" class="btn-ghost btn-sm">行反转</button>
                <button type="button" @click="doReverse('char')" class="btn-ghost btn-sm">字符反转</button>
              </div>
            </div>
            <textarea v-model="sortText" placeholder="输入多行文本..." class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>处理结果</span>
              <CopyButton :text="sortResult" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ sortResult }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <!-- 命名与大小写 -->
      <ResizableSplit v-else-if="activeTab === 'naming'" storage-key="text-tools-naming">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入标识符或文本</span>
              <div class="pane-actions">
                <select v-model="namingFrom" class="select-sm">
                  <option value="camelCase">camelCase</option>
                  <option value="snake_case">snake_case</option>
                  <option value="kebab-case">kebab-case</option>
                  <option value="PascalCase">PascalCase</option>
                </select>
                <span>→</span>
                <select v-model="namingTo" class="select-sm">
                  <option value="snake_case">snake_case</option>
                  <option value="camelCase">camelCase</option>
                  <option value="kebab-case">kebab-case</option>
                  <option value="PascalCase">PascalCase</option>
                </select>
                <button type="button" @click="doNaming" class="btn-action btn-sm">命名转换</button>
                <button type="button" @click="doCase('upper')" class="btn-ghost btn-sm">全大写</button>
                <button type="button" @click="doCase('lower')" class="btn-ghost btn-sm">全小写</button>
                <button type="button" @click="doCase('title')" class="btn-ghost btn-sm">词首大写</button>
              </div>
            </div>
            <textarea v-model="namingInput" placeholder="例如 userProfileName" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>转换结果</span>
              <CopyButton :text="namingOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ namingOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <!-- 文本统计 -->
      <div v-else class="stats-view">
        <textarea
          v-model="statsText"
          placeholder="输入任意文本以统计行数、词数、字符数、字节数与中文字符数..."
          class="text-input"
          @input="doStats"
        ></textarea>
        <div class="action-bar">
          <button type="button" @click="doStats" class="btn-action">立即统计</button>
        </div>
        <div v-if="textStats" class="stats-grid">
          <div class="stat-card"><span class="stat-label">行数</span><span class="stat-value">{{ textStats.lines }}</span></div>
          <div class="stat-card"><span class="stat-label">字符数</span><span class="stat-value">{{ textStats.chars }}</span></div>
          <div class="stat-card"><span class="stat-label">字节数</span><span class="stat-value">{{ textStats.bytes }}</span></div>
          <div class="stat-card"><span class="stat-label">单词数</span><span class="stat-value">{{ textStats.words }}</span></div>
          <div class="stat-card"><span class="stat-label">中文字符</span><span class="stat-value">{{ textStats.chineseChars }}</span></div>
          <div class="stat-card"><span class="stat-label">空白字符</span><span class="stat-value">{{ textStats.whitespace }}</span></div>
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
import ResizableSplit from '@/components/ResizableSplit.vue'
import { useToast } from '@/composables/useToast'
import { useToolShortcuts } from '@/composables/useToolShortcuts'

interface CompareResult {
  added: Array<[number, string]>
  removed: Array<[number, string]>
  modified: Array<[number, string, string]>
  unchanged: Array<[number, string]>
}

interface TextStats {
  lines: number
  chars: number
  bytes: number
  words: number
  chineseChars: number
  whitespace: number
}

const toast = useToast()
const activeTab = ref<'compare' | 'dedup' | 'sort' | 'naming' | 'stats'>('compare')
const tabs = [
  { key: 'compare' as const, name: '文本对比', icon: 'fas fa-not-equal' },
  { key: 'dedup' as const, name: '去重', icon: 'fas fa-filter' },
  { key: 'sort' as const, name: '排序与反转', icon: 'fas fa-sort' },
  { key: 'naming' as const, name: '命名与大小写', icon: 'fas fa-font' },
  { key: 'stats' as const, name: '文本统计', icon: 'fas fa-chart-bar' },
]

const compare = ref({ text1: '', text2: '' })
const compareResult = ref<CompareResult | null>(null)
const dedupText = ref('')
const dedupIgnoreCase = ref(false)
const dedupResult = ref('')
const sortText = ref('')
const sortOrder = ref('asc')
const sortIgnoreCase = ref(false)
const sortResult = ref('')
const namingInput = ref('')
const namingFrom = ref('camelCase')
const namingTo = ref('snake_case')
const namingOutput = ref('')
const statsText = ref('')
const textStats = ref<TextStats | null>(null)

const dedupLineDiff = computed(() => {
  const before = dedupText.value ? dedupText.value.split('\n').length : 0
  const after = dedupResult.value ? dedupResult.value.split('\n').length : 0
  return `原 ${before} 行 → 去重后 ${after} 行`
})

useToolShortcuts(
  '/text-tools',
  {
    run: () => {
      if (activeTab.value === 'compare') void doCompare()
      else if (activeTab.value === 'dedup') void doDedup()
      else if (activeTab.value === 'sort') void doSort()
      else if (activeTab.value === 'naming') void doNaming()
      else void doStats()
    },
  },
  [{ id: 'text-run', group: '工具', description: '执行当前标签操作', spec: { key: 'Enter', meta: true } }],
)

function loadCompareExample() {
  compare.value.text1 = 'line 1: alpha\nline 2: beta\nline 3: gamma'
  compare.value.text2 = 'line 1: alpha\nline 2: beta_updated\nline 3: gamma\nline 4: delta'
  void doCompare()
}

async function doCompare() {
  try {
    compareResult.value = await invoke<CompareResult>('text_compare', {
      text1: compare.value.text1,
      text2: compare.value.text2,
    })
    toast.success('文本对比完成')
  } catch (e) {
    toast.error(`对比失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function doDedup() {
  try {
    dedupResult.value = await invoke<string>('text_deduplicate', {
      text: dedupText.value,
      ignoreCase: dedupIgnoreCase.value,
    })
  } catch (e) {
    toast.error(`去重失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function doSort() {
  try {
    sortResult.value = await invoke<string>('text_sort', {
      text: sortText.value,
      order: sortOrder.value,
      ignoreCase: sortIgnoreCase.value,
    })
  } catch (e) {
    toast.error(`排序失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function doReverse(mode: 'line' | 'char') {
  try {
    sortResult.value = await invoke<string>('text_reverse', {
      text: sortText.value,
      mode,
    })
  } catch (e) {
    toast.error(`反转失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function doNaming() {
  try {
    namingOutput.value = await invoke<string>('convert_naming', {
      text: namingInput.value,
      from: namingFrom.value,
      to: namingTo.value,
    })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function doCase(mode: 'upper' | 'lower' | 'title') {
  try {
    namingOutput.value = await invoke<string>('convert_case', {
      text: namingInput.value,
      mode,
    })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function doStats() {
  try {
    textStats.value = await invoke<TextStats>('text_statistics', { text: statsText.value })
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

.inputs-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
  margin-bottom: 12px;
}

.text-input {
  width: 100%;
  min-height: 200px;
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

.action-bar {
  display: flex;
  gap: 10px;
  margin-bottom: 14px;
}

.btn-action {
  padding: 9px 18px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
}

.btn-ghost {
  padding: 9px 14px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-size: 13px;
  cursor: pointer;
}

.btn-sm {
  padding: 5px 12px;
  font-size: 12px;
}

.diff-stats {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
  margin-bottom: 12px;
}

.stat-badge {
  padding: 4px 10px;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 600;
}

.stat-badge.add { background: color-mix(in srgb, #16a34a 15%, transparent); color: #16a34a; }
.stat-badge.del { background: color-mix(in srgb, #dc2626 15%, transparent); color: #dc2626; }
.stat-badge.mod { background: color-mix(in srgb, #d97706 15%, transparent); color: #d97706; }
.stat-badge.same { background: var(--bg-secondary); color: var(--text-secondary); }

.diff-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  max-height: 300px;
  overflow-y: auto;
}

.diff-row {
  display: flex;
  gap: 10px;
  padding: 6px 10px;
  border-radius: 6px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12.5px;
}

.diff-row.add { background: color-mix(in srgb, #16a34a 10%, transparent); color: var(--text-primary); }
.diff-row.del { background: color-mix(in srgb, #dc2626 10%, transparent); color: var(--text-primary); }
.diff-row.mod { background: color-mix(in srgb, #d97706 10%, transparent); color: var(--text-primary); }

.diff-ln {
  min-width: 44px;
  font-weight: 600;
  color: var(--text-secondary);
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
  font-size: 12px;
  color: var(--text-secondary);
}

.select-sm {
  padding: 5px 8px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 12px;
}

.pane-textarea,
.pane-output {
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
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 12px;
}

.stat-card {
  padding: 14px;
  background: var(--bg-secondary);
  border-radius: 8px;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.stat-label {
  color: var(--text-secondary);
  font-size: 13px;
}

.stat-value {
  font-size: 20px;
  font-weight: 700;
  color: var(--primary);
}
</style>
