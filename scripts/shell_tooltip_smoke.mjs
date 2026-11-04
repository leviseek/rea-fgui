#!/usr/bin/env node
/**
 * P4.22：官方 UI tooltips 悬停提示。
 * 悬停 Toolbar 保存按钮 450ms 后显示「保存(Ctrl+S)」；移开后隐藏。
 *
 *   node scripts/shell_tooltip_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const c=document.querySelector('.shell-stage canvas');if(!s||!c)return JSON.stringify({shell:false});for(let i=0;i<80&&!s.ready;i++)await new Promise(r=>setTimeout(r,100));const r=c.getBoundingClientRect();const move=(x,y)=>c.dispatchEvent(new PointerEvent('pointermove',{clientX:r.left+x,clientY:r.top+y,bubbles:true}));move(316,35);await new Promise(r=>setTimeout(r,900));const text=s.tooltip;const tip=document.querySelector('.shell-tooltip');const shown=!!tip;const width=tip?tip.offsetWidth:0;move(600,420);await new Promise(r=>setTimeout(r,300));const after=s.tooltip;return JSON.stringify({text,shown,width,after})})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-tooltip.png', '--wait', '8000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (got.text !== '保存(Ctrl+S)' || !got.shown || got.width < 40 || got.after !== null) {
  throw new Error(`Tooltip 不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))