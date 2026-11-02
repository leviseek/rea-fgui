#!/usr/bin/env node
/**
 * 过渡 Transition 动作验收：外层过渡在指定时间播放目标子组件自己的过渡。
 * 外层 Outer 的 tOuter 含 `<item type="Transition" target="inner1" value="tInner"/>`；
 * Inner 的 tInner 把白块 alpha 从 1 降到 0。
 *
 *   REA_BASE=http://127.0.0.1:7879 node scripts/transition_nested_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'
const ROOT = 'C:/Temp/rea-nested-transition'
const CAPTURE = join(resolve('.'), 'scripts/capture_stage.mjs')

rmSync(ROOT, { recursive: true, force: true })
mkdirSync(join(ROOT, 'assets/P'), { recursive: true })
writeFileSync(join(ROOT, 'assets/P/beep.wav'), Buffer.alloc(64))
writeFileSync(
  join(ROOT, 'assets/P/package.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<packageDescription id="nstpkg01">
  <resources>
    <sound id="snd00001" name="beep.wav" path="/" exported="true"/>
    <component id="cmpleaf" name="Leaf.xml" path="/" exported="true"/>
    <component id="cmpinner" name="Inner.xml" path="/" exported="true"/>
    <component id="cmpouter" name="Outer.xml" path="/" exported="true"/>
  </resources>
</packageDescription>
`,
)
writeFileSync(
  join(ROOT, 'assets/P/Leaf.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="40,20">
  <transition name="tLeaf">
    <item time="0" type="Alpha" target="n0" startValue="1" endValue="0" tween="true" duration="20" ease="Linear"/>
  </transition>
  <displayList>
    <graph id="n0" name="n0" xy="0,0" size="40,20" type="rect" fillColor="#ffffffff" lineSize="0"/>
  </displayList>
</component>
`,
)
writeFileSync(
  join(ROOT, 'assets/P/Inner.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="40,20">
  <transition name="tInner">
    <item time="0" type="Transition" target="leaf1" value="tLeaf"/>
    <item time="0" type="Sound" sound="ui://nstpkg01snd00001" volume="0.3"/>
  </transition>
  <displayList>
    <component id="leaf1" name="leaf1" src="cmpleaf" fileName="Leaf.xml" xy="0,0"/>
  </displayList>
</component>
`,
)
writeFileSync(
  join(ROOT, 'assets/P/Outer.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="40,20">
  <transition name="tOuter">
    <item time="0" type="Transition" target="inner1" value="tInner"/>
  </transition>
  <displayList>
    <component id="inner1" name="inner1" src="cmpinner" fileName="Inner.xml" xy="0,0"/>
  </displayList>
</component>
`,
)

const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Outer.xml&flat=1&scale=1`
const evalCode = `(async()=>{
  window.__nestedSnd={plays:0,vol:null,src:null};
  window.Audio=class{
    constructor(src){window.__nestedSnd.src=src}
    set volume(v){window.__nestedSnd.vol=v}
    get volume(){return window.__nestedSnd.vol}
    play(){window.__nestedSnd.plays++;return Promise.resolve()}
    pause(){}
  };
  const cv=()=>document.querySelector('.canvas-box canvas');
  const alpha=()=>{const c=cv();const g=c.getContext('2d');return g.getImageData(c.width>>1,c.height>>1,1,1).data[3]};
  const before=alpha();
  const btn=[...document.querySelectorAll('.page-btn')].find(x=>x.textContent.trim().startsWith('tOuter'));
  if(!btn) return {error:'no tOuter'};
  btn.click();
  await new Promise(r=>setTimeout(r,450));
  const c=cv();
  const during={alpha:alpha(),transition:c?.dataset.transition??null,nested:c?.dataset.transitionNested??null};
  [...document.querySelectorAll('.page-btn')].find(x=>x.textContent.trim()==='停止').click();
  await new Promise(r=>setTimeout(r,120));
  return {before,during,after:alpha(),sound:{...window.__nestedSnd}};
})()`
const r = spawnSync(
  process.execPath,
  [CAPTURE, '--out', 'C:/Temp/rea-nested-transition.png', '--canvas-data', '--url', url, '--key', 'P/Outer.xml', '--eval', evalCode],
  { encoding: 'utf8', timeout: 180000 },
)
if (r.status !== 0 || !existsSync('C:/Temp/rea-nested-transition.png')) {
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
if (out.before < 200) throw new Error(`起始 alpha 应接近不透明，实际 ${out.before}`)
if (out.during.nested !== '2') throw new Error(`未识别到两层嵌套过渡：${JSON.stringify(out.during)}`)
if (!String(out.during.transition || '').startsWith('tOuter')) {
  throw new Error(`外层过渡没有成为当前过渡：${JSON.stringify(out.during)}`)
}
if (out.during.alpha > 60) throw new Error(`子过渡没有把 alpha 降下来：${out.during.alpha}`)
if (out.after < 200) throw new Error(`停止后 alpha 没有恢复：${out.after}`)
if (out.sound.plays !== 1) throw new Error(`子过渡 Sound 应只播一次，实际 ${out.sound.plays}`)
if (out.sound.vol !== 0.3) throw new Error(`子过渡 Sound 音量应为 0.3，实际 ${out.sound.vol}`)
console.log(
  `PASS transition nested(2 levels): alpha ${out.before} → ${out.during.alpha} → ${out.after}, ` +
    `transition=${out.during.transition}, nested=${out.during.nested}, sound=${out.sound.plays}`,
)