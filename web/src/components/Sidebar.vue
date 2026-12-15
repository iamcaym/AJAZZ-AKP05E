<script setup>
import { Plus, Settings, Undo2 } from '@lucide/vue'
import { useSession } from '../session.js'
import SelectMenu from './SelectMenu.vue'

const {
  config, settingsOpen, undoCount, dirty, status,
  undo, toggleSettings, selectScene, addScene, openMenu,
} = useSession()
</script>

<template>
  <aside class="side">
    <div class="tools">
      <button class="icon" :class="{ on: settingsOpen }" title="Настройки" @click="toggleSettings">
        <Settings :size="16" :stroke-width="1.75" />
      </button>
      <button class="icon" title="Отменить" :disabled="undoCount === 0 && !dirty" @click="undo">
        <Undo2 :size="16" :stroke-width="1.75" />
      </button>
    </div>
    <div class="group-row">
      <div class="group">Сцены</div>
      <button class="icon" title="Новая сцена" @click="addScene">
        <Plus :size="16" :stroke-width="1.75" />
      </button>
    </div>
    <div class="scenes">
      <button
        v-for="(item, index) in config.scenes"
        :key="index"
        :class="{ on: index === config.active_scene && !settingsOpen }"
        @click="selectScene(index)"
        @contextmenu="openMenu('scene', index, $event)"
      >{{ item.name }}</button>
    </div>
    <div class="grow"></div>
    <div class="status">{{ status }}</div>
    <div class="group">Устройство</div>
    <SelectMenu model-value="akp05e" :options="[{ value: 'akp05e', label: 'AKP05E' }]" />
  </aside>
</template>
