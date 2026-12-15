export const METRIC_GROUPS = [
  ['Процессор', [
    ['cpu_temp', 'Температура CPU'],
    ['cpu_load', 'Загрузка CPU'],
    ['cpu_freq', 'Частота CPU'],
    ['cpu_max_core', 'Макс. ядро CPU'],
    ['cpu_threads', 'Потоки CPU'],
    ['cpu_power', 'CPU, Вт'],
  ]],
  ['Память', [
    ['ram_percent', 'Память, %'],
    ['ram_used', 'Память, ГБ'],
    ['ram_total', 'Всего памяти, ГБ'],
    ['ram_power', 'Память, Вт'],
  ]],
  ['Видеокарта', [
    ['gpu_temp', 'Температура GPU'],
    ['gpu_load', 'Загрузка GPU'],
    ['gpu_vram', 'Видеопамять'],
    ['gpu_vram_percent', 'Видеопамять, %'],
    ['gpu_fan', 'Вентилятор GPU'],
    ['gpu_power', 'Видеокарта, Вт'],
  ]],
  ['Диск', [
    ['disk_used', 'Диск, %'],
    ['disk_activity', 'Активность диска, %'],
    ['disk_used_gb', 'Занято на диске, ГБ'],
  ]],
  ['Сеть', [
    ['net_down', 'Сеть вниз'],
    ['net_up', 'Сеть вверх'],
  ]],
  ['Система', [
    ['clock', 'Часы'],
    ['uptime', 'Аптайм'],
  ]],
  ['Устройства', [
    ['device_battery', 'Заряд устройства'],
  ]],
]

export const METRICS = METRIC_GROUPS.flatMap(([, items]) => items)

function flatIcon(body) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="#8e8e93">${body}</svg>`
  return `data:image/svg+xml,${encodeURIComponent(svg)}`
}

export const DEVICE_ICONS = [
  { value: '', label: 'Как у устройства' },
  { value: 'mouse', label: 'Мышь', icon: flatIcon('<path fill-rule="evenodd" d="M12 2.5c-3.1 0-5.4 2.9-5.4 6.6V16c0 3.1 2.2 5.5 5.4 5.5s5.4-2.4 5.4-5.5V9.1c0-3.7-2.3-6.6-5.4-6.6zm0 3.1c.6 0 1 .5 1 1.1V9h-2V6.7c0-.6.4-1.1 1-1.1z"/>') },
  { value: 'gamepad', label: 'Геймпад', icon: flatIcon('<path fill-rule="evenodd" d="M8 7.5h8a4.5 4.5 0 0 1 0 9H8a4.5 4.5 0 0 1 0-9zM6.2 11.1h1.5V9.6h1.6v1.5h1.5v1.6H9.3V14H7.7v-1.3H6.2v-1.6zm8.2-.8a1.15 1.15 0 1 0 .01 0zm2.6 2.5a1.15 1.15 0 1 0 .01 0z"/>') },
  { value: 'headphones', label: 'Наушники', icon: flatIcon('<path d="M5 12.2a7 7 0 0 1 14 0V13h-3v-.8a4 4 0 0 0-8 0V13H5v-.8zM4 14h4.2v7H6a2 2 0 0 1-2-2v-5zm11.8 0H20v5a2 2 0 0 1-2 2h-2.2v-7z"/>') },
  { value: 'keyboard', label: 'Клавиатура', icon: flatIcon('<path fill-rule="evenodd" d="M3 6h18a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2zm2 2.4h2.2v1.8H5V8.4zm3.5 0h2.2v1.8H8.5V8.4zm3.5 0h2.2v1.8H12V8.4zm3.5 0H18v1.8h-2.5V8.4zM5 12h2.2v1.8H5V12zm3.5 0h6.5v1.8H8.5V12zM16 12h2v1.8h-2V12z"/>') },
]

export const MEDIA = [
  ['play_pause', 'Воспроизведение / пауза'],
  ['next', 'Следующий трек'],
  ['previous', 'Предыдущий трек'],
  ['volume_up', 'Громкость +'],
  ['volume_down', 'Громкость -'],
  ['volume_mute', 'Вкл/Выкл звук'],
]

export const STYLES = [
  ['value', 'Число'],
  ['ring', 'Кольцо'],
  ['bar', 'Полоса'],
]

export const KEY_TYPES = [
  ['metric', 'Мониторинг'],
  ['launch', 'Открыть'],
  ['hotkey', 'Клавиша'],
  ['media', 'Медиа'],
]

export const NAV = [
  ['next_page', 'Следующая страница'],
  ['prev_page', 'Предыдущая страница'],
  ['next_scene', 'Следующая сцена'],
  ['prev_scene', 'Предыдущая сцена'],
]

export function labelOf(list, id) {
  return list.find((item) => item[0] === id)?.[1] || id || ''
}

export function pairs(list, extra = []) {
  return extra.concat(list.map(([value, label]) => ({ value, label })))
}

export function grouped(groups) {
  return groups.flatMap(([label, items]) => [{ heading: label }].concat(pairs(items)))
}

export function withNav(list) {
  return pairs(list).concat([{ heading: 'Навигация' }], pairs(NAV))
}

const mediaKeys = MEDIA.map(([id, label]) => [`media:${id}`, label])

export const TURN = [
  ['volume_up', 'Прибавить громкость'],
  ['volume_down', 'Убавить громкость'],
  ['volume', 'Громкость по направлению'],
  ['no_action', 'Не назначено'],
].concat(mediaKeys)

export const PRESS = [
  ['mute_application', 'Mute / выключить звук'],
  ['no_action', 'Не назначено'],
].concat(mediaKeys).concat([['hotkey', 'Горячая клавиша']])

export function bindingKey(value) {
  if (value && typeof value === 'object' && value.media) return `media:${value.media}`
  if (typeof value === 'string' && value) return value
  return 'volume'
}

export function bindingValue(key) {
  if (String(key).startsWith('media:')) return { media: String(key).slice(6) }
  return key || 'volume'
}

export function pressKey(value) {
  if (value && typeof value === 'object' && value.media) return `media:${value.media}`
  if (value && typeof value === 'object' && value.hotkey) return 'hotkey'
  if (typeof value === 'string' && value) return value
  return 'mute_application'
}

export function pressValue(key, previous) {
  if (key === 'hotkey') {
    if (previous && typeof previous === 'object' && previous.hotkey) return previous
    return { hotkey: { key: '', ctrl: false, rctrl: false, alt: false, ralt: false, shift: false, rshift: false, win: false, rwin: false } }
  }
  if (String(key).startsWith('media:')) return { media: String(key).slice(6) }
  return key || 'mute_application'
}

export const TILE = [
  ['none', 'Не назначено'],
].concat(MEDIA.map(([id, label]) => [`media:${id}`, label])).concat([
  ['hotkey', 'Горячая клавиша'],
  ['launch:taskmgr', 'Диспетчер задач'],
  ['launch', 'Открыть URL / программу'],
])

export function tileKey(value) {
  if (!value || value === 'no_action') return 'none'
  if (NAV.some(([id]) => id === value)) return value
  if (typeof value === 'object' && value.media) return `media:${value.media}`
  if (typeof value === 'object' && value.hotkey) return 'hotkey'
  if (typeof value === 'object' && value.launch) {
    const path = String(value.launch.path || '')
    if (path.toLowerCase() === 'taskmgr' || path.toLowerCase() === 'taskmgr.exe') return 'launch:taskmgr'
    return 'launch'
  }
  return 'none'
}

export function tileValue(key, previous) {
  if (!key || key === 'none') return 'no_action'
  if (NAV.some(([id]) => id === key)) return key
  if (String(key).startsWith('media:')) return { media: String(key).slice(6) }
  if (key === 'hotkey') {
    if (previous && typeof previous === 'object' && previous.hotkey) return previous
    return { hotkey: { key: '', ctrl: false, rctrl: false, alt: false, ralt: false, shift: false, rshift: false, win: false, rwin: false } }
  }
  if (key === 'launch:taskmgr') return { launch: { path: 'taskmgr' } }
  if (key === 'launch') {
    const path = previous && previous.launch ? previous.launch.path : ''
    if (path && path.toLowerCase() !== 'taskmgr' && path.toLowerCase() !== 'taskmgr.exe') return previous
    return { launch: { path: '' } }
  }
  return 'no_action'
}

export function blankPage(name) {
  return {
    name,
    keys: [],
    zones: [],
    encoders: [1, 2, 3, 4].map((index) => ({
      index,
      step_percent: 5,
      clockwise: 'volume_up',
      counter_clockwise: 'volume_down',
      press_action: 'mute_application',
    })),
    swipe_left: 'prev_page',
    swipe_right: 'next_page',
  }
}

export function blankKey(index, type) {
  if (type === 'metric') return { type, index, metric: 'cpu_temp', style: 'value' }
  if (type === 'launch') return { type, index, path: '' }
  if (type === 'hotkey') return { type, index, key: 'A', ctrl: false, rctrl: false, alt: false, ralt: false, shift: false, rshift: false, win: false, rwin: false }
  if (type === 'media') return { type, index, action: 'play_pause' }
  if (NAV.some(([id]) => id === type)) return { type, index }
  return { type: 'next_page', index }
}

export function rgbToHex(rgb) {
  if (!rgb || rgb.length < 3) return '#4a9eff'
  return '#' + [0, 1, 2].map((i) => Number(rgb[i]).toString(16).padStart(2, '0')).join('')
}

export function hexToRgb(hex) {
  const h = String(hex || '').replace('#', '')
  if (h.length < 6) return [74, 158, 255]
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16))
}

export function keyCaption(key) {
  if (!key) return ''
  if (key.type === 'metric') return labelOf(METRICS, key.metric)
  if (key.type === 'next_page' || key.type === 'prev_page' || key.type === 'next_scene' || key.type === 'prev_scene') return ''
  if (key.type === 'launch') return key.path || 'Открыть'
  if (key.type === 'hotkey') {
    const right = { RCtrl: 'Right Ctrl', RAlt: 'Right Alt', RShift: 'Right Shift', RWin: 'Right Win' }
    return right[key.key] || key.key || 'Клавиша'
  }
  if (key.type === 'media') return labelOf(MEDIA, key.action)
  return ''
}

export function zoneCaption(zone) {
  if (!zone) return ''
  if (zone.dynamic) return 'Свободное'
  if (zone.app) return zone.app
  if (zone.metric) return labelOf(METRICS, zone.metric)
  return zone.title || ''
}
