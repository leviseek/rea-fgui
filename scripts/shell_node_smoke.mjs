#!/usr/bin/env node
/**
 * 元件结构交互验收：成组/解组 + relation 子节点增删改。
 * 走编辑器命令层（group 用 struct/set 批量命令；relation 用 /api/node）。
 *
 *   node scripts/shell_node_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-node-smoke'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const expr = `(async()=>{
  const s=window.__reaShell;const lib=document.querySelector('.shell-library canvas');
  if(!s||!lib)return JSON.stringify({shell:false});
  for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++)await new Promise(r=>setTimeout(r,100));
  const rows=window.__reaLibraryRows||[];const idx=rows.findIndex(r=>r.resource&&r.resource.package==='Basic'&&r.resource.name==='Button.xml');
  const lr=lib.getBoundingClientRect();const clickRow=()=>{const x=lr.left+70,y=lr.top+28+22*idx;lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))};
  const get=async()=>await (await fetch('/api/component?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic&component=Button.xml')).json();
  clickRow();await new Promise(r=>setTimeout(r,150));clickRow();await new Promise(r=>setTimeout(r,2600));

  s.selectDocIds(['n5_f37u','n6_f37u']);await new Promise(r=>setTimeout(r,250));
  await s.docStructGroup();await new Promise(r=>setTimeout(r,1600));
  let c=await get();
  const group=c.elements.find(e=>e.kind==='group');
  const members=c.elements.filter(e=>(e.attrs.group||'')===(group&&group.id)).map(e=>e.name);
  const grouped=!!group&&members.length===2;
  const memberIds=c.elements.filter(e=>(e.attrs.group||'')===(group&&group.id)).map(e=>e.id);
  s.selectDocIds(memberIds);await new Promise(r=>setTimeout(r,250));
  await s.docStructUngroup();await new Promise(r=>setTimeout(r,1600));
  c=await get();
  const ungrouped=!c.elements.some(e=>e.kind==='group')&&!c.elements.some(e=>e.attrs.group);

  s.selectDocIds(['n5_f37u']);await new Promise(r=>setTimeout(r,800));
  const beforeRel=c.elements.filter(e=>e.kind==='relation').length;
  const sel=document.querySelector('.shell-node-editor select');if(sel){sel.value='relation';sel.dispatchEvent(new Event('change',{bubbles:true}))}
  [...document.querySelectorAll('.shell-node-actions button')].find(b=>b.textContent==='添加')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1500));
  c=await get();
  const afterAdd=c.elements.filter(e=>e.kind==='relation').length;
  const block=[...document.querySelectorAll('.shell-node-block')].find(b=>b.textContent.includes('relation'));
  const target=[...block.querySelectorAll('.shell-node-attr')].find(x=>x.textContent.includes('target'))?.querySelector('input');
  if(target){target.value='n6';target.dispatchEvent(new Event('input',{bubbles:true}))}
  await new Promise(r=>setTimeout(r,150));
  block.querySelector('.shell-node-actions button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1500));
  c=await get();
  const relationEdited=c.elements.some(e=>e.kind==='relation'&&e.attrs.target==='n6');
  const block2=[...document.querySelectorAll('.shell-node-block')].find(b=>b.textContent.includes('relation'));
  block2?.querySelector('.shell-node-head button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1500));
  c=await get();
  const afterRemove=c.elements.filter(e=>e.kind==='relation').length;

  const beforeGear=c.elements.filter(e=>String(e.kind).startsWith('gear')).length;
  const sel2=document.querySelector('.shell-node-editor select');if(sel2){sel2.value='gearDisplay';sel2.dispatchEvent(new Event('change',{bubbles:true}))}
  [...document.querySelectorAll('.shell-node-actions button')].find(b=>b.textContent==='添加')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1500));
  c=await get();
  const afterGearAdd=c.elements.filter(e=>String(e.kind).startsWith('gear')).length;
  const gearBlock=[...document.querySelectorAll('.shell-node-block')].find(b=>b.textContent.includes('gearDisplay'));
  gearBlock?.querySelector('.shell-node-head button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  await new Promise(r=>setTimeout(r,1500));
  c=await get();
  const afterGearRemove=c.elements.filter(e=>String(e.kind).startsWith('gear')).length;

  return JSON.stringify({grouped,members,ungrouped,beforeRel,afterAdd,relationEdited,afterRemove,beforeGear,afterGearAdd,afterGearRemove})
})()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const cap = spawnSync(process.execPath, [capture, '--selector', '.shell-library canvas', '--out', 'C:/Temp/shell-node-smoke.png', '--wait', '9000', '--eval', expr, '--url', url], {
    encoding: 'utf8',
    timeout: 240000,
  })
  if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
  const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (!line) throw new Error('没有 EVAL 结果')
  const raw = JSON.parse(line.slice(5))
  const got = typeof raw === 'string' ? JSON.parse(raw) : raw
  const ok =
    got.grouped &&
    got.members?.length === 2 &&
    got.ungrouped &&
    got.afterAdd === got.beforeRel + 1 &&
    got.relationEdited &&
    got.afterRemove === got.beforeRel &&
    got.afterGearAdd === got.beforeGear + 1 &&
    got.afterGearRemove === got.beforeGear
  if (!ok) throw new Error(`元件结构交互不对：${JSON.stringify(got)}`)
  console.log(JSON.stringify({ ok: true, ...got }))
} finally {
  rmSync(project, { recursive: true, force: true })
}