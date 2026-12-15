<script setup>
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue'

const props = defineProps({
  modelValue: { type: String, default: '' },
  options: { type: Array, required: true },
  placeholder: { type: String, default: 'Не назначено' },
})

const emit = defineEmits(['update:modelValue'])

const open = ref(false)
const root = ref(null)
const list = ref(null)
const place = ref({ top: '0px', left: '0px', width: '180px' })

const broken = ref({})
const chosen = computed(() => props.options.find((item) => item.value === props.modelValue))
const current = computed(() => chosen.value?.label || props.placeholder)

function iconSrc(item) {
  if (!item?.icon || broken.value[item.value]) return ''
  return item.icon
}

function breakIcon(value) {
  broken.value = { ...broken.value, [value]: true }
}

function position() {
  const rect = root.value?.getBoundingClientRect()
  if (!rect) return
  const height = Math.min(240, props.options.length * 32 + 8)
  const width = Math.max(180, rect.width)
  let top = rect.bottom + 4
  if (top + height > window.innerHeight - 8) top = Math.max(8, rect.top - height - 4)
  let left = rect.right - width
  if (left < 12) left = 12
  if (left + width > window.innerWidth - 12) left = Math.max(12, window.innerWidth - 12 - width)
  place.value = { top: `${top}px`, left: `${left}px`, width: `${width}px` }
}

function toggle() {
  open.value = !open.value
  if (open.value) nextTick(position)
}

function pick(value) {
  emit('update:modelValue', value)
  open.value = false
}

function onPointer(event) {
  if (root.value?.contains(event.target) || list.value?.contains(event.target)) return
  open.value = false
}

function onKey(event) {
  if (event.key === 'Escape') open.value = false
}

onMounted(() => {
  document.addEventListener('pointerdown', onPointer)
  window.addEventListener('keydown', onKey)
})

onUnmounted(() => {
  document.removeEventListener('pointerdown', onPointer)
  window.removeEventListener('keydown', onKey)
})
</script>

<template>
  <div ref="root" class="pick">
    <button type="button" class="pick-value" @click="toggle">
      <span class="pick-current">
        <span v-if="chosen?.icon || chosen?.mark" class="pick-icon">
          <img v-if="iconSrc(chosen)" :src="iconSrc(chosen)" alt="" @error="breakIcon(chosen.value)" />
          <b v-else>{{ chosen.mark }}</b>
        </span>
        <span>{{ current }}</span>
      </span>
      <svg class="pick-chevron" viewBox="0 0 16 16" aria-hidden="true">
        <path d="M4.2 6.2 L8 10 L11.8 6.2" />
      </svg>
    </button>
    <Teleport to="body">
      <div v-if="open" ref="list" class="pick-list" :style="place">
        <template v-for="item in options" :key="item.heading || item.value">
        <div v-if="item.heading" class="pick-head">{{ item.heading }}</div>
        <button
          v-else
          type="button"
          :class="{ on: item.value === modelValue }"
          @click="pick(item.value)"
        >
          <span class="pick-slot">
            <svg v-if="item.value === modelValue" class="pick-tick" viewBox="0 0 16 16" aria-hidden="true">
              <path d="M3.2 8.2 L6.4 11.4 L12.8 4.4" />
            </svg>
          </span>
          <span v-if="item.icon || item.mark" class="pick-icon">
            <img v-if="iconSrc(item)" :src="iconSrc(item)" alt="" @error="breakIcon(item.value)" />
            <b v-else>{{ item.mark }}</b>
          </span>
          <span class="pick-label">{{ item.label }}</span>
        </button>
        </template>
      </div>
    </Teleport>
  </div>
</template>
