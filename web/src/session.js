import { computed, onMounted, onUnmounted, provide, inject, ref } from 'vue'
import { call } from './bridge.js'
import { bindingValue, blankKey, blankPage, hexToRgb, pressValue } from './catalog.js'

const sessionKey = Symbol('session')

export function provideSession() {
  const session = createSession()
  provide(sessionKey, session)
  return session
}

export function useSession() {
  return inject(sessionKey)
}

function createSession() {
  const config = ref(null)
  const pageIndex = ref(0)
  const revision = ref(0)
  const status = ref('')
  const configError = ref('')
  const saveError = ref('')
  const settingsOpen = ref(false)
  const selected = ref(null)
  const confirm = ref(null)
  const dirty = ref(false)
  const faces = ref(null)
  const sessions = ref([])
  const batteries = ref([])
  const menu = ref(null)
  const rename = ref(null)

  let epoch = 0
  let timer = 0
  let saving = false
  let again = false
  const undoStack = []
  const undoCount = ref(0)

  const version = ref('0.1.0')
  const updateNote = ref('')
  const updateUrl = ref('')
  const updateFailed = ref(false)
  const checkingUpdate = ref(false)
  const theme = computed(() => config.value?.app?.theme === 'light' ? 'light' : 'dark')
  const scene = computed(() => {
    const scenes = config.value?.scenes || []
    const index = Math.min(config.value?.active_scene || 0, Math.max(scenes.length - 1, 0))
    return scenes[index] || null
  })
  const inspectorOpen = computed(() => !settingsOpen.value && selected.value != null)

  function currentPage() {
    const cfg = config.value
    if (!cfg) return null
    return cfg.scenes?.[cfg.active_scene]?.pages?.[pageIndex.value] || null
  }

  function keyAt(slot) {
    return currentPage()?.keys?.find((item) => item.index === slot) || null
  }

  function zoneAt(slot) {
    return currentPage()?.zones?.find((item) => item.index === slot) || null
  }

  function encoderAt(slot) {
    return currentPage()?.encoders?.find((item) => item.index === slot) || null
  }

  function applyTheme() {
    document.documentElement.dataset.theme = theme.value
  }

  function take(state, replace) {
    if (!state) return
    status.value = state.status || ''
    configError.value = state.config_error || ''
    if (state.version) version.value = state.version
    if (!replace) return
    if (state.config) config.value = state.config
    revision.value = state.revision || 0
    pageIndex.value = state.active_page || 0
    dirty.value = false
    applyTheme()
    takeFaces(state)
    if (state.sessions) sessions.value = state.sessions
    if (state.batteries) batteries.value = state.batteries
    if (state.mixers && config.value?.audio) config.value.audio.mixers = state.mixers
  }

  function takeFaces(state) {
    if (!state?.faces || !window.ipc) return
    const src = (kind, hash, index) => hash ? `/face/${kind}/${index}?v=${hash}` : ''
    faces.value = {
      page: state.faces.page,
      keys: (state.faces.keys || []).map((hash, index) => src('key', hash, index + 1)),
      zones: (state.faces.zones || []).map((hash, index) => src('zone', hash, index + 1)),
    }
  }

  async function reload() {
    const msg = await call('state')
    if (msg.state) take(msg.state, true)
  }

  function edit(mutate) {
    if (!dirty.value) {
      undoStack.push(JSON.stringify({ config: config.value, page: pageIndex.value }))
      if (undoStack.length > 64) undoStack.shift()
      undoCount.value = undoStack.length
    }
    mutate()
    dirty.value = true
    applyTheme()
    const mine = ++epoch
    clearTimeout(timer)
    timer = setTimeout(() => persist(mine), 280)
  }

  async function persist(mine) {
    if (saving) {
      again = true
      return
    }
    saving = true
    const snapshot = JSON.parse(JSON.stringify(config.value))
    const activePage = pageIndex.value
    const msg = await call('save', { config: snapshot, active_page: activePage })
    saving = false
    if (msg.ok && msg.state) {
      revision.value = msg.state.revision
      if (mine === epoch && !again) {
        dirty.value = false
        saveError.value = ''
      }
    } else {
      saveError.value = msg.error || 'Не удалось сохранить'
      if (msg.state?.config && mine === epoch) {
        config.value = msg.state.config
        revision.value = msg.state.revision || revision.value
        dirty.value = false
        applyTheme()
      }
    }
    if (again) {
      again = false
      persist(epoch)
    }
  }

  async function undo() {
    const raw = undoStack.pop()
    undoCount.value = undoStack.length
    if (!raw || !config.value) return
    const data = JSON.parse(raw)
    clearTimeout(timer)
    epoch += 1
    config.value = data.config
    pageIndex.value = data.page
    dirty.value = true
    applyTheme()
    await persist(epoch)
  }

  function toggleSettings() {
    settingsOpen.value = !settingsOpen.value
    selected.value = null
  }

  function selectScene(index) {
    if (config.value.active_scene === index && pageIndex.value === 0 && !settingsOpen.value) return
    settingsOpen.value = false
    selected.value = null
    edit(() => {
      config.value.active_scene = index
      pageIndex.value = 0
    })
  }

  function openMenu(kind, index, event) {
    event.preventDefault()
    const width = 196
    const height = 76
    const pages = scene.value?.pages || []
    const canDelete = kind === 'scene'
      ? (config.value?.scenes.length || 0) > 1
      : pages.length > 1
    const draft = kind === 'scene'
      ? config.value.scenes[index]?.name || ''
      : pages[index]?.name || ''
    menu.value = {
      kind,
      index,
      x: Math.min(event.clientX, window.innerWidth - width - 8),
      y: Math.min(event.clientY, window.innerHeight - height - 8),
      draft,
      canDelete,
    }
  }

  function beginRename() {
    const current = menu.value
    if (!current) return
    menu.value = null
    rename.value = {
      kind: current.kind,
      index: current.index,
      draft: current.draft,
      title: current.kind === 'scene' ? 'Переименовать сцену' : 'Переименовать страницу',
    }
  }

  function commitRename() {
    const current = rename.value
    if (!current) return
    const name = current.draft.trim()
    rename.value = null
    if (!name) return
    edit(() => {
      if (current.kind === 'scene') config.value.scenes[current.index].name = name
      else if (scene.value?.pages?.[current.index]) scene.value.pages[current.index].name = name
    })
  }

  function cancelRename() {
    rename.value = null
  }

  function cancelMenu() {
    menu.value = null
  }

  function askDeleteMenu() {
    const current = menu.value
    if (!current || !current.canDelete) return
    menu.value = null
    if (current.kind === 'scene') {
      const name = config.value.scenes[current.index]?.name || 'сцену'
      const index = current.index
      confirm.value = { title: 'Удалить сцену', text: `Удалить «${name}»?`, ok: 'Удалить', run: () => deleteSceneAt(index) }
      return
    }
    const name = scene.value?.pages?.[current.index]?.name || 'страницу'
    const index = current.index
    confirm.value = { title: 'Удалить страницу', text: `Удалить «${name}»?`, ok: 'Удалить', run: () => deletePageAt(index) }
  }

  function deleteSceneAt(index) {
    confirm.value = null
    edit(() => {
      const active = config.value.active_scene
      config.value.scenes.splice(index, 1)
      if (active > index) config.value.active_scene = active - 1
      else if (active === index) {
        config.value.active_scene = Math.min(index, config.value.scenes.length - 1)
        pageIndex.value = 0
      }
      selected.value = null
      settingsOpen.value = false
    })
  }

  function deletePageAt(index) {
    confirm.value = null
    edit(() => {
      const pages = scene.value?.pages
      if (!pages || pages.length < 2) return
      pages.splice(index, 1)
      if (pageIndex.value > index) pageIndex.value -= 1
      else if (pageIndex.value >= pages.length) pageIndex.value = pages.length - 1
      selected.value = null
    })
  }

  function addScene() {
    settingsOpen.value = false
    selected.value = null
    edit(() => {
      const name = `Сцена ${config.value.scenes.length + 1}`
      config.value.scenes.push({ name, pages: [blankPage('1')] })
      config.value.active_scene = config.value.scenes.length - 1
      pageIndex.value = 0
    })
  }

  function selectPage(index) {
    if (pageIndex.value === index) return
    settingsOpen.value = false
    selected.value = null
    edit(() => { pageIndex.value = index })
  }

  function addPage() {
    const pages = scene.value?.pages
    if (!pages || pages.length >= 8) return
    edit(() => {
      pages.push(blankPage(String(pages.length + 1)))
      pageIndex.value = pages.length - 1
    })
  }

  function renameScene(name) {
    edit(() => { scene.value.name = name })
  }

  function openCell(kind, index) {
    settingsOpen.value = false
    selected.value = { kind, index }
  }

  function assignKey(type) {
    const slot = selected.value?.index
    const target = currentPage()
    if (!target || !slot) return
    edit(() => {
      const fresh = blankKey(slot, type)
      const found = target.keys.findIndex((item) => item.index === slot)
      if (found >= 0) target.keys.splice(found, 1, fresh)
      else target.keys.push(fresh)
    })
  }

  function clearKey() {
    const slot = selected.value?.index
    const target = currentPage()
    if (!target || !slot) return
    edit(() => { target.keys = target.keys.filter((item) => item.index !== slot) })
  }

  function patchKey(mutate) {
    const key = keyAt(selected.value?.index)
    if (!key) return
    edit(() => mutate(key))
  }

  function ensureZone() {
    const slot = selected.value?.index
    const target = currentPage()
    if (!target || !slot) return null
    let zone = target.zones.find((item) => item.index === slot)
    if (!zone) {
      zone = { index: slot, title: `VOL ${slot}`, style: 'value' }
      target.zones.push(zone)
    }
    return zone
  }

  function patchZone(mutate) {
    edit(() => {
      const zone = ensureZone()
      if (zone) mutate(zone)
    })
  }

  function zoneMode(slot) {
    return zoneAt(slot)?.metric ? 'metric' : 'mixer'
  }

  function placeholderTitle(zone) {
    const title = zone.title || ''
    return !title || title.startsWith('VOL ') || title === 'Динамический'
  }

  function setZoneMode(mode) {
    patchZone((zone) => {
      if (mode === 'metric') {
        zone.app = null
        zone.app_path = null
        zone.dynamic = false
        if (!zone.metric) zone.metric = 'cpu_temp'
        return
      }
      zone.metric = null
      zone.battery_device = null
      zone.battery_icon = null
      zone.dynamic = false
    })
  }

  function mixerChoices(slot) {
    const page = currentPage()
    const used = new Set((page?.zones || []).filter((item) => item.index !== slot && item.app).map((item) => item.app))
    const hidden = new Set((config.value?.audio?.mixers || []).filter((item) => item.hidden).map((item) => item.app))
    const seen = new Set()
    const items = []
    const push = (app, name) => {
      if (!app || used.has(app) || hidden.has(app) || seen.has(app)) return
      seen.add(app)
      const title = name || app
      items.push({
        value: app,
        name: title,
        label: title,
        icon: window.ipc ? `/icon/${encodeURIComponent(app)}` : '',
        mark: title.slice(0, 1).toUpperCase(),
      })
    }
    for (const item of sessions.value || []) push(item.app, item.name || item.app)
    items.sort((a, b) => a.name.localeCompare(b.name, 'ru'))
    return [{ value: '', label: 'Не назначено' }, { value: 'dynamic', label: 'Динамический захват' }].concat(items)
  }

  function mixerValue(slot) {
    const zone = zoneAt(slot)
    if (!zone || zone.metric) return ''
    if (zone.dynamic) return 'dynamic'
    return zone.app || ''
  }

  function takenBatteries(kind, index) {
    const page = currentPage()
    const ids = []
    for (const key of page?.keys || []) {
      if (kind === 'key' && key.index === index) continue
      if (key.type === 'metric' && key.metric === 'device_battery' && key.battery_device) ids.push(key.battery_device)
    }
    for (const zone of page?.zones || []) {
      if (kind === 'zone' && zone.index === index) continue
      if (zone.metric === 'device_battery' && zone.battery_device) ids.push(zone.battery_device)
    }
    return ids
  }

  function setZoneTap(action) {
    patchZone((zone) => { zone.tap_action = action })
  }

  function pageAction(field, fallback) {
    const page = currentPage()
    return page?.[field] || fallback
  }

  function setPageAction(field, action) {
    edit(() => {
      const page = currentPage()
      if (page) page[field] = action
    })
  }

  function setZoneMixer(value) {
    patchZone((zone) => {
      zone.metric = null
      zone.battery_device = null
      if (!value) {
        zone.dynamic = false
        zone.app = null
        zone.app_path = null
        if (placeholderTitle(zone)) zone.title = `VOL ${zone.index}`
        return
      }
      if (value === 'dynamic') {
        zone.dynamic = true
        zone.app = null
        zone.app_path = null
        if (placeholderTitle(zone)) zone.title = 'Динамический'
        return
      }
      const session = (sessions.value || []).find((item) => item.app === value)
      const saved = (config.value?.audio?.mixers || []).find((item) => item.app === value)
      const path = session?.exe_path || saved?.exe_path || ''
      zone.dynamic = false
      zone.app = value
      zone.app_path = path || null
      if (placeholderTitle(zone)) zone.title = session?.name || saved?.name || value
    })
  }

  function clearZone() {
    const slot = selected.value?.index
    const target = currentPage()
    if (!target || !slot) return
    edit(() => { target.zones = target.zones.filter((item) => item.index !== slot) })
  }

  function setTheme(next) {
    if (theme.value === next) return
    edit(() => { config.value.app.theme = next })
  }

  function toggleAutostart() {
    edit(() => { config.value.app.autostart = !config.value.app.autostart })
  }

  async function checkUpdate() {
    checkingUpdate.value = true
    updateNote.value = ''
    updateUrl.value = ''
    updateFailed.value = false
    const msg = await call('update')
    checkingUpdate.value = false
    if (!msg.ok || !msg.update) {
      updateFailed.value = true
      updateNote.value = msg.error || 'не удалось проверить обновления'
      return
    }
    if (msg.update.newer) {
      updateNote.value = `Доступна версия ${msg.update.latest}`
      updateUrl.value = msg.update.url || ''
    } else {
      updateNote.value = 'Установлена последняя версия'
    }
  }

  async function openUpdate() {
    if (!updateUrl.value) return
    const msg = await call('open', { url: updateUrl.value })
    if (!msg.ok) {
      updateFailed.value = true
      updateNote.value = msg.error || 'не удалось открыть страницу'
    }
  }

  function setNumber(path, value, min, max) {
    const number = Math.min(max, Math.max(min, Number(value) || 0))
    edit(() => {
      if (path === 'brightness') config.value.device.brightness = number
      if (path === 'refresh') config.value.device.refresh_hz = number
      if (path === 'interval') config.value.monitor.interval_ms = number
    })
  }

  function setColor(field, hex) {
    edit(() => { config.value.device[field] = hexToRgb(hex) })
  }

  async function resetAll() {
    confirm.value = null
    const raw = JSON.stringify({ config: config.value, page: pageIndex.value })
    const msg = await call('reset')
    if (msg.state) {
      undoStack.push(raw)
      undoCount.value = undoStack.length
      take(msg.state, true)
      settingsOpen.value = true
      selected.value = null
    } else {
      saveError.value = msg.error || 'Не удалось вернуть значения'
    }
  }

  function askReset() {
    confirm.value = { title: 'Сброс', text: 'Вернуть значения по умолчанию?', ok: 'Вернуть', run: resetAll }
  }

  function toggleMixer(app) {
    edit(() => {
      const audio = config.value.audio
      if (!audio.mixers) audio.mixers = []
      let entry = audio.mixers.find((item) => item.app === app)
      if (!entry) {
        const live = sessions.value.find((item) => item.app === app)
        entry = { app, name: live?.name || app, exe_path: live?.exe_path || '', hidden: false }
        audio.mixers.push(entry)
      }
      entry.hidden = !entry.hidden
    })
  }

  function closeConfirm() {
    confirm.value = null
  }

  function ensureEncoder(slot) {
    const page = currentPage()
    if (!page || !slot) return null
    if (!page.encoders) page.encoders = []
    let item = page.encoders.find((entry) => entry.index === slot)
    if (!item) {
      item = {
        index: slot,
        sensor_index: null,
        step_percent: 5,
        clockwise: 'volume_up',
        counter_clockwise: 'volume_down',
        press_action: 'mute_application',
      }
      page.encoders.push(item)
    }
    return item
  }

  function setEncoderStep(value) {
    const slot = selected.value?.index
    edit(() => {
      const item = ensureEncoder(slot)
      if (item) item.step_percent = Math.min(100, Math.max(1, Number(value) || 5))
    })
  }

  function setEncoderSensor(value) {
    const slot = selected.value?.index
    const next = value === '' || value == null ? null : Number(value)
    edit(() => {
      const page = currentPage()
      const item = ensureEncoder(slot)
      if (!page || !item) return
      if (next != null) {
        for (const encoder of page.encoders) {
          if (encoder.index !== slot && encoder.sensor_index === next) encoder.sensor_index = null
        }
      }
      item.sensor_index = next
    })
  }

  function setEncoderBinding(field, key) {
    const slot = selected.value?.index
    edit(() => {
      const item = ensureEncoder(slot)
      if (item) item[field] = bindingValue(key)
    })
  }

  function setEncoderPress(key) {
    const slot = selected.value?.index
    edit(() => {
      const item = ensureEncoder(slot)
      if (item) item.press_action = pressValue(key, item.press_action)
    })
  }

  function patchEncoderHotkey(mutate) {
    const slot = selected.value?.index
    edit(() => {
      const item = ensureEncoder(slot)
      if (item?.press_action?.hotkey) mutate(item.press_action.hotkey)
    })
  }

  function onKey(event) {
    if (event.defaultPrevented) return
    if (event.key === 'Escape') {
      if (menu.value) menu.value = null
      else if (rename.value) rename.value = null
      else if (confirm.value) confirm.value = null
      else if (settingsOpen.value) settingsOpen.value = false
      else selected.value = null
    }
    if (event.ctrlKey && event.key.toLowerCase() === 'z' && !event.shiftKey) {
      const tag = event.target?.tagName
      if (tag === 'INPUT' || tag === 'TEXTAREA') return
      event.preventDefault()
      undo()
    }
  }

  let poll = 0
  onMounted(async () => {
    window.addEventListener('keydown', onKey)
    window.addEventListener('contextmenu', (event) => event.preventDefault())
    await reload()
    poll = setInterval(async () => {
      const msg = await call('tick')
      if (msg.state) {
        takeFaces(msg.state)
        if (msg.state.sessions) sessions.value = msg.state.sessions
        if (msg.state.batteries) batteries.value = msg.state.batteries
      }
      if (!msg.state || dirty.value) return
      status.value = msg.state.status || ''
      configError.value = msg.state.config_error || ''
      if (msg.state.mixers && config.value?.audio) config.value.audio.mixers = msg.state.mixers
      if (msg.state.revision !== revision.value) await reload()
      else if (typeof msg.state.active_page === 'number') pageIndex.value = msg.state.active_page
    }, 1000)
  })

  onUnmounted(() => {
    window.removeEventListener('keydown', onKey)
    clearInterval(poll)
    clearTimeout(timer)
  })

  return {
    config, pageIndex, status, configError, saveError, settingsOpen, selected, confirm, dirty, faces,
    version, updateNote, updateUrl, updateFailed, checkingUpdate, checkUpdate, openUpdate,
    sessions, batteries, menu, rename, undoCount, theme, scene, inspectorOpen,
    keyAt, zoneAt, encoderAt,
    undo, toggleSettings, selectScene, addScene, selectPage, addPage, renameScene, openCell,
    openMenu, beginRename, commitRename, cancelRename, cancelMenu, askDeleteMenu,
    assignKey, clearKey, patchKey, patchZone, clearZone, zoneMode, mixerChoices, mixerValue, setZoneMode, setZoneMixer,
    takenBatteries, setZoneTap, pageAction, setPageAction,
    setTheme, toggleAutostart, setNumber,
    setColor, askReset, closeConfirm, toggleMixer, setEncoderStep, setEncoderSensor,
    setEncoderBinding, setEncoderPress, patchEncoderHotkey,
  }
}
