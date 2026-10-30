#!/usr/bin/env node
/**
 * 运行时 list 预览：?runtime=1&listItems=<name|id>:<count> 用 defaultItem 复刻 N 项。
 * 这是查看器的数据预览（模拟代码 AddItem），不是游戏数据绑定；设计态忽略该参数。
 *
 *   REA_BASE=http://127.0.0.1:7879 node scripts/list_runtime_smoke.mjs
 */
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'
const ROOT = 'C:/Temp/rea-list-runtime'
const CAPTURE = join(resolve('.'), 'scripts/capture_stage.mjs')
const TMP = 'C:/Temp/rea-list-runtime-out'

rmSync(ROOT, { recursive: true, force: true })
rmSync(TMP, { recursive: true, force: true })
mkdirSync(join(ROOT, 'assets/P'), { recursive: true })
mkdirSync(TMP, { recursive: true })
writeFileSync(
  join(ROOT, 'assets/P/package.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<packageDescription id="lstrt001">
  <resources>
    <component id="itm00001" name="Item.xml" path="/" exported="true"/>
    <component id="lst00001" name="ListComp.xml" path="/" exported="true"/>
  </resources>
</packageDescription>
`,
)
writeFileSync(
  join(ROOT, 'assets/P/Item.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="60,16">
  <displayList>
    <graph id="n0" name="bg" xy="0,0" size="60,16" type="rect" lineSize="0" fillColor="#ff3f3f3f"/>
    <text id="n1" name="title" xy="2,0" size="56,16" fontSize="12" color="#ffffffff" vAlign="middle" text="Item"/>
  </displayList>
</component>
`,
)
writeFileSync(
  join(ROOT, 'assets/P/ListComp.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="120,80">
  <displayList>
    <list id="n0" name="list" xy="0,0" size="120,80" overflow="scroll" scrollBar="visible" margin="1,1,1,1" defaultItem="ui://lstrt001itm00001"/>
  </displayList>
</component>
`,
)

const url = (extra = '') =>
  `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=ListComp.xml&flat=1&scale=1${extra}`
const countExpr = `(() => {
  const m = document.querySelector('.canvas-box canvas')
  return { renderer: m?.dataset.renderer || '', count: (window.__reaScene || [])
    .filter((s) => s.kind === 'text' && s.component === 'P/Item.xml').length }
})()`

function capture(out, u, selector, evalCode) {
  const args = [CAPTURE, '--out', out, '--url', u, '--selector', selector]
  if (evalCode) args.push('--eval', evalCode)
  const r = spawnSync(process.execPath, args, { encoding: 'utf8', timeout: 180000 })
  if (r.status !== 0 || !existsSync(out)) throw new Error(`capture failed: ${r.stdout}\n${r.stderr}`)
  const line = r.stdout.trim().split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  return line ? JSON.parse(line.slice(5)) : null
}

const runtime = capture(
  join(TMP, 'runtime.png'),
  url('&runtime=1&listItems=list:5&renderer=pixi'),
  '.pixi-canvas',
  countExpr,
)
if (runtime?.renderer !== 'pixi' || runtime.count !== 5) {
  throw new Error(`运行时 listItems 预览不对：${JSON.stringify(runtime)}`)
}
const runtimeC2d = join(TMP, 'runtime-c2d.png')
capture(runtimeC2d, url('&runtime=1&listItems=list:5'), 'canvas')
const diff = spawnSync(
  'target/release/imgdiff.exe',
  ['--a', runtimeC2d, '--b', join(TMP, 'runtime.png'), '--bg', '202020'],
  { encoding: 'utf8' },
)
const ratio = JSON.parse(diff.stdout).diff_ratio
if (ratio > 0.005) throw new Error(`运行时 list Pixi/Canvas 差异 ${(ratio * 100).toFixed(3)}% > 0.5%`)

const empty = capture(
  join(TMP, 'empty.png'),
  url('&runtime=1&renderer=pixi'),
  '.pixi-canvas',
  countExpr,
)
if (empty?.count !== 0) throw new Error(`未给 listItems 时不应有项：${JSON.stringify(empty)}`)

const design = capture(
  join(TMP, 'design.png'),
  url('&listItems=list:5&renderer=pixi'),
  '.pixi-canvas',
  countExpr,
)
if (design?.count !== 0) throw new Error(`设计态不应应用 listItems：${JSON.stringify(design)}`)

const injected = capture(
  join(TMP, 'injected.png'),
  url('&runtime=1&renderer=pixi'),
  '.pixi-canvas',
  `(async () => {
    window.__reaSetListItems('list', [{ title: 'A' }, { title: 'B' }, { title: 'C' }])
    await new Promise((r) => setTimeout(r, 250))
    const m = document.querySelector('.canvas-box canvas')
    return { renderer: m?.dataset.renderer || '', count: (window.__reaScene || [])
      .filter((s) => s.kind === 'text' && s.component === 'P/Item.xml').length }
  })()`,
)
if (injected?.renderer !== 'pixi' || injected.count !== 3) {
  throw new Error(`__reaSetListItems 注入不对：${JSON.stringify(injected)}`)
}

console.log(
  `PASS list runtime: runtime items=${runtime.count} diff ${(ratio * 100).toFixed(3)}%,` +
    ` empty=${empty.count}, design=${design.count}, injected=${injected.count}`,
)