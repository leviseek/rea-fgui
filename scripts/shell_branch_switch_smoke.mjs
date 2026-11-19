#!/usr/bin/env node
/**
 * 分支切换 / 分支内编辑的浏览器验收：
 *   1. 建 assets_dev + Basic 的 package_branch.xml，复制 PreferencesDialog.xml 到分支；
 *   2. 工具栏/底栏分支选择器切到 dev，Library 行标为 branchOwned；
 *   3. 打开该组件读到分支文件（dataMarker=dev）；
 *   4. 分支内写入只改 assets_dev 文件，切回主干读主干内容；
 *   5. Library 右键 Copy to Branch 入口、分支管理弹窗存在；validate.errors=0。
 *
 * 用法：
 *   node scripts/shell_branch_switch_smoke.mjs              # 自己起临时服务
 *   REA_BASE=http://127.0.0.1:7878 node scripts/shell_branch_switch_smoke.mjs
 */
import { spawn, spawnSync } from 'node:child_process'
import { cpSync, existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'

const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = process.env.REA_SMOKE_PROJECT || 'C:/Temp/rea-branch-switch-smoke'
const port = Number(process.env.REA_SMOKE_PORT || 7940)
const capture = resolve('scripts/capture_stage.mjs')
const branchPkg = 'Builder'
const branchCom = 'PreferencesDialog.xml'
const copyPkg = 'Basic'
const copyCom = 'ComboBoxPopup.xml'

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

async function post(base, url, body) {
  const res = await fetch(`${base}${url}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  })
  const text = await res.text()
  let data
  try {
    data = JSON.parse(text)
  } catch {
    data = { error: text, status: res.status }
  }
  if (!res.ok) throw new Error(data.error ?? res.statusText)
  return data
}

const expr = `(async()=>{ try {
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const project=${JSON.stringify(project)};
  const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const s=window.__reaShell;
  if(!s)return JSON.stringify({noShell:true});
  await until(()=>s.ready,30000);
  const out={};
  out.bar=!!document.querySelector('.shell-branchbar');
  out.options=[...document.querySelectorAll('.shell-branchbar select option')].map(o=>o.value);
  out.initial=s.branchState.branch;

  out.switched=await s.setActiveBranch('dev');
  await until(()=>s.branchState.branch==='dev',15000);
  out.branch=s.branchState.branch;
  await until(()=>(window.__reaLibraryRows||[]).length,20000);
  const rows=window.__reaLibraryRows||[];
  const row=rows.find(r=>r.resource&&r.resource.name===${JSON.stringify(branchCom)});
  out.rowFound=!!row;
  out.rowBranchOwned=row?.resource?.branchOwned===true;
  out.rowBranchId=row?.resource?.branchId||null;

  s.openDocument(${JSON.stringify(branchPkg)},${JSON.stringify(branchCom)});
  out.opened=!!(await until(()=>s.docInfo.open&&s.docInfo.component===${JSON.stringify(branchCom)},30000));
  out.docMarker=s.docInfo.rootAttrs?.dataMarker??null;
  out.docFile=s.docInfo.file;

  const set=await (await fetch('/api/set',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({project,package:${JSON.stringify(branchPkg)},component:${JSON.stringify(branchCom)},element:'',attrs:{dataMarker:'edited'}})})).json();
  out.editWritten=set.written===true;
  await s.setActiveBranch('');
  out.backMain=s.branchState.branch;
  out.docMarkerMain=s.docInfo.rootAttrs?.dataMarker??null;

  out.copySwitch=await s.setActiveBranch('dev');
  await until(()=>s.branchState.branch==='dev',15000);
  const row2=(window.__reaLibraryRows||[]).find(r=>r.resource&&r.resource.name===${JSON.stringify(copyCom)});
  out.copyRowFound=!!row2;
  out.copyPath=row2?.resource?.path||'/';
  out.copied=row2?await s.copyRowToBranch(row2):false;
  await s.setActiveBranch('');
  s.openBranchManager();
  out.manager=!!(await until(()=>document.querySelector('.shell-branchmanager'),5000));
  s.closeBranchManager();
  out.managerClosed=!!(await until(()=>!document.querySelector('.shell-branchmanager'),5000));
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
    await post(base, '/api/branches', { project, action: 'create', name: 'dev' })
    await post(base, '/api/branch/package', { project, branch: 'dev', package: branchPkg })
    const res = await (await fetch(`${base}/api/resources?project=${encodeURIComponent(project)}&package=${branchPkg}`)).json()
    const target = (res.resources || []).find((r) => r.name === branchCom)
    if (!target) throw new Error(`${branchPkg} 里找不到 ${branchCom}`)
    await post(base, '/api/branch/resource', {
      project,
      branch: 'dev',
      package: branchPkg,
      id: target.id,
    })
    const relDir = target.path === '/' ? '' : `${target.path.replace(/^\//, '').replace(/\/$/, '')}/`
    const branchFile = `${project}/assets_dev/${branchPkg}/${relDir}${branchCom}`
    const text = readFileSync(branchFile, 'utf8')
    writeFileSync(branchFile, text.replace('<component', '<component dataMarker="dev"'), 'utf8')

    const url = `${base}/?shell=official&library=1&branch=main&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
    const cap = spawnSync(
      process.execPath,
      [
        capture,
        '--selector',
        '.shell-branchbar',
        '--out',
        'C:/Temp/shell-branch-switch-smoke.png',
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

    const branchAfter = readFileSync(branchFile, 'utf8')
    const mainAfter = readFileSync(`${project}/assets/${branchPkg}/${relDir}${branchCom}`, 'utf8')
    const copyRelDir = (got.copyPath || '/') === '/' ? '' : `${String(got.copyPath).replace(/^\//, '').replace(/\/$/, '')}/`
    const copiedBranch = readFileSync(`${project}/assets_dev/${copyPkg}/${copyRelDir}${copyCom}`, 'utf8')
    const copiedMain = readFileSync(`${project}/assets/${copyPkg}/${copyRelDir}${copyCom}`, 'utf8')

    const checks = [
      ['分支选择器存在', got.bar === true],
      ['选择器列出 dev', Array.isArray(got.options) && got.options.includes('dev')],
      ['初始为主干', got.initial === ''],
      ['切到 dev 成功', got.switched === true && got.branch === 'dev'],
      ['Library 命中组件行', got.rowFound === true],
      ['Library 标记 branchOwned', got.rowBranchOwned === true && !!got.rowBranchId],
      ['打开组件读到分支文件', got.opened === true && got.docMarker === 'dev' && /assets_dev/.test(got.docFile || '')],
      ['分支内写入成功', got.editWritten === true],
      ['切回主干', got.backMain === ''],
      ['文档重载回主干内容', got.docMarkerMain !== 'edited'],
      ['分支文件保留编辑', branchAfter.includes('dataMarker="edited"')],
      ['主干文件未被写入', mainAfter.includes('dataMarker="dev"') === false && mainAfter.includes('dataMarker="edited"') === false],
      ['Copy to Branch 入口可用', got.copyRowFound === true && got.copied === true],
      ['新分支副本字节=主干', copiedBranch === copiedMain],
      ['分支管理弹窗打开/关闭', got.manager === true && got.managerClosed === true],
      ['validate 无错误', got.validate?.errors === 0],
    ]
    for (const [name, ok] of checks) console.log(`  ${ok ? 'PASS' : 'FAIL'}  ${name}`)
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