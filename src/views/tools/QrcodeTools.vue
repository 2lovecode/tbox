<template>
  <div class="qrcode-tools">
    <PageHeader title="二维码/条形码工具" description="生成与解析二维码、生成 CODE128/EAN13/EAN8/UPC/CODE39 条形码" :show-back="true" />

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

    <!-- 生成二维码 -->
    <div v-if="currentTab === 'generate'" class="tool-section">
      <h3>生成二维码</h3>
      <div class="input-group">
        <label>文本内容:</label>
        <textarea v-model="qrText" rows="4" placeholder="请输入要生成二维码的文本内容"></textarea>
      </div>
      <div class="input-group">
        <label>尺寸 (px):</label>
        <input type="number" v-model="qrSize" min="100" max="1000" step="50" />
      </div>
      <button @click="generateQRCode" :disabled="loading">
        {{ loading ? '生成中...' : '生成二维码' }}
      </button>
      <div v-if="qrResult" class="result">
        <h4>二维码:</h4>
        <div class="qrcode-image">
          <img :src="qrResult" alt="QR Code" />
        </div>
        <div class="result-actions">
          <button type="button" class="download-btn" @click="downloadImage(qrResult, 'qrcode')">下载图片</button>
        </div>
      </div>
    </div>

    <!-- 解析二维码 -->
    <div v-if="currentTab === 'parse'" class="tool-section">
      <h3>解析二维码</h3>
      <div class="input-group">
        <label>上传二维码图片:</label>
        <input type="file" @change="handleQRImageUpload" accept="image/*" />
      </div>
      <div v-if="qrImageData" class="preview">
        <h4>预览:</h4>
        <img :src="qrImageData" alt="Uploaded QR Code" style="max-width: 300px;" />
      </div>
      <button @click="parseQRCode" :disabled="loading || !qrImageData">
        {{ loading ? '解析中...' : '解析二维码' }}
      </button>
      <div v-if="parseResult" class="result">
        <h4>解析结果:</h4>
        <div class="result-row">
          <code>{{ parseResult }}</code>
          <CopyButton :text="parseResult" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- 生成条形码 -->
    <div v-if="currentTab === 'barcode'" class="tool-section">
      <h3>生成条形码</h3>
      <div class="input-group">
        <label>条形码内容:</label>
        <input v-model="barcodeText" placeholder="请输入条形码内容（数字或字母）" />
      </div>
      <div class="input-group">
        <label>条形码类型:</label>
        <select v-model="barcodeType">
          <option value="CODE128">CODE128 (通用)</option>
          <option value="EAN13">EAN-13 (商品)</option>
          <option value="EAN8">EAN-8</option>
          <option value="UPC">UPC (北美商品)</option>
          <option value="CODE39">CODE39</option>
        </select>
      </div>
      <button @click="generateBarcode" :disabled="loading">
        {{ loading ? '生成中...' : '生成条形码' }}
      </button>
      <div v-if="barcodeResult" class="result">
        <h4>条形码:</h4>
        <div class="qrcode-image">
          <img :src="barcodeResult" alt="Barcode" />
        </div>
        <div class="result-actions">
          <button type="button" class="download-btn" @click="downloadImage(barcodeResult, 'barcode')">下载图片</button>
        </div>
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

const currentTab = ref('generate');
const loading = ref(false);
const error = ref('');

const qrText = ref('');
const qrSize = ref(300);
const qrResult = ref('');

const qrImageData = ref('');
const parseResult = ref('');

const barcodeText = ref('');
const barcodeType = ref('CODE128');
const barcodeResult = ref('');

const tabs = [
  { id: 'generate', name: '生成二维码' },
  { id: 'parse', name: '解析二维码' },
  { id: 'barcode', name: '生成条形码' }
];

async function generateQRCode() {
  try {
    loading.value = true;
    error.value = '';
    qrResult.value = await invoke('generate_qrcode', {
      text: qrText.value,
      size: qrSize.value
    });
  } catch (e: any) {
    error.value = e.toString();
    qrResult.value = '';
  } finally {
    loading.value = false;
  }
}

function handleQRImageUpload(event: Event) {
  const target = event.target as HTMLInputElement;
  const file = target.files?.[0];
  if (file) {
    const reader = new FileReader();
    reader.onload = (e) => {
      qrImageData.value = e.target?.result as string;
      parseResult.value = '';
    };
    reader.readAsDataURL(file);
  }
}

async function parseQRCode() {
  try {
    loading.value = true;
    error.value = '';
    parseResult.value = await invoke('parse_qrcode', {
      imageData: qrImageData.value
    });
  } catch (e: any) {
    error.value = e.toString();
    parseResult.value = '';
  } finally {
    loading.value = false;
  }
}

async function generateBarcode() {
  try {
    loading.value = true;
    error.value = '';
    barcodeResult.value = await invoke('generate_barcode', {
      text: barcodeText.value,
      barcodeType: barcodeType.value
    });
  } catch (e: any) {
    error.value = e.toString();
    barcodeResult.value = '';
  } finally {
    loading.value = false;
  }
}

function downloadImage(dataUrl: string, name: string) {
  if (!dataUrl) return;
  const ext = dataUrl.startsWith('data:image/svg') ? 'svg' : 'png';
  const a = document.createElement('a');
  a.href = dataUrl;
  a.download = `${name}.${ext}`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
}
</script>

<style scoped>
.qrcode-tools {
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

.tabs button:disabled {
  opacity: 0.6;
  cursor: not-allowed;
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
  max-width: 500px;
  padding: 8px 10px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-family: inherit;
}

.input-group textarea {
  resize: vertical;
  min-height: 80px;
}

button {
  padding: 8px 16px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 6px;
  cursor: pointer;
}

button:hover:not(:disabled) {
  background: var(--secondary);
}

button:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.result {
  margin-top: 20px;
  padding: 15px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.qrcode-image {
  display: flex;
  justify-content: center;
  padding: 20px;
  background: #ffffff; /* keep white quiet-zone for scanner contrast in dark mode */
  border-radius: 6px;
}

.qrcode-image img {
  max-width: 100%;
  height: auto;
}

.result-actions {
  margin-top: 12px;
  display: flex;
  justify-content: center;
}

.result-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.result-row code {
  flex: 1;
}

.preview {
  margin-top: 15px;
  padding: 10px;
  background: var(--bg-secondary);
  border-radius: 6px;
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
