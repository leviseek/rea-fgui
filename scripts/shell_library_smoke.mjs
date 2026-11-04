#!/usr/bin/env node
/**
 * P4.10：官方 LibraryView 接进 Shell 左侧面板。
 * `?library=1` 打开官方 Builder/LibraryView.xml，并从 /api/resources 生成
 * 真实包/目录树；点根折叠，再点展开。
 *
 *   node scripts/shell_library_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const lib=document.querySelector('.shell-library canvas');if(!lib)return JSON.stringify({library:false});for(let i=0;i<50&&(!lib.__scene||!lib.__scene.some(s=>s.component==='Basic/EditableTreeItem.xml'));i++)await new Promise(x=>setTimeout(x,100));const titles=()=>(lib.__scene||[]).filter(s=>s.component==='Basic/EditableTreeItem.xml'&&s.name==='title').map(s=>s.y);const before=titles();const r=lib.getBoundingClientRect();const click=(x,y)=>lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+x,clientY:r.top+y,bubbles:true}));click(20,35);await new Promise(x=>setTimeout(x,800));const collapsed=titles();click(20,35);await new Promise(x=>setTimeout(x,800));const expanded=titles();return JSON.stringify({library:true,w:lib.width,h:lib.height,before:before.length,collapsed:collapsed.length,expanded:expanded.length})})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-library.png', '--canvas-data', '--wait', '7000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (!got.library || !(got.before > 4) || !(got.collapsed > 0) || !(got.collapsed < got.before) || got.expanded !== got.before) {
  throw new Error(`Library 面板/Tree 不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
