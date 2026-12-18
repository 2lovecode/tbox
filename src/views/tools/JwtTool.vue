<template>
  <div class="tool-container">
    <PageHeader
      title="JWT 工具"
      description="解析 JWT Header/Payload、校验时间声明过期状态、HS256/384/512 签名验证与签发"
      :show-back="true"
    />

    <div class="tabs">
      <button
        type="button"
        :class="['tab', { active: activeTab === 'parse' }]"
        @click="activeTab = 'parse'"
      >
        <i class="fas fa-unlock-alt"></i> 解析与验签
      </button>
      <button
        type="button"
        :class="['tab', { active: activeTab === 'generate' }]"
        @click="activeTab = 'generate'"
      >
        <i class="fas fa-key"></i> 生成 JWT
      </button>
    </div>

    <div class="tab-content">
      <!-- 解析 JWT -->
      <div v-if="activeTab === 'parse'" class="parse-section">
        <div class="input-section">
          <div class="section-head">
            <span class="section-title">输入 JWT Token</span>
            <button type="button" class="btn-ghost" @click="loadJwtExample">加载示例</button>
          </div>
          <textarea
            v-model="jwtToken"
            class="code-input"
            placeholder="输入 JWT Token，例如: eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
          ></textarea>
          <div class="verify-row">
            <input
              v-model="verifySecret"
              type="text"
              class="text-input grow"
              placeholder="可选：输入 HMAC 密钥进行签名校验"
            />
            <button type="button" @click="parseJwt" class="btn-primary">
              <i class="fas fa-search"></i> 解析{{ verifySecret.trim() ? '并验签' : '' }}
            </button>
          </div>
        </div>

        <div v-if="verifyResult" class="verify-banner" :class="{ valid: verifyResult.valid, invalid: !verifyResult.valid }">
          <i class="fas" :class="verifyResult.valid ? 'fa-check-circle' : 'fa-times-circle'"></i>
          <span>[{{ verifyResult.algorithm }}] {{ verifyResult.message }}</span>
        </div>

        <div v-if="claimBadges.length > 0" class="claims-row">
          <div v-for="c in claimBadges" :key="c.key" class="claim-chip" :class="{ expired: c.expired }">
            <strong>{{ c.key }}</strong>: {{ c.label }}
          </div>
        </div>

        <div class="result-section" v-if="parseResult">
          <div class="result-group">
            <div class="group-head">
              <h3>Header</h3>
              <CopyButton :text="JSON.stringify(parseResult.header, null, 2)" label="复制" variant="action" />
            </div>
            <pre class="code-block">{{ JSON.stringify(parseResult.header, null, 2) }}</pre>
          </div>

          <div class="result-group">
            <div class="group-head">
              <h3>Payload</h3>
              <CopyButton :text="JSON.stringify(parseResult.payload, null, 2)" label="复制" variant="action" />
            </div>
            <pre class="code-block">{{ JSON.stringify(parseResult.payload, null, 2) }}</pre>
          </div>

          <div class="result-group">
            <h3>Signature</h3>
            <div class="signature">{{ parseResult.signature }}</div>
          </div>
        </div>
      </div>

      <!-- 生成 JWT -->
      <div v-if="activeTab === 'generate'" class="generate-section">
        <div class="input-section">
          <div class="section-head">
            <span class="section-title">Payload (JSON 格式)</span>
            <button type="button" class="btn-ghost" @click="loadPayloadExample">示例 Payload</button>
          </div>
          <textarea
            v-model="jwtPayload"
            class="code-input"
            placeholder='输入 Payload，例如: {"userId": 123, "username": "admin"}'
          ></textarea>
        </div>

        <div class="input-section">
          <div class="section-title">密钥 (Secret)</div>
          <input
            v-model="jwtSecret"
            type="password"
            class="text-input"
            placeholder="输入密钥"
          />
        </div>

        <button type="button" @click="generateJwt" class="btn-primary">
          <i class="fas fa-cog"></i> 生成 JWT
        </button>

        <div class="result-section" v-if="generatedToken">
          <div class="group-head">
            <span class="section-title">生成的 JWT Token</span>
            <CopyButton :text="generatedToken" label="复制 Token" variant="action" />
          </div>
          <div class="token-output">
            <code>{{ generatedToken }}</code>
          </div>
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
import { useClipboard } from '@/composables/useClipboard'
import { useToolShortcuts } from '@/composables/useToolShortcuts'

interface VerifyResult {
  valid: boolean
  algorithm: string
  message: string
}

const toast = useToast()
const { copy } = useClipboard()

const activeTab = ref<'parse' | 'generate'>('parse')
const jwtToken = ref('')
const verifySecret = ref('')
const jwtPayload = ref('')
const jwtSecret = ref('')
const parseResult = ref<any>(null)
const verifyResult = ref<VerifyResult | null>(null)
const generatedToken = ref('')

useToolShortcuts(
  '/jwt-tool',
  {
    run: () => {
      if (activeTab.value === 'parse') void parseJwt()
      else void generateJwt()
    },
    copy: () => { void copy(generatedToken.value) },
  },
  [
    { id: 'jwt-run', group: '工具', description: '解析或生成 JWT', spec: { key: 'Enter', meta: true } },
    { id: 'jwt-copy', group: '结果', description: '复制生成的 JWT Token', spec: { key: 'C', meta: true, shift: true } },
  ],
)

const claimBadges = computed(() => {
  const payload = parseResult.value?.payload
  if (!payload || typeof payload !== 'object') return []
  const nowSec = Math.floor(Date.now() / 1000)
  const keys: Array<{ key: 'iat' | 'nbf' | 'exp'; name: string }> = [
    { key: 'iat', name: '签发时间' },
    { key: 'nbf', name: '生效时间' },
    { key: 'exp', name: '过期时间' },
  ]
  const out: Array<{ key: string; label: string; expired: boolean }> = []
  for (const k of keys) {
    const raw = payload[k.key]
    if (typeof raw === 'number' && Number.isFinite(raw)) {
      const dateStr = new Date(raw * 1000).toLocaleString()
      const expired = k.key === 'exp' && raw < nowSec
      out.push({
        key: k.name,
        label: expired ? `${dateStr}（已过期）` : dateStr,
        expired,
      })
    }
  }
  return out
})

async function loadJwtExample() {
  verifySecret.value = 'tbox-demo-secret'
  const exp = Math.floor(Date.now() / 1000) + 3600
  const iat = Math.floor(Date.now() / 1000)
  const samplePayload = JSON.stringify({ sub: '1001', name: 'tbox-user', iat, exp })
  try {
    jwtToken.value = await invoke<string>('generate_jwt', {
      payload: samplePayload,
      secret: verifySecret.value,
    })
    await parseJwt()
  } catch (e) {
    toast.error(`生成示例失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

function loadPayloadExample() {
  const exp = Math.floor(Date.now() / 1000) + 3600
  jwtPayload.value = JSON.stringify({ userId: 123, username: 'admin', exp }, null, 2)
}

async function parseJwt() {
  if (!jwtToken.value.trim()) {
    toast.warning('请输入 JWT Token')
    return
  }

  verifyResult.value = null
  try {
    parseResult.value = await invoke('parse_jwt', { token: jwtToken.value })
    if (verifySecret.value.trim()) {
      verifyResult.value = await invoke<VerifyResult>('verify_jwt', {
        token: jwtToken.value,
        secret: verifySecret.value,
      })
    }
  } catch (e) {
    toast.error(`解析失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function generateJwt() {
  if (!jwtPayload.value.trim()) {
    toast.warning('请输入 Payload')
    return
  }
  if (!jwtSecret.value.trim()) {
    toast.warning('请输入密钥')
    return
  }
  try {
    JSON.parse(jwtPayload.value)
  } catch (e) {
    toast.error(`Payload 格式错误：${e instanceof Error ? e.message : String(e)}`)
    return
  }

  try {
    generatedToken.value = await invoke<string>('generate_jwt', {
      payload: jwtPayload.value,
      secret: jwtSecret.value,
    })
    toast.success('JWT 生成成功')
  } catch (e) {
    toast.error(`生成失败：${e instanceof Error ? e.message : String(e)}`)
  }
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

.tabs {
  display: flex;
  gap: 10px;
  margin-bottom: 18px;
}

.tab {
  padding: 10px 20px;
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 10px;
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-secondary);
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.tab.active {
  background: var(--primary);
  border-color: var(--primary);
  color: white;
}

.tab-content {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 22px;
  box-shadow: var(--shadow);
}

.input-section {
  margin-bottom: 16px;
}

.section-head,
.group-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
}

.section-title {
  font-size: 15px;
  font-weight: 600;
  color: var(--text-primary);
}

.code-input {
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
  margin-bottom: 10px;
  box-sizing: border-box;
}

.verify-row {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
}

.text-input {
  width: 100%;
  padding: 10px 14px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 13.5px;
  box-sizing: border-box;
}

.text-input.grow {
  flex: 1;
  min-width: 240px;
  width: auto;
}

.btn-primary,
.btn-ghost {
  padding: 10px 20px;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.btn-primary {
  border: none;
  background: var(--primary);
  color: white;
}

.btn-ghost {
  padding: 6px 12px;
  font-size: 12px;
  border: 1px solid var(--border-color);
  background: var(--bg-secondary);
  color: var(--text-primary);
}

.verify-banner {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 14px;
  border-radius: 8px;
  font-size: 13px;
  font-weight: 600;
  margin-bottom: 14px;
}

.verify-banner.valid {
  background: color-mix(in srgb, #16a34a 14%, transparent);
  color: #16a34a;
}

.verify-banner.invalid {
  background: color-mix(in srgb, #dc2626 14%, transparent);
  color: #dc2626;
}

.claims-row {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
  margin-bottom: 16px;
}

.claim-chip {
  padding: 6px 12px;
  border-radius: 6px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 12.5px;
}

.claim-chip.expired {
  background: color-mix(in srgb, #dc2626 14%, transparent);
  color: #dc2626;
}

.result-section {
  margin-top: 18px;
}

.result-group {
  margin-bottom: 16px;
}

.result-group h3 {
  font-size: 13px;
  color: var(--text-secondary);
  margin: 0;
  text-transform: uppercase;
}

.code-block,
.signature,
.token-output {
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  padding: 12px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  color: var(--text-primary);
  word-break: break-all;
  margin: 0;
}
</style>
