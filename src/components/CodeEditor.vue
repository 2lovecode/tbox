<template>
  <div class="code-editor">
    <textarea
      v-if="!readOnly"
      v-model="internalValue"
      :placeholder="placeholder"
      :readonly="readOnly"
      :rows="rows"
      class="code-textarea"
      @input="onInput"
    ></textarea>
    <pre v-else class="code-display"><code>{{ internalValue }}</code></pre>
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'

interface Props {
  modelValue: string
  placeholder?: string
  readOnly?: boolean
  rows?: number
  language?: string
}

const props = withDefaults(defineProps<Props>(), {
  placeholder: 'Enter code...',
  readOnly: false,
  rows: 10,
  language: 'text'
})

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void
}>()

const internalValue = ref(props.modelValue)

watch(() => props.modelValue, (newValue) => {
  internalValue.value = newValue
})

function onInput(event: Event) {
  const target = event.target as HTMLTextAreaElement
  internalValue.value = target.value
  emit('update:modelValue', target.value)
}
</script>

<style scoped>
.code-editor {
  width: 100%;
  border: 1px solid var(--border-color);
  border-radius: 0.5rem;
  overflow: hidden;
  background: var(--code-bg, var(--bg-secondary));
  transition: border-color 0.2s, background-color 0.2s;
}

.code-textarea {
  width: 100%;
  padding: 1rem;
  font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
  font-size: 0.875rem;
  line-height: 1.5;
  border: none;
  outline: none;
  resize: vertical;
  background: transparent;
  color: var(--code-fg, var(--text-primary));
  box-sizing: border-box;
}

.code-textarea::placeholder {
  color: var(--text-secondary);
  opacity: 0.75;
}

.code-display {
  margin: 0;
  padding: 1rem;
  overflow: auto;
  font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
  font-size: 0.875rem;
  line-height: 1.5;
  color: var(--code-fg, var(--text-primary));
}

.code-textarea:focus-visible,
.code-editor:focus-within {
  border-color: var(--primary);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--primary) 16%, transparent);
}
</style>
