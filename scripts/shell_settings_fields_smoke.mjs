#!/usr/bin/env node
/**
 * P4.25：官方 ProjectSettingsDialog 页签 + 输入字段绑定。
 * Adaptation：设计分辨率 X=888；Common：字体大小 14。
 *
 *   node scripts/shell_settings_fields_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-p4-settings'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const c=document.querySelector('.shell-stage canvas');if(!s||!c)return JSON.stringify({shell:false});const click=(c,x,y)=>{c.dispatchEvent(new PointerEvent('pointerdown',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}));c.dispatchEvent(new PointerEvent('pointerup',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}))};const type=async(target,x,y,value)=>{const rr=target.getBoundingClientRect();target.dispatchEvent(new PointerEvent('pointerdown',{clientX:rr.left+x,clientY:rr.top+y,bubbles:true}));target.dispatchEvent(new PointerEvent('pointerup',{clientX:rr.left+x,clientY:rr.top+y,bubbles:true}));await new Promise(r=>setTimeout(r,250));const inp=document.querySelector('.stage-input');if(!inp)return false;inp.value=value;inp.dispatchEvent(new Event('input',{bubbles:true}));await new Promise(r=>setTimeout(r,180));return true};click(c,15,10);await new Promise(r=>setTimeout(r,900));const pop=document.querySelector('.shell-popup canvas');if(!pop)return JSON.stringify({popup:false});click(pop,25,78);await new Promise(r=>setTimeout(r,1200));const m=document.querySelector('.shell-settings canvas');if(!m)return JSON.stringify({settings:false});click(m,50,100);await new Promise(r=>setTimeout(r,1100));const tabA=s.settingsTab;const xOk=await type(m,292,99,'888');click(m,300,474);await new Promise(r=>setTimeout(r,1200));const statusA=s.status;click(m,50,56);await new Promise(r=>setTimeout(r,1100));const tabC=s.settingsTab;const cOk=await type(m,300,70,'14');click(m,300,474);await new Promise(r=>setTimeout(r,1200));const statusC=s.status;window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));await new Promise(r=>setTimeout(r,250));return JSON.stringify({tabA,xOk,statusA,tabC,cOk,statusC,closed:!s.settings})})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-settings-fields.png', '--wait', '8000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const ad = JSON.parse(readFileSync(`${project}/settings/Adaptation.json`, 'utf8'))
  const common = JSON.parse(readFileSync(`${project}/settings/Common.json`, 'utf8'))
  const ok =
    got.tabA === '4' &&
    got.xOk &&
    String(got.statusA).includes('Adaptation saved') &&
    ad.designResolutionX === 888 &&
    got.tabC === '1' &&
    got.cOk &&
    String(got.statusC).includes('Common settings saved') &&
    common.fontSize === 14 &&
    got.closed
  if (!ok) throw new Error(`项目设置字段不对：${JSON.stringify(got)} / ${ad.designResolutionX} / ${common.fontSize}`)
  console.log(JSON.stringify({ ok: true, tabA: got.tabA, x: ad.designResolutionX, tabC: got.tabC, fontSize: common.fontSize }))
} finally {
  rmSync(project, { recursive: true, force: true })
}