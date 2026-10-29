#!/usr/bin/env node
/**
 * 过渡 Sound 动作验收：`<transition><item type="Sound" sound="ui://…" volume="0.5"/>`
 * 应只播放一次、音量正确、停止过渡时 pause。
 *
 *   REA_BASE=http://127.0.0.1:7879 node scripts/transition_sound_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'
const ROOT = 'C:/Temp/rea-sound-smoke'
const CAPTURE = join(resolve('.'), 'scripts/capture_stage.mjs')

rmSync(ROOT, { recursive: true, force: true })
mkdirSync(join(ROOT, 'assets/P'), { recursive: true })
writeFileSync(join(ROOT, 'assets/P/beep.wav'), Buffer.alloc(64))
writeFileSync(
  join(ROOT, 'assets/P/package.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<packageDescription id="sndpkg01">
  <resources>
    <sound id="snd00001" name="beep.wav" path="/" exported="true"/>
    <component id="cmp00001" name="SoundComp.xml" path="/" exported="true"/>
  </resources>
</packageDescription>
`,
)
writeFileSync(
  join(ROOT, 'assets/P/SoundComp.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="20,20">
  <transition name="t0">
    <item time="0" type="Sound" sound="ui://sndpkg01snd00001" volume="0.5"/>
  </transition>
  <displayList>
    <graph id="n0" name="bg" xy="0,0" size="20,20" type="rect" fillColor="#3f3f3f" lineColor="#ffffff"/>
  </displayList>
</component>
`,
)

const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=SoundComp.xml&flat=1&scale=1`
const evalCode = `(async()=>{
  window.__snd={plays:0,paused:0,vol:null,src:null};
  window.Audio=class{
    constructor(src){window.__snd.src=src}
    set volume(v){window.__snd.vol=v}
    get volume(){return window.__snd.vol}
    play(){window.__snd.plays++;return Promise.resolve()}
    pause(){window.__snd.paused++}
  };
  const btn=[...document.querySelectorAll('.page-btn')].find(x=>x.textContent.trim()==='t0');
  if(!btn) return {error:'no t0'};
  btn.click();
  await new Promise(r=>setTimeout(r,250));
  const c=document.querySelector('.canvas-box canvas');
  const before={...window.__snd,dataset:c?.dataset.transitionSound??null,transition:c?.dataset.transition??null};
  [...document.querySelectorAll('.page-btn')].find(x=>x.textContent.trim()==='停止').click();
  await new Promise(r=>setTimeout(r,100));
  return {before,paused:window.__snd.paused};
})()`
const r = spawnSync(
  process.execPath,
  [CAPTURE, '--out', 'C:/Temp/rea-sound-smoke.png', '--canvas-data', '--url', url, '--key', 'P/SoundComp.xml', '--eval', evalCode],
  { encoding: 'utf8', timeout: 180000 },
)
if (r.status !== 0 || !existsSync('C:/Temp/rea-sound-smoke.png')) {
  console.error(r.stdout, r.stderr)
  process.exit(1)
}
const line = (r.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) {
  console.error(r.stdout)
  process.exit(1)
}
const out = JSON.parse(line.slice(5))
const b = out.before
if (b.plays !== 1) throw new Error(`Sound 应只播一次，实际 ${b.plays}`)
if (b.vol !== 0.5) throw new Error(`volume 应为 0.5，实际 ${b.vol}`)
if (!String(b.src).includes('/api/asset')) throw new Error(`音效 URL 不对：${b.src}`)
if (b.dataset !== '1') throw new Error(`transitionSound 应为 1，实际 ${b.dataset}`)
if (out.paused < 1) throw new Error('停止过渡时没有 pause 音频')
console.log(`PASS transition sound: plays=1, volume=${b.vol}, stop pauses=${out.paused}`)