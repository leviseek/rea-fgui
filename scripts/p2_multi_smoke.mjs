#!/usr/bin/env node
/**
 * P2 多选/框选冒烟：A(10,10) B(100,10) C(100,60)
 *  1) Shift 点选 A+B → 同时拖动 B，A 跟着走，C 不动；
 *  2) 撤销一次，A/B 一起回原位；
 *  3) 空白处框选 A/B/C。
 *   node scripts/p2_multi_smoke.mjs
 */
import { mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const ROOT = 'C:/Temp/rea-p2-multi'
const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'

function fixture() {
  rmSync(ROOT, { recursive: true, force: true })
  const pkg = join(ROOT, 'assets/P')
  mkdirSync(pkg, { recursive: true })
  writeFileSync(
    join(pkg, 'package.xml'),
    '<packageDescription id="multipkg1">\n  <resources>\n    <component id="c1" name="Multi.xml" path="/"/>\n  </resources>\n</packageDescription>\n',
  )
  writeFileSync(
    join(pkg, 'Multi.xml'),
    '<component size="200,120">\n  <displayList>\n    <text id="n0_a" name="a" xy="10,10" size="20,20" text="A"/>\n    <text id="n1_b" name="b" xy="100,10" size="20,20" text="B"/>\n    <text id="n2_c" name="c" xy="100,60" size="20,20" text="C"/>\n  </displayList>\n</component>\n',
  )
}

async function comp() {
  const q = new URLSearchParams({ project: ROOT, package: 'P', component: 'Multi.xml' })
  // 写盘是 truncate+write，轮询可能撞到半截 XML（400）；重试几次即可。
  for (let i = 0; i < 10; i++) {
    const r = await fetch(`${BASE}/api/component?${q}`)
    if (r.ok) return r.json()
    await sleep(50)
  }
  throw new Error('api/component 持续失败')
}
const xy = (c, id) => c.elements.find((e) => e.id === id)?.attrs?.xy
async function waitXy(id, want, ms = 6000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    if (xy(await comp(), id) === want) return true
    await sleep(100)
  }
  return false
}

fixture()
const before = await comp()
const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Multi.xml`
const browser = await Browser.launch({})
let failed = null
try {
  const page = await browser.firstPage()
  await page.clearOrigin(new URL(BASE).origin)
  await page.navigate(url)
  await page.waitCanvas({ selector: 'canvas', key: 'P/Multi.xml' })
  await sleep(300)
  const info = JSON.parse(
    await page.eval(`(() => {
      const c = document.querySelector('canvas'); const r = c.getBoundingClientRect();
      return JSON.stringify({ rect: [r.left, r.top, r.width, r.height] });
    })()`),
  )
  const [rx, ry, rw, rh] = info.rect
  const css = (x, y) => [rx + (x / 200) * rw, ry + (y / 120) * rh]
  const ev = (t, x, y, shift = false, alt = false) =>
    `document.querySelector('canvas').dispatchEvent(new PointerEvent('${t}', { clientX: ${x}, clientY: ${y}, bubbles: true, pointerId: 1, buttons: 1, shiftKey: ${shift}, altKey: ${alt} }));`

  // Shift 点选 A、B
  const [ax, ay] = css(20, 20)
  const [bx, by] = css(110, 20)
  console.log('hits:', await page.eval(`(() => { const c = document.querySelector('canvas'); const r = c.getBoundingClientRect(); const h = (x, y) => window.__reaHitTestCss(r.left + r.width * (x/200), r.top + r.height * (y/120)); return JSON.stringify({ a: h(20,20), b: h(110,20), c: h(110,70) }) })()`))
  await page.eval(`(() => { ${ev('pointerdown', ax, ay, false)} ${ev('pointerup', ax, ay, false)} return true })()`)
  await sleep(150)
  console.log('after A:', (await page.eval(`([...document.querySelectorAll('.section-title')].find(x => x.textContent.trim().startsWith('属性')) || {}).textContent || ''`)))
  await page.eval(`(() => { ${ev('pointerdown', bx, by, true)} ${ev('pointerup', bx, by, true)} return true })()`)
  await sleep(150)
  console.log('after B:', (await page.eval(`([...document.querySelectorAll('.section-title')].find(x => x.textContent.trim().startsWith('属性')) || {}).textContent || ''`)))
  const titleOf = () =>
    page.eval(`([...document.querySelectorAll('.section-title')].find(x => x.textContent.trim().startsWith('属性')) || {}).textContent || ''`)
  const title = await titleOf()
  if (!title.includes('已选 2 个')) throw new Error(`Shift 多选失败：${title}`)

  // 拖 B +20（Alt 关闭吸附）；A 应一起走
  const [bx2, by2] = css(110, 20)
  const d = (20 / 200) * rw
  await page.eval(`(() => { ${ev('pointerdown', bx2, by2)} ${ev('pointermove', bx2 + d, by2, false, true)} ${ev('pointerup', bx2 + d, by2, false, true)} return true })()`)
  if (!(await waitXy('n1_b', '120,10'))) throw new Error(`B 没移动：${xy(await comp(), 'n1_b')}`)
  if (!(await waitXy('n0_a', '30,10'))) throw new Error(`A 没跟着走：${xy(await comp(), 'n0_a')}`)
  if (xy(await comp(), 'n2_c') !== '100,60') throw new Error('C 不应移动')
  console.log('multi drag ok: A/B +20, C unchanged')

  // 撤销一次，A/B 一起回
  for (let i = 0; i < 60; i++) {
    const ok = await page.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim().startsWith('撤销')); return !!b && !b.disabled })()`)
    if (ok) break
    await sleep(100)
  }
  await page.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim().startsWith('撤销')); b && b.click(); return !!b })()`)
  if (!(await waitXy('n1_b', '100,10'))) throw new Error(`撤销后 B 没回：${xy(await comp(), 'n1_b')}`)
  if (!(await waitXy('n0_a', '10,10'))) throw new Error(`撤销后 A 没回：${xy(await comp(), 'n0_a')}`)
  console.log('multi undo ok: A/B restored')

  // 等撤销的 reload/选中恢复跑完，否则它会覆盖随后的框选结果
  for (let i = 0; i < 60; i++) {
    const ok = await page.eval(`(() => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim().startsWith('撤销')); return !!b && !b.disabled })()`)
    if (ok) break
    await sleep(100)
  }

  // 空白处框选 A/B/C
  const [sx, sy] = css(5, 5)
  const [ex, ey] = css(150, 100)
  await page.eval(`(() => { ${ev('pointerdown', sx, sy)} ${ev('pointermove', ex, ey)} ${ev('pointerup', ex, ey)} return true })()`)
  await sleep(250)
  const title2 = await titleOf()
  if (!title2.includes('已选 3 个')) throw new Error(`框选失败：${title2}`)
  console.log('marquee ok: 3 selected')

  // 多选吸附：并集左边缘 10 → 左移 9.5 落在 0.5，应被吸到 0（A/B/C 一起走）
  const [mx0, my0] = css(110, 20)
  const mdx = (-9.5 / 200) * rw
  await page.eval(`(() => { ${ev('pointerdown', mx0, my0)} ${ev('pointermove', mx0 + mdx, my0)} ${ev('pointerup', mx0 + mdx, my0)} return true })()`)
  if (!(await waitXy('n0_a', '0,10'))) throw new Error(`多选吸附失败 A：${xy(await comp(), 'n0_a')}`)
  if (!(await waitXy('n1_b', '90,10'))) throw new Error(`多选吸附失败 B：${xy(await comp(), 'n1_b')}`)
  if (xy(await comp(), 'n2_c') !== '90,60') throw new Error(`多选吸附失败 C：${xy(await comp(), 'n2_c')}`)
  console.log('multi snap ok: union left 0, A/B/C moved together')
  console.log('PASS p2 multi smoke')
} catch (e) {
  failed = e
  console.error('FAIL p2 multi smoke:', e.message)
} finally {
  await browser.close()
}
process.exit(failed ? 1 : 0)
