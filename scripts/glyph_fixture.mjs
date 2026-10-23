#!/usr/bin/env node
/**
 * 生成官方 glyph atlas 烘焙用的 FGUI 探针工程。
 *
 *   node scripts/glyph_fixture.mjs --out C:/Temp/fgui-glyph-probe --chars H,g --size 12
 *   node scripts/glyph_fixture.mjs --grid --out C:/Temp/fgui-glyph-grid \
 *     --chars "H,g,确,定" --sizes 10,12,16,20,32 --text Hg
 *
 * 产出：
 *   <out>/glyph.fairy
 *   <out>/assets/Glyph/{<char><size>,<char><char><size>,<text><size>}.xml  （单字模式）
 *   <out>/assets/Glyph/{Grid<size>,Text<size>,CJK<size>}.xml                （--grid 模式）
 *   <out>/plugins/rea-capture  （官方截图插件）
 *   C:/Temp/rea-capture-targets.txt
 *
 * 之后用 FairyGUI-Editor 打开 glyph.fairy，插件会抓图到 C:/Temp/fgui-official。
 */
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 && args[i + 1] ? args[i + 1] : fallback
}

const out = path.resolve(opt('out', 'C:/Temp/fgui-glyph-probe'))
const size = Number(opt('size', '12'))
const chars = opt('chars', 'H,g').split(',').map((s) => s.trim()).filter(Boolean)
const text = opt('text', chars.join(''))
const targetsPath = path.resolve(opt('targets', 'C:/Temp/rea-capture-targets.txt'))

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')
const CRLF = '\r\n'

function component(w, h, content) {
  return [
    '<?xml version="1.0" encoding="utf-8"?>',
    `<component size="${w},${h}">`,
    '  <displayList>',
    `    <graph id="n0" name="box" xy="0,0" size="${w},${h}" type="rect" lineColor="#ff00ff00" lineSize="1" fillColor="#ff202020"/>`,
    `    <text id="n1" name="t" xy="0,0" size="${w},${h}" fontSize="${size}" color="#ffffffff" autoSize="none" singleLine="true" align="left" vAlign="top" text="${esc(content)}"/>`,
    '  </displayList>',
    '</component>',
  ].join(CRLF)
}

// 网格模式：每个字号一个组件，里面是一格一字的 text；另加一个验证串组件。
if (args.includes('--grid')) {
  const sizes = opt('sizes', '10,12,16,20,32').split(',').map((s) => Number(s.trim())).filter((n) => n > 0)
  const gridChars = chars.filter((ch) => ch !== ' ')
  const validation = opt('text', gridChars.slice(0, 2).join(''))
  const cjkText = opt('cjk', '确定中文按钮')
  const manifest = { chars: gridChars, sizes: [] }
  const comps = []
  const resources = []
  let id = 0

  for (const fs of sizes) {
    const cell = Math.max(40, fs * 3)
    const cols = Math.min(6, Math.max(1, gridChars.length))
    const rows = Math.ceil(gridChars.length / cols)
    const w = cols * cell
    const h = rows * cell
    const texts = []
    const cells = []
    gridChars.forEach((ch, i) => {
      const x = (i % cols) * cell
      const y = Math.floor(i / cols) * cell
      texts.push(
        `    <text id="c${i}" name="c${i}" xy="${x},${y}" size="${cell},${cell}" fontSize="${fs}" color="#ffffffff" autoSize="none" singleLine="true" align="left" vAlign="top" text="${esc(ch)}"/>`,
      )
      cells.push({ ch, x, y })
    })
    const gridBody = [
      '<?xml version="1.0" encoding="utf-8"?>',
      `<component size="${w},${h}">`,
      '  <displayList>',
      `    <graph id="bg" name="bg" xy="0,0" size="${w},${h}" type="rect" lineColor="#00000000" lineSize="0" fillColor="#ff202020"/>`,
      ...texts,
      '  </displayList>',
      '</component>',
    ].join(CRLF)
    comps.push({ name: `Grid${fs}.xml`, body: gridBody })
    resources.push({ id: `grid${fs}`, name: `Grid${fs}.xml` })

    const textBody = [
      '<?xml version="1.0" encoding="utf-8"?>',
      '<component size="120,40">',
      '  <displayList>',
      '    <graph id="bg" name="bg" xy="0,0" size="120,40" type="rect" lineColor="#00000000" lineSize="0" fillColor="#ff202020"/>',
      `    <text id="t" name="t" xy="0,0" size="120,40" fontSize="${fs}" color="#ffffffff" autoSize="none" singleLine="true" align="left" vAlign="top" text="${esc(validation)}"/>`,
      '  </displayList>',
      '</component>',
    ].join(CRLF)
    comps.push({ name: `Text${fs}.xml`, body: textBody })
    resources.push({ id: `text${fs}`, name: `Text${fs}.xml` })

    const cjkBody = [
      '<?xml version="1.0" encoding="utf-8"?>',
      '<component size="240,40">',
      '  <displayList>',
      '    <graph id="bg" name="bg" xy="0,0" size="240,40" type="rect" lineColor="#00000000" lineSize="0" fillColor="#ff202020"/>',
      `    <text id="t" name="t" xy="0,0" size="240,40" fontSize="${fs}" color="#ffffffff" autoSize="none" singleLine="true" align="left" vAlign="top" text="${esc(cjkText)}"/>`,
      '  </displayList>',
      '</component>',
    ].join(CRLF)
    comps.push({ name: `CJK${fs}.xml`, body: cjkBody })
    resources.push({ id: `cjk${fs}`, name: `CJK${fs}.xml` })

    manifest.sizes.push({
      fontSize: fs,
      cell,
      cols,
      width: w,
      height: h,
      capture: `Glyph__Grid${fs}.png`,
      validation: { text: validation, capture: `Glyph__Text${fs}.png` },
      cjk: { text: cjkText, capture: `Glyph__CJK${fs}.png` },
      cells,
    })
  }

  fs.rmSync(out, { recursive: true, force: true })
  const pkgDir = path.join(out, 'assets', 'Glyph')
  fs.mkdirSync(pkgDir, { recursive: true })
  fs.mkdirSync(path.join(out, 'settings'), { recursive: true })
  fs.mkdirSync(path.join(out, 'plugins'), { recursive: true })
  fs.writeFileSync(path.join(out, 'glyph.fairy'), '<?xml version="1.0" encoding="utf-8"?><projectDescription id="glyph001" type="Unity" version="3.0"/>' + CRLF, 'utf8')
  for (const c of comps) fs.writeFileSync(path.join(pkgDir, c.name), c.body + CRLF, 'utf8')
  const pkg = [
    '<?xml version="1.0" encoding="utf-8"?>',
    '<packageDescription id="glyph001">',
    '  <resources>',
    ...resources.map((r) => `    <component id="${r.id}" name="${r.name}" path="/"/>`),
    '  </resources>',
    '</packageDescription>',
  ].join(CRLF)
  fs.writeFileSync(path.join(pkgDir, 'package.xml'), pkg + CRLF, 'utf8')
  fs.cpSync(path.join(root, 'tools', 'editor-capture'), path.join(out, 'plugins', 'rea-capture'), { recursive: true })
  fs.writeFileSync(path.join(out, 'grid-manifest.json'), JSON.stringify(manifest, null, 2), 'utf8')
  fs.writeFileSync(targetsPath, comps.map((c) => `Glyph/${c.name.replace(/\.xml$/, '')}`).join('\n') + '\n', 'ascii')
  console.log(`grid fixture: ${out}`)
  console.log(`manifest: ${path.join(out, 'grid-manifest.json')}`)
  console.log(`targets: ${targetsPath} (${comps.length})`)
  console.log('next:')
  console.log(`  & "C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe" "${path.join(out, 'glyph.fairy')}"`)
  console.log(`  python scripts/glyph_bake.py --grid ${path.join(out, 'grid-manifest.json')} --captures C:/Temp/fgui-official --metrics C:/Temp/fgui-text-metrics.log --out refs/glyph-atlas`)
  process.exit(0)
}

const components = []
const resources = []
let idx = 0
const add = (name, w, h, content) => {
  const id = `g${String(idx++).padStart(2, '0')}`
  components.push({ name: `${name}.xml`, body: component(w, h, content) })
  resources.push({ id, name: `${name}.xml` })
}

for (const ch of chars) {
  add(`${ch}${size}`, 40, 40, ch)
  add(`${ch}${ch}${size}`, 40, 40, ch + ch)
}
add(`${text}${size}`, 120, 40, text)

const pkgDir = path.join(out, 'assets', 'Glyph')
fs.rmSync(out, { recursive: true, force: true })
fs.mkdirSync(pkgDir, { recursive: true })
fs.mkdirSync(path.join(out, 'settings'), { recursive: true })
fs.mkdirSync(path.join(out, 'plugins'), { recursive: true })

fs.writeFileSync(path.join(out, 'glyph.fairy'), '<?xml version="1.0" encoding="utf-8"?><projectDescription id="glyph001" type="Unity" version="3.0"/>' + CRLF, 'utf8')
for (const c of components) fs.writeFileSync(path.join(pkgDir, c.name), c.body + CRLF, 'utf8')

const pkg = [
  '<?xml version="1.0" encoding="utf-8"?>',
  '<packageDescription id="glyph001">',
  '  <resources>',
  ...resources.map((r) => `    <component id="${r.id}" name="${r.name}" path="/"/>`),
  '  </resources>',
  '</packageDescription>',
].join(CRLF)
fs.writeFileSync(path.join(pkgDir, 'package.xml'), pkg + CRLF, 'utf8')

fs.cpSync(path.join(root, 'tools', 'editor-capture'), path.join(out, 'plugins', 'rea-capture'), { recursive: true })
const targets = components.map((c) => `Glyph/${c.name.replace(/\.xml$/, '')}`).join('\n') + '\n'
fs.writeFileSync(targetsPath, targets, 'ascii')

console.log(`fixture: ${out}`)
console.log(`targets: ${targetsPath} (${components.length})`)
console.log('next:')
console.log(`  & "C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe" "${path.join(out, 'glyph.fairy')}"`)
console.log(`  python scripts/glyph_bake.py --captures C:/Temp/fgui-official --chars ${chars.join(',')} --size ${size} --text ${text} --out refs/glyph-atlas`)
