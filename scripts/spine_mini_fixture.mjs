#!/usr/bin/env node
/**
 * 给 oracle 副本注入 MiniSpine 组件（单 bone / 单 slot / 单 region 的 Spine 4.2.22 fixture）。
 *
 * 用途：SPINE 严格 0.5% 可行性判定。复杂 alien 骨架有 7.5% 的运行时/网格残差；
 * 单 region 的 mini 用来证明「JSON + atlas + texture + loader3D anchor」这条管线本身是逐像素对的。
 *
 * 前置：工程是 FairyGUI-Experiments 的副本（含 Loader 包），例如 C:/Temp/rea-spine。
 *   node scripts/spine_mini_fixture.mjs [--project C:/Temp/rea-spine]
 *
 * 幂等；重建副本后重跑一次。
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'

const args = process.argv.slice(2)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}
const project = resolve(opt('project', 'C:/Temp/rea-spine'))
const pkg = resolve(project, 'assets/Loader')
if (!existsSync(resolve(pkg, 'package.xml'))) {
  console.error(`找不到 ${pkg}/package.xml（需要 FairyGUI-Experiments 副本）`)
  process.exit(2)
}

const PNG_B64 =
  'iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAYAAAAf8/9hAAAAPUlEQVR4nGO8Iyf3nwEHkLtzB0w/UlHBpYSBiYFCwDRqAMPAG8DiFLUPpyQkFTAw4FPDRKkLmEYNYBh4AwB78wjJYCZK4QAAAABJRU5ErkJggg=='
const json = {
  skeleton: { hash: '', spine: '4.2.22', x: 0, y: 0, width: 16, height: 16 },
  bones: [{ name: 'root' }],
  slots: [{ name: 's', bone: 'root', attachment: 'region' }],
  skins: [
    {
      name: 'default',
      attachments: {
        s: { region: { type: 'region', path: 'region', x: 0, y: 0, width: 16, height: 16 } },
      },
    },
  ],
  animations: {},
}
const atlas =
  'region.png\nsize: 16,16\nformat: RGBA8888\nfilter: Linear,Linear\nrepeat: none\nregion\n  bounds: 0, 0, 16, 16\n'

const imgDir = resolve(pkg, 'images')
writeFileSync(resolve(imgDir, 'mini.json'), JSON.stringify(json))
writeFileSync(resolve(imgDir, 'mini.atlas'), atlas)
writeFileSync(resolve(imgDir, 'region.png'), Buffer.from(PNG_B64, 'base64'))
writeFileSync(
  resolve(pkg, 'MiniSpine.xml'),
  `<?xml version="1.0" encoding="utf-8"?>
<component size="16,16">
  <displayList>
    <loader3D id="n1" name="mini" xy="0,0" size="16,16" url="ui://hzobybbtmnisspn1" autoSize="true"/>
  </displayList>
</component>
`,
)
let xml = readFileSync(resolve(pkg, 'package.xml'), 'utf8')
if (!xml.includes('MiniSpine.xml')) {
  const at = xml.lastIndexOf('</resources>')
  xml =
    xml.slice(0, at) +
    `    <misc id="mnisatl1" name="mini.atlas" path="/images/"/>
    <image id="mnisimg1" name="region.png" path="/images/"/>
    <spine id="mnisspn1" name="mini.json" path="/images/" width="16" height="16" require="mnisatl1,mnisimg1" atlasNames="region" anchor="8,8" exported="true"/>
    <component id="minicmp1" name="MiniSpine.xml" path="/"/>
` +
    xml.slice(at)
  writeFileSync(resolve(pkg, 'package.xml'), xml)
}
console.log(`MiniSpine fixture 就绪：${pkg}/MiniSpine.xml`)