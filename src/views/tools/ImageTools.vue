<script setup lang="ts">
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PageHeader from '@/components/PageHeader.vue'
import CopyButton from '@/components/CopyButton.vue'
import { useClipboard } from '@/composables/useClipboard'
import { useToast } from '@/composables/useToast'
import { useToolShortcuts } from '@/composables/useToolShortcuts'

interface ImageInfo {
  width: number
  height: number
  color_type: string
  format: string
  file_size?: number
  file_name?: string
}

const toast = useToast()
const { copy } = useClipboard()
const activeTab = ref<'convert' | 'transform' | 'base64' | 'from-base64' | 'info'>('convert')

const tabs = [
  { key: 'convert' as const, name: '格式转换', icon: 'fas fa-exchange-alt' },
  { key: 'transform' as const, name: '尺寸与变换', icon: 'fas fa-crop-alt' },
  { key: 'base64' as const, name: '图片转Base64', icon: 'fas fa-image' },
  { key: 'from-base64' as const, name: 'Base64转图片', icon: 'fas fa-file-image' },
  { key: 'info' as const, name: '图片信息', icon: 'fas fa-info-circle' },
]

// 共享源图路径
const convertPath = ref('')
const targetFormat = ref('png')
const convertResult = ref('')
const convertOutputPath = ref('')

const transformPath = ref('')
const resizeWidth = ref(800)
const resizeHeight = ref(600)
const rotateDegrees = ref<90 | 180 | 270>(90)
const flipDirection = ref<'horizontal' | 'vertical'>('horizontal')
const transformResult = ref('')
const transformOutputPath = ref('')

const base64FilePath = ref('')
const base64Output = ref('')

const base64Input = ref('')
const saveResult = ref('')
const savedImagePath = ref('')

const infoPath = ref('')
const imageInfo = ref<ImageInfo | null>(null)

useToolShortcuts(
  '/image-tools',
  {
    copy: () => {
      if (base64Output.value) void copy(base64Output.value)
    },
  },
  [
    { id: 'img-copy', group: '结果', description: '复制 Base64 结果', spec: { key: 'C', meta: true, shift: true } },
  ],
)

const previewDataUrl = computed(() => {
  const raw = base64Input.value.trim()
  if (!raw) return ''
  return raw.startsWith('data:image/') ? raw : `data:image/png;base64,${raw}`
})

function extractFileName(path: string): string {
  const parts = path.split(/[/\\]/)
  return parts[parts.length - 1] || path
}

function formatBytes(bytes?: number): string {
  if (!bytes || bytes <= 0) return '—'
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}

async function pickImage(target: 'convert' | 'transform' | 'base64' | 'info') {
  try {
    const path = await invoke<string | null>('pick_image_file')
    if (!path) return
    if (target === 'convert') {
      convertPath.value = path
      convertResult.value = ''
    } else if (target === 'transform') {
      transformPath.value = path
      transformResult.value = ''
      try {
        const info = await invoke<ImageInfo>('get_detailed_image_info', { inputPath: path })
        resizeWidth.value = info.width
        resizeHeight.value = info.height
      } catch {
        /* ignore info prefill error */
      }
    } else if (target === 'base64') {
      base64FilePath.value = path
      base64Output.value = ''
    } else {
      infoPath.value = path
      await getImageInfo()
    }
  } catch (e) {
    toast.error(`选择图片失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function revealPath(path: string) {
  try {
    await invoke('reveal_in_folder', { path })
  } catch (e) {
    toast.error(e instanceof Error ? e.message : String(e))
  }
}

async function convertFormat() {
  if (!convertPath.value) {
    toast.warning('请先选择源图片')
    return
  }
  const stem = extractFileName(convertPath.value).replace(/\.[^.]+$/, '')
  const outPath = await invoke<string | null>('pick_image_save_path', {
    defaultName: `${stem}.${targetFormat.value}`,
    extension: targetFormat.value,
  })
  if (!outPath) return

  try {
    const res = await invoke<string>('convert_image_format', {
      inputPath: convertPath.value,
      outputPath: outPath,
      format: targetFormat.value,
    })
    convertResult.value = res
    convertOutputPath.value = outPath
    toast.success('图片格式转换成功')
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function applyResize() {
  if (!transformPath.value) {
    toast.warning('请先选择图片')
    return
  }
  const name = extractFileName(transformPath.value)
  const ext = (name.split('.').pop() || 'png').toLowerCase()
  const outPath = await invoke<string | null>('pick_image_save_path', {
    defaultName: `resized_${name}`,
    extension: ext,
  })
  if (!outPath) return
  try {
    const res = await invoke<string>('resize_image', {
      inputPath: transformPath.value,
      outputPath: outPath,
      width: resizeWidth.value,
      height: resizeHeight.value,
    })
    transformResult.value = res
    transformOutputPath.value = outPath
    toast.success('调整尺寸成功')
  } catch (e) {
    toast.error(`调整失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function applyRotate() {
  if (!transformPath.value) {
    toast.warning('请先选择图片')
    return
  }
  const name = extractFileName(transformPath.value)
  const ext = (name.split('.').pop() || 'png').toLowerCase()
  const outPath = await invoke<string | null>('pick_image_save_path', {
    defaultName: `rotated_${name}`,
    extension: ext,
  })
  if (!outPath) return
  try {
    const res = await invoke<string>('rotate_image', {
      inputPath: transformPath.value,
      outputPath: outPath,
      degrees: rotateDegrees.value,
    })
    transformResult.value = res
    transformOutputPath.value = outPath
    toast.success('旋转成功')
  } catch (e) {
    toast.error(`旋转失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function applyFlip() {
  if (!transformPath.value) {
    toast.warning('请先选择图片')
    return
  }
  const name = extractFileName(transformPath.value)
  const ext = (name.split('.').pop() || 'png').toLowerCase()
  const outPath = await invoke<string | null>('pick_image_save_path', {
    defaultName: `flipped_${name}`,
    extension: ext,
  })
  if (!outPath) return
  try {
    const res = await invoke<string>('flip_image', {
      inputPath: transformPath.value,
      outputPath: outPath,
      direction: flipDirection.value,
    })
    transformResult.value = res
    transformOutputPath.value = outPath
    toast.success('翻转成功')
  } catch (e) {
    toast.error(`翻转失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function imageToBase64() {
  if (!base64FilePath.value) {
    toast.warning('请先选择图片')
    return
  }
  try {
    const result = await invoke<string>('image_to_base64', {
      inputPath: base64FilePath.value,
    })
    base64Output.value = result
    toast.success('转换成功')
  } catch (e) {
    toast.error(`转换失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function base64ToImage() {
  if (!base64Input.value.trim()) {
    toast.warning('请先粘贴 Base64 数据')
    return
  }
  const outPath = await invoke<string | null>('pick_image_save_path', {
    defaultName: 'decoded.png',
    extension: 'png',
  })
  if (!outPath) return

  try {
    const result = await invoke<string>('base64_to_image', {
      base64Data: base64Input.value,
      outputPath: outPath,
    })
    saveResult.value = result
    savedImagePath.value = outPath
    toast.success('图片保存成功')
  } catch (e) {
    toast.error(`保存失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function getImageInfo() {
  if (!infoPath.value) return
  try {
    const result = await invoke<ImageInfo>('get_detailed_image_info', {
      inputPath: infoPath.value,
    })
    imageInfo.value = result
  } catch (e) {
    toast.error(`获取信息失败：${e instanceof Error ? e.message : String(e)}`)
  }
}
</script>

<template>
  <div class="tool-container">
    <PageHeader
      title="图片工具"
      description="格式转换、尺寸旋转翻转、Base64 互转与详细信息查看"
      :show-back="true"
    />

    <div class="tabs">
      <button
        v-for="tab in tabs"
        :key="tab.key"
        type="button"
        :class="['tab', { active: activeTab === tab.key }]"
        @click="activeTab = tab.key"
      >
        <i :class="tab.icon"></i> {{ tab.name }}
      </button>
    </div>

    <div class="tab-content">
      <!-- 格式转换 -->
      <div v-if="activeTab === 'convert'" class="image-view">
        <div class="picker-row">
          <button type="button" class="btn-action" @click="pickImage('convert')">
            <i class="fas fa-folder-open"></i> 选择源图片
          </button>
          <span v-if="convertPath" class="picked-path" :title="convertPath">{{ convertPath }}</span>
        </div>

        <div class="inline-controls">
          <div class="input-field">
            <label>目标格式</label>
            <select v-model="targetFormat" class="select-field">
              <option value="png">PNG</option>
              <option value="jpg">JPEG (.jpg)</option>
              <option value="webp">WebP</option>
              <option value="gif">GIF</option>
              <option value="bmp">BMP</option>
              <option value="ico">ICO</option>
              <option value="tiff">TIFF</option>
            </select>
          </div>
          <button type="button" class="btn-primary" :disabled="!convertPath" @click="convertFormat">
            <i class="fas fa-exchange-alt"></i> 转换并保存
          </button>
        </div>

        <div v-if="convertResult" class="result-card">
          <span>{{ convertResult }}</span>
          <button v-if="convertOutputPath" type="button" class="reveal-btn" @click="revealPath(convertOutputPath)">
            <i class="fas fa-folder-open"></i> 打开目录
          </button>
        </div>
      </div>

      <!-- 尺寸与变换 -->
      <div v-if="activeTab === 'transform'" class="image-view">
        <div class="picker-row">
          <button type="button" class="btn-action" @click="pickImage('transform')">
            <i class="fas fa-folder-open"></i> 选择图片
          </button>
          <span v-if="transformPath" class="picked-path" :title="transformPath">{{ transformPath }}</span>
        </div>

        <div class="transform-grid">
          <div class="transform-card">
            <h4>调整尺寸</h4>
            <div class="inline-controls">
              <div class="input-field">
                <label>宽度 (px)</label>
                <input v-model.number="resizeWidth" type="number" min="1" max="16000" class="text-field" />
              </div>
              <div class="input-field">
                <label>高度 (px)</label>
                <input v-model.number="resizeHeight" type="number" min="1" max="16000" class="text-field" />
              </div>
            </div>
            <button type="button" class="btn-primary" :disabled="!transformPath" @click="applyResize">
              缩放并保存
            </button>
          </div>

          <div class="transform-card">
            <h4>旋转</h4>
            <div class="input-field">
              <label>顺时针角度</label>
              <select v-model.number="rotateDegrees" class="select-field">
                <option :value="90">90°</option>
                <option :value="180">180°</option>
                <option :value="270">270°</option>
              </select>
            </div>
            <button type="button" class="btn-primary" :disabled="!transformPath" @click="applyRotate">
              旋转并保存
            </button>
          </div>

          <div class="transform-card">
            <h4>翻转</h4>
            <div class="input-field">
              <label>翻转方向</label>
              <select v-model="flipDirection" class="select-field">
                <option value="horizontal">水平镜像</option>
                <option value="vertical">垂直翻转</option>
              </select>
            </div>
            <button type="button" class="btn-primary" :disabled="!transformPath" @click="applyFlip">
              翻转并保存
            </button>
          </div>
        </div>

        <div v-if="transformResult" class="result-card">
          <span>{{ transformResult }}</span>
          <button v-if="transformOutputPath" type="button" class="reveal-btn" @click="revealPath(transformOutputPath)">
            <i class="fas fa-folder-open"></i> 打开目录
          </button>
        </div>
      </div>

      <!-- 转 Base64 -->
      <div v-if="activeTab === 'base64'" class="image-view">
        <div class="picker-row">
          <button type="button" class="btn-action" @click="pickImage('base64')">
            <i class="fas fa-folder-open"></i> 选择图片
          </button>
          <span v-if="base64FilePath" class="picked-path" :title="base64FilePath">{{ base64FilePath }}</span>
          <button type="button" class="btn-primary" :disabled="!base64FilePath" @click="imageToBase64">
            生成 Base64
          </button>
        </div>

        <div v-if="base64Output" class="result-block">
          <div class="result-head">
            <span>Data URL 结果</span>
            <CopyButton :text="base64Output" label="复制" variant="action" />
          </div>
          <textarea v-model="base64Output" readonly class="result-textarea"></textarea>
        </div>
      </div>

      <!-- Base64 转图片 -->
      <div v-if="activeTab === 'from-base64'" class="image-view">
        <div class="input-field">
          <label>粘贴 Base64 数据（支持含或不含 data:image/... 前缀）</label>
          <textarea
            v-model="base64Input"
            placeholder="粘贴 Base64 数据，例如 data:image/png;base64,iVBORw0KGgo..."
            class="text-input"
          ></textarea>
        </div>

        <div v-if="previewDataUrl" class="preview-box">
          <img :src="previewDataUrl" alt="Base64 预览" />
        </div>

        <button type="button" class="btn-primary" :disabled="!base64Input.trim()" @click="base64ToImage">
          <i class="fas fa-save"></i> 保存为图片
        </button>

        <div v-if="saveResult" class="result-card">
          <span>{{ saveResult }}</span>
          <button v-if="savedImagePath" type="button" class="reveal-btn" @click="revealPath(savedImagePath)">
            <i class="fas fa-folder-open"></i> 打开目录
          </button>
        </div>
      </div>

      <!-- 图片信息 -->
      <div v-if="activeTab === 'info'" class="image-view">
        <div class="picker-row">
          <button type="button" class="btn-action" @click="pickImage('info')">
            <i class="fas fa-folder-open"></i> 选择图片查看信息
          </button>
          <span v-if="infoPath" class="picked-path" :title="infoPath">{{ infoPath }}</span>
        </div>

        <div v-if="imageInfo" class="info-grid">
          <div class="info-item">
            <span class="info-label">文件名</span>
            <span class="info-value">{{ imageInfo.file_name || extractFileName(infoPath) }}</span>
          </div>
          <div class="info-item">
            <span class="info-label">格式</span>
            <span class="info-value">{{ imageInfo.format }}</span>
          </div>
          <div class="info-item">
            <span class="info-label">分辨率</span>
            <span class="info-value">{{ imageInfo.width }} × {{ imageInfo.height }} px</span>
          </div>
          <div class="info-item">
            <span class="info-label">色彩模式</span>
            <span class="info-value">{{ imageInfo.color_type }}</span>
          </div>
          <div class="info-item">
            <span class="info-label">文件大小</span>
            <span class="info-value">{{ formatBytes(imageInfo.file_size) }}</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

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
  margin-bottom: 20px;
  flex-wrap: wrap;
}

.tab {
  padding: 10px 18px;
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
  transition: var(--transition);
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
  padding: 24px;
  box-shadow: var(--shadow);
}

.image-view {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.picker-row {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

.picked-path {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12px;
  color: var(--text-secondary);
  background: var(--bg-secondary);
  padding: 6px 10px;
  border-radius: 6px;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.inline-controls {
  display: flex;
  align-items: flex-end;
  gap: 12px;
  flex-wrap: wrap;
}

.input-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.input-field label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary);
}

.select-field,
.text-field {
  padding: 9px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 14px;
}

.text-input,
.result-textarea {
  width: 100%;
  min-height: 150px;
  padding: 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  resize: vertical;
  box-sizing: border-box;
}

.btn-action,
.btn-primary,
.reveal-btn {
  padding: 9px 16px;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  border: none;
}

.btn-action {
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
}

.btn-primary {
  background: var(--primary);
  color: white;
}

.btn-primary:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.reveal-btn {
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-primary);
  border: 1px solid var(--border-color);
}

.transform-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 14px;
}

.transform-card {
  padding: 16px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 10px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.transform-card h4 {
  margin: 0;
  font-size: 15px;
  color: var(--text-primary);
}

.result-card {
  padding: 12px 16px;
  border-radius: 8px;
  background: color-mix(in srgb, var(--success, #16a34a) 12%, var(--bg-secondary));
  border: 1px solid color-mix(in srgb, var(--success, #16a34a) 35%, var(--border-color));
  color: var(--text-primary);
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

.result-block {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.result-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  color: var(--text-secondary);
  font-size: 13px;
}

.preview-box {
  padding: 12px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
  text-align: center;
}

.preview-box img {
  max-width: 100%;
  max-height: 220px;
  border-radius: 6px;
}

.info-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
  gap: 12px;
}

.info-item {
  padding: 14px;
  background: var(--bg-secondary);
  border-radius: 8px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.info-label {
  font-size: 12px;
  color: var(--text-secondary);
}

.info-value {
  font-size: 15px;
  font-weight: 600;
  color: var(--primary);
  word-break: break-all;
}
</style>
