#!/usr/bin/env node
/**
 * P4.6：运行时 List 垂直滚动（滚轮）→ 点中滚动后的 PopupMenu 项。
 * 用 C:/Temp/fgui-baseline2 副本；File → Publish 走真实 /api/publish 后清理。
 *
 *   node scripts/shell_scroll_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const project = process.env.REA_PROJECT || 'C:/Temp/fgui-baseline2'
const outDir = `${project}/_rea-shell-publish`
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{const s=window.__reaShell;if(!s)return 'NO_SHELL';const main=document.querySelector('.shell-stage canvas');const click=(c,x,y)=>c.dispatchEvent(new PointerEvent('pointerdown',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}));click(main,15,10);await new Promise(x=>setTimeout(x,900));let pop=document.querySelector('.shell-popup canvas');if(!pop)return JSON.stringify({popup:false});for(let i=0;i<40&&!pop.dataset.rendered;i++)await new Promise(x=>setTimeout(x,100));const before=window.__reaListScroll?.()||[];let after=before;for(let i=0;i<8;i++){const r=pop.getBoundingClientRect();pop.dispatchEvent(new WheelEvent('wheel',{deltaY:22,clientX:r.left+30,clientY:r.top+30,bubbles:true,cancelable:true}));await new Promise(x=>setTimeout(x,250));after=window.__reaListScroll?.()||after;const c=document.querySelector('.shell-popup canvas');if(!c)break;const it=(c.__scene||[]).find(x=>x.kind==='text'&&x.text==='Publish');if(it&&it.y>=0&&it.y+8<=c.height){click(c,it.x+5,it.y+5);break}}await new Promise(x=>setTimeout(x,1500));return JSON.stringify({popup:true,before,after,command:s.lastCommand?.name,bytes:s.lastCommand?.result?.bytes,closed:!document.querySelector('.shell-popup canvas')})})()`

try {
  const cap = spawnSync(process.execPath, [capture, '--out', 'C:/Temp/shell-scroll.png', '--canvas-data', '--wait', '7000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 180000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const off = got.after?.[0]?.[1] ?? 0
  if (!got.popup || !(off > 0) || got.command !== 'menu.file.publish' || got.bytes !== 52516 || !got.closed) {
    throw new Error(`列表滚动/点击不对：${JSON.stringify(got)}`)
  }
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(outDir, { recursive: true, force: true })
}
