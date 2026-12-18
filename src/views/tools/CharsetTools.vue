<template>
  <div class="charset-tools">
    <PageHeader
      title="字符编码工具"
      description="编码检测、UTF-8/GBK 转换、URL/HTML 实体与 Punycode 编解码"
      :show-back="true"
    />

    <div class="tabs">
      <button
        v-for="tab in tabs"
        :key="tab.id"
        :class="{ active: currentTab === tab.id }"
        @click="currentTab = tab.id"
      >
        {{ tab.name }}
      </button>
    </div>

    <!-- 检测编码 -->
    <div v-if="currentTab === 'detect'" class="tool-section">
      <h3>检测文本编码</h3>
      <div class="input-group">
        <label>文本:</label>
        <textarea v-model="detectText" rows="6" placeholder="输入要检测编码的文本"></textarea>
      </div>
      <button @click="detectEncoding">检测编码</button>
      <div v-if="result" class="result">
        <h4>检测结果:</h4>
        <div class="result-row">
          <div class="encoding-result">{{ result }}</div>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- 编码转换 -->
    <div v-if="currentTab === 'convert'" class="tool-section">
      <h3>编码转换</h3>
      <div class="input-group">
        <label>源文本:</label>
        <textarea v-model="convertText" rows="4" placeholder="输入要转换的文本"></textarea>
      </div>
      <div class="select-group">
        <div class="input-group">
          <label>源编码:</label>
          <select v-model="fromEncoding">
            <option value="utf-8">UTF-8</option>
            <option value="gbk">GBK</option>
          </select>
        </div>
        <div class="input-group">
          <label>目标编码:</label>
          <select v-model="toEncoding">
            <option value="utf-8">UTF-8</option>
            <option value="gbk">GBK</option>
          </select>
        </div>
      </div>
      <button @click="convertEncoding">转换</button>
      <div v-if="result" class="result">
        <h4>转换结果:</h4>
        <code>{{ result }}</code>
        <CopyButton :text="result" label="复制" variant="action" />
      </div>
    </div>

    <!-- URL 编解码 -->
    <div v-if="currentTab === 'url'" class="tool-section">
      <h3>URL 编解码</h3>
      <div class="input-group">
        <label>文本:</label>
        <textarea v-model="urlText" rows="4" placeholder="输入要编解码的文本"></textarea>
      </div>
      <button @click="urlEncode">URL 编码</button>
      <button @click="urlDecode" style="margin-left: 10px;">URL 解码</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <code>{{ result }}</code>
        <CopyButton :text="result" label="复制" variant="action" />
      </div>
    </div>

    <!-- HTML 实体编解码 -->
    <div v-if="currentTab === 'html'" class="tool-section">
      <h3>HTML 实体编解码</h3>
      <div class="input-group">
        <label>文本:</label>
        <textarea v-model="htmlText" rows="4" placeholder="输入要编解码的文本"></textarea>
      </div>
      <button @click="htmlEncode">HTML 编码</button>
      <button @click="htmlDecode" style="margin-left: 10px;">HTML 解码</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <code>{{ result }}</code>
        <CopyButton :text="result" label="复制" variant="action" />
      </div>
    </div>

    <!-- Punycode -->
    <div v-if="currentTab === 'punycode'" class="tool-section">
      <h3>Punycode 转换 (IDN 域名)</h3>
      <div class="input-group">
        <label>域名:</label>
        <input v-model="punycodeDomain" placeholder="输入域名（中文或国际化域名）" />
      </div>
      <button @click="punycodeEncode">Punycode 编码</button>
      <button @click="punycodeDecode" style="margin-left: 10px;">Punycode 解码</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <code>{{ result }}</code>
        <CopyButton :text="result" label="复制" variant="action" />
      </div>
    </div>

    <div v-if="error" class="error">
      {{ error }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import PageHeader from '@/components/PageHeader.vue';
import CopyButton from '@/components/CopyButton.vue';
import { useClipboard } from '@/composables/useClipboard';
import { useToolShortcuts } from '@/composables/useToolShortcuts';

const currentTab = ref('detect');
const error = ref('');

const { copy } = useClipboard();

useToolShortcuts(
  '/charset-tools',
  {
    copy: () => { void copy(result.value); },
  },
  [
    { id: 'charset-copy', group: '结果', description: '复制当前结果', spec: { key: 'C', meta: true, shift: true } },
  ],
);
const result = ref('');

const detectText = ref('');
const convertText = ref('');
const fromEncoding = ref('utf-8');
const toEncoding = ref('gbk');
const urlText = ref('');
const htmlText = ref('');
const punycodeDomain = ref('');

const tabs = [
  { id: 'detect', name: '检测编码' },
  { id: 'convert', name: '编码转换' },
  { id: 'url', name: 'URL 编解码' },
  { id: 'html', name: 'HTML 实体' },
  { id: 'punycode', name: 'Punycode' }
];

async function detectEncoding() {
  try {
    error.value = '';
    result.value = await invoke('detect_encoding', { text: detectText.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function convertEncoding() {
  try {
    error.value = '';
    result.value = await invoke('convert_encoding', {
      text: convertText.value,
      from: fromEncoding.value,
      to: toEncoding.value
    });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function urlEncode() {
  try {
    error.value = '';
    result.value = await invoke('url_encode_component', { input: urlText.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function urlDecode() {
  try {
    error.value = '';
    result.value = await invoke('url_decode_component', { input: urlText.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function htmlEncode() {
  try {
    error.value = '';
    result.value = await invoke('html_entity_encode', { input: htmlText.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function htmlDecode() {
  try {
    error.value = '';
    result.value = await invoke('html_entity_decode', { input: htmlText.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function punycodeEncode() {
  try {
    error.value = '';
    result.value = await invoke('punycode_encode', { input: punycodeDomain.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function punycodeDecode() {
  try {
    error.value = '';
    result.value = await invoke('punycode_decode', { input: punycodeDomain.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

// 复制按钮已切到 CopyButton + useClipboard。
</script>

<style scoped>
.charset-tools {
  /* 壳层 body/main-wrapper 为 overflow:hidden，本页自行承担纵向滚动 */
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
  margin-bottom: 20px;
  border-bottom: 1px solid var(--shell-divider, var(--border-color));
  padding-bottom: 10px;
  flex-wrap: wrap;
}

.tabs button {
  padding: 8px 16px;
  border: 1px solid var(--border-color);
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: 8px;
}

.tabs button.active {
  background: var(--primary);
  border-color: var(--primary);
  color: white;
}

.tool-section {
  margin-top: 20px;
}

.input-group {
  margin-bottom: 15px;
}

.input-group label {
  display: block;
  margin-bottom: 5px;
  font-weight: bold;
  color: var(--text-secondary);
}

.input-group input,
.input-group textarea,
.input-group select {
  width: 100%;
  max-width: 600px;
  padding: 8px 10px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-family: inherit;
}

.input-group textarea {
  resize: vertical;
}

.select-group {
  display: flex;
  gap: 20px;
  margin-bottom: 15px;
}

.select-group .input-group {
  flex: 1;
}

button {
  padding: 8px 16px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 6px;
  cursor: pointer;
}

button:hover {
  background: var(--secondary);
}

.copy-btn {
  margin-top: 10px;
  font-size: 12px;
  padding: 4px 8px;
}

.result {
  margin-top: 20px;
  padding: 15px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.result-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.encoding-result {
  flex: 1;
  padding: 10px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  color: var(--text-primary);
  border-radius: 6px;
  font-size: 16px;
  font-weight: bold;
}

code {
  display: block;
  padding: 10px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  color: var(--text-primary);
  border-radius: 6px;
  font-size: 14px;
  word-break: break-all;
}

.error {
  margin-top: 20px;
  padding: 10px;
  background: color-mix(in srgb, var(--danger, #dc2626) 14%, var(--bg-secondary));
  border: 1px solid color-mix(in srgb, var(--danger, #dc2626) 35%, transparent);
  color: var(--danger, #dc2626);
  border-radius: 6px;
}
</style>
