#!/usr/bin/env node
/**
 * P4.5：官方 MainView 壳的 Toolbar Publish → Rust /api/publish 真命令。
 * 用 C:/Temp/fgui-baseline2 副本，发布 Basic 后清理 `_rea-shell-publish`。
 *
 *   node scripts/shell_publish_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'C:/Temp/fgui-baseline2'
const outDir = `${project}/_rea-shell-publish`
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;if(!s)return 'NO_SHELL';const r=await s.dispatch('toolbar.publish');return JSON.stringify({last:s.lastCommand?.name,bytes:s.lastCommand?.result?.bytes,out:s.lastCommand?.result?.out})})()`

try {
  const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/shell-publish.png', '--canvas-data', '--wait', '7000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  if (got.last !== 'toolbar.publish' || got.bytes !== 52516) throw new Error(`publish 不对：${JSON.stringify(got)}`)
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(outDir, { recursive: true, force: true })
}
