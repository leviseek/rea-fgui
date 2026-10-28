#!/usr/bin/env node
/**
 * ProgressBar 运行时 value/max 单独验收（干净 oracle 的第一条语义修复）。
 *
 *   node scripts/p3_progress_runtime_smoke.mjs
 *
 * 三件事一起验：
 *   1) 设计视图（无 ?runtime=1）仍与官方设计参考 0 差异 → 291 门禁不受影响；
 *   2) 运行时视图（?runtime=1）与 TestView 运行时参考 0 差异 → value=50/max=100 生效；
 *   3) 设计视图与运行时视图确实不同（证明参数真的走到了渲染）。
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { join, resolve } from 'node:path'

const args = process.argv.slice(2)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}
const ROOT = resolve('.')
const BASE = opt('base', 'http://127.0.0.1:7879')
const PROJECT = opt('project', 'C:/Temp/fgui-baseline2')
const TMP = opt('tmp', 'C:/Temp/p3-progress-runtime')
const DESIGN_REF = join(ROOT, 'refs/sweep291/ref/Basic__ProgressBar.png')
const RUNTIME_REF = join(ROOT, 'refs/runtime/ref/Basic__ProgressBar.png')
const CAPTURE = join(ROOT, 'scripts/capture_stage.mjs')
const IMGDIFF = join(ROOT, 'target/release/imgdiff.exe')

mkdirSync(TMP, { recursive: true })

function capture(out, runtime) {
  const q = new URLSearchParams({
    project: PROJECT,
    package: 'Basic',
    component: 'ProgressBar.xml',
    flat: '1',
    scale: '1',
    bg: '202020',
    ...(runtime ? { runtime: '1' } : {}),
  })
  const r = spawnSync(
    process.execPath,
    [CAPTURE, '--out', out, '--url', `${BASE}/?${q}`, '--canvas-data', '--key', 'Basic/ProgressBar.xml'],
    { encoding: 'utf8', timeout: 180000 },
  )
  if (r.status !== 0 || !existsSync(out)) throw new Error(`capture failed: ${r.stdout}\n${r.stderr}`)
  return JSON.parse(r.stdout.trim().split(/\r?\n/).pop())
}

function diff(a, b) {
  const r = spawnSync(IMGDIFF, ['--a', a, '--b', b, '--bg', '202020'], { encoding: 'utf8' })
  // imgdiff 在差异超阈值时以 1 退出（这是判定结果，不是执行失败）；只按 stdout 是否可解析判断。
  try {
    return JSON.parse(r.stdout)
  } catch {
    throw new Error(`imgdiff failed: ${r.stderr || r.stdout}`)
  }
}

const design = join(TMP, 'design.png')
const runtime = join(TMP, 'runtime.png')
const infoD = capture(design, false)
const infoR = capture(runtime, true)
if (infoD.css[0] !== 145 || infoD.css[1] !== 14) throw new Error(`design canvas ${infoD.css}`)
if (infoR.css[0] !== 145 || infoR.css[1] !== 14) throw new Error(`runtime canvas ${infoR.css}`)

const dDesign = diff(DESIGN_REF, design)
const dRuntime = diff(RUNTIME_REF, runtime)
const dMode = diff(design, runtime)

if (dDesign.diff_pixels !== 0) throw new Error(`设计视图与官方设计参考不是 0：${dDesign.diff_pixels}px / ${dDesign.diff_ratio}`)
if (dRuntime.diff_pixels !== 0) throw new Error(`运行时视图与 TestView 参考不是 0：${dRuntime.diff_pixels}px / ${dRuntime.diff_ratio}`)
if (dMode.diff_pixels <= 0) throw new Error('?runtime=1 没有改变渲染（设计/运行时图完全一样）')

console.log(`design  0px vs 官方设计参考（291 门禁路径不受影响）`)
console.log(`runtime 0px vs TestView 运行时参考（value=50/max=100 生效）`)
console.log(`mode delta ${dMode.diff_pixels}px / ${(dMode.diff_ratio * 100).toFixed(3)}%（证明 ?runtime=1 真的走到渲染）`)
console.log('PASS p3 progress runtime smoke')
const evidence = {
  generatedAt: new Date().toISOString(),
  project: PROJECT,
  design: { ref: 'refs/sweep291/ref/Basic__ProgressBar.png', ...dDesign },
  runtime: { ref: 'refs/runtime/ref/Basic__ProgressBar.png', ...dRuntime },
  modeDelta: dMode,
}
writeFileSync(join(TMP, 'evidence.json'), JSON.stringify(evidence, null, 2) + '\n')
