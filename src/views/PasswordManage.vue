<script lang="ts" setup>
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core';
import PageHeader from '@/components/PageHeader.vue';
import CopyButton from '@/components/CopyButton.vue';
import { useToast } from '@/composables/useToast';
import { useConfirm } from '@/composables/useConfirm';

interface PasswordEntry {
  id: string
  name: string
  username: string
  password: string
  url: string
  notes: string
  createdAt: string
}

const entries = ref<PasswordEntry[]>([])
const searchQuery = ref('')
const showAddForm = ref(false)
const showPassword = ref<Record<string, boolean>>({})
const editingId = ref<string | null>(null)

const newEntry = ref({
  name: '',
  username: '',
  password: '',
  url: '',
  notes: ''
})

const filteredEntries = computed(() => {
  if (!searchQuery.value) return entries.value
  const query = searchQuery.value.toLowerCase()
  return entries.value.filter(entry => 
    entry.name.toLowerCase().includes(query) ||
    entry.username.toLowerCase().includes(query) ||
    entry.url.toLowerCase().includes(query)
  )
})

const toast = useToast();
const { confirm: confirmDialog } = useConfirm();
// 复制按钮都走 CopyButton 组件，useClipboard 不再需要在此处显式调用。

// 生成强密码
const generatePassword = async (length: number = 16) => {
  newEntry.value.password = await invoke<string>('password_generate', { length })
}

// 添加/更新密码条目
const saveEntry = async () => {
  if (!newEntry.value.name || !newEntry.value.password) {
    toast.warning('请填写名称和密码')
    return
  }

  try {
    const saved = await invoke<PasswordEntry>('password_save', {
      id: editingId.value,
      name: newEntry.value.name,
      username: newEntry.value.username,
      password: newEntry.value.password,
      url: newEntry.value.url,
      notes: newEntry.value.notes,
    })
    const index = entries.value.findIndex(e => e.id === saved.id)
    if (index === -1) entries.value.push(saved)
    else entries.value[index] = saved
    toast.success('保存成功')
  } catch (error) {
    console.error('保存失败:', error)
    toast.error('保存失败')
    return
  }

  // 重置表单
  newEntry.value = {
    name: '',
    username: '',
    password: '',
    url: '',
    notes: ''
  }
  showAddForm.value = false
  editingId.value = null
}

// 编辑条目
const editEntry = (entry: PasswordEntry) => {
  newEntry.value = { ...entry }
  editingId.value = entry.id
  showAddForm.value = true
}

// 删除条目
const deleteEntry = async (id: string) => {
  const ok = await confirmDialog('确定要删除这条密码记录吗？', {
    title: '删除确认',
    confirmLabel: '删除',
    variant: 'danger',
  });
  if (ok) {
    entries.value = entries.value.filter(e => e.id !== id)
    try {
      await invoke('password_delete', { id })
      toast.success('删除成功')
    } catch (error) {
      console.error('删除失败:', error)
      toast.error('删除失败')
    }
  }
}

// 复制通过 CopyButton + useClipboard 处理。

// 切换密码显示
const togglePassword = (id: string) => {
  showPassword.value[id] = !showPassword.value[id]
}

// 加载保存的密码 - 添加错误处理
const loadEntries = async () => {
  try {
    const remote = await invoke<PasswordEntry[]>('password_list')
    if (remote.length > 0) {
      entries.value = remote
      return
    }
    const saved = localStorage.getItem('passwordEntries')
    if (saved) {
      const parsed = JSON.parse(saved)
      if (Array.isArray(parsed) && parsed.length > 0) {
        await invoke('password_import', { entries: parsed })
        localStorage.removeItem('passwordEntries')
        entries.value = await invoke<PasswordEntry[]>('password_list')
        return
      }
    }
    entries.value = remote
  } catch (error) {
    console.error('加载密码记录失败:', error)
    toast.error('加载密码记录失败')
    entries.value = []
  }
}

// 初始化
loadEntries()
</script>

<template>
  <div class="password-manage">
    <PageHeader title="密码管理器" :show-back="true" />
    
    <div class="header-actions">
      <button @click="showAddForm = true" class="add-btn">
        <i class="fas fa-plus"></i> 添加密码
      </button>
    </div>

    <div class="search-bar">
      <i class="fas fa-search"></i>
      <input 
        type="text" 
        v-model="searchQuery"
        placeholder="搜索密码记录..."
      />
    </div>

    <!-- 添加/编辑表单 -->
    <div v-if="showAddForm" class="form-modal">
      <div class="form-content">
        <h2>{{ editingId ? '编辑密码' : '添加密码' }}</h2>
        <div class="form-group">
          <label>名称 *</label>
          <input v-model="newEntry.name" type="text" placeholder="例如：GitHub" />
        </div>
        <div class="form-group">
          <label>用户名/邮箱</label>
          <input v-model="newEntry.username" type="text" placeholder="用户名或邮箱" />
        </div>
        <div class="form-group">
          <label>密码 *</label>
          <div class="password-input-group">
            <input 
              v-model="newEntry.password" 
              :type="showPassword['new'] ? 'text' : 'password'" 
              placeholder="密码"
            />
            <button @click="showPassword['new'] = !showPassword['new']" class="toggle-password">
              <i :class="showPassword['new'] ? 'fas fa-eye-slash' : 'fas fa-eye'"></i>
            </button>
            <button @click="generatePassword()" class="generate-btn">
              <i class="fas fa-key"></i> 生成
            </button>
          </div>
        </div>
        <div class="form-group">
          <label>网址</label>
          <input v-model="newEntry.url" type="url" placeholder="https://example.com" />
        </div>
        <div class="form-group">
          <label>备注</label>
          <textarea v-model="newEntry.notes" placeholder="备注信息"></textarea>
        </div>
        <div class="form-actions">
          <button @click="saveEntry()" class="save-btn">保存</button>
          <button @click="showAddForm = false; editingId = null; newEntry = { name: '', username: '', password: '', url: '', notes: '' }" class="cancel-btn">取消</button>
        </div>
      </div>
    </div>

    <!-- 密码列表 -->
    <div class="entries-list">
      <div v-if="filteredEntries.length === 0" class="empty-state">
        <i class="fas fa-lock"></i>
        <p>{{ searchQuery ? '没有找到匹配的密码记录' : '还没有保存任何密码' }}</p>
      </div>

      <div v-for="entry in filteredEntries" :key="entry.id" class="entry-card">
        <div class="entry-header">
          <h3>{{ entry.name }}</h3>
          <div class="entry-actions">
            <button @click="editEntry(entry)" class="icon-btn" title="编辑">
              <i class="fas fa-edit"></i>
            </button>
            <button @click="deleteEntry(entry.id)" class="icon-btn" title="删除">
              <i class="fas fa-trash"></i>
            </button>
          </div>
        </div>
        <div class="entry-body">
          <div v-if="entry.username" class="entry-field">
            <label>用户名:</label>
            <span>{{ entry.username }}</span>
            <CopyButton :text="entry.username" label="" variant="action" />
          </div>
          <div class="entry-field">
            <label>密码:</label>
            <span>{{ showPassword[entry.id] ? entry.password : '••••••••' }}</span>
            <button @click="togglePassword(entry.id)" class="toggle-btn">
              <i :class="showPassword[entry.id] ? 'fas fa-eye-slash' : 'fas fa-eye'"></i>
            </button>
            <CopyButton :text="entry.password" label="" variant="action" />
          </div>
          <div v-if="entry.url" class="entry-field">
            <label>网址:</label>
            <a :href="entry.url" target="_blank" class="url-link">{{ entry.url }}</a>
          </div>
          <div v-if="entry.notes" class="entry-field">
            <label>备注:</label>
            <span>{{ entry.notes }}</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.password-manage {
  /* 壳层 body/main-wrapper 为 overflow:hidden，本页自行承担纵向滚动 */
  height: 100%;
  overflow-y: auto;
  width: min(1400px, 100%);
  margin: 0 auto;
  padding: 20px;
  box-sizing: border-box;
}

.header-actions {
  display: flex;
  justify-content: flex-end;
  margin-bottom: 20px;
}

.add-btn {
  background: var(--primary);
  color: white;
  border: none;
  padding: 12px 24px;
  border-radius: 8px;
  cursor: pointer;
  font-size: 16px;
  display: flex;
  align-items: center;
  gap: 8px;
  transition: var(--transition);
}

.add-btn:hover {
  background: var(--secondary);
}

.search-bar {
  position: relative;
  margin-bottom: 30px;
}

.search-bar i {
  position: absolute;
  left: 15px;
  top: 50%;
  transform: translateY(-50%);
  color: var(--text-secondary);
}

.search-bar input {
  width: 100%;
  padding: 12px 15px 12px 45px;
  border: 1px solid var(--border-color);
  border-radius: 8px;
  font-size: 16px;
  background: var(--surface-elevated, var(--bg-primary));
  color: var(--text-primary);
}

.form-modal {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.55);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.form-content {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  padding: 30px;
  border-radius: 12px;
  width: 90%;
  max-width: 500px;
  max-height: 90vh;
  overflow-y: auto;
}

.form-content h2 {
  margin-bottom: 20px;
  color: var(--text-primary);
}

.form-group {
  margin-bottom: 20px;
}

.form-group label {
  display: block;
  margin-bottom: 8px;
  font-weight: 500;
  color: var(--text-primary);
}

.form-group input,
.form-group textarea {
  width: 100%;
  padding: 10px;
  border: 1px solid var(--border-color);
  border-radius: 6px;
  font-size: 14px;
  background: var(--bg-secondary);
  color: var(--text-primary);
}

.form-group textarea {
  min-height: 80px;
  resize: vertical;
}

.password-input-group {
  display: flex;
  gap: 8px;
}

.password-input-group input {
  flex: 1;
}

.toggle-password,
.generate-btn {
  padding: 10px 15px;
  border: 1px solid var(--border-color);
  background: var(--bg-secondary);
  color: var(--text-primary);
  border-radius: 6px;
  cursor: pointer;
  transition: var(--transition);
}

.toggle-password:hover,
.generate-btn:hover {
  border-color: var(--primary);
  color: var(--primary);
}

.form-actions {
  display: flex;
  gap: 10px;
  margin-top: 20px;
}

.save-btn,
.cancel-btn {
  flex: 1;
  padding: 12px;
  border: none;
  border-radius: 6px;
  font-size: 16px;
  cursor: pointer;
  transition: var(--transition);
}

.save-btn {
  background: var(--primary);
  color: white;
}

.save-btn:hover {
  background: var(--secondary);
}

.cancel-btn {
  background: var(--bg-secondary);
  color: var(--text-primary);
  border: 1px solid var(--border-color);
}

.cancel-btn:hover {
  border-color: var(--primary);
}

.entries-list {
  display: grid;
  gap: 20px;
}

.empty-state {
  text-align: center;
  padding: 60px 20px;
  color: var(--text-secondary);
}

.empty-state i {
  font-size: 64px;
  margin-bottom: 20px;
  opacity: 0.5;
}

.entry-card {
  background: var(--surface-elevated, var(--bg-primary));
  border: 1px solid var(--shell-divider, var(--border-color));
  border-radius: 12px;
  padding: 20px;
  box-shadow: var(--shadow);
  transition: var(--transition);
}

.entry-card:hover {
  box-shadow: 0 8px 25px rgba(0, 0, 0, 0.14);
}

.entry-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 15px;
  padding-bottom: 15px;
  border-bottom: 1px solid var(--shell-divider, var(--border-color));
}

.entry-header h3 {
  font-size: 20px;
  color: var(--text-primary);
}

.entry-actions {
  display: flex;
  gap: 10px;
}

.icon-btn {
  background: none;
  border: none;
  color: var(--text-secondary);
  cursor: pointer;
  padding: 8px;
  border-radius: 6px;
  transition: var(--transition);
}

.icon-btn:hover {
  background: var(--bg-secondary);
  color: var(--primary);
}

.entry-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.entry-field {
  display: flex;
  align-items: center;
  gap: 10px;
}

.entry-field label {
  font-weight: 500;
  min-width: 80px;
  color: var(--text-secondary);
}

.entry-field span {
  flex: 1;
  color: var(--text-primary);
  word-break: break-all;
}

.copy-btn,
.toggle-btn {
  background: none;
  border: none;
  color: var(--primary);
  cursor: pointer;
  padding: 5px 10px;
  border-radius: 4px;
  transition: var(--transition);
}

.copy-btn:hover,
.toggle-btn:hover {
  background: rgba(67, 97, 238, 0.1);
}

.url-link {
  color: var(--primary);
  text-decoration: none;
  word-break: break-all;
}

.url-link:hover {
  text-decoration: underline;
}
</style>
