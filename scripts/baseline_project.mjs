/**
 * 生成可重置的基线工程副本：
 *   node scripts/baseline_project.mjs --source <FGUI 工程> --dest <副本目录>
 *
 * 注意：`D:/git-clone/future_lab/fgui_lab` 是**测试副本**（编辑器 UI 的 CocosCreator fork，
 * CRLF；canonical 是 `D:/ai-work/fgui-agent/FairyGUI-Editor/ui`，Unity，LF）。两者
 * Basic/Builder 归一化后 748/748 相同；用 lab 是因为它带 ui_dist/plugins/Test。
 * 幂等：每次都会删掉旧副本重新拷贝，并写入 manifest（sha256）。
 * 校验：--verify 会重算 hash，发现副本被手改过就报错。
 */
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync, copyFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { join, parse, relative, resolve, sep } from 'node:path'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}

const verifyOnly = args.includes('--verify')
const MANIFEST = '.baseline-manifest.json'
const SKIP = new Set(['.objs', '.git', 'node_modules'])

function usage(msg) {
  if (msg) console.error(`error: ${msg}`)
  console.error('usage: node scripts/baseline_project.mjs --source <project> --dest <copy> [--verify]')
  process.exit(2)
}

if (args.includes('--help') || args.includes('-h')) usage()
// 先看原始参数再 resolve：resolve('') 等于 cwd，后面 rmSync 会删掉当前目录。
// 2026-10-28 实测：误传 --help 时脚本试图 rmSync(D:\\ai-work\\rea)，被 EPERM 挡下。
if (!opt('source', '') || !opt('dest', '')) usage('--source 与 --dest 都是必填，不接受默认值')
const source = resolve(opt('source', ''))
const dest = resolve(opt('dest', ''))
if (dest === source) usage('--dest 不能与 --source 相同')
if (dest === process.cwd() || process.cwd().startsWith(dest + sep) || dest === parse(dest).root) {
  usage('--dest 不能是当前目录、其祖先或盘根')
}

const sha = (path) => createHash('sha256').update(readFileSync(path)).digest('hex')

function walk(root, dir = root, out = []) {
  for (const name of readdirSync(dir)) {
    if (SKIP.has(name)) continue
    const p = join(dir, name)
    const st = statSync(p)
    if (st.isDirectory()) walk(root, p, out)
    else out.push(relative(root, p).replace(/\\/g, '/'))
  }
  return out
}

function filesUnder(root) {
  const out = []
  for (const sub of ['assets', 'settings']) {
    const p = join(root, sub)
    if (existsSync(p)) walk(root, p, out)
  }
  return out.sort()
}

function manifestOf(root, files) {
  return {
    source: root,
    generatedAt: new Date().toISOString(),
    count: files.length,
    files: Object.fromEntries(files.map((f) => [f, sha(join(root, f))])),
  }
}

if (verifyOnly) {
  const mf = join(dest, MANIFEST)
  if (!existsSync(mf)) {
    console.error(`no manifest at ${mf}`)
    process.exit(1)
  }
  const m = JSON.parse(readFileSync(mf, 'utf8'))
  const files = filesUnder(dest)
  let drift = 0
  for (const f of files) {
    const h = sha(join(dest, f))
    if (m.files[f] !== h) {
      console.log(`DRIFT ${f}`)
      drift++
    }
  }
  for (const f of Object.keys(m.files)) {
    if (!files.includes(f)) {
      console.log(`MISSING ${f}`)
      drift++
    }
  }
  console.log(drift === 0 ? `OK ${files.length} 个文件与 manifest 一致` : `发现 ${drift} 处漂移`)
  process.exit(drift === 0 ? 0 : 1)
}

// 重置副本
rmSync(dest, { recursive: true, force: true })
mkdirSync(dest, { recursive: true })
for (const name of readdirSync(source)) {
  if (SKIP.has(name)) continue
  const from = join(source, name)
  const to = join(dest, name)
  if (statSync(from).isDirectory()) {
    copyDir(from, to)
  } else {
    copyFileSync(from, to)
  }
}

function copyDir(from, to) {
  mkdirSync(to, { recursive: true })
  for (const name of readdirSync(from)) {
    if (SKIP.has(name)) continue
    const f = join(from, name)
    const t = join(to, name)
    if (statSync(f).isDirectory()) copyDir(f, t)
    else copyFileSync(f, t)
  }
}

// ToolPlugin 的 opencc-js 是 git submodule（plugins/ToolPlugin/3rd/opencc-js）。
// 未初始化时编辑器会报「opencc 未找到」；基线只用于抓图，缺依赖就剔除该插件。
const toolPlugin = join(dest, 'plugins', 'ToolPlugin')
const opencc = join(toolPlugin, '3rd', 'opencc-js', 'dist', 'umd', 'full.js')
if (existsSync(toolPlugin) && !existsSync(opencc)) {
  rmSync(toolPlugin, { recursive: true, force: true })
  console.log('  剔除 plugins/ToolPlugin：opencc 子模块未初始化（需要它请先在源工程跑 git submodule update --init）')
}

// 安装抓图插件
const pluginSrc = resolve('tools/editor-capture')
const pluginDst = join(dest, 'plugins', 'rea-capture')
mkdirSync(pluginDst, { recursive: true })
for (const name of ['main.lua', 'package.json']) {
  copyFileSync(join(pluginSrc, name), join(pluginDst, name))
}

const files = filesUnder(dest)
const manifest = manifestOf(dest, files)
writeFileSync(join(dest, MANIFEST), JSON.stringify(manifest, null, 2))
console.log(`已重置副本：${dest}`)
console.log(`  源工程：${source}`)
console.log(`  文件数：${files.length}（assets + settings）`)
console.log(`  插件：plugins/rea-capture`)
