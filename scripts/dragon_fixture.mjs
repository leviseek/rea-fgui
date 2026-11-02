#!/usr/bin/env node
/**
 * 给 oracle 副本注入 DragonBones 4.0 setup-pose fixture。
 *
 * 前置：FairyGUI-Experiments 副本（含 Loader 包的 dragonbones 资源 biss6/biss7/biss8）。
 *   node scripts/dragon_fixture.mjs [--project C:/Temp/rea-dragon]
 *
 * 幂等；不修改 dragon_ske.json / dragon_tex.json / dragon.png。
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'

const args = process.argv.slice(2)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}
const project = resolve(opt('project', 'C:/Temp/rea-dragon'))
const pkg = resolve(project, 'assets/Loader')
if (!existsSync(resolve(pkg, 'package.xml'))) {
  console.error(`找不到 ${pkg}/package.xml（需要 FairyGUI-Experiments 副本）`)
  process.exit(2)
}
const xmlPath = resolve(pkg, 'package.xml')
let xml = readFileSync(xmlPath, 'utf8')
if (!/<dragonbones[^>]*name="dragon_ske\.json"/.test(xml)) {
  console.error('package.xml 里没有 dragon_ske.json 资源（需要 Loader 包的 biss6/biss7/biss8）')
  process.exit(2)
}
const probe = `<?xml version="1.0" encoding="utf-8"?>
<component size="800,600">
  <displayList>
    <loader3D id="n1" name="dragon" xy="0,0" size="800,600" url="ui://hzobybbtbiss6" autoSize="false"/>
  </displayList>
</component>
`
writeFileSync(resolve(pkg, 'DragonProbe.xml'), probe)
writeFileSync(
  resolve(pkg, 'DragonProbeAnim.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="800,600">
  <displayList>
    <loader3D id="n1" name="dragon" xy="0,0" size="800,600" url="ui://hzobybbtbiss6" autoSize="false" animation="stand" playing="false" frame="15"/>
  </displayList>
</component>
`,
)
if (!xml.includes('DragonProbe.xml')) {
  const at = xml.lastIndexOf('</resources>')
  xml = xml.slice(0, at) + '    <component id="dragprobe" name="DragonProbe.xml" path="/"/>\n' + xml.slice(at)
  writeFileSync(xmlPath, xml)
}
console.log(`DragonProbe fixture 就绪：${pkg}/DragonProbe.xml`)
