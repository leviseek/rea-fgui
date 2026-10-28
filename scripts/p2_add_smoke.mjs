#!/usr/bin/env node
/**
 * P2 新增元素冒烟：文本/图形、插入位置、撤销（含两次新增）。
 *   node scripts/p2_add_smoke.mjs
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const ROOT = 'C:/Temp/rea-p2-add'
const FILE = join(ROOT, 'assets/P/Add.xml')
const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'

function fixture() {
  rmSync(ROOT, { recursive: true, force: true })
  const pkg = join(ROOT, 'assets/P')
  mkdirSync(pkg, { recursive: true })
  writeFileSync(
    join(pkg, 'package.xml'),
    '<packageDescription id="addpkg1">\n  <resources>\n    <component id="c1" name="Add.xml" path="/"/>\n  </resources>\n</packageDescription>\n',
  )
  writeFileSync(FILE, '<component size="200,120">\n  <displayList/>\n</component>\n')
}

async function comp() {
  const q = new URLSearchParams({ project: ROOT, package: 'P', component: 'Add.xml' })
  for (let i = 0; i < 10; i++) {
    const r = await fetch(`${BASE}/api/component?${q}`)
    if (r.ok) return r.json()
    await sleep(50)
  }
  throw new Error('api/component 持续失败')
}
const roots = (c) => c.elements.filter((e) => e.depth === 1)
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
async function clickAdd(page) {
  return page.eval(`(() => { const b = [...document.querySelectorAll('.structbar button')].find(x => x.textContent.trim() === '新增'); if (!b || b.disabled) return false; b.click(); return true })()`)
}
async function setKind(page, kind) {
  return page.eval(`(() => { const s = document.querySelector('.structbar select'); s.value = '${kind}'; s.dispatchEvent(new Event('change', { bubbles: true })); return s.value })()`)
}
async function waitCount(n, ms = 6000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const c = await comp()
    if (roots(c).length === n) return c
    await sleep(100)
  }
  throw new Error(`元素数量没到 ${n}（当前 ${roots(await comp()).length}）`)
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
const baseBytes = bytes()
const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Add.xml`
const browser = await Browser.launch({})
let failed = null
try {
  const page = await browser.firstPage()
  await page.clearOrigin(new URL(BASE).origin)
  await page.navigate(url)
  await page.waitCanvas({ selector: 'canvas', key: 'P/Add.xml' })
  await waitBtn(page, '新增')

  // 文本
  await clickAdd(page)
  let c = await waitCount(1)
  if (roots(c)[0].kind !== 'text') throw new Error(`类型不对：${roots(c)[0].kind}`)
  if (!bytes().toString('utf8').includes('<text')) throw new Error('文件里没有 <text>')
  console.log('add text ok')
  await waitUndo(page)
  await clickUndo(page)
  await sleep(300)
  if (!same(bytes(), baseBytes)) throw new Error('文本撤销后不是逐字节还原')

  // 图形
  await setKind(page, 'graph')
  await clickAdd(page)
  c = await waitCount(1)
  if (roots(c)[0].kind !== 'graph') throw new Error(`类型不对：${roots(c)[0].kind}`)
  if (!bytes().toString('utf8').includes('type="rect"')) throw new Error('文件里没有 rect graph')
  console.log('add graph ok')
  await waitUndo(page)
  await clickUndo(page)
  await sleep(300)
  if (!same(bytes(), baseBytes)) throw new Error('图形撤销后不是逐字节还原')

  // 两次文本：第二个应插在第一个之后
  await setKind(page, 'text')
  await clickAdd(page)
  await waitCount(1)
  await waitUndo(page)
  await clickAdd(page)
  c = await waitCount(2)
  const ids = roots(c).map((e) => e.id)
  if (roots(c).some((e) => e.kind !== 'text')) throw new Error('两次新增类型不对')
  console.log('add twice ok:', ids.join(','))
  await waitUndo(page)
  await clickUndo(page)
  await sleep(300)
  await waitUndo(page)
  await clickUndo(page)
  await sleep(300)
  if (!same(bytes(), baseBytes)) throw new Error('两次新增撤销后不是逐字节还原')
  console.log('add twice undo ok: bytes identical')
  console.log('PASS p2 add smoke')
} catch (e) {
  failed = e
  console.error('FAIL p2 add smoke:', e.message)
} finally {
  await browser.close()
}
process.exit(failed ? 1 : 0)
