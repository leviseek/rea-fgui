#!/usr/bin/env node
/**
 * 过渡剩余动作验收：Text / Icon / Pivot / Rotation / Shake / Skew / ColorFilter / Animation。
 * Text、Icon 有可见效果；Pivot+Rotation 改变 AABB；Shake 抖动后归位。
 * Skew/ColorFilter/Animation 目前只写属性（官方 CC 运行时的 Skew/ColorFilter 也是 no-op，
 * Animation 需要 movieclip 画布渲染），这里用 dataset.transitionActions 验证已识别。
 *
 *   REA_BASE=http://127.0.0.1:7879 node scripts/transition_actions_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'
const ROOT = 'C:/Temp/rea-transition-actions'
const CAPTURE = join(resolve('.'), 'scripts/capture_stage.mjs')
const RED =
  'iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAYAAAAf8/9hAAAAJUlEQVR4nGO8Y2Pzn4ECwESJ5lEDIICJgULANGoAw6gBDJQbAACwwwJz5lS0eAAAAABJRU5ErkJggg=='
const BLUE =
  'iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAYAAAAf8/9hAAAAJUlEQVR4nGO0qbjzn4ECwESJ5lEDIICJgULANGoAw6gBDJQbAACi2gKvf2qc0wAAAABJRU5ErkJggg=='

rmSync(ROOT, { recursive: true, force: true })
mkdirSync(join(ROOT, 'assets/P'), { recursive: true })
writeFileSync(join(ROOT, 'assets/P/red.png'), Buffer.from(RED, 'base64'))
writeFileSync(join(ROOT, 'assets/P/blue.png'), Buffer.from(BLUE, 'base64'))
writeFileSync(
  join(ROOT, 'assets/P/package.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<packageDescription id="trpkg001">
  <resources>
    <image id="img00001" name="red.png" path="/" width="16" height="16"/>
    <image id="img00002" name="blue.png" path="/" width="16" height="16"/>
    <component id="cmp00001" name="Actions.xml" path="/" exported="true"/>
    <component id="cmp00002" name="Chip.xml" path="/"/>
  </resources>
</packageDescription>
`,
)
writeFileSync(
  join(ROOT, 'assets/P/Chip.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="80,20" extention="Button">
  <displayList>
    <text id="c0" name="title" xy="0,0" size="60,20" text="A" fontSize="12" color="#ffffff"/>
    <loader id="c1" name="icon" xy="60,0" size="16,16" url="ui://trpkg001img00001"/>
  </displayList>
  <Button/>
</component>
`,
)
writeFileSync(
  join(ROOT, 'assets/P/Actions.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="160,120">
  <transition name="tAll">
    <item time="0" type="Text" target="n0" value="B"/>
    <item time="0" type="Icon" target="n1" value="ui://trpkg001img00002"/>
    <item time="0" type="Pivot" target="n2" startValue="0,0" endValue="1,1" tween="true" duration="20" ease="Linear"/>
    <item time="0" type="Rotation" target="n2" startValue="0" endValue="90" tween="true" duration="20" ease="Linear"/>
    <item time="0" type="Shake" target="n3" value="10,0.5"/>
    <item time="0" type="Skew" target="n3" value="0,0"/>
    <item time="0" type="ColorFilter" target="n3" value="1,0.5,0.5,1"/>
    <item time="0" type="Animation" target="n3" value="1,p"/>
    <item time="0" type="Text" target="n4" value="C"/>
    <item time="0" type="Icon" target="n4" value="ui://trpkg001img00002"/>
  </transition>
  <displayList>
    <text id="n0" name="text" xy="10,10" size="100,20" text="A" fontSize="12" color="#ffffff"/>
    <loader id="n1" name="icon" xy="10,40" size="20,20" url="ui://trpkg001img00001" align="center" vAlign="middle"/>
    <image id="n2" name="spin" xy="80,10" size="20,20" src="img00001"/>
    <image id="n3" name="shake" xy="80,50" size="20,20" src="img00001"/>
    <component id="n4" name="chip" xy="10,95" size="80,20" src="Chip.xml">
      <Button title="A" icon="ui://trpkg001img00001"/>
    </component>
  </displayList>
</component>
`,
)

const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Actions.xml&flat=1&scale=1`
const evalCode = `(async()=>{
  const cv=()=>document.querySelector('.canvas-box canvas')
  const hash=(x,y,w,h)=>{const g=cv().getContext('2d');const d=g.getImageData(x,y,w,h).data;let hsh=2166136261;for(let i=0;i<d.length;i++){hsh^=d[i];hsh=Math.imul(hsh,16777619)}return hsh>>>0}
  const pos=(id)=>{const s=(window.__reaScene||[]).find(x=>x.id===id);return s?{x:s.x,y:s.y,w:s.w,h:s.h}:null}
  const snap=()=>({text:hash(8,8,120,24),icon:hash(8,38,24,24),chip:hash(8,93,90,26),n2:pos('n2'),n3:pos('n3')})
  const before=snap()
  const b=[...document.querySelectorAll('.page-btn')].find(x=>x.textContent.trim().startsWith('tAll'))
  if(!b) return {error:'no tAll'}
  b.click()
  await new Promise(r=>setTimeout(r,150))
  const c=cv()
  const during={...snap(),actions:c?.dataset.transitionActions??null}
  ;[...document.querySelectorAll('.page-btn')].find(x=>x.textContent.trim()==='停止').click()
  await new Promise(r=>setTimeout(r,120))
  return {before,during,after:snap()}
})()`
const r = spawnSync(
  process.execPath,
  [CAPTURE, '--out', 'C:/Temp/rea-transition-actions.png', '--canvas-data', '--url', url, '--key', 'P/Actions.xml', '--eval', evalCode],
  { encoding: 'utf8', timeout: 180000 },
)
if (r.status !== 0 || !existsSync('C:/Temp/rea-transition-actions.png')) {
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
const d = out.during
for (const type of [
  'text',
  'icon',
  'pivot',
  'rotation',
  'shake',
  'skew',
  'colorfilter',
  'animation',
]) {
  if (!String(d.actions || '').split(',').includes(type)) {
    throw new Error(`transitionActions 缺 ${type}: ${d.actions}`)
  }
}
if (d.text === out.before.text) throw new Error('Text 动作没有改变文本像素')
if (out.after.text !== out.before.text) throw new Error('停止后文本没有恢复')
if (d.icon === out.before.icon) throw new Error('Icon 动作没有改变图标像素')
if (out.after.icon !== out.before.icon) throw new Error('停止后图标没有恢复')
if (d.chip === out.before.chip) throw new Error('Text/Icon 没有作用到组件实例的 title/icon')
if (out.after.chip !== out.before.chip) throw new Error('停止后组件实例没有恢复')
const moved = (a, b) => a && b && (a.x !== b.x || a.y !== b.y || a.w !== b.w || a.h !== b.h)
if (!moved(out.before.n2, d.n2)) throw new Error('Pivot/Rotation 没有移动 n2 的 AABB')
if (out.after.n2 && out.before.n2 && (out.after.n2.x !== out.before.n2.x || out.after.n2.y !== out.before.n2.y)) {
  throw new Error('停止后 n2 没有恢复')
}
if (!moved(out.before.n3, d.n3)) throw new Error('Shake 没有移动 n3')
if (out.after.n3 && out.before.n3 && (out.after.n3.x !== out.before.n3.x || out.after.n3.y !== out.before.n3.y)) {
  throw new Error('停止后 n3 没有恢复')
}
console.log(`PASS transition actions: ${d.actions}; text/icon/component changed, n2/n3 moved and restored`)