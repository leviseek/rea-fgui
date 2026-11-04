#!/usr/bin/env node
/**
 * P4.15：多页签文档。
 * 双击 Library 里的 Button.xml / Checkbox.xml，打开两个 tab；
 * 关闭 active（Checkbox）剩 Button；再关全部，.shell-doc 消失。
 *
 *   node scripts/shell_tabs_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const lib=document.querySelector('.shell-library canvas');if(!lib)return JSON.stringify({library:false});for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(x=>setTimeout(x,100));const rows=window.__reaLibraryRows||[];const r=lib.getBoundingClientRect();const open=async(name)=>{const idx=rows.findIndex(r=>r.resource&&r.resource.name===name);const y=28+idx*22;const click=()=>lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+70,clientY:r.top+y,bubbles:true}));click();await new Promise(x=>setTimeout(x,120));click();await new Promise(x=>setTimeout(x,800))};await open('Button.xml');await open('Checkbox.xml');const info={tabs:document.querySelectorAll('.shell-doc-tab').length,active:document.querySelector('.shell-doc-tab.active')?.textContent};document.querySelector('.shell-doc-tab.active .shell-doc-tab-close')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(x=>setTimeout(x,300));info.afterClose=document.querySelectorAll('.shell-doc-tab').length;info.active2=document.querySelector('.shell-doc-tab.active')?.textContent;document.querySelector('.shell-doc-close')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(x=>setTimeout(x,300));info.doc=!!window.__reaShell.doc;return JSON.stringify(info)})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-tabs.png', '--canvas-data', '--wait', '9000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (got.tabs !== 2 || got.afterClose !== 1 || got.doc !== false || !String(got.active).includes('Checkbox')) {
  throw new Error(`多页签不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
