<script setup>
import { useSession } from '../session.js'

const { confirm, closeConfirm } = useSession()
</script>

<template>
  <div class="modal">
    <div class="dialog">
      <h1>{{ confirm.title }}</h1>
      <p>{{ confirm.text }}</p>
      <div class="actions">
        <button @click="closeConfirm">Отмена</button>
        <button class="danger" @click="confirm.run()">{{ confirm.ok }}</button>
      </div>
    </div>
  </div>
</template>
