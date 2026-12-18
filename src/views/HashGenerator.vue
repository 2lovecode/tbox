<script lang="ts" setup>
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PageHeader from '@/components/PageHeader.vue'
import CodeEditor from '@/components/CodeEditor.vue'
import CopyButton from '@/components/CopyButton.vue'
import { useClipboard } from '@/composables/useClipboard'
import { useToast } from '@/composables/useToast'
import { useToolShortcuts } from '@/composables/useToolShortcuts'

const input = ref('')
const rawResults = ref<Record<string, string>>({})
const selectedAlgorithm = ref('all')
const uppercase = ref(false)
const isProcessing = ref(false)

const toast = useToast()
const { copy } = useClipboard()

const hashResults = computed(() => {
  const out: Record<string, string> = {}
  for (const [k, v] of Object.entries(rawResults.value)) {
    out[k] = uppercase.value ? v.toUpperCase() : v.toLowerCase()
  }
  return out
})

useToolShortcuts(
  '/hash-generator',
  {
    run: () => { void generateHash() },
    copy: () => {
      const first = Object.values(hashResults.value)[0]
      if (first) void copy(first)
    },
    clear: () => clear(),
  },
  [
    { id: 'hash-run', group: '工具', description: '计算哈希值', spec: { key: 'Enter', meta: true } },
    { id: 'hash-copy', group: '结果', description: '复制首个哈希结果', spec: { key: 'C', meta: true, shift: true } },
    { id: 'hash-clear', group: '工具', description: '清空输入与结果', spec: { key: 'L', meta: true } },
  ],
)

const algorithms = [
  { value: 'all', label: '全部算法' },
  { value: 'md5', label: 'MD5' },
  { value: 'sha1', label: 'SHA-1' },
  { value: 'sha256', label: 'SHA-256' },
  { value: 'sha384', label: 'SHA-384' },
  { value: 'sha512', label: 'SHA-512' },
]

function bufferToHex(buffer: ArrayBuffer): string {
  return Array.from(new Uint8Array(buffer), (b) => b.toString(16).padStart(2, '0')).join('')
}

async function computeSha384(text: string): Promise<string> {
  const data = new TextEncoder().encode(text)
  const buf = await crypto.subtle.digest('SHA-384', data)
  return bufferToHex(buf)
}

async function generateHash() {
  if (!input.value) {
    toast.warning('请输入要计算哈希值的内容')
    return
  }

  isProcessing.value = true
  try {
    const val = input.value
    if (selectedAlgorithm.value === 'all') {
      const [md5, sha1, sha256, sha384, sha512] = await Promise.all([
        invoke<string>('md5_hash', { input: val }),
        invoke<string>('sha1_hash', { input: val }),
        invoke<string>('sha256_hash', { input: val }),
        computeSha384(val),
        invoke<string>('sha512_hash', { input: val }),
      ])
      rawResults.value = {
        MD5: md5,
        'SHA-1': sha1,
        'SHA-256': sha256,
        'SHA-384': sha384,
        'SHA-512': sha512,
      }
    } else if (selectedAlgorithm.value === 'md5') {
      rawResults.value = { MD5: await invoke<string>('md5_hash', { input: val }) }
    } else if (selectedAlgorithm.value === 'sha1') {
      rawResults.value = { 'SHA-1': await invoke<string>('sha1_hash', { input: val }) }
    } else if (selectedAlgorithm.value === 'sha256') {
      rawResults.value = { 'SHA-256': await invoke<string>('sha256_hash', { input: val }) }
    } else if (selectedAlgorithm.value === 'sha384') {
      rawResults.value = { 'SHA-384': await computeSha384(val) }
    } else {
      rawResults.value = { 'SHA-512': await invoke<string>('sha512_hash', { input: val }) }
    }
    toast.success('哈希值生成成功')
  } catch (error) {
    toast.error(`生成失败：${error instanceof Error ? error.message : String(error)}`)
  } finally {
    isProcessing.value = false
  }
}

function clear() {
  input.value = ''
  rawResults.value = {}
}

function loadExample() {
  input.value = 'Hello World!'
}
</script>

<template>
  <div class="hash-generator">
    <PageHeader
      title="哈希生成器"
      description="支持标准 MD5、SHA-1、SHA-256、SHA-384、SHA-512 摘要计算与大小写切换"
      :show-back="true"
    />

    <div class="settings">
      <div class="setting-group">
        <label>哈希算法</label>
        <select v-model="selectedAlgorithm">
          <option v-for="algo in algorithms" :key="algo.value" :value="algo.value">
            {{ algo.label }}
          </option>
        </select>
      </div>
      <label class="upper-chk">
        <input type="checkbox" v-model="uppercase" />
        大写十六进制输出
      </label>
    </div>

    <div class="input-section">
      <div class="section-header">
        <h3>输入内容</h3>
        <div class="section-actions">
          <button type="button" @click="loadExample" class="action-btn">
            <i class="fas fa-code"></i> 示例
          </button>
          <button type="button" @click="clear" class="action-btn">
            <i class="fas fa-trash"></i> 清空
          </button>
        </div>
      </div>
      <CodeEditor v-model="input" placeholder="输入要计算哈希值的内容..." :rows="8" />
    </div>

    <div class="action-section">
      <button
        type="button"
        @click="generateHash"
        :disabled="!input || isProcessing"
        class="generate-btn"
      >
        <i class="fas fa-hashtag"></i>
        {{ isProcessing ? '生成中...' : '生成哈希' }}
      </button>
    </div>

    <div v-if="Object.keys(hashResults).length > 0" class="results-section">
      <h3>哈希结果</h3>
      <div class="hash-cards">
        <div
          v-for="(hash, algorithm) in hashResults"
          :key="algorithm"
          class="hash-card"
        >
          <div class="hash-header">
            <h4>{{ algorithm }}</h4>
            <CopyButton :text="hash" variant="action" />
          </div>
          <div class="hash-value">
            <code>{{ hash }}</code>
          </div>
        </div>
      </div>
    </div>

    <div class="info-box">
      <i class="fas fa-info-circle"></i>
      <div>
        <h4>关于哈希算法</h4>
        <p>哈希函数将任意长度数据映射为固定长度摘要，常用于数据完整性校验与数字签名。</p>
        <p class="warning">
          <strong>提示：</strong>MD5 与 SHA-1 仅建议用于非安全场景的文件校验，安全敏感场景请使用 SHA-256 及以上算法。
        </p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.hash-generator {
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
  align-items: flex-end;
  flex-wrap: wrap;
  margin-bottom: 18px;
}

.setting-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.setting-group label,
.upper-chk {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary);
}

.upper-chk {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding-bottom: 10px;
  cursor: pointer;
}

.setting-group select {
  padding: 9px 14px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-size: 14px;
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-primary);
}

.input-section {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 18px;
  box-shadow: var(--shadow);
  margin-bottom: 16px;
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.section-header h3 {
  font-size: 16px;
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
  font-size: 13px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.action-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
}

.action-section {
  margin-bottom: 22px;
}

.generate-btn {
  width: 100%;
  padding: 13px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 8px;
  font-size: 16px;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
}

.generate-btn:hover:not(:disabled) {
  background: var(--secondary);
}

.generate-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.results-section {
  margin-bottom: 22px;
}

.results-section h3 {
  font-size: 17px;
  color: var(--text-primary);
  margin: 0 0 14px;
}

.hash-cards {
  display: grid;
  gap: 12px;
}

.hash-card {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 16px;
  box-shadow: var(--shadow);
}

.hash-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 10px;
}

.hash-header h4 {
  font-size: 15px;
  font-weight: 600;
  color: var(--primary);
  margin: 0;
}

.hash-value {
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 12px;
  word-break: break-all;
}

.hash-value code {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13.5px;
  color: var(--text-primary);
}

.info-box {
  background: color-mix(in srgb, var(--primary) 8%, var(--bg-secondary));
  border-left: 4px solid var(--primary);
  padding: 16px 18px;
  border-radius: 8px;
  display: flex;
  gap: 14px;
}

.info-box i {
  color: var(--primary);
  font-size: 20px;
  flex-shrink: 0;
}

.info-box h4 {
  margin: 0 0 8px 0;
  color: var(--text-primary);
  font-size: 15px;
}

.info-box p {
  margin: 0 0 8px 0;
  color: var(--text-secondary);
  font-size: 13px;
  line-height: 1.55;
}

.info-box .warning {
  margin: 8px 0 0 0;
  padding: 10px;
  background: color-mix(in srgb, var(--warning, #b45309) 12%, transparent);
  border-left: 3px solid var(--warning, #b45309);
  border-radius: 4px;
  color: var(--text-primary);
}
</style>
