#!/usr/bin/env node
/**
 * P4.0 官方 MainView 壳冒烟：
 *  - 1200×800 渲染，与官方运行时 MainView 参考图对照（应 ≤0.5%）；
 *  - window.__reaShell 命令总线可 dispatch validate；
 *  - 模拟 Toolbar “保存”点击，必须落到 toolbar.save。
 *
 * 前置：fgui-http 已在 --base 上提供 viewer dist，且 project 指向 canonical 编辑器 UI。
 *   node scripts/shell_smoke.mjs [--base http://127.0.0.1:7879] [--project D:/ai-work/fgui-agent/FairyGUI-Editor/ui]
 */
import { spawnSync } from 'node:child_process'
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'

const args = process.argv.slice(2)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}
const base = opt('base', 'http://127.0.0.1:7879')
const project = opt('project', 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui')
const out = resolve(opt('out', 'C:/Temp/shell-mainview.png'))
const ref = resolve('refs/runtime/ref/Builder__MainView.png')
const imgdiff = resolve('target/release/imgdiff.exe')
const capture = resolve('scripts/capture_stage.mjs')

const url =
  `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
const evalExpr = `(async()=>{const s=window.__reaShell;if(!s)return JSON.stringify({error:'NO_SHELL'});const v=await s.dispatch('validate');const main=document.querySelector('.shell-stage canvas');const click=(c,x,y)=>c.dispatchEvent(new PointerEvent('pointerdown',{clientX:c.getBoundingClientRect().left+x,clientY:c.getBoundingClientRect().top+y,bubbles:true}));click(main,15,10);await new Promise(x=>setTimeout(x,900));const menu=s.lastMenu?.command||null;const menuLabel=s.lastMenu?.label||null;let popupCommand=null,popupClosed=false;const pop=document.querySelector('.shell-popup canvas');if(pop){const it=(pop.__scene||[]).find(x=>x.kind==='text'&&x.text==='New Project');if(it)click(pop,it.x+4,it.y+4);else click(pop,25,33);await new Promise(x=>setTimeout(x,180));popupCommand=s.lastCommand?.name;popupClosed=!document.querySelector('.shell-popup canvas')}const help=(main.__scene||[]).find(x=>String(x.component||'').includes('MenuBarItem')&&String(x.text||'').trim()==='Help');if(help)click(main,help.x+4,help.y+4);await new Promise(x=>setTimeout(x,900));const helpPop=document.querySelector('.shell-popup canvas');let aboutOpened=false,aboutClosed=false;if(helpPop){for(let i=0;i<40&&!((helpPop.__scene||[]).some(x=>String(x.text||'').includes('About')));i++)await new Promise(x=>setTimeout(x,100));const aboutItem=(helpPop.__scene||[]).find(x=>String(x.text||'').includes('About'));if(aboutItem)click(helpPop,aboutItem.x+4,aboutItem.y+4);else click(helpPop,25,12);for(let i=0;i<40&&!s.about;i++)await new Promise(x=>setTimeout(x,100));aboutOpened=!!s.about;window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));for(let i=0;i<40&&s.about;i++)await new Promise(x=>setTimeout(x,100));aboutClosed=!s.about}click(main,316,35);for(let i=0;i<40&&s.lastCommand?.name!=='toolbar.save';i++)await new Promise(x=>setTimeout(x,100));return JSON.stringify({ready:s.ready,w:main.width,h:main.height,menu,menuLabel,popupCommand,popupClosed,aboutOpened,aboutClosed,last:s.lastCommand?.name,hit:s.lastHit?.owner?.name,raw:s.lastHit?.raw?.name,validate:!!v})})()`
const cap = spawnSync(process.execPath, [capture, '--out', out, '--canvas-data', '--wait', '8000', '--eval', evalExpr, '--url', url], {
  encoding: 'utf8',
  timeout: 180_000,
})
if (cap.status !== 0) {
  console.error(cap.stderr || cap.stdout)
  process.exit(cap.status ?? 1)
}
const evalLine = (cap.stdout || '').split('\n').find((l) => l.startsWith('EVAL '))
if (!evalLine) {
  console.error('没有 EVAL 结果：', cap.stdout)
  process.exit(1)
}
const raw = JSON.parse(evalLine.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
if (!got.ready || got.w !== 1200 || got.h !== 800 || got.last !== 'toolbar.save' || got.hit !== 'tbSave' || got.menu !== 'menu.file' || got.menuLabel !== 'File' || got.popupCommand !== 'menu.file.newProject' || !got.popupClosed || !got.aboutOpened || !got.aboutClosed) {
  console.error('shell bus 失败：', got)
  process.exit(1)
}
if (!existsSync(ref)) {
  console.error(`缺少官方参考图 ${ref}`)
  process.exit(2)
}
const diff = spawnSync(imgdiff, ['--a', ref, '--b', out], { encoding: 'utf8' })
const ratio = Number((diff.stdout.match(/"diff_ratio"\s*:\s*([0-9.]+)/) || [])[1])
const px = Number((diff.stdout.match(/"diff_pixels"\s*:\s*([0-9]+)/) || [])[1])
if (!Number.isFinite(ratio) || ratio > 0.005) {
  console.error(`MainView 像素失败：${px}px / ${(ratio * 100).toFixed(3)}%`)
  process.exit(1)
}
console.log(JSON.stringify({ ok: true, w: got.w, h: got.h, menu: got.menu, popupCommand: got.popupCommand, aboutOpened: got.aboutOpened, aboutClosed: got.aboutClosed, last: got.last, hit: got.hit, raw: got.raw, diffPixels: px, ratio }))
