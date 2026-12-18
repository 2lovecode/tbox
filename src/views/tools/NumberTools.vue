<template>
  <div class="number-tools">
    <PageHeader title="数值转换工具" description="十进制/十六进制/二进制/八进制互转、科学计数法、罗马数字与分数转换" :show-back="true" />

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

    <!-- 进制转换 -->
    <div v-if="currentTab === 'base'" class="tool-section">
      <h3>进制转换</h3>
      <div class="converter-grid">
        <div class="input-group">
          <label>十进制:</label>
          <input v-model="baseNumbers.decimal" @input="convertFromDecimal" placeholder="输入十进制数字" />
        </div>
        <div class="input-group">
          <label>十六进制:</label>
          <input v-model="baseNumbers.hex" @input="convertFromHex" placeholder="输入十六进制数字" />
        </div>
        <div class="input-group">
          <label>二进制:</label>
          <input v-model="baseNumbers.binary" @input="convertFromBinary" placeholder="输入二进制数字" />
        </div>
        <div class="input-group">
          <label>八进制:</label>
          <input v-model="baseNumbers.octal" @input="convertFromOctal" placeholder="输入八进制数字" />
        </div>
      </div>
    </div>

    <!-- 科学计数法 -->
    <div v-if="currentTab === 'scientific'" class="tool-section">
      <h3>科学计数法转换</h3>
      <div class="input-group">
        <label>科学计数法:</label>
        <input v-model="scientificInput" placeholder="例如: 1.23e4" />
      </div>
      <button @click="convertScientific">转换为小数</button>
      <div v-if="result" class="result">
        <h4>结果:</h4>
        <div class="result-row">
          <code>{{ result }}</code>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- 罗马数字 -->
    <div v-if="currentTab === 'roman'" class="tool-section">
      <h3>罗马数字转换</h3>
      <div class="input-group">
        <label>数字 (1-3999):</label>
        <input type="number" v-model="romanNumber" min="1" max="3999" placeholder="输入数字" />
      </div>
      <button @click="convertToRoman">数字转罗马数字</button>

      <div class="input-group" style="margin-top: 15px;">
        <label>罗马数字:</label>
        <input v-model="romanInput" placeholder="输入罗马数字" />
      </div>
      <button @click="convertFromRoman">罗马数字转数字</button>

      <div v-if="result" class="result">
        <h4>结果:</h4>
        <div class="result-row">
          <code>{{ result }}</code>
          <CopyButton :text="result" label="复制" variant="action" />
        </div>
      </div>
    </div>

    <!-- 分数转换 -->
    <div v-if="currentTab === 'fraction'" class="tool-section">
      <h3>分数转换</h3>
      <div class="input-group">
        <label>分子:</label>
        <input type="number" v-model="fractionNumerator" placeholder="分子" />
      </div>
      <div class="input-group">
        <label>分母:</label>
        <input type="number" v-model="fractionDenominator" placeholder="分母" />
      </div>
      <button @click="convertFractionToDecimal">分数转小数</button>

      <div class="input-group" style="margin-top: 15px;">
        <label>小数:</label>
        <input type="number" step="any" v-model="decimalInput" placeholder="输入小数" />
      </div>
      <button @click="convertDecimalToFraction">小数转分数</button>

      <div v-if="result" class="result">
        <h4>结果:</h4>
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
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import PageHeader from '@/components/PageHeader.vue';
import CopyButton from '@/components/CopyButton.vue';

const currentTab = ref('base');
const error = ref('');
const result = ref('');

const baseNumbers = ref({
  decimal: '',
  hex: '',
  binary: '',
  octal: ''
});

const scientificInput = ref('');
const romanNumber = ref(0);
const romanInput = ref('');
const fractionNumerator = ref(0);
const fractionDenominator = ref(1);
const decimalInput = ref(0);

const tabs = [
  { id: 'base', name: '进制转换' },
  { id: 'scientific', name: '科学计数法' },
  { id: 'roman', name: '罗马数字' },
  { id: 'fraction', name: '分数转换' }
];

async function convertFromDecimal() {
  try {
    if (!baseNumbers.value.decimal) {
      baseNumbers.value.hex = '';
      baseNumbers.value.binary = '';
      baseNumbers.value.octal = '';
      return;
    }
    baseNumbers.value.hex = await invoke('dec_to_hex', { num: baseNumbers.value.decimal });
    baseNumbers.value.binary = await invoke('dec_to_binary', { num: baseNumbers.value.decimal });
    baseNumbers.value.octal = await invoke('dec_to_octal', { num: baseNumbers.value.decimal });
    error.value = '';
  } catch (e: any) {
    error.value = e.toString();
  }
}

async function convertFromHex() {
  try {
    if (!baseNumbers.value.hex) {
      baseNumbers.value.decimal = '';
      baseNumbers.value.binary = '';
      baseNumbers.value.octal = '';
      return;
    }
    const dec = await invoke<string>('hex_to_dec', { hex: baseNumbers.value.hex });
    baseNumbers.value.decimal = dec;
    baseNumbers.value.binary = await invoke<string>('dec_to_binary', { num: dec });
    baseNumbers.value.octal = await invoke<string>('dec_to_octal', { num: dec });
    error.value = '';
  } catch (e: any) {
    error.value = e.toString();
  }
}

async function convertFromBinary() {
  try {
    if (!baseNumbers.value.binary) {
      baseNumbers.value.decimal = '';
      baseNumbers.value.hex = '';
      baseNumbers.value.octal = '';
      return;
    }
    const dec = await invoke<string>('binary_to_dec', { binary: baseNumbers.value.binary });
    baseNumbers.value.decimal = dec;
    baseNumbers.value.hex = await invoke<string>('dec_to_hex', { num: dec });
    baseNumbers.value.octal = await invoke<string>('dec_to_octal', { num: dec });
    error.value = '';
  } catch (e: any) {
    error.value = e.toString();
  }
}

async function convertFromOctal() {
  try {
    if (!baseNumbers.value.octal) {
      baseNumbers.value.decimal = '';
      baseNumbers.value.hex = '';
      baseNumbers.value.binary = '';
      return;
    }
    const dec = await invoke<string>('octal_to_dec', { octal: baseNumbers.value.octal });
    baseNumbers.value.decimal = dec;
    baseNumbers.value.hex = await invoke<string>('dec_to_hex', { num: dec });
    baseNumbers.value.binary = await invoke<string>('dec_to_binary', { num: dec });
    error.value = '';
  } catch (e: any) {
    error.value = e.toString();
  }
}

async function convertScientific() {
  try {
    error.value = '';
    result.value = await invoke('scientific_to_decimal', { num: scientificInput.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function convertToRoman() {
  try {
    error.value = '';
    result.value = await invoke('to_roman', { num: romanNumber.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function convertFromRoman() {
  try {
    error.value = '';
    const num = await invoke<string>('from_roman', { roman: romanInput.value });
    result.value = num.toString();
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function convertFractionToDecimal() {
  try {
    error.value = '';
    result.value = await invoke('fraction_to_decimal', {
      numerator: fractionNumerator.value,
      denominator: fractionDenominator.value
    });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}

async function convertDecimalToFraction() {
  try {
    error.value = '';
    result.value = await invoke('decimal_to_fraction', { decimal: decimalInput.value });
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
  }
}
</script>

<style scoped>
.number-tools {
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

.converter-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 15px;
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

.input-group input {
  width: 100%;
  max-width: 500px;
  padding: 8px 10px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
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

code {
  display: block;
  padding: 10px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  color: var(--text-primary);
  border-radius: 6px;
  font-size: 14px;
}

.result-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.result-row code {
  flex: 1;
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
