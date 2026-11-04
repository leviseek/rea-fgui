#!/usr/bin/env node
/**
 * P4.27：AI 命令台走 /api/commands（与 MCP 同一命令层）。
 * dry-run 一条 set 命令，断言 applied=1、written=false。
 *
 *   node scripts/shell_ai_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-p4-ai'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const command = {
  dry_run: true,
  commands: [
    { type: 'set', package: 'Basic', component: 'Button.xml', element: 'n5_f37u', attrs: { alpha: '0.5' } },
  ],
}
const expr = `(async()=>{const s=window.__reaShell;if(!s)return JSON.stringify({shell:false});s.openAiConsole();await new Promise(r=>setTimeout(r,350));const ai=document.querySelector('.shell-ai');if(!ai)return JSON.stringify({ai:false});const ta=ai.querySelector('textarea');ta.value=${JSON.stringify(JSON.stringify(command))};ta.dispatchEvent(new Event('input',{bubbles:true}));ai.querySelector('.shell-json-save').dispatchEvent(new MouseEvent('click',{bubbles:true}));await new Promise(r=>setTimeout(r,1200));const text=document.querySelector('.shell-ai-result')?.textContent||'';const err=document.querySelector('.shell-ai .shell-json-error')?.textContent||'';const report=text?JSON.parse(text):null;return JSON.stringify({ai:!!document.querySelector('.shell-ai'),err,applied:report?.applied,written:report?.written,dry:report?.dry_run,last:s.lastCommand?.name})})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-ai.png', '--wait', '8000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  if (got.applied !== 1 || got.written !== false || got.dry !== true || got.err || got.last !== 'ai.commands') {
    throw new Error(`AI 命令台不对：${JSON.stringify(got)}`)
  }
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}