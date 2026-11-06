#!/usr/bin/env node
/**
 * P4.9：File → Project Settings 官方窗口 + 真实 /api/undo 命令。
 * 使用临时工程副本，避免 undo 动到基线/正式工程。
 *
 *   node scripts/shell_settings_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-shell-undo'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;if(!s)return 'NO_SHELL';const u=await s.dispatch('menu.edit.undo');await s.dispatch('menu.file.projectSettings');await new Promise(x=>setTimeout(x,1400));const dlg=document.querySelector('.shell-settings canvas');const info={undo:u.result?.undone,settings:!!s.settings,dialog:dlg?dlg.width:null};window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));await new Promise(x=>setTimeout(x,250));info.closed=!s.settings;return JSON.stringify(info)})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/shell-settings.png', '--canvas-data', '--wait', '7000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  if (got.undo !== false || !got.settings || got.dialog !== 600 || !got.closed) {
    throw new Error(`ProjectSettings/Undo 不对：${JSON.stringify(got)}`)
  }
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}
