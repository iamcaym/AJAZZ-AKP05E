import { previewState } from './preview.js'

let seq = 0
const pending = new Map()
let preview = null

window.__akpApply = (msg) => {
  const wait = pending.get(msg.id)
  if (!wait) return
  pending.delete(msg.id)
  wait(msg)
}

export function call(op, extra = {}) {
  const id = ++seq
  const body = JSON.stringify({ id, op, ...extra })
  return new Promise((resolve) => {
    pending.set(id, resolve)
    if (window.ipc) window.ipc.postMessage(body)
    else previewReply(id, op, extra).then(resolve)
  })
}

async function previewReply(id, op, extra) {
  if (!preview) preview = structuredClone(previewState)
  if (op === 'save' && extra.config) {
    preview.config = extra.config
    preview.active_page = extra.active_page || 0
    preview.revision += 1
  }
  if (op === 'reset') preview = structuredClone(previewState)
  if (op === 'update') return previewUpdate(id)
  if (op === 'open') {
    if (allowedRelease(extra.url)) window.open(extra.url, '_blank', 'noopener')
    else return { id, ok: false, error: 'нельзя открыть эту ссылку' }
    return { id, ok: true }
  }
  if (op === 'state' || op === 'save' || op === 'reset' || op === 'tick') {
    const state = structuredClone(preview)
    state.sessions = preview.sessions || []
    state.batteries = preview.batteries || []
    state.mixers = preview.config?.audio?.mixers || []
    return { id, ok: true, state }
  }
  return { id, ok: false, error: 'окно без моста' }
}

async function previewUpdate(id) {
  try {
    const response = await fetch('https://api.github.com/repos/iamcaym/AJAZZ-AKP05E/releases/latest', {
      headers: { Accept: 'application/vnd.github+json' },
    })
    if (response.status === 403 || response.status === 429) {
      return { id, ok: false, error: 'GitHub ограничил запросы, попробуйте позже' }
    }
    if (!response.ok) return { id, ok: false, error: 'не удалось проверить обновления' }
    const release = await response.json()
    const current = preview.version || '0.1.0'
    const latest = String(release.tag_name || '').replace(/^v/, '')
    const newer = isNewer(latest, current)
    const asset = (release.assets || []).find((item) => item.name === 'akp-deck.exe')
    const file = asset?.browser_download_url
    const url = newer && allowedRelease(file) ? file : release.html_url
    return { id, ok: true, update: { current, latest, newer, url } }
  } catch {
    return { id, ok: false, error: 'не удалось проверить обновления' }
  }
}

function isNewer(latest, current) {
  const next = versionParts(latest)
  const now = versionParts(current)
  if (!next || !now) return false
  for (let index = 0; index < 3; index += 1) {
    if (next[index] !== now[index]) return next[index] > now[index]
  }
  return false
}

function versionParts(value) {
  const parts = String(value || '').replace(/^v/, '').split('.')
  if (parts.length !== 3) return null
  const nums = parts.map((part) => Number(part))
  if (nums.some((part) => !Number.isInteger(part) || part < 0)) return null
  return nums
}

function allowedRelease(url) {
  if (typeof url !== 'string' || /[\s\\?#]|\.\./.test(url)) return false
  const tag = 'https://github.com/iamcaym/AJAZZ-AKP05E/releases/tag/'
  const file = 'https://github.com/iamcaym/AJAZZ-AKP05E/releases/download/'
  return (url.startsWith(tag) && url.length > tag.length)
    || (url.startsWith(file) && url.endsWith('/akp-deck.exe'))
}
