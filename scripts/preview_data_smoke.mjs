#!/usr/bin/env node
/**
 * PreviewData 验收：工程 settings/PreviewData.json → List / ComboBox 运行时注入。
 *
 *   node scripts/preview_data_smoke.mjs
 *
 * 用临时工程副本，不触碰正式工程。
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-preview-data'
const capture = resolve('scripts/capture_stage.mjs')

function runEval(url, expr) {
  const cap = spawnSync(
    process.execPath,
    [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/preview-data-smoke.png', '--wait', '8000', '--eval', expr, '--url', url],
    { encoding: 'utf8', timeout: 180000 },
  )
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  return typeof raw === 'string' ? JSON.parse(raw) : raw
}

rmSync(project, { recursive: true, force: true })
cpSync(src, project, { recursive: true })

try {
  const settings = await fetch(`${base}/api/settings`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({
      project,
      name: 'PreviewData',
      value: {
        'Basic/PopupMenu.xml': {
          lists: { list: [{ title: 'Alpha' }, { title: 'Beta' }] },
        },
        'Builder/ProjectSettings_adaptation.xml': {
          combos: { scaleMode: ['One', 'Two'] },
        },
      },
    }),
  })
  if (!settings.ok) throw new Error(await settings.text())

  const listUrl = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Basic&component=PopupMenu.xml`
  const list = runEval(
    listUrl,
    `(async()=>{await new Promise(r=>setTimeout(r,2200));const c=document.querySelector('.shell-stage canvas');return JSON.stringify({texts:(c.__scene||[]).filter(x=>x.text).map(x=>x.text).slice(0,4)})})()`,
  )
  const listOk = list.texts.includes('Alpha') && list.texts.includes('Beta')

  const comboUrl = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=ProjectSettings_adaptation.xml`
  const combo = runEval(
    comboUrl,
    `(async()=>{await new Promise(r=>setTimeout(r,2200));const c=document.querySelector('.shell-stage canvas');const x=(c.__scene||[]).find(s=>s.kind==='component'&&s.name==='scaleMode');return JSON.stringify({items:x?.comboItems||[],selected:x?.comboSelected||''})})()`,
  )
  const comboOk = combo.items.join('|') === 'One|Two'

  if (!listOk || !comboOk) {
    throw new Error(`PreviewData 未生效：${JSON.stringify({ list, combo })}`)
  }
  console.log(JSON.stringify({ ok: true, list, combo }))
} finally {
  rmSync(project, { recursive: true, force: true })
}