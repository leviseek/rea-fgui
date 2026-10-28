#!/usr/bin/env node
/**
 * P2 交互冒烟：画布点选 → 拖拽 → /api/commands 写回 → 撤销 → 重做。
 * 只对**工程副本**跑（会改文件）；默认 C:/Temp/rea-p2。
 *   node scripts/p2_smoke.mjs [--project C:/Temp/rea-p2] [--package Basic] [--component Button.xml]
 */
import { Browser, sleep } from './lib/cdp.mjs'

const args = process.argv.slice(2)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}
const PROJECT = opt('project', 'C:/Temp/rea-p2')
const PKG = opt('package', 'Basic')
const COMP = opt('component', 'Button.xml')
const BASE = opt('base', 'http://127.0.0.1:7879')

async function comp() {
  const q = new URLSearchParams({ project: PROJECT, package: PKG, component: COMP })
  const r = await fetch(`${BASE}/api/component?${q}`)
  if (!r.ok) throw new Error(`api/component ${r.status}`)
  return r.json()
}
const xyOf = (c, id) => {
  const el = c.elements.find((e) => e.id === id)
  return el?.attrs?.xy ?? null
}

const before = await comp()
const url = `${BASE}/?project=${encodeURIComponent(PROJECT)}&package=${encodeURIComponent(PKG)}&component=${encodeURIComponent(COMP)}`
const browser = await Browser.launch({})
let failed = null
try {
  const page = await browser.firstPage()
  await page.clearOrigin(new URL(BASE).origin)
  await page.navigate(url)
  await page.waitCanvas({ selector: 'canvas', key: `${PKG}/${COMP}` })
  await sleep(300)
  const info = JSON.parse(
    await page.eval(`(() => {
      const c = document.querySelector('canvas');
      const r = c.getBoundingClientRect();
      const hit = window.__reaHitTestCss && window.__reaHitTestCss(r.left + r.width / 2, r.top + r.height / 2);
      return JSON.stringify({ rect: [r.left, r.top, r.width, r.height], hit: hit && { id: hit.id, depth: hit.depth } });
    })()`),
  )
  if (!info.hit) throw new Error('中心点没有命中元素（scene 未生成？）')
  const id = info.hit.id
  const orig = xyOf(before, id)
  if (!orig) throw new Error(`组件 JSON 里没有 ${id}`)

  const [x, y, w, h] = info.rect
  const cx = x + w / 2
  const cy = y + h / 2
  await page.eval(`(() => {
    const c = document.querySelector('canvas');
    const mk = (t, px, py) => new PointerEvent(t, { clientX: px, clientY: py, bubbles: true, pointerId: 1, buttons: 1, altKey: true });
    c.dispatchEvent(mk('pointerdown', ${cx}, ${cy}));
    c.dispatchEvent(mk('pointermove', ${cx + 20}, ${cy + 10}));
    c.dispatchEvent(mk('pointerup', ${cx + 20}, ${cy + 10}));
    return true;
  })()`)

  let moved = null
  for (let i = 0; i < 40; i++) {
    await sleep(100)
    moved = xyOf(await comp(), id)
    if (moved !== orig) break
  }
  if (!moved || moved === orig) throw new Error(`拖拽没有写回（xy 仍是 ${orig}）`)
  console.log(`drag ok: ${id} ${orig} -> ${moved}`)

  // 写回后 App 还要 reload + validate，undo 按钮在 busy 期间是 disabled；等它可用再点。
  const waitEnabled = async (label) => {
    for (let i = 0; i < 60; i++) {
      const ok = await page.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim().startsWith('${label}')); return !!b && !b.disabled })()`)
      if (ok) return true
      await sleep(100)
    }
    return false
  }
  if (!(await waitEnabled('撤销'))) throw new Error('撤销按钮一直是 disabled（busy 未结束？）')

  const clickUndo = async (label) =>
    page.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim().startsWith('${label}')); if (!b || b.disabled) return false; b.click(); return true })()`)
  if (!(await waitEnabled('撤销')) || !(await clickUndo('撤销'))) throw new Error('撤销按钮不可用')
  let back = null
  for (let i = 0; i < 40; i++) {
    await sleep(100)
    back = xyOf(await comp(), id)
    if (back === orig) break
  }
  if (back !== orig) throw new Error(`撤销没有回到 ${orig}（当前 ${back}）`)
  console.log(`undo ok: ${id} -> ${back}`)

  if (!(await waitEnabled('重做')) || !(await clickUndo('重做'))) throw new Error('重做按钮不可用')
  let again = null
  for (let i = 0; i < 40; i++) {
    await sleep(100)
    again = xyOf(await comp(), id)
    if (again === moved) break
  }
  if (again !== moved) throw new Error(`重做没有回到 ${moved}（当前 ${again}）`)
  console.log(`redo ok: ${id} -> ${again}`)
  console.log('PASS p2 smoke')
} catch (e) {
  failed = e
  console.error('FAIL p2 smoke:', e.message)
} finally {
  await browser.close()
}
process.exit(failed ? 1 : 0)
