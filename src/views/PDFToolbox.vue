<script lang="ts" setup>
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PageHeader from '@/components/PageHeader.vue'
import { useToast } from '@/composables/useToast'

interface PdfInfo {
  path: string
  file_name: string
  file_size: number
  page_count: number
  version: string
}

interface PdfMergeResult {
  output_path: string
  page_count: number
  output_size_bytes: number
}

interface PdfSplitResult {
  output_files: string[]
  total_pages: number
}

interface PdfCompressResult {
  output_path: string
  original_size: number
  compressed_size: number
  saved_percentage: number
}

interface PdfWatermarkResult {
  output_path: string
  page_count: number
  output_size_bytes: number
}

const toast = useToast()
const activeTab = ref<'merge' | 'split' | 'compress' | 'watermark'>('merge')
const isProcessing = ref(false)

const tabs = [
  { id: 'merge' as const, label: '合并PDF', icon: 'fas fa-object-group' },
  { id: 'split' as const, label: '分割PDF', icon: 'fas fa-cut' },
  { id: 'compress' as const, label: '压缩PDF', icon: 'fas fa-compress' },
  { id: 'watermark' as const, label: '添加水印', icon: 'fas fa-tint' },
]

const mergeFiles = ref<PdfInfo[]>([])
const mergeResult = ref<PdfMergeResult | null>(null)

const splitFile = ref<PdfInfo | null>(null)
const splitMode = ref<'every_n' | 'ranges'>('every_n')
const pagesPerFile = ref(10)
const pageRanges = ref('1-3, 5')
const splitOutputDir = ref('')
const splitResult = ref<PdfSplitResult | null>(null)

const compressFile = ref<PdfInfo | null>(null)
const compressResult = ref<PdfCompressResult | null>(null)

const watermarkFile = ref<PdfInfo | null>(null)
const watermarkText = ref('CONFIDENTIAL')
const watermarkPosition = ref('center')
const watermarkFontSize = ref(36)
const watermarkOpacity = ref(0.28)
const watermarkResult = ref<PdfWatermarkResult | null>(null)

function formatFileSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.min(sizes.length - 1, Math.floor(Math.log(bytes) / Math.log(k)))
  return `${(bytes / Math.pow(k, i)).toFixed(2)} ${sizes[i]}`
}

async function loadPdfInfos(paths: string[]): Promise<PdfInfo[]> {
  const infos = await Promise.all(
    paths.map((p) => invoke<PdfInfo>('get_pdf_info', { inputPath: p })),
  )
  return infos
}

async function pickMergeFiles() {
  try {
    const paths = await invoke<string[]>('pick_pdf_files', { multiple: true })
    if (!paths.length) return
    const existing = new Set(mergeFiles.value.map((f) => f.path))
    const unique = paths.filter((p) => !existing.has(p))
    if (!unique.length) return
    const infos = await loadPdfInfos(unique)
    mergeFiles.value.push(...infos)
    mergeResult.value = null
  } catch (e) {
    toast.error(`读取 PDF 失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

function moveMergeFile(idx: number, delta: number) {
  const next = idx + delta
  if (next < 0 || next >= mergeFiles.value.length) return
  const arr = [...mergeFiles.value]
  const [item] = arr.splice(idx, 1)
  arr.splice(next, 0, item)
  mergeFiles.value = arr
}

function removeMergeFile(idx: number) {
  mergeFiles.value.splice(idx, 1)
}

async function pickSingleFile(target: 'split' | 'compress' | 'watermark') {
  try {
    const paths = await invoke<string[]>('pick_pdf_files', { multiple: false })
    if (!paths.length) return
    const [info] = await loadPdfInfos([paths[0]])
    if (target === 'split') {
      splitFile.value = info
      splitResult.value = null
    } else if (target === 'compress') {
      compressFile.value = info
      compressResult.value = null
    } else {
      watermarkFile.value = info
      watermarkResult.value = null
    }
  } catch (e) {
    toast.error(`读取 PDF 失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function pickSplitDir() {
  try {
    const dir = await invoke<string | null>('pick_pdf_output_dir')
    if (dir) splitOutputDir.value = dir
  } catch (e) {
    toast.error(`选择目录失败：${e instanceof Error ? e.message : String(e)}`)
  }
}

async function revealPath(path: string) {
  try {
    await invoke('reveal_in_folder', { path })
  } catch (e) {
    toast.error(e instanceof Error ? e.message : String(e))
  }
}

async function handleMerge() {
  if (mergeFiles.value.length < 2) {
    toast.warning('请至少选择两个 PDF 文件')
    return
  }
  const savePath = await invoke<string | null>('pick_pdf_save_path', {
    defaultName: 'merged.pdf',
  })
  if (!savePath) return

  isProcessing.value = true
  try {
    const res = await invoke<PdfMergeResult>('merge_pdfs', {
      inputPaths: mergeFiles.value.map((f) => f.path),
      outputPath: savePath,
    })
    mergeResult.value = res
    toast.success(`合并成功，共 ${res.page_count} 页`)
  } catch (e) {
    toast.error(`合并失败：${e instanceof Error ? e.message : String(e)}`)
  } finally {
    isProcessing.value = false
  }
}

async function handleSplit() {
  if (!splitFile.value) {
    toast.warning('请先选择 PDF 文件')
    return
  }
  isProcessing.value = true
  try {
    const res = await invoke<PdfSplitResult>('split_pdf', {
      inputPath: splitFile.value.path,
      pagesPerFile: pagesPerFile.value,
      outputDir: splitOutputDir.value || null,
      mode: splitMode.value,
      pageRanges: splitMode.value === 'ranges' ? pageRanges.value : null,
    })
    splitResult.value = res
    toast.success(`拆分完成，共生成 ${res.output_files.length} 个文件`)
  } catch (e) {
    toast.error(`拆分失败：${e instanceof Error ? e.message : String(e)}`)
  } finally {
    isProcessing.value = false
  }
}

async function handleCompress() {
  if (!compressFile.value) {
    toast.warning('请先选择 PDF 文件')
    return
  }
  const baseName = compressFile.value.file_name.replace(/\.pdf$/i, '')
  const savePath = await invoke<string | null>('pick_pdf_save_path', {
    defaultName: `${baseName}_compressed.pdf`,
  })
  if (!savePath) return

  isProcessing.value = true
  try {
    const res = await invoke<PdfCompressResult>('compress_pdf', {
      inputPath: compressFile.value.path,
      outputPath: savePath,
    })
    compressResult.value = res
    toast.success('PDF 压缩完成')
  } catch (e) {
    toast.error(`压缩失败：${e instanceof Error ? e.message : String(e)}`)
  } finally {
    isProcessing.value = false
  }
}

async function handleWatermark() {
  if (!watermarkFile.value) {
    toast.warning('请先选择 PDF 文件')
    return
  }
  if (!watermarkText.value.trim()) {
    toast.warning('请输入水印内容')
    return
  }
  const baseName = watermarkFile.value.file_name.replace(/\.pdf$/i, '')
  const savePath = await invoke<string | null>('pick_pdf_save_path', {
    defaultName: `${baseName}_watermark.pdf`,
  })
  if (!savePath) return

  isProcessing.value = true
  try {
    const res = await invoke<PdfWatermarkResult>('add_pdf_watermark', {
      inputPath: watermarkFile.value.path,
      outputPath: savePath,
      text: watermarkText.value,
      position: watermarkPosition.value,
      fontSize: watermarkFontSize.value,
      opacity: watermarkOpacity.value,
    })
    watermarkResult.value = res
    toast.success(`水印添加成功（共 ${res.page_count} 页）`)
  } catch (e) {
    toast.error(`添加水印失败：${e instanceof Error ? e.message : String(e)}`)
  } finally {
    isProcessing.value = false
  }
}
</script>

<template>
  <div class="pdf-toolbox">
    <PageHeader
      title="PDF 工具箱"
      description="本地真实处理 PDF 合并、拆分、压缩优化与文字水印（无需上传）"
      :show-back="true"
    />

    <div class="tabs">
      <button
        v-for="tab in tabs"
        :key="tab.id"
        type="button"
        @click="activeTab = tab.id"
        :class="['tab-btn', { active: activeTab === tab.id }]"
      >
        <i :class="tab.icon"></i>
        <span>{{ tab.label }}</span>
      </button>
    </div>

    <div class="tool-content">
      <!-- 合并 PDF -->
      <div v-if="activeTab === 'merge'" class="tool-panel">
        <div class="panel-head">
          <div>
            <h3>合并 PDF 文件</h3>
            <p class="description">选择多个 PDF 文件，可上下调整合并顺序</p>
          </div>
          <button type="button" @click="pickMergeFiles" class="select-btn">
            <i class="fas fa-plus"></i> 添加 PDF 文件
          </button>
        </div>

        <div v-if="mergeFiles.length > 0" class="files-list">
          <div v-for="(file, index) in mergeFiles" :key="file.path" class="file-item">
            <i class="fas fa-file-pdf pdf-icon"></i>
            <div class="file-info">
              <span class="file-name" :title="file.path">{{ file.file_name }}</span>
              <span class="file-size">{{ file.page_count }} 页 · {{ formatFileSize(file.file_size) }}</span>
            </div>
            <div class="item-actions">
              <button
                type="button"
                class="icon-btn"
                :disabled="index === 0"
                title="上移"
                @click="moveMergeFile(index, -1)"
              >
                <i class="fas fa-arrow-up"></i>
              </button>
              <button
                type="button"
                class="icon-btn"
                :disabled="index === mergeFiles.length - 1"
                title="下移"
                @click="moveMergeFile(index, 1)"
              >
                <i class="fas fa-arrow-down"></i>
              </button>
              <button type="button" @click="removeMergeFile(index)" class="remove-btn" title="移除">
                <i class="fas fa-times"></i>
              </button>
            </div>
          </div>
        </div>
        <div v-else class="empty-hint">
          <i class="fas fa-file-pdf"></i>
          <span>请至少添加 2 个 PDF 文件</span>
        </div>

        <button
          type="button"
          @click="handleMerge"
          :disabled="mergeFiles.length < 2 || isProcessing"
          class="process-btn"
        >
          <i class="fas fa-object-group"></i>
          {{ isProcessing ? '正在合并...' : '合并并导出 PDF' }}
        </button>

        <div v-if="mergeResult" class="result-card">
          <div class="result-info">
            <strong>合并完成</strong>
            <span>共 {{ mergeResult.page_count }} 页 · {{ formatFileSize(mergeResult.output_size_bytes) }}</span>
            <span class="result-path">{{ mergeResult.output_path }}</span>
          </div>
          <button type="button" class="reveal-btn" @click="revealPath(mergeResult.output_path)">
            <i class="fas fa-folder-open"></i> 打开所在目录
          </button>
        </div>
      </div>

      <!-- 分割 PDF -->
      <div v-if="activeTab === 'split'" class="tool-panel">
        <div class="panel-head">
          <div>
            <h3>分割 PDF 文件</h3>
            <p class="description">按每 N 页自动拆段，或按页码范围提取生成独立 PDF</p>
          </div>
          <button type="button" @click="pickSingleFile('split')" class="select-btn">
            <i class="fas fa-file-pdf"></i> 选择 PDF 文件
          </button>
        </div>

        <div v-if="splitFile" class="file-item selected-single">
          <i class="fas fa-file-pdf pdf-icon"></i>
          <div class="file-info">
            <span class="file-name" :title="splitFile.path">{{ splitFile.file_name }}</span>
            <span class="file-size">共 {{ splitFile.page_count }} 页 · {{ formatFileSize(splitFile.file_size) }}</span>
          </div>
        </div>

        <div class="options-grid">
          <div class="option-group">
            <label>分割模式</label>
            <select v-model="splitMode">
              <option value="every_n">按固定页数拆段</option>
              <option value="ranges">按页码范围提取/拆分</option>
            </select>
          </div>
          <div v-if="splitMode === 'every_n'" class="option-group">
            <label>每个文件页数</label>
            <input v-model.number="pagesPerFile" type="number" min="1" :max="splitFile?.page_count || 9999" />
          </div>
          <div v-else class="option-group">
            <label>页码范围（逗号分隔，如 1-3, 5, 8-10）</label>
            <input v-model="pageRanges" type="text" placeholder="1-3, 5, 8-10" />
          </div>
          <div class="option-group">
            <label>输出目录（留空则保存到源文件同目录）</label>
            <div class="dir-row">
              <input v-model="splitOutputDir" type="text" readonly placeholder="默认：源文件所在目录" />
              <button type="button" class="secondary-btn" @click="pickSplitDir">选择目录</button>
            </div>
          </div>
        </div>

        <button
          type="button"
          @click="handleSplit"
          :disabled="!splitFile || isProcessing"
          class="process-btn"
        >
          <i class="fas fa-cut"></i>
          {{ isProcessing ? '正在拆分...' : '开始拆分 PDF' }}
        </button>

        <div v-if="splitResult" class="result-card column">
          <div class="result-head-row">
            <strong>拆分完成（共 {{ splitResult.output_files.length }} 个文件）</strong>
            <button
              v-if="splitResult.output_files[0]"
              type="button"
              class="reveal-btn"
              @click="revealPath(splitResult.output_files[0])"
            >
              <i class="fas fa-folder-open"></i> 打开所在目录
            </button>
          </div>
          <ul class="split-output-list">
            <li v-for="file in splitResult.output_files" :key="file">{{ file }}</li>
          </ul>
        </div>
      </div>

      <!-- 压缩 PDF -->
      <div v-if="activeTab === 'compress'" class="tool-panel">
        <div class="panel-head">
          <div>
            <h3>压缩 PDF 文件</h3>
            <p class="description">裁剪冗余对象并压缩内容流，减小 PDF 文件体积</p>
          </div>
          <button type="button" @click="pickSingleFile('compress')" class="select-btn">
            <i class="fas fa-file-pdf"></i> 选择 PDF 文件
          </button>
        </div>

        <div v-if="compressFile" class="file-item selected-single">
          <i class="fas fa-file-pdf pdf-icon"></i>
          <div class="file-info">
            <span class="file-name" :title="compressFile.path">{{ compressFile.file_name }}</span>
            <span class="file-size">{{ compressFile.page_count }} 页 · 原始大小 {{ formatFileSize(compressFile.file_size) }}</span>
          </div>
        </div>

        <button
          type="button"
          @click="handleCompress"
          :disabled="!compressFile || isProcessing"
          class="process-btn"
        >
          <i class="fas fa-compress"></i>
          {{ isProcessing ? '正在压缩...' : '压缩并导出 PDF' }}
        </button>

        <div v-if="compressResult" class="result-card">
          <div class="result-info">
            <strong>压缩完成</strong>
            <span>
              {{ formatFileSize(compressResult.original_size) }} →
              {{ formatFileSize(compressResult.compressed_size) }}
              （{{ compressResult.saved_percentage >= 0 ? `减少 ${compressResult.saved_percentage.toFixed(1)}%` : '体积已接近极限' }}）
            </span>
            <span class="result-path">{{ compressResult.output_path }}</span>
          </div>
          <button type="button" class="reveal-btn" @click="revealPath(compressResult.output_path)">
            <i class="fas fa-folder-open"></i> 打开所在目录
          </button>
        </div>
      </div>

      <!-- 添加水印 -->
      <div v-if="activeTab === 'watermark'" class="tool-panel">
        <div class="panel-head">
          <div>
            <h3>添加文字水印</h3>
            <p class="description">为 PDF 所有页面添加半透明文字水印（内置标准字体支持英文/数字/符号）</p>
          </div>
          <button type="button" @click="pickSingleFile('watermark')" class="select-btn">
            <i class="fas fa-file-pdf"></i> 选择 PDF 文件
          </button>
        </div>

        <div v-if="watermarkFile" class="file-item selected-single">
          <i class="fas fa-file-pdf pdf-icon"></i>
          <div class="file-info">
            <span class="file-name" :title="watermarkFile.path">{{ watermarkFile.file_name }}</span>
            <span class="file-size">{{ watermarkFile.page_count }} 页 · {{ formatFileSize(watermarkFile.file_size) }}</span>
          </div>
        </div>

        <div class="options-grid">
          <div class="option-group">
            <label>水印文本（ASCII 字符）</label>
            <input v-model="watermarkText" type="text" placeholder="例如 CONFIDENTIAL / DRAFT" />
          </div>
          <div class="option-group">
            <label>位置</label>
            <select v-model="watermarkPosition">
              <option value="center">居中斜向 (30°)</option>
              <option value="top-left">左上角</option>
              <option value="top-right">右上角</option>
              <option value="bottom-left">左下角</option>
              <option value="bottom-right">右下角</option>
            </select>
          </div>
          <div class="option-group">
            <label>字号：{{ watermarkFontSize }} pt</label>
            <input v-model.number="watermarkFontSize" type="range" min="14" max="96" step="2" />
          </div>
          <div class="option-group">
            <label>透明度：{{ Math.round(watermarkOpacity * 100) }}%</label>
            <input v-model.number="watermarkOpacity" type="range" min="0.08" max="0.85" step="0.05" />
          </div>
        </div>

        <button
          type="button"
          @click="handleWatermark"
          :disabled="!watermarkFile || !watermarkText.trim() || isProcessing"
          class="process-btn"
        >
          <i class="fas fa-tint"></i>
          {{ isProcessing ? '正在处理...' : '添加水印并导出 PDF' }}
        </button>

        <div v-if="watermarkResult" class="result-card">
          <div class="result-info">
            <strong>水印已添加</strong>
            <span>共 {{ watermarkResult.page_count }} 页 · {{ formatFileSize(watermarkResult.output_size_bytes) }}</span>
            <span class="result-path">{{ watermarkResult.output_path }}</span>
          </div>
          <button type="button" class="reveal-btn" @click="revealPath(watermarkResult.output_path)">
            <i class="fas fa-folder-open"></i> 打开所在目录
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.pdf-toolbox {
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

.tab-btn {
  padding: 10px 18px;
  border: 1px solid var(--shell-divider, var(--border-color));
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-secondary);
  border-radius: 10px;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  font-weight: 500;
  transition: var(--transition);
}

.tab-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
}

.tab-btn.active {
  background: var(--primary);
  border-color: var(--primary);
  color: white;
}

.tool-content {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 24px;
  box-shadow: var(--shadow);
}

.panel-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 16px;
  margin-bottom: 20px;
  flex-wrap: wrap;
}

.tool-panel h3 {
  font-size: 18px;
  color: var(--text-primary);
  margin: 0 0 4px 0;
}

.description {
  color: var(--text-secondary);
  font-size: 13px;
  margin: 0;
}

.select-btn {
  padding: 10px 18px;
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

.select-btn:hover {
  background: var(--secondary);
}

.files-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 18px;
}

.file-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
  background: var(--bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: 8px;
}

.selected-single {
  margin-bottom: 18px;
}

.pdf-icon {
  color: #ef4444;
  font-size: 20px;
  flex-shrink: 0;
}

.file-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.file-name {
  font-weight: 500;
  color: var(--text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-size {
  font-size: 12px;
  color: var(--text-secondary);
}

.item-actions {
  display: flex;
  align-items: center;
  gap: 6px;
}

.icon-btn,
.remove-btn {
  width: 28px;
  height: 28px;
  border: 1px solid var(--border-color);
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-secondary);
  border-radius: 6px;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.icon-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.remove-btn {
  color: var(--danger, #dc2626);
}

.empty-hint {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  padding: 28px;
  border: 1px dashed var(--border-color);
  border-radius: 10px;
  color: var(--text-secondary);
  margin-bottom: 18px;
}

.options-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 14px;
  margin-bottom: 20px;
}

.option-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.option-group label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary);
}

.option-group select,
.option-group input[type='text'],
.option-group input[type='number'] {
  padding: 9px 12px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 14px;
}

.dir-row {
  display: flex;
  gap: 8px;
}

.dir-row input {
  flex: 1;
  min-width: 0;
}

.secondary-btn,
.reveal-btn {
  padding: 8px 14px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  background: var(--bg-secondary);
  color: var(--text-primary);
  font-size: 13px;
  cursor: pointer;
  white-space: nowrap;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.secondary-btn:hover,
.reveal-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
}

.process-btn {
  width: 100%;
  padding: 13px;
  background: var(--primary);
  color: white;
  border: none;
  border-radius: 8px;
  font-size: 15px;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  transition: var(--transition);
}

.process-btn:hover:not(:disabled) {
  background: var(--secondary);
}

.process-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.result-card {
  margin-top: 18px;
  padding: 14px 16px;
  border-radius: 10px;
  border: 1px solid color-mix(in srgb, var(--success, #16a34a) 35%, var(--border-color));
  background: color-mix(in srgb, var(--success, #16a34a) 10%, var(--bg-secondary));
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

.result-card.column {
  flex-direction: column;
  align-items: stretch;
}

.result-head-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
}

.result-info {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
  color: var(--text-primary);
  font-size: 13px;
}

.result-path {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12px;
  color: var(--text-secondary);
  word-break: break-all;
}

.split-output-list {
  margin: 4px 0 0;
  padding-left: 18px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12px;
  color: var(--text-secondary);
  max-height: 160px;
  overflow-y: auto;
}
</style>
