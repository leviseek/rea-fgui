#!/usr/bin/env node
/**
 * P4.7：官方 PreferencesDialog 窗口 + TextInput 焦点/输入。
 * 只验证运行时 UI，不改工程设置。
 *
 *   node scripts/shell_prefs_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;if(!s)return 'NO_SHELL';const main=document.querySelector('.shell-stage canvas');const click=(c,x,y)=>c.dispatchEvent(new PointerEvent('pointerdown',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}));click(main,65,10);await new Promise(x=>setTimeout(x,900));const pop=document.querySelector('.shell-popup canvas');if(!pop)return JSON.stringify({popup:false});for(let i=0;i<30&&!pop.dataset.rendered;i++)await new Promise(x=>setTimeout(x,100));const r=pop.getBoundingClientRect();pop.dispatchEvent(new WheelEvent('wheel',{deltaY:200,clientX:r.left+30,clientY:r.top+30,bubbles:true,cancelable:true}));await new Promise(x=>setTimeout(x,600));const p2=document.querySelector('.shell-popup canvas');if(!p2)return JSON.stringify({popup:true,popupGone:true});click(p2,25,30);await new Promise(x=>setTimeout(x,1200));const dlg=document.querySelector('.shell-prefs canvas');const info={popup:true,prefs:!!s.prefs,dialog:dlg?dlg.width:null};if(dlg){for(let i=0;i<30&&!dlg.dataset.rendered;i++)await new Promise(x=>setTimeout(x,100));click(dlg,300,155);await new Promise(x=>setTimeout(x,300));const inp=document.querySelector('.stage-input');info.input=!!inp;if(inp){inp.value='Hello';inp.dispatchEvent(new Event('input',{bubbles:true}));await new Promise(x=>setTimeout(x,600));info.map=window.__reaTextInputs?.();inp.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));await new Promise(x=>setTimeout(x,200));}window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));await new Promise(x=>setTimeout(x,300));info.closed=!s.prefs}return JSON.stringify(info)})()`

const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/shell-prefs.png', '--canvas-data', '--wait', '7000', '--eval', expr, '--url', url], {
  encoding: 'utf8',
  timeout: 180000,
})
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
const map = got.map ?? []
if (!got.prefs || got.dialog !== 587 || !got.input || !map.some((e) => e[1] === 'Hello') || !got.closed) {
  throw new Error(`Preferences/TextInput 不对：${JSON.stringify(got)}`)
}
console.log(JSON.stringify({ ok: true, ...got }))
