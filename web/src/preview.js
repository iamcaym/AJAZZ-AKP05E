const encoders = [1, 2, 3, 4].map((index) => ({
  index,
  step_percent: 5,
  clockwise: 'volume_up',
  counter_clockwise: 'volume_down',
  press_action: 'mute_application',
}))

function key(index, metric, style) {
  return { type: 'metric', index, metric, style }
}

export const previewState = {
  active_page: 0,
  status: 'превью в браузере',
  version: '0.1.0',
  config_error: null,
  revision: 1,
  sessions: [
    { app: 'chrome.exe', name: 'Chrome', exe_path: '' },
  ],
  batteries: [
    { id: 'lamzu-maya', name: 'Lamzu Maya', kind: 'mouse', percent: 70, charging: false },
  ],
  config: {
    version: 1,
    device: {
      brightness: 80,
      vid: 768,
      pid: 12292,
      digit_color: [74, 158, 255],
      bg_color: [0, 0, 0],
      bar_color: [74, 158, 255],
      body_color: [20, 22, 28],
      upload_gap_ms: 120,
      refresh_hz: 30,
    },
    monitor: { interval_ms: 1000, gpu_index: 0, gradients: [] },
    audio: {
      step_percent: 5,
      mixers: [
        { app: 'chrome.exe', name: 'Chrome', exe_path: '', hidden: false },
        { app: 'spotify.exe', name: 'Spotify', exe_path: '', hidden: true },
        { app: 'discord.exe', name: 'Discord', exe_path: '', hidden: false },
      ],
    },
    app: { autostart: false, theme: 'dark' },
    active_scene: 0,
    scenes: [
      {
        name: 'Основная',
        pages: [
          {
            name: '1',
            keys: [
              key(1, 'cpu_temp', 'ring'),
              key(2, 'cpu_load', 'bar'),
              key(3, 'ram_percent', 'bar'),
              key(4, 'gpu_temp', 'ring'),
              key(5, 'gpu_load', 'bar'),
              { type: 'launch', index: 6, path: 'taskmgr' },
              { type: 'hotkey', index: 7, key: 'M', ctrl: false, alt: true, shift: false, win: false },
              { type: 'media', index: 8, action: 'play_pause' },
              key(9, 'uptime', 'value'),
              { type: 'next_page', index: 10 },
            ],
            zones: [
              { index: 1, title: 'Chrome', style: 'bar', app: 'chrome.exe', dynamic: false },
              { index: 2, title: 'VOL 2', style: 'value', dynamic: true },
              { index: 3, title: 'GPU', metric: 'gpu_load', style: 'ring' },
            ],
            encoders,
            swipe_left: 'prev_page',
            swipe_right: 'next_page',
          },
          {
            name: '2',
            keys: [],
            zones: [],
            encoders,
            swipe_left: 'prev_page',
            swipe_right: 'next_page',
          },
        ],
      },
      {
        name: 'Игры',
        pages: [
          {
            name: '1',
            keys: [],
            zones: [],
            encoders,
            swipe_left: 'prev_page',
            swipe_right: 'next_page',
          },
        ],
      },
    ],
  },
}
