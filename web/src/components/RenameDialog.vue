<script setup>
import { nextTick, onMounted, ref } from 'vue'
import { useSession } from '../session.js'

const { rename, commitRename, cancelRename } = useSession()
const field = ref(null)

onMounted(() => nextTick(() => {
  field.value?.focus()
  field.value?.select()
}))
</script>

<template>
  <div class="modal">
    <form class="dialog" @submit.prevent="commitRename">
      <h1>{{ rename.title }}</h1>
      <input ref="field" type="text" v-model="rename.draft" />
      <div class="actions">
        <button type="button" @click="cancelRename">Отмена</button>
        <button type="submit" class="accent">Сохранить</button>
      </div>
    </form>
  </div>
</template>
