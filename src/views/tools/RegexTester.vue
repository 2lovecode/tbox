<template>
  <div class="tool-container">
    <PageHeader
      title="正则表达式测试器"
      description="实时测试正则、切换匹配标志、高亮命中片段与一键替换"
      :show-back="true"
    />

    <div class="tool-content">
      <div class="regex-input-section">
        <div class="section-head">
          <div class="section-title">正则表达式</div>
          <div class="flag-pills">
            <label v-for="f in flagOptions" :key="f.code" class="flag-pill" :title="f.desc">
              <input type="checkbox" :checked="flags.includes(f.code)" @change="toggleFlag(f.code)" />
              <code>{{ f.code }}</code>
              <span>{{ f.label }}</span>
            </label>
            <button type="button" class="example-btn" @click="loadExample">示例</button>
          </div>
        </div>
        <div class="input-wrapper">
          <span class="regex-delimiter">/</span>
          <input
            v-model="pattern"
            type="text"
            class="pattern-input"
            placeholder="输入正则表达式"
            @input="testRegex"
          />
          <span class="regex-delimiter">/</span>
          <input
            v-model="flags"
            type="text"
            class="flags-input"
            placeholder="gim"
            @input="testRegex"
          />
        </div>
      </div>

      <div class="test-text-section">
        <div class="section-title">测试文本</div>
        <textarea
          v-model="testText"
          class="test-textarea"
          placeholder="输入要测试的文本"
          @input="testRegex"
        ></textarea>

        <div v-if="highlightedSegments.length > 0" class="highlight-preview">
          <div class="preview-label">匹配高亮预览</div>
          <div class="preview-box">
            <template v-for="(seg, idx) in highlightedSegments" :key="idx">
              <mark v-if="seg.matched">{{ seg.text }}</mark>
              <span v-else>{{ seg.text }}</span>
            </template>
          </div>
        </div>
      </div>

      <!-- 正则替换 -->
      <div class="replace-section">
        <div class="section-head">
          <div class="section-title">正则替换</div>
          <CopyButton v-if="replaceOutput" :text="replaceOutput" label="复制替换结果" variant="action" />
        </div>
        <div class="replace-row">
          <input v-model="replaceWith" type="text" class="replace-input" placeholder="替换为（支持 $1, $2 分组引用）" />
          <button type="button" class="btn-action" @click="runReplace">执行替换</button>
        </div>
        <pre v-if="replaceOutput" class="replace-output">{{ replaceOutput }}</pre>
      </div>

      <div class="result-section" v-if="matches !== null">
        <div class="section-head">
          <div class="section-title">匹配结果 ({{ matches.length }} 个)</div>
          <CopyButton v-if="matches.length > 0" :text="matches.join('\n')" label="复制全部匹配" variant="action" />
        </div>
        <div class="matches-container" v-if="matches.length > 0">
          <div v-for="(match, index) in matches" :key="index" class="match-item">
            <span class="match-number">{{ index + 1 }}</span>
            <span class="match-text">{{ match }}</span>
          </div>
        </div>
        <div v-else class="no-matches">
          <i class="fas fa-info-circle"></i>
          <p>没有找到匹配</p>
        </div>
      </div>

      <div class="common-patterns">
        <div class="section-title">常用正则表达式</div>
        <div class="patterns-grid">
          <button
            v-for="(p, name) in commonPatterns"
            :key="name"
            type="button"
            @click="applyPattern(p)"
            class="pattern-btn"
          >
            {{ name }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PageHeader from '@/components/PageHeader.vue'
import CopyButton from '@/components/CopyButton.vue'
import { useToast } from '@/composables/useToast'
import { useToolShortcuts } from '@/composables/useToolShortcuts'
import { useDebouncedFn } from '@/composables/useDebounce'

const pattern = ref('')
const flags = ref('g')
const testText = ref('')
const matches = ref<string[] | null>(null)
const replaceWith = ref('')
const replaceOutput = ref('')
const toast = useToast()

const flagOptions = [
  { code: 'g', label: '全局', desc: '匹配全部' },
  { code: 'i', label: '忽略大小写', desc: '不区分大小写' },
  { code: 'm', label: '多行', desc: '^/$ 匹配行首尾' },
  { code: 's', label: '单行', desc: '. 匹配换行符' },
]

useToolShortcuts(
  '/regex-tester',
  {
    run: () => { void testRegexNow() },
    clear: () => {
      pattern.value = ''
      testText.value = ''
      matches.value = null
      replaceOutput.value = ''
    },
  },
  [
    { id: 'regex-run', group: '工具', description: '立即执行正则匹配', spec: { key: 'Enter', meta: true } },
    { id: 'regex-clear', group: '工具', description: '清空输入', spec: { key: 'L', meta: true } },
  ],
)

const commonPatterns = {
  邮箱: '[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}',
  手机号: '1[3-9]\\d{9}',
  身份证: '[1-9]\\d{5}(18|19|20)\\d{2}(0[1-9]|1[0-2])(0[1-9]|[12]\\d|3[01])\\d{3}[\\dXx]',
  URL: 'https?://[^\\s]+',
  IP地址: '\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}',
  中文: '[\\u4e00-\\u9fa5]+',
  数字: '\\d+',
  字母: '[a-zA-Z]+',
}

function toggleFlag(code: string) {
  if (flags.value.includes(code)) {
    flags.value = flags.value.replace(code, '')
  } else {
    flags.value += code
  }
  void testRegexNow()
}

function loadExample() {
  pattern.value = '[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}'
  flags.value = 'gi'
  testText.value = '联系邮箱: alice@example.com, bob.dev@tbox.local 或访问 https://tbox.dev'
  void testRegexNow()
}

const highlightedSegments = computed(() => {
  if (!pattern.value.trim() || !testText.value) return []
  try {
    const safeFlags = flags.value.includes('g') ? flags.value : `${flags.value}g`
    const re = new RegExp(pattern.value, safeFlags.replace(/[^gimsuy]/g, ''))
    const segments: Array<{ text: string; matched: boolean }> = []
    let lastIndex = 0
    for (const m of testText.value.matchAll(re)) {
      const idx = m.index ?? 0
      const text = m[0]
      if (!text) continue
      if (idx > lastIndex) {
        segments.push({ text: testText.value.slice(lastIndex, idx), matched: false })
      }
      segments.push({ text, matched: true })
      lastIndex = idx + text.length
    }
    if (lastIndex < testText.value.length) {
      segments.push({ text: testText.value.slice(lastIndex), matched: false })
    }
    return segments
  } catch {
    return []
  }
})

async function testRegexNow() {
  if (!pattern.value.trim()) {
    matches.value = null
    return
  }

  try {
    matches.value = await invoke<string[]>('regex_test', {
      pattern: pattern.value,
      text: testText.value,
      flags: flags.value,
    })
  } catch (e) {
    toast.error('正则测试失败: ' + (e instanceof Error ? e.message : String(e)))
    matches.value = []
  }
}

async function runReplace() {
  if (!pattern.value.trim()) {
    toast.warning('请先输入正则表达式')
    return
  }
  try {
    replaceOutput.value = await invoke<string>('regex_replace', {
      pattern: pattern.value,
      text: testText.value,
      replacement: replaceWith.value,
      flags: flags.value,
    })
  } catch (e) {
    toast.error('替换失败: ' + (e instanceof Error ? e.message : String(e)))
  }
}

const testRegex = useDebouncedFn(() => { void testRegexNow() }, 250)

function applyPattern(p: string) {
  pattern.value = p
  void testRegexNow()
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

.tool-content {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.regex-input-section,
.test-text-section,
.replace-section,
.result-section,
.common-patterns {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 18px 20px;
  box-shadow: var(--shadow);
}

.section-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
  margin-bottom: 12px;
}

.section-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
}

.flag-pills {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.flag-pill {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: var(--text-secondary);
  cursor: pointer;
}

.example-btn,
.btn-action {
  padding: 6px 14px;
  border-radius: 8px;
  font-size: 13px;
  cursor: pointer;
}

.example-btn {
  border: 1px solid var(--border-color);
  background: var(--bg-secondary);
  color: var(--text-primary);
}

.btn-action {
  background: var(--primary);
  color: white;
  border: none;
  font-weight: 500;
}

.input-wrapper {
  display: flex;
  align-items: center;
  gap: 10px;
}

.regex-delimiter {
  font-size: 22px;
  color: var(--primary);
  font-weight: bold;
}

.pattern-input,
.flags-input,
.replace-input {
  padding: 10px 14px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 14px;
  background: var(--bg-secondary);
  color: var(--text-primary);
}

.pattern-input { flex: 1; }
.flags-input { width: 80px; text-align: center; }

.test-textarea {
  width: 100%;
  min-height: 130px;
  padding: 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  resize: vertical;
  background: var(--bg-secondary);
  color: var(--text-primary);
  box-sizing: border-box;
}

.highlight-preview {
  margin-top: 12px;
}

.preview-label {
  font-size: 12px;
  color: var(--text-secondary);
  margin-bottom: 6px;
}

.preview-box {
  padding: 12px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  white-space: pre-wrap;
  word-break: break-all;
  color: var(--text-primary);
}

.preview-box mark {
  background: color-mix(in srgb, var(--primary) 28%, transparent);
  color: var(--text-primary);
  border-radius: 3px;
  padding: 0 2px;
}

.replace-row {
  display: flex;
  gap: 10px;
}

.replace-input {
  flex: 1;
}

.replace-output {
  margin: 12px 0 0;
  padding: 12px;
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  white-space: pre-wrap;
}

.matches-container {
  display: flex;
  flex-direction: column;
  gap: 8px;
  max-height: 280px;
  overflow-y: auto;
}

.match-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  background: var(--bg-secondary);
  border-radius: 8px;
  border-left: 3px solid var(--primary);
}

.match-number {
  min-width: 26px;
  height: 26px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--primary);
  color: white;
  border-radius: 50%;
  font-size: 12px;
  font-weight: 600;
}

.match-text {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  color: var(--text-primary);
  word-break: break-all;
}

.no-matches {
  text-align: center;
  padding: 24px;
  color: var(--text-secondary);
}

.patterns-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
  gap: 10px;
  margin-top: 12px;
}

.pattern-btn {
  padding: 9px 14px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 13px;
  cursor: pointer;
}

.pattern-btn:hover {
  background: var(--primary);
  color: white;
  border-color: var(--primary);
}
</style>
