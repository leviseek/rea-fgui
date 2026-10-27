#!/usr/bin/env node
/**
 * 离线验收门禁：把「像素 100%」与「发布字节一致」压成一条命令，不依赖官方编辑器。
 *
 *   node scripts/gate.mjs              # 默认：指纹 + 结果 + 291 全量复算 + 基线自检
 *   node scripts/gate.mjs --all-diff    # 八套全部复算（约 40s）
 *   node scripts/gate.mjs --full        # 再加 cargo test 与 Basic/Builder 发布字节对照
 *   node scripts/gate.mjs --no-baseline # 跳过 C:/Temp 副本自检（没有副本的机器）
 *
 * 设计：**dist 内容哈希是硬门禁**。像素数字只对「产出它的那份构建」有效，
 * 所以 results.json 里存了 git rev + dist sha256（见 pick_components.mjs 的
 * fingerprint）；这里先要求当前 dist 与记录一致，再逐张复算 imgdiff。
 * 允许盖章后继续提交文档/脚本（这些不影响像素）；只要没动渲染链路。
 */
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { basename, join, relative, resolve } from 'node:path'
import { tmpdir } from 'node:os'

const args = process.argv.slice(2)
const flag = (n) => args.includes(`--${n}`)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}

if (flag('help')) {
  console.log(`usage: node scripts/gate.mjs [--all-diff] [--full] [--no-baseline]
       [--source <FGUI 工程>] [--baseline <基线副本>] [--imgdiff <exe>]`)
  process.exit(0)
}

const ROOT = resolve('.')
const SOURCE = resolve(opt('source', 'D:/git-clone/future_lab/fgui_lab'))
const BASELINE = resolve(opt('baseline', 'C:/Temp/fgui-baseline2'))
const IMGDIFF = resolve(opt('imgdiff', 'target/release/imgdiff.exe'))
const ENCODE = resolve('target/release/publish-encode.exe')
const FULL = flag('full')
const ALL_DIFF = flag('all-diff')
const CHECK_BASELINE = !flag('no-baseline')

// 每套的 canonical 结果文件。dir 名与集合大小不同名（历史原因），别按目录名猜数量。
const SETS = [
  { name: '30', dir: 'refs/sweep', keys: 'scripts/sets/30.txt', total: 30 },
  { name: '61', dir: 'refs/sweep64', keys: 'scripts/sets/64.txt', total: 61 },
  { name: '93', dir: 'refs/sweep100', keys: 'scripts/sets/100.txt', total: 93 },
  { name: '103', dir: 'refs/sweep140', keys: 'scripts/sets/140.txt', total: 103 },
  { name: '150', dir: 'refs/sweep200', keys: 'scripts/sets/200.txt', total: 150 },
  { name: '200', dir: 'refs/sweep300', keys: 'scripts/sets/300.txt', total: 200 },
  { name: '218', dir: 'refs/sweep218', keys: 'scripts/sets/218.txt', total: 218 },
  { name: '291', dir: 'refs/sweep291', keys: 'scripts/sets/291.txt', total: 291 },
]

const fails = []
const warns = []
const fail = (msg) => fails.push(msg)
const warn = (msg) => warns.push(msg)

// ---------- 指纹（必须与 pick_components.mjs 的算法逐字一致） ----------

function walkFiles(dir, acc = []) {
  for (const ent of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, ent.name)
    if (ent.isDirectory()) walkFiles(p, acc)
    else if (ent.isFile()) acc.push(p)
  }
  return acc
}

function httpFingerprint() {
  const p = resolve('target/release/fgui-http.exe')
  if (!existsSync(p)) return null
  const bytes = readFileSync(p)
  return { hash: createHash('sha256').update(bytes).digest('hex').slice(0, 16), bytes: bytes.length }
}

function distFingerprint() {
  const dir = resolve('apps/viewer/dist')
  if (!existsSync(dir)) return null
  const files = walkFiles(dir).sort()
  const h = createHash('sha256')
  let bytes = 0
  let builtAt = 0
  for (const f of files) {
    const st = statSync(f)
    bytes += st.size
    builtAt = Math.max(builtAt, st.mtimeMs)
    h.update(relative(dir, f))
    h.update(String(st.size))
    h.update(readFileSync(f))
  }
  return {
    hash: h.digest('hex').slice(0, 16),
    files: files.length,
    bytes,
    builtAt: new Date(builtAt).toISOString(),
  }
}

const git = (a) => {
  const r = spawnSync('git', a, { encoding: 'utf8' })
  return r.status === 0 ? (r.stdout || '').trim() : null
}

const readJson = (p) => JSON.parse(readFileSync(p, 'utf8'))
const readKeys = (p) =>
  readFileSync(p, 'utf8')
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith('#'))

// ---------- 1. 构建指纹 ----------

const dist = distFingerprint()
const http = httpFingerprint()
const head = git(['rev-parse', 'HEAD'])
const headShort = head ? head.slice(0, 8) : '(no git)'
console.log(`[gate] root=${ROOT}`)
console.log(`[gate] HEAD ${headShort} · dist ${dist ? `${dist.hash} (${dist.files} files, ${dist.bytes} B)` : '缺失'}\n`)
console.log(`[gate] 服务端 fgui-http ${http ? `${http.hash} (${http.bytes} B)` : '缺失'}`)

if (!dist) {
  fail('apps/viewer/dist 不存在：先 `cd apps/viewer && pnpm build`')
}

// ---------- 2. 结果文件与指纹 ----------

console.log('[1/4] 结果与指纹')
let totalRows = 0
const diffsToRun = []

for (const s of SETS) {
  const dir = resolve(s.dir)
  const resultsPath = join(dir, 'results.json')
  const keysPath = resolve(s.keys)
  const label = `${s.name} (${s.dir})`
  if (!existsSync(resultsPath)) {
    fail(`${label}: 缺 results.json`)
    continue
  }
  if (!existsSync(keysPath)) {
    fail(`${label}: 缺冻结清单 ${s.keys}`)
    continue
  }
  let r
  try {
    r = readJson(resultsPath)
  } catch (e) {
    fail(`${label}: results.json 解析失败 ${e.message}`)
    continue
  }
  const rows = r.rows || []
  totalRows += rows.length
  const msgs = []
  if (r.alphaModel !== 'premult') msgs.push(`alphaModel=${r.alphaModel}`)
  if (r.selectMode !== 'fixed') msgs.push(`selectMode=${r.selectMode}`)
  if (basename(r.keysFile || '') !== basename(s.keys)) msgs.push(`keysFile=${r.keysFile}`)
  if (r.total !== s.total || rows.length !== s.total) msgs.push(`total=${r.total}/rows=${rows.length}，期望 ${s.total}`)
  if (r.guideOk !== true) msgs.push('guideOk=false（参考图含虚线导引）')
  if (dist && r.fingerprint?.dist?.hash !== dist.hash) {
    msgs.push(`dist 指纹 ${r.fingerprint?.dist?.hash} ≠ 当前 ${dist.hash}（需要重抓重算）`)
  }
  if (r.fingerprint?.http?.hash !== http?.hash) {
    msgs.push(`服务端二进制 ${r.fingerprint?.http?.hash} ≠ 当前 ${http?.hash}（需要重抓重算）`)
  }
  const expected = readKeys(keysPath)
  const got = rows.map((x) => x.key)
  if (expected.length === got.length && expected.some((k, i) => k !== got[i])) {
    msgs.push('rows 顺序与冻结清单不一致')
  }
  const mfPath = join(dir, 'manifest.json')
  if (existsSync(mfPath)) {
    const cf = (readJson(mfPath).selected || []).filter((x) => x.capture && x.capture.ok === false)
    if (cf.length) msgs.push(`${cf.length} 个组件抓图失败：${cf.slice(0, 3).map((x) => x.key).join(', ')}`)
  }
  const bad = rows.filter((x) => x.reason || !x.ref || !x.ours || !x.pass05 || !x.pass1)
  if (bad.length) {
    msgs.push(`${bad.length} 行未过：${bad.slice(0, 3).map((x) => x.key).join(', ')}${bad.length > 3 ? '…' : ''}`)
  }
  if (msgs.length) {
    for (const m of msgs) fail(`${label}: ${m}`)
  } else {
    const zero = rows.filter((x) => x.diffPixels === 0).length
    const worst = rows.slice().sort((a, b) => b.ratio - a.ratio)[0]
    console.log(
      `  ✓ ${label.padEnd(22)} ${rows.length} 行 · 0.5%/1.0% 全过 · 逐像素一致 ${zero} · 最差 ${(worst.ratio * 100).toFixed(3)}% (${worst.diffPixels}px)`,
    )
  }

  if (ALL_DIFF || s.name === '291') diffsToRun.push({ s, rows, dir })
}

// ---------- 3. 像素复算 ----------

console.log('\n[2/4] 像素复算')
if (!existsSync(IMGDIFF)) {
  fail(`缺 imgdiff：${IMGDIFF}（cargo build --release）`)
} else {
  let checked = 0
  for (const { s, rows, dir } of diffsToRun) {
    let bad = 0
    for (const row of rows) {
      const ref = join(dir, 'ref', `${row.slug}.png`)
      const ours = join(dir, 'ours', `${row.slug}.png`)
      if (!existsSync(ref) || !existsSync(ours)) {
        fail(`${s.dir}/${row.key}: 缺 ${!existsSync(ref) ? 'ref' : 'ours'} 图`)
        bad++
        continue
      }
      const d = spawnSync(IMGDIFF, ['--a', ref, '--b', ours, '--bg', '202020', '--alpha-model', 'premult'], {
        encoding: 'utf8',
      })
      let j
      try {
        j = JSON.parse(d.stdout)
      } catch {
        fail(`${s.dir}/${row.key}: imgdiff 无输出（${(d.stderr || '').slice(0, 120)}）`)
        bad++
        continue
      }
      checked++
      // 注意：尺寸不一致时 imgdiff 返回 diff_pixels=0 / diff_ratio=1（verdict=size-mismatch），
      // 只比 diff_pixels 会把换错的图当成功。
      const ratioSame = Math.abs(Number(j.diff_ratio) - row.ratio) < 1e-12
      if (Number(j.diff_pixels) !== row.diffPixels || !ratioSame) {
        fail(
          `${s.dir}/${row.key}: 复算 ${j.diff_pixels}px/${Number(j.diff_ratio).toFixed(6)} ≠ 记录 ${row.diffPixels}px/${row.ratio.toFixed(6)}（参考图/结果被改过？）`,
        )
        bad++
      }
    }
    const tag = bad === 0 ? '✓' : '✗'
    console.log(`  ${tag} ${s.dir.padEnd(16)} 复算 ${rows.length} 张${bad ? `，${bad} 张不一致` : '，与记录逐张一致'}`)
  }
  console.log(`  合计复算 ${checked} 张`)
}

// ---------- 4. 基线副本自检 ----------

console.log('\n[3/4] 基线自检')
if (!CHECK_BASELINE) {
  console.log('  - 跳过（--no-baseline）')
} else if (!existsSync(BASELINE)) {
  warn(`基线副本不存在：${BASELINE}（换机后先跑 baseline_project.mjs）`)
  console.log('  ! 跳过（副本不存在）')
} else if (!existsSync(SOURCE)) {
  warn(`源工程不存在：${SOURCE}，无法核对副本是否与源一致`)
  console.log('  ! 跳过（源工程不存在）')
} else {
  const r = spawnSync(
    process.execPath,
    [resolve('scripts/baseline_project.mjs'), '--source', SOURCE, '--dest', BASELINE, '--verify'],
    { encoding: 'utf8' },
  )
  if (r.status === 0) {
    console.log(`  ✓ ${(r.stdout || '').trim()}`)
  } else {
    fail(`基线副本漂移（refs 可能不是同一工程状态抓的）：\n${(r.stdout || '').trim()}`)
    console.log('  ✗ 副本与 manifest 不一致')
  }
}

// ---------- 5. --full：测试 + 发布字节 ----------

if (FULL) {
  console.log('\n[4/4] 测试与发布字节')
  const t = spawnSync('cargo', ['test', '--release'], { encoding: 'utf8', timeout: 900000 })
  const out = `${t.stdout || ''}\n${t.stderr || ''}`
  const passed = [...out.matchAll(/test result: ok\. (\d+) passed/g)].reduce((a, m) => a + Number(m[1]), 0)
  const failed = [...out.matchAll(/(\d+) failed/g)].reduce((a, m) => a + Number(m[1]), 0)
  if (t.status === 0) console.log(`  ✓ cargo test --release（${passed} passed）`)
  else fail(`cargo test 失败（${failed} failed）：\n${out.slice(-1500)}`)

  if (!existsSync(ENCODE)) {
    fail(`缺 publish-encode：${ENCODE}`)
  } else if (!existsSync(join(SOURCE, 'ui_dist'))) {
    warn(`源工程没有 ui_dist：${SOURCE}/ui_dist，跳过发布字节对照`)
  } else {
    const outDir = join(tmpdir(), 'rea-gate')
    mkdirSync(outDir, { recursive: true })
    for (const pkg of ['Basic', 'Builder']) {
      const official = join(SOURCE, 'ui_dist', `${pkg}_fui.bytes`)
      const built = join(outDir, `${pkg}_fui.bytes`)
      const r = spawnSync(
        ENCODE,
        [
          'from-xml',
          '--project',
          SOURCE,
          '--package',
          pkg,
          '--baseline',
          official,
          '--from-scratch',
          '--atlas-auto',
          '--out',
          built,
        ],
        { encoding: 'utf8', timeout: 600000 },
      )
      if (r.status !== 0 || !existsSync(built)) {
        fail(`${pkg} 从 XML 发布失败：${(r.stderr || r.stdout || '').slice(-800)}`)
        continue
      }
      const a = readFileSync(official)
      const b = readFileSync(built)
      if (a.equals(b)) {
        console.log(`  ✓ ${pkg} ${a.length} B 逐字节一致`)
      } else {
        fail(`${pkg} 发布字节不一致：官方 ${a.length} B vs 本次 ${b.length} B`)
      }
    }
  }
} else {
  console.log('\n[4/4] 测试与发布字节：跳过（--full 开启）')
}

// ---------- 汇总 ----------

console.log('')
for (const w of warns) console.log(`[warn] ${w}`)
if (fails.length) {
  for (const f of fails) console.log(`[fail] ${f}`)
  console.log(`\nFAIL：${fails.length} 项（${SETS.length} 套 / ${totalRows} 行）`)
  process.exit(1)
}
console.log(`PASS：${SETS.length} 套 / ${totalRows} 行；门禁口径 premult · 0.5% 与 1.0%`)