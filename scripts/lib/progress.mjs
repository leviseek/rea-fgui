/**
 * 长任务的进度文件（`<out>/progress.json`）：**原子写**（`.tmp` → rename），
 * 读的一侧永远不会看到半截 JSON；跑的人不用挂终端，随时 `capture_status.mjs` 看一眼。
 *
 * 单一真源：capture_batch.mjs 与 pick_components.mjs 都走这里，别各自再写一份。
 */
import { mkdirSync, writeFileSync, renameSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { basename, dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createHash } from 'node:crypto'

/** 仓库根：进度这类运行态一律落 `<repo>/.agent-cache/`，不污染产物目录 */
export const REPO_ROOT = resolve(fileURLToPath(new URL('../..', import.meta.url)))
export const PROGRESS_DIR = join(REPO_ROOT, '.agent-cache', 'capture-progress')

/**
 * 默认进度文件：`<repo>/.agent-cache/capture-progress/<kind>-<out目录名>-<短哈希>.json`
 * 名字由「产物目录」派生 ⇒ 同一个 outdir 反复跑会覆盖同一份（续跑/对比都看它），
 * 不同 outdir 天然分文件，不会互相盖。
 */
export function defaultProgressPath(kind, out) {
  const abs = resolve(out || '.')
  const hash = createHash('sha1').update(abs).digest('hex').slice(0, 8)
  const base = (basename(abs) || 'out').replace(/[^\w.-]+/g, '_')
  mkdirSync(PROGRESS_DIR, { recursive: true })
  return join(PROGRESS_DIR, `${kind}-${base}-${hash}.json`)
}

export function listProgress() {
  try {
    return readdirSync(PROGRESS_DIR)
      .filter((f) => f.endsWith('.json'))
      .map((f) => {
        const file = join(PROGRESS_DIR, f)
        const st = statSync(file)
        let state = null
        try {
          state = JSON.parse(readFileSync(file, 'utf8'))
        } catch {}
        return { file, mtime: st.mtimeMs, state }
      })
      .sort((a, b) => b.mtime - a.mtime)
  } catch {
    return []
  }
}

export function latestProgress() {
  return listProgress()[0] || null
}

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
    const body = JSON.stringify(state, null, 2)
    const tmp = `${file}.tmp`
    try {
      writeFileSync(tmp, body)
      renameSync(tmp, file)
    } catch {
      // Windows 上并发读/杀软会让 rename 抛 EPERM；进度文件只是诊断件，不能拖垮整批。
      // 2026-10-28 实测：轮询读进度时 rename 失败，291 集的抓图在 218/291 处整批崩掉。
      try {
        writeFileSync(file, body)
      } catch {}
    }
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
