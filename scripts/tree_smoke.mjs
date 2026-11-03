#!/usr/bin/env node
/**
 * P4.8：GTree 运行时展开/折叠。
 * 用官方 Builder/LibraryView.xml 的 treeView 列表，注入 4 个 0/1/1/2 层节点，
 * 点根节点：4 行 → 1 行；再点：恢复 4 行。
 *
 *   node scripts/tree_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?runtime=1&scale=1&project=${encodeURIComponent(project)}&package=Builder&component=LibraryView.xml`
const expr = `(async()=>{const set=window.__reaSetListItems;if(!set)return JSON.stringify({error:'NO_SET'});set('treeView',[{title:'Root',level:'0'},{title:'ChildA',level:'1'},{title:'ChildB',level:'1'},{title:'Grand',level:'2'}]);await new Promise(x=>setTimeout(x,1200));const c=document.querySelector('.canvas-box canvas');const r=c.getBoundingClientRect();const click=(x,y)=>c.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+x,clientY:r.top+y,bubbles:true}));const titles=()=>((window.__reaScene||[]).filter(s=>s.component==='Basic/EditableTreeItem.xml'&&s.name==='title').map(s=>s.y));const before=titles();click(20,35);await new Promise(x=>setTimeout(x,800));const collapsed=titles();click(20,35);await new Promise(x=>setTimeout(x,800));const expanded=titles();return JSON.stringify({before,collapsed,expanded})})()`

const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/tree.png', '--canvas-data', '--wait', '6000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (got.before?.length !== 4 || got.collapsed?.length !== 1 || got.expanded?.length !== 4) {
  throw new Error(`Tree 展开/折叠不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
