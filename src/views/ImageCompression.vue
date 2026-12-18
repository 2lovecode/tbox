<script lang="ts" setup>
import { ref } from 'vue'
import PageHeader from '@/components/PageHeader.vue'
import { useToast } from '@/composables/useToast'

interface ImageData {
  name: string
  size: number
  url: string
}

const toast = useToast()
const fileInput = ref<HTMLInputElement | null>(null)
const originalImage = ref<ImageData | null>(null)
const compressedImage = ref<ImageData | null>(null)
const isCompressing = ref(false)
const isDragOver = ref(false)
const compressionOptions = ref({
  quality: 0.8,
  maxWidth: 1920,
  maxHeight: 1080,
  format: 'image/jpeg' as 'image/jpeg' | 'image/webp' | 'image/png',
})

function loadFile(file: File) {
  if (!file.type.startsWith('image/')) {
    toast.warning('请选择图片文件')
    return
  }
  const reader = new FileReader()
  reader.onload = (e) => {
    originalImage.value = {
      name: file.name,
      size: file.size,
      url: e.target?.result as string,
    }
    compressedImage.value = null
  }
  reader.readAsDataURL(file)
}

function handleFileSelect(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (file) loadFile(file)
}

function handleDrop(event: DragEvent) {
  isDragOver.value = false
  const file = event.dataTransfer?.files?.[0]
  if (file) loadFile(file)
}

function formatFileSize(bytes: number): string {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(2))} ${sizes[i]}`
}

async function compressImage() {
  if (!originalImage.value) return
  isCompressing.value = true

  try {
    const img = new Image()
    img.src = originalImage.value.url

    img.onload = () => {
      const canvas = document.createElement('canvas')
      const ctx = canvas.getContext('2d')

      if (!ctx) {
        toast.error('无法初始化画布上下文')
        isCompressing.value = false
        return
      }

      let width = img.width
      let height = img.height
      const maxWidth = compressionOptions.value.maxWidth
      const maxHeight = compressionOptions.value.maxHeight

      if (width > maxWidth || height > maxHeight) {
        const ratio = Math.min(maxWidth / width, maxHeight / height)
        width = Math.max(1, Math.round(width * ratio))
        height = Math.max(1, Math.round(height * ratio))
      }

      canvas.width = width
      canvas.height = height
      ctx.drawImage(img, 0, 0, width, height)

      const mime = compressionOptions.value.format
      const ext = mime === 'image/webp' ? 'webp' : mime === 'image/png' ? 'png' : 'jpg'
      const stem = originalImage.value!.name.replace(/\.[^.]+$/, '')

      canvas.toBlob(
        (blob) => {
          if (blob) {
            const url = URL.createObjectURL(blob)
            compressedImage.value = {
              name: `${stem}_compressed.${ext}`,
              size: blob.size,
              url,
            }
            toast.success('图片压缩完成')
          } else {
            toast.error('图片压缩失败')
          }
          isCompressing.value = false
        },
        mime,
        compressionOptions.value.quality,
      )
    }

    img.onerror = () => {
      toast.error('图片加载失败')
      isCompressing.value = false
    }
  } catch (error) {
    console.error('压缩失败:', error)
    isCompressing.value = false
  }
}

function downloadCompressedImage() {
  if (!compressedImage.value) return
  const link = document.createElement('a')
  link.href = compressedImage.value.url
  link.download = compressedImage.value.name
  link.click()
  toast.success('图片已开始下载')
}

function triggerFileSelect() {
  fileInput.value?.click()
}
</script>

<template>
  <div class="image-compression">
    <PageHeader
      title="图片压缩工具"
      description="支持拖拽上传、自定义质量/最大尺寸与 JPEG/WebP/PNG 导出"
      :show-back="true"
    />

    <div
      class="upload-section"
      :class="{ 'drag-over': isDragOver }"
      @dragover.prevent="isDragOver = true"
      @dragleave.prevent="isDragOver = false"
      @drop.prevent="handleDrop"
    >
      <input
        ref="fileInput"
        type="file"
        accept="image/*"
        @change="handleFileSelect"
        style="display: none"
      />

      <button type="button" @click="triggerFileSelect" class="upload-btn">
        <i class="fas fa-image"></i> 选择或拖拽图片到此处
      </button>

      <div v-if="originalImage" class="image-preview">
        <h3>原始图片</h3>
        <img :src="originalImage.url" :alt="originalImage.name" class="preview-image" />
        <p>{{ originalImage.name }} ({{ formatFileSize(originalImage.size) }})</p>
      </div>
    </div>

    <div v-if="originalImage" class="compression-controls">
      <h3>压缩设置</h3>

      <div class="controls-grid">
        <div class="control-group">
          <label>输出格式</label>
          <select v-model="compressionOptions.format">
            <option value="image/jpeg">JPEG（有损高压缩）</option>
            <option value="image/webp">WebP（高压缩推荐）</option>
            <option value="image/png">PNG（无损）</option>
          </select>
        </div>

        <div class="control-group">
          <label>压缩质量: {{ Math.round(compressionOptions.quality * 100) }}%</label>
          <input
            type="range"
            min="0.1"
            max="1"
            step="0.05"
            v-model.number="compressionOptions.quality"
          />
        </div>

        <div class="control-group">
          <label>最大宽度: {{ compressionOptions.maxWidth }}px</label>
          <input
            type="range"
            min="100"
            max="4000"
            step="100"
            v-model.number="compressionOptions.maxWidth"
          />
        </div>

        <div class="control-group">
          <label>最大高度: {{ compressionOptions.maxHeight }}px</label>
          <input
            type="range"
            min="100"
            max="4000"
            step="100"
            v-model.number="compressionOptions.maxHeight"
          />
        </div>
      </div>

      <button
        type="button"
        @click="compressImage"
        :disabled="isCompressing"
        class="compress-btn"
      >
        {{ isCompressing ? '压缩中...' : '开始压缩' }}
      </button>
    </div>

    <div v-if="compressedImage" class="result-section">
      <h3>压缩结果</h3>

      <div class="comparison">
        <div class="image-card">
          <h4>原始图片</h4>
          <img :src="originalImage!.url" :alt="originalImage!.name" class="preview-image" />
          <p>{{ formatFileSize(originalImage!.size) }}</p>
        </div>

        <div class="image-card">
          <h4>压缩后</h4>
          <img :src="compressedImage.url" :alt="compressedImage.name" class="preview-image" />
          <p>{{ formatFileSize(compressedImage.size) }}</p>
          <p class="saving">
            节省: {{ Math.round((1 - compressedImage.size / originalImage!.size) * 100) }}%
          </p>
        </div>
      </div>

      <button type="button" @click="downloadCompressedImage" class="download-btn">
        <i class="fas fa-download"></i> 下载压缩图片
      </button>
    </div>
  </div>
</template>

<style scoped>
.image-compression {
  height: 100%;
  overflow-y: auto;
  width: min(1400px, 100%);
  margin: 0 auto;
  padding: 20px;
  box-sizing: border-box;
}

.upload-section,
.compression-controls,
.result-section {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 22px;
  box-shadow: var(--shadow);
  margin-bottom: 20px;
}

.upload-section.drag-over {
  border-color: var(--primary);
  background: color-mix(in srgb, var(--primary) 8%, var(--bg-primary));
}

.upload-btn,
.compress-btn,
.download-btn {
  padding: 11px 22px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 8px;
  cursor: pointer;
  font-size: 14px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  transition: var(--transition);
}

.upload-btn:hover,
.compress-btn:hover,
.download-btn:hover {
  background: var(--secondary);
}

.image-preview {
  margin-top: 18px;
  text-align: center;
}

.image-preview h3,
.compression-controls h3,
.result-section h3 {
  color: var(--text-primary);
  margin: 0 0 14px 0;
  font-size: 16px;
}

.image-preview p,
.image-card p {
  color: var(--text-secondary);
  font-size: 13px;
  margin: 8px 0 0;
}

.preview-image {
  max-width: 100%;
  max-height: 280px;
  border-radius: 8px;
}

.controls-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 16px;
  margin-bottom: 18px;
}

.control-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.control-group label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary);
}

.control-group select {
  padding: 8px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
}

.comparison {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 20px;
  margin-bottom: 18px;
}

.image-card {
  text-align: center;
  padding: 16px;
  border: 1px solid var(--border-color);
  background: var(--bg-secondary);
  border-radius: 10px;
}

.image-card h4 {
  color: var(--text-primary);
  margin: 0 0 10px 0;
}

.saving {
  color: var(--success, #16a34a) !important;
  font-weight: 600;
}
</style>
