#!/usr/bin/env node
/**
 * “图片编辑（九宫格 / 平铺）”的浏览器验收（真实写盘）：
 *   1. Library 图片右键出现 Image Editor...，点开对话框；
 *   2. 输入九宫格 → 确定 → /api/resources 读到 scale/scale9grid，package.xml 里也一样；
 *   3. 拖虚线（合成 pointerdown/move/up）能改草稿里的 x/w；
 *   4. 越界九宫格被拒绝且不写盘；
 *   5. 平铺 → scale="tile"；清除九宫格 → 两个属性都消失。
 *
 * 工程是脚本自己现造的（assets/Demo：一张 24×16 的 PNG + 一个引用它的组件），
 * 不去碰任何外部工程。
 *
 * 用法：
 *   node scripts/shell_image_editor_smoke.mjs              # 自己起一个临时服务（推荐）
 *   REA_BASE=http://127.0.0.1:7878 node scripts/shell_image_editor_smoke.mjs
 */
import { spawn, spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { deflateSync } from 'node:zlib'

const project = process.env.REA_SMOKE_PROJECT || 'C:/Temp/rea-image-editor-smoke/project'
const port = Number(process.env.REA_SMOKE_PORT || 7934)
const capture = resolve('scripts/capture_stage.mjs')

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

// ---------------------------------------------------------------------------
// 现造一张真 PNG（宽高由参数给），这样九宫格的越界校验有真实像素尺寸可比。
// ---------------------------------------------------------------------------
const CRC_TABLE = (() => {
  const table = new Int32Array(256)
  for (let n = 0; n < 256; n += 1) {
    let c = n
    for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1
    table[n] = c
  }
  return table
})()

function crc32(buf) {
  let c = 0xffffffff
  for (const b of buf) c = CRC_TABLE[(c ^ b) & 0xff] ^ (c >>> 8)
  return (c ^ 0xffffffff) >>> 0
}

function chunk(type, data) {
  const len = Buffer.alloc(4)
  len.writeUInt32BE(data.length, 0)
  const body = Buffer.concat([Buffer.from(type, 'ascii'), data])
  const crc = Buffer.alloc(4)
  crc.writeUInt32BE(crc32(body), 0)
  return Buffer.concat([len, body, crc])
}

function makePng(width, height) {
  const ihdr = Buffer.alloc(13)
  ihdr.writeUInt32BE(width, 0)
  ihdr.writeUInt32BE(height, 4)
  ihdr[8] = 8 // bit depth
  ihdr[9] = 2 // truecolour
  const raw = Buffer.alloc((width * 3 + 1) * height)
  for (let y = 0; y < height; y += 1) {
    const row = y * (width * 3 + 1)
    raw[row] = 0
    for (let x = 0; x < width; x += 1) {
      const i = row + 1 + x * 3
      raw[i] = (x * 10) % 256
      raw[i + 1] = (y * 16) % 256
      raw[i + 2] = 0x80
    }
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw)),
    chunk('IEND', Buffer.alloc(0)),
  ])
}

function writeFixture() {
  if (existsSync(project)) rmSync(project, { recursive: true, force: true })
  const pkgDir = resolve(project, 'assets/Demo')
  mkdirSync(pkgDir, { recursive: true })
  writeFileSync(resolve(pkgDir, 'card.png'), makePng(24, 16))
  writeFileSync(
    resolve(pkgDir, 'Card.xml'),
    [
      '<component size="120,80">',
      '  <displayList>',
      '    <image id="n0" name="bg" src="img01" fileName="card.png" xy="0,0" size="120,80"/>',
      '  </displayList>',
      '</component>',
      '',
    ].join('\n'),
  )
  writeFileSync(
    resolve(pkgDir, 'package.xml'),
    [
      '<?xml version="1.0" encoding="utf-8"?>',
      '<packageDescription id="demopkg">',
      '  <resources>',
      '    <image id="img01" name="card.png" path="/"/>',
      '    <component id="cmp01" name="Card.xml" path="/"/>',
      '  </resources>',
      '</packageDescription>',
      '',
    ].join('\n'),
  )
  return pkgDir
}

async function health(base) {
  try {
    const res = await fetch(`${base}/api/health`, { signal: AbortSignal.timeout(600) })
    if (!res.ok) return null
    const data = await res.json()
    return data?.service === 'fgui-http' ? data : null
  } catch {
    return null
  }
}

async function ensureServer() {
  if (process.env.REA_BASE) return { base: process.env.REA_BASE, child: null }
  const base = `http://127.0.0.1:${port}`
  if (await health(base)) return { base, child: null }
  const exe = resolve('target/release/fgui-http.exe')
  if (!existsSync(exe)) throw new Error(`缺少 ${exe}；先 cargo build --release --bin fgui-http`)
  const child = spawn(exe, ['--port', String(port), '--static', 'apps/viewer/dist'], {
    stdio: ['ignore', 'ignore', 'ignore'],
    detached: false,
  })
  for (let i = 0; i < 80; i += 1) {
    if (await health(base)) return { base, child }
    await sleep(250)
  }
  child.kill()
  throw new Error('服务 20 秒内没有应答')
}

const expr = `(async()=>{ try {
  const s = window.__reaShell;
  if (!s) return JSON.stringify({ shell: false, rows: (window.__reaLibraryRows || []).length });
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const until = async (fn, ms = 20000) => { const t = Date.now(); while (Date.now() - t < ms) { const v = await fn(); if (v) return v; await sleep(120); } return null; };
  const proj = ${JSON.stringify(project)};
  const q = '?project=' + encodeURIComponent(proj);
  const resOf = async () => (await (await fetch('/api/resources' + q + '&package=Demo')).json());
  const pick = async () => (await resOf()).resources.find((r) => r.id === 'img01');
  const out = { steps: [] };
  const step = (name, ok, extra) => { out.steps.push(Object.assign({ name, ok: !!ok }, extra || {})); return ok; };

  // Library 资源树要有这张图；右键菜单里要有 Image Editor...
  // 这个测试工程没有 Builder 壳面板，所以手动刷一次资源树。
  await s.refreshLibrary();
  await until(() => (window.__reaLibraryRows || []).length);
  const rows = window.__reaLibraryRows || [];
  const idx = rows.findIndex((r) => r.resource && r.resource.kind === 'image');
  if (!step('Library 里有图片资源', idx >= 0, { rows: rows.length })) return JSON.stringify(out);
  s.openLibraryMenuAt(idx);
  await sleep(250);
  const menuBtn = [...document.querySelectorAll('.shell-context-menu button')].find((b) => b.textContent.trim() === 'Image Editor...');
  step('右键菜单有 Image Editor...', !!menuBtn);
  if (menuBtn) menuBtn.click();
  const dialog = await until(() => document.querySelector('.shell-image-editor'));
  step('图片编辑对话框打开', !!dialog);
  if (!dialog) return JSON.stringify(out);

  const state = s.imageEditor;
  step('读到图片尺寸', !!(state && state.width === 24 && state.height === 16), { state });
  step('默认是九宫格以外的模式', s.imageEditorDraftValues.mode === 'normal', { draft: s.imageEditorDraftValues });

  // 预览图加载（onImageEditorLoaded 只在缺尺寸时才改状态，这里只确认 img 有像素）
  const img = document.querySelector('.shell-image-editor-box img');
  await until(() => img && img.naturalWidth > 0);
  step('预览图加载', !!(img && img.naturalWidth === 24), { nw: img && img.naturalWidth });

  // 拖线：pointerdown 在左侧竖线上，往右拖 12px（图上 24px 宽 → 缩放在 300px 盒子里）
  s.setImageEditorMode('9grid');
  await sleep(150);
  const line = document.querySelector('.shell-img-line.v');
  const box = line && line.parentElement.getBoundingClientRect();
  if (line && box && box.width) {
    const before = s.imageEditorDraftValues;
    const startX = box.left + Math.round((Number(before.x) / 24) * box.width);
    const midY = box.top + box.height / 2;
    line.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, clientX: startX, clientY: midY, pointerId: 1 }));
    window.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX: startX + 12, clientY: midY, pointerId: 1 }));
    window.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, clientX: startX + 12, clientY: midY, pointerId: 1 }));
    await sleep(120);
    const after = s.imageEditorDraftValues;
    step('拖线改变了 x（同时收窄宽）', Number(after.x) > Number(before.x) && Number(after.w) < Number(before.w), { before, after });
  } else {
    step('拖线改变了 x（同时收窄宽）', false, { reason: '没有找到虚线' });
  }

  // 写九宫格：2,3,6,5（24×16 的图里合法）
  s.setImageEditorField('x', '2');
  s.setImageEditorField('y', '3');
  s.setImageEditorField('w', '6');
  s.setImageEditorField('h', '5');
  const applied = await s.applyImageEditor();
  step('写入九宫格', !!(applied && applied.saved), { applied });
  const after = await pick();
  step('scale=9grid 写对', after.scale === '9grid', { scale: after.scale });
  step('scale9grid 写对', JSON.stringify(after.scale9) === JSON.stringify([2, 3, 6, 5]), { scale9: after.scale9 });
  // 画布画九宫格靠 /api/component 里每个 image 元件的 nine（scale + grid）：
  // 这里顺带确认改完资源后元件也拿到新的切片，否则舞台上还是拉伸一张整图。
  const compJson = await (await fetch('/api/component' + q + '&package=Demo&component=Card.xml')).json();
  const bgEl = (compJson.elements || []).find((e) => e.id === 'n0');
  step('元件 nine 跟着更新（舞台按九宫格画）', !!(bgEl && bgEl.nine && bgEl.nine.scale === '9grid' && JSON.stringify(bgEl.nine.grid) === JSON.stringify([2, 3, 6, 5])), { nine: bgEl && bgEl.nine });

  // 重新打开：从磁盘读回九宫格
  //（对话框保存后已关闭）
  const reopened = await s.openImageEditorFor('Demo', 'img01');
  step('重开后读到已保存的九宫格', !!(reopened && reopened.mode === '9grid' && JSON.stringify(reopened.scale9) === JSON.stringify([2, 3, 6, 5])), { reopened });
  step('草稿也带回了 x/y/宽/高', s.imageEditorDraftValues.x === '2' && s.imageEditorDraftValues.h === '5', { draft: s.imageEditorDraftValues });

  // 越界：x+w 超过 24 → 拒绝且不写盘
  s.setImageEditorField('w', '99');
  const bad = await s.applyImageEditor();
  step('越界九宫格被拒绝', !!(bad && !bad.saved && /超出图片/.test(bad.error || '')), { bad });
  step('拒绝时对话框仍在', !!document.querySelector('.shell-image-editor'));
  const still = await pick();
  step('拒绝时不写盘', JSON.stringify(still.scale9) === JSON.stringify([2, 3, 6, 5]), { scale9: still.scale9 });

  // 平铺
  s.setImageEditorMode('tile');
  const tiled = await s.applyImageEditor();
  step('设为平铺', !!(tiled && tiled.saved), { tiled });
  const t2 = await pick();
  step('scale=tile 写对', t2.scale === 'tile', { scale: t2.scale });
  step('平铺时没有九宫格', t2.scale9 === null || t2.scale9 === undefined, { scale9: t2.scale9 });

  // 清除九宫格（对话框里的按钮）
  await s.openImageEditorFor('Demo', 'img01');
  await sleep(150);
  const clearBtn = [...document.querySelectorAll('.shell-image-editor button')].find((b) => b.textContent.trim() === '清除九宫格');
  step('对话框有“清除九宫格”', !!clearBtn);
  if (clearBtn) clearBtn.click();
  await until(async () => !document.querySelector('.shell-image-editor'));
  const t3 = await pick();
  step('清除后 scale 为空', !t3.scale, { scale: t3.scale });
  step('清除后 scale9 为空', t3.scale9 === null || t3.scale9 === undefined, { scale9: t3.scale9 });

  // 组件里的图片元件 → 类型面板上的“图片编辑…”按钮
  await s.openDocument('Demo', 'Card.xml');
  const opened = await until(() => (s.docInfo && s.docInfo.open && s.docInfo.elements.length ? s.docInfo : null));
  step('打开引用图片的组件', !!opened, { opened: !!opened });
  if (opened) {
    s.selectDocIds(['n0']);
    await sleep(300);
    const viaBtn = await s.openImageEditorForSelected();
    step('从选中元件能打开图片编辑', !!(viaBtn && viaBtn.opened), { viaBtn });
    step('打开的是这张图片资源', !!(s.imageEditor && s.imageEditor.id === 'img01'), { editor: s.imageEditor });
    const dlg = document.querySelector('.shell-image-editor');
    step('对话框在组件画布上也能弹出来', !!dlg);
  }
  return JSON.stringify(out);
} catch (e) { return JSON.stringify({ error: String((e && e.stack) || e) }); } })()`

const main = async () => {
  writeFixture()
  console.log(`工程：${project}`)

  const { base, child } = await ensureServer()
  console.log(`服务：${base}`)
  try {
    const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Demo&component=Card.xml`
    const r = spawnSync(
      process.execPath,
      [capture, '--selector', 'body', '--out', 'C:/Temp/rea-image-editor.png', '--wait', '4000', '--eval', expr, '--url', url],
      { encoding: 'utf8', timeout: 300000 },
    )
    const line = String(r.stdout || '').split('\n').find((l) => l.startsWith('EVAL '))
    if (!line) {
      console.error('没有拿到 EVAL 结果：', r.status, r.stdout, r.stderr)
      process.exitCode = 1
      return
    }
    const data = JSON.parse(JSON.parse(line.slice(5)))
    if (data.error) {
      console.error('页面内报错：', data.error)
      process.exitCode = 1
      return
    }
    if (!data.steps) {
      console.error('结果异常：', data)
      process.exitCode = 1
      return
    }
    for (const step of data.steps) {
      console.log(`  ${step.ok ? 'PASS' : 'FAIL'}  ${step.name}${step.ok ? '' : `  ${JSON.stringify(step)}`}`)
    }
    const failed = data.steps.filter((s) => !s.ok)
    console.log(`\n${data.steps.length - failed.length}/${data.steps.length} 通过`)
    if (failed.length) process.exitCode = 1
  } finally {
    if (child) child.kill()
  }
}

main().catch((e) => {
  console.error(e?.stack || e)
  process.exit(1)
})
