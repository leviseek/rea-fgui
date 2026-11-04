#!/usr/bin/env node
/**
 * P4.17：Library 资源单击选中 + 双击打开。
 * 单点 Basic/Button.xml 只选中不打开；双击才打开 85×25 文档。
 *
 *   node scripts/shell_library_select_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const lib=document.querySelector('.shell-library canvas');if(!lib)return JSON.stringify({library:false});for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(x=>setTimeout(x,100));const rows=window.__reaLibraryRows||[];const idx=rows.findIndex(r=>r.resource&&r.resource.name==='Button.xml');const r=lib.getBoundingClientRect();const y=28+idx*22;const click=()=>lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+70,clientY:r.top+y,bubbles:true}));click();await new Promise(x=>setTimeout(x,350));const info={idx,selected:window.__reaShell.selectedLibraryIndex,docAfterOne:!!window.__reaShell.doc};click();await new Promise(x=>setTimeout(x,150));click();await new Promise(x=>setTimeout(x,800));info.docAfterTwo=!!window.__reaShell.doc;info.canvas=document.querySelector('.shell-doc-canvas canvas')?.width||null;return JSON.stringify(info)})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-select.png', '--canvas-data', '--wait', '9000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (got.selected !== got.idx || got.docAfterOne !== false || got.docAfterTwo !== true || got.canvas !== 85) {
  throw new Error(`Library 选择/双击不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
