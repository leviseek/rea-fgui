#!/usr/bin/env node
/**
 * P4.16：Toolbar Reload / Save 真实语义，以及 Undo/Redo 快捷键。
 * - Reload：重新拉 MainView 并清空文档页签
 * - Save：当前查看器没有未落盘缓冲，走 /api/validate 校验（命令写入 XML 即时落盘）
 *
 *   node scripts/shell_commands_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;if(!s)return 'NO_SHELL';const main=document.querySelector('.shell-stage canvas');const r=await s.dispatch('toolbar.reload');await new Promise(x=>setTimeout(x,800));const v=await s.dispatch('toolbar.save');return JSON.stringify({reload:r.result,save:v.result,w:main.width,h:main.height})})()`

const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/shell-commands.png', '--canvas-data', '--wait', '7000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (!got.reload?.reloaded || !got.save?.saved || got.save?.errors !== 0 || got.w !== 1200 || got.h !== 800) {
  throw new Error(`Reload/Save 不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
