<template>
  <div class="tool-container">
    <PageHeader
      title="YAML 工具"
      description="YAML 格式化、校验、与 JSON 互转及配置合并"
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
      <ResizableSplit v-if="activeTab === 'format'" storage-key="yaml-tools-format">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 YAML</span>
              <div class="pane-actions">
                <button type="button" class="btn-ghost" @click="loadSample('format')">示例</button>
                <button type="button" class="btn-ghost" @click="formatInput = ''; formatOutput = ''">清空</button>
                <button type="button" class="btn-action" @click="formatYaml">格式化</button>
                <button type="button" class="btn-ghost" @click="validateYaml">验证</button>
              </div>
            </div>
            <textarea v-model="formatInput" placeholder="输入要格式化的 YAML" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>输出结果</span>
              <CopyButton :text="formatOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ formatOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <ResizableSplit v-else-if="activeTab === 'to-json'" storage-key="yaml-tools-json">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 YAML 或 JSON</span>
              <div class="pane-actions">
                <button type="button" class="btn-ghost" @click="loadSample('convert')">示例</button>
                <button type="button" class="btn-action" @click="yamlToJson">YAML 转 JSON</button>
                <button type="button" class="btn-ghost" @click="jsonToYaml">JSON 转 YAML</button>
              </div>
            </div>
            <textarea v-model="convertInput" placeholder="输入 YAML 或 JSON" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>转换结果</span>
              <CopyButton :text="convertOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ convertOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <div v-else class="merge-view">
        <div class="merge-grid">
          <div class="merge-col">
            <div class="pane-head"><span>YAML 1</span></div>
            <textarea v-model="yaml1" placeholder="输入基础 YAML" class="text-input"></textarea>
          </div>
          <div class="merge-col">
            <div class="pane-head"><span>YAML 2（覆盖同名键）</span></div>
            <textarea v-model="yaml2" placeholder="输入覆盖 YAML" class="text-input"></textarea>
          </div>
        </div>
        <div class="pane-actions">
          <button type="button" class="btn-action" @click="mergeYaml">合并 YAML</button>
          <button type="button" class="btn-ghost" @click="loadSample('merge')">示例</button>
        </div>
        <div v-if="mergeOutput" class="result">
          <div class="pane-head">
            <span>合并结果</span>
            <CopyButton :text="mergeOutput" label="复制" variant="action" />
          </div>
          <pre class="pane-output small">{{ mergeOutput }}</pre>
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
const activeTab = ref<'format' | 'to-json' | 'merge'>('format')
const tabs = [
  { key: 'format' as const, name: '格式化与校验', icon: 'fas fa-code' },
  { key: 'to-json' as const, name: 'YAML ↔ JSON', icon: 'fas fa-exchange-alt' },
  { key: 'merge' as const, name: '合并', icon: 'fas fa-code-branch' },
]

const formatInput = ref('')
const formatOutput = ref('')
const convertInput = ref('')
const convertOutput = ref('')
const yaml1 = ref('')
const yaml2 = ref('')
const mergeOutput = ref('')

useToolShortcuts(
  '/yaml-tools',
  {
    run: () => {
      if (activeTab.value === 'format') void formatYaml()
      else if (activeTab.value === 'to-json') void yamlToJson()
      else void mergeYaml()
    },
    copy: () => {
      const out = activeTab.value === 'format' ? formatOutput.value : activeTab.value === 'to-json' ? convertOutput.value : mergeOutput.value
      if (out) void copy(out)
    },
  },
  [
    { id: 'yaml-run', group: '工具', description: '执行格式化/转换/合并', spec: { key: 'Enter', meta: true } },
    { id: 'yaml-copy', group: '结果', description: '复制输出结果', spec: { key: 'C', meta: true, shift: true } },
  ],
)

function loadSample(target: 'format' | 'convert' | 'merge') {
  if (target === 'merge') {
    yaml1.value = 'app: tbox\nport: 8080\ndebug: false'
    yaml2.value = 'port: 9090\ndebug: true'
  } else if (target === 'convert') {
    convertInput.value = 'name: tbox\ntags:\n  - dev\n  - offline'
  } else {
    formatInput.value = 'server:\n  host: 127.0.0.1\n  port: 3000\nfeatures:\n  - fast\n  - local'
  }
}

async function formatYaml() {
  try {
    formatOutput.value = await invoke<string>('format_yaml', { input: formatInput.value })
  } catch (e) {
    toast.error(`格式化失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function validateYaml() {
  try {
    const result = await invoke<boolean>('validate_yaml', { input: formatInput.value })
    formatOutput.value = result ? '✓ YAML 格式正确' : '✗ YAML 格式错误'
    toast.success('YAML 格式正确')
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    formatOutput.value = `✗ ${msg}`
    toast.error(`验证失败：${msg}`)
  }
}

async function yamlToJson() {
  try {
    convertOutput.value = await invoke<string>('yaml_to_json', { input: convertInput.value })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function jsonToYaml() {
  try {
    convertOutput.value = await invoke<string>('json_to_yaml', { input: convertInput.value })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function mergeYaml() {
  try {
    mergeOutput.value = await invoke<string>('merge_yaml', { yaml1: yaml1.value, yaml2: yaml2.value })
  } catch (e) {
    toast.error(`合并失败：${e instanceof Error ? e.message : String(e)}`)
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

.pane-box,
.merge-col {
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
  gap: 8px;
  flex-wrap: wrap;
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
}

.merge-view {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.merge-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
}

.result {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.pane-output.small {
  max-height: 300px;
}
</style>
