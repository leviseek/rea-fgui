#!/usr/bin/env node
/**
 * P2 新增资源型元素冒烟：图片 / 组件（选择器 + 初始尺寸 + 渲染 + 撤销逐字节还原）。
 *
 *   node scripts/p2_add_resource_smoke.mjs
 *
 * 只对 C:/Temp 副本跑（会改文件）。资源清单只列**当前文档所在包**：
 *   - 图片初始尺寸读位图固有尺寸（4×3），9grid 也一样；
 *   - 组件初始尺寸取子组件声明尺寸（100×60），并把 `src`/`fileName` 写全；
 *   - 组件选择器排除当前文档自己（禁止自实例化）。
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const ROOT = 'C:/Temp/rea-p2-res-add'
const FILE = join(ROOT, 'assets/P/Target.xml')
const THING = join(ROOT, 'assets/P/Thing.xml')
const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'
// 4×3 纯色 PNG（不是 1×1，能证明确实读了固有尺寸）
const PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAQAAAADCAYAAAC09K7GAAAAEklEQVR4nGM4YaPxHxkzEBQAAJRRGgXZ7pF4AAAAAElFTkSuQmCC',
  'base64',
)

function fixture() {
  rmSync(ROOT, { recursive: true, force: true })
  const pkg = join(ROOT, 'assets/P')
  mkdirSync(pkg, { recursive: true })
  writeFileSync(
    join(pkg, 'package.xml'),
    '<packageDescription id="respkg01">\n  <resources>\n    <component id="c1" name="Target.xml" path="/"/>\n    <component id="c2" name="Thing.xml" path="/"/>\n    <image id="i1" name="dot.png" path="/"/>\n  </resources>\n</packageDescription>\n',
  )
  writeFileSync(FILE, '<component size="200,120">\n  <displayList/>\n</component>\n')
  writeFileSync(
    THING,
    '<component size="100,60">\n  <displayList>\n    <text id="n2" name="label" xy="8,8" size="84,44" text="Thing" fontSize="12" color="#ffffff"/>\n  </displayList>\n</component>\n',
  )
  writeFileSync(join(pkg, 'dot.png'), PNG)
}

async function comp() {
  const q = new URLSearchParams({ project: ROOT, package: 'P', component: 'Target.xml' })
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

async function setKind(page, kind) {
  return page.eval(`(() => {
    const s = document.querySelector('.structbar select.kind')
    s.value = '${kind}'
    s.dispatchEvent(new Event('change', { bubbles: true }))
    return s.value
  })()`)
}

async function resOptions(page) {
  return JSON.parse(
    await page.eval(`JSON.stringify([...((document.querySelector('.structbar select.res')||{options:[]}).options || [])].map(o => o.textContent.trim()))`),
  )
}

async function waitRes(page, label, ms = 6000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    if ((await resOptions(page)).includes(label)) return
    await sleep(100)
  }
  throw new Error(`资源选择器里没有 ${label}（当前 ${(await resOptions(page)).join(' | ')}）`)
}

async function chooseRes(page, label) {
  return page.eval(`(() => {
    const s = document.querySelector('.structbar select.res')
    if (!s) return false
    const opt = [...s.options].find(o => o.textContent.trim() === ${JSON.stringify(label)})
    if (!opt) return false
    s.value = opt.value
    s.dispatchEvent(new Event('change', { bubbles: true }))
    return true
  })()`)
}

async function clickAdd(page) {
  return page.eval(`(() => {
    const b = [...document.querySelectorAll('.structbar button')].find(x => x.textContent.trim() === '新增')
    if (!b || b.disabled) return false
    b.click()
    return true
  })()`)
}

async function waitCount(n, ms = 8000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const c = await comp()
    if (roots(c).length === n) return c
    await sleep(100)
  }
  throw new Error(`元素数量没到 ${n}（当前 ${roots(await comp()).length}）`)
}

async function waitScene(page, n, ms = 8000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const got = Number(await page.eval(`(document.querySelector('canvas')||{dataset:{}}).dataset.sceneCount || -1`))
    if (got === n) return
    await sleep(100)
  }
  throw new Error(`场景元素数量没到 ${n}（当前 ${await page.eval(`(document.querySelector('canvas')||{dataset:{}}).dataset.sceneCount`)}）`)
}

async function waitUndo(page, ms = 8000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const ok = await page.eval(`(() => { const b = [...document.querySelectorAll('.top button')].find(x => x.textContent.trim().startsWith('撤销')); return !!b && !b.disabled })()`)
    if (ok) return
    await sleep(100)
  }
  throw new Error('撤销按钮一直不可用')
}

async function clickUndo(page) {
  return page.eval(`(() => { const b = [...document.querySelectorAll('.top button')].find(x => x.textContent.trim().startsWith('撤销')); if (!b || b.disabled) return false; b.click(); return true })()`)
}

fixture()
const baseBytes = bytes()
const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Target.xml`
const browser = await Browser.launch({})
let failed = null
try {
  const page = await browser.firstPage()
  await page.clearOrigin(new URL(BASE).origin)
  await page.navigate(url)
  await page.waitCanvas({ selector: 'canvas', key: 'P/Target.xml' })
  await sleep(300)

  // 1) 图片：资源选择器 + 初始尺寸 = 位图固有尺寸 4×3
  await setKind(page, 'image')
  await waitRes(page, 'dot.png')
  if (!(await chooseRes(page, 'dot.png'))) throw new Error('选不中 dot.png')
  if (!(await clickAdd(page))) throw new Error('新增图片按钮不可用')
  let c = await waitCount(1)
  let img = roots(c)[0]
  if (img.kind !== 'image') throw new Error(`类型不对：${img.kind}`)
  if (img.attrs.src !== 'i1' || img.attrs.fileName !== 'dot.png') throw new Error(`src/fileName 不对：${JSON.stringify(img.attrs)}`)
  if (img.attrs.size !== '4,3') throw new Error(`初始尺寸不是 4,3：${img.attrs.size}`)
  await waitScene(page, 1)
  const scene = JSON.parse(await page.eval('JSON.stringify(window.__reaScene)'))
  if (scene[0]?.kind !== 'image') throw new Error(`渲染出来的不是 image：${JSON.stringify(scene)}`)
  if (scene[0].w !== 4 || scene[0].h !== 3) throw new Error(`渲染尺寸不是 4×3：${scene[0].w}×${scene[0].h}`)
  console.log('add image ok: 4×3 / src+fileName / scene rendered')
  await waitUndo(page)
  if (!(await clickUndo(page))) throw new Error('图片撤销按钮不可用')
  await sleep(400)
  if (!same(bytes(), baseBytes)) throw new Error('图片撤销后不是逐字节还原')
  await waitScene(page, 0)
  console.log('undo image ok')

  // 2) 组件：资源选择器排除当前文档自己（Target.xml），初始尺寸取子组件声明 100×60
  await setKind(page, 'component')
  await waitRes(page, 'Thing.xml')
  const opts = await resOptions(page)
  if (opts.includes('Target.xml')) throw new Error('组件选择器没有排除当前文档 Target.xml')
  if (!(await chooseRes(page, 'Thing.xml'))) throw new Error('选不中 Thing.xml')
  if (!(await clickAdd(page))) throw new Error('新增组件按钮不可用')
  c = await waitCount(1)
  const inst = roots(c)[0]
  if (inst.kind !== 'component') throw new Error(`类型不对：${inst.kind}`)
  if (inst.attrs.src !== 'c2' || inst.attrs.fileName !== 'Thing.xml') throw new Error(`src/fileName 不对：${JSON.stringify(inst.attrs)}`)
  if (inst.attrs.size !== '100,60') throw new Error(`初始尺寸不是 100,60：${inst.attrs.size}`)
  await waitScene(page, 2) // 实例 + 子组件里的 text
  const scene2 = JSON.parse(await page.eval('JSON.stringify(window.__reaScene)'))
  if (!scene2.some((s) => s.kind === 'component' && s.depth === 0 && s.name === 'Thing')) throw new Error(`场景里没有 Thing 实例：${JSON.stringify(scene2)}`)
  console.log('add component ok: 100×60 / self excluded / scene rendered')
  await waitUndo(page)
  if (!(await clickUndo(page))) throw new Error('组件撤销按钮不可用')
  await sleep(400)
  if (!same(bytes(), baseBytes)) throw new Error('组件撤销后不是逐字节还原')
  await waitScene(page, 0)
  console.log('undo component ok')

  // 3) 连续新增图片 + 组件，再撤两次（顺序/批次正确）
  await setKind(page, 'image')
  await waitRes(page, 'dot.png')
  await clickAdd(page)
  await waitCount(1)
  await setKind(page, 'component')
  await waitRes(page, 'Thing.xml')
  await clickAdd(page)
  c = await waitCount(2)
  if (roots(c).map((e) => e.kind).join(',') !== 'image,component') throw new Error(`顺序不对：${roots(c).map((e) => e.kind)}`)
  await waitUndo(page)
  await clickUndo(page)
  await sleep(250)
  c = await waitCount(1)
  if (roots(c)[0].kind !== 'image') throw new Error('第一次撤销没有只撤掉组件')
  await waitUndo(page)
  await clickUndo(page)
  await waitCount(0)
  if (!same(bytes(), baseBytes)) throw new Error('连续新增撤销后不是逐字节还原')
  console.log('add twice + undo twice ok')
} catch (e) {
  failed = e
} finally {
  await browser.close()
}
if (failed) {
  console.error(failed instanceof Error ? failed.message : failed)
  process.exit(1)
}
console.log('PASS p2 add resource smoke')