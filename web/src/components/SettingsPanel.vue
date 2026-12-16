<script setup>
import { computed, ref } from 'vue'
import { rgbToHex } from '../catalog.js'
import { useSession } from '../session.js'
import FormRow from './FormRow.vue'

const {
  config, theme, sessions, saveError, configError,
  setTheme, setNumber, setColor, toggleAutostart, askReset, toggleMixer,
  version, updateNote, updateUrl, updateFailed, checkingUpdate, checkUpdate, openUpdate,
} = useSession()

const tab = ref('general')
const broken = ref({})

const mixerGroups = computed(() => {
  const saved = config.value?.audio?.mixers || []
  const live = new Set((sessions.value || []).map((item) => item.app))
  const rows = new Map()
  for (const entry of saved) {
    rows.set(entry.app, {
      app: entry.app,
      name: entry.name || entry.app,
      hidden: !!entry.hidden,
      live: live.has(entry.app),
    })
  }
  for (const session of sessions.value || []) {
    if (rows.has(session.app)) continue
    rows.set(session.app, { app: session.app, name: session.name || session.app, hidden: false, live: true })
  }
  const byName = (a, b) => a.name.localeCompare(b.name, 'ru')
  const items = [...rows.values()]
  return [
    { title: 'Активные', items: items.filter((item) => item.live).sort(byName) },
    { title: 'Неактивные', items: items.filter((item) => !item.live).sort(byName) },
  ].filter((group) => group.items.length)
})

function mixerIcon(app) {
  if (!window.ipc || broken.value[app]) return ''
  return `/icon/${encodeURIComponent(app)}`
}

function hideIcon(app) {
  broken.value = { ...broken.value, [app]: true }
}
</script>

<template>
  <main class="stage settings">
    <div class="column">
      <h1>Настройки</h1>
      <div class="segment settings-tabs">
        <button :class="{ on: tab === 'general' }" @click="tab = 'general'">Общие</button>
        <button :class="{ on: tab === 'mixers' }" @click="tab = 'mixers'">Микшеры</button>
      </div>
      <template v-if="tab === 'general'">
      <div class="section">Оформление</div>
      <div class="card">
        <FormRow label="Тема">
          <div class="segment">
            <button :class="{ on: theme === 'dark' }" @click="setTheme('dark')">Тёмная</button>
            <button :class="{ on: theme === 'light' }" @click="setTheme('light')">Светлая</button>
          </div>
        </FormRow>
      </div>
      <div class="section">Кнопки</div>
      <div class="card">
        <FormRow label="Фон">
          <input type="color" :value="rgbToHex(config.device.bg_color || [0, 0, 0])" @input="setColor('bg_color', $event.target.value)" />
        </FormRow>
        <FormRow label="Цвет шрифта">
          <input type="color" :value="rgbToHex(config.device.digit_color)" @input="setColor('digit_color', $event.target.value)" />
        </FormRow>
      </div>
      <div class="section">Устройство</div>
      <div class="card">
        <FormRow label="Яркость">
          <input type="range" min="0" max="100" :value="config.device.brightness" @input="setNumber('brightness', $event.target.value, 0, 100)" />
        </FormRow>
        <FormRow label="Цвет полос">
          <input type="color" :value="rgbToHex(config.device.bar_color)" @input="setColor('bar_color', $event.target.value)" />
        </FormRow>
        <FormRow label="Частота, Гц">
          <input type="number" min="1" max="60" :value="config.device.refresh_hz" @change="setNumber('refresh', $event.target.value, 1, 60)" />
        </FormRow>
        <FormRow label="Цвет">
          <input type="color" :value="rgbToHex(config.device.body_color || [20, 22, 28])" @input="setColor('body_color', $event.target.value)" />
        </FormRow>
      </div>
      <div class="section">Система</div>
      <div class="card">
        <FormRow label="Автозапуск">
          <button class="switch" :class="{ on: config.app.autostart }" @click="toggleAutostart"><i></i></button>
        </FormRow>
        <FormRow label="Версия">
          <span class="end">{{ version }}</span>
        </FormRow>
        <FormRow label="Обновления">
          <span class="end">
            <button type="button" :disabled="checkingUpdate" @click="checkUpdate">{{ checkingUpdate ? 'Проверка' : 'Проверить обновления' }}</button>
            <button v-if="updateUrl" type="button" @click="openUpdate">Открыть</button>
          </span>
        </FormRow>
        <p v-if="updateNote" :class="updateFailed ? 'error' : 'note'">{{ updateNote }}</p>
        <FormRow label="Опрос, мс">
          <input type="number" min="250" max="10000" :value="config.monitor.interval_ms" @change="setNumber('interval', $event.target.value, 250, 10000)" />
        </FormRow>
      </div>
      <div class="card">
        <button class="danger" @click="askReset">Вернуть значения по умолчанию</button>
      </div>
      </template>
      <template v-else>
        <template v-if="mixerGroups.length">
          <template v-for="group in mixerGroups" :key="group.title">
            <div class="section">{{ group.title }}</div>
            <div class="card">
              <div v-for="item in group.items" :key="item.app" class="row mixer">
                <span class="who">
                  <span class="mix-icon">
                    <img v-if="mixerIcon(item.app)" :src="mixerIcon(item.app)" alt="" @error="hideIcon(item.app)" />
                    <b v-else>{{ (item.name || item.app).slice(0, 1) }}</b>
                  </span>
                  <span>
                    <b>{{ item.name }}</b>
                    <small>{{ item.app }}</small>
                  </span>
                </span>
                <button class="switch" :class="{ on: !item.hidden }" :title="item.hidden ? 'Показать' : 'Скрыть'" @click="toggleMixer(item.app)"><i></i></button>
              </div>
            </div>
          </template>
        </template>
        <p v-else class="note">Пока нет известных микшеров. Они появятся, когда Windows отдаст аудиосессии.</p>
      </template>
      <div class="error">{{ saveError || configError }}</div>
    </div>
  </main>
</template>
