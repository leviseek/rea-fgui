#!/usr/bin/env node
/**
 * P2 进入子组件冒烟：双击画布进入实例 → 面包屑/URL → 在子组件里改属性 → 返回。
 *
 *   node scripts/p2_enter_smoke.mjs
 *
 * 只对 C:/Temp 副本跑（会改文件）。覆盖：
 *   - 同包实例（P/Outer.xml → P/Inner.xml）；
 *   - 跨包实例（`pkg` 写包 id：P/Outer.xml → Q/Leaf.xml），写入必须落在 Q 而不是根包 P；
 *   - 面包屑返回 / Esc 返回 / 元素列表双击 / `path=` URL 复现；
 *   - 每层控制器页状态随面包屑保存/恢复。
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const ROOT = 'C:/Temp/rea-p2-enter'
const BASE = process.env.REA_BASE || 'http://127.0.0.1:7879'
const FILES = {
  pkgP: join(ROOT, 'assets/P/package.xml'),
  pkgQ: join(ROOT, 'assets/Q/package.xml'),
  outer: join(ROOT, 'assets/P/Outer.xml'),
  inner: join(ROOT, 'assets/P/Inner.xml'),
  leaf: join(ROOT, 'assets/Q/Leaf.xml'),
}

function fixture() {
  rmSync(ROOT, { recursive: true, force: true })
  mkdirSync(join(ROOT, 'assets/P'), { recursive: true })
  mkdirSync(join(ROOT, 'assets/Q'), { recursive: true })
  writeFileSync(
    FILES.pkgP,
    '<packageDescription id="enterpk1">\n  <resources>\n    <component id="c1" name="Outer.xml" path="/"/>\n    <component id="c2" name="Inner.xml" path="/"/>\n  </resources>\n</packageDescription>\n',
  )
  writeFileSync(
    FILES.pkgQ,
    '<packageDescription id="enterpk2">\n  <resources>\n    <component id="q1" name="Leaf.xml" path="/"/>\n  </resources>\n</packageDescription>\n',
  )
  writeFileSync(
    FILES.outer,
    '<component size="200,120">\n  <controller name="align" pages="0,left,1,center" selected="0"/>\n  <displayList>\n    <component id="inner1" name="inner" src="c2" fileName="Inner.xml" xy="20,20" size="100,60"/>\n    <component id="leaf1" name="leaf" src="q1" pkg="enterpk2" fileName="Leaf.xml" xy="120,70" size="60,40"/>\n  </displayList>\n</component>\n',
  )
  writeFileSync(
    FILES.inner,
    '<component size="100,60">\n  <displayList>\n    <text id="n2" name="label" xy="8,8" size="84,44" text="Inner" fontSize="12" color="#ffffff"/>\n  </displayList>\n</component>\n',
  )
  writeFileSync(
    FILES.leaf,
    '<component size="60,40">\n  <displayList>\n    <text id="n3" name="leafLabel" xy="4,4" size="52,32" text="Leaf" fontSize="12" color="#ffffff"/>\n  </displayList>\n</component>\n',
  )
}

const bytes = (p) => readFileSync(p)
const same = (a, b) => a.length === b.length && a.equals(b)

async function waitKey(page, key, ms = 8000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const got = await page.eval(`(document.querySelector('canvas')||{}).dataset?.key || ''`)
    if (got === key) return
    await sleep(100)
  }
  throw new Error(`画布没有切到 ${key}（当前 ${await page.eval(`(document.querySelector('canvas')||{}).dataset?.key || ''`)}）`)
}

async function crumbs(page) {
  return JSON.parse(
    await page.eval(`JSON.stringify([...document.querySelectorAll('.crumbs .crumb')].map(x => x.textContent.replace(/\\s+/g,' ').trim()))`),
  )
}

async function search(page) {
  return page.eval('location.search')
}

// busy 期间导航/双击/Esc 都会被 App 拦下；用顶部「打开」按钮的文字判断空闲。
async function waitIdle(page, ms = 5000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const idle = await page.eval(
      `(() => { const b = [...document.querySelectorAll('.top button')][0]; return !!b && b.textContent.trim() === '打开' && !b.disabled })()`,
    )
    if (idle) return true
    await sleep(50)
  }
  return false
}

async function clickCrumb(page, i) {
  // 面包屑在 busy（保存/撤销请求中）时是 disabled，点了会被忽略；等它恢复可点再点，
  // 否则「撤销后立刻返回」会撞上这个窗口。
  const t0 = Date.now()
  while (Date.now() - t0 < 5000) {
    const done = await page.eval(
      `(() => { const b = [...document.querySelectorAll('.crumbs .crumb')][${i}]; if (!b || b.disabled) return false; b.click(); return true })()`,
    )
    if (done) return true
    await sleep(100)
  }
  return false
}

async function clickEnterButton(page) {
  return page.eval(`(() => { const b = document.querySelector('.crumb-enter'); if (!b || b.disabled) return false; b.click(); return true })()`)
}

async function selectRow(page, id) {
  return page.eval(`(() => { const row = [...document.querySelectorAll('.elem')].find(x => (x.querySelector('.id')||{}).textContent === '${id}'); if (!row) return false; row.click(); return true })()`)
}

async function dblclickRow(page, id) {
  return page.eval(`(() => { const row = [...document.querySelectorAll('.elem')].find(x => (x.querySelector('.id')||{}).textContent === '${id}'); if (!row) return false; row.dispatchEvent(new MouseEvent('dblclick', { bubbles: true })); return true })()`)
}

async function dblclickScene(page, pred) {
  const data = JSON.parse(
    await page.eval(`(() => { const cv = document.querySelector('canvas'); const r = cv.getBoundingClientRect(); return JSON.stringify({ rect: [r.left, r.top, r.width, r.height, cv.width, cv.height], scene: window.__reaScene }) })()`),
  )
  const s = data.scene.find(pred)
  if (!s) throw new Error('场景快照里没有目标元素')
  const [l, t, w, h, pw, ph] = data.rect
  const cx = l + (s.x + s.w / 2) * (w / pw)
  const cy = t + (s.y + s.h / 2) * (h / ph)
  // 真实双击的完整序列：两次 down/up + dblclick（第一次单击会把嵌套元素选中丢掉，进入时应重选实例）
  await page.eval(`(() => {
    const cv = document.querySelector('canvas')
    const mk = (t) => new PointerEvent(t, { clientX: ${cx}, clientY: ${cy}, bubbles: true, pointerId: 1, buttons: 1 })
    cv.dispatchEvent(mk('pointerdown')); cv.dispatchEvent(mk('pointerup'))
    cv.dispatchEvent(mk('pointerdown')); cv.dispatchEvent(mk('pointerup'))
    cv.dispatchEvent(new MouseEvent('dblclick', { clientX: ${cx}, clientY: ${cy}, bubbles: true }))
    return true
  })()`)
}

async function setAttr(page, key, value) {
  return page.eval(`(() => {
    const row = [...document.querySelectorAll('.attr')].find(x => (x.querySelector('.k')||{}).textContent === '${key}')
    if (!row) return false
    const input = row.querySelector('input')
    input.value = ${JSON.stringify(value)}
    input.dispatchEvent(new Event('input', { bubbles: true }))
    return true
  })()`)
}

async function clickSave(page) {
  return page.eval(`(() => { const b = [...document.querySelectorAll('.savebar button')].find(x => x.textContent.trim() === '保存'); if (!b || b.disabled) return false; b.click(); return true })()`)
}

async function clickUndo(page) {
  return page.eval(`(() => { const b = [...document.querySelectorAll('.top button')].find(x => x.textContent.trim().startsWith('撤销')); if (!b || b.disabled) return false; b.click(); return true })()`)
}

async function waitFile(p, check, ms = 8000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    if (check(readFileSync(p, 'utf8'))) return
    await sleep(100)
  }
  throw new Error(`${p} 没有等到期望内容`)
}

async function waitBytes(p, target, ms = 8000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    if (same(bytes(p), target)) return
    await sleep(100)
  }
  throw new Error(`${p} 没有回到基准字节`)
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

async function waitSelection(page, id, ms = 5000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const got = await page.eval(`([...document.querySelectorAll('.elem.active .id')][0]||{}).textContent || ''`)
    if (got === id) return
    await sleep(100)
  }
  throw new Error(`选中没有恢复成 ${id}`)
}

fixture()
const baseInner = bytes(FILES.inner)
const baseLeaf = bytes(FILES.leaf)
const url = `${BASE}/?project=${encodeURIComponent(ROOT)}&package=P&component=Outer.xml`
const browser = await Browser.launch({})
let failed = null
try {
  const page = await browser.firstPage()
  await page.clearOrigin(new URL(BASE).origin)
  await page.navigate(url)
  await page.waitCanvas({ selector: 'canvas', key: 'P/Outer.xml' })
  await sleep(300)

  if ((await crumbs(page)).length !== 1) throw new Error('根文档的面包屑不是 1 层')
  if ((await search(page)).includes('path=')) throw new Error('根文档 URL 不该有 path')

  // 0) 单击嵌套内容应选中宿主实例（不是把选中清空）
  const m0 = JSON.parse(
    await page.eval(`(() => { const cv = document.querySelector('canvas'); const r = cv.getBoundingClientRect(); return JSON.stringify({ rect: [r.left, r.top, r.width, r.height, cv.width, cv.height], scene: window.__reaScene }) })()`),
  )
  const innerText = m0.scene.find((s) => s.kind === 'text' && s.component === 'P/Inner.xml')
  const [l0, t0, w0, h0, pw0, ph0] = m0.rect
  const px0 = l0 + (innerText.x + innerText.w / 2) * (w0 / pw0)
  const py0 = t0 + (innerText.y + innerText.h / 2) * (h0 / ph0)
  await page.eval(`(() => { const cv = document.querySelector('canvas'); const mk = (t) => new PointerEvent(t, { clientX: ${px0}, clientY: ${py0}, bubbles: true, pointerId: 1, buttons: 1 }); cv.dispatchEvent(mk('pointerdown')); cv.dispatchEvent(mk('pointerup')); return true })()`)
  await waitSelection(page, 'inner1')
  console.log('nested click selects host instance ok')

  // 0.5) 控制器页状态随面包屑保存/恢复：切到 center → 进入子组件 → 返回仍是 center
  const hasCenter = await page.eval(`(() => { const b = [...document.querySelectorAll('.page-btn')].find(x => x.textContent.trim() === 'center'); if (!b) return false; b.click(); return true })()`)
  if (!hasCenter) throw new Error('控制器页按钮里没有 center')
  await sleep(250)
  if (new URLSearchParams(await search(page)).get('page') !== 'align:1') throw new Error('切页后 URL 没有 page=align:1')

  // 1) 双击画布里的同包实例（点在子组件的文本上，宿主是 root 级组件实例）
  await dblclickScene(page, (s) => s.kind === 'text' && s.component === 'P/Inner.xml')
  await waitKey(page, 'P/Inner.xml')
  let cs = await crumbs(page)
  if (cs.length !== 2 || !cs[1].includes('P') || !cs[1].includes('Inner.xml')) throw new Error(`面包屑不对：${cs.join(' | ')}`)
  if (!(await search(page)).includes('path=P%2FInner.xml')) throw new Error('URL 没有记录 path')
  console.log('enter same-package ok:', cs.join(' › '))

  // 2) 在子组件里改属性：必须写到 P/Inner.xml，且撤销逐字节还原
  if (!(await selectRow(page, 'n2'))) throw new Error('子组件元素列表里没有 n2')
  if (!(await setAttr(page, 'text', 'InnerEdited'))) throw new Error('属性面板里没有 text')
  if (!(await clickSave(page))) throw new Error('保存按钮不可用')
  await waitFile(FILES.inner, (t) => t.includes('InnerEdited'))
  await waitUndo(page)
  if (!(await clickUndo(page))) throw new Error('撤销按钮不可用')
  await waitBytes(FILES.inner, baseInner)
  console.log('edit inside child + undo ok')

  // 3) 面包屑返回：选中恢复成实例 inner1，URL 去掉 path
  await waitIdle(page)
  if (!(await clickCrumb(page, 0))) throw new Error('面包屑根节点不可点')
  await waitKey(page, 'P/Outer.xml')
  await waitSelection(page, 'inner1')
  if ((await crumbs(page)).length !== 1) throw new Error('返回后面包屑没有回到 1 层')
  if ((await search(page)).includes('path=')) throw new Error('返回后 URL 还挂着 path')
  const pageNow = new URLSearchParams(await search(page)).get('page')
  const centerOn = await page.eval(`(() => { const b = [...document.querySelectorAll('.page-btn.on')][0]; return b ? b.textContent.trim() : '' })()`)
  if (pageNow !== 'align:1' || centerOn !== 'center') throw new Error(`返回后页状态丢了（page=${pageNow}, on=${centerOn}）`)
  console.log('breadcrumb back + selection/page restore ok')

  // 4) 跨包实例：`pkg` 是包 id，进入后保存必须落在 Q（写错包会报 P 里没有 Leaf.xml）
  if (!(await selectRow(page, 'leaf1'))) throw new Error('元素列表里没有 leaf1')
  if (!(await clickEnterButton(page))) throw new Error('「进入子组件」按钮不可用')
  await waitKey(page, 'Q/Leaf.xml')
  cs = await crumbs(page)
  if (cs.length !== 2 || !cs[1].includes('Q') || !cs[1].includes('Leaf.xml')) throw new Error(`跨包面包屑不对：${cs.join(' | ')}`)
  if (!(await selectRow(page, 'n3'))) throw new Error('Leaf 元素列表里没有 n3')
  if (!(await setAttr(page, 'text', 'LeafEdited'))) throw new Error('Leaf 属性面板里没有 text')
  if (!(await clickSave(page))) throw new Error('Leaf 保存按钮不可用')
  await waitFile(FILES.leaf, (t) => t.includes('LeafEdited'))
  console.log('enter cross-package + write to Q ok')

  // 5) Esc 返回（保存请求期间 goUp 会被 busy 拦下，等空闲再按）
  await waitIdle(page)
  // Esc 的语义：先清选中，再按一次才返回上级（保存后 n3 仍是选中态）。
  await page.eval(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`)
  await sleep(120)
  await page.eval(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`)
  await waitKey(page, 'P/Outer.xml')
  if ((await crumbs(page)).length !== 1) throw new Error('Esc 后面包屑没有回到 1 层')
  await waitSelection(page, 'leaf1')
  console.log('esc back ok')

  // 6) 跨文档撤销：人还在 P/Outer.xml，撤销的却是刚才对 Q/Leaf.xml 的写入
  await waitUndo(page)
  if (!(await clickUndo(page))) throw new Error('跨文档撤销按钮不可用')
  await waitBytes(FILES.leaf, baseLeaf)
  console.log('undo cross-package while on parent ok')

  // 7) 元素列表双击进入
  await waitIdle(page)
  if (!(await dblclickRow(page, 'inner1'))) throw new Error('列表里没有 inner1')
  await waitKey(page, 'P/Inner.xml')
  console.log('list dblclick enter ok')

  // 8) URL `path=` 复现（刷新后直接在子组件里）
  await page.navigate(`${url}&path=P%2FInner.xml`)
  await page.waitCanvas({ selector: 'canvas', key: 'P/Inner.xml' })
  await sleep(300)
  cs = await crumbs(page)
  if (cs.length !== 2) throw new Error(`path= 复现失败：${cs.join(' | ')}`)
  const keyNow = await page.eval(`(document.querySelector('canvas')||{}).dataset?.key || ''`)
  if (keyNow !== 'P/Inner.xml') throw new Error(`path= 复现到了 ${keyNow}`)
  console.log('path= url replay ok')
} catch (e) {
  failed = e
} finally {
  await browser.close()
}
if (failed) {
  console.error(failed instanceof Error ? failed.message : failed)
  process.exit(1)
}
console.log('PASS p2 enter smoke')