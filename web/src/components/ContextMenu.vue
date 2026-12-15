<script setup>
import { onMounted, onUnmounted } from 'vue'
import { useSession } from '../session.js'

const { menu, beginRename, cancelMenu, askDeleteMenu } = useSession()

function onPointer(event) {
  if (!menu.value || event.target.closest('.popup')) return
  cancelMenu()
}

onMounted(() => document.addEventListener('pointerdown', onPointer))
onUnmounted(() => document.removeEventListener('pointerdown', onPointer))
</script>

<template>
  <div
    v-if="menu"
    class="popup"
    :style="{ left: `${menu.x}px`, top: `${menu.y}px` }"
  >
    <button type="button" @click="beginRename">Переименовать</button>
    <button type="button" class="danger" :disabled="!menu.canDelete" @click="askDeleteMenu">Удалить</button>
  </div>
</template>
