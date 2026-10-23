#!/usr/bin/env node
/**
 * 生成官方 glyph atlas 烘焙用的 FGUI 探针工程。
 *
 *   node scripts/glyph_fixture.mjs --out C:/Temp/fgui-glyph-probe --chars H,g --size 12
 *
 * 产出：
 *   <out>/glyph.fairy
 *   <out>/assets/Glyph/{<char><size>,<char><char><size>,<text><size>}.xml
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
const targets = components.map((c) => `Glyph/${c.name}`).join('\n') + '\n'
fs.writeFileSync(targetsPath, targets, 'ascii')

console.log(`fixture: ${out}`)
console.log(`targets: ${targetsPath} (${components.length})`)
console.log('next:')
console.log(`  & "C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe" "${path.join(out, 'glyph.fairy')}"`)
console.log(`  python scripts/glyph_bake.py --captures C:/Temp/fgui-official --chars ${chars.join(',')} --size ${size} --text ${text} --out refs/glyph-atlas`)
