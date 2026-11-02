#!/usr/bin/env node
/**
 * 往 oracle 副本注入 McProbe 组件（movieclip 帧对照用，只改 C:/Temp 副本）。
 *
 * `loading.jta` 在源工程里没有组件引用，没法直接拿官方参考帧；这里建一个最小组件：
 * 21×19 的 `<movieclip src="jkkbiubt">`，官方 TestView 打开它就能抓 movieclip 帧。
 *
 *   node scripts/movieclip_fixture.mjs [project]
 *
 * 幂等：组件文件/package.xml 资源项已存在就跳过。重建 oracle 副本后要重跑一次。
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'

const project = resolve(process.argv[2] ?? 'C:/Temp/rea-oracle2')
const pkgDir = resolve(project, 'assets/Builder')
const compFile = resolve(pkgDir, 'McProbe.xml')
const pkgFile = resolve(pkgDir, 'package.xml')
if (!existsSync(pkgFile)) {
  console.error(`找不到 ${pkgFile}`)
  process.exit(1)
}

const comp = `<?xml version="1.0" encoding="utf-8"?>
<component size="21,19">
  <displayList>
    <movieclip id="n1" name="mc" xy="0,0" src="jkkbiubt" fileName="loading.jta"/>
  </displayList>
</component>
`
if (!existsSync(compFile)) {
  writeFileSync(compFile, comp)
  console.log(`已写入 ${compFile}`)
}
let xml = readFileSync(pkgFile, 'utf8')
if (!xml.includes('name="McProbe.xml"')) {
  const at = xml.lastIndexOf('</resources>')
  if (at < 0) {
    console.error('package.xml 里找不到 </resources>')
    process.exit(1)
  }
  xml = `${xml.slice(0, at)}    <component id="mcprobe1" name="McProbe.xml" path="/"/>\n${xml.slice(at)}`
  writeFileSync(pkgFile, xml)
  console.log(`已登记 McProbe.xml：${pkgFile}`)
} else {
  console.log(`McProbe.xml 已登记：${pkgFile}`)
}