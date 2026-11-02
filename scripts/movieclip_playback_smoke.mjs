#!/usr/bin/env node
/**
 * movieclip 播放时序冒烟：
 *   1) `mcTime=<ms>` 按 .jta delay 定格：0→f0、50→f1、100→f2、250→f0（循环）；
 *      抓图与官方 `refs/runtime-mc/ref/..._f<N>.png` 逐像素比（期望 0px）。
 *   2) 真实运行时（无 mcTime）画布按 30fps 重绘，dataset.mcFrame 会推进。
 *
 * 前置：oracle 副本 C:/Temp/rea-oracle2（含 McProbe fixture）+ viewer 起在 7879。
 *   node scripts/movieclip_playback_smoke.mjs [--base http://127.0.0.1:7879]
 */
import { spawnSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const args = process.argv.slice(2)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}
const BASE = opt('base', 'http://127.0.0.1:7879').replace(/\/$/, '')
const PROJECT = opt('project', 'C:/Temp/rea-oracle2')
const REF = resolve('refs/runtime-mc/ref')
const IMGDIFF = resolve('target/release/imgdiff.exe')
const CHROME = opt('chrome', 'C:/Program Files/Google/Chrome/Application/chrome.exe')

const urlFor = (extra) => {
  const q = new URLSearchParams({
    project: PROJECT,
    package: 'Builder',
    component: 'McProbe.xml',
    runtime: '1',
    scale: '1',
    bg: '999999',
    ...extra,
  })
  return `${BASE}/?${q}`
}

async function checkHealth() {
  const r = await fetch(`${BASE}/api/health`).catch(() => null)
  if (!r || !r.ok) throw new Error(`viewer 不可用：${BASE}`)
}

function capture(extra, out) {
  const r = spawnSync(
    process.execPath,
    [
      'scripts/capture_stage.mjs',
      '--out',
      out,
      '--url',
      urlFor({ ...extra, flat: '1' }),
      '--canvas-data',
      '--eval',
      "document.querySelector('canvas').dataset.mcFrame",
    ],
    { encoding: 'utf8', timeout: 180000 },
  )
  if (r.status !== 0 || !existsSync(out)) {
    throw new Error(`capture 失败：${(r.stderr || r.stdout || '').slice(-500)}`)
  }
  const m = /EVAL "([^"]*)"/.exec(r.stdout || '')
  return m ? m[1] : null
}

function diffPixels(ref, actual) {
  const r = spawnSync(IMGDIFF, ['--a', ref, '--b', actual], { encoding: 'utf8' })
  try {
    return JSON.parse(r.stdout).diff_pixels
  } catch {
    throw new Error(`imgdiff 无输出：${(r.stderr || '').slice(-300)}`)
  }
}

async function main() {
  if (!existsSync(join(PROJECT, 'assets/Builder/McProbe.xml'))) {
    console.error(`缺 McProbe fixture：${PROJECT}（先跑 node scripts/movieclip_fixture.mjs）`)
    return 2
  }
  await checkHealth()
  const dir = mkdtempSync(join(tmpdir(), 'rea-mc-play-'))

  // 1) mcTime 定格 → 官方帧参考
  const cases = [
    { t: 0, f: 0 },
    { t: 50, f: 1 },
    { t: 100, f: 2 },
    { t: 250, f: 0 },
  ]
  for (const c of cases) {
    const out = join(dir, `t${c.t}.png`)
    const got = capture({ mcTime: String(c.t) }, out)
    if (got !== `n1:${c.f}`) throw new Error(`mcTime=${c.t} 期望 n1:${c.f}，实际 ${got}`)
    const ref = join(REF, `Builder__McProbe__mc_mc_f${c.f}.png`)
    if (!existsSync(ref)) throw new Error(`缺参考帧 ${ref}`)
    const px = diffPixels(ref, out)
    if (px !== 0) throw new Error(`mcTime=${c.t} 与官方 f${c.f} 差 ${px}px`)
    console.log(`  mcTime=${c.t} -> f${c.f}  0px`)
  }

  // 2) 显式 mc=<name>:<frame> 优先于 mcTime
  const outExplicit = join(dir, 'explicit.png')
  const gotExplicit = capture({ mc: 'mc:3', mcTime: '100' }, outExplicit)
  if (gotExplicit !== 'n1:3') throw new Error(`显式帧应压过 mcTime，实际 ${gotExplicit}`)
  const pxExplicit = diffPixels(join(REF, 'Builder__McProbe__mc_mc_f3.png'), outExplicit)
  if (pxExplicit !== 0) throw new Error(`显式帧 f3 差 ${pxExplicit}px`)
  console.log('  mc=mc:3 + mcTime=100 -> f3  0px')

  // 3) 真实运行时播放：同一页面隔 250ms 采样，帧号必须推进
  const browser = await Browser.launch({ chrome: CHROME })
  try {
    const page = await browser.firstPage()
    const url = urlFor({})
    await page.clearOrigin(new URL(BASE).origin)
    await page.navigate(url)
    await page.waitCanvas({ selector: 'canvas', key: 'Builder/McProbe.xml' })
    await sleep(600)
    const samples = []
    for (let i = 0; i < 6; i++) {
      samples.push(await page.eval("document.querySelector('canvas').dataset.mcFrame"))
      await sleep(120)
    }
    const frames = samples.map((s) => Number(String(s).split(':')[1]))
    if (!frames.every((n) => Number.isFinite(n))) throw new Error(`帧号异常：${samples}`)
    if (new Set(frames).size < 2) throw new Error(`播放没有推进：${samples}`)
    console.log(`  runtime playback frames: ${frames.join(',')}`)
  } finally {
    await browser.close()
  }

  console.log('PASS: movieclip playback（时序/循环/显式帧/实时推进）')
  return 0
}

main()
  .then((code) => process.exit(code))
  .catch((e) => {
    console.error(`FAIL: ${e.message}`)
    process.exit(1)
  })