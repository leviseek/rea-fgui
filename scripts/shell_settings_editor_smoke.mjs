#!/usr/bin/env node
/**
 * P4.20：View → Settings JSON 编辑器。
 * 临时工程上打开 Adaptation JSON，把 designResolutionX 改成 888，Save 后读文件确认。
 *
 *   node scripts/shell_settings_editor_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-settings-json'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;if(!s)return 'NO_SHELL';await s.dispatch('menu.view.settingsJson');await new Promise(x=>setTimeout(x,900));const ta=document.querySelector('.shell-json textarea');if(!ta)return JSON.stringify({editor:false});const v=JSON.parse(ta.value);v.designResolutionX=888;ta.value=JSON.stringify(v);ta.dispatchEvent(new Event('input',{bubbles:true}));document.querySelector('.shell-json-save').dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(x=>setTimeout(x,900));const info={editor:true,error:document.querySelector('.shell-json-error')?.textContent||''};window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));await new Promise(x=>setTimeout(x,200));info.closed=s.settingsJson===null;return JSON.stringify(info)})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/shell-settings-editor.png', '--canvas-data', '--wait', '8000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const file = JSON.parse(readFileSync(`${project}/settings/Adaptation.json`, 'utf8'))
  if (!got.editor || got.error || file.designResolutionX !== 888 || !got.closed) {
    throw new Error(`Settings JSON 编辑器不对：${JSON.stringify(got)} / ${file.designResolutionX}`)
  }
  console.log(JSON.stringify({ ok: true, ...got, designResolutionX: file.designResolutionX }))
} finally {
  rmSync(project, { recursive: true, force: true })
}
