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
const expr = `(async()=>{const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');if(!s||!lib)return JSON.stringify({library:false});const sleep=(ms)=>new Promise(x=>setTimeout(x,ms));const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=fn();if(v)return v;await sleep(150)}return null};for(let i=0;i<150&&(!window.__reaLibraryRows||!lib.__scene);i++)await sleep(100);const rows=window.__reaLibraryRows||[];const r=lib.getBoundingClientRect();const open=async(name)=>{const idx=rows.findIndex(r=>r.resource&&r.resource.name===name);if(idx<0)return false;const off=Math.max(0,idx*22-200);lib.scrollListTo?.('treeView',off);await sleep(350);const cur=Number((lib.__listScroll?.()||[]).find(x=>String(x[0]).endsWith(':treeView'))?.[1]||0);const y=28+idx*22-cur;const click=()=>lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+70,clientY:r.top+y,bubbles:true}));click();await sleep(120);click();return until(()=>s.doc&&s.doc.component===name,20000)};await open('Button.xml');await open('Checkbox.xml');const frame=await until(()=>{const f=document.querySelector('.shell-doc-frame canvas');return f&&(f.__scene||[]).length>50?f:null});const tabTexts=()=>((frame?.__scene||[]).filter(x=>x.component&&x.component.includes('FileTabButton')&&x.name==='title').map(x=>x.text));await until(()=>tabTexts().length===2,20000);const info={tabs:tabTexts().length,list:tabTexts()};document.querySelector('.shell-inspector-title .shell-doc-close')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await sleep(500);info.afterClose=tabTexts().length;info.active2=tabTexts();document.querySelector('.shell-inspector-title .shell-doc-close')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await sleep(500);info.doc=!!s.doc;return JSON.stringify(info)})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-tabs.png', '--canvas-data', '--wait', '9000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (got.tabs !== 2 || got.afterClose !== 1 || got.doc !== false || !(got.list || []).some((t) => String(t).includes('Checkbox')) || (got.active2 || []).some((t) => String(t).includes('Checkbox'))) {
  throw new Error(`多页签不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
