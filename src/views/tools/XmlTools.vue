<template>
  <div class="tool-container">
    <PageHeader
      title="XML 工具"
      description="XML 缩进格式化、压缩、与 JSON / YAML 互转"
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
      <ResizableSplit v-if="activeTab === 'format'" storage-key="xml-tools-format">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 XML</span>
              <div class="pane-actions">
                <button type="button" class="btn-ghost" @click="loadFormatExample('format')">示例</button>
                <button type="button" class="btn-ghost" @click="formatInput = ''; formatOutput = ''">清空</button>
                <button type="button" class="btn-action" @click="formatXml">格式化</button>
                <button type="button" class="btn-ghost" @click="minifyXml">压缩</button>
              </div>
            </div>
            <textarea v-model="formatInput" placeholder="输入要格式化的 XML" class="pane-textarea"></textarea>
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

      <ResizableSplit v-else-if="activeTab === 'to-json'" storage-key="xml-tools-json">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 XML 或 JSON</span>
              <div class="pane-actions">
                <button type="button" class="btn-ghost" @click="loadFormatExample('json')">示例</button>
                <button type="button" class="btn-action" @click="xmlToJson">XML 转 JSON</button>
                <button type="button" class="btn-ghost" @click="jsonToXml">JSON 转 XML</button>
              </div>
            </div>
            <textarea v-model="xmlInput" placeholder="输入 XML 或 JSON" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>转换结果</span>
              <CopyButton :text="jsonOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ jsonOutput }}</pre>
          </div>
        </template>
      </ResizableSplit>

      <ResizableSplit v-else storage-key="xml-tools-yaml">
        <template #top>
          <div class="pane-box">
            <div class="pane-head">
              <span>输入 XML 或 YAML</span>
              <div class="pane-actions">
                <button type="button" class="btn-ghost" @click="loadFormatExample('yaml')">示例</button>
                <button type="button" class="btn-action" @click="xmlToYaml">XML 转 YAML</button>
                <button type="button" class="btn-ghost" @click="yamlToXml">YAML 转 XML</button>
              </div>
            </div>
            <textarea v-model="yamlInput" placeholder="输入 XML 或 YAML" class="pane-textarea"></textarea>
          </div>
        </template>
        <template #bottom>
          <div class="pane-box">
            <div class="pane-head">
              <span>转换结果</span>
              <CopyButton :text="yamlOutput" label="复制" variant="action" />
            </div>
            <pre class="pane-output">{{ yamlOutput }}</pre>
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
const activeTab = ref<'format' | 'to-json' | 'to-yaml'>('format')
const tabs = [
  { key: 'format' as const, name: '格式化', icon: 'fas fa-code' },
  { key: 'to-json' as const, name: 'XML ↔ JSON', icon: 'fas fa-exchange-alt' },
  { key: 'to-yaml' as const, name: 'XML ↔ YAML', icon: 'fas fa-exchange-alt' },
]

const formatInput = ref('')
const formatOutput = ref('')
const xmlInput = ref('')
const jsonOutput = ref('')
const yamlInput = ref('')
const yamlOutput = ref('')

useToolShortcuts(
  '/xml-tools',
  {
    run: () => {
      if (activeTab.value === 'format') void formatXml()
      else if (activeTab.value === 'to-json') void xmlToJson()
      else void xmlToYaml()
    },
    copy: () => {
      const out = activeTab.value === 'format' ? formatOutput.value : activeTab.value === 'to-json' ? jsonOutput.value : yamlOutput.value
      if (out) void copy(out)
    },
    clear: () => {
      formatInput.value = ''
      formatOutput.value = ''
      xmlInput.value = ''
      jsonOutput.value = ''
      yamlInput.value = ''
      yamlOutput.value = ''
    },
  },
  [
    { id: 'xml-run', group: '工具', description: '执行格式化/转换', spec: { key: 'Enter', meta: true } },
    { id: 'xml-copy', group: '结果', description: '复制输出结果', spec: { key: 'C', meta: true, shift: true } },
    { id: 'xml-clear', group: '工具', description: '清空内容', spec: { key: 'L', meta: true } },
  ],
)

function loadFormatExample(target: 'format' | 'json' | 'yaml' = 'format') {
  const sample = '<project><name>TBox</name><version>0.1.1</version><features><item>Offline</item><item>Fast</item></features></project>'
  if (target === 'json') xmlInput.value = sample
  else if (target === 'yaml') yamlInput.value = sample
  else formatInput.value = sample
}

async function formatXml() {
  try {
    formatOutput.value = await invoke<string>('format_xml', { input: formatInput.value })
  } catch (e) {
    toast.error(`格式化失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function minifyXml() {
  try {
    formatOutput.value = await invoke<string>('minify_xml', { input: formatInput.value })
  } catch (e) {
    toast.error(`压缩失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function xmlToJson() {
  try {
    jsonOutput.value = await invoke<string>('xml_to_json', { input: xmlInput.value })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function jsonToXml() {
  try {
    jsonOutput.value = await invoke<string>('json_to_xml', { input: xmlInput.value })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function xmlToYaml() {
  try {
    yamlOutput.value = await invoke<string>('xml_to_yaml', { input: yamlInput.value })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function yamlToXml() {
  try {
    yamlOutput.value = await invoke<string>('yaml_to_xml', { input: yamlInput.value })
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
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
