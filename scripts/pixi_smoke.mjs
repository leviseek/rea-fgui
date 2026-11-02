#!/usr/bin/env node
/**
 * PixiJS 后端（实验）验收：
 *   1) 图片：Pixi 渲染出现，且与 Canvas2D 的差异 ≤ 3%（缩放图片的透明边缘采样差）；
 *   2) 9grid（Basic/WindowFrame）与字模文字（Basic/TextButton）：与 Canvas2D 逐像素一致；
 *   3) 未覆盖类型（movieclip）：明确回退 Canvas2D，主画布可见。
 *
 * 需要先在 7879/7881 起 fgui-http（--static apps/viewer/dist）与 Chrome。
 *   REA_BASE=http://127.0.0.1:7881 node scripts/pixi_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'
const ROOT = resolve('.')
const PROJECT = 'C:/Temp/rea-pixi-smoke'
const BASELINE = process.env.REA_BASELINE || 'C:/Temp/fgui-baseline2'
const TMP = 'C:/Temp/rea-pixi-smoke-out'
const CAPTURE = join(ROOT, 'scripts/capture_stage.mjs')
const IMGDIFF = join(ROOT, 'target/release/imgdiff.exe')

rmSync(PROJECT, { recursive: true, force: true })
rmSync(TMP, { recursive: true, force: true })
mkdirSync(join(PROJECT, 'assets/P'), { recursive: true })
mkdirSync(TMP, { recursive: true })

// 找一张真实 png 当图标（downscale 到 16×16，边缘会有半透明采样差）。
function findPng(dir) {
  const stack = [dir]
  while (stack.length) {
    const d = stack.pop()
    for (const e of readdirSync(d, { withFileTypes: true })) {
      const p = join(d, e.name)
      if (e.isDirectory()) stack.push(p)
      else if (e.name.toLowerCase().endsWith('.png')) return p
    }
  }
  return null
}
const png = findPng(join(BASELINE, 'assets'))
if (!png) throw new Error(`找不到基线图片：${BASELINE}`)
copyFileSync(png, join(PROJECT, 'assets/P/icon.png'))
writeFileSync(
  join(PROJECT, 'assets/P/icon.svg'),
  `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">
  <path d="M2 2h5v5H2z" fill="#e8b34a"/>
  <path d="M9 9h5v5H9z" fill="#68baba" opacity="0.75"/>
  <circle cx="11.5" cy="4.5" r="3.5" fill="none" stroke="#ffffff" stroke-width="1.5"/>
</svg>
`,
)
writeFileSync(
  join(PROJECT, 'assets/P/package.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<packageDescription id="pixismoke">
  <resources>
    <image id="img00001" name="icon.png" path="/" width="16" height="16"/>
    <image id="svg00001" name="icon.svg" path="/" width="16" height="16"/>
    <component id="cmp00001" name="ImageOnly.xml" path="/" exported="true"/>
    <component id="cmp00002" name="TextOnly.xml" path="/" exported="true"/>
    <component id="cmp00003" name="SvgOnly.xml" path="/" exported="true"/>
    <component id="cmp00004" name="MovieclipOnly.xml" path="/" exported="true"/>
    <component id="cmp00005" name="ShapesOnly.xml" path="/" exported="true"/>
    <component id="cmp00006" name="ClippedText.xml" path="/" exported="true"/>
    <component id="cmp00007" name="EmptyOnly.xml" path="/" exported="true"/>
  </resources>
</packageDescription>
`,
)
writeFileSync(
  join(PROJECT, 'assets/P/ImageOnly.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="40,40">
  <displayList>
    <image id="n0_img" name="icon" xy="4,4" size="16,16" src="img00001"/>
    <image id="n1_img" name="icon2" xy="22,18" size="16,16" src="img00001"/>
  </displayList>
</component>
`,
)
writeFileSync(
  join(PROJECT, 'assets/P/TextOnly.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="120,40">
  <displayList>
    <text id="n0_t" name="t" xy="4,4" size="100,20" text="Pixi 文本" fontSize="14" color="#ffffff"/>
  </displayList>
</component>
`,
)
writeFileSync(
  join(PROJECT, 'assets/P/ShapesOnly.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="80,40">
  <displayList>
    <graph id="s1" name="ellipse" xy="4,4" size="20,20" type="eclipse" lineColor="#ffffffff" fillColor="#80202020" lineSize="2"/>
    <graph id="s2" name="polygon" xy="30,4" size="40,30" type="polygon" lineColor="#ff68baba" lineSize="1" fillColor="#604a90d0" points="0,30,20,0,40,30"/>
  </displayList>
</component>
`,
)
writeFileSync(
  join(PROJECT, 'assets/P/ClippedText.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="80,20">
  <displayList>
    <text id="t" name="t" xy="4,2" size="12,16" text="ClippedTitle" fontSize="12" color="#ffffff" singleLine="true" autoSize="none"/>
  </displayList>
</component>
`,
)
writeFileSync(
  join(PROJECT, 'assets/P/EmptyOnly.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="40,20">
  <displayList/>
</component>
`,
)
writeFileSync(
  join(PROJECT, 'assets/P/MovieclipOnly.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="80,40">
  <displayList>
    <movieclip id="n0_mc" name="mc" xy="4,4" size="32,32" src="mc00001"/>
  </displayList>
</component>
`,
)
writeFileSync(
  join(PROJECT, 'assets/P/SvgOnly.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="80,40">
  <displayList>
    <image id="n0_svg" name="icon" fileName="icon.svg" xy="4,4" size="16,16" src="svg00001"/>
    <image id="n1_svg" name="icon2" fileName="icon.svg" xy="28,8" size="24,24" src="svg00001"/>
  </displayList>
</component>
`,
)

function capture(out, url, selector, evalCode) {
  const args = [CAPTURE, '--out', out, '--url', url, '--selector', selector]
  if (evalCode) args.push('--eval', evalCode)
  const r = spawnSync(process.execPath, args, { encoding: 'utf8', timeout: 180000 })
  if (r.status !== 0 || !existsSync(out)) throw new Error(`capture failed: ${r.stdout}\n${r.stderr}`)
  const lines = r.stdout.trim().split(/\r?\n/)
  const ev = lines.find((l) => l.startsWith('EVAL '))
  return ev ? JSON.parse(ev.slice(5)) : null
}

function diff(a, b) {
  const r = spawnSync(IMGDIFF, ['--a', a, '--b', b, '--bg', '202020'], { encoding: 'utf8' })
  if (r.status !== 0) throw new Error(`imgdiff failed: ${r.stderr}`)
  return JSON.parse(r.stdout)
}

const q = (o) =>
  new URLSearchParams({ project: PROJECT, package: 'P', flat: '1', scale: '1', renderer: 'pixi', ...o })

const c2d = join(TMP, 'image-c2d.png')
const gl = join(TMP, 'image-gl.png')
capture(c2d, `${BASE}/?${q({ component: 'ImageOnly.xml', renderer: '' })}`, 'canvas')
const imgState = capture(
  gl,
  `${BASE}/?${q({ component: 'ImageOnly.xml' })}`,
  '.pixi-canvas',
  `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer, items: document.querySelector('.pixi-canvas')?.dataset.items } })()`,
)
if (imgState?.renderer !== 'pixi' || imgState?.items !== '2') {
  throw new Error(`图片场景没有走 Pixi：${JSON.stringify(imgState)}`)
}
const imgDiff = diff(c2d, gl)
if (imgDiff.diff_ratio > 0.03) {
  throw new Error(`图片场景 Pixi/Canvas 差异 ${(imgDiff.diff_ratio * 100).toFixed(2)}% > 3%`)
}
console.log(`image ok: pixi items=2, diff ${(imgDiff.diff_ratio * 100).toFixed(2)}%`)

// 默认棋盘背景：Pixi 也要画与 Canvas2D 相同的 8px 棋盘（不能只剩页面底色）。
{
  const bq = new URLSearchParams({
    project: PROJECT,
    package: 'P',
    component: 'ImageOnly.xml',
    scale: '1',
  })
  const bgC2d = join(TMP, 'bg-c2d.png')
  const bgGl = join(TMP, 'bg-gl.png')
  capture(bgC2d, `${BASE}/?${bq}`, 'canvas')
  bq.set('renderer', 'pixi')
  const bgState = capture(
    bgGl,
    `${BASE}/?${bq}`,
    '.pixi-canvas',
    `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer } })()`,
  )
  if (bgState?.renderer !== 'pixi') throw new Error(`棋盘背景没有走 Pixi：${JSON.stringify(bgState)}`)
  const bgDiff = diff(bgC2d, bgGl)
  if (bgDiff.diff_ratio > 0.005) {
    throw new Error(`棋盘背景 Pixi/Canvas 差异 ${(bgDiff.diff_ratio * 100).toFixed(3)}% > 0.5%`)
  }
  console.log(`background ok: checker diff ${(bgDiff.diff_ratio * 100).toFixed(3)}%`)
}

// 显式 bg 底色：Pixi 用 renderer 背景色铺满，与 Canvas2D 的 fillRect 一致。
{
  const cq = new URLSearchParams({
    project: PROJECT,
    package: 'P',
    component: 'ImageOnly.xml',
    flat: '1',
    bg: '335577',
    scale: '1',
  })
  const colorC2d = join(TMP, 'bgcolor-c2d.png')
  const colorGl = join(TMP, 'bgcolor-gl.png')
  capture(colorC2d, `${BASE}/?${cq}`, 'canvas')
  cq.set('renderer', 'pixi')
  const colorState = capture(
    colorGl,
    `${BASE}/?${cq}`,
    '.pixi-canvas',
    `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer } })()`,
  )
  if (colorState?.renderer !== 'pixi') throw new Error(`bg 底色没有走 Pixi：${JSON.stringify(colorState)}`)
  const colorDiff = diff(colorC2d, colorGl)
  // 图标透明边缘在纯色底上会有少量预乘差异；底色缺失时会是整屏差异（>50%）。
  if (colorDiff.diff_ratio > 0.01) {
    throw new Error(`bg 底色 Pixi/Canvas 差异 ${(colorDiff.diff_ratio * 100).toFixed(3)}% > 1%`)
  }
  console.log(`bg color ok: diff ${(colorDiff.diff_ratio * 100).toFixed(3)}%`)
}

const textState = capture(
  join(TMP, 'text-gl.png'),
  `${BASE}/?${q({ component: 'TextOnly.xml' })}`,
  '.pixi-canvas',
  `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer, items: document.querySelector('.pixi-canvas')?.dataset.items } })()`,
)
if (textState?.renderer !== 'pixi' || Number(textState?.items) < 1) {
  throw new Error(`文字场景没有走 Pixi：${JSON.stringify(textState)}`)
}
console.log(`text ok: pixi 渲染 ${textState.items} 项（字模 op）`)

// SVG：Pixi 必须录制 Canvas2D 实际使用的超采样画布，而不是直接上传原始 SVG。
const svgC2d = join(TMP, 'svg-c2d.png')
const svgGl = join(TMP, 'svg-gl.png')
capture(svgC2d, `${BASE}/?${q({ component: 'SvgOnly.xml', renderer: '' })}`, 'canvas')
const svgState = capture(
  svgGl,
  `${BASE}/?${q({ component: 'SvgOnly.xml' })}`,
  '.pixi-canvas',
  `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer, items: document.querySelector('.pixi-canvas')?.dataset.items } })()`,
)
if (svgState?.renderer !== 'pixi' || svgState?.items !== '2') {
  throw new Error(`SVG 场景没有走 Pixi：${JSON.stringify(svgState)}`)
}
const svgDiff = diff(svgC2d, svgGl)
if (svgDiff.diff_ratio > 0.005) {
  throw new Error(`SVG Pixi/Canvas 差异 ${(svgDiff.diff_ratio * 100).toFixed(3)}% > 0.5%`)
}
console.log(`svg ok: pixi items=2, diff ${(svgDiff.diff_ratio * 100).toFixed(3)}%`)

if (!existsSync(BASELINE)) {
  console.log('SKIP 9grid/fallback：没有基线工程')
  console.log('PASS pixi smoke（fixture 部分）')
  process.exit(0)
}
const wfParams = new URLSearchParams({
  project: BASELINE,
  package: 'Basic',
  component: 'WindowFrame.xml',
  flat: '1',
  scale: '1',
})
const wfC2d = join(TMP, 'wf-c2d.png')
const wfGl = join(TMP, 'wf-gl.png')
capture(wfC2d, `${BASE}/?${wfParams}`, 'canvas')
wfParams.set('renderer', 'pixi')
const wfState = capture(
  wfGl,
  `${BASE}/?${wfParams}`,
  '.pixi-canvas',
  `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer, items: document.querySelector('.pixi-canvas')?.dataset.items } })()`,
)
if (wfState?.renderer !== 'pixi') throw new Error(`WindowFrame 没有走 Pixi：${JSON.stringify(wfState)}`)
const wfDiff = diff(wfC2d, wfGl)
if (wfDiff.diff_ratio > 0.005) {
  throw new Error(`WindowFrame Pixi/Canvas 差异 ${(wfDiff.diff_ratio * 100).toFixed(3)}% > 0.5%`)
}
console.log(`9grid ok: WindowFrame items=${wfState.items}, diff ${(wfDiff.diff_ratio * 100).toFixed(3)}%`)

const tbParams = new URLSearchParams({
  project: BASELINE,
  package: 'Basic',
  component: 'TextButton.xml',
  flat: '1',
  scale: '1',
})
const tbC2d = join(TMP, 'tb-c2d.png')
const tbGl = join(TMP, 'tb-gl.png')
capture(tbC2d, `${BASE}/?${tbParams}`, 'canvas')
tbParams.set('renderer', 'pixi')
const tbState = capture(
  tbGl,
  `${BASE}/?${tbParams}`,
  '.pixi-canvas',
  `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer } })()`,
)
if (tbState?.renderer !== 'pixi') throw new Error(`TextButton 没有走 Pixi：${JSON.stringify(tbState)}`)
const tbDiff = diff(tbC2d, tbGl)
if (tbDiff.diff_ratio > 0.005) {
  throw new Error(`TextButton 字模文字 Pixi/Canvas 差异 ${(tbDiff.diff_ratio * 100).toFixed(3)}% > 0.5%`)
}
console.log(`glyph text ok: TextButton diff ${(tbDiff.diff_ratio * 100).toFixed(3)}%`)

// list：StartScene 的 recentList（4 个 XML item、overflow=hidden），设计态还有占位字。
// 设计/运行时都要走 Pixi，且与 Canvas2D 的差异 ≤0.5%（logo 半透明边与 1px 硬边是 GPU AA）。
for (const runtime of [false, true]) {
  const listParams = new URLSearchParams({
    project: BASELINE,
    package: 'Builder',
    component: 'StartScene.xml',
    flat: '1',
    scale: '1',
  })
  if (runtime) listParams.set('runtime', '1')
  const suffix = runtime ? 'runtime' : 'design'
  const listC2d = join(TMP, `list-${suffix}-c2d.png`)
  const listGl = join(TMP, `list-${suffix}-gl.png`)
  capture(listC2d, `${BASE}/?${listParams}`, 'canvas')
  listParams.set('renderer', 'pixi')
  const listState = capture(
    listGl,
    `${BASE}/?${listParams}`,
    '.pixi-canvas',
    `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer, items: document.querySelector('.pixi-canvas')?.dataset.items } })()`,
  )
  if (listState?.renderer !== 'pixi') {
    throw new Error(`StartScene list 没有走 Pixi（${suffix}）：${JSON.stringify(listState)}`)
  }
  const listDiff = diff(listC2d, listGl)
  if (listDiff.diff_ratio > 0.005) {
    throw new Error(`StartScene list Pixi/Canvas 差异 ${(listDiff.diff_ratio * 100).toFixed(3)}% > 0.5%`)
  }
  console.log(`list ok: StartScene ${suffix} items=${listState.items}, diff ${(listDiff.diff_ratio * 100).toFixed(3)}%`)
}

// 嵌套整页（Builder/MainView）：包含列表、圆角矩形、loader 图标与多层组件，
// 用来证明 Pixi 不只会画孤立小组件。
for (const runtime of [false, true]) {
  const mvParams = new URLSearchParams({
    project: BASELINE,
    package: 'Builder',
    component: 'MainView.xml',
    flat: '1',
    scale: '1',
  })
  if (runtime) mvParams.set('runtime', '1')
  const suffix = runtime ? 'runtime' : 'design'
  const mvC2d = join(TMP, `main-${suffix}-c2d.png`)
  const mvGl = join(TMP, `main-${suffix}-gl.png`)
  capture(mvC2d, `${BASE}/?${mvParams}`, 'canvas')
  mvParams.set('renderer', 'pixi')
  const mvState = capture(
    mvGl,
    `${BASE}/?${mvParams}`,
    '.pixi-canvas',
    `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer, items: document.querySelector('.pixi-canvas')?.dataset.items } })()`,
  )
  if (mvState?.renderer !== 'pixi') {
    throw new Error(`MainView 没有走 Pixi（${suffix}）：${JSON.stringify(mvState)}`)
  }
  const mvDiff = diff(mvC2d, mvGl)
  if (mvDiff.diff_ratio > 0.005) {
    throw new Error(`MainView Pixi/Canvas 差异 ${(mvDiff.diff_ratio * 100).toFixed(3)}% > 0.5%`)
  }
  console.log(
    `nested page ok: MainView ${suffix} items=${mvState.items}, diff ${(mvDiff.diff_ratio * 100).toFixed(3)}%`,
  )
}

// 椭圆/多边形走 Canvas2D 光栅后录制；文字按自身文本框裁剪，Pixi 也要一致。
for (const [comp, label, threshold] of [
  ['ShapesOnly.xml', 'shapes', 0.005],
  ['ClippedText.xml', 'clipped text', 0.005],
  ['EmptyOnly.xml', 'empty plan', 0.005],
]) {
  const qq = new URLSearchParams({ project: PROJECT, package: 'P', component: comp, flat: '1', scale: '1' })
  const c2d = join(TMP, `${label.replace(/[^a-z]/g, '')}-c2d.png`)
  const gl = join(TMP, `${label.replace(/[^a-z]/g, '')}-gl.png`)
  capture(c2d, `${BASE}/?${qq}`, 'canvas')
  qq.set('renderer', 'pixi')
  const st = capture(
    gl,
    `${BASE}/?${qq}`,
    '.pixi-canvas',
    `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer } })()`,
  )
  if (st?.renderer !== 'pixi') throw new Error(`${label} 没有走 Pixi：${JSON.stringify(st)}`)
  const d = diff(c2d, gl)
  if (d.diff_ratio > threshold) {
    throw new Error(`${label} Pixi/Canvas 差异 ${(d.diff_ratio * 100).toFixed(3)}% > ${threshold * 100}%`)
  }
  console.log(`${label} ok: diff ${(d.diff_ratio * 100).toFixed(3)}%`)
}

// 大样本回归：UserInfo 的 eclipse+corner、DocumentView 的 SVG 九宫格。
for (const [comp, label] of [
  ['UserInfo.xml', 'eclipse+corner'],
  ['DocumentView.xml', 'svg 9grid'],
]) {
  if (!existsSync(BASELINE)) break
  const bp = new URLSearchParams({
    project: BASELINE,
    package: 'Builder',
    component: comp,
    flat: '1',
    scale: '1',
  })
  const c2d = join(TMP, `${label.replace(/[^a-z0-9]/g, '')}-c2d.png`)
  const gl = join(TMP, `${label.replace(/[^a-z0-9]/g, '')}-gl.png`)
  capture(c2d, `${BASE}/?${bp}`, 'canvas')
  bp.set('renderer', 'pixi')
  const st = capture(
    gl,
    `${BASE}/?${bp}`,
    '.pixi-canvas',
    `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer } })()`,
  )
  if (st?.renderer !== 'pixi') throw new Error(`${label} 没有走 Pixi：${JSON.stringify(st)}`)
  const d = diff(c2d, gl)
  if (d.diff_ratio > 0.005) {
    throw new Error(`${label} Pixi/Canvas 差异 ${(d.diff_ratio * 100).toFixed(3)}% > 0.5%`)
  }
  console.log(`${label} ok: diff ${(d.diff_ratio * 100).toFixed(3)}%`)
}

const fallbackParams = new URLSearchParams({
  project: PROJECT,
  package: 'P',
  component: 'MovieclipOnly.xml',
  flat: '1',
  scale: '1',
  renderer: 'pixi',
})
const fbState = capture(
  join(TMP, 'fallback.png'),
  `${BASE}/?${fallbackParams}`,
  'canvas',
  `(() => { const m = document.querySelector('.canvas-box canvas'); return { renderer: m?.dataset.renderer, note: document.querySelector('.pixi-note')?.textContent.trim(), opacity: m?.style.opacity } })()`,
)
if (fbState?.renderer !== 'canvas' || fbState?.opacity === '0' || !fbState?.note?.includes('未覆盖')) {
  throw new Error(`未覆盖类型没有回退：${JSON.stringify(fbState)}`)
}
console.log(`fallback ok: ${fbState.note}`)
console.log('PASS pixi smoke')