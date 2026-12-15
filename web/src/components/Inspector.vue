<script setup>
import { computed } from 'vue'
import { DEVICE_ICONS, KEY_TYPES, MEDIA, METRIC_GROUPS, PRESS, STYLES, TURN, bindingKey, grouped, hexToRgb, pairs, pressKey, rgbToHex, withNav } from '../catalog.js'
import { useSession } from '../session.js'
import FormRow from './FormRow.vue'
import HotkeyField from './HotkeyField.vue'
import SelectMenu from './SelectMenu.vue'
import TileActionFields from './TileActionFields.vue'

const {
  config, selected, keyAt, zoneAt, encoderAt, batteries,
  assignKey, patchKey, clearKey, patchZone, clearZone,
  zoneMode, mixerChoices, mixerValue, setZoneMode, setZoneMixer,
  takenBatteries, setZoneTap, pageAction, setPageAction,
  setEncoderStep, setEncoderSensor, setEncoderBinding, setEncoderPress, patchEncoderHotkey,
} = useSession()

const kinds = { mouse: 'Мышь / донгл', controller: 'Геймпад', bluetooth: 'Bluetooth' }

function batteryOptions(current, kind, index) {
  const taken = new Set(takenBatteries(kind, index))
  const options = [{ value: '', label: 'Не выбрано' }, { value: 'dynamic', label: 'Динамический захват' }]
  const list = batteries.value || []
  for (const device of list) {
    if (device.id !== current && taken.has(device.id)) continue
    const name = kinds[device.kind] || ''
    const pct = device.percent == null ? '' : ` · ${device.percent}%`
    const charge = device.charging ? ' · зарядка' : ''
    options.push({ value: device.id, label: `${name} · ${device.name}${pct}${charge}` })
  }
  if (current && !options.some((item) => item.value === current)) {
    options.push({ value: current, label: current })
  }
  return options
}

const sources = [{ value: 'mixer', label: 'Микшер' }, { value: 'metric', label: 'Мониторинг' }]
const keyTypes = withNav(KEY_TYPES)
const media = pairs(MEDIA)
const metrics = grouped(METRIC_GROUPS)
const styles = pairs(STYLES)
const deviceIcons = DEVICE_ICONS
const turns = pairs(TURN)
const presses = pairs(PRESS)
const sensors = [
  { value: '', label: 'Без привязки' },
  { value: '1', label: 'Сенсор 1' },
  { value: '2', label: 'Сенсор 2' },
  { value: '3', label: 'Сенсор 3' },
  { value: '4', label: 'Сенсор 4' },
]

const encoder = computed(() => encoderAt(selected.value?.index))

function paint(item, field, hex) {
  if (!item.colors) item.colors = {}
  item.colors[field] = hexToRgb(hex)
}

function clearPaint(item, field) {
  if (item.colors) item.colors[field] = null
}
</script>

<template>
  <aside class="inspector">
    <template v-if="selected.kind === 'key'">
      <h1>Клавиша {{ selected.index }}</h1>
      <div class="card">
      <FormRow label="Действие">
        <SelectMenu :model-value="keyAt(selected.index)?.type || ''" :options="keyTypes" placeholder="Не назначено" @update:model-value="assignKey" />
      </FormRow>
      <template v-if="keyAt(selected.index)?.type === 'metric'">
        <FormRow label="Мониторинг">
          <SelectMenu :model-value="keyAt(selected.index).metric" :options="metrics" @update:model-value="(value) => patchKey((key) => { key.metric = value; if (value !== 'device_battery') { key.battery_device = null; key.dynamic = false; key.battery_icon = null } })" />
        </FormRow>
        <FormRow v-if="keyAt(selected.index).metric === 'device_battery'" label="Устройство">
          <SelectMenu :model-value="keyAt(selected.index).dynamic ? 'dynamic' : (keyAt(selected.index).battery_device || '')" :options="batteryOptions(keyAt(selected.index).battery_device, 'key', selected.index)" placeholder="Выберите устройство" @update:model-value="(value) => patchKey((key) => { if (value === 'dynamic') { key.dynamic = true; key.battery_device = null } else { key.dynamic = false; key.battery_device = value || null } })" />
        </FormRow>
        <FormRow v-if="keyAt(selected.index).metric === 'device_battery'" label="Иконка">
          <SelectMenu :model-value="keyAt(selected.index).battery_icon || ''" :options="deviceIcons" @update:model-value="(value) => patchKey((key) => key.battery_icon = value || null)" />
        </FormRow>
        <p v-if="keyAt(selected.index).metric === 'device_battery' && !batteries.length" class="note">Нет подключённых устройств с зарядом.</p>
        <TileActionFields label="Нажатие" :model-value="keyAt(selected.index).on_press || 'no_action'" @update:model-value="(value) => patchKey((key) => key.on_press = value)" />
      </template>
      <FormRow v-if="keyAt(selected.index)?.type === 'launch'" label="Путь">
        <input type="text" :value="keyAt(selected.index).path" @input="patchKey((key) => key.path = $event.target.value)" />
      </FormRow>
      <HotkeyField
        v-if="keyAt(selected.index)?.type === 'hotkey'"
        :model-value="keyAt(selected.index)"
        @update:model-value="(chord) => patchKey((key) => Object.assign(key, chord))"
      />
      <FormRow v-if="keyAt(selected.index)?.type === 'media'" label="Команда">
        <SelectMenu :model-value="keyAt(selected.index).action" :options="media" @update:model-value="(value) => patchKey((key) => key.action = value)" />
      </FormRow>
      </div>
      <template v-if="keyAt(selected.index)">
        <div class="section">Оформление</div>
        <div class="card">
          <FormRow v-if="keyAt(selected.index).type === 'metric' && keyAt(selected.index).metric !== 'device_battery'" label="Стиль">
            <SelectMenu :model-value="keyAt(selected.index).style || 'value'" :options="styles" @update:model-value="(value) => patchKey((key) => key.style = value)" />
          </FormRow>
          <FormRow label="Фон">
            <span class="color-line">
              <input type="color" :value="rgbToHex(keyAt(selected.index).colors?.bg || config.device.bg_color || [0, 0, 0])" @input="patchKey((key) => paint(key, 'bg', $event.target.value))" />
              <button v-if="keyAt(selected.index).colors?.bg" @click="patchKey((key) => clearPaint(key, 'bg'))">Общий</button>
            </span>
          </FormRow>
          <FormRow label="Цвет шрифта">
            <span class="color-line">
              <input type="color" :value="rgbToHex(keyAt(selected.index).colors?.digit || config.device.digit_color)" @input="patchKey((key) => paint(key, 'digit', $event.target.value))" />
              <button v-if="keyAt(selected.index).colors?.digit" @click="patchKey((key) => clearPaint(key, 'digit'))">Общий</button>
            </span>
          </FormRow>
        </div>
      </template>
      <div v-if="keyAt(selected.index)" class="card">
        <button class="danger" @click="clearKey">Убрать</button>
      </div>
    </template>

    <template v-else-if="selected.kind === 'zone'">
      <h1>Зона {{ selected.index }}</h1>
      <div class="card">
      <FormRow label="Подпись">
        <input type="text" :value="zoneAt(selected.index)?.title || ''" @input="patchZone((zone) => zone.title = $event.target.value)" />
      </FormRow>
      <FormRow label="Содержимое">
        <SelectMenu :model-value="zoneMode(selected.index)" :options="sources" @update:model-value="setZoneMode" />
      </FormRow>
      <FormRow v-if="zoneMode(selected.index) === 'mixer'" label="Микшер">
        <SelectMenu :model-value="mixerValue(selected.index)" :options="mixerChoices(selected.index)" placeholder="Не назначено" @update:model-value="setZoneMixer" />
      </FormRow>
      <template v-else>
        <FormRow label="Мониторинг">
          <SelectMenu :model-value="zoneAt(selected.index)?.metric || 'cpu_temp'" :options="metrics" @update:model-value="(value) => patchZone((zone) => { zone.metric = value; zone.app = null; zone.app_path = null; zone.dynamic = false; if (value !== 'device_battery') { zone.battery_device = null; zone.battery_icon = null } })" />
        </FormRow>
        <FormRow v-if="zoneAt(selected.index)?.metric === 'device_battery'" label="Устройство">
          <SelectMenu :model-value="zoneAt(selected.index).dynamic ? 'dynamic' : (zoneAt(selected.index).battery_device || '')" :options="batteryOptions(zoneAt(selected.index).battery_device, 'zone', selected.index)" placeholder="Выберите устройство" @update:model-value="(value) => patchZone((zone) => { if (value === 'dynamic') { zone.dynamic = true; zone.battery_device = null } else { zone.dynamic = false; zone.battery_device = value || null } })" />
        </FormRow>
        <FormRow v-if="zoneAt(selected.index)?.metric === 'device_battery'" label="Иконка">
          <SelectMenu :model-value="zoneAt(selected.index).battery_icon || ''" :options="deviceIcons" @update:model-value="(value) => patchZone((zone) => zone.battery_icon = value || null)" />
        </FormRow>
        <p v-if="zoneAt(selected.index)?.metric === 'device_battery' && !batteries.length" class="note">Нет подключённых устройств с зарядом.</p>
      </template>
      <TileActionFields label="Нажатие" :model-value="zoneAt(selected.index)?.tap_action || 'no_action'" @update:model-value="setZoneTap" />
      </div>
      <div class="section">Оформление</div>
      <div class="card">
        <FormRow v-if="zoneMode(selected.index) === 'metric' && zoneAt(selected.index)?.metric !== 'device_battery'" label="Стиль">
          <SelectMenu :model-value="zoneAt(selected.index)?.style || 'value'" :options="styles" @update:model-value="(value) => patchZone((zone) => zone.style = value)" />
        </FormRow>
        <FormRow label="Фон">
          <span class="color-line">
            <input type="color" :value="rgbToHex(zoneAt(selected.index)?.colors?.bg || config.device.bg_color || [0, 0, 0])" @input="patchZone((zone) => paint(zone, 'bg', $event.target.value))" />
            <button v-if="zoneAt(selected.index)?.colors?.bg" @click="patchZone((zone) => clearPaint(zone, 'bg'))">Общий</button>
          </span>
        </FormRow>
        <FormRow label="Цвет шрифта">
          <span class="color-line">
            <input type="color" :value="rgbToHex(zoneAt(selected.index)?.colors?.digit || config.device.digit_color)" @input="patchZone((zone) => paint(zone, 'digit', $event.target.value))" />
            <button v-if="zoneAt(selected.index)?.colors?.digit" @click="patchZone((zone) => clearPaint(zone, 'digit'))">Общий</button>
          </span>
        </FormRow>
      </div>
      <div v-if="zoneAt(selected.index)" class="card">
        <button class="danger" @click="clearZone">Убрать</button>
      </div>
    </template>

    <template v-else-if="selected.kind === 'swipe'">
      <h1>Свайп</h1>
      <div class="card">
        <TileActionFields label="Влево" :model-value="pageAction('swipe_left', 'prev_page')" @update:model-value="(value) => setPageAction('swipe_left', value)" />
        <TileActionFields label="Вправо" :model-value="pageAction('swipe_right', 'next_page')" @update:model-value="(value) => setPageAction('swipe_right', value)" />
      </div>
    </template>

    <template v-else>
      <h1>Крутилка {{ selected.index }}</h1>
      <div class="card">
      <FormRow label="Сенсор">
        <SelectMenu :model-value="encoder?.sensor_index == null ? '' : String(encoder.sensor_index)" :options="sensors" @update:model-value="setEncoderSensor" />
      </FormRow>
      <FormRow label="Шаг, %">
        <input type="number" min="1" max="100" :value="encoder?.step_percent || 5" @change="setEncoderStep($event.target.value)" />
      </FormRow>
      <FormRow label="Вправо">
        <SelectMenu :model-value="bindingKey(encoder?.clockwise)" :options="turns" @update:model-value="(value) => setEncoderBinding('clockwise', value)" />
      </FormRow>
      <FormRow label="Влево">
        <SelectMenu :model-value="bindingKey(encoder?.counter_clockwise)" :options="turns" @update:model-value="(value) => setEncoderBinding('counter_clockwise', value)" />
      </FormRow>
      <FormRow label="Нажатие">
        <SelectMenu :model-value="pressKey(encoder?.press_action)" :options="presses" @update:model-value="setEncoderPress" />
      </FormRow>
      </div>
      <div v-if="encoder?.press_action?.hotkey" class="card">
        <HotkeyField
          :model-value="encoder.press_action.hotkey"
          @update:model-value="(chord) => patchEncoderHotkey((hotkey) => Object.assign(hotkey, chord))"
        />
      </div>
    </template>
  </aside>
</template>
