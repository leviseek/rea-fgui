#!/usr/bin/env node
/**
 * 多页参考集：控制器分页的官方/我方抓图与对照（S3）。
 *
 *   node scripts/page_sweep.mjs --plan              # 写 manifest + targets 清单
 *   node scripts/page_sweep.mjs --capture-official  # 写 targets 并同步 C:/Temp/fgui-official 里已有的图
 *   node scripts/page_sweep.mjs --capture-ours      # 按 page= 参数抓我方渲染
 *   node scripts/page_sweep.mjs --diff              # 逐张 imgdiff（premult）+ 写 results.json
 *
 * 官方抓图那一步没有命令行替代：把 targets 文件交给
 * `tools/editor-capture`（插件装在 <工程>/plugins/rea-capture），用 .fairy 打开工程，
 * 插件会切页 → 抓图 → 退出（见 docs/pages.md）。
 *
 * keys 行格式：`Pkg/Comp.xml@ctrl=页id[,ctrl2=页id2]`
 * 文件名与插件一致：`<Pkg>__<Comp>__<slug>.png`，slug = 页规格里的非字母数字换成 `-`。
 */
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { join, resolve } from 'node:path'
import { fingerprint } from './lib/fingerprint.mjs'

const args = process.argv.slice(2)
const flag = (n) => args.includes(`--${n}`)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}

const OUTDIR = resolve(opt('outdir', 'refs/pages'))
const KEYS = resolve(opt('keys', 'scripts/sets/pages.txt'))
const PROJECT = resolve(opt('project', 'C:/Temp/fgui-baseline2'))
const BASE = opt('base', 'http://127.0.0.1:7879')
const OFFICIAL = opt('official-out', 'C:/Temp/fgui-official')
const TARGETS = opt('targets', 'C:/Temp/rea-capture-targets.txt')
const IMGDIFF = resolve(opt('imgdiff', 'target/release/deps/imgdiff.exe'))
const CAPTURE = resolve('scripts/capture_stage.mjs')
const ABS_PX = Math.max(0, Number(opt('abs-px', '0')) || 0)

const wantPlan = flag('plan') || (!flag('capture-official') && !flag('capture-ours') && !flag('diff'))
const wantOfficial = flag('capture-official')
const wantOurs = flag('capture-ours')
const wantDiff = flag('diff')

const refDir = join(OUTDIR, 'ref')
const oursDir = join(OUTDIR, 'ours')
const manifestPath = join(OUTDIR, 'manifest.json')
for (const d of [OUTDIR, refDir, oursDir]) mkdirSync(d, { recursive: true })

const rawLines = readFileSync(KEYS, 'utf8')
  .split(/\r?\n/)
  .map((l) => l.trim())
  .filter((l) => l && !l.startsWith('#'))

function slugify(s) {
  return s
    .replace(/\.xml$/i, '')
    .replace(/[^A-Za-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
}

const rowsSpec = rawLines.map((line) => {
  const at = line.indexOf('@')
  const key = line
  const compPath = at >= 0 ? line.slice(0, at) : line
  const spec = at >= 0 ? line.slice(at + 1) : ''
  const [pkg, ...rest] = compPath.split('/')
  const comp = rest.join('/')
  const slug = `${pkg}__${slugify(comp)}${spec ? `__${slugify(spec)}` : ''}`
  const pages = []
  for (const part of spec.split(',').filter(Boolean)) {
    const [name, id] = part.split('=')
    if (name && id) pages.push({ name: name.trim(), id: id.trim() })
  }
  return { key, pkg, comp, spec, slug, pages }
})

const selected = () =>
  rowsSpec.map((r) => ({
    key: r.key,
    slug: r.slug,
    package: r.pkg,
    component: r.comp,
    pages: r.pages,
    capture: r._capture,
  }))

function writeManifest() {
  writeFileSync(
    manifestPath,
    JSON.stringify(
      {
        keysFile: KEYS,
        selectMode: 'fixed',
        total: rowsSpec.length,
        selected: selected(),
        fingerprint: fingerprint(),
      },
      null,
      2,
    ) + '\n',
  )
}

if (wantPlan) {
  writeManifest()
  console.log(`[pages] ${rowsSpec.length} 个页变体`)
  for (const r of rowsSpec) console.log(`  ${r.key}  ->  ${r.slug}.png`)
}

if (wantOfficial) {
  // 1) 写 targets（插件按行读取；页规格用 @ 后缀）
  writeFileSync(TARGETS, rawLines.join('\r\n') + '\r\n')
  console.log(`[pages] targets 已写 ${TARGETS}`)
  console.log(`[pages] 官方抓图：把 tools/editor-capture 装到 ${PROJECT}/plugins/rea-capture，`)
  console.log(`        然后打开 ${PROJECT} 里的 .fairy（插件跑完会退出）`)
  // 2) 同步编辑器输出目录里已经存在的图
  let hit = 0
  const miss = []
  for (const r of rowsSpec) {
    const src = join(OFFICIAL, `${r.slug}.png`)
    if (existsSync(src)) {
      copyFileSync(src, join(refDir, `${r.slug}.png`))
      hit++
    } else miss.push(r.slug)
  }
  console.log(`[pages] 拷贝参考图 ${hit}/${rowsSpec.length} -> ${refDir}`)
  if (miss.length) console.log(`[pages] 缺参考图：${miss.join(', ')}`)
  writeManifest()
}

if (wantOurs) {
  console.log(`[pages] 抓我方渲染 ${rowsSpec.length} 张…`)
  rowsSpec.forEach((r, i) => {
    const out = join(oursDir, `${r.slug}.png`)
    const page = r.pages.map((p) => `${p.name}:${p.id}`).join(',')
    const q = new URLSearchParams({
      viewer: '1',
      project: PROJECT,
      package: r.pkg,
      component: r.comp,
      flat: '1',
      scale: '1',
      bg: '202020',
    })
    if (page) q.set('page', page)
    const res = spawnSync(
      process.execPath,
      [CAPTURE, '--url', `${BASE}/?${q}`, '--out', out, '--port', String(9570 + i), '--key', `${r.pkg}/${r.comp}`, '--canvas-data', '--timeout', '120000'],
      { encoding: 'utf8', timeout: 180000 },
    )
    const ok = res.status === 0 && existsSync(out)
    r._capture = { ok, err: ok ? null : (res.stderr || res.stdout || '').trim().slice(0, 200) }
    console.log(`${ok ? 'ok ' : 'ERR'} ${r.key}${ok ? '' : ` ${r._capture.err}`}`)
  })
  writeManifest()
}

if (wantDiff) {
  const rows = []
  for (const r of rowsSpec) {
    const ref = join(refDir, `${r.slug}.png`)
    const ours = join(oursDir, `${r.slug}.png`)
    const rec = {
      key: r.key,
      slug: r.slug,
      ref: existsSync(ref),
      ours: existsSync(ours),
      ratio: 1,
      diffPixels: -1,
      maxDelta: -1,
      bbox: null,
      unsupported: 0,
      label: 'page',
    }
    if (!rec.ref || !rec.ours) {
      rec.reason = !rec.ref ? 'missing-ref' : 'missing-ours'
      rows.push(rec)
      continue
    }
    const d = spawnSync(IMGDIFF, ['--a', ref, '--b', ours, '--bg', '202020', '--alpha-model', 'premult'], {
      encoding: 'utf8',
    })
    try {
      const j = JSON.parse(d.stdout)
      rec.ratio = Number(j.diff_ratio) || 0
      rec.diffPixels = Number(j.diff_pixels) || 0
      rec.maxDelta = Number(j.max_delta) || 0
      rec.bbox = j.bbox || null
    } catch {
      rec.reason = 'imgdiff-error'
    }
    rec.pass05 = !rec.reason && rec.ratio <= 0.005
    rec.pass1 = !rec.reason && rec.ratio <= 0.01
    rec.pass05Abs = !rec.reason && (rec.pass05 || (ABS_PX > 0 && rec.diffPixels <= ABS_PX))
    rec.pass1Abs = !rec.reason && (rec.pass1 || (ABS_PX > 0 && rec.diffPixels <= ABS_PX))
    rows.push(rec)
  }
  const pass05 = rows.filter((r) => r.pass05).length
  const pass1 = rows.filter((r) => r.pass1).length
  const results = {
    generatedAt: new Date().toISOString(),
    project: PROJECT,
    alphaModel: 'premult',
    selectMode: 'fixed',
    keysFile: KEYS,
    guideOk: true,
    total: rows.length,
    pass05,
    pass1,
    passRate05: rows.length ? pass05 / rows.length : 0,
    passRate1: rows.length ? pass1 / rows.length : 0,
    rows,
    fingerprint: fingerprint(),
  }
  writeFileSync(join(OUTDIR, 'results.json'), JSON.stringify(results, null, 2) + '\n')
  console.log(`\n[pages] 0.5% ${pass05}/${rows.length} · 1.0% ${pass1}/${rows.length}`)
  for (const r of rows) console.log(`  ${r.pass05 ? 'PASS' : 'FAIL'} ${r.key.padEnd(56)} ${(r.ratio * 100).toFixed(3)}% (${r.diffPixels}px)`)
  if (!rows.every((r) => r.pass05)) process.exit(1)
}