#!/usr/bin/env node
/**
 * P4.12：Undo → Redo（用 /api/commands 的 report.inverse）。
 * 在临时工程副本上 set Button.title.text=RedoProbe，再 undo/redo；
 * 结束后文件必须回到编辑后的 RedoProbe。
 *
 *   node scripts/shell_redo_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-redo'
const file = `${project}/assets/Basic/Button/Button.xml`
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;if(!s)return 'NO_SHELL';const cmd={type:'set',package:'Basic',component:'Button.xml',element:'n4',attrs:{text:'RedoProbe'},remove:[]};const r=await fetch('/api/commands',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({project:'C:/Temp/rea-redo',commands:[cmd],dry_run:false})});const j=await r.json();const u=await s.dispatch('menu.edit.undo');const rd=await s.dispatch('menu.edit.redo');return JSON.stringify({applied:j.applied,undo:u.result?.undone,redo:rd.result?.applied})})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/shell-redo.png', '--canvas-data', '--wait', '7000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const text = readFileSync(file, 'utf8')
  if (got.applied !== 1 || got.undo !== true || got.redo !== 1 || !text.includes('text="RedoProbe"')) {
    throw new Error(`Redo 不对：${JSON.stringify(got)} / ${text.includes('text="RedoProbe"')}`)
  }
  console.log(JSON.stringify({ ok: true, ...got, redoneText: true }))
} finally {
  rmSync(project, { recursive: true, force: true })
}
