#!/usr/bin/env node
/**
 * P2 resize 冒烟：A(10,10,20,20)
 *  1) 拖右下角 +20,+10 → size 40x30；撤销回 20x20
 *  2) 拖左上角 +5,+5 → xy 15,15 / size 15x15
 *  3) Shift 拖右下角 +10,+20 → 等比 40x40
 *   node scripts/p2_resize_smoke.mjs
 */
import { mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const ROOT = 'C:/Temp/rea-p2-resize'
const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'

function fixture() {
  rmSync(ROOT, { recursive: true, force: true })
  const pkg = join(ROOT, 'assets/P')
  mkdirSync(pkg, { recursive: true })
  writeFileSync(
    join(pkg, 'package.xml'),
    '<packageDescription id="resizepkg1">\n  <resources>\n    <component id="c1" name="Resize.xml" path="/"/>\n  </resources>\n</packageDescription>\n',
  )
  writeFileSync(
    join(pkg, 'Resize.xml'),
    '<component size="200,120">\n  <displayList>\n    <text id="n0_a" name="a" xy="10,10" size="20,20" text="A"/>\n  </displayList>\n</component>\n',
  )
}

async function comp() {
  const q = new URLSearchParams({ project: ROOT, package: 'P', component: 'Resize.xml' })
  for (let i = 0; i < 10; i++) {
    const r = await fetch(`${BASE}/api/component?${q}`)
    if (r.ok) return r.json()
    await sleep(50)
  }
  throw new Error('api/component 持续失败')
}
const el = (c, id) => c.elements.find((e) => e.id === id)
const xy = (c, id) => el(c, id)?.attrs?.xy
const size = (c, id) => el(c, id)?.attrs?.size
async function waitFor(id, key, want, ms = 6000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const c = await comp()
    if ((key === 'xy' ? xy(c, id) : size(c, id)) === want) return true
    await sleep(100)
  }
  return false
}
async function waitUndo(page) {
  for (let i = 0; i < 60; i++) {
    const ok = await page.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim().startsWith('撤销')); return !!b && !b.disabled })()`)
    if (ok) return
    await sleep(100)
  }
}
async function clickUndo(page) {
  await page.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim().startsWith('撤销')); b && b.click(); return !!b })()`)
}

fixture()
const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Resize.xml`
const browser = await Browser.launch({})
let failed = null
try {
  const page = await browser.firstPage()
  await page.clearOrigin(new URL(BASE).origin)
  await page.navigate(url)
  await page.waitCanvas({ selector: 'canvas', key: 'P/Resize.xml' })
  await sleep(300)
  const info = JSON.parse(
    await page.eval(`(() => {
      const c = document.querySelector('canvas'); const r = c.getBoundingClientRect();
      return JSON.stringify({ rect: [r.left, r.top, r.width, r.height] });
    })()`),
  )
  const [rx, ry, rw, rh] = info.rect
  const css = (x, y) => [rx + (x / 200) * rw, ry + (y / 120) * rh]
  const ev = (t, x, y, shift = false) =>
    `document.querySelector('canvas').dispatchEvent(new PointerEvent('${t}', { clientX: ${x}, clientY: ${y}, bubbles: true, pointerId: 1, buttons: 1, shiftKey: ${shift} }));`
  const drag = async (fromX, fromY, dx, dy, shift = false) => {
    const [cx, cy] = css(fromX, fromY)
    const ddx = (dx / 200) * rw
    const ddy = (dy / 120) * rh
    await page.eval(`(() => { ${ev('pointerdown', cx, cy)} ${ev('pointermove', cx + ddx, cy + ddy, shift)} ${ev('pointerup', cx + ddx, cy + ddy, shift)} return true })()`)
  }

  // 先选中 A：点中心
  const [ax, ay] = css(20, 20)
  await page.eval(`(() => { ${ev('pointerdown', ax, ay)} ${ev('pointerup', ax, ay)} return true })()`)
  await sleep(200)

  // 右下角 +20,+10 → 40x30
  await drag(30, 30, 20, 10)
  if (!(await waitFor('n0_a', 'size', '40,30'))) throw new Error(`右下角 resize 失败：${size(await comp(), 'n0_a')}`)
  if (xy(await comp(), 'n0_a') !== '10,10') throw new Error('右下角 resize 不应改 xy')
  console.log('resize se ok: 20x20 -> 40x30')
  await waitUndo(page)
  await clickUndo(page)
  if (!(await waitFor('n0_a', 'size', '20,20'))) throw new Error(`撤销后 size 没回：${size(await comp(), 'n0_a')}`)

  // 左上角 +5,+5 → xy 15,15 / 15x15
  await waitUndo(page)
  await drag(10, 10, 5, 5)
  if (!(await waitFor('n0_a', 'size', '15,15'))) throw new Error(`左上角 resize 失败：${size(await comp(), 'n0_a')}`)
  if (!(await waitFor('n0_a', 'xy', '15,15'))) throw new Error(`左上角 resize xy 失败：${xy(await comp(), 'n0_a')}`)
  console.log('resize nw ok: -> 15,15 15x15')
  await waitUndo(page)
  await clickUndo(page)
  if (!(await waitFor('n0_a', 'size', '20,20'))) throw new Error('第二次撤销失败')
  if (!(await waitFor('n0_a', 'xy', '10,10'))) throw new Error('第二次撤销 xy 失败')

  // Shift 等比：右下角 +10,+20 → 40x40
  await waitUndo(page)
  await drag(30, 30, 10, 20, true)
  if (!(await waitFor('n0_a', 'size', '40,40'))) throw new Error(`Shift 等比失败：${size(await comp(), 'n0_a')}`)
  console.log('resize shift ok: 20x20 -> 40x40')
  console.log('PASS p2 resize smoke')
} catch (e) {
  failed = e
  console.error('FAIL p2 resize smoke:', e.message)
} finally {
  await browser.close()
}
process.exit(failed ? 1 : 0)
