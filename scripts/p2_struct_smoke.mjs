#!/usr/bin/env node
/**
 * P2 结构编辑冒烟：克隆 / 删除带子节点的 list / 多选删除 / 上移 + 撤销逐字节还原。
 *   node scripts/p2_struct_smoke.mjs
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const ROOT = 'C:/Temp/rea-p2-struct'
const FILE = join(ROOT, 'assets/P/Struct.xml')
const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'

function fixture() {
  rmSync(ROOT, { recursive: true, force: true })
  const pkg = join(ROOT, 'assets/P')
  mkdirSync(pkg, { recursive: true })
  writeFileSync(
    join(pkg, 'package.xml'),
    '<packageDescription id="structpkg1">\n  <resources>\n    <component id="c1" name="Struct.xml" path="/"/>\n  </resources>\n</packageDescription>\n',
  )
  writeFileSync(
    FILE,
    '<component size="200,120">\n  <displayList>\n    <text id="n0_a" name="a" xy="10,10" size="20,20" text="A"/>\n    <text id="n1_b" name="b" xy="50,10" size="20,20" text="B"/>\n    <text id="n2_c" name="c" xy="90,10" size="20,20" text="C"/>\n    <list id="n3_list" name="items" xy="10,60" size="100,40">\n      <item title="X"/>\n      <item title="Y"/>\n    </list>\n  </displayList>\n</component>\n',
  )
}

async function comp() {
  const q = new URLSearchParams({ project: ROOT, package: 'P', component: 'Struct.xml' })
  for (let i = 0; i < 10; i++) {
    const r = await fetch(`${BASE}/api/component?${q}`)
    if (r.ok) return r.json()
    await sleep(50)
  }
  throw new Error('api/component 持续失败')
}
const roots = (c) => c.elements.filter((e) => e.depth === 1).map((e) => e.id)
const bytes = () => readFileSync(FILE)
const same = (a, b) => a.length === b.length && a.equals(b)

async function waitBtn(page, label, ms = 6000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const ok = await page.eval(`(() => { const b = [...document.querySelectorAll('.structbar button')].find(x => x.textContent.trim() === '${label}'); return !!b && !b.disabled })()`)
    if (ok) return true
    await sleep(100)
  }
  return false
}
async function clickBtn(page, label) {
  return page.eval(`(() => { const b = [...document.querySelectorAll('.structbar button')].find(x => x.textContent.trim() === '${label}'); if (!b || b.disabled) return false; b.click(); return true })()`)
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
const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Struct.xml`
const browser = await Browser.launch({})
let failed = null
try {
  const page = await browser.firstPage()
  await page.clearOrigin(new URL(BASE).origin)
  await page.navigate(url)
  await page.waitCanvas({ selector: 'canvas', key: 'P/Struct.xml' })
  await sleep(300)
  const info = JSON.parse(
    await page.eval(`(() => { const c = document.querySelector('canvas'); const r = c.getBoundingClientRect(); return JSON.stringify({ rect: [r.left, r.top, r.width, r.height] }) })()`),
  )
  const [rx, ry, rw, rh] = info.rect
  const css = (x, y) => [rx + (x / 200) * rw, ry + (y / 120) * rh]
  const ev = (t, x, y, shift = false) =>
    `document.querySelector('canvas').dispatchEvent(new PointerEvent('${t}', { clientX: ${x}, clientY: ${y}, bubbles: true, pointerId: 1, buttons: 1, shiftKey: ${shift} }));`
  const click = async (x, y, shift = false) => {
    const [px, py] = css(x, y)
    await page.eval(`(() => { ${ev('pointerdown', px, py, shift)} ${ev('pointerup', px, py, shift)} return true })()`)
    await sleep(150)
  }
  const baseBytes = bytes()
  const baseRoots = roots(await comp())

  // 克隆 B
  await click(60, 20)
  if (!(await waitBtn(page, '克隆'))) throw new Error('克隆按钮不可用')
  await clickBtn(page, '克隆')
  let c = null
  for (let i = 0; i < 60; i++) {
    await sleep(100)
    c = await comp()
    if (roots(c).length === baseRoots.length + 1) break
  }
  if (roots(c).length !== baseRoots.length + 1) throw new Error(`克隆后元素数不对：${roots(c).length}`)
  const cloneId = roots(c).find((id) => !baseRoots.includes(id))
  console.log('clone ok:', cloneId)
  await waitUndo(page)
  await clickUndo(page)
  await sleep(300)
  if (!same(bytes(), baseBytes)) throw new Error('克隆撤销后文件不是逐字节还原')
  console.log('clone undo ok: bytes identical')

  // 删除带 item 的 list
  await click(60, 80)
  const beforeList = bytes()
  if (!(await waitBtn(page, '删除'))) throw new Error('删除按钮不可用')
  await clickBtn(page, '删除')
  for (let i = 0; i < 40; i++) {
    await sleep(100)
    if (!readFileSync(FILE, 'utf8').includes('<list')) break
  }
  if (readFileSync(FILE, 'utf8').includes('<list')) throw new Error('list 没被删除')
  await waitUndo(page)
  await clickUndo(page)
  await sleep(300)
  if (!same(bytes(), beforeList)) throw new Error('删除 list 撤销后不是逐字节还原（子节点/缩进丢了）')
  console.log('delete list + undo ok: bytes identical')

  // 多选删除 A+B
  await click(20, 20)
  await click(60, 20, true)
  const beforeMulti = bytes()
  if (!(await waitBtn(page, '删除'))) throw new Error('多选删除按钮不可用')
  await clickBtn(page, '删除')
  await sleep(400)
  let gone = await comp()
  if (roots(gone).includes('n0_a') || roots(gone).includes('n1_b')) throw new Error('多选删除没生效')
  await waitUndo(page)
  await clickUndo(page)
  await sleep(300)
  if (!same(bytes(), beforeMulti)) throw new Error('多选删除撤销后不是逐字节还原')
  console.log('multi delete + undo ok: bytes identical')

  // 上移 C：A B C list -> A C B list
  await click(100, 20)
  const beforeMove = bytes()
  if (!(await waitBtn(page, '上移'))) throw new Error('上移按钮不可用')
  await clickBtn(page, '上移')
  await sleep(400)
  const moved = roots(await comp())
  if (moved.join(',') !== 'n0_a,n2_c,n1_b,n3_list') throw new Error(`上移结果不对：${moved}`)
  console.log('move up ok:', moved.join(','))
  await waitUndo(page)
  await clickUndo(page)
  await sleep(300)
  if (!same(bytes(), beforeMove)) throw new Error('上移撤销后不是逐字节还原')
  console.log('move undo ok: bytes identical')

  console.log('PASS p2 struct smoke')
} catch (e) {
  failed = e
  console.error('FAIL p2 struct smoke:', e.message)
} finally {
  await browser.close()
}
process.exit(failed ? 1 : 0)
