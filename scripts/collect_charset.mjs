#!/usr/bin/env node
/**
 * 从 FGUI 工程提取实际用到的字符集，供 glyph atlas 烘焙。
 *
 *   node scripts/collect_charset.mjs --project C:/Temp/fgui-baseline --out C:/Temp/charset.txt
 *
 * 扫描 assets/**\/*.xml 的 text="..." 与 title="..." 属性，XML 实体解码、去重、按码点排序。
 * 这是“全字符集”的生产口径：只烘工程真正用到的字，不盲目烘 2 万 CJK。
 *
 * 为什么要带 title：FGUI 扩展组件（Button/Label/ComboBox/ProgressBar/Window…）
 * 运行时把 title 写进 text 控件；只扫 text 属性会漏掉这些字（基线里 715 个
 * title 属性、366 个不同值），导致 atlas 看似覆盖 99%+ 实际仍有缺字回退。
 * 只想要旧的 text-only 口径时加 --text-only。
 */
import fs from 'node:fs'
import path from 'node:path'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 && args[i + 1] ? args[i + 1] : fallback
}

const project = path.resolve(opt('project', '.'))
const out = path.resolve(opt('out', 'C:/Temp/charset.txt'))
const assets = path.join(project, 'assets')

const entities = {
  amp: '&',
  lt: '<',
  gt: '>',
  quot: '"',
  apos: "'",
}

function decode(s) {
  return s.replace(/&(#x?[0-9a-fA-F]+|[a-z]+);/g, (m, body) => {
    if (body[0] === '#') {
      const code = body[1] === 'x' || body[1] === 'X' ? parseInt(body.slice(2), 16) : parseInt(body.slice(1), 10)
      return Number.isFinite(code) ? String.fromCodePoint(code) : m
    }
    return entities[body] ?? m
  })
}

function walk(dir, files) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name)
    if (e.isDirectory()) walk(p, files)
    else if (e.isFile() && e.name.toLowerCase().endsWith('.xml')) files.push(p)
  }
}

if (!fs.existsSync(assets)) {
  console.error(`not a FGUI project (missing ${assets})`)
  process.exit(1)
}

const files = []
walk(assets, files)
const textOnly = args.includes('--text-only')
const textSet = new Set()
const titleSet = new Set()
for (const file of files) {
  const s = fs.readFileSync(file, 'utf8')
  for (const m of s.matchAll(/\btext="([^"]*)"/g)) {
    for (const ch of Array.from(decode(m[1]))) textSet.add(ch)
  }
  if (!textOnly) {
    for (const m of s.matchAll(/\btitle="([^"]*)"/g)) {
      for (const ch of Array.from(decode(m[1]))) titleSet.add(ch)
    }
  }
}

const keep = (ch) => {
  const c = ch.codePointAt(0) ?? 0
  return c >= 0x20 && c !== 0x7f
}
const chars = [...new Set([...textSet, ...titleSet])].filter(keep)
  .sort((a, b) => (a.codePointAt(0) ?? 0) - (b.codePointAt(0) ?? 0))
const titleOnly = [...titleSet].filter((ch) => keep(ch) && !textSet.has(ch))

fs.mkdirSync(path.dirname(out), { recursive: true })
fs.writeFileSync(out, chars.join(''), 'utf8')
console.log(`scanned ${files.length} xml files`)
console.log(`text-attrs: ${[...textSet].filter(keep).length} chars; title-attrs: ${[...titleSet].filter(keep).length} chars (+${titleOnly.length} title-only)${textOnly ? ' [--text-only]' : ''}`)
console.log(`charset: ${chars.length} chars -> ${out}`)
