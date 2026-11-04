#!/usr/bin/env node
/**
 * P4.23：官方 CreatePackageDialog / CreateComDialog → 真实新建包与组件。
 * 临时工程上：Toolbar 新建包 → P4Pack；Toolbar 新建组件 → Builder/P4Com.xml。
 *
 *   node scripts/shell_create_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, existsSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-p4-create'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const c=document.querySelector('.shell-stage canvas');if(!s||!c)return JSON.stringify({shell:false});const click=(c,x,y)=>{c.dispatchEvent(new PointerEvent('pointerdown',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}));c.dispatchEvent(new PointerEvent('pointerup',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}))};const type=async(target,x,y,value)=>{const rr=target.getBoundingClientRect();target.dispatchEvent(new PointerEvent('pointerdown',{clientX:rr.left+x,clientY:rr.top+y,bubbles:true}));target.dispatchEvent(new PointerEvent('pointerup',{clientX:rr.left+x,clientY:rr.top+y,bubbles:true}));await new Promise(r=>setTimeout(r,250));const inp=document.querySelector('.stage-input');if(!inp)return false;inp.value=value;inp.dispatchEvent(new Event('input',{bubbles:true}));await new Promise(r=>setTimeout(r,150));return true};
click(c,16,35);await new Promise(r=>setTimeout(r,1200));const pkgDlg=document.querySelector('.shell-create canvas');if(!pkgDlg)return JSON.stringify({packageDialog:false,last:s.lastCommand});const nameOk=await type(pkgDlg,170,44,'P4Pack');pkgDlg.dispatchEvent(new PointerEvent('pointerdown',{clientX:pkgDlg.getBoundingClientRect().left+100,clientY:pkgDlg.getBoundingClientRect().top+170,bubbles:true}));pkgDlg.dispatchEvent(new PointerEvent('pointerup',{clientX:pkgDlg.getBoundingClientRect().left+100,clientY:pkgDlg.getBoundingClientRect().top+170,bubbles:true}));await new Promise(r=>setTimeout(r,1200));const pkgCmd=s.lastCommand;
click(c,45,35);await new Promise(r=>setTimeout(r,1200));const comDlg=document.querySelector('.shell-create canvas');if(!comDlg)return JSON.stringify({componentDialog:false,last:s.lastCommand});const comOk=await type(comDlg,190,44,'P4Com');await new Promise(r=>setTimeout(r,250));comDlg.dispatchEvent(new PointerEvent('pointerdown',{clientX:comDlg.getBoundingClientRect().left+100,clientY:comDlg.getBoundingClientRect().top+170,bubbles:true}));comDlg.dispatchEvent(new PointerEvent('pointerup',{clientX:comDlg.getBoundingClientRect().left+100,clientY:comDlg.getBoundingClientRect().top+170,bubbles:true}));await new Promise(r=>setTimeout(r,1200));return JSON.stringify({nameOk,comOk,pkgCmd:JSON.parse(JSON.stringify(pkgCmd)),comCmd:JSON.parse(JSON.stringify(s.lastCommand))})})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-create.png', '--wait', '8000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const pkgFile = `${project}/assets/P4Pack/package.xml`
  const comFile = `${project}/assets/Builder/P4Com.xml`
  const pkgText = existsSync(pkgFile) ? readFileSync(pkgFile, 'utf8') : ''
  const comText = existsSync(comFile) ? readFileSync(comFile, 'utf8') : ''
  const builderPkg = readFileSync(`${project}/assets/Builder/package.xml`, 'utf8')
  const ok =
    got.pkgCmd?.name === 'createPackage' &&
    got.pkgCmd?.result?.name === 'P4Pack' &&
    pkgText.includes('P4Pack') &&
    got.comCmd?.name === 'createComponent' &&
    got.comCmd?.result?.name === 'P4Com.xml' &&
    comText.includes('<component size="100,100">') &&
    builderPkg.includes('name="P4Com.xml"')
  if (!ok) throw new Error(`新建包/组件不对：${JSON.stringify(got)} / ${pkgText.slice(0, 120)} / ${comText}`)
  console.log(JSON.stringify({ ok: true, package: 'P4Pack', component: 'Builder/P4Com.xml' }))
} finally {
  rmSync(project, { recursive: true, force: true })
}