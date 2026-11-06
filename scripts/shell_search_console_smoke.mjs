#!/usr/bin/env node
/**
 * SearchView / ConsoleView 验收：左栏切换、搜索资源、Console 记录命令。
 *
 *   node scripts/shell_search_console_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');if(!s||!lib)return JSON.stringify({shell:false});for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(r=>setTimeout(r,100));const tabs=[...document.querySelectorAll('.shell-left-tabs button')];const panes=[...document.querySelectorAll('.shell-left-pane')];const idxOf=(name)=>tabs.findIndex(b=>b.textContent.trim()===name);const sIdx=idxOf('Search');const cIdx=idxOf('Console');tabs[sIdx]?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(r=>setTimeout(r,700));const sc=panes[sIdx]?.querySelector('canvas');if(!sc)return JSON.stringify({search:false});const r=sc.getBoundingClientRect();const click=(x,y)=>{sc.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+x,clientY:r.top+y,bubbles:true}));sc.dispatchEvent(new PointerEvent('pointerup',{clientX:r.left+x,clientY:r.top+y,bubbles:true}))};click(100,20);await new Promise(r=>setTimeout(r,300));const inp=panes[sIdx].querySelector('.stage-input');if(inp){inp.value='Button';inp.dispatchEvent(new Event('input',{bubbles:true}))}await new Promise(r=>setTimeout(r,200));click(233,21);await new Promise(r=>setTimeout(r,1400));const searchTexts=(sc.__scene||[]).filter(x=>x.text).map(x=>x.text);const searchHit=searchTexts.some(t=>String(t).includes('Button.xml'));await s.dispatch('validate');await new Promise(r=>setTimeout(r,300));tabs[cIdx]?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(r=>setTimeout(r,800));const cc=panes[cIdx]?.querySelector('canvas');const consoleTexts=cc?((cc.__scene||[]).filter(x=>x.text).map(x=>x.text)):[];return JSON.stringify({searchHit,searchCount:searchTexts.length,console:consoleTexts.includes('validate'),consoleTexts:consoleTexts.slice(0,5)})})()`

const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-library canvas', '--out', 'C:/Temp/shell-search-console.png', '--wait', '9000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
const ok = got.searchHit && got.searchCount > 10 && got.console
if (!ok) throw new Error(`Search/Console 不对：${JSON.stringify(got)}`)
console.log(JSON.stringify({ ok: true, ...got }))