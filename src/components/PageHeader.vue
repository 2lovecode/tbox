<script setup lang="ts">
import { useRouter } from 'vue-router'

defineProps<{
  title: string
  description?: string
  showBack?: boolean
}>()

const router = useRouter()

const goBack = () => {
  router.push('/')
}
</script>

<template>
  <div class="page-header">
    <div class="header-content">
      <div class="header-left">
        <button v-if="showBack" @click="goBack" class="back-btn" aria-label="返回">
          <i class="fas fa-arrow-left"></i>
        </button>
        <div class="header-titles">
          <h1>{{ title }}</h1>
          <p v-if="description" class="header-desc">{{ description }}</p>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.page-header {
  margin-bottom: 20px;
}

.header-content {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 14px;
}

.header-titles {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.back-btn {
  width: 36px;
  height: 36px;
  border: 1px solid var(--shell-divider, var(--border-color));
  background: var(--surface-elevated, var(--bg-primary));
  border-radius: 10px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  color: var(--text-secondary);
  transition: var(--transition);
  flex-shrink: 0;
}

.back-btn:hover {
  background: var(--primary);
  border-color: var(--primary);
  color: white;
  transform: translateX(-2px);
}

.page-header h1 {
  font-size: 22px;
  font-weight: 700;
  color: var(--text-primary);
  margin: 0;
  line-height: 1.25;
}

.header-desc {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
  line-height: 1.45;
}
</style>
