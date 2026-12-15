<script setup>
import { computed, onUnmounted, ref } from 'vue'
import { X } from '@lucide/vue'
import FormRow from './FormRow.vue'

const props = defineProps({
  modelValue: { type: Object, required: true },
})

const emit = defineEmits(['update:modelValue'])

const listening = ref(false)
const held = new Set()
const gesture = new Set()
const seen = { ctrl: false, alt: false, shift: false, win: false }

const names = {
  RCtrl: 'Right Ctrl',
  RAlt: 'Right Alt',
  RShift: 'Right Shift',
  RWin: 'Right Win',
  Shift: 'Shift',
  Win: 'Win',
  Ctrl: 'Ctrl',
  Alt: 'Alt',
}

function blankChord(key = '') {
  return {
    key,
    ctrl: false,
    rctrl: false,
    alt: false,
    ralt: false,
    shift: false,
    rshift: false,
    win: false,
    rwin: false,
  }
}

const caption = computed(() => {
  if (listening.value) return 'Нажмите клавишу'
  return formatChord(props.modelValue) || 'Нажмите сочетание'
})

const filled = computed(() => Boolean(props.modelValue?.key))

function formatChord(chord) {
  if (!chord?.key) return ''
  const parts = []
  if (chord.ctrl) parts.push('Ctrl')
  if (chord.rctrl) parts.push('Right Ctrl')
  if (chord.alt) parts.push('Alt')
  if (chord.ralt) parts.push('Right Alt')
  if (chord.shift) parts.push('Shift')
  if (chord.rshift) parts.push('Right Shift')
  if (chord.win) parts.push('Win')
  if (chord.rwin) parts.push('Right Win')
  const key = names[chord.key] || chord.key
  if (!parts.includes(key)) parts.push(key)
  return parts.join(' + ')
}

function modifierName(code) {
  const named = {
    ShiftLeft: 'Shift',
    ShiftRight: 'RShift',
    ControlLeft: 'Ctrl',
    ControlRight: 'RCtrl',
    AltLeft: 'Alt',
    AltRight: 'RAlt',
    MetaLeft: 'Win',
    MetaRight: 'RWin',
  }
  return named[code] || ''
}

function flagsFrom(codes) {
  return {
    ctrl: codes.has('ControlLeft'),
    rctrl: codes.has('ControlRight'),
    alt: codes.has('AltLeft'),
    ralt: codes.has('AltRight'),
    shift: codes.has('ShiftLeft'),
    rshift: codes.has('ShiftRight'),
    win: codes.has('MetaLeft'),
    rwin: codes.has('MetaRight'),
  }
}

function keyName(event) {
  const code = event.code || ''
  if (/^Key[A-Z]$/.test(code)) return code.slice(3)
  if (/^Digit[0-9]$/.test(code)) return code.slice(5)
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) return code
  const named = {
    Space: 'Space',
    Enter: 'Enter',
    Tab: 'Tab',
    Escape: 'Esc',
    ArrowUp: 'Up',
    ArrowDown: 'Down',
    ArrowLeft: 'Left',
    ArrowRight: 'Right',
  }
  return named[code] || ''
}

function hasCode(codes, prefix) {
  return [...codes].some((code) => code.startsWith(prefix))
}

function remember(event) {
  if (modifierName(event.code)) gesture.add(event.code)
  if (event.metaKey || (event.code || '').startsWith('Meta')) seen.win = true
  if (event.ctrlKey || (event.code || '').startsWith('Control')) seen.ctrl = true
  if (event.altKey || (event.code || '').startsWith('Alt')) seen.alt = true
  if (event.shiftKey || (event.code || '').startsWith('Shift')) seen.shift = true
}

function chordCodes() {
  const codes = new Set(gesture)
  if (seen.win && !hasCode(codes, 'Meta')) codes.add('MetaLeft')
  if (seen.ctrl && !hasCode(codes, 'Control')) codes.add('ControlLeft')
  if (seen.alt && !hasCode(codes, 'Alt')) codes.add('AltLeft')
  if (seen.shift && !hasCode(codes, 'Shift')) codes.add('ShiftLeft')
  return codes
}

function onKeyDown(event) {
  if (!listening.value) return
  event.preventDefault()
  event.stopPropagation()
  if (event.code === 'Escape' && held.size === 0 && gesture.size === 0) {
    stop()
    return
  }
  remember(event)
  if (modifierName(event.code)) {
    held.add(event.code)
    return
  }
  const key = keyName(event)
  if (!key) return
  emit('update:modelValue', { key, ...flagsFrom(chordCodes()) })
  stop()
}

function onKeyUp(event) {
  if (!listening.value || !held.has(event.code)) return
  event.preventDefault()
  event.stopPropagation()
  const released = event.code
  held.delete(released)
  if (held.size > 0) return
  const codes = chordCodes()
  codes.delete(released)
  const key = modifierName(released)
  if (!key) return
  emit('update:modelValue', { key, ...flagsFrom(codes) })
  stop()
}

function start() {
  held.clear()
  gesture.clear()
  seen.ctrl = false
  seen.alt = false
  seen.shift = false
  seen.win = false
  listening.value = true
  window.addEventListener('keydown', onKeyDown, true)
  window.addEventListener('keyup', onKeyUp, true)
}

function stop() {
  listening.value = false
  held.clear()
  gesture.clear()
  window.removeEventListener('keydown', onKeyDown, true)
  window.removeEventListener('keyup', onKeyUp, true)
}

function toggle() {
  if (listening.value) stop()
  else start()
}

function clearChord() {
  stop()
  emit('update:modelValue', blankChord())
}

onUnmounted(stop)
</script>

<template>
  <FormRow label="Сочетание">
    <div class="capture-line">
      <button type="button" class="capture" :class="{ on: listening }" @click="toggle">{{ caption }}</button>
      <button v-if="filled" type="button" class="icon" title="Сбросить" @click="clearChord">
        <X :size="16" :stroke-width="1.75" />
      </button>
    </div>
  </FormRow>
</template>
