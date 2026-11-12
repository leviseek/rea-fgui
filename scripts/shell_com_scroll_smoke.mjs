#!/usr/bin/env node
/**
 * Com 面板 `scrollEdit`（组件根滚动条资源）的浏览器验收（真实写盘）：
 *   1. 选中组件实例 → ComPropsPanel 出现 scrollEdit；
 *   2. 点 scrollEdit 打开官方 ScrollBarSettingDialog；
 *   3. 输入 vt/hz 资源 → 确定 → 组件定义根写 `vtScrollBarRes` / `hzScrollBarRes`
 *      （不是 list 那种 `scrollBarRes="vt,hz"`）；
 *   4. 重新打开预填、取消不写盘；
 *   5. 撤销后两个属性都消失、`validate.errors=0`。
 *
 * 用法：
 *   node scripts/shell_com_scroll_smoke.mjs              # 自己起一个临时服务（推荐）
 *   REA_BASE=http://127.0.0.1:7878 node scripts/shell_com_scroll_smoke.mjs
 */
import { spawn, spawnSync } from 'node:child_process'
import { cpSync, existsSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = process.env.REA_SMOKE_PROJECT || 'C:/Temp/rea-com-scroll-smoke'
const port = Number(process.env.REA_SMOKE_PORT || 7935)
const capture = resolve('scripts/capture_stage.mjs')

// Basic 包（nk9ejx23）里的两个滚动条组件：ScrollBar_VT / ScrollBar_HZ
const VT = 'ui://nk9ejx23xual0'
const HZ = 'ui://nk9ejx23xualf'

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

async function health(base) {
  try {
    const res = await fetch(`${base}/api/health`, { signal: AbortSignal.timeout(600) })
    if (!res.ok) return null
    const data = await res.json()
    return data?.service === 'fgui-http' ? data : null
  } catch {
    return null
  }
}

async function ensureServer() {
  if (process.env.REA_BASE) return { base: process.env.REA_BASE, child: null }
  const base = `http://127.0.0.1:${port}`
  if (await health(base)) return { base, child: null }
  const exe = resolve('target/release/fgui-http.exe')
  if (!existsSync(exe)) throw new Error(`缺少 ${exe}；先 cargo build --release --bin fgui-http`)
  const child = spawn(exe, ['--port', String(port), '--static', 'apps/viewer/dist'], {
    stdio: ['ignore', 'ignore', 'ignore'],
    detached: false,
  })
  for (let i = 0; i < 80; i += 1) {
    if (await health(base)) return { base, child }
    await sleep(250)
  }
  child.kill()
  throw new Error('服务 20 秒内没有应答')
}

const expr = `(async()=>{ try {
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const project=${JSON.stringify(project)};
  const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const s=window.__reaShell;
  if(!s)return JSON.stringify({noShell:true});
  await until(()=>s.ready,30000);
  const getComp=async(pkg,name)=>await (await fetch('/api/component?project='+encodeURIComponent(project)+'&package='+encodeURIComponent(pkg)+'&component='+encodeURIComponent(name))).json();
  const rootAttrs=async()=>((await getComp('Builder','ConsoleView.xml')).root_attrs)||{};
  const panelCanvas=()=>[...document.querySelectorAll('.shell-type-panel canvas')].find(c=>c.dataset.key)||document.querySelector('.shell-type-panel canvas');
  const panelScene=()=>panelCanvas()?.__scene||[];
  const waitPanel=async(key,required=[])=>{for(let i=0;i<600;i++){const c=panelCanvas();const sc=c?.__scene||[];if(c&&c.dataset.key==='Builder/'+key&&required.every(n=>sc.some(x=>x.kind==='component'&&x.depth===0&&x.name===n)))return sc;await sleep(100)}return []};
  const clickCtrl=async(name)=>{
    const r=s.typePanelControlRect(name);const c=panelCanvas();
    if(!r||!c)return false;
    const x=r.x+Math.min(10,Math.max(2,r.w/2)),y=r.y+Math.min(10,Math.max(2,r.h/2));
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    await sleep(500);
    return true;
  };
  const clickRect=async(r)=>{
    if(!r)return false;
    const c=[...document.querySelectorAll('.shell-scrollsettings canvas')].find(x=>x.dataset.key)||document.querySelector('.shell-scrollsettings canvas');
    if(!c)return false;
    const x=r.x+Math.min(12,Math.max(2,r.w/2)),y=r.y+Math.min(8,Math.max(2,r.h/2));
    c.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}));
    c.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}));
    await sleep(350);
    return true;
  };
  const typeScrollInput=async(name,value)=>{
    const r=s.scrollSettingsControlRect(name);
    if(!await clickRect(r))return false;
    const i=document.querySelector('.shell-scrollsettings .stage-input');
    if(!i)return false;
    i.value=value;
    i.dispatchEvent(new Event('input',{bubbles:true}));
    await sleep(220);
    i.blur();
    await sleep(350);
    return true;
  };
  const clickScrollButton=async(name)=>await clickRect(s.scrollSettingsControlRect(name));

  const res={};
  await s.openDocument('Builder','ConsoleView.xml');
  if(!await until(()=>s.doc&&s.doc.component==='ConsoleView.xml',20000))return JSON.stringify({openFailed:true});
  await sleep(700);
  const el=s.doc?.elements?.find(e=>e.kind==='component'&&e.depth===1);
  if(!el)return JSON.stringify({noCom:true});
  s.selectDocIds([el.id]);
  await sleep(800);
  await waitPanel('ComPropsPanel.xml',['scrollEdit']);
  res.before=await rootAttrs();

  // 1) scrollEdit → 官方 ScrollBarSettingDialog
  res.openScroll=!!(await until(async()=>{await clickCtrl('scrollEdit');return s.scrollSettings?true:null},15000));
  res.scrollOpen=!!(await until(()=>s.scrollSettings,10000));
  await sleep(600);
  res.scrollInitial=s.scrollSettings;
  res.scrollKind=s.scrollSettings?.target?.kind;
  res.scrollElement=s.scrollSettings?.target?.element;
  res.scrollEmpty=!s.scrollSettings?.vt&&!s.scrollSettings?.hz;

  // 2) 写 vt/hz → 确定
  res.typeVt=!!(await until(async()=>(await typeScrollInput('vtScrollBar',${JSON.stringify(VT)}))&&s.scrollSettings?.vt===${JSON.stringify(VT)}?true:null,10000));
  res.typeHz=!!(await until(async()=>(await typeScrollInput('hzScrollBar',${JSON.stringify(HZ)}))&&s.scrollSettings?.hz===${JSON.stringify(HZ)}?true:null,10000));
  res.scrollDraft={vt:s.scrollSettings?.vt,hz:s.scrollSettings?.hz};
  res.scrollOk=await clickScrollButton('n1');
  res.scrollSaved=!!(await until(async()=>{const a=await rootAttrs();return a.vtScrollBarRes===${JSON.stringify(VT)}&&a.hzScrollBarRes===${JSON.stringify(HZ)}},12000));
  res.afterScroll=await rootAttrs();
  res.scrollUndoAdded=s.docUndoCount>0;

  // 3) 重新打开预填；取消不改
  res.reopenScroll=!!(await until(async()=>{await clickCtrl('scrollEdit');return s.scrollSettings?true:null},15000));
  res.reopenWait=!!(await until(()=>s.scrollSettings&&s.scrollSettings.vt===${JSON.stringify(VT)}&&s.scrollSettings.hz===${JSON.stringify(HZ)},12000));
  res.cancelScroll=await clickScrollButton('n6');
  res.cancelKept=!(await until(async()=>{const a=await rootAttrs();return a.vtScrollBarRes!==${JSON.stringify(VT)}},1500));
  res.scrollClosed=!!(await until(()=>!s.scrollSettings,6000));

  // 4) 撤销
  await s.dispatch('menu.edit.undo');
  res.scrollUndo=!!(await until(async()=>{const a=await rootAttrs();return a.vtScrollBarRes===undefined&&a.hzScrollBarRes===undefined},12000));
  res.finalAttrs=await rootAttrs();

  const v=await (await fetch('/api/validate?project='+encodeURIComponent(project))).json();
  res.validate={errors:v.errors,total:v.total};
  return JSON.stringify(res);
} catch(err){ return JSON.stringify({exception:String(err&&err.stack||err)}) } })()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  const beforeXml = readFileSync(`${project}/assets/Builder/ConsoleView.xml`, 'utf8')
  console.log(`工程副本：${project}`)
  const { base, child } = await ensureServer()
  console.log(`服务：${base}`)
  try {
    const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=ConsoleView.xml`
    const cap = spawnSync(
      process.execPath,
      [
        capture,
        '--selector',
        '.shell-library canvas',
        '--out',
        'C:/Temp/shell-com-scroll-smoke.png',
        '--wait',
        '9000',
        '--timeout',
        '420000',
        '--eval',
        expr,
        '--url',
        url,
      ],
      { encoding: 'utf8', timeout: 420000 },
    )
    const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
    if (!line) throw new Error(`没有 EVAL 结果：${cap.status} ${cap.stderr || cap.stdout}`)
    const raw = JSON.parse(line.slice(5))
    const got = typeof raw === 'string' ? JSON.parse(raw) : raw
    if (got.exception) throw new Error(got.exception)
    const xml = readFileSync(`${project}/assets/Builder/ConsoleView.xml`, 'utf8')

    const checks = [
      ['Com 面板出现 scrollEdit', got.openScroll === true],
      ['滚动条对话框打开', got.scrollOpen === true],
      ['对话框目标是组件根', got.scrollKind === 'component' && got.scrollElement === ''],
      ['初始没有滚动条资源', got.scrollEmpty === true],
      ['vt 输入生效', got.scrollDraft?.vt === VT && got.typeVt === true],
      ['hz 输入生效', got.scrollDraft?.hz === HZ && got.typeHz === true],
      ['确定写盘', got.scrollSaved === true],
      ['vtScrollBarRes 写对', got.afterScroll?.vtScrollBarRes === VT],
      ['hzScrollBarRes 写对', got.afterScroll?.hzScrollBarRes === HZ],
      ['没有写 list 的 scrollBarRes', got.afterScroll?.scrollBarRes === undefined],
      ['重开预填', got.reopenWait === true],
      ['取消不写盘', got.cancelKept === true],
      ['取消关闭对话框', got.scrollClosed === true],
      ['撤销恢复原样', got.scrollUndo === true && got.finalAttrs?.vtScrollBarRes === undefined && got.finalAttrs?.hzScrollBarRes === undefined],
      ['撤销后文件回到原字节', xml === beforeXml],
      ['validate 无错误', got.validate?.errors === 0],
    ]
    for (const [name, ok] of checks) {
      console.log(`  ${ok ? 'PASS' : 'FAIL'}  ${name}`)
    }
    const failed = checks.filter(([, ok]) => !ok)
    console.log(`\n${checks.length - failed.length}/${checks.length} 通过`)
    if (failed.length) {
      console.log('原始结果：', JSON.stringify(got, null, 2))
      process.exitCode = 1
    }
  } finally {
    if (child) child.kill()
  }
} catch (e) {
  console.error(e?.stack || e)
  process.exitCode = 1
}