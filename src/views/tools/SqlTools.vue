<template>
  <div class="tool-container">
    <PageHeader
      title="SQL 工具"
      description="SQL 美化格式化、单行压缩与多方言字符串转义/反转义"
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
      <ResizableSplit v-if="activeTab === 'format'" storage-key="sql-tools-format">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 SQL 语句</span>
              <div class="pane-actions">
                <button type="button" class="btn-ghost" @click="loadSample('format')">示例</button>
                <button type="button" class="btn-ghost" @click="sqlInput = ''; sqlOutput = ''">清空</button>
                <button type="button" class="btn-action" @click="formatSql">格式化</button>
                <button type="button" class="btn-ghost" @click="minifySql">压缩</button>
              </div>
            </div>
            <textarea v-model="sqlInput" placeholder="输入 SQL 语句" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>处理结果</span>
              <CopyButton :text="sqlOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ sqlOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <ResizableSplit v-else storage-key="sql-tools-escape">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入文本</span>
              <div class="pane-actions">
                <select v-model="dbType" class="select-field">
                  <option value="mysql">MySQL</option>
                  <option value="postgres">PostgreSQL</option>
                  <option value="mssql">SQL Server</option>
                  <option value="sqlite">SQLite</option>
                </select>
                <button type="button" class="btn-ghost" @click="loadSample('escape')">示例</button>
                <button type="button" class="btn-action" @click="escapeSql">SQL 转义</button>
                <button type="button" class="btn-ghost" @click="unescapeSql">SQL 反转义</button>
              </div>
            </div>
            <textarea v-model="escapeInput" placeholder="输入要转义/反转义的文本" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>结果</span>
              <CopyButton :text="escapeOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ escapeOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>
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
const activeTab = ref<'format' | 'escape'>('format')
const tabs = [
  { key: 'format' as const, name: '格式化', icon: 'fas fa-code' },
  { key: 'escape' as const, name: '转义', icon: 'fas fa-backslash' },
]

const sqlInput = ref('')
const sqlOutput = ref('')
const escapeInput = ref('')
const escapeOutput = ref('')
const dbType = ref('mysql')

useToolShortcuts(
  '/sql-tools',
  {
    run: () => {
      if (activeTab.value === 'format') void formatSql()
      else void escapeSql()
    },
    copy: () => {
      const out = activeTab.value === 'format' ? sqlOutput.value : escapeOutput.value
      if (out) void copy(out)
    },
  },
  [
    { id: 'sql-run', group: '工具', description: '格式化/转义 SQL', spec: { key: 'Enter', meta: true } },
    { id: 'sql-copy', group: '结果', description: '复制结果', spec: { key: 'C', meta: true, shift: true } },
  ],
)

function loadSample(kind: 'format' | 'escape') {
  if (kind === 'format') {
    sqlInput.value = "SELECT u.id, u.name, o.total FROM users u LEFT JOIN orders o ON u.id = o.user_id WHERE u.status = 'active' AND o.total > 100 ORDER BY o.total DESC LIMIT 20;"
  } else {
    escapeInput.value = "O'Reilly's \"TBox\" \\ path"
  }
}

async function formatSql() {
  try {
    sqlOutput.value = await invoke<string>('format_sql', { input: sqlInput.value })
  } catch (e) {
    toast.error(`格式化失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function minifySql() {
  try {
    sqlOutput.value = await invoke<string>('minify_sql', { input: sqlInput.value })
  } catch (e) {
    toast.error(`压缩失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function escapeSql() {
  try {
    escapeOutput.value = await invoke<string>('escape_sql', { input: escapeInput.value, dbType: dbType.value })
  } catch (e) {
    toast.error(`转义失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function unescapeSql() {
  try {
    escapeOutput.value = await invoke<string>('unescape_sql', { input: escapeInput.value, dbType: dbType.value })
  } catch (e) {
    toast.error(`反转义失败：${e instanceof Error ? e.message : String(e)}`)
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

.select-field {
  padding: 6px 10px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 13px;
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
  white-space: pre-wrap;
  word-break: break-all;
}
</style>
