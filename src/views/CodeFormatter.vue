<script lang="ts" setup>
import { ref } from 'vue'
import { invoke } from "@tauri-apps/api/core";
import PageHeader from '@/components/PageHeader.vue';
import CopyButton from '@/components/CopyButton.vue';
import ResizableSplit from '@/components/ResizableSplit.vue';
import { useClipboard } from '@/composables/useClipboard';
import { useToast } from '@/composables/useToast';
import { useToolShortcuts } from '@/composables/useToolShortcuts';

const code = ref('')
const formattedCode = ref('')
const language = ref('javascript')
const indentSize = ref(2)
const indentType = ref<'space' | 'tab'>('space')

const toast = useToast();
const { copy } = useClipboard();

useToolShortcuts(
  '/code-formatter',
  {
    run: () => { void formatCode(); },
    copy: () => { void copy(formattedCode.value); },
    clear: () => clearCode(),
  },
  [
    { id: 'cf-run', group: '工具', description: '格式化当前代码', spec: { key: 'Enter', meta: true } },
    { id: 'cf-copy', group: '结果', description: '复制格式化结果', spec: { key: 'C', meta: true, shift: true } },
    { id: 'cf-clear', group: '工具', description: '清空输入与结果', spec: { key: 'L', meta: true } },
  ],
);

const languages = [
  { value: 'javascript', label: 'JavaScript' },
  { value: 'typescript', label: 'TypeScript' },
  { value: 'json', label: 'JSON' },
  { value: 'html', label: 'HTML' },
  { value: 'css', label: 'CSS' },
  { value: 'python', label: 'Python' },
  { value: 'java', label: 'Java' },
  { value: 'cpp', label: 'C++' },
  { value: 'rust', label: 'Rust' },
  { value: 'go', label: 'Go' }
]

const formatCode = async () => {
  if (!code.value.trim()) {
    toast.warning('请先输入代码')
    return
  }

  try {
    // 使用 Rust 后端进行格式化
    const result = await invoke('format_code', {
      code: code.value,
      language: language.value,
      indentSize: indentType.value === 'space' ? indentSize.value : undefined,
      useTabs: indentType.value === 'tab'
    }) as { formatted: string }

    formattedCode.value = result.formatted
    toast.success('代码格式化成功')
  } catch (error: any) {
    // 如果 Rust 后端失败，回退到前端格式化
    try {
      let formatted = code.value
      
      if (language.value === 'json') {
        const parsed = JSON.parse(code.value)
        formatted = JSON.stringify(parsed, null, indentType.value === 'tab' ? '\t' : indentSize.value)
      } else if (language.value === 'javascript' || language.value === 'typescript') {
        formatted = formatJavaScript(code.value)
      } else {
        formatted = formatBasic(code.value)
      }
      
      formattedCode.value = formatted
      toast.success('代码格式化成功（使用前端格式化）')
    } catch (fallbackError: any) {
      toast.error('格式化失败：' + (error.message || fallbackError.message))
    }
  }
}

const formatJavaScript = (code: string): string => {
  let formatted = ''
  let indent = 0
  const indentStr = indentType.value === 'tab' ? '\t' : ' '.repeat(indentSize.value)
  
  const lines = code.split('\n')
  
  for (let line of lines) {
    const trimmed = line.trim()
    if (!trimmed) {
      formatted += '\n'
      continue
    }
    
    // 减少缩进
    if (trimmed.startsWith('}') || trimmed.startsWith(']') || trimmed.startsWith(')')) {
      indent = Math.max(0, indent - 1)
    }
    
    // 添加缩进
    formatted += indentStr.repeat(indent) + trimmed + '\n'
    
    // 增加缩进
    if (trimmed.endsWith('{') || trimmed.endsWith('[') || trimmed.endsWith('(')) {
      indent++
    }
  }
  
  return formatted.trim()
}

const formatBasic = (code: string): string => {
  let formatted = ''
  let indent = 0
  const indentStr = indentType.value === 'tab' ? '\t' : ' '.repeat(indentSize.value)
  
  const lines = code.split('\n')
  
  for (let line of lines) {
    const trimmed = line.trim()
    if (!trimmed) {
      formatted += '\n'
      continue
    }
    
    // 简单的缩进处理
    if (trimmed.startsWith('}') || trimmed.startsWith('end') || trimmed.startsWith('endif')) {
      indent = Math.max(0, indent - 1)
    }
    
    formatted += indentStr.repeat(indent) + trimmed + '\n'
    
    if (trimmed.endsWith('{') || trimmed.includes(':')) {
      indent++
    }
  }
  
  return formatted.trim()
}

// 复制按钮已切到 <CopyButton> + useClipboard，不需要本地函数。

const clearCode = () => {
  code.value = ''
  formattedCode.value = ''
}

const loadExample = () => {
  const examples: Record<string, string> = {
    javascript: `function example(){const x=1;const y=2;if(x<y){console.log("x is less than y");}return x+y;}`,
    json: '{"name":"example","value":123,"items":[1,2,3]}',
    html: '<div><p>Hello</p><span>World</span></div>',
    css: '.class{color:red;font-size:16px;margin:10px;}',
    python: 'def example():\nif True:\nprint("Hello")\nreturn 42'
  }
  
  code.value = examples[language.value] || examples.javascript
}
</script>

<template>
  <div class="code-formatter">
    <PageHeader title="代码格式化" :show-back="true" />
    
    <div class="settings">
      <div class="setting-group">
        <label>编程语言</label>
        <select v-model="language">
          <option v-for="lang in languages" :key="lang.value" :value="lang.value">
            {{ lang.label }}
          </option>
        </select>
      </div>
      
      <div class="setting-group">
        <label>缩进类型</label>
        <select v-model="indentType">
          <option value="space">空格</option>
          <option value="tab">Tab</option>
        </select>
      </div>
      
      <div class="setting-group" v-if="indentType === 'space'">
        <label>缩进大小</label>
        <input type="number" v-model="indentSize" min="1" max="8" />
      </div>
    </div>
    
    <ResizableSplit storage-key="code-formatter" class="editor-split">
      <template #top>
        <div class="code-editor-section">
          <div class="editor-header">
            <h3>输入代码</h3>
            <div class="editor-actions">
              <button @click="loadExample" class="example-btn">
                <i class="fas fa-code"></i> 加载示例
              </button>
              <button @click="clearCode" class="clear-btn">
                <i class="fas fa-trash"></i> 清空
              </button>
              <button @click="formatCode" class="format-btn-inline">
                <i class="fas fa-magic"></i> 格式化代码
              </button>
            </div>
          </div>
          <textarea
            v-model="code"
            class="code-input"
            placeholder="在此输入或粘贴代码..."
            spellcheck="false"
          ></textarea>
        </div>
      </template>
      <template #bottom>
        <div class="formatted-section">
          <div class="editor-header">
            <h3>格式化结果</h3>
            <CopyButton :text="formattedCode" variant="action" />
          </div>
          <pre class="code-output"><code>{{ formattedCode }}</code></pre>
        </div>
      </template>
    </ResizableSplit>
    
    <div class="info-box">
      <i class="fas fa-info-circle"></i>
      <p>支持多种语言的基础缩进美化与 JSON 严格格式化。</p>
    </div>
  </div>
</template>

<style scoped>
.code-formatter {
  /* 壳层 body/main-wrapper 为 overflow:hidden，本页自行承担纵向滚动 */
  height: 100%;
  overflow-y: auto;
  width: min(1400px, 100%);
  margin: 0 auto;
  padding: 20px;
  box-sizing: border-box;
}

.settings {
  display: flex;
  gap: 20px;
  margin-bottom: 30px;
  flex-wrap: wrap;
}

.setting-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.setting-group label {
  font-weight: 500;
  font-size: 13px;
  color: var(--text-secondary);
}

.setting-group select,
.setting-group input {
  padding: 8px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-size: 14px;
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-primary);
}

.setting-group input[type="number"] {
  width: 80px;
}

.editor-split {
  margin-bottom: 16px;
}

.code-editor-section,
.formatted-section {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 10px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 16px 20px;
  box-shadow: var(--shadow);
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.editor-header h3 {
  font-size: 16px;
  color: var(--text-primary);
  margin: 0;
}

.editor-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.example-btn,
.clear-btn,
.format-btn-inline {
  padding: 6px 12px;
  border-radius: 6px;
  cursor: pointer;
  font-size: 13px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  transition: var(--transition);
}

.example-btn {
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
}

.clear-btn {
  background: color-mix(in srgb, var(--danger, #dc2626) 15%, transparent);
  color: var(--danger, #dc2626);
  border: 1px solid color-mix(in srgb, var(--danger, #dc2626) 30%, transparent);
}

.format-btn-inline {
  background: var(--primary);
  color: white;
  border: none;
  font-weight: 500;
}

.code-input {
  flex: 1;
  min-height: 0;
  width: 100%;
  padding: 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13.5px;
  line-height: 1.5;
  resize: none;
  background: var(--bg-secondary);
  color: var(--text-primary);
  box-sizing: border-box;
}

.code-output {
  flex: 1;
  min-height: 0;
  margin: 0;
  background: var(--code-bg, var(--bg-secondary));
  color: var(--code-fg, var(--text-primary));
  border: 1px solid var(--border-color);
  padding: 12px;
  border-radius: 8px;
  overflow: auto;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13.5px;
  line-height: 1.5;
}

.code-output code {
  color: inherit;
}

.info-box {
  background: color-mix(in srgb, var(--primary) 8%, var(--bg-secondary));
  border-left: 4px solid var(--primary);
  padding: 14px 18px;
  border-radius: 8px;
  display: flex;
  gap: 12px;
  align-items: center;
}

.info-box i {
  color: var(--primary);
  font-size: 18px;
}

.info-box p {
  margin: 0;
  color: var(--text-secondary);
  font-size: 13px;
  line-height: 1.5;
}
</style>
