/**
 * 生成"文字度量"对照工程（纯 fixture，可随时重建）：
 *   node scripts/text_fixture.mjs [--dest C:/Temp/fgui-text-probe]
 *
 * 每个组件 = 一个已知矩形 + 一行白字，用来量官方渲染与 Canvas 渲染的
 * 字形包围盒 / 基线偏移差异。
 */
import { mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}
const dest = resolve(opt('dest', 'C:/Temp/fgui-text-probe'))

const CRLF = '\r\n'
const component = (w, h, attrs) =>
  [
    '<?xml version="1.0" encoding="utf-8"?>',
    `<component size="${w},${h}">`,
    '  <displayList>',
    `    <graph id="n0" name="box" xy="0,0" size="${w},${h}" type="rect" lineColor="#ff00ff00" lineSize="1" fillColor="#ff202020"/>`,
    `    <text id="n1" name="t" xy="0,0" size="${w},${h}" ${attrs}/>`,
    '  </displayList>',
    '</component>',
  ].join(CRLF)

const F = (extra) => `fontSize="12" color="#ffffffff" autoSize="none" singleLine="true" ${extra}`

const T = (text, extra) =>
  `fontSize="${text}" color="#ffffffff" autoSize="none" singleLine="true" ${extra}`

const targets = [
  { id: 't0010', name: 'S10L', xml: component(120, 40, T(10, 'align="left" vAlign="top" text="Hg"')) },
  { id: 't0011', name: 'S10M', xml: component(120, 40, T(10, 'align="left" vAlign="middle" text="Hg"')) },
  { id: 't0012', name: 'S10B', xml: component(120, 40, T(10, 'align="left" vAlign="bottom" text="Hg"')) },
  { id: 't0013', name: 'S12L', xml: component(120, 40, T(12, 'align="left" vAlign="top" text="Hg"')) },
  { id: 't0014', name: 'S12M', xml: component(120, 40, T(12, 'align="left" vAlign="middle" text="Hg"')) },
  { id: 't0015', name: 'S12B', xml: component(120, 40, T(12, 'align="left" vAlign="bottom" text="Hg"')) },
  { id: 't0016', name: 'S12C', xml: component(120, 40, T(12, 'align="center" vAlign="top" text="Hg"')) },
  { id: 't0017', name: 'S12R', xml: component(120, 40, T(12, 'align="right" vAlign="top" text="Hg"')) },
  { id: 't0018', name: 'S16L', xml: component(160, 40, T(16, 'align="left" vAlign="top" text="Hg"')) },
  { id: 't0019', name: 'S16M', xml: component(160, 40, T(16, 'align="left" vAlign="middle" text="Hg"')) },
  { id: 't0020', name: 'S16B', xml: component(160, 40, T(16, 'align="left" vAlign="bottom" text="Hg"')) },
  { id: 't0021', name: 'S20L', xml: component(200, 40, T(20, 'align="left" vAlign="top" text="Hg"')) },
  { id: 't0022', name: 'S20M', xml: component(200, 40, T(20, 'align="left" vAlign="middle" text="Hg"')) },
  { id: 't0023', name: 'S20B', xml: component(200, 40, T(20, 'align="left" vAlign="bottom" text="Hg"')) },
  { id: 't0032', name: 'S32L', xml: component(240, 60, T(32, 'align="left" vAlign="top" text="Hg"')) },
  { id: 't0033', name: 'S32M', xml: component(240, 60, T(32, 'align="left" vAlign="middle" text="Hg"')) },
  { id: 't0034', name: 'S32B', xml: component(240, 60, T(32, 'align="left" vAlign="bottom" text="Hg"')) },
]

rmSync(dest, { recursive: true, force: true })
mkdirSync(join(dest, 'assets', 'Probe'), { recursive: true })
mkdirSync(join(dest, 'settings'), { recursive: true })
mkdirSync(join(dest, 'plugins'), { recursive: true })

writeFileSync(
  join(dest, 'probe.fairy'),
  '<?xml version="1.0" encoding="utf-8"?><projectDescription id="probe001" type="Unity" version="3.0"/>',
)

const pkg = [
  '<?xml version="1.0" encoding="utf-8"?>',
  '<packageDescription id="probe001">',
  '  <resources>',
  ...targets.map((t) => `    <component id="${t.id}" name="${t.name}.xml" path="/"/>`),
  '  </resources>',
  '</packageDescription>',
].join(CRLF)

writeFileSync(join(dest, 'assets', 'Probe', 'package.xml'), pkg)
for (const t of targets) {
  writeFileSync(join(dest, 'assets', 'Probe', `${t.name}.xml`), t.xml)
}

// 抓图目标清单（插件会读取）
writeFileSync(
  'C:/Temp/rea-capture-targets.txt',
  targets.map((t) => `Probe/${t.name}`).join('\n') + '\n',
)

console.log(`fixture: ${dest}`)
console.log(`targets: ${targets.map((t) => t.name).join(', ')}`)
