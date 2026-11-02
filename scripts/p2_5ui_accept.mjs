#!/usr/bin/env node
/**
 * P2 五界面全流程改造验收（原口径的最后一刀）。
 *
 *   node scripts/p2_5ui_accept.mjs [--project C:/Temp/rea-p2-5ui]
 *
 * 前置：`node scripts/baseline_project.mjs --source ... --dest C:/Temp/rea-p2-5ui`
 *       + 7879 上跑 `fgui-http --static apps/viewer/dist`。
 *
 * 五个真实界面各做一组**人用编辑面**操作（不碰 XML、不调 MCP）：
 *   Basic/Button.xml       9grid 背景 resize + 文案 + 撤销/重做
 *   Basic/ComboBox.xml     箭头图片拖动 + 资源选择器新增 ComboBoxItem 实例
 *   Basic/WindowFrame.xml  内容区 resize + 标题文案
 *   Builder/MainView.xml   menuBar 拖动 + 双击进入 StartScene 改文案 + Esc 返回
 *   Builder/StartScene.xml 克隆 richtext + 改文案/位置 + 删欢迎语
 *
 * 收尾输出：每个文件相对源工程的 numstat（git 友好 diff）、/api/validate 错误数。
 * 官方编辑器重开与像素对照是下一步（`refs/p2-accept5`，命令见 docs/p2.md）。
 */
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const args = process.argv.slice(2)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}
const PROJECT = resolve(opt('project', 'C:/Temp/rea-p2-5ui'))
const SOURCE = resolve(opt('source', 'D:/git-clone/future_lab/fgui_lab'))
const BASE = opt('base', 'http://127.0.0.1:7879')
const EVIDENCE = resolve('.agent-cache/p2-5ui-accept.json')

// UI key → 资源文件相对 assets/ 的路径（FGUI 资源名不带目录，文件带）
const FILES = {
  'Basic/Button.xml': 'Basic/Button/Button.xml',
  'Basic/ComboBox.xml': 'Basic/ComboBox/ComboBox.xml',
  'Basic/WindowFrame.xml': 'Basic/Window/WindowFrame.xml',
  'Builder/MainView.xml': 'Builder/MainView.xml',
  'Builder/StartScene.xml': 'Builder/StartScene.xml',
}

function fixtureGuard() {
  for (const p of Object.values(FILES)) {
    if (!existsSync(join(PROJECT, 'assets', p))) {
      throw new Error(`副本里没有 ${p}：先跑 baseline_project.mjs 建一个干净副本`)
    }
  }
  if (!existsSync(join(PROJECT, '.baseline-manifest.json'))) {
    console.warn('[warn] 没有 .baseline-manifest.json（不是 baseline_project 建的副本？）')
  }
}

async function comp(pkg, name) {
  const q = new URLSearchParams({ project: PROJECT, package: pkg, component: name })
  const r = await fetch(`${BASE}/api/component?${q}`)
  if (!r.ok) throw new Error(`api/component ${pkg}/${name} → ${r.status}`)
  return r.json()
}
const roots = (c) => c.elements.filter((e) => e.depth === 1)
const byId = (c, id) => roots(c).find((e) => e.id === id)

// 命令写盘后 App 还要 reload + validate；这期间点元素列表会被 reload 的 keep 选中覆盖。
// 所以每次命令后等到「打开」按钮恢复可用（busy=false）再继续。
async function waitIdle(page, ms = 12000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const busy = await page.eval(`(() => { const b = [...document.querySelectorAll('.top button')].find(x => x.textContent.trim().startsWith('打开')); return !b || b.disabled })()`)
    if (!busy) return
    await sleep(100)
  }
  throw new Error('App 一直处于 busy')
}

async function waitApi(page, pkg, name, pred, label, ms = 12000) {
  const t0 = Date.now()
  let last = null
  while (Date.now() - t0 < ms) {
    last = await comp(pkg, name)
    if (pred(last)) {
      await waitIdle(page)
      return last
    }
    await sleep(120)
  }
  throw new Error(`等待「${label}」超时（${pkg}/${name}；最后 ${JSON.stringify(last?.elements?.slice(0, 3))}）`)
}

async function openDoc(page, pkg, name) {
  const q = new URLSearchParams({ project: PROJECT, package: pkg, component: name })
  await page.navigate(`${BASE}/?${q}`)
  await page.waitCanvas({ selector: 'canvas', key: `${pkg}/${name}` })
  await sleep(250)
  await waitIdle(page)
}

async function clickRow(page, id) {
  const ok = await page.eval(`(() => {
    const row = [...document.querySelectorAll('.elem')].find(x => (x.querySelector('.id')||{}).textContent === ${JSON.stringify(id)})
    if (!row) return false
    row.click()
    return true
  })()`)
  if (!ok) throw new Error(`元素列表里没有 ${id}`)
  await sleep(150)
}

async function dblclickRow(page, id) {
  const ok = await page.eval(`(() => {
    const row = [...document.querySelectorAll('.elem')].find(x => (x.querySelector('.id')||{}).textContent === ${JSON.stringify(id)})
    if (!row) return false
    row.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
    return true
  })()`)
  if (!ok) throw new Error(`元素列表里没有 ${id}`)
}

async function sceneInfo(page, id) {
  const raw = await page.eval(`(() => {
    const cv = document.querySelector('canvas')
    const r = cv.getBoundingClientRect()
    const s = (window.__reaScene || []).find(x => x.id === ${JSON.stringify(id)} && x.depth === 0)
    return JSON.stringify({ rect: [r.left, r.top, r.width, r.height, cv.width, cv.height], s })
  })()`)
  const info = JSON.parse(raw)
  if (!info.s) throw new Error(`场景里没有 ${id}`)
  return info
}

function cssPoint(info, x, y) {
  const [l, t, w, h, pw, ph] = info.rect
  return [l + (x * w) / pw, t + (y * h) / ph]
}

async function drag(page, id, dxCss, dyCss) {
  const info = await sceneInfo(page, id)
  const [cx, cy] = cssPoint(info, info.s.x + info.s.w / 2, info.s.y + info.s.h / 2)
  await page.eval(`(() => {
    const cv = document.querySelector('canvas')
    const mk = (t, px, py) => new PointerEvent(t, { clientX: px, clientY: py, bubbles: true, pointerId: 1, buttons: 1, altKey: true })
    cv.dispatchEvent(mk('pointerdown', ${cx}, ${cy}))
    cv.dispatchEvent(mk('pointermove', ${cx + dxCss}, ${cy + dyCss}))
    cv.dispatchEvent(mk('pointerup', ${cx + dxCss}, ${cy + dyCss}))
    return true
  })()`)
}

async function resizeSE(page, id, dxCss, dyCss) {
  await clickRow(page, id)
  const info = await sceneInfo(page, id)
  // 手柄画在场景矩形角上；点角内 1px，落在 7px 命中半径里
  const [cx, cy] = cssPoint(info, info.s.x + info.s.w - 1, info.s.y + info.s.h - 1)
  await page.eval(`(() => {
    const cv = document.querySelector('canvas')
    const mk = (t, px, py) => new PointerEvent(t, { clientX: px, clientY: py, bubbles: true, pointerId: 1, buttons: 1 })
    cv.dispatchEvent(mk('pointerdown', ${cx}, ${cy}))
    cv.dispatchEvent(mk('pointermove', ${cx + dxCss}, ${cy + dyCss}))
    cv.dispatchEvent(mk('pointerup', ${cx + dxCss}, ${cy + dyCss}))
    return true
  })()`)
}

async function setAttrAndSave(page, key, value) {
  const set = await page.eval(`(() => {
    const row = [...document.querySelectorAll('.attr')].find(x => (x.querySelector('.k')||{}).textContent === ${JSON.stringify(key)})
    if (!row) return false
    const input = row.querySelector('input')
    input.value = ${JSON.stringify(value)}
    input.dispatchEvent(new Event('input', { bubbles: true }))
    return true
  })()`)
  if (!set) throw new Error(`属性面板里没有 ${key}`)
  const saved = await page.eval(`(() => {
    const b = [...document.querySelectorAll('.savebar button')].find(x => x.textContent.trim() === '保存')
    if (!b || b.disabled) return false
    b.click()
    return true
  })()`)
  if (!saved) throw new Error('保存按钮不可用')
}

async function clickTop(page, prefix) {
  const ok = await page.eval(`(() => {
    const b = [...document.querySelectorAll('.top button')].find(x => x.textContent.trim().startsWith(${JSON.stringify(prefix)}))
    if (!b || b.disabled) return false
    b.click()
    return true
  })()`)
  if (!ok) throw new Error(`顶栏按钮 ${prefix} 不可用`)
}

async function waitTop(page, prefix, ms = 8000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const ok = await page.eval(`(() => { const b = [...document.querySelectorAll('.top button')].find(x => x.textContent.trim().startsWith(${JSON.stringify(prefix)})); return !!b && !b.disabled })()`)
    if (ok) return
    await sleep(100)
  }
  throw new Error(`顶栏按钮 ${prefix} 一直不可用`)
}

async function setKind(page, kind) {
  await page.eval(`(() => {
    const s = document.querySelector('.structbar select.kind')
    s.value = ${JSON.stringify(kind)}
    s.dispatchEvent(new Event('change', { bubbles: true }))
    return s.value
  })()`)
  await sleep(150)
}

async function waitRes(page, label, ms = 8000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const ok = await page.eval(`(() => {
      const s = document.querySelector('.structbar select.res')
      return !!s && [...s.options].some(o => {
        const t = o.textContent.trim()
        return t === ${JSON.stringify(label)} || t.endsWith('/' + ${JSON.stringify(label)}) || t.endsWith(${JSON.stringify(label)})
      })
    })()`)
    if (ok) return
    await sleep(120)
  }
  throw new Error(`资源选择器里没有 ${label}`)
}

async function chooseRes(page, label) {
  const ok = await page.eval(`(() => {
    const s = document.querySelector('.structbar select.res')
    if (!s) return false
    const opt = [...s.options].find(o => {
      const t = o.textContent.trim()
      return t === ${JSON.stringify(label)} || t.endsWith('/' + ${JSON.stringify(label)}) || t.endsWith(${JSON.stringify(label)})
    })
    if (!opt) return false
    s.value = opt.value
    s.dispatchEvent(new Event('change', { bubbles: true }))
    return true
  })()`)
  if (!ok) throw new Error(`资源选择器里没有 ${label}`)
  await sleep(150)
}

async function clickStruct(page, label) {
  const ok = await page.eval(`(() => {
    const b = [...document.querySelectorAll('.structbar button')].find(x => x.textContent.trim() === ${JSON.stringify(label)})
    if (!b || b.disabled) return false
    b.click()
    return true
  })()`)
  if (!ok) throw new Error(`结构按钮 ${label} 不可用`)
}

async function waitScene(page, n, ms = 10000) {
  const t0 = Date.now()
  while (Date.now() - t0 < ms) {
    const got = Number(await page.eval(`(document.querySelector('canvas')||{dataset:{}}).dataset.sceneCount || -1`))
    if (got === n) return
    await sleep(120)
  }
  throw new Error(`场景数量没到 ${n}`)
}

function numstat(rel) {
  const a = join(SOURCE, 'assets', rel)
  const b = join(PROJECT, 'assets', rel)
  const r = spawnSync('git', ['diff', '--no-index', '--numstat', a, b], { encoding: 'utf8' })
  const line = (r.stdout || '').trim().split(/\r?\n/).find((l) => l && l.includes('\t'))
  if (!line) return { added: 0, deleted: 0 }
  const [added, deleted] = line.split('\t')
  return { added: Number(added), deleted: Number(deleted) }
}

async function main() {
  fixtureGuard()
  const t0 = Date.now()
  const evidence = { project: PROJECT, startedAt: new Date().toISOString(), screens: {}, validation: null, diffs: {} }
  const browser = await Browser.launch({})
  try {
    const page = await browser.firstPage()
    await page.clearOrigin(new URL(BASE).origin)

    // 1) Button：9grid 背景 resize + 文案 + 撤销/重做
    {
      await openDoc(page, 'Basic', 'Button.xml')
      await resizeSE(page, 'n5_f37u', 4, 0)
      await waitApi(page, 'Basic', 'Button.xml', (c) => byId(c, 'n5_f37u')?.attrs.size === '89,25', 'Button n5 size=89,25')
      await waitTop(page, '撤销')
      await clickTop(page, '撤销')
      await waitApi(page, 'Basic', 'Button.xml', (c) => byId(c, 'n5_f37u')?.attrs.size === '85,25', 'Button undo size=85,25')
      await waitTop(page, '重做')
      await clickTop(page, '重做')
      await waitApi(page, 'Basic', 'Button.xml', (c) => byId(c, 'n5_f37u')?.attrs.size === '89,25', 'Button redo size=89,25')
      await clickRow(page, 'n4')
      await setAttrAndSave(page, 'text', '确定修改')
      await waitApi(page, 'Basic', 'Button.xml', (c) => byId(c, 'n4')?.attrs.text === '确定修改', 'Button text')
      evidence.screens['Basic/Button.xml'] = 'resize 85→89 (undo/redo) + text 确定→确定修改'
      console.log('Button ok: 9grid resize + text + undo/redo')
    }

    // 2) ComboBox：箭头图片拖动 + 资源选择器新增 ComboBoxItem
    {
      await openDoc(page, 'Basic', 'ComboBox.xml')
      const before = await comp('Basic', 'ComboBox.xml')
      await drag(page, 'n6_e4p4', -3, 1)
      const moved = await waitApi(page, 'Basic', 'ComboBox.xml', (c) => byId(c, 'n6_e4p4')?.attrs.xy === '80,4', 'ComboBox arrow xy=80,4')
      const n0 = roots(moved).length
      await setKind(page, 'component')
      await waitRes(page, 'ComboBoxItem.xml')
      await chooseRes(page, 'ComboBoxItem.xml')
      await clickStruct(page, '新增')
      const added = await waitApi(page, 'Basic', 'ComboBox.xml', (c) => roots(c).length === n0 + 1, 'ComboBox add ComboBoxItem')
      const inst = roots(added).find((e) => e.kind === 'component' && e.attrs.fileName === 'ComboBoxItem.xml')
      if (!inst) throw new Error('新增的 ComboBoxItem 没写 src/fileName')
      const oldIds = new Set(roots(before).map((e) => e.id))
      if (oldIds.has(inst.id)) throw new Error('新增元素的 id 和旧元素冲突')
      evidence.screens['Basic/ComboBox.xml'] = `arrow → ${byId(moved, 'n6_e4p4')?.attrs.xy}; + component ${inst.id} (ComboBoxItem.xml)`
      console.log('ComboBox ok: drag arrow + add ComboBoxItem instance')
    }

    // 3) WindowFrame：内容区 resize + 标题文案
    {
      await openDoc(page, 'Basic', 'WindowFrame.xml')
      await resizeSE(page, 'n4', 10, 6)
      await waitApi(page, 'Basic', 'WindowFrame.xml', (c) => byId(c, 'n4')?.attrs.size === '355,120', 'WindowFrame n4 355,120')
      await clickRow(page, 'n3')
      await setAttrAndSave(page, 'text', '我的窗口')
      await waitApi(page, 'Basic', 'WindowFrame.xml', (c) => byId(c, 'n3')?.attrs.text === '我的窗口', 'WindowFrame title')
      evidence.screens['Basic/WindowFrame.xml'] = 'contentArea 345×114 → 355×120 + title 我的窗口'
      console.log('WindowFrame ok: resize + title text')
    }

    // 4) MainView：拖动 menuBar + 双击进入 StartScene 改文案 + Esc 返回
    {
      await openDoc(page, 'Builder', 'MainView.xml')
      const before = await comp('Builder', 'MainView.xml')
      const oldY = Number(byId(before, 'n10')?.attrs.xy?.split(',')[1])
      await drag(page, 'n10', 3, 3)
      const moved = await waitApi(page, 'Builder', 'MainView.xml', (c) => Number(byId(c, 'n10')?.attrs.xy?.split(',')[1]) > oldY, 'MainView menuBar moved')
      const newXy = byId(moved, 'n10')?.attrs.xy
      // 拖动保存后 App 还会 reload/validate 一轮；等列表稳定再双击，否则会点在旧 DOM 上。
      await sleep(350)
      await dblclickRow(page, 'n128_et85')
      await page.waitCanvas({ selector: 'canvas', key: 'Builder/StartScene.xml' })
      await sleep(250)
      await clickRow(page, 'n2_et85')
      await setAttrAndSave(page, 'text', '开始体验')
      await waitApi(page, 'Builder', 'StartScene.xml', (c) => byId(c, 'n2_et85')?.attrs.text === '开始体验', 'StartScene text via MainView')
      await sleep(200)
      // Esc 语义：先清选中，再按一次才返回上级（保存后 n2 仍是选中态）。
      await page.eval(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`)
      await sleep(120)
      await page.eval(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`)
      await page.waitCanvas({ selector: 'canvas', key: 'Builder/MainView.xml' })
      evidence.screens['Builder/MainView.xml'] = `menuBar 0,0 → ${newXy}; entered StartScene and set n2 开始体验`
      console.log('MainView ok: drag menuBar + enter StartScene + back')
    }

    // 5) StartScene：克隆 richtext + 改文案/位置 + 删欢迎语
    {
      await openDoc(page, 'Builder', 'StartScene.xml')
      const before = await comp('Builder', 'StartScene.xml')
      const beforeIds = new Set(roots(before).map((e) => e.id))
      await clickRow(page, 'n3_et85')
      await clickStruct(page, '克隆')
      const cloned = await waitApi(page, 'Builder', 'StartScene.xml', (c) => roots(c).length === beforeIds.size + 1, 'StartScene clone')
      const fresh = roots(cloned).find((e) => !beforeIds.has(e.id))
      if (!fresh) throw new Error('找不到克隆出来的元素')
      await sleep(200)
      await clickRow(page, fresh.id)
      await setAttrAndSave(page, 'text', '[url=create]新建项目[/url]')
      await waitApi(page, 'Builder', 'StartScene.xml', (c) => byId(c, fresh.id)?.attrs.text === '[url=create]新建项目[/url]', 'StartScene clone text')
      await setAttrAndSave(page, 'xy', '330,166')
      await waitApi(page, 'Builder', 'StartScene.xml', (c) => byId(c, fresh.id)?.attrs.xy === '330,166', 'StartScene clone xy')
      await clickRow(page, 'n8_et85')
      await clickStruct(page, '删除')
      await waitApi(page, 'Builder', 'StartScene.xml', (c) => !byId(c, 'n8_et85'), 'StartScene delete n8')
      evidence.screens['Builder/StartScene.xml'] = `clone n3 → ${fresh.id} (text+xy 330,166); delete n8_et85`
      console.log('StartScene ok: clone richtext + text/xy + delete welcome')
    }

    // 收尾：校验 + 变更规模
    const v = await (await fetch(`${BASE}/api/validate?project=${encodeURIComponent(PROJECT)}`)).json()
    evidence.validation = { errors: v.errors, total: v.total }
    if (v.errors !== 0) throw new Error(`校验有 ${v.errors} 个 error`)
    for (const rel of Object.values(FILES)) {
      evidence.diffs[rel] = numstat(rel)
    }
    const changed = Object.entries(evidence.diffs).filter(([, d]) => d.added + d.deleted > 0)
    if (changed.length !== 5) throw new Error(`预期 5 个文件有 diff，实际 ${changed.length}: ${JSON.stringify(evidence.diffs)}`)
    for (const [rel, d] of changed) {
      if (d.added + d.deleted > 30) throw new Error(`${rel} 的 diff 太大（${d.added}+${d.deleted} 行），不像 git 友好编辑`)
    }
    evidence.elapsedMs = Date.now() - t0
    mkdirSync(join('.agent-cache'), { recursive: true })
    writeFileSync(EVIDENCE, JSON.stringify(evidence, null, 2) + '\n')
    console.log('\nvalidation:', JSON.stringify(evidence.validation))
    console.log('diffs:')
    for (const [rel, d] of Object.entries(evidence.diffs)) console.log(`  ${rel.padEnd(24)} +${d.added} -${d.deleted}`)
    console.log(`evidence: ${EVIDENCE}`)
    console.log(`PASS p2 5-ui accept (${(evidence.elapsedMs / 1000).toFixed(1)}s)`)
  } finally {
    await browser.close()
  }
}

main().catch((e) => {
  console.error(e instanceof Error ? e.message : e)
  process.exit(1)
})