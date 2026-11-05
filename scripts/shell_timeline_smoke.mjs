#!/usr/bin/env node
/**
 * 关键帧时间轴验收：播放头、添加/拖动关键帧、保存到 /api/transitions。
 *
 *   node scripts/shell_timeline_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-timeline-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{
  const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');
  if(!s||!lib)return JSON.stringify({shell:false});
  for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(r=>setTimeout(r,100));
  const rows=window.__reaLibraryRows||[];const idx=rows.findIndex(r=>r.resource&&r.resource.package==='Builder'&&r.resource.name==='MainView.xml');
  const lr=lib.getBoundingClientRect();const clickRow=()=>{const x=lr.left+70,y=lr.top+28+22*idx;lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))};
  clickRow();await new Promise(r=>setTimeout(r,150));clickRow();await new Promise(r=>setTimeout(r,3000));
  const before=document.querySelectorAll('.shell-keyframe').length;
  const ruler=document.querySelector('.shell-timeline-ruler');const rr=ruler.getBoundingClientRect();
  ruler.dispatchEvent(new PointerEvent('pointerdown',{clientX:rr.left+rr.width*0.4,clientY:rr.top+8,bubbles:true}));
  await new Promise(r=>setTimeout(r,300));
  const meta=document.querySelector('.shell-timeline-meta')?.textContent||'';
  [...document.querySelectorAll('.shell-timeline-toolbar button')].find(b=>b.textContent==='+帧')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,250));
  const added=document.querySelectorAll('.shell-keyframe').length;
  const keys=[...document.querySelectorAll('.shell-keyframe')];
  const k=keys[keys.length-1];const kr=k.getBoundingClientRect();
  k.dispatchEvent(new PointerEvent('pointerdown',{clientX:kr.left+5,clientY:kr.top+8,bubbles:true}));
  window.dispatchEvent(new PointerEvent('pointermove',{clientX:kr.left+30,clientY:kr.top+8,bubbles:true}));
  window.dispatchEvent(new PointerEvent('pointerup',{clientX:kr.left+30,clientY:kr.top+8,bubbles:true}));
  await new Promise(r=>setTimeout(r,300));
  [...document.querySelectorAll('.shell-timeline-toolbar button')].find(b=>b.textContent==='保存')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1500));
  const c=await (await fetch('/api/component?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Builder&component=MainView.xml')).json();
  const t=c.transitions?.find(x=>x.name==='newVersionShow');
  const times=t?.items?.map(i=>Number(i.time))||[];
  return JSON.stringify({before,added,meta,items:t?.items?.length,times,moved:times.some(x=>x>0&&x!==28)})
})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-library canvas', '--out', 'C:/Temp/shell-timeline-smoke.png', '--wait', '9000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 240000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const ok =
    got.before === 2 &&
    got.added === 3 &&
    /frame\s+\d+/.test(got.meta) &&
    got.items === 3 &&
    got.moved
  if (!ok) throw new Error(`关键帧时间轴不对：${JSON.stringify(got)}`)
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}