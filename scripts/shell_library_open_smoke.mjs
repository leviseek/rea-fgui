#!/usr/bin/env node
/**
 * P4.14：Library 资源叶双击打开组件。
 * 在真实 Library 树里找到 Basic/Button.xml，双击（x=70 落在缩进后的标题），
 * 断言 .shell-doc 打开官方 Button.xml（85×25），Escape 关闭。
 *
 *   node scripts/shell_library_open_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const lib=document.querySelector('.shell-library canvas');if(!lib)return JSON.stringify({library:false});for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(x=>setTimeout(x,100));const rows=window.__reaLibraryRows||[];const idx=rows.findIndex(r=>r.resource&&r.resource.name==='Button.xml');if(idx<0)return JSON.stringify({row:false});const r=lib.getBoundingClientRect();const y=28+idx*22;const click=()=>lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+70,clientY:r.top+y,bubbles:true}));click();await new Promise(x=>setTimeout(x,150));click();await new Promise(x=>setTimeout(x,1000));const info={row:true,idx,doc:!!window.__reaShell.doc,head:document.querySelector('.shell-inspector-title')?.textContent||null,canvas:document.querySelector('.shell-doc-canvas canvas')?.width||null};window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));await new Promise(x=>setTimeout(x,200));window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));await new Promise(x=>setTimeout(x,250));info.closed=!window.__reaShell.doc;return JSON.stringify(info)})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-library-open.png', '--canvas-data', '--wait', '9000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (!got.row || !got.doc || got.canvas !== 85 || !got.closed) {
  throw new Error(`Library 双击打开不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
