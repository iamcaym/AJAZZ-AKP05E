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
    else resolve(previewReply(id, op, extra))
  })
}

function previewReply(id, op, extra) {
  if (!preview) preview = structuredClone(previewState)
  if (op === 'save' && extra.config) {
    preview.config = extra.config
    preview.active_page = extra.active_page || 0
    preview.revision += 1
  }
  if (op === 'reset') preview = structuredClone(previewState)
  if (op === 'state' || op === 'save' || op === 'reset' || op === 'tick') {
    const state = structuredClone(preview)
    state.sessions = preview.sessions || []
    state.batteries = preview.batteries || []
    state.mixers = preview.config?.audio?.mixers || []
    return { id, ok: true, state }
  }
  return { id, ok: false, error: 'окно без моста' }
}
