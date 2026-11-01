#!/usr/bin/env node
/**
 * 编辑器 UI 闭环检查：官方编辑器自己的 UI 工程 vs 测试用的 fgui_lab 副本。
 *
 * 官方编辑器（fairygui/FairyGUI-Editor）的界面就是 `ui/` 这个 FGUI 工程生成的
 * （Unity 项目，Publish.json 指向 `../UnityProject/Assets/Resources/UI`）。
 * 测试语料 `fgui_lab` 是同一套 UI 的 **CocosCreator fork**：Basic/Builder 的 748 个
 * 文件归一化（CRLF→LF）后逐字节相同；额外带 Test/翻译/plugins/ui_dist。
 *
 * 本脚本只读两个工程，不改任何文件；用于防止测试副本悄悄漂移。
 *
 *   node scripts/editor_ui_parity.mjs [--canonical <dir>] [--lab <dir>]
 */
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import { join, relative, resolve } from 'node:path'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}
const canonical = resolve(opt('canonical', 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
const lab = resolve(opt('lab', 'D:/git-clone/future_lab/fgui_lab'))

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name)
    const st = statSync(p)
    if (st.isDirectory()) walk(p, out)
    else out.push(p)
  }
  return out
}

function projectInfo(root) {
  const fairy = readdirSync(root).find((n) => n.endsWith('.fairy'))
  const text = fairy ? readFileSync(join(root, fairy), 'utf8') : ''
  // 只读 projectDescription 标签；XML 声明里的 version="1.0" 不是工程类型版本。
  const tag = /<projectDescription[^>]*>/.exec(text)?.[0] ?? text
  const type = /type="([^"]+)"/.exec(tag)?.[1] ?? '(unknown)'
  const version = /version="([^"]+)"/.exec(tag)?.[1] ?? '(unknown)'
  let publish = {}
  try {
    publish = JSON.parse(readFileSync(join(root, 'settings/Publish.json'), 'utf8'))
  } catch {}
  const count = (pkg) => {
    const dir = join(root, 'assets', pkg)
    if (!existsSync(dir)) return 0
    return walk(dir).filter(
      (p) => p.endsWith('.xml') && !p.endsWith('package.xml'),
    ).length
  }
  return {
    fairy,
    type,
    version,
    publishPath: publish.path ?? '(none)',
    branchProcessing: publish.branchProcessing ?? '(none)',
    packages: ['Basic', 'Builder'].filter((p) => existsSync(join(root, 'assets', p))),
    components: count('Basic') + count('Builder'),
  }
}

if (!existsSync(canonical) || !existsSync(lab)) {
  console.error(`缺工程：canonical=${canonical} lab=${lab}`)
  process.exit(2)
}
const ci = projectInfo(canonical)
const li = projectInfo(lab)
console.log(`[canonical] ${canonical}`)
console.log(`  type=${ci.type} version=${ci.version} packages=${ci.packages.join(',')} components=${ci.components}`)
console.log(`  Publish.path=${ci.publishPath} branchProcessing=${ci.branchProcessing}`)
console.log(`[lab]       ${lab}`)
console.log(`  type=${li.type} version=${li.version} packages=${li.packages.join(',')} components=${li.components}`)
console.log(`  Publish.path=${li.publishPath} branchProcessing=${li.branchProcessing}`)

let same = 0
let diff = 0
const differences = []
for (const pkg of ['Basic', 'Builder']) {
  const a = join(canonical, 'assets', pkg)
  const b = join(lab, 'assets', pkg)
  const fa = new Map(walk(a).map((p) => [relative(a, p), p]))
  const fb = new Map(walk(b).map((p) => [relative(b, p), p]))
  for (const key of new Set([...fa.keys(), ...fb.keys()])) {
    if (!fa.has(key) || !fb.has(key)) {
      differences.push(`${pkg}/${key} only in ${fa.has(key) ? 'canonical' : 'lab'}`)
      diff++
      continue
    }
    const ba = readFileSync(fa.get(key))
    const bb = readFileSync(fb.get(key))
    // 文本类只比归一化后的内容；图片/二进制按原字节比，避免把 PNG 里的 CRLF 当行尾。
    const isText = /\.(xml|json|txt)$/i.test(key)
    const sameBytes = isText
      ? ba.toString('binary').replace(/\r\n/g, '\n') ===
        bb.toString('binary').replace(/\r\n/g, '\n')
      : ba.equals(bb)
    if (sameBytes) same++
    else {
      differences.push(`${pkg}/${key}`)
      diff++
    }
  }
}
console.log(`\n[Basic+Builder] normalized same=${same} diff=${diff}`)
for (const d of differences.slice(0, 20)) console.log(`  DIFF ${d}`)
if (differences.length > 20) console.log(`  … 另有 ${differences.length - 20} 项`)
if (diff > 0) {
  console.error('\nFAIL：测试副本与编辑器 UI 已漂移（归一化后仍不同）')
  process.exit(1)
}
console.log('\nPASS：Basic/Builder 与编辑器 UI 归一化后逐字节一致（差异只在 CRLF/额外 Test/翻译）')