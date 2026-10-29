#!/usr/bin/env node
/**
 * Button 运行时文字覆盖率单独验收（运行时 `?runtime=1` 的字形 alpha^0.8 修正）。
 *
 *   node scripts/p3_button_text_runtime_smoke.mjs
 *
 * 验收两件事：
 *   1) 设计视图（无 runtime）仍与官方设计参考 0 差异；
 *   2) 运行时视图（runtime=1）与 TestView 运行时参考 0 差异（「确定」AA 已对齐）。
 */
import { existsSync, mkdirSync } from 'node:fs'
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
const TMP = opt('tmp', 'C:/Temp/p3-button-runtime')
const DESIGN_REF = join(ROOT, 'refs/sweep291/ref/Basic__Button.png')
const RUNTIME_REF = join(ROOT, 'refs/runtime/ref/Basic__Button.png')
const CAPTURE = join(ROOT, 'scripts/capture_stage.mjs')
const IMGDIFF = join(ROOT, 'target/release/imgdiff.exe')

mkdirSync(TMP, { recursive: true })

function capture(out, runtime, bg) {
  const q = new URLSearchParams({
    project: PROJECT,
    package: 'Basic',
    component: 'Button.xml',
    flat: '1',
    scale: '1',
    bg,
    ...(runtime ? { runtime: '1' } : {}),
  })
  const r = spawnSync(
    process.execPath,
    [CAPTURE, '--out', out, '--url', `${BASE}/?${q}`, '--canvas-data', '--key', 'Basic/Button.xml'],
    { encoding: 'utf8', timeout: 180000 },
  )
  if (r.status !== 0 || !existsSync(out)) throw new Error(`capture failed: ${r.stdout}\n${r.stderr}`)
  return JSON.parse(r.stdout.trim().split(/\r?\n/).pop())
}

function diff(a, b, bg) {
  const r = spawnSync(IMGDIFF, ['--a', a, '--b', b, '--bg', bg], { encoding: 'utf8' })
  try {
    return JSON.parse(r.stdout)
  } catch {
    throw new Error(`imgdiff failed: ${r.stderr || r.stdout}`)
  }
}

const design = join(TMP, 'design.png')
const runtime = join(TMP, 'runtime.png')
const dInfo = capture(design, false, '202020')
const rInfo = capture(runtime, true, '383838')
if (dInfo.css[0] !== 85 || dInfo.css[1] !== 25) throw new Error(`design canvas ${dInfo.css}`)
if (rInfo.css[0] !== 85 || rInfo.css[1] !== 25) throw new Error(`runtime canvas ${rInfo.css}`)

const dDesign = diff(DESIGN_REF, design, '202020')
const dRuntime = diff(RUNTIME_REF, runtime, '383838')
if (dDesign.diff_pixels !== 0) throw new Error(`设计视图不是 0：${dDesign.diff_pixels}px / ${dDesign.diff_ratio}`)
if (dRuntime.diff_pixels !== 0) throw new Error(`运行时视图不是 0：${dRuntime.diff_pixels}px / ${dRuntime.diff_ratio}`)

console.log('design  0px vs 官方设计参考（291 门禁路径不受影响）')
console.log('runtime 0px vs TestView 运行时参考（「确定」字形 alpha^0.8 生效）')
console.log('PASS p3 button text runtime smoke')
