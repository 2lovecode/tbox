<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue';

// 纵向（上/下）可拖拽分栏：拖分隔条调整上栏占比，按 storageKey 记忆比例，双击复位。
// 只存比例不存像素，窗口高度变化后仍按比例生效。
const props = withDefaults(
  defineProps<{
    storageKey: string;
    defaultRatio?: number;
    min?: number;
    max?: number;
    /** 整体高度（CSS 值） */
    height?: string;
    /** 每个分栏的最小像素高度，避免拖到内容被挤没 */
    minPanePx?: number;
  }>(),
  {
    minPanePx: 160,
    defaultRatio: 0.5,
    min: 0.2,
    max: 0.8,
    height: 'clamp(420px, calc(100vh - 320px), 1100px)',
  },
);

const STORAGE_PREFIX = 'tbox.split.';

const clamp = (v: number) => Math.min(props.max, Math.max(props.min, v));

const readStored = (): number => {
  try {
    const raw = localStorage.getItem(STORAGE_PREFIX + props.storageKey);
    const n = raw == null ? NaN : Number(raw);
    return Number.isFinite(n) ? clamp(n) : props.defaultRatio;
  } catch {
    return props.defaultRatio;
  }
};

const ratio = ref(readStored());
const dragging = ref(false);
const container = ref<HTMLElement | null>(null);

const persist = () => {
  try {
    localStorage.setItem(STORAGE_PREFIX + props.storageKey, ratio.value.toFixed(4));
  } catch {
    /* 存储不可用时仅本次会话生效 */
  }
};

const onPointerMove = (e: PointerEvent) => {
  const el = container.value;
  if (!dragging.value || !el) return;
  const rect = el.getBoundingClientRect();
  if (rect.height <= 0) return;
  const pxBound = props.minPanePx / rect.height;
  const lo = Math.max(props.min, pxBound);
  const hi = Math.min(props.max, 1 - pxBound);
  const next = (e.clientY - rect.top) / rect.height;
  ratio.value = lo > hi ? 0.5 : Math.min(hi, Math.max(lo, next));
};

const stopDrag = () => {
  if (!dragging.value) return;
  dragging.value = false;
  window.removeEventListener('pointermove', onPointerMove);
  window.removeEventListener('pointerup', stopDrag);
  window.removeEventListener('pointercancel', stopDrag);
  document.body.style.userSelect = '';
  persist();
};

const startDrag = (e: PointerEvent) => {
  if (e.button !== 0) return;
  e.preventDefault();
  dragging.value = true;
  document.body.style.userSelect = 'none';
  window.addEventListener('pointermove', onPointerMove);
  window.addEventListener('pointerup', stopDrag);
  window.addEventListener('pointercancel', stopDrag);
};

const reset = () => {
  ratio.value = clamp(props.defaultRatio);
  persist();
};

const onKeydown = (e: KeyboardEvent) => {
  const step = e.shiftKey ? 0.1 : 0.05;
  if (e.key === 'ArrowUp') ratio.value = clamp(ratio.value - step);
  else if (e.key === 'ArrowDown') ratio.value = clamp(ratio.value + step);
  else return;
  e.preventDefault();
  persist();
};

onBeforeUnmount(stopDrag);

const topStyle = computed(() => ({ flexBasis: `${ratio.value * 100}%` }));
const minPane = computed(() => `${props.minPanePx}px`);
</script>

<template>
  <div ref="container" class="resizable-split" :class="{ dragging }" :style="{ height }">
    <div class="split-pane split-top" :style="topStyle">
      <slot name="top" />
    </div>
    <div
      class="split-handle"
      role="separator"
      aria-orientation="horizontal"
      aria-label="拖动调整上下区域高度，双击复位"
      title="拖动调整高度，双击复位"
      tabindex="0"
      :aria-valuenow="Math.round(ratio * 100)"
      :aria-valuemin="Math.round(min * 100)"
      :aria-valuemax="Math.round(max * 100)"
      @pointerdown="startDrag"
      @dblclick="reset"
      @keydown="onKeydown"
    >
      <span class="grip"></span>
    </div>
    <div class="split-pane split-bottom">
      <slot name="bottom" />
    </div>
  </div>
</template>

<style scoped>
.resizable-split {
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.split-pane {
  display: flex;
  flex-direction: column;
  min-height: v-bind(minPane);
  overflow: hidden;
}

.split-top {
  flex-grow: 0;
  flex-shrink: 1;
}

.split-bottom {
  flex: 1 1 0;
}

.split-handle {
  flex: none;
  height: 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: row-resize;
  touch-action: none;
  outline: none;
}

.grip {
  width: 48px;
  height: 4px;
  border-radius: 2px;
  background: var(--border-color, #d0d5dd);
  transition: background 0.15s ease, width 0.15s ease;
}

.split-handle:hover .grip,
.split-handle:focus-visible .grip,
.dragging .grip {
  background: var(--primary, #4361ee);
  width: 72px;
}

.dragging {
  cursor: row-resize;
}
</style>
