<script lang="ts" setup>
import { ref } from 'vue'
import PageHeader from '@/components/PageHeader.vue'
import ResizableSplit from '@/components/ResizableSplit.vue'
import CodeEditor from '@/components/CodeEditor.vue'
import CopyButton from '@/components/CopyButton.vue'
import { useClipboard } from '@/composables/useClipboard'
import { useToast } from '@/composables/useToast'
import { useToolShortcuts } from '@/composables/useToolShortcuts'
import { encodeBase64, decodeBase64 } from '@/utils/base64'

const mode = ref<'encode' | 'decode'>('encode')
const input = ref('')
const output = ref('')
const isProcessing = ref(false)

const toast = useToast()
const { copy } = useClipboard()

useToolShortcuts(
  '/base64-tool',
  {
    run: () => { void process() },
    copy: () => { void copy(output.value) },
    clear: () => clear(),
  },
  [
    { id: 'base64-run', group: '工具', description: '执行编码或解码', spec: { key: 'Enter', meta: true } },
    { id: 'base64-copy', group: '结果', description: '复制当前结果', spec: { key: 'C', meta: true, shift: true } },
    { id: 'base64-clear', group: '工具', description: '清空输入与结果', spec: { key: 'L', meta: true } },
  ],
)

const encode = () => {
  if (!input.value) {
    toast.warning('请输入要编码的内容')
    return
  }

  isProcessing.value = true
  try {
    // Use the shared UTF-8 safe encoder instead of the deprecated
    // `unescape(encodeURIComponent(...))` recipe.
    output.value = encodeBase64(input.value)
    toast.success('编码成功')
  } catch (error) {
    toast.error('编码失败: ' + (error as Error).message)
  } finally {
    isProcessing.value = false
  }
}

const decode = () => {
  if (!input.value) {
    toast.warning('请输入要解码的内容')
    return
  }

  isProcessing.value = true
  try {
    output.value = decodeBase64(input.value)
    toast.success('解码成功')
  } catch (error) {
    toast.error('解码失败: 请检查输入是否为有效的 Base64 字符串')
  } finally {
    isProcessing.value = false
  }
}

const process = () => {
  if (mode.value === 'encode') {
    encode()
  } else {
    decode()
  }
}

// 复制按钮已切到 <CopyButton> + useClipboard，不需要本地函数。

const swap = () => {
  const temp = input.value
  input.value = output.value
  output.value = temp
}

const clear = () => {
  input.value = ''
  output.value = ''
}

const loadExample = () => {
  if (mode.value === 'encode') {
    input.value = 'Hello World! 你好世界！'
  } else {
    input.value = 'SGVsbG8gV29ybGQhIOS4lueVjCE='
  }
}
</script>

<template>
  <div class="base64-tool">
    <PageHeader title="Base64 编码/解码" :show-back="true" />

    <div class="mode-selector">
      <button
        :class="['mode-btn', { active: mode === 'encode' }]"
        @click="mode = 'encode'"
      >
        <i class="fas fa-lock"></i>
        编码
      </button>
      <button
        :class="['mode-btn', { active: mode === 'decode' }]"
        @click="mode = 'decode'"
      >
        <i class="fas fa-lock-open"></i>
        解码
      </button>
    </div>

    <ResizableSplit storage-key="base64-tool" class="editor-split">
      <template #top>
        <div class="editor-section">
          <div class="section-header">
            <h3>输入</h3>
            <div class="section-actions">
              <button @click="loadExample" class="action-btn">
                <i class="fas fa-code"></i> 示例
              </button>
              <button @click="clear" class="action-btn">
                <i class="fas fa-trash"></i> 清空
              </button>
            </div>
          </div>
          <CodeEditor
            v-model="input"
            class="pane-editor"
            :placeholder="mode === 'encode' ? '输入要编码的内容...' : '输入 Base64 字符串...'"
          />
          <button
            @click="process"
            :disabled="!input || isProcessing"
            class="process-btn"
          >
            <i :class="mode === 'encode' ? 'fas fa-lock' : 'fas fa-lock-open'"></i>
            {{ isProcessing ? '处理中...' : (mode === 'encode' ? '编码' : '解码') }}
          </button>
        </div>
      </template>

      <template #bottom>
        <div class="output-section">
          <div class="section-header">
            <h3>输出</h3>
            <div class="section-actions" v-if="output">
              <button @click="swap" class="action-btn">
                <i class="fas fa-exchange-alt"></i> 交换
              </button>
              <CopyButton :text="output" />
            </div>
          </div>
          <CodeEditor
            v-model="output"
            class="pane-editor"
            readonly
            placeholder="处理结果将显示在这里..."
          />
        </div>
      </template>
    </ResizableSplit>

    <div class="info-box">
      <i class="fas fa-info-circle"></i>
      <div>
        <h4>什么是 Base64?</h4>
        <p>Base64 是一种用64个字符来表示任意二进制数据的方法。常用于在 HTTP 环境下传递较长的标识信息。</p>
        <h4>使用场景:</h4>
        <ul>
          <li>电子邮件附件编码</li>
          <li>URL 中的参数编码</li>
          <li>图片、字体等资源的 Data URI</li>
          <li>Basic HTTP 认证</li>
        </ul>
      </div>
    </div>
  </div>
</template>

<style scoped>
.base64-tool {
  /* 壳层 body/main-wrapper 为 overflow:hidden，本页自行承担纵向滚动 */
  height: 100%;
  overflow-y: auto;
  width: min(1400px, 100%);
  margin: 0 auto;
  padding: 20px;
  box-sizing: border-box;
}

.mode-selector {
  display: flex;
  gap: 10px;
  margin-bottom: 30px;
}

.mode-btn {
  flex: 1;
  padding: 15px 20px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 2px solid var(--border-color);
  border-radius: 8px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  font-size: 16px;
  color: var(--text-secondary);
  transition: var(--transition);
}

.mode-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
}

.mode-btn.active {
  background: var(--primary);
  color: white;
  border-color: var(--primary);
}

.editor-split {
  margin-bottom: 20px;
}

.editor-section,
.output-section {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 12px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 16px 20px;
  box-shadow: var(--shadow);
}

/* 编辑器撑满分栏高度，由分隔条而非 textarea 角标调整大小 */
.pane-editor {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

.pane-editor :deep(.code-textarea),
.pane-editor :deep(.code-display) {
  flex: 1;
  min-height: 0;
  height: 100%;
  resize: none;
  overflow: auto;
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.section-header h3 {
  font-size: 18px;
  color: var(--text-primary);
  margin: 0;
}

.section-actions {
  display: flex;
  gap: 8px;
}

.action-btn {
  padding: 6px 12px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
  border-radius: 6px;
  cursor: pointer;
  font-size: 14px;
  display: flex;
  align-items: center;
  gap: 6px;
  transition: var(--transition);
}

.action-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
}

.process-btn {
  flex: none;
  width: 100%;
  padding: 10px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 8px;
  font-size: 16px;
  font-weight: 600;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  transition: var(--transition);
}

.process-btn:hover:not(:disabled) {
  background: var(--secondary);
  transform: translateY(-2px);
  box-shadow: 0 6px 20px rgba(67, 97, 238, 0.3);
}

.process-btn:disabled {
  background: #ccc;
  cursor: not-allowed;
}

.info-box {
  background: color-mix(in srgb, var(--primary) 8%, var(--bg-secondary));
  border-left: 4px solid var(--primary);
  padding: 20px;
  border-radius: 8px;
  display: flex;
  gap: 15px;
}

.info-box i {
  color: var(--primary);
  font-size: 24px;
  flex-shrink: 0;
}

.info-box h4 {
  margin: 0 0 10px 0;
  color: var(--text-primary);
  font-size: 16px;
}

.info-box p {
  margin: 0 0 10px 0;
  color: var(--text-secondary);
  line-height: 1.6;
}

.info-box ul {
  margin: 0;
  padding-left: 20px;
  color: var(--text-secondary);
}

.info-box li {
  margin-bottom: 5px;
  line-height: 1.6;
}
</style>
