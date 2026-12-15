<script setup>
import { ArrowLeft, ArrowRight, ChevronLeft, ChevronRight, ChevronsLeft, ChevronsRight, Plus } from '@lucide/vue'
import { keyCaption, zoneCaption } from '../catalog.js'
import { useSession } from '../session.js'

const {
  config, scene, pageIndex, selected, saveError, configError, faces,
  keyAt, zoneAt, selectPage, addPage, openCell, openMenu,
} = useSession()

function chassisStyle() {
  const color = config.value?.device?.body_color
  if (!color || color.length < 3) return null
  return { background: `rgb(${color[0]}, ${color[1]}, ${color[2]})` }
}

function rgb(color, fallback) {
  const value = color && color.length >= 3 ? color : fallback
  return `rgb(${value[0]}, ${value[1]}, ${value[2]})`
}

function tilePaint(item) {
  const device = config.value?.device || {}
  return {
    background: rgb(item?.colors?.bg || device.bg_color, [0, 0, 0]),
    color: rgb(item?.colors?.digit || device.digit_color, [74, 158, 255]),
  }
}

function faceKey(slot) {
  if (!faces.value || faces.value.page !== pageIndex.value) return ''
  return faces.value.keys[slot - 1] || ''
}

function faceZone(slot) {
  if (!faces.value || faces.value.page !== pageIndex.value) return ''
  return faces.value.zones[slot - 1] || ''
}
</script>

<template>
  <main class="stage">
    <div class="deck-wrap">
      <div class="chassis" :style="chassisStyle()">
        <p class="brand">AKP DECK</p>
        <div class="keys">
          <button
            v-for="slot in 10"
            :key="slot"
            class="key"
            :class="{ on: selected?.kind === 'key' && selected.index === slot }"
            :style="tilePaint(keyAt(slot))"
            @click="openCell('key', slot)"
          >
            <img v-if="faceKey(slot)" :src="faceKey(slot)" alt="" />
            <template v-else>
              <small>{{ slot }}</small>
              <ArrowRight v-if="keyAt(slot)?.type === 'next_page'" :size="28" :stroke-width="1.75" />
              <ArrowLeft v-else-if="keyAt(slot)?.type === 'prev_page'" :size="28" :stroke-width="1.75" />
              <ChevronsRight v-else-if="keyAt(slot)?.type === 'next_scene'" :size="28" :stroke-width="1.75" />
              <ChevronsLeft v-else-if="keyAt(slot)?.type === 'prev_scene'" :size="28" :stroke-width="1.75" />
              <b v-else>{{ keyCaption(keyAt(slot)) }}</b>
            </template>
          </button>
        </div>
        <div class="strip">
          <button class="edge" title="Свайп влево" :class="{ on: selected?.kind === 'swipe' }" @click="openCell('swipe', 0)">
            <ChevronLeft :size="16" :stroke-width="1.75" />
          </button>
          <div class="zones">
            <button
              v-for="slot in 4"
              :key="slot"
              class="zone"
              :class="{ on: selected?.kind === 'zone' && selected.index === slot }"
              :style="tilePaint(zoneAt(slot))"
              @click="openCell('zone', slot)"
            >
              <img v-if="faceZone(slot)" :src="faceZone(slot)" alt="" />
              <template v-else>
                <small>Зона {{ slot }}</small>
                <b>{{ zoneCaption(zoneAt(slot)) || 'Пусто' }}</b>
              </template>
            </button>
          </div>
          <button class="edge" title="Свайп вправо" :class="{ on: selected?.kind === 'swipe' }" @click="openCell('swipe', 0)">
            <ChevronRight :size="16" :stroke-width="1.75" />
          </button>
        </div>
        <div class="knobs">
          <button
            v-for="slot in 4"
            :key="slot"
            class="knob"
            :class="{ on: selected?.kind === 'encoder' && selected.index === slot }"
            @click="openCell('encoder', slot)"
          >{{ slot }}</button>
        </div>
      </div>
      <div class="pages">
        <div class="track">
          <button
            v-for="(item, index) in scene?.pages || []"
            :key="index"
            class="pill"
            :class="{ on: index === pageIndex }"
            @click="selectPage(index)"
            @contextmenu="openMenu('page', index, $event)"
          >{{ item.name }}</button>
        </div>
        <button v-if="(scene?.pages.length || 0) < 8" class="icon" title="Страница" @click="addPage">
          <Plus :size="16" :stroke-width="1.75" />
        </button>
      </div>
      <div class="error">{{ saveError || configError }}</div>
    </div>
  </main>
</template>
