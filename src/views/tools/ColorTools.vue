<template>
  <div class="color-tools">
    <PageHeader title="颜色转换工具" description="RGB / HEX / HSL / HSV 互转、随机配色与亮度调整" :show-back="true" />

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

    <!-- RGB to HEX -->
    <div v-if="currentTab === 'rgb2hex'" class="tool-section">
      <h3>RGB 转 HEX</h3>
      <div class="input-group picker-row">
        <label>取色器:</label>
        <input type="color" :value="pickerHex" @input="onPickerInput" class="color-picker" />
      </div>
      <div class="input-group">
        <label>R (0-255):</label>
        <input type="number" v-model="rgb.r" min="0" max="255" />
      </div>
      <div class="input-group">
        <label>G (0-255):</label>
        <input type="number" v-model="rgb.g" min="0" max="255" />
      </div>
      <div class="input-group">
        <label>B (0-255):</label>
        <input type="number" v-model="rgb.b" min="0" max="255" />
      </div>
      <button @click="convertRgbToHex">转换</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <div class="color-preview" :style="{ backgroundColor: result }"></div>
        <div class="result-row">
          <code>{{ result }}</code>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- HEX to RGB -->
    <div v-if="currentTab === 'hex2rgb'" class="tool-section">
      <h3>HEX 转 RGB</h3>
      <div class="input-group picker-row">
        <label>HEX 颜色:</label>
        <div class="hex-input-wrap">
          <input type="color" :value="pickerHex" @input="onPickerInput" class="color-picker" />
          <input v-model="hexInput" placeholder="#FF0000 或 FF0000" />
        </div>
      </div>
      <button @click="convertHexToRgb">转换</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <div class="result-row">
          <code>{{ result }}</code>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- RGB to HSL -->
    <div v-if="currentTab === 'rgb2hsl'" class="tool-section">
      <h3>RGB 转 HSL</h3>
      <div class="input-group">
        <label>R (0-255):</label>
        <input type="number" v-model="rgb.r" min="0" max="255" />
      </div>
      <div class="input-group">
        <label>G (0-255):</label>
        <input type="number" v-model="rgb.g" min="0" max="255" />
      </div>
      <div class="input-group">
        <label>B (0-255):</label>
        <input type="number" v-model="rgb.b" min="0" max="255" />
      </div>
      <button @click="convertRgbToHsl">转换</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <div class="result-row">
          <code>{{ result }}</code>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- RGB to HSV -->
    <div v-if="currentTab === 'rgb2hsv'" class="tool-section">
      <h3>RGB 转 HSV</h3>
      <div class="input-group">
        <label>R (0-255):</label>
        <input type="number" v-model="rgb.r" min="0" max="255" />
      </div>
      <div class="input-group">
        <label>G (0-255):</label>
        <input type="number" v-model="rgb.g" min="0" max="255" />
      </div>
      <div class="input-group">
        <label>B (0-255):</label>
        <input type="number" v-model="rgb.b" min="0" max="255" />
      </div>
      <button @click="convertRgbToHsv">转换</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <div class="result-row">
          <code>{{ result }}</code>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- 随机颜色 -->
    <div v-if="currentTab === 'random'" class="tool-section">
      <h3>生成随机颜色</h3>
      <button @click="generateRandomColor">生成随机颜色</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <div class="color-preview" :style="{ backgroundColor: result }"></div>
        <div class="result-row">
          <code>{{ result }}</code>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- 调整亮度 -->
    <div v-if="currentTab === 'brightness'" class="tool-section">
      <h3>调整颜色亮度</h3>
      <div class="input-group picker-row">
        <label>HEX 颜色:</label>
        <div class="hex-input-wrap">
          <input type="color" :value="pickerHex" @input="onPickerInput" class="color-picker" />
          <input v-model="hexInput" placeholder="#FF0000" />
        </div>
      </div>
      <div class="input-group">
        <label>亮度调整 (%):</label>
        <input type="number" v-model="brightnessPercent" placeholder="-100 到 100" />
      </div>
      <button @click="adjustBrightness">调整</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <div class="color-preview" :style="{ backgroundColor: result }"></div>
        <div class="result-row">
          <code>{{ result }}</code>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <div v-if="error" class="error">
      {{ error }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import PageHeader from '@/components/PageHeader.vue';
import CopyButton from '@/components/CopyButton.vue';

const currentTab = ref('rgb2hex');
const result = ref('');
const error = ref('');

const rgb = ref({
  r: 255,
  g: 0,
  b: 0
});

const hexInput = ref('#FF0000');
const brightnessPercent = ref(0);

const pickerHex = computed(() => {
  const raw = hexInput.value.trim().replace(/^#/, '');
  if (/^[0-9a-fA-F]{6}$/.test(raw)) return `#${raw}`;
  if (/^[0-9a-fA-F]{3}$/.test(raw)) {
    return `#${raw[0]}${raw[0]}${raw[1]}${raw[1]}${raw[2]}${raw[2]}`;
  }
  return '#ff0000';
});

function onPickerInput(e: Event) {
  const val = (e.target as HTMLInputElement).value;
  hexInput.value = val.toUpperCase();
  const clean = val.replace('#', '');
  rgb.value = {
    r: parseInt(clean.slice(0, 2), 16),
    g: parseInt(clean.slice(2, 4), 16),
    b: parseInt(clean.slice(4, 6), 16),
  };
}

const tabs = [
  { id: 'rgb2hex', name: 'RGB转HEX' },
  { id: 'hex2rgb', name: 'HEX转RGB' },
  { id: 'rgb2hsl', name: 'RGB转HSL' },
  { id: 'rgb2hsv', name: 'RGB转HSV' },
  { id: 'random', name: '随机颜色' },
  { id: 'brightness', name: '调整亮度' }
];

async function convertRgbToHex() {
  try {
    error.value = '';
    result.value = await invoke('rgb_to_hex', {
      r: rgb.value.r,
      g: rgb.value.g,
      b: rgb.value.b
    });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function convertHexToRgb() {
  try {
    error.value = '';
    const rgb = await invoke<[number, number, number]>('hex_to_rgb', { hex: hexInput.value });
    result.value = `R: ${rgb[0]}, G: ${rgb[1]}, B: ${rgb[2]}`;
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function convertRgbToHsl() {
  try {
    error.value = '';
    const hsl = await invoke<[number, number, number]>('rgb_to_hsl', {
      r: rgb.value.r,
      g: rgb.value.g,
      b: rgb.value.b
    });
    result.value = `H: ${hsl[0].toFixed(2)}°, S: ${hsl[1].toFixed(2)}%, L: ${hsl[2].toFixed(2)}%`;
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function convertRgbToHsv() {
  try {
    error.value = '';
    const hsv = await invoke<[number, number, number]>('rgb_to_hsv', {
      r: rgb.value.r,
      g: rgb.value.g,
      b: rgb.value.b
    });
    result.value = `H: ${hsv[0].toFixed(2)}°, S: ${hsv[1].toFixed(2)}%, V: ${hsv[2].toFixed(2)}%`;
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function generateRandomColor() {
  try {
    error.value = '';
    result.value = await invoke('random_color');
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function adjustBrightness() {
  try {
    error.value = '';
    result.value = await invoke('adjust_brightness', {
      hex: hexInput.value,
      percent: brightnessPercent.value
    });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}
</script>

<style scoped>
.color-tools {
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

.input-group input:not([type="color"]) {
  width: 100%;
  max-width: 400px;
  padding: 8px 10px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
}

.hex-input-wrap {
  display: flex;
  align-items: center;
  gap: 10px;
  max-width: 400px;
}

.color-picker {
  width: 44px;
  height: 36px;
  padding: 2px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  cursor: pointer;
}

.result-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.result-row code {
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

.result {
  margin-top: 20px;
  padding: 15px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.color-preview {
  width: 100px;
  height: 100px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  margin: 10px 0;
}

code {
  display: block;
  padding: 10px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  color: var(--text-primary);
  border-radius: 6px;
  font-size: 14px;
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
