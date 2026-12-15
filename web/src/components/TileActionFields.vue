<script setup>
import { computed } from 'vue'
import { TILE, tileKey, tileValue, withNav } from '../catalog.js'
import FormRow from './FormRow.vue'
import HotkeyField from './HotkeyField.vue'
import SelectMenu from './SelectMenu.vue'

const props = defineProps({
  label: { type: String, required: true },
  modelValue: { type: [String, Object], default: 'no_action' },
})

const emit = defineEmits(['update:modelValue'])

const options = withNav(TILE)
const mode = computed(() => tileKey(props.modelValue))
const hotkey = computed(() => (props.modelValue && props.modelValue.hotkey) || null)
const launchPath = computed(() => (props.modelValue && props.modelValue.launch ? props.modelValue.launch.path : null))

function choose(key) {
  emit('update:modelValue', tileValue(key, props.modelValue))
}

function setHotkey(chord) {
  emit('update:modelValue', { hotkey: chord })
}
</script>

<template>
  <FormRow :label="label">
    <SelectMenu :model-value="mode" :options="options" @update:model-value="choose" />
  </FormRow>
  <HotkeyField v-if="hotkey" :model-value="hotkey" @update:model-value="setHotkey" />
  <FormRow v-if="launchPath != null" label="Путь">
    <input type="text" :value="launchPath" @input="emit('update:modelValue', { launch: { path: $event.target.value } })" />
  </FormRow>
</template>
