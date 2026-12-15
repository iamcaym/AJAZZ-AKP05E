<script setup>
defineProps({
  label: { type: String, required: true },
})
</script>

<template>
  <div class="row">
    <span>{{ label }}</span>
    <slot />
  </div>
</template>
