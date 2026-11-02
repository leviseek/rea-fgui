#!/usr/bin/env node
/**
 * Pixi/Canvas2D 像素覆盖测量：逐组件在 ?renderer=pixi 下抓 .pixi-canvas，
 * 再抓同组件 Canvas2D 画布，imgdiff 记录差异比；同时统计未覆盖回退原因。
 *
 *   node scripts/pixi_coverage.mjs [--keys scripts/sets/287.txt]
 *     [--base http://127.0.0.1:7879] [--project C:/Temp/fgui-baseline2]
 *     [--out C:/Temp/rea-pixi-coverage.json] [--max 0]
 *
 * 需要 viewer 服务（未绑定工程的实例，或与 --project 一致的绑定实例）和 Chrome。
 * 组件 key 一行一个 `包/组件.xml`，# 开头为注释。
 */
import { spawnSync } from 'node:child_process'
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}
const BASE = opt('base', 'http://127.0.0.1:7879')
const PROJECT = opt('project', 'C:/Temp/fgui-baseline2')
const KEYS = resolve(opt('keys', 'scripts/sets/287.txt'))
const OUT = opt('out', 'C:/Temp/rea-pixi-coverage.json')
const MAX = Number(opt('max', '0')) || 0
const IMGDIFF = resolve('target/release/imgdiff.exe')
const CHROME = opt('chrome', 'C:/Program Files/Google/Chrome/Application/chrome.exe')
const PROFILE = opt('profile', 'C:/Temp/fgui-cdp-pixi-coverage')

const keys = readFileSync(KEYS, 'utf8')
  .split(/\r?\n/)
  .map((s) => s.trim())
  .filter((s) => s && !s.startsWith('#'))
  .slice(0, MAX || undefined)
if (!keys.length) throw new Error(`没有 key：${KEYS}`)
if (!existsSync(IMGDIFF)) throw new Error(`缺 imgdiff：${IMGDIFF}`)

const q = (o) => new URLSearchParams({ project: PROJECT, flat: '1', scale: '1', ...o })
const browser = await Browser.launch({ chrome: CHROME, profile: PROFILE, lockWait: 60000 })
const page = await browser.firstPage()
const rows = []
try {
  for (const key of keys) {
    const [pkg, file] = key.split('/')
    const state = async () => {
      try {
        await page.navigate(`${BASE}/?${q({ package: pkg, component: file, renderer: 'pixi' })}`)
        await page.waitCanvas({ selector: 'canvas', ready: '' })
      } catch (e) {
        return { renderer: 'error', unsupported: 0, note: String(e), items: 0, key }
      }
      await sleep(150)
      return page.eval(`(() => {
        const m = document.querySelector('.canvas-box canvas')
        const p = document.querySelector('.pixi-canvas')
        return { renderer: m?.dataset.renderer || '', unsupported: Number(m?.dataset.unsupported || 0),
                 note: document.querySelector('.pixi-note')?.textContent.trim() || '',
                 items: Number(p?.dataset.items || 0), key: m?.dataset.key || '' }
      })()`)
    }
    const st = await state()
    let diff = null
    if (st.renderer === 'pixi') {
      try {
        writeFileSync('C:/Temp/pixi-cov-gl.png', await page.canvasPng('.pixi-canvas'))
        await page.navigate(`${BASE}/?${q({ package: pkg, component: file })}`)
        await page.waitCanvas({ selector: 'canvas', ready: '' })
        await sleep(150)
        writeFileSync('C:/Temp/pixi-cov-c2d.png', await page.canvasPng('canvas'))
        const r = spawnSync(
          IMGDIFF,
          ['--a', 'C:/Temp/pixi-cov-c2d.png', '--b', 'C:/Temp/pixi-cov-gl.png', '--bg', '202020'],
          { encoding: 'utf8' },
        )
        diff = JSON.parse(r.stdout).diff_ratio
      } catch {
        diff = null
      }
    }
    rows.push({ key, ...st, diff })
    const d = diff == null ? '-' : `${(diff * 100).toFixed(3)}%`
    console.log(`${key}\t${st.renderer}\t${d}\t${st.note}`)
  }
} finally {
  await browser.close()
}
writeFileSync(OUT, JSON.stringify(rows, null, 2))
const ok = rows.filter((r) => r.renderer === 'pixi')
const fb = rows.filter((r) => r.renderer !== 'pixi')
const zero = ok.filter((r) => r.diff === 0).length
const le05 = ok.filter((r) => r.diff != null && r.diff <= 0.005).length
const worst = ok
  .filter((r) => r.diff != null)
  .sort((a, b) => b.diff - a.diff)
  .slice(0, 10)
console.log(
  `\ncovered ${ok.length}/${rows.length}；0 差异 ${zero}；≤0.5% ${le05}` +
    `；回退 ${fb.length}${fb.length ? `（${[...new Set(fb.map((r) => r.note))].join(' / ')}）` : ''}`,
)
if (worst.length) console.log(worst.map((r) => `  ${r.key} ${(r.diff * 100).toFixed(3)}%`).join('\n'))
console.log(`results: ${OUT}`)