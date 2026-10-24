#!/usr/bin/env node
/**
 * 把烘焙好的 glyph atlas pack 安装到 viewer 的静态目录，供生产路径默认加载。
 *
 *   node scripts/install_atlas.mjs --from C:/Temp/glyph-atlas-full \
 *     --to apps/viewer/public/glyph-atlas \
 *     --charset C:/Temp/charset-lab.txt
 *
 * 约束：
 * - 源目录必须含 index.json，index.sizes 的每个条目都要有可解析的 atlas JSON 和 PNG；
 * - 目标目录会被整体替换（先写 .tmp，再 rename），不要指向源码目录；
 * - 生成 pack.json 记录来源、字号组合、字符数，便于回溯，viewer 不依赖它。
 */
import fs from 'node:fs'
import path from 'node:path'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 && args[i + 1] ? args[i + 1] : fallback
}

const from = path.resolve(opt('from', 'C:/Temp/glyph-atlas-full'))
const to = path.resolve(opt('to', 'apps/viewer/public/glyph-atlas'))
const charsetPath = opt('charset', '')

if (from === to) {
  console.error('--from 和 --to 不能相同')
  process.exit(1)
}
if (to.split(path.sep).length < 3) {
  console.error(`拒绝安装到过浅的目录：${to}`)
  process.exit(1)
}

const indexPath = path.join(from, 'index.json')
if (!fs.existsSync(indexPath)) {
  console.error(`缺少 ${indexPath}`)
  process.exit(1)
}

const index = JSON.parse(fs.readFileSync(indexPath, 'utf8'))
const sizes = index.sizes ?? {}
const entries = Object.entries(sizes)
if (!entries.length) {
  console.error('index.json 没有 sizes 条目')
  process.exit(1)
}

const files = new Set(['index.json'])
const glyphCounts = {}
const atlasData = {}
for (const [key, file] of entries) {
  if (!/^\d+(\|bold)?$/.test(key)) {
    console.error(`非法字号键：${key}`)
    process.exit(1)
  }
  if (typeof file !== 'string' || !file) {
    console.error(`字号 ${key} 缺 atlas 文件`)
    process.exit(1)
  }
  const jsonPath = path.join(from, file)
  if (!fs.existsSync(jsonPath)) {
    console.error(`缺少 ${jsonPath}`)
    process.exit(1)
  }
  const one = JSON.parse(fs.readFileSync(jsonPath, 'utf8'))
  if (!one.fontSize || !one.image || !one.glyphs || typeof one.glyphs !== 'object') {
    console.error(`atlas JSON 不完整：${jsonPath}`)
    process.exit(1)
  }
  const imagePath = path.join(from, one.image)
  if (!fs.existsSync(imagePath)) {
    console.error(`缺少 atlas 图片：${imagePath}`)
    process.exit(1)
  }
  files.add(file)
  files.add(one.image)
  glyphCounts[key] = Object.keys(one.glyphs).length
  atlasData[key] = one
}

let charsetCount = null
if (charsetPath) {
  const p = path.resolve(charsetPath)
  if (!fs.existsSync(p)) {
    console.error(`缺少 charset 文件：${p}`)
    process.exit(1)
  }
  files.add('charset.txt')
}

const tmp = `${to}.tmp`
fs.rmSync(tmp, { recursive: true, force: true })
fs.mkdirSync(tmp, { recursive: true })
for (const file of files) {
  const src = file === 'charset.txt' ? path.resolve(charsetPath) : path.join(from, file)
  const dst = path.join(tmp, file)
  fs.mkdirSync(path.dirname(dst), { recursive: true })
  fs.copyFileSync(src, dst)
}
const charsetFile = path.join(tmp, 'charset.txt')
let charsetCoverage = null
if (fs.existsSync(charsetFile)) {
  const chars = Array.from(fs.readFileSync(charsetFile, 'utf8')).filter(
    (ch) => ch.codePointAt(0) >= 0x20 && ch !== '\x7f',
  )
  charsetCount = chars.length
  charsetCoverage = {}
  for (const key of Object.keys(sizes)) {
    const glyphs = atlasData[key].glyphs
    const missing = chars.filter((ch) => !glyphs[ch])
    charsetCoverage[key] = {
      glyphs: Object.keys(glyphs).length,
      charsetCount: chars.length,
      missing,
      missingCount: missing.length,
      coverage: chars.length ? ((chars.length - missing.length) / chars.length) * 100 : 0,
    }
  }
}

const pack = {
  source: from.replace(/\\/g, '/'),
  sizes: Object.keys(sizes),
  glyphCounts,
  charsetCount,
}
if (charsetCoverage) pack.charsetCoverage = charsetCoverage
fs.writeFileSync(path.join(tmp, 'pack.json'), `${JSON.stringify(pack, null, 2)}\n`, 'utf8')

fs.rmSync(to, { recursive: true, force: true })
fs.renameSync(tmp, to)
console.log(`installed ${entries.length} atlas sizes -> ${to}`)
for (const key of Object.keys(sizes)) console.log(`  ${key}: ${glyphCounts[key]} glyphs`)
if (charsetCount !== null) console.log(`  charset: ${charsetCount} chars`)
if (charsetCoverage) {
  for (const [key, c] of Object.entries(charsetCoverage)) {
    const sample = c.missing.slice(0, 20).map((ch) => (ch === ' ' ? '␠(空格)' : ch)).join('')
    console.log(
      `  charset coverage ${key}: ${c.charsetCount - c.missingCount}/${c.charsetCount} = ${c.coverage.toFixed(2)}%` +
        (c.missingCount ? `, missing ${c.missingCount}: ${sample}` : ', no missing'),
    )
  }
  const bad = Object.values(charsetCoverage).filter((c) => c.missingCount > 0)
  if (bad.length) console.warn('  warning: atlas 缺字形，viewer 会回退 fillText（见 charsetCoverage）')
}
