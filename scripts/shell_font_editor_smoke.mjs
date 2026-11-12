#!/usr/bin/env node
/**
 * 位图字体编辑（官方 FontEditDialog.xml）的浏览器验收（真实写盘）：
 *   1. Library 字体右键出现 Edit Font...，点开对话框；
 *   2. UIBuilder 格式：行数/字符/偏移/占位/字号/行高/resizable/colored 写盘；
 *   3. 拖入图片（脚本用暴露方法模拟）新增字符、删除字符；
 *   4. Apply 不关窗；Cancel/关闭不写未应用的草稿；
 *   5. BMFont 格式：读出的格式/纹理集正确，改行高后仍是 BMFont 文本、其它行保留。
 *
 * 用法：
 *   node scripts/shell_font_editor_smoke.mjs              # 自己起一个临时服务（推荐）
 *   REA_BASE=http://127.0.0.1:7878 node scripts/shell_font_editor_smoke.mjs
 */
import { spawn, spawnSync } from 'node:child_process'
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { deflateSync } from 'node:zlib'

const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = process.env.REA_SMOKE_PROJECT || 'C:/Temp/rea-font-editor-smoke'
const port = Number(process.env.REA_SMOKE_PORT || 7937)
const capture = resolve('scripts/capture_stage.mjs')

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
  ihdr[8] = 8
  ihdr[9] = 2
  const raw = Buffer.alloc((width * 3 + 1) * height)
  for (let y = 0; y < height; y += 1) {
    const row = y * (width * 3 + 1)
    for (let x = 0; x < width; x += 1) {
      const i = row + 1 + x * 3
      raw[i] = (x * 31) % 256
      raw[i + 1] = (y * 31) % 256
      raw[i + 2] = 0x90
    }
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw)),
    chunk('IEND', Buffer.alloc(0)),
  ])
}

/** 官方 UI 工程没有字体资源；这里加一个自洽的 Fonts 包（两张字形图 + UIBuilder/BMFont 各一个 .fnt）。 */
function writeFontFixture() {
  const dir = resolve(project, 'assets/Fonts')
  mkdirSync(dir, { recursive: true })
  writeFileSync(resolve(dir, 'a.png'), makePng(8, 8))
  writeFileSync(resolve(dir, 'b.png'), makePng(8, 8))
  writeFileSync(resolve(dir, 'atlas.png'), makePng(16, 8))
  writeFileSync(
    resolve(dir, 'UI.fnt'),
    [
      'info creator=UIBuilder',
      'common lineHeight=0',
      'char id=48 img=imgA xoffset=0 yoffset=0 xadvance=10',
      'char id=49 img=imgB xoffset=0 yoffset=0 xadvance=10',
      '',
    ].join('\n'),
  )
  writeFileSync(
    resolve(dir, 'BM.fnt'),
    [
      'info face="Demo" size=32 bold=0 italic=0',
      'common lineHeight=32 base=26 scaleW=16 scaleH=8 pages=1 packed=0',
      'page id=0 file="atlas.png"',
      'chars count=2',
      'char id=35 x=0 y=0 width=8 height=8 xoffset=0 yoffset=0 xadvance=8 page=0 chnl=15',
      'char id=65 x=8 y=0 width=8 height=8 xoffset=0 yoffset=0 xadvance=8 page=0 chnl=15',
      '',
    ].join('\n'),
  )
  writeFileSync(
    resolve(dir, 'package.xml'),
    [
      '<?xml version="1.0" encoding="utf-8"?>',
      '<packageDescription id="fontpkg">',
      '  <resources>',
      '    <image id="imgA" name="a.png" path="/"/>',
      '    <image id="imgB" name="b.png" path="/"/>',
      '    <image id="atlas" name="atlas.png" path="/"/>',
      '    <font id="fntUI" name="UI.fnt" path="/"/>',
      '    <font id="fntBM" name="BM.fnt" path="/" texture="atlas"/>',
      '  </resources>',
      '</packageDescription>',
      '',
    ].join('\n'),
  )
}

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
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms));
  const project=${JSON.stringify(project)};
  const until=async(fn,ms=30000)=>{const t=Date.now();while(Date.now()-t<ms){const v=await fn();if(v)return v;await sleep(120)}return null};
  const s=window.__reaShell;
  if(!s)return JSON.stringify({noShell:true});
  await until(()=>s.ready,30000);
  const stateOf=async(id)=>await (await fetch('/api/font/state?project='+encodeURIComponent(project)+'&package=Fonts&id='+encodeURIComponent(id))).json();
  const out={};
  await s.refreshLibrary();
  await until(()=> (window.__reaLibraryRows||[]).length, 20000);

  // 1) 真实右键入口
  const rows=window.__reaLibraryRows||[];
  const idx=rows.findIndex(r=>r.resource&&r.resource.kind==='font'&&String(r.resource.name).endsWith('UI.fnt'));
  out.rowFound=idx>=0;
  if(idx<0)return JSON.stringify(out);
  s.openLibraryMenuAt(idx);
  await sleep(300);
  const btn=[...document.querySelectorAll('.shell-context-menu button')].find(b=>b.textContent.trim()==='Edit Font...');
  out.menu=!!btn;
  if(btn)btn.click();
  out.dialogOpen=!!(await until(()=>document.querySelector('.shell-fonteditor'),15000));
  out.state=await until(()=>s.fontEditor&&s.fontEditor.hash?true:null,15000);
  // Library 列表可能在 refresh 后重建，行号会漂；确认打开的是 UI.fnt，否则用 id 直接开。
  out.menuOpenedName=s.fontEditor?.name;
  if(s.fontEditor&&s.fontEditor.name!=='UI.fnt'){
    s.closeFontEditor();
    await until(()=>!document.querySelector('.shell-fonteditor'),5000);
    await s.openFontEditorFor('Fonts','fntUI');
    out.dialogOpen=!!(await until(()=>document.querySelector('.shell-fonteditor'),15000));
  }
  const initial=await stateOf(rows[idx].resource.id);
  out.initial={format:initial.format,count:initial.glyphs.length,size:initial.size};
  out.rows=document.querySelectorAll('.shell-fonteditor-row').length;
  out.preview=!!document.querySelector('.shell-fonteditor-preview');

  // 2) 改字号/行高/默认占位/两个开关
  s.setFontEditorField('size','50');
  s.setFontEditorField('lineHeight','48');
  s.setFontEditorField('defaultAdvance','30');
  s.fontEditorToggleFlag('resizable');
  s.fontEditorToggleFlag('colored');
  s.setFontGlyphField(0,'ch','A');
  s.setFontGlyphField(0,'xoffset','2');
  s.setFontGlyphField(0,'yoffset','-1');
  s.setFontGlyphField(0,'xadvance','40');

  // 3) 对话框内的图片下拉加一行（真实 DOM），再补 B/C、删 C
  {
    const sel=document.querySelector('.shell-fonteditor-add select');
    const btn=document.querySelector('.shell-fonteditor-add button');
    out.picker=!!(sel&&btn);
    if(sel&&btn){
      sel.value='imgA';
      sel.dispatchEvent(new Event('change',{bubbles:true}));
      await sleep(120);
      btn.click();
      await sleep(200);
    }
    out.pickerAdded=s.fontEditor.glyphs.length;
    s.setFontGlyphField(2,'ch','D');
    s.setFontGlyphField(2,'xadvance','12');
  }
  s.fontEditorAddGlyph('imgA','B');
  s.fontEditorAddGlyph('imgB','C');
  out.afterAdd=s.fontEditor.glyphs.length;
  s.fontEditorPick(s.fontEditor.glyphs.length-1);
  s.fontEditorDeleteGlyph();
  out.afterDelete=s.fontEditor.glyphs.length;

  // 4) Apply 不关窗
  const applied=await s.applyFontEditor(false);
  out.applied=!!(applied&&applied.saved);
  out.applyKeptOpen=!!document.querySelector('.shell-fonteditor');
  const saved=await stateOf(rows[idx].resource.id);
  out.saved={format:saved.format,count:saved.glyphs.length,size:saved.size,lineHeight:saved.lineHeight,defaultAdvance:saved.defaultAdvance,resizable:saved.resizable,colored:saved.colored};
  out.glyphA=saved.glyphs.find(g=>g.ch==='A');
  out.glyphB=saved.glyphs.find(g=>g.ch==='B');
  out.savedGlyphs=saved.glyphs;
out.noGlyphC=!saved.glyphs.some(g=>g.ch==='C');

  // 5) 关闭后重新打开：草稿 64 不应写盘
  s.setFontEditorField('size','64');
  s.closeFontEditor();
  out.closed=!!(await until(()=>!document.querySelector('.shell-fonteditor'),5000));
  const reopened=await s.openFontEditorFor('Fonts',rows[idx].resource.id);
  out.reopened=!!reopened && !!(await until(()=>s.fontEditor&&s.fontEditor.name==='UI.fnt'&&s.fontEditor.size==='50',10000));
  out.reopenSize=s.fontEditor?.size;
  s.closeFontEditor();
  await until(()=>!document.querySelector('.shell-fonteditor'),5000);

  // 6) BMFont 格式
  const bm=await s.openFontEditorFor('Fonts','fntBM');
  out.bmOpen=!!bm && !!(await until(()=>s.fontEditor&&s.fontEditor.format==='bmfont',10000));
  out.bmFormat=s.fontEditor?.format;
  out.bmAtlas=s.fontEditor?.atlas;
  out.bmAtlasImage=s.fontEditor?.atlasImage;
  out.bmCount=s.fontEditor?.glyphs.length;
  s.setFontEditorField('lineHeight','40');
  const bmApplied=await s.applyFontEditor(true);
  out.bmApplied=!!(bmApplied&&bmApplied.saved);
  out.bmClosed=!!(await until(()=>!document.querySelector('.shell-fonteditor'),5000));

  const v=await (await fetch('/api/validate?project='+encodeURIComponent(project))).json();
  out.validate={errors:v.errors,total:v.total};
  return JSON.stringify(out);
} catch(err){ return JSON.stringify({exception:String(err&&err.stack||err)}) } })()`

try {
  rmSync(project, { recursive: true, force: true })
  cpSync(src, project, { recursive: true })
  writeFontFixture()
  console.log(`工程副本：${project}`)
  const { base, child } = await ensureServer()
  console.log(`服务：${base}`)
  try {
    const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`
    const cap = spawnSync(
      process.execPath,
      [
        capture,
        '--selector',
        '.shell-library canvas',
        '--out',
        'C:/Temp/shell-font-editor-smoke.png',
        '--wait',
        '9000',
        '--timeout',
        '420000',
        '--eval',
        expr,
        '--url',
        url,
      ],
      { encoding: 'utf8', timeout: 420000 },
    )
    const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
    if (!line) throw new Error(`没有 EVAL 结果：${cap.status} ${cap.stderr || cap.stdout}`)
    const raw = JSON.parse(line.slice(5))
    const got = typeof raw === 'string' ? JSON.parse(raw) : raw
    if (got.exception) throw new Error(got.exception)
    const savedGlyphD = (o) => (o.savedGlyphs || []).find((g) => g.ch === 'D')
    const fnt = readFileSync(`${project}/assets/Fonts/UI.fnt`, 'utf8')
    const bm = readFileSync(`${project}/assets/Fonts/BM.fnt`, 'utf8')

    const checks = [
      ['Library 里有 .fnt 字体', got.rowFound === true],
      ['右键有 Edit Font...', got.menu === true],
      ['字体编辑对话框打开', got.dialogOpen === true],
      ['读到 UIBuilder 格式/2 个字符', got.initial?.format === 'uibuilder' && got.initial?.count === 2],
      ['行输入层 2 行', got.rows === 2],
      ['有字符预览图', got.preview === true],
      ['下拉加图片行', got.picker === true && got.pickerAdded === 3],
      ['加两个字符', got.afterAdd === 5],
      ['删一个字符', got.afterDelete === 4],
      ['Apply 写盘且不关窗', got.applied === true && got.applyKeptOpen === true],
      ['数量 4 / 字号 50 / 行高 48 / 默认占位 30', got.saved?.count === 4 && got.saved?.size === 50 && got.saved?.lineHeight === 48 && got.saved?.defaultAdvance === 30],
      ['resizable/colored 写对', got.saved?.resizable === true && got.saved?.colored === true],
      ['A 行写对', got.glyphA && got.glyphA.id === 65 && got.glyphA.xoffset === 2 && got.glyphA.yoffset === -1 && got.glyphA.xadvance === 40],
      ['B 行写对（带图片）', got.glyphB && got.glyphB.img === 'imgA'],
      ['D 行写对（下拉入口）', savedGlyphD(got) && savedGlyphD(got).img === 'imgA' && savedGlyphD(got).xadvance === 12],
      ['C 已删除', got.noGlyphC === true],
      ['关闭对话框', got.closed === true],
      ['重开后字号仍是 50（未保存的 64 没写盘）', got.reopened === true && got.reopenSize === '50'],
      ['.fnt 文本是 UIBuilder 格式', /info creator=UIBuilder[^\\n]*size=50/.test(fnt) && /common lineHeight=48 xadvance=30/.test(fnt) && /char id=65 img=imgA xoffset=2 yoffset=-1 xadvance=40/.test(fnt)],
      ['BMFont 字体打开（格式/纹理集）', got.bmFormat === 'bmfont' && got.bmAtlas === 'atlas.png'],
      ['BMFont 2 个字符', got.bmCount === 2],
      ['BMFont 行高写盘并关窗', got.bmApplied === true && got.bmClosed === true && /common lineHeight=40/.test(bm)],
      ['BMFont 其它行保留', /^info face=/m.test(bm) && /^page id=0 file="atlas.png"/m.test(bm) && /^chars count=2/m.test(bm)],
      ['validate 无错误', got.validate?.errors === 0],
    ]
    for (const [name, ok] of checks) {
      console.log(`  ${ok ? 'PASS' : 'FAIL'}  ${name}`)
    }
    const failed = checks.filter(([, ok]) => !ok)
    console.log(`\n${checks.length - failed.length}/${checks.length} 通过`)
    if (failed.length) {
      console.log('原始结果：', JSON.stringify(got, null, 2))
      console.log('HitNumber.fnt：', fnt)
      process.exitCode = 1
    }
  } finally {
    if (child) child.kill()
  }
} catch (e) {
  console.error(e?.stack || e)
  process.exitCode = 1
}