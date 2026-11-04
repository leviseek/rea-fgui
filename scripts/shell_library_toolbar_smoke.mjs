#!/usr/bin/env node
/**
 * P4.18：LibraryView 顶部按钮。
 * btnCollapseAll → 779 行折叠到 2（Basic/Builder 包根）；
 * btnRefresh → 重新拉取资源树（rows 仍 779）。
 *
 *   node scripts/shell_library_toolbar_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const lib=document.querySelector('.shell-library canvas');if(!lib)return JSON.stringify({library:false});for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(x=>setTimeout(x,100));const titles=()=>(lib.__scene||[]).filter(s=>s.component==='Basic/EditableTreeItem.xml'&&s.name==='title').map(s=>s.y);const r=lib.getBoundingClientRect();const click=(x,y)=>lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+x,clientY:r.top+y,bubbles:true}));const before=titles().length;click(269,12);await new Promise(x=>setTimeout(x,800));const collapsed=titles().length;click(173,12);await new Promise(x=>setTimeout(x,1500));return JSON.stringify({before,collapsed,rows:(window.__reaLibraryRows||[]).length})})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/library-toolbar.png', '--canvas-data', '--wait', '9000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (got.before !== 779 || got.collapsed !== 2 || got.rows !== 779) {
  throw new Error(`Library 工具栏不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
