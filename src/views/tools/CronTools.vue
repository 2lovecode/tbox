<template>
  <div class="cron-tools">
    <PageHeader title="Cron 表达式工具" description="可视化构建 Cron 表达式、校验语法、自然语言解释与常用示例" :show-back="true" />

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

    <!-- 生成 Cron 表达式 -->
    <div v-if="currentTab === 'generate'" class="tool-section">
      <h3>生成 Cron 表达式</h3>
      <div class="cron-builder">
        <div class="field-group">
          <label>分钟 (0-59):</label>
          <input type="text" v-model="cron.minute" placeholder="*" />
          <div class="preset-chips">
            <button
              v-for="preset in MINUTE_PRESETS"
              :key="preset.value"
              type="button"
              :class="['preset-chip', { active: cron.minute === preset.value }]"
              @click="cron.minute = preset.value"
            >
              {{ preset.label }}
            </button>
          </div>
        </div>

        <div class="field-group">
          <label>小时 (0-23):</label>
          <input type="text" v-model="cron.hour" placeholder="*" />
          <div class="preset-chips">
            <button
              v-for="preset in HOUR_PRESETS"
              :key="preset.value"
              type="button"
              :class="['preset-chip', { active: cron.hour === preset.value }]"
              @click="cron.hour = preset.value"
            >
              {{ preset.label }}
            </button>
          </div>
        </div>

        <div class="field-group">
          <label>日期 (1-31):</label>
          <input type="text" v-model="cron.dayOfMonth" placeholder="*" />
          <div class="preset-chips">
            <button
              v-for="preset in DAY_PRESETS"
              :key="preset.value"
              type="button"
              :class="['preset-chip', { active: cron.dayOfMonth === preset.value }]"
              @click="cron.dayOfMonth = preset.value"
            >
              {{ preset.label }}
            </button>
          </div>
        </div>

        <div class="field-group">
          <label>月份 (1-12):</label>
          <input type="text" v-model="cron.month" placeholder="*" />
          <div class="preset-chips">
            <button
              v-for="preset in MONTH_PRESETS"
              :key="preset.value"
              type="button"
              :class="['preset-chip', { active: cron.month === preset.value }]"
              @click="cron.month = preset.value"
            >
              {{ preset.label }}
            </button>
          </div>
        </div>

        <div class="field-group">
          <label>星期 (0-6):</label>
          <input type="text" v-model="cron.dayOfWeek" placeholder="*" />
          <div class="preset-chips">
            <button
              v-for="preset in WEEKDAY_PRESETS"
              :key="preset.value"
              type="button"
              :class="['preset-chip', { active: cron.dayOfWeek === preset.value }]"
              @click="cron.dayOfWeek = preset.value"
            >
              {{ preset.label }}
            </button>
          </div>
        </div>
      </div>

      <button @click="generateCron">生成 Cron 表达式</button>

      <div v-if="result" class="result">
        <h4>Cron 表达式:</h4>
        <code>{{ result }}</code>
        <CopyButton :text="result" label="复制" variant="action" />
      </div>

      <div v-if="result" class="natural-language">
        <h4>自然语言描述:</h4>
        <div v-if="naturalLanguage">{{ naturalLanguage }}</div>
        <div v-else class="loading">解析中...</div>
      </div>
    </div>

    <!-- 验证 Cron 表达式 -->
    <div v-if="currentTab === 'validate'" class="tool-section">
      <h3>验证 Cron 表达式</h3>
      <div class="input-group">
        <label>Cron 表达式:</label>
        <input v-model="validateInput" placeholder="* * * * *" />
      </div>
      <button @click="validateCron">验证</button>

      <div v-if="validateResult !== null" class="result">
        <h4>验证结果:</h4>
        <div :class="validateResult ? 'success' : 'fail'">
          {{ validateResult ? '✓ 有效的 Cron 表达式' : validateError }}
        </div>
      </div>
    </div>

    <!-- Cron 表达式解释 -->
    <div v-if="currentTab === 'explain'" class="tool-section">
      <h3>解释 Cron 表达式</h3>
      <div class="input-group">
        <label>Cron 表达式:</label>
        <input v-model="explainInput" placeholder="* * * * *" />
      </div>
      <button @click="explainCron">解释</button>

      <div v-if="naturalLanguage" class="result">
        <h4>自然语言描述:</h4>
        <div>{{ naturalLanguage }}</div>
      </div>
    </div>

    <!-- 常用示例 -->
    <div v-if="currentTab === 'examples'" class="tool-section">
      <h3>常用 Cron 表达式示例</h3>
      <div class="examples">
        <div v-for="example in examples" :key="example.expression" class="example-item">
          <div class="example-expression">
            <code>{{ example.expression }}</code>
            <CopyButton :text="example.expression" label="复制" variant="action" />
          </div>
          <div class="example-description">{{ example.description }}</div>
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
import { useClipboard } from '@/composables/useClipboard';
import { useToolShortcuts } from '@/composables/useToolShortcuts';

// Quick-pick presets for each cron field. Replaces the original
// `<select>` + `<input>` pair that fought over the same ref.
const MINUTE_PRESETS = [
  { value: '*', label: '任意' },
  { value: '0', label: '0' },
  { value: '5', label: '5' },
  { value: '15', label: '15' },
  { value: '30', label: '30' },
  { value: '*/5', label: '/5' },
  { value: '*/10', label: '/10' },
  { value: '*/15', label: '/15' },
  { value: '*/30', label: '/30' },
];
const HOUR_PRESETS = [
  { value: '*', label: '任意' },
  { value: '0', label: '0' },
  { value: '6', label: '6' },
  { value: '9', label: '9' },
  { value: '12', label: '12' },
  { value: '18', label: '18' },
];
const DAY_PRESETS = [
  { value: '*', label: '任意' },
  { value: '1', label: '1' },
  { value: '15', label: '15' },
  { value: 'L', label: '最后一天' },
];
const MONTH_PRESETS = [
  { value: '*', label: '任意' },
  { value: '1', label: '1月' },
  { value: '2', label: '2月' },
  { value: '3', label: '3月' },
  { value: '4', label: '4月' },
  { value: '5', label: '5月' },
  { value: '6', label: '6月' },
  { value: '7', label: '7月' },
  { value: '8', label: '8月' },
  { value: '9', label: '9月' },
  { value: '10', label: '10月' },
  { value: '11', label: '11月' },
  { value: '12', label: '12月' },
];
const WEEKDAY_PRESETS = [
  { value: '*', label: '任意' },
  { value: '0', label: '周日' },
  { value: '1', label: '周一' },
  { value: '2', label: '周二' },
  { value: '3', label: '周三' },
  { value: '4', label: '周四' },
  { value: '5', label: '周五' },
  { value: '6', label: '周六' },
  { value: 'MON-FRI', label: '工作日' },
];

const currentTab = ref('generate');
const error = ref('');
const result = ref('');
const validateResult = ref<boolean | null>(null);
const validateError = ref('');

const { copy } = useClipboard();

useToolShortcuts(
  '/cron-tools',
  {
    copy: () => { void copy(result.value); },
  },
  [
    { id: 'cron-copy', group: '结果', description: '复制 Cron 表达式', spec: { key: 'C', meta: true, shift: true } },
  ],
);
const naturalLanguage = ref('');
const validateInput = ref('');
const explainInput = ref('');

const cron = ref({
  minute: '*',
  hour: '*',
  dayOfMonth: '*',
  month: '*',
  dayOfWeek: '*'
});

const tabs = [
  { id: 'generate', name: '生成表达式' },
  { id: 'validate', name: '验证表达式' },
  { id: 'explain', name: '解释表达式' },
  { id: 'examples', name: '常用示例' }
];

const examples = [
  { expression: '* * * * *', description: '每分钟执行' },
  { expression: '0 * * * *', description: '每小时执行' },
  { expression: '0 0 * * *', description: '每天午夜执行' },
  { expression: '0 0 * * 0', description: '每周日午夜执行' },
  { expression: '0 0 1 * *', description: '每月第一天午夜执行' },
  { expression: '0 0 1 * *', description: '每年一月一号午夜执行' },
  { expression: '*/5 * * * *', description: '每5分钟执行' },
  { expression: '0 */2 * * *', description: '每2小时执行' },
  { expression: '0 9-17 * * 1-5', description: '工作日9点到17点每小时执行' },
  { expression: '0 0,12 * * *', description: '每天午夜和中午执行' },
  { expression: '*/15 9-17 * * MON-FRI', description: '工作日9点到17点每15分钟执行' },
  { expression: '0 0 1 * *', description: '每月第一天午夜执行' },
  { expression: '0 23 * * 1-5', description: '工作日23点执行' },
  { expression: '0 6,18 * * *', description: '每天6点和18点执行' },
  { expression: '0 0 1 1 *', description: '每年1月1日午夜执行' }
];

async function generateCron() {
  try {
    error.value = '';
    result.value = await invoke('generate_cron', {
      minute: cron.value.minute,
      hour: cron.value.hour,
      dayOfMonth: cron.value.dayOfMonth,
      month: cron.value.month,
      dayOfWeek: cron.value.dayOfWeek
    });

    // 获取自然语言描述
    try {
      naturalLanguage.value = await invoke('cron_to_natural_language', {
        cron: result.value
      });
    } catch (e) {
      naturalLanguage.value = '';
    }
  } catch (e: any) {
    error.value = e.toString();
    result.value = '';
    naturalLanguage.value = '';
  }
}

async function validateCron() {
  try {
    error.value = '';
    validateError.value = '';
    validateResult.value = await invoke('validate_cron', {
      cron: validateInput.value
    });
  } catch (e: any) {
    validateResult.value = false;
    validateError.value = e.toString();
  }
}

async function explainCron() {
  try {
    error.value = '';
    naturalLanguage.value = await invoke('cron_to_natural_language', {
      cron: explainInput.value
    });
  } catch (e: any) {
    error.value = e.toString();
    naturalLanguage.value = '';
  }
}

// 复制按钮已切到 CopyButton + useClipboard。
</script>

<style scoped>
.cron-tools {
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

.cron-builder {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
  gap: 15px;
  margin-bottom: 20px;
}

.field-group {
  padding: 15px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.field-group label {
  display: block;
  margin-bottom: 8px;
  font-weight: bold;
  font-size: 14px;
  color: var(--text-primary);
}

.field-group select {
  width: 100%;
  padding: 6px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  margin-bottom: 8px;
}

.field-group input {
  width: 100%;
  padding: 6px 8px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  box-sizing: border-box;
}

.preset-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}
.preset-chip {
  padding: 4px 10px;
  font-size: 12px;
  font-family: inherit;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-secondary);
  cursor: pointer;
  transition: background 0.15s ease, color 0.15s ease, border-color 0.15s ease;
}
.preset-chip:hover {
  border-color: var(--primary);
  color: var(--primary);
}
.preset-chip.active {
  background: var(--primary);
  color: white;
  border-color: var(--primary);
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

.copy-btn {
  margin-top: 10px;
  font-size: 12px;
  padding: 4px 8px;
}

.copy-btn-small {
  font-size: 11px;
  padding: 3px 6px;
  margin-left: 10px;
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
  font-family: 'Courier New', monospace;
}

.natural-language {
  margin-top: 15px;
  padding: 15px;
  background: color-mix(in srgb, var(--primary) 10%, var(--bg-secondary));
  border: 1px solid color-mix(in srgb, var(--primary) 30%, transparent);
  color: var(--text-primary);
  border-radius: 6px;
  font-size: 14px;
}

.loading {
  color: var(--text-secondary);
}

.success {
  padding: 10px;
  background: color-mix(in srgb, var(--success, #16a34a) 14%, var(--bg-secondary));
  border: 1px solid color-mix(in srgb, var(--success, #16a34a) 35%, transparent);
  color: var(--success, #16a34a);
  border-radius: 6px;
}

.fail {
  padding: 10px;
  background: color-mix(in srgb, var(--danger, #dc2626) 14%, var(--bg-secondary));
  border: 1px solid color-mix(in srgb, var(--danger, #dc2626) 35%, transparent);
  color: var(--danger, #dc2626);
  border-radius: 6px;
}

.examples {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.example-item {
  padding: 12px;
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.example-expression {
  display: flex;
  align-items: center;
  margin-bottom: 5px;
}

.example-description {
  color: var(--text-secondary);
  font-size: 13px;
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
