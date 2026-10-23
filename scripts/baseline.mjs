/**
 * 基线批处理：按组件清单抓取我方渲染；若给了 --refdir，则逐个与官方截图做像素对照。
 *
 * 用法：
 *   node scripts/baseline.mjs --components "Basic/Button.xml,Basic/Checkbox.xml" --outdir refs/ours
 *   node scripts/baseline.mjs --components "Basic/Button.xml" --outdir refs/ours --refdir refs/official
 *
 * 约定：文件名 = <包>__<组件>（去掉 .xml），官方截图放 refs/official/<同名>.png
 */
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, readdirSync } from 'node:fs'
import { join, resolve } from 'node:path'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}

const base = opt('base', 'http://127.0.0.1:7879')
const project = opt('project', '')
const list = opt('components', 'Basic/Button.xml')
const outdir = resolve(opt('outdir', 'refs/ours'))
const refdir = opt('refdir', '')
const imgdiff = resolve(opt('imgdiff', 'target/release/imgdiff.exe'))
const capture = resolve('scripts/capture_stage.mjs')
const port = Number(opt('port', '9225'))

mkdirSync(outdir, { recursive: true })

const items = list
  .split(',')
  .map((s) => s.trim())
  .filter(Boolean)

const slug = (c) => {
  const [pkg, ...rest] = c.split('/')
  const name = rest.join('/').replace(/\.xml$/i, '').replace(/\//g, '_')
  return `${pkg}__${name}`
}

const results = []
let runIndex = 0
for (const item of items) {
  runIndex++
  const [pkg, ...rest] = item.split('/')
  const comp = rest.join('/')
  const out = join(outdir, `${slug(item)}.png`)
  const proj = project ? `&project=${encodeURIComponent(project)}` : ''
  const url = `${base}/?package=${encodeURIComponent(pkg)}&component=${encodeURIComponent(comp)}&flat=1&scale=1&bg=202020${proj}`
  let r = spawnSync(
    process.execPath,
    [capture, '--url', url, '--out', out, '--port', String(port + runIndex), '--key', `${pkg}/${comp}`, '--canvas-data'],
    { encoding: 'utf8', timeout: 120000 },
  )
  if (r.status !== 0 || r.signal) {
    // 端口/单例抖动或 Chrome 偶发挂死：换端口重试一次
    r = spawnSync(
      process.execPath,
      [capture, '--url', url, '--out', out, '--port', String(port + 100 + runIndex), '--key', `${pkg}/${comp}`, '--canvas-data'],
      { encoding: 'utf8', timeout: 120000 },
    )
  }
  await new Promise((res) => setTimeout(res, 400))
  const ok = r.status === 0 && existsSync(out)
  results.push({ item, out, ok, err: ok ? null : (r.stderr || r.stdout || '').trim().slice(0, 200) })
  console.log(`${ok ? 'ok ' : 'ERR'} ${item} -> ${out}`)
}

if (refdir) {
  const refRoot = resolve(refdir)
  // 防回归：官方参考图里不应再有编辑器虚线导引（12px 周期）。
  const guide = spawnSync('python', [resolve('scripts/guide_check.py'), refRoot], { stdio: 'inherit' })
  if (guide.error) {
    console.error(`guide_check 启动失败：${guide.error.message}`)
    process.exit(1)
  }
  if (guide.status !== 0) process.exit(1)
  let pass = 0
  let fail = 0
  let missing = 0
  for (const r of results) {
    const name = r.out.split(/[\\/]/).pop()
    const ref = join(refRoot, name)
    if (!existsSync(ref)) {
      missing++
      console.log(`--  ${name} 缺参考图`)
      continue
    }
    const d = spawnSync(imgdiff, ['--a', ref, '--b', r.out, '--bg', '202020', '--premultiplied-linear'], { encoding: 'utf8' })
    let verdict = 'fail'
    let ratio = 1
    try {
      const j = JSON.parse(d.stdout)
      verdict = j.verdict
      ratio = j.diff_ratio
    } catch {}
    if (verdict === 'pass') pass++
    else fail++
    console.log(`${verdict === 'pass' ? 'PASS' : 'FAIL'} ${name} diff=${(ratio * 100).toFixed(3)}%`)
  }
  console.log(`\n参考图目录：${refRoot}`)
  console.log(`通过 ${pass} · 失败 ${fail} · 缺参考 ${missing}`)
  if (fail > 0) process.exit(1)
}

if (results.some((r) => !r.ok)) process.exit(1)
console.log(`\n抓取完成：${results.length} 个组件 -> ${outdir}`)
