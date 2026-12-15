<script setup>
import { provideSession } from './session.js'
import ConfirmDialog from './components/ConfirmDialog.vue'
import RenameDialog from './components/RenameDialog.vue'
import ContextMenu from './components/ContextMenu.vue'
import DeckView from './components/DeckView.vue'
import Inspector from './components/Inspector.vue'
import SettingsPanel from './components/SettingsPanel.vue'
import Sidebar from './components/Sidebar.vue'

const { config, settingsOpen, inspectorOpen, confirm, rename } = provideSession()
</script>

<template>
  <div v-if="!config" class="loading">Загрузка</div>
  <div v-else class="shell" :class="{ 'show-inspector': inspectorOpen }">
    <Sidebar />
    <SettingsPanel v-if="settingsOpen" />
    <DeckView v-else />
    <Inspector v-if="inspectorOpen" />
    <ConfirmDialog v-if="confirm" />
    <RenameDialog v-if="rename" />
    <ContextMenu />
  </div>
</template>
