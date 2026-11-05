#!/usr/bin/env node
/**
 * 发布设置验收：Toolbar 发布设置 → 改 atlas.maxSize / path → Publish.json 写回。
 *
 *   node scripts/shell_publish_settings_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-publish-settings-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;const c=document.querySelector('.shell-stage canvas');if(!s||!c)return JSON.stringify({shell:false});const r=c.getBoundingClientRect();const click=(x,y)=>{c.dispatchEvent(new PointerEvent('pointerdown',{clientX:r.left+x,clientY:r.top+y,bubbles:true}));c.dispatchEvent(new PointerEvent('pointerup',{clientX:r.left+x,clientY:r.top+y,bubbles:true}))};click(442,35);await new Promise(r=>setTimeout(r,1200));const modal=document.querySelector('.shell-publish-settings');if(!modal)return JSON.stringify({modal:false});const max=modal.querySelector('fieldset input[type=number]');if(max){max.value='1024';max.dispatchEvent(new Event('input',{bubbles:true}))}const path=modal.querySelector('.shell-publish-body > label input');if(path){path.value='../Out/UI';path.dispatchEvent(new Event('input',{bubbles:true}))}await new Promise(r=>setTimeout(r,150));modal.querySelector('.shell-publish-actions button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(r=>setTimeout(r,1200));return JSON.stringify({modal:!!document.querySelector('.shell-publish-settings'),status:s.status,error:document.querySelector('.shell-publish-actions .shell-json-error')?.textContent})})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-publish-settings-smoke.png', '--wait', '9000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const pub = JSON.parse(readFileSync(`${project}/settings/Publish.json`, 'utf8'))
  const ok = got.status === '发布设置已保存' && pub.path === '../Out/UI' && pub.atlasSetting?.maxSize === 1024
  if (!ok) throw new Error(`发布设置不对：${JSON.stringify(got)} / ${pub.path} / ${pub.atlasSetting?.maxSize}`)
  console.log(JSON.stringify({ ok: true, path: pub.path, maxSize: pub.atlasSetting.maxSize }))
} finally {
  rmSync(project, { recursive: true, force: true })
}