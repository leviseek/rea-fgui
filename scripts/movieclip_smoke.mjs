#!/usr/bin/env node
/**
 * movieclip 预览验收：Builder/loading.jta 打开后能播放、暂停、逐帧、调速。
 *
 *   REA_BASE=http://127.0.0.1:7879 node scripts/movieclip_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { join, resolve } from 'node:path'

const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'
const PROJECT = process.env.REA_PROJECT || 'C:/Temp/fgui-baseline2'
const CAPTURE = join(resolve('.'), 'scripts/capture_stage.mjs')
const URL = `${BASE}/?project=${encodeURIComponent(PROJECT)}&package=Builder&component=MainView.xml&flat=1&scale=1`

const evalCode = `(async()=>{
  const q=(s)=>document.querySelector(s);
  const frame=()=>{const t=q('.mc-frame')?.textContent.trim()||'';const [i,n]=t.split('/').map(Number);return {i,n,text:t}};
  const item=[...document.querySelectorAll('.comp')].find(x=>x.getAttribute('title')==='loading.jta'||x.textContent.trim()==='loading.jta');
  if(!item) return {error:'no loading.jta'};
  item.click();
  await new Promise(r=>setTimeout(r,500));
  const img=q('.movieclip-card img');
  if(!q('.movieclip-card')) return {error:'no modal'};
  const first=frame();
  const firstSrc=img?.getAttribute('src')||'';
  const controls=[...document.querySelectorAll('.movieclip-controls .page-btn')];
  const play=controls.find(x=>x.textContent.trim()==='播放');
  play?.click();
  await new Promise(r=>setTimeout(r,450));
  const playing=frame();
  const pauseLabel=[...document.querySelectorAll('.movieclip-controls .page-btn')].map(x=>x.textContent.trim());
  const pause=controls.find(x=>x.textContent.trim()==='暂停');
  pause?.click();
  await new Promise(r=>setTimeout(r,120));
  const pausedA=frame();
  await new Promise(r=>setTimeout(r,300));
  const pausedB=frame();
  const next=controls.find(x=>x.getAttribute('title')?.includes('下一帧'));
  next?.click();
  await new Promise(r=>setTimeout(r,100));
  const stepped=frame();
  const speed=q('.mc-speed');
  speed.value='2';
  speed.dispatchEvent(new Event('change',{bubbles:true}));
  const speedNow=q('.mc-speed')?.value;
  const src2=q('.movieclip-card img')?.getAttribute('src')||'';
  q('.movieclip-card .page-btn[class*="page-btn"]:last-child')?.click();
  return {first,playing,pausedA,pausedB,stepped,speedNow,firstSrc,src2,pauseLabel,closed:!q('.movieclip-card')};
})()`

const r = spawnSync(
  process.execPath,
  [CAPTURE, '--out', 'C:/Temp/rea-movieclip-smoke.png', '--url', URL, '--selector', 'canvas', '--eval', evalCode],
  { encoding: 'utf8', timeout: 180000 },
)
if (r.status !== 0 || !existsSync('C:/Temp/rea-movieclip-smoke.png')) {
  console.error(r.stdout, r.stderr)
  process.exit(1)
}
const line = (r.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) {
  console.error(r.stdout)
  process.exit(1)
}
const out = JSON.parse(line.slice(5))
if (out.error) throw new Error(out.error)
if (!out.first?.n || out.first.n < 2) throw new Error(`帧数异常：${JSON.stringify(out.first)}`)
if (out.playing.i === out.first.i) throw new Error(`播放后帧号没有前进：${JSON.stringify(out.playing)}`)
if (!out.pauseLabel.includes('暂停')) throw new Error(`播放中按钮没有变成暂停：${out.pauseLabel}`)
if (out.pausedB.i !== out.pausedA.i) throw new Error(`暂停后帧号仍在变：${out.pausedA.i} → ${out.pausedB.i}`)
if (out.stepped.i !== (out.pausedB.i + 1) % out.first.n) {
  throw new Error(`下一帧不对：${out.pausedB.i} → ${out.stepped.i}`)
}
if (out.speedNow !== '2') throw new Error(`调速没有生效：${out.speedNow}`)
if (!/^(data:image\/png;base64,|.*\/api\/(movieclip|asset))/i.test(String(out.firstSrc))) {
  throw new Error(`帧图片 URL 不对：${String(out.firstSrc).slice(0, 60)}`)
}
console.log(
  `PASS movieclip: ${out.first.text} → play ${out.playing.text} → pause ${out.pausedB.text} → next ${out.stepped.text}, speed=${out.speedNow}`,
)