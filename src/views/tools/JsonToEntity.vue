<template>
  <div class="tool-container">
    <PageHeader
      title="JSON 转实体类"
      description="将 JSON 自动转换为 Java、C#、Go、Python、TypeScript 实体类或接口"
      :show-back="true"
    />

    <div class="options-bar">
      <div class="option-group">
        <label>目标语言</label>
        <select v-model="selectedLanguage" @change="convertJson">
          <option value="java">Java</option>
          <option value="csharp">C#</option>
          <option value="go">Go</option>
          <option value="python">Python</option>
          <option value="typescript">TypeScript</option>
        </select>
      </div>

      <div class="option-group">
        <label>类名 / 结构体名</label>
        <input
          v-model="className"
          type="text"
          placeholder="User"
          @input="convertJsonDebounced"
        />
      </div>

      <div class="option-actions">
        <button type="button" class="btn-ghost" @click="loadExample">示例</button>
        <button type="button" class="btn-ghost" @click="jsonInput = ''; outputCode = ''; jsonError = ''">清空</button>
        <button type="button" @click="convertJson" :disabled="isConverting" class="btn-primary">
          <i class="fas fa-sync-alt"></i> {{ isConverting ? '转换中...' : '转换' }}
        </button>
      </div>
    </div>

    <ResizableSplit storage-key="json-to-entity" class="split-wrap">
      <template #top>
        <div class="pane-box">
          <div class="pane-head">
            <span>输入 JSON</span>
            <span v-if="jsonError" class="inline-error">{{ jsonError }}</span>
          </div>
          <textarea
            v-model="jsonInput"
            class="pane-textarea"
            placeholder='输入 JSON，例如: {"name":"张三","age":25}'
            @input="handleJsonInput"
          ></textarea>
        </div>
      </template>
      <template #bottom>
        <div class="pane-box">
          <div class="pane-head">
            <span>生成代码</span>
            <CopyButton :text="outputCode" label="复制代码" variant="action" />
          </div>
          <pre class="pane-output"><code>{{ outputCode }}</code></pre>
        </div>
      </template>
    </ResizableSplit>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PageHeader from '@/components/PageHeader.vue'
import CopyButton from '@/components/CopyButton.vue'
import ResizableSplit from '@/components/ResizableSplit.vue'
import { useClipboard } from '@/composables/useClipboard'
import { useToolShortcuts } from '@/composables/useToolShortcuts'
import { useDebouncedFn } from '@/composables/useDebounce'
import { useToast } from '@/composables/useToast'

const jsonInput = ref('')
const jsonError = ref('')
const selectedLanguage = ref('java')
const className = ref('User')
const outputCode = ref('')
const isConverting = ref(false)
const toast = useToast()
const { copy } = useClipboard()

useToolShortcuts(
  '/json-to-entity',
  {
    copy: () => { void copy(outputCode.value) },
    run: () => { void convertJson() },
  },
  [
    { id: 'j2e-run', group: '工具', description: '执行实体类转换', spec: { key: 'Enter', meta: true } },
    { id: 'j2e-copy', group: '结果', description: '复制实体类代码', spec: { key: 'C', meta: true, shift: true } },
  ],
)

function loadExample() {
  jsonInput.value = JSON.stringify({ id: 1001, username: 'alice', active: true, roles: ['admin', 'dev'] }, null, 2)
  void convertJson()
}

function handleJsonInput() {
  jsonError.value = ''
  try {
    if (jsonInput.value.trim()) {
      JSON.parse(jsonInput.value)
    }
  } catch (e) {
    jsonError.value = `JSON 格式错误: ${e instanceof Error ? e.message : String(e)}`
  }
}

async function convertJson() {
  if (!jsonInput.value.trim()) {
    jsonError.value = '请输入 JSON'
    return
  }

  isConverting.value = true
  try {
    JSON.parse(jsonInput.value)
    jsonError.value = ''

    let result = ''
    switch (selectedLanguage.value) {
      case 'java':
        result = await invoke('json_to_java', { jsonStr: jsonInput.value, className: className.value || 'User' })
        break
      case 'csharp':
        result = await invoke('json_to_csharp', { jsonStr: jsonInput.value, className: className.value || 'User' })
        break
      case 'go':
        result = await invoke('json_to_go', { jsonStr: jsonInput.value, structName: className.value || 'User' })
        break
      case 'python':
        result = await invoke('json_to_python', { jsonStr: jsonInput.value, className: className.value || 'User' })
        break
      case 'typescript':
        result = await invoke('json_to_typescript', { jsonStr: jsonInput.value, interfaceName: className.value || 'User' })
        break
    }

    outputCode.value = result
    toast.success('转换成功')
  } catch (e) {
    jsonError.value = `转换失败: ${e instanceof Error ? e.message : String(e)}`
  } finally {
    isConverting.value = false
  }
}

const convertJsonDebounced = useDebouncedFn(() => { void convertJson() }, 300)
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

.options-bar {
  display: flex;
  align-items: flex-end;
  gap: 14px;
  flex-wrap: wrap;
  margin-bottom: 16px;
  padding: 14px 18px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
}

.option-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.option-group label {
  font-size: 12px;
  font-weight: 500;
  color: var(--text-secondary);
}

.option-group select,
.option-group input {
  padding: 8px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 13.5px;
}

.option-actions {
  display: flex;
  gap: 8px;
  margin-left: auto;
  flex-wrap: wrap;
}

.btn-primary,
.btn-ghost {
  padding: 8px 16px;
  border-radius: 8px;
  font-size: 13.5px;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.btn-primary {
  border: none;
  background: var(--primary);
  color: white;
  font-weight: 500;
}

.btn-ghost {
  border: 1px solid var(--border-color);
  background: var(--bg-secondary);
  color: var(--text-primary);
}

.split-wrap {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 16px;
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
  font-size: 13px;
  color: var(--text-secondary);
}

.inline-error {
  color: var(--danger, #dc2626);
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
  white-space: pre-wrap;
  word-break: break-all;
}
</style>
