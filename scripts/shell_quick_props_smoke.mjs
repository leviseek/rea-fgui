#!/usr/bin/env node
/**
 * “打开组件后能改属性”的浏览器验收（真实写盘）：
 *   1. 打开一个组件文档，确认属性面板（.shell-quick）出现；
 *   2. 改 X/Y/宽/高/旋转/透明度/缩放/可见，点“应用”，用 /api/component 核对 XML 属性；
 *   3. 撤销一步，确认回到原值；
 *   4. 改组件根尺寸，点“应用尺寸”，核对 `<component size>`；
 *   5. 点“组件属性…”，确认对话框能打开并能写 mask。
 *
 * 用法：
 *   node scripts/shell_quick_props_smoke.mjs                 # 自己起一个临时服务（推荐）
 *   REA_BASE=http://127.0.0.1:7878 node scripts/shell_quick_props_smoke.mjs
 *
 * 所有写操作都在 C:/Temp 下的工程副本里做，不碰真实工程。
 */
import { spawn, spawnSync } from 'node:child_process'
import { cpSync, existsSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const srcProject = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = process.env.REA_SMOKE_PROJECT || 'C:/Temp/rea-quick-props-smoke'
const port = Number(process.env.REA_SMOKE_PORT || 7931)
const capture = resolve('scripts/capture_stage.mjs')

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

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
  if (!s) return JSON.stringify({ shell: false });
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const until = async (fn, ms = 20000) => { const t = Date.now(); while (Date.now() - t < ms) { const v = await fn(); if (v) return v; await sleep(120); } return null; };
  const proj = ${JSON.stringify(project)};
  const q = '?project=' + encodeURIComponent(proj);
  const comp = async () => await (await fetch('/api/component' + q + '&package=Basic&component=Button.xml')).json();
  const find = (doc, id) => (doc.elements || []).find((e) => e.id === id);
  const out = { steps: [] };
  const step = (name, ok, extra) => { out.steps.push(Object.assign({ name, ok: !!ok }, extra || {})); return ok; };

  await s.openDocument('Basic', 'Button.xml');
  const opened = await until(() => (s.docInfo && s.docInfo.open && s.docInfo.elements.length ? s.docInfo : null));
  if (!step('打开组件文档', !!opened)) return JSON.stringify(out);

  const panel = await until(() => document.querySelector('.shell-quick'));
  step('属性面板出现', !!panel);

  // 选第一个显示对象（先验证“不点画布也能选中”）
  const first = (s.docInfo.elements || []).find((e) => e.depth === 1);
  s.selectDocIds([]);
  await sleep(250);
  const picked = s.quickPickElement(first.id);
  await sleep(350);
  step('下拉框可选中元件', !!(picked && picked.selected && picked.selected[0] === first.id) && s.docInfo.selected[0] === first.id, { picked, chosen: s.docInfo.selected });
  const quick0 = s.quickProps;
  step('面板读到选中元件', quick0 && quick0.element && quick0.element.x !== undefined, { draft: quick0 && quick0.element });

  s.setQuickElementField('x', '37');
  s.setQuickElementField('y', '41');
  s.setQuickElementField('rotation', '30');
  s.setQuickElementField('alpha', '50');
  s.setQuickElementField('scaleX', '2');
  s.setQuickElementField('scaleY', '2');
  s.toggleQuickFlag('visible', false);
  const applied = await s.applyQuickEl();
  step('写入元件属性', applied && applied.saved, { applied });
  const after = await comp();
  const el = find(after, first.id);
  const a = (el && el.attrs) || {};
  step('xy 写对', a.xy === '37,41', { xy: a.xy });
  step('rotation 写对', a.rotation === '30', { rotation: a.rotation });
  step('alpha 写对', a.alpha === '0.5', { alpha: a.alpha });
  step('scale 写对', a.scale === '2,2', { scale: a.scale });
  step('visible 写对', a.visible === 'false', { visible: a.visible });
  step('面板已刷新为磁盘值', s.quickProps.element.x === '37' && s.quickProps.element.visible === 'false');

  // 撤销
  const undone = await s.docUndo?.();
  step('可撤销', !!(undone && undone.undone), { undone: !!(undone && undone.undone) });
  const back = await comp();
  const el2 = find(back, first.id);
  step('撤销后回到原值', !(el2 && el2.attrs && el2.attrs.rotation), { rotation: el2 && el2.attrs && el2.attrs.rotation });

  // 组件根尺寸
  const before = (s.docInfo.rootAttrs || {}).size;
  s.setQuickRootField('w', '320');
  s.setQuickRootField('h', '180');
  const rootSaved = await s.applyQuickRoot();
  step('写入组件尺寸', rootSaved && rootSaved.saved, { rootSaved });
  const after2 = await comp();
  step('组件 size 写对', after2.size === '320,180', { size: after2.size, before });

  // 组件属性对话框
  const opened2 = await s.openComponentProps();
  await sleep(300);
  const dialog = document.querySelector('.shell-component-props');
  step('组件属性对话框可打开', !!dialog && !!(opened2 && opened2.opened));
  if (dialog) {
    const field = [...dialog.querySelectorAll('.shell-component-prop')].find((l) => l.textContent.includes('mask'));
    const select = field && field.querySelector('select');
    const input = field && field.querySelector('input');
    if (select) {
      // mask / hitTest 是“子元件”下拉（kind: 'child'）
      const opt = [...select.options].find((o) => o.value === first.id);
      if (opt) {
        select.value = first.id;
        select.dispatchEvent(new Event('change', { bubbles: true }));
      }
    } else if (input) {
      input.value = first.id;
      input.dispatchEvent(new Event('input', { bubbles: true }));
    }
    step('组件属性字段可填', !!(select || input));
  }
  if (dialog) {
    const saved = await s.saveComponentProps();
    step('组件属性可保存', !!(saved && saved.saved), { saved });
    const after3 = await comp();
    step('mask 写对', (after3.root_attrs || {}).mask === first.id, { mask: (after3.root_attrs || {}).mask });
  }
  return JSON.stringify(out);
} catch (e) { return JSON.stringify({ error: String((e && e.stack) || e) }); } })()`

const main = async () => {
  if (existsSync(project)) rmSync(project, { recursive: true, force: true })
  cpSync(srcProject, project, { recursive: true })
  console.log(`工程副本：${project}`)

  const { base, child } = await ensureServer()
  console.log(`服务：${base}`)
  try {
    const url = `${base}/?shell=official&project=${encodeURIComponent(project)}&package=Basic&component=Button.xml`
    const r = spawnSync(
      process.execPath,
      [capture, '--selector', 'body', '--out', 'C:/Temp/rea-quick-props.png', '--wait', '4000', '--eval', expr, '--url', url],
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
