#!/usr/bin/env node
/**
 * MovieClip 帧编辑验收（真实 .jta 写盘）：
 *   Library 双击预览 → “编辑帧” → 复制/删除/重排/替换图片 → 撤销/重做
 *   → 改 fps/speed/repeatDelay/swing/本帧延迟 → 保存（/api/movieclip/save）
 *   → 撤销上次保存 → .jta 字节回到原样。
 *
 *   node scripts/shell_movieclip_edit_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { cpSync, readFileSync, rmSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-movieclip-edit-smoke'
const jta = `${project}/assets/Builder/images/loading.jta`
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`

const sha1 = (path) => createHash('sha1').update(readFileSync(path)).digest('hex')

rmSync(project, { recursive: true, force: true })
cpSync(src, project, { recursive: true })
const beforeJta = sha1(jta)

const expr = `(async()=>{ try {
  const s=window.__reaShell;
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const until=async(fn,ms=20000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const apiGet=async(path)=>{const r=await fetch(path);const j=await r.json();if(!r.ok)throw new Error(j.error||r.statusText);return j};
  const apiPost=async(path,body)=>{const r=await fetch(path,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)});const j=await r.json();if(!r.ok)throw new Error(j.error||r.statusText);return j};
  const project=${JSON.stringify(project)};
  const q='project='+encodeURIComponent(project)+'&package=Builder&id=loading.jta';
  const state=()=>apiGet('/api/movieclip/state?'+q);
  const out={};
  if(!s)return JSON.stringify({shell:false});
  out.ready=await until(()=>s.ready,20000);
  const lib=document.querySelector('.shell-library canvas');
  out.library=!!lib;
  if(!lib)return JSON.stringify(out);
  await until(()=>window.__reaLibraryRows&&lib.__scene,20000);
  const rows=window.__reaLibraryRows||[];
  const idx=rows.findIndex(r=>r.resource&&r.resource.package==='Builder'&&r.resource.name==='loading.jta');
  out.row=idx;
  if(idx<0)return JSON.stringify(out);
  const lr=lib.getBoundingClientRect();
  const click=()=>{const x=lr.left+70,y=lr.top+28+22*idx;lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))};
  click(); await sleep(150); click();
  out.preview=!!(await until(()=>document.querySelector('.shell-movieclip'),12000));
  out.editButton=!!document.querySelector('.shell-movieclip-edit');
  document.querySelector('.shell-movieclip-edit')?.dispatchEvent(new MouseEvent('click',{bubbles:true}));
  out.opened=await until(()=>s.movieclipEditor,20000);
  if(!out.opened)return JSON.stringify(out);
  const initial=JSON.parse(JSON.stringify(s.movieclipEditor));
  out.initial={frames:initial.frames.length,fps:initial.fps,speed:initial.speed,textures:initial.textures.length,index:initial.index,hash:initial.hash};
  out.initialOrder=initial.frames.map(f=>f.texture);
  out.initialSize=[initial.frames[0].width,initial.frames[0].height];

  out.added=s.movieclipAddFrame();
  out.framesAfterAdd=s.movieclipEditor.frames.length;
  out.deleted=s.movieclipDeleteFrame();
  out.framesAfterDelete=s.movieclipEditor.frames.length;
  s.movieclipSelectFrame(0);
  out.moved=s.movieclipMoveFrame(1);
  out.orderMoved=s.movieclipEditor.frames.map(f=>f.texture);
  out.undoMove=s.movieclipUndo();
  out.orderUndo=s.movieclipEditor.frames.map(f=>f.texture);
  out.redoMove=s.movieclipRedo();
  out.orderRedo=s.movieclipEditor.frames.map(f=>f.texture);
  out.undoAgain=s.movieclipUndo();
  out.orderUndo2=s.movieclipEditor.frames.map(f=>f.texture);

  const png='iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==';
  s.movieclipSelectFrame(0);
  out.replaced=s.movieclipReplaceFrameFromBase64(png,1,1,'image/png');
  out.replaceFrame={...s.movieclipEditor.frames[0]};
  out.texturesAfterReplace=s.movieclipEditor.textures.length;
  out.undoReplace=s.movieclipUndo();
  out.frameAfterUndo={...s.movieclipEditor.frames[0]};

  out.setDelay=s.movieclipSetFrameField('delay',3);
  out.setFps=s.movieclipSetMeta('fps',30);
  out.setSpeed=s.movieclipSetMeta('speed',2);
  out.setRepeat=s.movieclipSetMeta('repeatDelay',1);
  out.setSwing=s.movieclipSetMeta('swing',true);
  out.dirtyBeforeSave=s.movieclipEditor.dirty;
  out.save=await s.movieclipSave();
  out.afterSave={dirty:s.movieclipEditor.dirty,hash:s.movieclipEditor.hash,undoCount:s.movieclipEditor.saveUndoCount,notice:s.movieclipEditor.notice};
  const saved=await state();
  out.savedState={fps:saved.fps,speed:saved.speed,repeatDelay:saved.repeatDelay,swing:saved.swing,delay:saved.frames[0]?.delay,count:saved.frames.length,hash:saved.hash};
  const previewAfterSave=await apiGet('/api/movieclip?project='+encodeURIComponent(project)+'&package=Builder&id='+encodeURIComponent(saved.id));
  out.previewAfterSave=previewAfterSave.count;
  const published=await apiPost('/api/publish',{project,package:'Builder',out:project+'/out/Builder.bytes',from_scratch:true});
  out.publishBytes=published.bytes;
  out.publishFromScratch=published.from_scratch;
  out.undoSave=await s.movieclipUndoSave();
  const restored=await state();
  out.restoredState={fps:restored.fps,speed:restored.speed,repeatDelay:restored.repeatDelay,swing:restored.swing,delay:restored.frames[0]?.delay,count:restored.frames.length,hash:restored.hash};
  out.draftAfterUndoSave={fps:s.movieclipEditor.fps,speed:s.movieclipEditor.speed,repeatDelay:s.movieclipEditor.repeatDelay,dirty:s.movieclipEditor.dirty};
  out.closed=s.closeMovieclipEditor(true);
  out.validate=await apiGet('/api/validate?project='+encodeURIComponent(project));
  return JSON.stringify(out);
} catch(e){ return JSON.stringify({error:String(e&&e.stack||e)}) } })()`

const cap = spawnSync(
  process.execPath,
  [
    capture,
    '--selector',
    '.shell-library canvas',
    '--out',
    'C:/Temp/shell-movieclip-edit-smoke.png',
    '--wait',
    '12000',
    '--eval',
    expr,
    '--url',
    url,
  ],
  { encoding: 'utf8', timeout: 240000 },
)
if (cap.status !== 0) throw new Error(cap.stderr || cap.stdout)
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) throw new Error('没有 EVAL 结果')
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (got.error) throw new Error(`页面异常：${got.error}`)

const afterJta = sha1(jta)
const ok =
  got.ready &&
  got.library &&
  got.row >= 0 &&
  got.preview &&
  got.editButton &&
  got.opened &&
  got.initial?.frames === 6 &&
  got.initial?.fps === 24 &&
  got.framesAfterAdd === 7 &&
  got.framesAfterDelete === 6 &&
  JSON.stringify(got.orderMoved) !== JSON.stringify(got.initialOrder) &&
  JSON.stringify(got.orderUndo) === JSON.stringify(got.initialOrder) &&
  JSON.stringify(got.orderRedo) === JSON.stringify(got.orderMoved) &&
  JSON.stringify(got.orderUndo2) === JSON.stringify(got.initialOrder) &&
  got.replaced &&
  got.replaceFrame?.width === 1 &&
  got.replaceFrame?.height === 1 &&
  got.texturesAfterReplace === got.initial.textures + 1 &&
  got.undoReplace &&
  got.frameAfterUndo?.width === got.initialSize[0] &&
  got.frameAfterUndo?.height === got.initialSize[1] &&
  got.setDelay &&
  got.setFps &&
  got.setSpeed &&
  got.setRepeat &&
  got.setSwing &&
  got.dirtyBeforeSave &&
  got.save &&
  got.afterSave?.dirty === false &&
  got.afterSave?.undoCount === 1 &&
  got.savedState?.fps === 30 &&
  got.savedState?.speed === 2 &&
  got.savedState?.repeatDelay === 1 &&
  got.savedState?.swing === true &&
  got.savedState?.delay === 3 &&
  got.savedState?.count === 6 &&
  got.previewAfterSave === 6 &&
  got.publishBytes > 0 &&
  got.publishFromScratch === true &&
  got.savedState?.hash !== got.initial?.hash &&
  got.undoSave &&
  got.restoredState?.fps === 24 &&
  got.restoredState?.speed === 1 &&
  got.restoredState?.repeatDelay === 0 &&
  got.restoredState?.swing === false &&
  got.restoredState?.delay === 1 &&
  got.restoredState?.count === 6 &&
  got.restoredState?.hash === got.initial.hash &&
  got.draftAfterUndoSave?.fps === 24 &&
  got.draftAfterUndoSave?.dirty === false &&
  got.closed &&
  got.validate?.errors === 0 &&
  afterJta === beforeJta

if (!ok) {
  throw new Error(
    `MovieClip 帧编辑验收失败：${JSON.stringify({ got, beforeJta, afterJta, jtaRestored: afterJta === beforeJta })}`,
  )
}
const { validate, ...summary } = got
console.log(
  JSON.stringify({
    ok: true,
    ...summary,
    validateErrors: validate?.errors ?? null,
    jtaRestored: true,
    jtaSha1: afterJta,
  }),
)
rmSync(project, { recursive: true, force: true })