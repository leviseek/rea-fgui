/**
 * 按结构特征分桶抽样组件，抓官方 + 我方截图，产出通过率表。
 *
 * 用法：
 *   node scripts/pick_components.mjs --plan                      # 只扫描/分桶/写 manifest + targets
 *   node scripts/pick_components.mjs --capture-official          # 调 FairyGUI 编辑器抓官方参考图
 *   node scripts/pick_components.mjs --capture-ours              # 抓我方渲染
 *   node scripts/pick_components.mjs --diff --report docs/p3-sweep-report.md
 *   node scripts/pick_components.mjs --all --report docs/p3-sweep-report.md
 *
 * 约定：
 *   - 组件 key = <包>/<组件>.xml（与 baseline.mjs 的 dataset.key 一致）
 *   - 官方图：C:/Temp/fgui-official/<包>__<组件>.png（编辑器插件输出目录）
 *   - 本脚本产物：<outdir>/ref/<包>__<组件>.png、<outdir>/ours/<包>__<组件>.png、
 *     <outdir>/manifest.json（抽样与特征）、<outdir>/results.json（像素对照结果）
 *   - 抽样桶（用户指定）：纯图 / 纯文本 / 九宫格 / 含 list / 含 loader / 含 richtext /
 *     controllers>1 / 嵌套深度>=3；不足 3 个的桶在报告里标注实际数量。
 *
 * 进度：四个阶段（plan / capture-official / capture-ours / diff）都写进度文件，
 * 默认 `<repo>/.agent-cache/capture-progress/pick-<outdir名>-<短哈希>.json`；
 * 随时 `node scripts/capture_status.mjs` 看最新一份（`--progress` 可覆盖）。
 */
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { basename, dirname, join, relative, resolve } from 'node:path'
import { createProgress, defaultProgressPath } from './lib/progress.mjs'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}
const flag = (name) => args.includes(`--${name}`)

const project = resolve(opt('project', 'C:/Temp/fgui-baseline2'))
const outdir = resolve(opt('outdir', 'refs/sweep'))
const capture = resolve('scripts/capture_stage.mjs')
const imgdiff = resolve(opt('imgdiff', 'target/release/imgdiff.exe'))
const editor = opt('editor', 'C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe')
const officialOut = opt('official-out', 'C:/Temp/fgui-official')
const targetsPath = resolve(opt('targets', 'C:/Temp/rea-capture-targets.txt'))
const base = opt('base', 'http://127.0.0.1:7879')
const perBucket = Number(opt('per-bucket', '4'))
const minTotal = Number(opt('min-total', '20'))
const maxTotal = Number(opt('max-total', '30'))
const seed = opt('seed', '2026-10-24')
const reportPath = opt('report', '')
const captureTimeout = opt('capture-timeout', '120000') // 单张看门狗：页面挂死时别让整批卡住
// 固定清单：一行一个 <包>/<组件>.xml（`#` 开头为注释）。给了就完全跳过抽样，
// 保证“同一套数字”在重跑之间可比 —— 抽样集会随 seed/新增组件漂移。
const keysFile = opt('keys', '')
// 把本次选择固化成 keys 文件（一行一个 key），供后续 `--keys` 复现。
const freezeFile = opt('freeze', '')
// 度量口径：默认 'premult' = 正确合成（官方透明底抓图是标准预乘：rgb + bg×(1−alpha)）；
// 'sqrt' = 历史口径（imgdiff --capture-straight，覆盖率取 sqrt(alpha)），仅用于对齐旧数字。
const alphaModel = opt('alpha-model', 'premult')
// 小画布绝对预算：0.5% 在 20×10 这类画布上只有 1px，1px 级硬边栅格差会被放大成 2%。
// `--abs-px N` 增加一条「比例 ≤ 阈值 **或** 差异像素 ≤ N」的旁路口径（默认 0 = 严格比例）。
// 结果里同时保留 pass05/pass1（严格）与 pass05Abs/pass1Abs（带预算），报告两套数并排。
const absPx = Math.max(0, Number(opt('abs-px', '0')) || 0)

const wantPlan = flag('plan') || flag('all') || (!flag('capture-official') && !flag('capture-ours') && !flag('diff'))
const wantOfficial = flag('capture-official') || flag('all')
const wantOurs = flag('capture-ours') || flag('all')
const wantDiff = flag('diff') || flag('all')

const assets = join(project, 'assets')
const manifestPath = join(outdir, 'manifest.json')
const resultsPath = join(outdir, opt('results', 'results.json'))
const refDir = join(outdir, 'ref')
const oursDir = join(outdir, 'ours')
for (const d of [outdir, refDir, oursDir]) mkdirSync(d, { recursive: true })

// 进度文件：一批几百个组件要跑几分钟到半小时，harness 的工具输出往往要等进程结束才回传，
// 所以进度落盘，随时 `node scripts/capture_status.mjs --progress <这里>`
const progressFile = resolve(opt('progress', defaultProgressPath('pick', outdir)))
const prog = createProgress({ file: progressFile, script: 'pick_components', out: outdir })
prog.update({ phase: 'plan', note: '扫描 / 分桶 / 抽样' })

// ---------- 工具 ----------

// 稳定哈希/伪随机：保证同一 seed 抽样结果可复现
function mulberry32(a) {
  return function () {
    a |= 0
    a = (a + 0x6d2b79f5) | 0
    let t = Math.imul(a ^ (a >>> 15), 1 | a)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}
function hash(s) {
  let h = 2166136261
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619)
  return h >>> 0
}
const rng = mulberry32(hash(seed))
function shuffled(arr) {
  const a = arr.slice()
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1))
    ;[a[i], a[j]] = [a[j], a[i]]
  }
  return a
}

// ---------- 指纹：git rev + dist 内容哈希 ----------
// 抓图期间绝不能 rebuild：ours 图会混着多个构建，通过率数字完全不可信（曾有 99%→43%
// 的假结果）。把构建指纹写进 manifest/results，事后能验证一批数字是否出自同一个构建。
function walkFiles(dir, acc = []) {
  for (const ent of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, ent.name)
    if (ent.isDirectory()) walkFiles(p, acc)
    else if (ent.isFile()) acc.push(p)
  }
  return acc
}
function gitFingerprint() {
  const g = (a) => {
    const r = spawnSync('git', a, { encoding: 'utf8' })
    return r.status === 0 ? (r.stdout || '').trim() : null
  }
  const rev = g(['rev-parse', 'HEAD'])
  if (!rev) return null
  // dirty 只看代码/脚本/构建产物；refs/ 下的图片与 results 本身就是跑扫输出，
  // 重算时前一套的结果还没提交不应把后一套标成 dirty（否则七套里只有第一套是干净的）。
  const dirty =
    (g(['status', '--porcelain']) || '')
      .split(String.fromCharCode(10))
      .filter((l) => l && !/^\s*\S+\s+refs\//.test(l)).length > 0
  return { rev, dirty, subject: g(['log', '-1', '--pretty=%s']) }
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
  return { hash: h.digest('hex').slice(0, 16), files: files.length, bytes, builtAt: new Date(builtAt).toISOString() }
}
function httpFingerprint() {
  const p = resolve('target/release/fgui-http.exe')
  if (!existsSync(p)) return null
  const bytes = readFileSync(p)
  return { hash: createHash('sha256').update(bytes).digest('hex').slice(0, 16), bytes: bytes.length }
}
// dist 决定前端渲染，fgui-http 决定后端下发的 JSON —— 两者都要钉进结果指纹，
// 否则「换了服务端二进制但没重抓」会静默沿用旧图。
const fingerprint = { git: gitFingerprint(), dist: distFingerprint(), http: httpFingerprint() }

function walk(dir, acc = []) {
  for (const ent of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, ent.name)
    if (ent.isDirectory()) walk(p, acc)
    else if (ent.isFile() && /\.xml$/i.test(ent.name)) acc.push(p)
  }
  return acc
}

function readXml(file) {
  return readFileSync(file, 'utf8').replace(/^\uFEFF/, '')
}

const TAG_RE = /<([A-Za-z_][\w.-]*)\b([^>]*?)(\/?)>/g
const ATTR_RE = /([\w:-]+)\s*=\s*"([^"]*)"/g
function attrsOf(raw) {
  const m = {}
  let a
  ATTR_RE.lastIndex = 0
  while ((a = ATTR_RE.exec(raw))) m[a[1]] = a[2]
  return m
}
function tagsOf(xml) {
  const out = []
  TAG_RE.lastIndex = 0
  let m
  while ((m = TAG_RE.exec(xml))) out.push({ name: m[1], attrs: attrsOf(m[2]), self: m[3] === '/', index: m.index })
  return out
}
function sizePair(s) {
  if (!s) return null
  const [w, h] = s.split(',').map((v) => Number(v.trim()))
  return Number.isFinite(w) && Number.isFinite(h) ? [w, h] : null
}

// ---------- 扫描工程 ----------

const pkgDirs = readdirSync(assets, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name).sort()
/** @type {Map<string, {dir:string,id:string,res:Map<string,any>}>} */
const packages = new Map()
for (const pkg of pkgDirs) {
  const pkgXml = join(assets, pkg, 'package.xml')
  const info = { dir: pkg, id: '', res: new Map() }
  if (existsSync(pkgXml)) {
    const xml = readXml(pkgXml)
    const root = tagsOf(xml).find((t) => t.name === 'packageDescription')
    info.id = root?.attrs.id || ''
    for (const t of tagsOf(xml)) {
      if (!['component', 'image', 'sound', 'font', 'movieclip', 'spine', 'atlas'].includes(t.name)) continue
      if (!t.attrs.id || !t.attrs.name) continue
      info.res.set(t.attrs.id, {
        kind: t.name,
        name: t.attrs.name,
        path: t.attrs.path || '/',
        scale9grid: t.attrs.scale9grid || '',
        exported: t.attrs.exported === 'true',
      })
    }
  }
  packages.set(pkg, info)
}

const byPkgId = new Map()
for (const [pkg, info] of packages) if (info.id) byPkgId.set(info.id, pkg)

function resolveUi(url) {
  // ui://<8 位包 id><item id>
  if (!url || !url.startsWith('ui://')) return null
  const rest = url.slice('ui://'.length)
  const pkgId = rest.slice(0, 8)
  const itemId = rest.slice(8)
  const pkg = byPkgId.get(pkgId)
  if (!pkg) return null
  const res = packages.get(pkg).res.get(itemId)
  if (!res) return null
  return { pkg, res }
}

/** 解析嵌套组件引用（同一 package 的裸 id 或 ui://） */
function resolveRef(pkg, src) {
  if (!src) return null
  if (src.startsWith('ui://')) return resolveUi(src)
  const res = packages.get(pkg)?.res.get(src)
  return res ? { pkg, res } : null
}

/** 组件文件路径：assets/<pkg><res.path><res.name> */
function resFile(pkg, res) {
  if (!res || res.kind !== 'component') return null
  const dir = res.path.replace(/^\/+|\/+$/g, '')
  const p = join(assets, pkg, dir, res.name)
  return existsSync(p) ? p : null
}

/** key(pkg/comp.xml) -> 文件 */
const compByKey = new Map()
/** 每个 package 的组件名 -> 文件（用于歧义检查） */
const compsByPkg = new Map()
for (const pkg of pkgDirs) {
  const files = walk(join(assets, pkg)).filter((f) => basename(f) !== 'package.xml')
  const nameCount = new Map()
  for (const f of files) {
    const name = basename(f)
    nameCount.set(name, (nameCount.get(name) || 0) + 1)
    const key = `${pkg}/${name}`
    compByKey.set(key, f)
    if (!compsByPkg.has(pkg)) compsByPkg.set(pkg, [])
    compsByPkg.get(pkg).push({ key, name, file: f })
  }
  for (const [name, n] of nameCount) {
    if (n > 1) console.error(`[warn] ${pkg} 内组件名重复：${name} ×${n}，该名字的抓图可能取错，已跳过`)
  }
}

// 递归深度（嵌套组件引用），memo + 环检测
const depthMemo = new Map()
function compDepth(key, stack = new Set()) {
  if (depthMemo.has(key)) return depthMemo.get(key)
  if (stack.has(key)) return 1
  stack.add(key)
  const file = compByKey.get(key)
  if (!file) return 1
  const [pkg] = key.split('/')
  let depth = 1
  for (const t of tagsOf(readXml(file))) {
    if (t.name !== 'component' || !t.attrs.src) continue
    const ref = resolveRef(pkg, t.attrs.src)
    const refFile = ref && resFile(ref.pkg, ref.res)
    if (!refFile) continue
    const childKey = `${ref.pkg}/${basename(refFile)}`
    depth = Math.max(depth, 1 + compDepth(childKey, stack))
  }
  stack.delete(key)
  depthMemo.set(key, depth)
  return depth
}

// 每个组件的结构特征
const comps = []
for (const [key, file] of compByKey) {
  const pkg = key.split('/')[0]
  const xml = readXml(file)
  const tags = tagsOf(xml)
  const root = tags.find((t) => t.name === 'component')
  if (!root) continue
  const dims = sizePair(root.attrs.size)
  if (!dims) continue
  const [w, h] = dims
  if (w < 4 || h < 4) continue
  const displayList = (() => {
    const i = xml.indexOf('<displayList')
    if (i < 0) return ''
    const j = xml.indexOf('</displayList>', i)
    return j < 0 ? xml.slice(i) : xml.slice(i, j)
  })()
  const dTags = tagsOf(displayList)
  const count = (n) => dTags.filter((t) => t.name === n).length
  const images = dTags.filter((t) => t.name === 'image')
  const nineGrids = images.filter((t) => {
    const ref = resolveRef(pkg, t.attrs.src)
    return !!(ref && ref.res.scale9grid)
  })
  const compRefs = dTags.filter((t) => t.name === 'component' && t.attrs.src)
  const insts = dTags.filter((t) => ['Button', 'Label', 'ComboBox', 'ProgressBar', 'Slider', 'ScrollBar', 'Tree', 'List'].includes(t.name))
  const controllers = tags.filter((t) => t.name === 'controller').length
  const items = tags.filter((t) => t.name === 'item').length
  const ext = compsByPkg.get(pkg)?.find((c) => c.key === key)
  const features = {
    images: images.length,
    texts: count('text'),
    graphs: count('graph'),
    components: compRefs.length + insts.length,
    lists: count('list'),
    loaders: count('loader'),
    richtexts: count('richtext'),
    movieclips: count('movieclip'),
    items,
    controllers,
    nineGridImages: nineGrids.length,
    depth: compDepth(key),
    displayChildren: dTags.length,
    extention: root.attrs.extention || '',
    exported: packages.get(pkg)?.res.get(byNameId(key, pkg))?.exported || false,
  }
  features.pureImage =
    features.images > 0 &&
    features.texts + features.components + features.lists + features.loaders + features.richtexts + features.movieclips + features.graphs === 0
  // 纯文本：只由 text（允许 graph 作为底板/描边）构成，不含图片与嵌套组件
  features.pureText =
    features.texts > 0 &&
    features.images + features.components + features.lists + features.loaders + features.richtexts + features.movieclips === 0
  comps.push({ key, pkg, name: basename(key), file: relative(project, file).replace(/\\/g, '/'), w, h, features })
}
function byNameId(key, pkg) {
  // package.xml 里按 name+path 找回资源 id（用于 exported 标记）
  const name = basename(key)
  for (const [id, res] of packages.get(pkg)?.res || []) if (res.name === name) return id
  return ''
}

// ---------- 分桶 ----------

const BUCKETS = [
  { id: 'pure-image', label: '纯图', test: (c) => c.features.pureImage },
  { id: 'pure-text', label: '纯文本', test: (c) => c.features.pureText },
  { id: 'nine-grid', label: '九宫格', test: (c) => c.features.nineGridImages > 0 },
  { id: 'list', label: '含 list', test: (c) => c.features.lists > 0 },
  { id: 'loader', label: '含 loader', test: (c) => c.features.loaders > 0 },
  { id: 'richtext', label: '含 richtext', test: (c) => c.features.richtexts > 0 },
  { id: 'controller', label: 'controllers>1', test: (c) => c.features.controllers > 1 },
  { id: 'nested', label: '嵌套深度>=3', test: (c) => c.features.depth >= 3 },
]
// 歧义名（跨目录同名）已在上方警告；这里统一排除
const ambiguous = new Set()
for (const [pkg, list] of compsByPkg) {
  const seen = new Map()
  for (const c of list) seen.set(c.name, (seen.get(c.name) || 0) + 1)
  for (const [name, n] of seen) if (n > 1) ambiguous.add(`${pkg}/${name}`)
}
const pool = comps.filter((c) => !ambiguous.has(c.key))

const selected = []
const selectedKeys = new Set()
const bucketReport = []
for (const b of BUCKETS) {
  const candidates = shuffled(pool.filter(b.test)).sort((x, y) => y.features.displayChildren - x.features.displayChildren)
  const picked = []
  for (const c of candidates) {
    if (picked.length >= perBucket) break
    if (selectedKeys.has(c.key)) continue
    picked.push(c.key)
    selectedKeys.add(c.key)
    selected.push({ ...c, buckets: [b.id] })
  }
  bucketReport.push({ id: b.id, label: b.label, candidates: candidates.length, picked: picked.length, keys: picked, enough: picked.length >= 3 })
  if (picked.length < 3) console.error(`[warn] 桶「${b.label}」只有 ${picked.length} 个可用组件（要求 3–5）`)
}
// 不足 minTotal 时从剩余组件补足（优先中等复杂度、覆盖面广的包）
if (selected.length < minTotal) {
  const rest = shuffled(pool.filter((c) => !selectedKeys.has(c.key))).sort((x, y) => {
    const score = (c) => Math.min(c.features.displayChildren, 24) + Math.min(c.features.depth, 4) * 2
    return score(y) - score(x)
  })
  for (const c of rest) {
    if (selected.length >= minTotal) break
    selectedKeys.add(c.key)
    selected.push({ ...c, buckets: ['fill'] })
  }
}
selected.sort((a, b) => a.key.localeCompare(b.key))
if (selected.length > maxTotal) selected.length = maxTotal

// ---------- 固定清单（--keys）----------
// 给了 keys 文件就完全按文件里的组件（顺序也按文件），不再受抽样桶 / seed / 新增组件影响。
if (keysFile) {
  const kp = resolve(keysFile)
  if (!existsSync(kp)) throw new Error(`缺 keys 文件：${kp}，先跑 --plan --freeze <该文件>`)
  const wanted = readFileSync(kp, 'utf8')
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter((s) => s && !s.startsWith('#'))
  const byKey = new Map(comps.map((c) => [c.key, c]))
  const fixed = []
  const missing = []
  for (const k of wanted) {
    const c = byKey.get(k)
    if (!c) missing.push(k)
    else fixed.push({ ...c, buckets: c.buckets ?? ['fixed'] })
  }
  if (missing.length) console.error(`[keys] ${missing.length} 个 key 不在本工程：${missing.slice(0, 5).join(', ')}${missing.length > 5 ? ' …' : ''}`)
  if (!fixed.length) throw new Error('[keys] 固定清单里没有一个可用组件')
  selected.length = 0
  selected.push(...fixed)
  console.error(`[keys] 固定清单 ${fixed.length} 个组件（${kp}）${missing.length ? `，缺失 ${missing.length}` : ''}`)
}
if (freezeFile && selected.length) {
  writeFileSync(resolve(freezeFile), selected.map((c) => c.key).join('\n') + '\n')
  console.log(`\nkeys 清单：${resolve(freezeFile)}（${selected.length} 个）`)
}
const selectMode = keysFile ? 'fixed' : 'sampled'

// ---------- plan ----------

if (wantPlan) {
  const manifest = {
    generatedAt: new Date().toISOString(),
    project,
    seed,
    perBucket,
    selectMode,
    keysFile: keysFile ? resolve(keysFile) : null,
    fingerprint,
    bucketReport,
    selected: selected.map((c) => ({
      key: c.key,
      pkg: c.pkg,
      name: c.name,
      file: c.file,
      size: [c.w, c.h],
      buckets: c.buckets,
      features: c.features,
      ref: `ref/${c.pkg}__${c.name.replace(/\.xml$/i, '')}.png`,
      ours: `ours/${c.pkg}__${c.name.replace(/\.xml$/i, '')}.png`,
    })),
    totals: { scanned: pool.length, selected: selected.length },
  }
  writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n')
  writeFileSync(join(outdir, 'targets.txt'), selected.map((c) => `${c.pkg}/${c.name}`).join('\n') + '\n')
  console.log(`\n扫描 ${pool.length} 个组件（跳过歧义 ${ambiguous.size} 个），抽样 ${selected.length} 个：`)
  for (const b of bucketReport) console.log(`  ${b.label.padEnd(14)} 候选 ${String(b.candidates).padStart(3)}  选 ${b.picked}${b.enough ? '' : '  ←不足3'}`)
  console.log(`\nmanifest: ${manifestPath}`)
  for (const c of selected) console.log(`  ${c.key.padEnd(44)} buckets=${c.buckets.join(',')} depth=${c.features.depth}`)
  prog.update({ phase: 'plan', total: selected.length, note: 'manifest 就绪' })
}

// ---------- 官方抓图 ----------

function loadSelectedKeys() {
  if (!existsSync(manifestPath)) throw new Error(`缺 manifest：${manifestPath}，先跑 --plan`)
  const m = JSON.parse(readFileSync(manifestPath, 'utf8'))
  return m.selected.map((s) => s.key)
}

if (wantOfficial) {
  const keys = loadSelectedKeys()
  if (!existsSync(editor)) throw new Error(`找不到编辑器：${editor}`)
  const fairy = join(project, 'fgui_lab.fairy')
  if (!existsSync(fairy)) throw new Error(`找不到工程：${fairy}`)
  const backup = targetsPath + '.prev'
  mkdirSync(dirname(targetsPath), { recursive: true })
  if (existsSync(targetsPath)) copyFileSync(targetsPath, backup)
  writeFileSync(targetsPath, keys.join('\n') + '\n')
  console.log(`\n[official] 写入 ${keys.length} 个目标 -> ${targetsPath}，启动编辑器…`)
  prog.update({ phase: 'capture-official', total: keys.length, ok: 0, failed: 0, skipped: 0, note: '编辑器抓图中（一次性，最长 900s）' })
  const t0 = Date.now()
  const r = spawnSync(editor, [fairy], { stdio: 'ignore', timeout: 900000 })
  if (r.error && r.error.code === 'ETIMEDOUT') throw new Error('编辑器抓图超时（900s）')
  console.log(`[official] 编辑器退出 code=${r.status}，用时 ${((Date.now() - t0) / 1000).toFixed(1)}s`)
  if (existsSync(backup)) copyFileSync(backup, targetsPath)
  let hit = 0
  const miss = []
  for (const key of keys) {
    const [pkg, name] = key.split('/')
    const src = join(officialOut, `${pkg}__${name.replace(/\.xml$/i, '')}.png`)
    const dst = join(refDir, `${pkg}__${name.replace(/\.xml$/i, '')}.png`)
    if (existsSync(src)) {
      copyFileSync(src, dst)
      hit++
    } else miss.push(key)
  }
  prog.update({ phase: 'capture-official', ok: hit, failed: miss.length, note: '参考图拷回完成' })
  console.log(`[official] 拷回 ${hit}/${keys.length} 张参考图 -> ${refDir}`)
  if (miss.length) console.log(`  缺参考图：${miss.join(', ')}`)
}

// ---------- 我方抓图 ----------

function captureOne(key, port) {
  const [pkg, ...rest] = key.split('/')
  const comp = rest.join('/')
  const slug = `${pkg}__${comp.replace(/\.xml$/i, '')}`
  const out = join(oursDir, `${slug}.png`)
  // 先删旧图：抓图失败时若留着上一轮的 PNG，diff 会拿旧构建的图当成功（静默假阳性）。
  rmSync(out, { force: true })
  const proj = `&project=${encodeURIComponent(project)}`
  const url = `${base}/?package=${encodeURIComponent(pkg)}&component=${encodeURIComponent(comp)}&flat=1&scale=1&bg=202020${proj}`
  const evalExpr = "document.querySelector('canvas').dataset.unsupported || '0'"
  const run = (p) =>
    spawnSync(
      process.execPath,
      [capture, '--url', url, '--out', out, '--port', String(p), '--key', `${pkg}/${comp}`, '--canvas-data', '--eval', evalExpr, '--timeout', captureTimeout],
      { encoding: 'utf8', timeout: 120000 },
    )
  let r = run(port)
  if (r.status !== 0 || r.signal) r = run(port + 100)
  const ok = r.status === 0 && existsSync(out)
  let unsupported = 0
  // capture_stage 的 EVAL 行形如 `EVAL "15"`（值已 JSON 序列化），要先解掉引号，
  // 直接 Number('"15"') 会得到 NaN → 0，把 unsupported 全报成 0。
  const evLine = (r.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
  if (evLine) {
    const raw = evLine.slice(5).trim()
    try {
      unsupported = Number(JSON.parse(raw)) || 0
    } catch {
      unsupported = Number(raw) || 0
    }
  }
  return { out, ok, unsupported, err: ok ? null : (r.stderr || r.stdout || '').trim().slice(0, 200) }
}

if (wantOurs) {
  const keys = loadSelectedKeys()
  console.log(`\n[ours] 抓取 ${keys.length} 个组件…`)
  const mf = JSON.parse(readFileSync(manifestPath, 'utf8'))
  const byKey = new Map(mf.selected.map((s) => [s.key, s]))
  prog.update({ phase: 'capture-ours', total: keys.length, ok: 0, failed: 0, skipped: 0, note: '我方渲染抓图中' })
  let okN = 0
  let badN = 0
  keys.forEach((key, i) => {
    const t = Date.now()
    // 先把「正在抓谁」写进进度：spawnSync 会阻塞事件循环、打不出心跳，
    // 卡住时这里就是唯一线索（`updatedAt` 不再变 + note 停在这一条）
    prog.update({ note: `正在抓 ${key}` })
    const r = captureOne(key, 9300 + i)
    const rec = byKey.get(key)
    if (rec) rec.capture = { ok: r.ok, unsupported: r.unsupported, err: r.err }
    r.ok ? okN++ : badN++
    console.log(`${r.ok ? 'ok ' : 'ERR'} ${key}${r.unsupported ? ` unsupported=${r.unsupported}` : ''}`)
    if (!r.ok) prog.fail(key, r.err)
    prog.update({ ok: okN, failed: badN, note: '', last: { key, ok: r.ok, ms: Date.now() - t } })
  })
  writeFileSync(manifestPath, JSON.stringify(mf, null, 2) + '\n')
}

// ---------- 像素对照 ----------

if (wantDiff) {
  const keys = loadSelectedKeys()
  const mf = JSON.parse(readFileSync(manifestPath, 'utf8'))
  prog.update({ phase: 'diff', note: '像素对照中（每张 ~50ms）' })
  const rows = []
  let guideOk = true
  // 参考图防回归：不应含 12px 周期虚线导引
  try {
    const g = spawnSync('python', [resolve('scripts/guide_check.py'), refDir], { encoding: 'utf8' })
    if (g.status !== 0) {
      guideOk = false
      console.error('[guide_check] 参考图含虚线导引：')
      console.error((g.stdout || g.stderr || '').slice(0, 2000))
    }
  } catch (e) {
    console.error(`[guide_check] 启动失败：${e.message}`)
  }
  for (const key of keys) {
    const [pkg, name] = key.split('/')
    const slug = `${pkg}__${name.replace(/\.xml$/i, '')}`
    const ref = join(refDir, `${slug}.png`)
    const ours = join(oursDir, `${slug}.png`)
    const rec = { key, slug, ref: existsSync(ref), ours: existsSync(ours), ratio: 1, diffPixels: -1, maxDelta: -1, bbox: null, unsupported: 0 }
    const m = mf.selected.find((s) => s.key === key)
    // 抓图失败必须显式失败：即使目录里还躺着旧图，也不能让它参与判定。
    if (m?.capture && m.capture.ok === false) {
      rec.reason = 'capture-failed'
      rows.push(rec)
      continue
    }
    if (!rec.ref || !rec.ours) {
      rec.reason = !rec.ref ? 'missing-ref' : 'missing-ours'
      rows.push(rec)
      continue
    }
    const diffArgs = ['--a', ref, '--b', ours, '--bg', '202020']
    // 'sqrt' 走 imgdiff 的历史开关（--capture-straight）；其余走显式 alpha 模型
    if (alphaModel === 'sqrt') diffArgs.push('--capture-straight')
    else diffArgs.push('--alpha-model', alphaModel)
    const d = spawnSync(imgdiff, diffArgs, { encoding: 'utf8' })
    try {
      const j = JSON.parse(d.stdout)
      rec.ratio = Number(j.diff_ratio) || 0
      rec.diffPixels = Number(j.diff_pixels) || 0
      rec.maxDelta = Number(j.max_delta) || 0
      rec.bbox = j.bbox || null
    } catch (e) {
      rec.reason = 'imgdiff-error'
      rec.stderr = (d.stderr || '').slice(0, 200)
    }
    const r = mf.selected.find((s) => s.key === key)
    rec.unsupported = r?.capture?.unsupported || 0
    rows.push(rec)
  }
  const withReason = rows.some((r) => r.reason)
  const label = (r, m) => {
    if (r.reason) return 'missing'
    if (r.unsupported > 0) return 'unsupported'
    const f = m.features
    if (f.richtexts + f.movieclips > 0 || f.lists > 0 || f.loaders > 0) return 'unsupported'
    if (f.nineGridImages > 0) return '9grid'
    if (f.depth >= 3) return 'nested'
    if (f.controllers > 1) return 'controller'
    return 'text'
  }
  for (const r of rows) {
    const m = mf.selected.find((s) => s.key === r.key)
    r.label = label(r, m)
    r.pass05 = !r.reason && r.ratio <= 0.005
    r.pass1 = !r.reason && r.ratio <= 0.01
    r.pass05Abs = !r.reason && (r.pass05 || (absPx > 0 && r.diffPixels <= absPx))
    r.pass1Abs = !r.reason && (r.pass1 || (absPx > 0 && r.diffPixels <= absPx))
    r.features = m.features
    r.buckets = m.buckets
  }
  prog.update({ phase: 'done', total: rows.length, ok: rows.filter((r) => !r.reason).length, failed: rows.filter((r) => r.reason).length, note: '对照完成' })
  const n = rows.length
  const p05 = rows.filter((r) => r.pass05).length
  const p1 = rows.filter((r) => r.pass1).length
  const p05Abs = rows.filter((r) => r.pass05Abs).length
  const p1Abs = rows.filter((r) => r.pass1Abs).length
  const summary = {
    generatedAt: new Date().toISOString(),
    project,
    // 度量口径（'premult' = 正确合成；'sqrt' = 历史 --capture-straight 口径）
    alphaModel,
    // 抽样方式（'fixed' = --keys 固定清单；'sampled' = 分桶抽样）与构建指纹
    selectMode,
    keysFile: keysFile ? resolve(keysFile) : null,
    fingerprint,
    guideOk,
    total: n,
    pass05: p05,
    pass1: p1,
    // 带「≤absPx 像素」绝对预算的旁路口径（absPx=0 时与严格口径相同）
    absPx,
    pass05Abs: p05Abs,
    pass1Abs: p1Abs,
    passRate05Abs: n ? p05Abs / n : 0,
    passRate1Abs: n ? p1Abs / n : 0,
    passRate05: n ? p05 / n : 0,
    passRate1: n ? p1 / n : 0,
    byLabel: Object.fromEntries(
      [...new Set(rows.map((r) => r.label))].map((l) => [l, rows.filter((r) => r.label === l).length]),
    ),
    rows,
  }
  writeFileSync(resultsPath, JSON.stringify(summary, null, 2) + '\n')
  const pct = (x) => (x * 100).toFixed(3) + '%'
  console.log(`\n通过率（阈值 0.5%）：${p05}/${n} = ${pct(summary.passRate05)}`)
  console.log(`通过率（阈值 1.0%）：${p1}/${n} = ${pct(summary.passRate1)}`)
  if (absPx > 0) {
    console.log(`通过率（比例口径 + ≤${absPx}px 预算）：0.5% ${p05Abs}/${n} = ${pct(summary.passRate05Abs)}；1.0% ${p1Abs}/${n} = ${pct(summary.passRate1Abs)}`)
  }
  console.log(`guide_check: ${guideOk ? 'ok（无虚线导引）' : 'FAIL'}`)
  console.log(`\n逐项：`)
  for (const r of rows) {
    const m = mf.selected.find((s) => s.key === r.key)
    console.log(
      `${r.pass1 ? 'PASS' : 'FAIL'} ${r.key.padEnd(42)} ${pct(r.ratio).padStart(9)}  ${r.label.padEnd(11)} ${m.features.depth >= 3 ? `depth${m.features.depth}` : ''}${r.unsupported ? ` unsupported=${r.unsupported}` : ''}`,
    )
  }
  const worst = rows.slice().sort((a, b) => b.ratio - a.ratio).slice(0, 10)
  console.log(`\n最差 10 个：`)
  for (const r of worst) {
    const m = mf.selected.find((s) => s.key === r.key)
    console.log(
      `  ${pct(r.ratio).padStart(9)} ${r.key}  label=${r.label} px=${r.diffPixels} maxΔ=${r.maxDelta} bbox=${JSON.stringify(r.bbox)} facets=${JSON.stringify({
        t: m.features.texts,
        i: m.features.images,
        c: m.features.components,
        list: m.features.lists,
        ng: m.features.nineGridImages,
        ctrl: m.features.controllers,
        depth: m.features.depth,
      })}`,
    )
  }
  if (withReason) console.log(`\n注意：有 ${rows.filter((r) => r.reason).length} 项缺图/工具错误，详见 ${resultsPath}`)

  // ---------- Markdown 报告 ----------
  if (reportPath) {
    const lines = []
    lines.push('# P3 sweep：分桶抽样组件像素对照')
    lines.push('')
    lines.push(`- 生成：${summary.generatedAt}`)
    lines.push(`- 工程副本：\`${project}\``)
    lines.push(`- 样本：${n} 个组件，seed=\`${seed}\`；桶内每桶最多 ${perBucket} 个`)
    lines.push(`- 对照工具：imgdiff --bg 202020 ${alphaModel === 'sqrt' ? '--capture-straight' : `--alpha-model ${alphaModel}`}（tolerance 12）`)
    lines.push('')
    lines.push('## 通过率')
    lines.push('')
    lines.push('| 阈值 | 通过 | 通过率 |')
    lines.push('| --- | --- | --- |')
    lines.push(`| 0.5% | ${p05}/${n} | ${pct(summary.passRate05)} |`)
    lines.push(`| 1.0% | ${p1}/${n} | ${pct(summary.passRate1)} |`)
    lines.push('')
    lines.push('## 抽样桶覆盖')
    lines.push('')
    lines.push('| 桶 | 候选数 | 选中 | 说明 |')
    lines.push('| --- | --- | --- | --- |')
    for (const b of mf.bucketReport) lines.push(`| ${b.label} | ${b.candidates} | ${b.picked} | ${b.enough ? '' : '不足 3 个'} |`)
    lines.push('')
    lines.push('## 逐项结果')
    lines.push('')
    lines.push('| 组件 | diff | PASS@0.5% | PASS@1% | 失败标签 | 结构特征 |')
    lines.push('| --- | --- | --- | --- | --- | --- |')
    for (const r of rows.slice().sort((a, b) => b.ratio - a.ratio)) {
      const f = mf.selected.find((s) => s.key === r.key).features
      const feat = `img${f.images}/txt${f.texts}/comp${f.components}/9g${f.nineGridImages}/depth${f.depth}/ctrl${f.controllers}/list${f.lists}/loader${f.loaders}/rt${f.richtexts}`
      lines.push(`| ${r.key} | ${pct(r.ratio)} | ${r.pass05 ? '✓' : '✗'} | ${r.pass1 ? '✓' : '✗'} | ${r.pass05 ? '-' : r.label} | ${feat} |`)
    }
    lines.push('')
    lines.push('## 最差 10 个与归因')
    lines.push('')
    lines.push('| 组件 | diff | bbox | maxΔ | 标签 | 归因说明 |')
    lines.push('| --- | --- | --- | --- | --- | --- |')
    const labelText = {
      text: '文字栅格/行框差异（atlas 覆盖相位、行高/基线）',
      '9grid': '九宫格切片尺寸/拉伸与官方不一致',
      nested: '嵌套组件布局/关系/实例覆盖未完全实现',
      controller: '实例级控制器覆盖或页面状态差异',
      unsupported: 'viewer 未实现元素（list/loader/richtext/movieclip 等）',
      missing: '缺参考图或抓图失败',
    }
    for (const r of worst) {
      lines.push(`| ${r.key} | ${pct(r.ratio)} | ${JSON.stringify(r.bbox)} | ${r.maxDelta} | ${r.label} | ${labelText[r.label] || ''} |`)
    }
    lines.push('')
    lines.push('## 说明')
    lines.push('')
    lines.push('- 官方参考图由 `tools/editor-capture` 插件抓取（隐藏 blank graph / 设计态描边 / visible=false 对象）。')
    lines.push('- `guide_check.py` 校验参考图不含 12px 周期虚线导引；本次结果：' + (guideOk ? '通过' : '**失败**'))
    lines.push('- 失败归因按结构特征优先序 automatic：unsupported（含未实现元素）> 9grid > nested > controller > text。')
    mkdirSync(dirname(resolve(reportPath)), { recursive: true })
    writeFileSync(resolve(reportPath), lines.join('\n') + '\n')
    console.log(`\n报告：${resolve(reportPath)}`)
  }
}

// 跑到这里说明本轮 plan / 官方 / 我方 / 对照都结束了（失败会抛在前面的阶段）
prog.update({ phase: 'done', note: '' })
