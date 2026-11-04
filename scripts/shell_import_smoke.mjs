#!/usr/bin/env node
/**
 * P4.24：Toolbar 导入素材 → HTTP /api/import → package.xml 登记。
 * 临时工程上把一张 SVG 导入 Builder//p4/（不改正式工程）。
 *
 *   node scripts/shell_import_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, existsSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-p4-import'
const source = 'C:/Temp/rea-p4-src/p4icon.svg'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const c=document.querySelector('.shell-stage canvas');if(!s||!c)return JSON.stringify({shell:false});const click=(c,x,y)=>{c.dispatchEvent(new PointerEvent('pointerdown',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}));c.dispatchEvent(new PointerEvent('pointerup',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}))};click(c,277,35);await new Promise(r=>setTimeout(r,1000));const modal=document.querySelector('.shell-import');if(!modal)return JSON.stringify({modal:false,last:s.lastCommand});const inputs=[...modal.querySelectorAll('input')];const set=(el,v)=>{el.value=v;el.dispatchEvent(new Event('input',{bubbles:true}))};set(inputs[1],${JSON.stringify(source)});set(inputs[2],'p4icon.svg');set(inputs[3],'/p4/');await new Promise(r=>setTimeout(r,200));modal.querySelector('.shell-json-save').dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(r=>setTimeout(r,1800));return JSON.stringify({modal:!!document.querySelector('.shell-import'),last:JSON.parse(JSON.stringify(s.lastCommand)),status:s.status})})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  cpSync(`${src}/assets/Builder/icons/undo.svg`, source)
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-import.png', '--wait', '8000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const target = `${project}/assets/Builder/p4/p4icon.svg`
  const pkg = readFileSync(`${project}/assets/Builder/package.xml`, 'utf8')
  const ok =
    got.last?.name === 'importAsset' &&
    got.last?.result?.name === 'p4icon.svg' &&
    existsSync(target) &&
    pkg.includes('name="p4icon.svg"')
  if (!ok) throw new Error(`导入不对：${JSON.stringify(got)} / ${existsSync(target)}`)
  console.log(JSON.stringify({ ok: true, file: 'Builder/p4/p4icon.svg', bytes: readFileSync(target).length }))
} finally {
  rmSync(project, { recursive: true, force: true })
  rmSync('C:/Temp/rea-p4-src', { recursive: true, force: true })
}