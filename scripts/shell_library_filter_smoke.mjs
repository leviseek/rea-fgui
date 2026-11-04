#!/usr/bin/env node
/**
 * P4.21：Library 资源过滤。
 * Ctrl+F → Filter Library，输入 Button → Apply：779 行 → 59；
 * 再 Clear：恢复 779。
 *
 *   node scripts/shell_library_filter_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const lib=document.querySelector('.shell-library canvas');if(!lib)return JSON.stringify({library:false});for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(x=>setTimeout(x,100));const before=(window.__reaLibraryRows||[]).length;window.dispatchEvent(new KeyboardEvent('keydown',{key:'f',ctrlKey:true,bubbles:true}));await new Promise(x=>setTimeout(x,300));const input=document.querySelector('.shell-filter-input');if(!input)return JSON.stringify({filter:false,before});input.value='Button';input.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('.shell-filter .shell-json-save').dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(x=>setTimeout(x,1200));const filtered=(window.__reaLibraryRows||[]).length;window.dispatchEvent(new KeyboardEvent('keydown',{key:'f',ctrlKey:true,bubbles:true}));await new Promise(x=>setTimeout(x,300));document.querySelector('.shell-filter-actions button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(x=>setTimeout(x,1200));const cleared=(window.__reaLibraryRows||[]).length;return JSON.stringify({filter:true,before,filtered,cleared})})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/library-filter.png', '--canvas-data', '--wait', '9000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (got.before !== 779 || got.filtered !== 59 || got.cleared !== 779) {
  throw new Error(`Library 过滤不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
