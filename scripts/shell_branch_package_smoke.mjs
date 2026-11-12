#!/usr/bin/env node
/**
 * 分支包副本（官方：切到分支 → 资源库右键包「创建分支」）的浏览器验收：
 *   1. 先建一个分支目录（/api/branches），Library 包右键出现 Create Branch...；
 *   2. 选择已有分支 → 创建 → 写 assets_<branch>/<pkg>/package_branch.xml（空骨架）；
 *   3. 重复创建拒绝；对话框列出已有副本；
 *   4. 输入新分支名 → 同时建分支目录 + 分支包；
 *   5. validate.errors=0。
 *
 * 用法：
 *   node scripts/shell_branch_package_smoke.mjs              # 自己起临时服务
 *   REA_BASE=http://127.0.0.1:7878 node scripts/shell_branch_package_smoke.mjs
 */
import { spawn, spawnSync } from 'node:child_process'
import { cpSync, existsSync, readFileSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = process.env.REA_SMOKE_PROJECT || 'C:/Temp/rea-branch-package-smoke'
const port = Number(process.env.REA_SMOKE_PORT || 7939)
const capture = resolve('scripts/capture_stage.mjs')

const EMPTY_XML =
  '<?xml version="1.0" encoding="utf-8"?>\n' +
  '<branchDescription>\n' +
  '  <resources>\n' +
  '  </resources>\n' +
  '</branchDescription>\n'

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
  const post=async(url,body)=>{const r=await fetch(url,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)});const t=await r.text();try{return JSON.parse(t)}catch{return {error:t,status:r.status}}};
  const s=window.__reaShell;
  if(!s)return JSON.stringify({noShell:true});
  await until(()=>s.ready,30000);
  const out={};

  // 准备一个已有分支目录（模拟项目设置里已建分支）
  out.makeBranch=await post('/api/branches',{project,action:'create',name:'dev'});
  await s.refreshLibrary();
  await until(()=> (window.__reaLibraryRows||[]).length, 20000);
  const rows=window.__reaLibraryRows||[];
  const idx=rows.findIndex(r=>r.packageName==='Builder');
  out.rowFound=idx>=0;
  if(idx<0)return JSON.stringify({...out,rows:rows.slice(0,5).map(r=>({t:r.title,p:r.packageName}))});
  s.openLibraryMenuAt(idx);
  await sleep(300);
  const btn=[...document.querySelectorAll('.shell-context-menu button')].find(b=>b.textContent.trim()==='Create Branch...');
  out.menu=!!btn;
  if(btn)btn.click();
  out.dialog=!!(await until(()=>document.querySelector('.shell-branchpackage'),15000));
  out.branches=s.branchPackage?.branches;

  // 选 dev → 创建
  s.setBranchPackageBranch('dev');
  const createBtn=[...document.querySelectorAll('.shell-branchpackage button')].find(b=>b.textContent.trim()==='创建');
  if(createBtn)createBtn.click();
  out.created=!!(await until(()=>s.branchPackage&&s.branchPackage.existing.some(x=>x.branch==='dev'),15000));
  out.notice=s.branchPackage?.notice;

  // 重复创建拒绝
  s.setBranchPackageBranch('dev');
  const again=await s.createBranchPackage();
  out.duplicateRejected=!!(again&&again.created===false&&/已存在/.test(again.error||''));

  // 新分支名 + 创建（同时建 assets_qa 与分支包）
  s.setBranchPackageNewName('qa');
  const made=await s.createBranchPackage();
  out.newBranchCreated=!!(made&&made.created);
  out.newName=s.branchPackage?.newName;

  const list=await (await fetch('/api/branch/package?project='+encodeURIComponent(project)+'&package=Builder')).json();
  out.list={count:list.count,branches:(list.branches||[]).map(x=>x.branch)};
  s.closeBranchPackage();
  out.closed=!!(await until(()=>!document.querySelector('.shell-branchpackage'),5000));

  const v=await (await fetch('/api/validate?project='+encodeURIComponent(project))).json();
  out.validate={errors:v.errors,total:v.total};
  return JSON.stringify(out);
} catch(err){ return JSON.stringify({exception:String(err&&err.stack||err)}) } })()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  console.log(`工程副本：${project}`)
  const { base, child } = await ensureServer()
  console.log(`服务：${base}`)
  try {
    const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
    const cap = spawnSync(
      process.execPath,
      [
        capture,
        '--selector',
        '.shell-library canvas',
        '--out',
        'C:/Temp/shell-branch-package-smoke.png',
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

    const devXml = readFileSync(`${project}/assets_dev/Builder/package_branch.xml`, 'utf8')
    const qaXml = readFileSync(`${project}/assets_qa/Builder/package_branch.xml`, 'utf8')
    const checks = [
      ['已建分支 dev', got.makeBranch && !got.makeBranch.error],
      ['Library 有包行', got.rowFound === true],
      ['包右键有 Create Branch...', got.menu === true],
      ['分支包对话框打开', got.dialog === true],
      ['对话框读到 dev 分支', Array.isArray(got.branches) && got.branches.includes('dev')],
      ['选择已有分支创建成功', got.created === true],
      ['dev/Builder 空骨架内容', devXml === EMPTY_XML],
      ['重复创建被拒绝', got.duplicateRejected === true],
      ['新分支名同时建分支+包', got.newBranchCreated === true && qaXml === EMPTY_XML],
      ['清单包含 dev/qa', got.list?.count === 2 && got.list.branches.includes('dev') && got.list.branches.includes('qa')],
      ['对话框可关闭', got.closed === true],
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