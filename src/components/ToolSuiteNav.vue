<script setup lang="ts">
import { computed } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { suiteForRoute } from '@/config/toolSuites';

const route = useRoute();
const router = useRouter();

const suite = computed(() => suiteForRoute(route.path));

const switchTo = (path: string) => {
  if (path !== route.path) {
    // replace：成员间切换不堆积历史，返回仍回到工具箱
    void router.replace(path);
  }
};
</script>

<template>
  <nav v-if="suite" class="tool-suite-nav" :aria-label="suite.name">
    <span class="suite-name">
      <i :class="suite.icon"></i>
      {{ suite.name }}
    </span>
    <div class="suite-tabs" role="tablist">
      <button
        v-for="m in suite.members"
        :key="m.route"
        type="button"
        role="tab"
        class="suite-tab"
        :class="{ active: m.route === route.path }"
        :aria-selected="m.route === route.path"
        @click="switchTo(m.route)"
      >
        <i :class="m.icon"></i>
        <span>{{ m.label }}</span>
      </button>
    </div>
  </nav>
</template>

<style scoped>
.tool-suite-nav {
  flex: none;
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 10px var(--shell-gutter, 16px);
  border-bottom: 1px solid var(--shell-divider, #e2e8f0);
  overflow-x: auto;
}

.suite-name {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary, #64748b);
  white-space: nowrap;
}

.suite-tabs {
  display: flex;
  gap: 4px;
  padding: 3px;
  border-radius: 10px;
  background: color-mix(in srgb, var(--text-secondary, #64748b) 10%, transparent);
}

.suite-tab {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 14px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--text-secondary, #64748b);
  font-size: 13px;
  cursor: pointer;
  white-space: nowrap;
  transition: background 0.15s ease, color 0.15s ease;
}

.suite-tab:hover {
  color: var(--primary);
}

.suite-tab.active {
  background: var(--surface-elevated, #fff);
  color: var(--primary);
  font-weight: 600;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08);
}

.suite-tab i {
  font-size: 12px;
}
</style>
