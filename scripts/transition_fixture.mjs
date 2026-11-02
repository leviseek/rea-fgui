#!/usr/bin/env node
/**
 * 给 oracle 副本注入测试过渡 `hideProbe`（只改 C:/Temp 副本，不碰源工程）。
 *
 * 背景：`newVersionHide` 的目标 `n100_ah2b` 设计态 `visible=false`，而 hide 的 items
 * 里没有 `Visible true`——官方 `TestView:PlayTransition` 每次都从设计态起播，所以直接
 * 播 hide 永远是不可见的（不是渲染差异，2026-11-01 实测）。
 *
 * `hideProbe` = hide 的 items 前面补一条 `Visible true`（time=0），startValue 用 20
 * （让 t=0.25 落在整数 y=-7，避开半像素边框 AA），其余与 `newVersionHide` 相同：
 * 用来对照 XY(20→-34) + 末帧 Visible false 的语义。
 * 幂等：已存在同名过渡就跳过。
 *
 *   node scripts/transition_fixture.mjs [project]
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'

const project = resolve(process.argv[2] ?? 'C:/Temp/rea-oracle2')
const file = resolve(project, 'assets/Builder/MainView.xml')
if (!existsSync(file)) {
  console.error(`找不到 ${file}`)
  process.exit(1)
}
let xml = readFileSync(file, 'utf8')
if (xml.includes('name="hideProbe"')) {
  console.log(`已存在 hideProbe：${file}`)
  process.exit(0)
}
const probe = `  <transition name="hideProbe">
    <item time="0" type="Visible" target="n100_ah2b" value="true"/>
    <item time="0" type="XY" target="n100_ah2b" tween="true" startValue="-,20" endValue="-,-34" duration="12" ease="Linear"/>
    <item time="12" type="Visible" target="n100_ah2b" value="false"/>
  </transition>
`
const at = xml.lastIndexOf('</component>')
if (at < 0) {
  console.error('MainView.xml 里找不到 </component>')
  process.exit(1)
}
xml = xml.slice(0, at) + probe + xml.slice(at)
writeFileSync(file, xml)
console.log(`已注入 hideProbe：${file}`)