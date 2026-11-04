#!/usr/bin/env node
/**
 * P4.19：工程 settings/*.json 读取/写回（白名单）。
 * 临时副本上读 Adaptation → designResolutionX=777 → 写回 → 再读 → 恢复。
 *
 *   node scripts/shell_settings_json_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-settings'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;if(!s)return 'NO_SHELL';const r=await s.dispatch('settings.read',{name:'Adaptation'});const before=r.result?.value;const w=await s.dispatch('settings.write',{name:'Adaptation',value:{...before,designResolutionX:777}});const r2=await s.dispatch('settings.read',{name:'Adaptation'});const w2=await s.dispatch('settings.write',{name:'Adaptation',value:before});return JSON.stringify({before:before?.designResolutionX,written:w.result?.written,after:r2.result?.value?.designResolutionX,restored:w2.result?.written})})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/shell-settings-json.png', '--canvas-data', '--wait', '7000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const file = JSON.parse(readFileSync(`${project}/settings/Adaptation.json`, 'utf8'))
  if (got.before !== 0 || got.after !== 777 || !got.written || !got.restored || file.designResolutionX !== 0) {
    throw new Error(`Settings JSON 不对：${JSON.stringify(got)} / ${file.designResolutionX}`)
  }
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}
