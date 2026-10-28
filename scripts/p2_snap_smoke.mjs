#!/usr/bin/env node
/**
 * P2 吸附冒烟：两个文本元素 A(10,10) / B(100,10)，把 B 拖到接近 A 左缘，
 * 应吸附到 x=10；按住 Alt 拖到 x=13 则不应吸附。用 CDP 合成 PointerEvent。
 *   node scripts/p2_snap_smoke.mjs
 */
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const ROOT = 'C:/Temp/rea-p2-snap'
const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'

function fixture() {
  rmSync(ROOT, { recursive: true, force: true })
  const pkg = join(ROOT, 'assets/P')
  mkdirSync(pkg, { recursive: true })
  writeFileSync(
    join(pkg, 'package.xml'),
    '<packageDescription id="snappkg1">\n  <resources>\n    <component id="c1" name="Snap.xml" path="/"/>\n  </resources>\n</packageDescription>\n',
  )
  writeFileSync(
    join(pkg, 'Snap.xml'),
    '<component size="200,100">\n  <displayList>\n    <text id="n0_a" name="a" xy="10,10" size="20,20" text="A"/>\n    <text id="n1_b" name="b" xy="100,10" size="20,20" text="B"/>\n  </displayList>\n</component>\n',
  )
}

async function comp() {
  const q = new URLSearchParams({ project: ROOT, package: 'P', component: 'Snap.xml' })
  const r = await fetch(`${BASE}/api/component?${q}`)
  if (!r.ok) throw new Error(`api/component ${r.status}`)
  return r.json()
}
const xy = (c, id) => c.elements.find((e) => e.id === id)?.attrs?.xy

async function waitXy(id, want, ms = 5000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const got = xy(await comp(), id)
    if (got === want) return true
    await sleep(100)
  }
  return false
}

fixture()
if (!existsSync(ROOT)) throw new Error('fixture 创建失败')
const before = await comp()
const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Snap.xml`
const browser = await Browser.launch({})
let failed = null
try {
  const page = await browser.firstPage()
  await page.clearOrigin(new URL(BASE).origin)
  await page.navigate(url)
  await page.waitCanvas({ selector: 'canvas', key: 'P/Snap.xml' })
  await sleep(300)
  const info = JSON.parse(
    await page.eval(`(() => {
      const c = document.querySelector('canvas'); const r = c.getBoundingClientRect();
      const hit = window.__reaHitTestCss(r.left + r.width * (110/200), r.top + r.height * (20/100));
      return JSON.stringify({ rect: [r.left, r.top, r.width, r.height], hit: hit && { id: hit.id } });
    })()`),
  )
  if (!info.hit || info.hit.id !== 'n1_b') throw new Error(`没有命中 B：${JSON.stringify(info)}`)
  const [rx, ry, rw, rh] = info.rect
  const cx = rx + rw * (110 / 200)
  const cy = ry + rh * (20 / 100)
  const dx = rw * (-88 / 200) // 设计 100 -> 12，应吸附回 10

  await page.eval(`(() => {
    const c = document.querySelector('canvas');
    const mk = (t, px, py, alt) => new PointerEvent(t, { clientX: px, clientY: py, bubbles: true, pointerId: 1, buttons: 1, altKey: !!alt });
    c.dispatchEvent(mk('pointerdown', ${cx}, ${cy}, false));
    c.dispatchEvent(mk('pointermove', ${cx + dx}, ${cy}, false));
    c.dispatchEvent(mk('pointerup', ${cx + dx}, ${cy}, false));
    return true;
  })()`)
  if (!(await waitXy('n1_b', '10,10'))) throw new Error(`吸附失败，当前 ${xy(await comp(), 'n1_b')}`)
  console.log('snap ok: n1_b -> 10,10')

  // 等命令层 reload/validate 完（busy 期间 onCanvasMove 会直接返回）
  for (let i = 0; i < 60; i++) {
    const ok = await page.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim().startsWith('撤销')); return !!b && !b.disabled })()`)
    if (ok) break
    await sleep(100)
  }

  // Alt 关闭吸附：从 10 拖 +3 设计 px，期望 13（不吸到 10）
  const c2x = rx + rw * (20 / 200)
  const c2y = ry + rh * (20 / 100)
  const d2 = rw * (3 / 200)
  await page.eval(`(() => {
    const c = document.querySelector('canvas');
    const mk = (t, px, py, alt) => new PointerEvent(t, { clientX: px, clientY: py, bubbles: true, pointerId: 2, buttons: 1, altKey: !!alt });
    c.dispatchEvent(mk('pointerdown', ${c2x}, ${c2y}, false));
    c.dispatchEvent(mk('pointermove', ${c2x + d2}, ${c2y}, true));
    c.dispatchEvent(mk('pointerup', ${c2x + d2}, ${c2y}, true));
    return true;
  })()`)
  if (!(await waitXy('n1_b', '13,10'))) throw new Error(`Alt 关闭吸附失败，当前 ${xy(await comp(), 'n1_b')}`)
  console.log('alt ok: n1_b -> 13,10')
  console.log('PASS p2 snap smoke')
} catch (e) {
  failed = e
  console.error('FAIL p2 snap smoke:', e.message)
} finally {
  await browser.close()
}
process.exit(failed ? 1 : 0)
