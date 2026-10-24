/**
 * 长任务的进度文件（`<out>/progress.json`）：**原子写**（`.tmp` → rename），
 * 读的一侧永远不会看到半截 JSON；跑的人不用挂终端，随时 `capture_status.mjs` 看一眼。
 *
 * 单一真源：capture_batch.mjs 与 pick_components.mjs 都走这里，别各自再写一份。
 */
import { mkdirSync, writeFileSync, renameSync } from 'node:fs'
import { dirname } from 'node:path'

export function createProgress({ file, script, out = '', total = 0 }) {
  const startedAt = Date.now()
  const state = {
    script,
    out,
    progress: file,
    phase: 'start',
    note: '',
    startedAt: new Date(startedAt).toISOString(),
    updatedAt: new Date(startedAt).toISOString(),
    total,
    done: 0,
    ok: 0,
    failed: 0,
    skipped: 0,
    percent: 0,
    ratePerSec: 0,
    elapsedMs: 0,
    etaMs: null,
    inflight: [],
    last: null,
    failures: [],
  }

  function recompute() {
    state.done = state.ok + state.failed + state.skipped
    state.percent = state.total ? Number(((state.done / state.total) * 100).toFixed(1)) : 0
    state.elapsedMs = Date.now() - startedAt
    state.ratePerSec = Number((state.done / Math.max(0.001, state.elapsedMs / 1000)).toFixed(2))
    if (!state.total || state.done >= state.total) state.etaMs = state.done ? 0 : null
    else state.etaMs = Math.round(((state.total - state.done) / Math.max(0.001, state.ratePerSec)) * 1000)
    state.updatedAt = new Date().toISOString()
  }

  function write() {
    mkdirSync(dirname(file), { recursive: true })
    const tmp = `${file}.tmp`
    writeFileSync(tmp, JSON.stringify(state, null, 2))
    renameSync(tmp, file)
  }

  return {
    state,
    /** 传绝对数（ok/failed/skipped 都是累计值），其余字段按需覆盖 */
    update(patch = {}) {
      Object.assign(state, patch)
      recompute()
      write()
      return state
    },
    fail(key, error) {
      state.failures.push({ key, error: String(error) })
    },
    write() {
      recompute()
      write()
      return state
    },
  }
}
