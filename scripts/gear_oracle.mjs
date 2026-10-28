#!/usr/bin/env node
/**
 * 分页语义 oracle：官方 FObject.internalVisible / grayed / color vs 我方渲染场景。
 *
 *   node scripts/gear_oracle.mjs --plan              # 写 targets（编辑器插件读它）
 *   node scripts/gear_oracle.mjs --capture-official  # 解析编辑器输出的 TSV
 *   node scripts/gear_oracle.mjs --check             # 抓我方场景并逐元素对比
 *
 * 官方那一步：把 tools/editor-gear-oracle 装到 <工程>/plugins/，用 .fairy 打开工程；
 * 插件输出 C:/Temp/fgui-gear-oracle.tsv（切页后的 FObject 树）。
 *
 * 为什么不用官方像素：官方设计视图 SwitchPage 后不重建显示列表，页 1 的像素是假的；
 * 但 FObject.internalVisible / color 是官方语义（见 docs/pages.md）。
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync, copyFileSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { join, resolve } from 'node:path'
import { fingerprint } from './lib/fingerprint.mjs'

const args = process.argv.slice(2)
const flag = (n) => args.includes(`--${n}`)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}

const OUTDIR = resolve(opt('outdir', 'refs/gear'))
const KEYS = resolve(opt('keys', 'scripts/sets/gear-pages.txt'))
const PROJECT = resolve(opt('project', 'C:/Temp/fgui-baseline2'))
const BASE = opt('base', 'http://127.0.0.1:7879')
const TSV = resolve(opt('tsv', 'C:/Temp/fgui-gear-oracle.tsv'))
const TARGETS = opt('targets', 'C:/Temp/rea-gear-targets.txt')
const CAPTURE = resolve('scripts/capture_stage.mjs')

const wantPlan = flag('plan') || (!flag('capture-official') && !flag('check'))
const wantOfficial = flag('capture-official')
const wantCheck = flag('check')

mkdirSync(join(OUTDIR), { recursive: true })
const rawLines = readFileSync(KEYS, 'utf8')
  .split(/\r?\n/)
  .map((l) => l.trim())
  .filter((l) => l && !l.startsWith('#'))

function slugify(s) {
  return s.replace(/\.xml$/i, '').replace(/[^A-Za-z0-9]+/g, '-').replace(/^-+|-+$/g, '')
}

const targets = rawLines.map((line) => {
  const at = line.indexOf('@')
  const compPath = at >= 0 ? line.slice(0, at) : line
  const spec = at >= 0 ? line.slice(at + 1) : ''
  const [pkg, ...rest] = compPath.split('/')
  const comp = rest.join('/')
  const slug = `${pkg}__${slugify(comp)}__${slugify(spec)}`
  const pages = spec.split(',').filter(Boolean).map((p) => {
    const [name, id] = p.split('=')
    return { name: name.trim(), id: id.trim() }
  })
  return { key: line, pkg, comp, spec, slug, pages }
})

if (wantPlan || wantOfficial) {
  writeFileSync(TARGETS, rawLines.join('\r\n') + '\r\n')
  console.log(`[gear] targets -> ${TARGETS}（${rawLines.length} 项）`)
  console.log(`[gear] 官方：把 tools/editor-gear-oracle 装到 ${PROJECT}/plugins/ 后打开 .fairy`)
}

if (wantOfficial) {
  if (!existsSync(TSV)) {
    console.error(`[gear] 缺 ${TSV}：先跑编辑器 oracle 插件`)
    process.exit(1)
  }
  const lines = readFileSync(TSV, 'utf8').split(/\r?\n/).filter((l) => l.startsWith('ROW\t'))
  const bySlug = new Map()
  for (const line of lines) {
    const c = line.split('\t')
    // ROW pkg comp spec depth id name kind iv iv2 vis grayed alpha color x y w h
    const [, pkg, comp, spec, depth, id, name, kind, iv, iv2, vis, grayed, alpha, color] = c
    const slug = `${pkg}__${slugify(comp)}__${slugify(spec)}`
    if (!bySlug.has(slug)) bySlug.set(slug, [])
    bySlug.get(slug).push({
      depth: Number(depth),
      id,
      name,
      kind,
      iv: iv === 'true' ? true : iv === 'false' ? false : null,
      iv2: iv2 === 'true' ? true : iv2 === 'false' ? false : null,
      visible: vis === 'true' ? true : vis === 'false' ? false : null,
      grayed: grayed === 'true',
      alpha: Number(alpha),
      color: color || null,
    })
  }
  const official = { generatedAt: new Date().toISOString(), project: PROJECT, items: {} }
  for (const t of targets) {
    official.items[t.slug] = { key: t.key, rows: bySlug.get(t.slug) ?? [] }
    if (!bySlug.has(t.slug)) console.error(`[gear] 官方缺 ${t.slug}`)
  }
  writeFileSync(join(OUTDIR, 'official.json'), JSON.stringify(official, null, 2) + '\n')
  copyFileSync(TSV, join(OUTDIR, 'official.tsv'))
  console.log(`[gear] official.json 写入 ${OUTDIR}（${Object.keys(official.items).length} 项）`)
}

if (wantCheck) {
  const officialPath = join(OUTDIR, 'official.json')
  if (!existsSync(officialPath)) {
    console.error('[gear] 缺 official.json：先 --capture-official')
    process.exit(1)
  }
  const official = JSON.parse(readFileSync(officialPath, 'utf8'))
  const rows = []
  let failed = 0
  for (const t of targets) {
    const off = official.items[t.slug]?.rows ?? []
    const page = t.pages.map((p) => `${p.name}:${p.id}`).join(',')
    const q = new URLSearchParams({ project: PROJECT, package: t.pkg, component: t.comp, flat: '1', scale: '1', bg: '202020' })
    if (page) q.set('page', page)
    const shot = spawnSync(
      process.execPath,
      [CAPTURE, '--url', `${BASE}/?${q}`, '--out', join(OUTDIR, `${t.slug}.png`), '--port', String(9630 + rows.length), '--key', `${t.pkg}/${t.comp}`, '--canvas-data', '--eval', 'JSON.stringify(window.__reaScene||[])', '--timeout', '120000'],
      { encoding: 'utf8', timeout: 180000 },
    )
    const ev = (res) => {
      const line = String(res.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
      if (!line) return null
      try {
        return JSON.parse(JSON.parse(line.slice(5)))
      } catch {
        return null
      }
    }
    const scene = shot.status === 0 ? ev(shot) : null
    if (!scene) {
      failed++
      rows.push({ key: t.key, slug: t.slug, mismatch: ['capture-failed'] })
      continue
    }
    const root = scene.filter((s) => s.depth === 0)
    const byId = new Map(root.map((s) => [s.id, s]))
    const mismatches = []
    let checked = 0
    for (const o of off) {
      if (o.depth !== 1 || !o.id) continue
      if (o.kind === 'FairyEditor.FGroup') continue // 逻辑组，不进渲染
      const mine = byId.get(o.id)
      checked++
      const shouldShow = o.iv !== false && o.visible !== false
      if (!shouldShow) {
        if (mine) mismatches.push(`${o.id}: 官方隐藏但我方画了`)
        continue
      }
      if (!mine) {
        mismatches.push(`${o.id}: 官方可见但我方没画`)
        continue
      }
      if (!!o.grayed !== !!mine.grayed) mismatches.push(`${o.id}: grayed 官方 ${o.grayed} / 我方 ${mine.grayed}`)
      const isText = /FTextField|FTextInput|FRichTextField/.test(o.kind)
      if (isText && o.color && mine.color) {
        const norm = (c) => String(c).toLowerCase().slice(0, 7)
        if (norm(o.color) !== norm(mine.color)) mismatches.push(`${o.id}: color 官方 ${o.color} / 我方 ${mine.color}`)
      }
    }
    if (mismatches.length) failed++
    rows.push({ key: t.key, slug: t.slug, checked, mismatches })
    console.log(`${mismatches.length ? 'FAIL' : 'PASS'} ${t.key.padEnd(52)} 检查 ${checked} 项${mismatches.length ? `，${mismatches.length} 处不一致` : ''}`)
    for (const m of mismatches.slice(0, 6)) console.log(`   - ${m}`)
  }
  writeFileSync(
    join(OUTDIR, 'results.json'),
    JSON.stringify(
      { generatedAt: new Date().toISOString(), keysFile: KEYS, total: rows.length, failed, rows, fingerprint: fingerprint() },
      null,
      2,
    ) + '\n',
  )
  console.log(`\n[gear] ${rows.length - failed}/${rows.length} 通过`)
  if (failed) process.exit(1)
}
