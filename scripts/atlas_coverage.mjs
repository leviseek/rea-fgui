#!/usr/bin/env node
/**
 * atlas 生产化清单：覆盖矩阵 + 缺档比例 + viewer 回退率 + 像素对照。
 *
 *   node scripts/atlas_coverage.mjs
 *   node scripts/atlas_coverage.mjs --project C:/Temp/fgui-baseline \
 *     --components "Basic/Button.xml,Basic/Checkbox.xml" --refdir refs/official
 *
 * 三部分：
 *  1. 扫描工程的 <text fontSize=... bold=...>，按 (字号,粗体) 组合统计文本元素数、
 *     当前 atlas 是否覆盖、缺档比例（无字号档元素数 / 总文本元素数）；
 *     同时检查 assets_en / assets_fanti / i18 语言包（本项目为空）。
 *  2. 对每套 atlas 报告工程字符集覆盖（text + 扩展 title 并集，缺哪些字符）。
 *  3. 用 headless Chrome 抓 viewer（flat=1&scale=1&bg=202020），读 canvas.dataset
 *     的 atlas 回退计数；给了 --refdir 时顺带跑 imgdiff --capture-straight。
 *
 * 只读工程与 viewer，不启动 FairyGUI-Editor，不占用 fgui-http 端口。
 */
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 && args[i + 1] ? args[i + 1] : fallback
}
const has = (name) => args.includes(`--${name}`)

const project = path.resolve(opt('project', 'C:/Temp/fgui-baseline'))
const sourceProject = opt('source-project', 'D:/git-clone/future_lab/fgui_lab')
const atlasDir = path.resolve(opt('atlas', path.join(root, 'apps/viewer/public/glyph-atlas')))
const outDir = path.resolve(opt('outdir', 'C:/Temp/atlas-coverage'))
const base = opt('base', 'http://127.0.0.1:7879')
const components = opt(
  'components',
  'Basic/Button.xml,Basic/Checkbox.xml,Basic/WindowFrame.xml,Basic/ProgressBar.xml,Basic/ComboBox.xml,Builder/MainView.xml',
)
  .split(',')
  .map((s) => s.trim())
  .filter(Boolean)
const refdir = path.resolve(opt('refdir', path.join(root, 'refs/official')))
const imgdiffExe = path.resolve(opt('imgdiff', path.join(root, 'target/release/imgdiff.exe')))
const noCapture = has('no-capture')
const matrixSizes = [10, 12, 14, 16, 18, 20, 24, 32]
const matrixWeights = ['normal', 'bold', 'light']
const marker = '[atlas]'

const ENTITIES = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'" }
function decodeEntities(s) {
  return s.replace(/&(#x?[0-9a-fA-F]+|amp|lt|gt|quot|apos);/g, (m, body) => {
    if (body[0] === '#') {
      const code = body[1] === 'x' || body[1] === 'X' ? parseInt(body.slice(2), 16) : parseInt(body.slice(1), 10)
      return Number.isFinite(code) ? String.fromCodePoint(code) : m
    }
    return ENTITIES[body] ?? m
  })
}

// <text> 标签允许属性值里出现 '>'；逐字符处理引号内的内容。
function textElements(xml) {
  const out = []
  const re = /<text\b((?:[^>"']|"[^"]*"|'[^']*')*)>/g
  let m
  while ((m = re.exec(xml))) {
    const attrs = {}
    const ar = /([A-Za-z_][\w-]*)\s*=\s*"([^"]*)"/g
    let am
    while ((am = ar.exec(m[1]))) attrs[am[1]] = decodeEntities(am[2])
    out.push(attrs)
  }
  return out
}

// 扩展属性的 title 也是运行时文本（Button/Label/ComboBox/ProgressBar/Window 会把
// title 写进 text 控件）。只扫 <text text> 会漏掉这些字。
function titleValues(xml) {
  const out = []
  for (const m of xml.matchAll(/\btitle="([^"]*)"/g)) out.push(decodeEntities(m[1]))
  return out
}

function walkXml(dir) {
  const files = []
  if (!fs.existsSync(dir)) return files
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, entry.name)
    if (entry.isDirectory()) files.push(...walkXml(p))
    else if (entry.isFile() && entry.name.toLowerCase().endsWith('.xml')) files.push(p)
  }
  return files
}

// 工程字符集：text 属性 + 扩展 title 属性（collect_charset.mjs 的新口径），码点 >= 0x20。
// 两者分开计数，便于文档写清口径；atlas 覆盖率用并集（保守口径）。
function buildCharset(texts, titles) {
  const textSet = new Set()
  const titleSet = new Set()
  const add = (set, t) => {
    for (const ch of Array.from(String(t).replace(/\r?\n/g, ' '))) {
      const cp = ch.codePointAt(0)
      if (cp >= 0x20 && cp !== 0x7f) set.add(ch)
    }
  }
  for (const t of texts) add(textSet, t)
  for (const t of titles) add(titleSet, t)
  const charset = [...new Set([...textSet, ...titleSet])].sort((a, b) => a.codePointAt(0) - b.codePointAt(0))
  return {
    charset,
    textCount: textSet.size,
    titleCount: titleSet.size,
    titleOnly: [...titleSet].filter((ch) => !textSet.has(ch)),
  }
}

function projectCharset(texts, titles = []) {
  return buildCharset(texts, titles)
}
function loadAtlas(dir) {
  const indexPath = path.join(dir, 'index.json')
  if (!fs.existsSync(indexPath)) throw new Error(`atlas index not found: ${indexPath}`)
  const index = JSON.parse(fs.readFileSync(indexPath, 'utf8'))
  const packs = {}
  for (const [key, file] of Object.entries(index.sizes ?? {})) {
    const one = JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8'))
    packs[key] = {
      file,
      fontSize: one.fontSize,
      bold: !!one.bold,
      image: one.image,
      glyphs: one.glyphs ?? {},
    }
  }
  return { index, packs }
}

function keyOf(size, bold) {
  return `${size}${bold ? '|bold' : ''}`
}

function analyzeProject(dir) {
  const assets = path.join(dir, 'assets')
  const files = walkXml(assets)
  const raw = [] // {file, text, size, bold, font}
  const titles = []
  for (const file of files) {
    const xml = fs.readFileSync(file, 'utf8')
    for (const a of textElements(xml)) {
      raw.push({
        file: path.relative(dir, file).split(path.sep).join('/'),
        text: a.text ?? '',
        size: Number(a.fontSize ?? 12),
        bold: a.bold === 'true',
        font: a.font ?? '',
      })
    }
    titles.push(...titleValues(xml))
  }
  const lang = {}
  for (const sub of ['assets_en', 'assets_fanti', 'i18']) {
    const p = path.join(dir, sub)
    const lf = walkXml(p)
    let count = 0
    for (const f of lf) count += textElements(fs.readFileSync(f, 'utf8')).length
    lang[sub] = { xmlFiles: lf.length, textElements: count }
  }
  return { dir, files, raw, titles, lang }
}

function classify(raw, packs, titles = []) {
  const chars = buildCharset(raw.map((e) => e.text), titles)
  const els = raw.map((e) => {
    const key = keyOf(e.size, e.bold)
    const pack = packs[key]
    // viewer 把 \r?\n 换成空格后才查 atlas；这里保持同一口径
    const drawn = e.text.replace(/\r?\n/g, ' ')
    let reason = 'hit'
    let missing = []
    if (drawn === '') reason = 'empty'
    else if (!pack) reason = 'no-atlas-size'
    else {
      missing = [...new Set(Array.from(drawn).filter((ch) => !pack.glyphs[ch]))]
      if (missing.length) reason = 'missing-glyph'
    }
    return { ...e, key, reason, missing }
  })
  const blank = (c) => ({ total: 0, empty: 0, nonEmpty: 0, hit: 0, noSize: 0, missingGlyph: 0, missingChars: {} })
  const combos = {}
  const packages = {}
  const total = blank()
  for (const e of els) {
    const c = (combos[e.key] ??= { key: e.key, size: e.size, bold: e.bold, font: e.font, ...blank() })
    const pkg = e.file.split('/')[1] ?? ''
    const p = (packages[pkg] ??= { package: pkg, ...blank() })
    const buckets = [c, p, total]
    for (const b of buckets) {
      b.total++
      if (e.reason === 'empty') b.empty++
      else b.nonEmpty++
      if (e.reason === 'hit') b.hit++
      else if (e.reason === 'no-atlas-size') b.noSize++
      else if (e.reason === 'missing-glyph') {
        b.missingGlyph++
        for (const ch of e.missing) b.missingChars[ch] = (b.missingChars[ch] ?? 0) + 1
      }
    }
  }
  for (const b of [total, ...Object.values(combos), ...Object.values(packages)]) {
    b.fallback = b.noSize + b.missingGlyph
    b.fallbackRate = b.nonEmpty ? (b.fallback / b.nonEmpty) * 100 : 0
    b.noSizeRate = b.total ? (b.noSize / b.total) * 100 : 0
    b.atlas = b.nonEmpty > 0 && b.noSize === 0 && b.missingGlyph === 0
  }
  return {
    elements: els,
    combos,
    packages,
    total,
    charset: chars.charset,
    charsetDetail: { textCount: chars.textCount, titleCount: chars.titleCount, titleOnlyCount: chars.titleOnly.length },
  }
}

function captureViewer(name) {
  const slash = name.lastIndexOf('/')
  const pkg = name.slice(0, slash)
  const comp = name.slice(slash + 1)
  const slug = `${pkg}__${comp.replace(/\.xml$/, '').replace(/\//g, '_')}`
  const out = path.join(outDir, 'viewer', `${slug}.png`)
  // project 参数必须带：viewer 默认工程是 C:/Temp/fgui-p1，漏掉会抓到别的工程
  const proj = `&project=${encodeURIComponent(project)}`
  const url = `${base}/?package=${encodeURIComponent(pkg)}&component=${encodeURIComponent(comp)}&flat=1&scale=1&bg=202020${proj}`
  fs.mkdirSync(path.dirname(out), { recursive: true })
  const evalExpr =
    '(() => { const d = document.querySelector("canvas").dataset; return { ...d } })()'
  const r = spawnSync(
    process.execPath,
    [
      path.join(root, 'scripts/capture_stage.mjs'),
      '--url',
      url,
      '--out',
      out,
      '--key',
      `${pkg}/${comp}`,
      '--canvas-data',
      '--eval',
      evalExpr,
    ],
    { encoding: 'utf8', timeout: 120000 },
  )
  if (r.status !== 0) {
    return { name, slug, url, out, error: (r.stderr || r.stdout || '').trim().split('\n').slice(-3).join(' ') }
  }
  const evalLine = (r.stdout || '')
    .split('\n')
    .find((l) => l.startsWith('EVAL '))
  let data = {}
  if (evalLine) {
    try {
      data = JSON.parse(evalLine.slice(5))
    } catch {}
  }
  const num = (v) => (v === undefined ? null : Number(v))
  return {
    name,
    slug,
    url,
    out,
    atlasText: num(data.atlasText),
    atlasHit: num(data.atlasHit),
    atlasFallback: num(data.atlasFallback),
    atlasFallbackNoSize: num(data.atlasFallbackNoSize),
    atlasFallbackMissingGlyph: num(data.atlasFallbackMissingGlyph),
    atlasFallbackNotLoaded: num(data.atlasFallbackNotLoaded),
    atlasFallbackRate: data.atlasFallbackRate ?? null,
    atlasFallbackGlyphs: data.atlasFallbackGlyphs ? JSON.parse(data.atlasFallbackGlyphs) : [],
    atlasMissingKey: data.atlasMissingKey || '',
    atlasTextKeys: data.atlasTextKeys || '',
    unsupported: num(data.unsupported),
    renderedAt: data.rendered ?? null,
  }
}

function diffViewer(cap) {
  if (!cap.out || cap.error) return cap
  const ref = path.join(refdir, `${cap.slug}.png`)
  if (!fs.existsSync(ref)) {
    cap.ref = ref
    cap.diff = 'no-ref'
    return cap
  }
  if (!fs.existsSync(imgdiffExe)) {
    cap.diff = 'no-imgdiff'
    return cap
  }
  const r = spawnSync(
    imgdiffExe,
    ['--a', ref, '--b', cap.out, '--bg', '202020', '--capture-straight'],
    { encoding: 'utf8', timeout: 60000 },
  )
  cap.ref = ref
  try {
    const j = JSON.parse(r.stdout)
    cap.diff = j.verdict && String(j.verdict).toLowerCase() === 'pass' ? 'PASS' : 'FAIL'
    cap.diffRatio = j.diff_ratio
  } catch {
    cap.diff = 'error'
    cap.diffError = (r.stdout || r.stderr || '').trim().slice(0, 200)
  }
  return cap
}

const fmt = (n) => (typeof n === 'number' ? n.toFixed(3) : String(n))
const pct = (n) => `${n.toFixed(2)}%`
const code = (s) => '`' + String(s).replace(/`/g, '\\`') + '`'

function projectTable(rep) {
  const rows = []
  const combos = Object.values(rep.combos).sort((a, b) => a.size - b.size || Number(a.bold) - Number(b.bold))
  for (const c of combos) {
    rows.push(
      `| ${c.size} | ${c.bold ? 'bold' : 'normal'} | ${c.font || '默认'} | ${c.total} | ${c.empty} | ${c.nonEmpty} | ${rep.packs[c.key] ? '有' : '**缺**'} | ${c.hit} | ${c.noSize} | ${c.missingGlyph} | ${pct(c.fallbackRate)} |`,
    )
  }
  const used = new Set(combos.map((c) => `${c.size}|${c.bold ? 'bold' : 'normal'}`))
  const missingCombos = []
  for (const size of matrixSizes) {
    for (const w of matrixWeights) {
      if (!used.has(`${size}|${w}`)) missingCombos.push(`${size}|${w}`)
    }
  }
  return {
    rows,
    missingCombos,
  }
}

function md(rep, data, view) {
  const L = []
  if (view.appendix) {
    L.push(`## 附录：源工程扫描 ${code(rep.dir)}（口径同上）`)
    L.push('')
  } else {
    L.push('# atlas 生产化清单（自动生成）')
    L.push('')
    L.push(`生成时间：${new Date().toISOString()}；工程：${code(rep.dir)}；atlas：${code(atlasDir)}`)
    L.push('')
    L.push('口径：只统计工程 XML 里真实出现的 `<text fontSize=... bold=...>`；空 `text` 单独计数，')
    L.push('回退率分母为非空文本元素数；缺档比例 = 无字号 atlas 的元素数 / 总文本元素数。')
    L.push('字符集覆盖用的是 `text` 属性与扩展 `title` 属性的并集（title 在运行时被写进文本控件）。')
    L.push('viewer 会把 `\\r?\\n` 换成空格后再查 atlas，这里保持同一口径。')
    L.push('')
  }
  L.push('## 1. 覆盖矩阵（工程实际用到的组合）')
  L.push('')
  L.push('| 字号 | 粗体 | 字体 | 文本元素 | 空文本 | 非空 | atlas 字号档 | 命中 | 缺档(无字号) | 缺字(字形) | 回退率 |')
  L.push('| ---: | --- | --- | ---: | ---: | ---: | :---: | ---: | ---: | ---: | ---: |')
  for (const row of rep.table.rows) L.push(row)
  const t = rep.total
  L.push(
    `| **合计** | - | - | **${t.total}** | ${t.empty} | ${t.nonEmpty} | - | ${t.hit} | ${t.noSize} | ${t.missingGlyph} | ${pct(t.fallbackRate)} |`,
  )
  L.push('')
  L.push(
    `- 缺档比例（无字号 atlas）：**${t.noSize}/${t.total} = ${pct(t.noSizeRate)}**；按非空文本计 ${t.noSize}/${t.nonEmpty} = ${pct(t.nonEmpty ? (t.noSize / t.nonEmpty) * 100 : 0)}。`,
  )
  L.push(
    `- 缺字（atlas 有该字号、缺字形）：**${t.missingGlyph}/${t.nonEmpty} = ${pct(t.nonEmpty ? (t.missingGlyph / t.nonEmpty) * 100 : 0)}**；缺字符：${code(JSON.stringify(t.missingChars))}。`,
  )
  L.push(
    `- 总体回退：**${t.fallback}/${t.nonEmpty} = ${pct(t.fallbackRate)}**（分母含空文本时 ${t.fallback}/${t.total} = ${pct(t.total ? (t.fallback / t.total) * 100 : 0)}）。`,
  )
  L.push('')
  L.push('覆盖矩阵中工程**未使用**的候选组合（元素数均为 0）：')
  L.push('')
  L.push(
    rep.table.missingCombos
      .map((k) => {
        const [size, w] = k.split('|')
        return `${code(`${size}|${w}`)}`
      })
      .join('、'),
  )
  L.push('')
  L.push('### 语言包口径')
  L.push('')
  L.push('| 目录 | XML 文件 | 文本元素 |')
  L.push('| --- | ---: | ---: |')
  for (const [k, v] of Object.entries(rep.lang)) L.push(`| ${k} | ${v.xmlFiles} | ${v.textElements} |`)
  L.push('')
  L.push('### 按 package 拆分')
  L.push('')
  L.push('| package | 文本元素 | 空 | 非空 | 缺档 | 缺字 | 回退率 |')
  L.push('| --- | ---: | ---: | ---: | ---: | ---: | ---: |')
  for (const p of Object.values(rep.packages).sort((a, b) => b.total - a.total)) {
    L.push(`| ${p.package} | ${p.total} | ${p.empty} | ${p.nonEmpty} | ${p.noSize} | ${p.missingGlyph} | ${pct(p.fallbackRate)} |`)
  }
  L.push('')
  L.push('## 2. atlas 对工程字符集的覆盖')
  L.push('')
  const cd = rep.charsetDetail ?? {}
  L.push(
    `工程字符（\`text\` + 扩展 \`title\` 并集，保守口径）：**${rep.charset.length}**（text ${cd.textCount ?? '-'} / title ${cd.titleCount ?? '-'}，其中 title-only **${cd.titleOnlyCount ?? '-'}**）。`,
  )
  L.push('')
  L.push('| atlas key | 字模数 | 工程字符 | 缺失字符 | 覆盖率 | 缺失样例 |')
  L.push('| --- | ---: | ---: | ---: | ---: | --- |')
  for (const [key, c] of Object.entries(view.charsetCoverage)) {
    L.push(
      `| ${key} | ${c.glyphs} | ${c.charsetCount} | ${c.missingCount} | ${pct(c.coverage)} | ${c.missing.slice(0, 12).map((ch) => (ch === ' ' ? '␠(空格)' : ch)).join('')} |`,
    )
  }
  L.push('')
  if (view.includeViewer) {
    L.push('## 3. viewer 回退率实测（6 组件，flat=1&scale=1&bg=202020）')
    L.push('')
    L.push('| 组件 | 文本元素 | 命中 | 回退 | 无字号档 | 缺字形 | atlas 未加载 | 回退率 | 缺字符 | 像素 diff |')
    L.push('| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |')
    for (const c of data.viewer) {
      L.push(
        `| ${c.name} | ${c.atlasText ?? '-'} | ${c.atlasHit ?? '-'} | ${c.atlasFallback ?? '-'} | ${c.atlasFallbackNoSize ?? '-'} | ${c.atlasFallbackMissingGlyph ?? '-'} | ${c.atlasFallbackNotLoaded ?? '-'} | ${c.atlasFallbackRate ?? '-'} | ${code((c.atlasFallbackGlyphs || []).join(''))} | ${c.diff ?? '-'} ${c.diffRatio !== undefined ? pct(c.diffRatio * 100) : ''} |`,
      )
    }
    L.push('')
  }
  L.push('命令：')
  L.push('')
  L.push('```bash')
  L.push(`node scripts/atlas_coverage.mjs --project ${rep.dir} --components "${components.join(',')}" --refdir refs/official`)
  L.push(`node scripts/capture_stage.mjs --url "${base}/?package=Basic&component=Button.xml&flat=1&scale=1&bg=202020&project=${encodeURIComponent(rep.dir)}" --out C:/Temp/button.png --key Basic/Button.xml --canvas-data --eval "(() => ({...document.querySelector('canvas').dataset}))()"`)
  L.push('```')
  L.push('')
  return L.join('\n')
}

function main() {
  const { packs } = loadAtlas(atlasDir)
  const analyses = []
  for (const dir of [project, sourceProject].filter(Boolean)) {
    if (!fs.existsSync(path.join(dir, 'assets'))) {
      console.error(`skip project (no assets/): ${dir}`)
      continue
    }
    analyses.push(analyzeProject(dir))
  }
  if (!analyses.length) throw new Error('no project scanned')

  const reports = analyses.map((a) => {
    const result = classify(a.raw, packs, a.titles)
    result.lang = a.lang
    const packsWithCharset = {}
    for (const [key, p] of Object.entries(packs)) {
      const missing = result.charset.filter((ch) => !p.glyphs[ch])
      packsWithCharset[key] = {
        glyphs: Object.keys(p.glyphs).length,
        charsetCount: result.charset.length,
        missing,
        missingCount: missing.length,
        coverage: result.charset.length ? ((result.charset.length - missing.length) / result.charset.length) * 100 : 0,
      }
    }
    return { dir: a.dir, analysis: result, packs: packsWithCharset, table: projectTable({ ...result, packs: packsWithCharset }) }
  })

  const data = {
    generatedAt: new Date().toISOString(),
    project,
    sourceProject,
    atlasDir,
    matrix: { sizes: matrixSizes, weights: matrixWeights },
    projects: reports.map((r) => ({
      dir: r.dir,
      total: r.analysis.total,
      combos: Object.values(r.analysis.combos).sort((a, b) => a.size - b.size || Number(a.bold) - Number(b.bold)),
      packages: Object.values(r.analysis.packages),
      lang: r.analysis.lang,
      charsetCount: r.analysis.charset.length,
      charsetDetail: r.analysis.charsetDetail,
      charset: r.analysis.charset.join(''),
    })),
    charsetCoverage: reports[0].packs,
    viewer: [],
  }

  if (!noCapture) {
    for (const name of components) {
      markerLog(`capture ${name}`)
      const cap = captureViewer(name)
      if (cap.error) markerLog(`  failed: ${cap.error}`)
      data.viewer.push(diffViewer(cap))
    }
  }

  fs.mkdirSync(outDir, { recursive: true })
  const jsonPath = path.join(outDir, 'atlas-coverage.json')
  fs.writeFileSync(jsonPath, JSON.stringify(data, null, 2), 'utf8')
  const mdPath = path.join(outDir, 'atlas-coverage.md')
  const text = reports
    .map((r, i) =>
      md(
        { ...r.analysis, dir: r.dir, table: r.table },
        data,
        { charsetCoverage: r.packs, includeViewer: i === 0 && data.viewer.length > 0, appendix: i > 0 },
      ),
    )
    .join('\n---\n\n')
  fs.writeFileSync(mdPath, text, 'utf8')
  console.log(text)
  console.log(`\njson: ${jsonPath}\nmd:   ${mdPath}`)
}

function markerLog(msg) {
  console.error(`${marker} ${msg}`)
}

main()
