<template>
  <div class="tool-container">
    <PageHeader
      title="数据库工具"
      description="支持 MySQL、PostgreSQL 与 SQLite 连接测试及 SQL 查询执行"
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
      <!-- MySQL / PostgreSQL 配置 -->
      <div v-if="activeTab === 'mysql' || activeTab === 'postgres'" class="config-grid">
        <div class="input-field">
          <label>主机</label>
          <input v-model="currentNetConfig.host" type="text" class="text-field" placeholder="localhost" />
        </div>
        <div class="input-field">
          <label>端口</label>
          <input v-model.number="currentNetConfig.port" type="number" class="text-field" />
        </div>
        <div class="input-field">
          <label>用户名</label>
          <input v-model="currentNetConfig.username" type="text" class="text-field" />
        </div>
        <div class="input-field">
          <label>密码</label>
          <input v-model="currentNetConfig.password" type="password" class="text-field" />
        </div>
        <div class="input-field full">
          <label>数据库名</label>
          <input v-model="currentNetConfig.database" type="text" class="text-field" placeholder="database_name" />
        </div>
      </div>

      <!-- SQLite 配置 -->
      <div v-else class="config-grid">
        <div class="input-field full">
          <label>SQLite 数据库文件路径</label>
          <div class="path-row">
            <input v-model="sqlitePath" type="text" class="text-field" placeholder="/path/to/database.db" />
            <button type="button" class="btn-secondary" @click="pickSqlite">
              <i class="fas fa-folder-open"></i> 选择文件
            </button>
          </div>
        </div>
      </div>

      <div class="action-row">
        <button type="button" @click="testConnection" :disabled="isTesting" class="btn-secondary">
          <i class="fas fa-plug"></i> {{ isTesting ? '测试中...' : '测试连接' }}
        </button>
        <span v-if="connectionMessage" class="conn-msg">{{ connectionMessage }}</span>
      </div>

      <!-- SQL 查询区 -->
      <div class="query-section">
        <div class="query-head">
          <span class="section-title">SQL 查询</span>
          <div class="quick-queries">
            <button type="button" class="chip-btn" @click="fillSampleQuery">填充示例查询</button>
          </div>
        </div>
        <textarea
          v-model="sqlQuery"
          class="sql-input"
          placeholder="输入 SQL 语句（支持 SELECT / PRAGMA / SHOW / INSERT / UPDATE 等）"
        ></textarea>
        <div class="action-row">
          <button type="button" @click="executeQuery" :disabled="isQuerying" class="btn-action">
            <i class="fas" :class="isQuerying ? 'fa-spinner fa-spin' : 'fa-play'"></i>
            {{ isQuerying ? '执行中...' : '执行查询' }}
          </button>
          <span v-if="queryResult" class="query-meta">
            共 {{ queryResult.rowCount }} 行 · {{ queryDurationMs }} ms
            <template v-if="queryResult.truncated">（结果已截断至 1000 行）</template>
          </span>
          <CopyButton
            v-if="queryResult"
            :text="queryResultAsJson"
            label="复制 JSON"
            variant="action"
          />
        </div>

        <div v-if="queryResult" class="table-wrap">
          <table class="result-table">
            <thead>
              <tr>
                <th v-for="col in queryResult.columns" :key="col">{{ col }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="(row, rIdx) in queryResult.rows" :key="rIdx">
                <td v-for="(cell, cIdx) in row" :key="cIdx">{{ cell }}</td>
              </tr>
              <tr v-if="queryResult.rows.length === 0">
                <td :colspan="Math.max(1, queryResult.columns.length)" class="empty-row">查询返回 0 行数据</td>
              </tr>
            </tbody>
          </table>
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
import { useToolShortcuts } from '@/composables/useToolShortcuts'

interface QueryResult {
  columns: string[]
  rows: string[][]
  rowCount: number
  truncated?: boolean
}

const toast = useToast()
const activeTab = ref<'mysql' | 'postgres' | 'sqlite'>('mysql')
const tabs = [
  { key: 'mysql' as const, name: 'MySQL', icon: 'fas fa-database' },
  { key: 'postgres' as const, name: 'PostgreSQL', icon: 'fas fa-server' },
  { key: 'sqlite' as const, name: 'SQLite', icon: 'fas fa-file-alt' },
]

const mysqlConfig = ref({ host: 'localhost', port: 3306, username: 'root', password: '', database: '' })
const postgresConfig = ref({ host: 'localhost', port: 5432, username: 'postgres', password: '', database: '' })
const sqlitePath = ref('')
const sqlQuery = ref('')
const connectionMessage = ref('')
const isTesting = ref(false)
const isQuerying = ref(false)
const queryResult = ref<QueryResult | null>(null)
const queryDurationMs = ref(0)

const currentNetConfig = computed(() =>
  activeTab.value === 'mysql' ? mysqlConfig.value : postgresConfig.value,
)

const queryResultAsJson = computed(() => {
  if (!queryResult.value) return ''
  const objs = queryResult.value.rows.map((row) => {
    const obj: Record<string, string> = {}
    queryResult.value!.columns.forEach((col, i) => {
      obj[col] = row[i] ?? ''
    })
    return obj
  })
  return JSON.stringify(objs, null, 2)
})

useToolShortcuts(
  '/database-tools',
  {
    run: () => { void executeQuery() },
    clear: () => {
      sqlQuery.value = ''
      queryResult.value = null
    },
  },
  [
    { id: 'db-run', group: '工具', description: '执行 SQL 查询', spec: { key: 'Enter', meta: true } },
    { id: 'db-clear', group: '工具', description: '清空查询', spec: { key: 'L', meta: true } },
  ],
)

async function pickSqlite() {
  try {
    const picked = await invoke<string | null>('pick_sqlite_file')
    if (picked) sqlitePath.value = picked
  } catch (e) {
    toast.error(`选择文件失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

function fillSampleQuery() {
  if (activeTab.value === 'sqlite') {
    sqlQuery.value = "SELECT name, type FROM sqlite_master WHERE type IN ('table', 'view') ORDER BY name;"
  } else if (activeTab.value === 'mysql') {
    sqlQuery.value = 'SHOW TABLES;'
  } else {
    sqlQuery.value = "SELECT tablename FROM pg_tables WHERE schemaname = 'public';"
  }
}

async function testConnection() {
  isTesting.value = true
  connectionMessage.value = ''
  try {
    let msg = ''
    if (activeTab.value === 'mysql') {
      msg = await invoke<string>('test_mysql_connection', mysqlConfig.value)
    } else if (activeTab.value === 'postgres') {
      msg = await invoke<string>('test_postgres_connection', postgresConfig.value)
    } else {
      if (!sqlitePath.value.trim()) {
        toast.warning('请先选择或输入 SQLite 文件路径')
        isTesting.value = false
        return
      }
      msg = await invoke<string>('test_sqlite_connection', { filePath: sqlitePath.value })
    }
    connectionMessage.value = msg
    toast.success('连接测试成功')
  } catch (e) {
    const err = e instanceof Error ? e.message : String(e)
    connectionMessage.value = `错误：${err}`
    toast.error(`连接失败：${err}`)
  } finally {
    isTesting.value = false
  }
}

async function executeQuery() {
  if (!sqlQuery.value.trim()) {
    toast.warning('请输入要执行的 SQL 语句')
    return
  }
  isQuerying.value = true
  const start = performance.now()
  try {
    let res: QueryResult
    if (activeTab.value === 'mysql') {
      res = await invoke<QueryResult>('execute_mysql_query', {
        ...mysqlConfig.value,
        query: sqlQuery.value,
      })
    } else if (activeTab.value === 'postgres') {
      res = await invoke<QueryResult>('execute_postgres_query', {
        ...postgresConfig.value,
        query: sqlQuery.value,
      })
    } else {
      if (!sqlitePath.value.trim()) {
        toast.warning('请先选择 SQLite 数据库文件')
        isQuerying.value = false
        return
      }
      res = await invoke<QueryResult>('execute_sqlite_query', {
        filePath: sqlitePath.value,
        query: sqlQuery.value,
      })
    }
    queryDurationMs.value = Math.round(performance.now() - start)
    queryResult.value = res
    toast.success(`查询成功，返回 ${res.rowCount} 行`)
  } catch (e) {
    toast.error(`查询失败：${e instanceof Error ? e.message : String(e)}`)
  } finally {
    isQuerying.value = false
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
  padding: 22px;
  box-shadow: var(--shadow);
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.config-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 12px;
}

.input-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.input-field.full {
  grid-column: 1 / -1;
}

.input-field label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary);
}

.text-field {
  width: 100%;
  padding: 9px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-size: 14px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  box-sizing: border-box;
}

.path-row {
  display: flex;
  gap: 8px;
}

.action-row {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

.conn-msg {
  font-size: 13px;
  color: var(--text-secondary);
}

.btn-action,
.btn-secondary,
.chip-btn {
  padding: 9px 16px;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  white-space: nowrap;
}

.btn-action {
  background: var(--primary);
  color: white;
  border: none;
}

.btn-secondary,
.chip-btn {
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
}

.query-section {
  border-top: 1px solid var(--shell-divider, var(--border-color));
  padding-top: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.query-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.section-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
}

.sql-input {
  width: 100%;
  min-height: 110px;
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

.query-meta {
  font-size: 12px;
  color: var(--text-secondary);
}

.table-wrap {
  max-height: 380px;
  overflow: auto;
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.result-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 13px;
}

.result-table th,
.result-table td {
  padding: 8px 12px;
  border-bottom: 1px solid var(--border-color);
  border-right: 1px solid var(--border-color);
  text-align: left;
  white-space: nowrap;
  max-width: 360px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.result-table th {
  position: sticky;
  top: 0;
  background: var(--bg-secondary);
  color: var(--text-secondary);
  font-weight: 600;
}

.result-table td {
  color: var(--text-primary);
}

.empty-row {
  text-align: center !important;
  color: var(--text-secondary) !important;
}
</style>
