#!/usr/bin/env node
/**
 * glyph.mjs 自检：门本身的行为，不重跑烘焙（那条链要编辑器，不定期跑）。
 *
 *   node scripts/glyph_selftest.mjs      # exit 0 全绿 / 1 有失败
 *
 * 覆盖：帮助与台阶表 · 每个台阶的引擎文件真的在 · 未知台阶的退出码 ·
 * plan 的占位替换与「人工步骤」必须被点名 · 参数透传真的进了引擎（用 `bake -h` 验）。
 */
import { spawnSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const GLYPH = resolve(ROOT, 'scripts/glyph.mjs')

let fails = 0
let count = 0

function check(name, cond, detail = '') {
  count++
  if (cond) console.log(`  ok   ${name}`)
  else {
    console.log(`  FAIL ${name}${detail ? ' — ' + detail : ''}`)
    fails++
  }
}

function glyph(args) {
  const r = spawnSync(process.execPath, [GLYPH, ...args], {
    cwd: ROOT,
    encoding: 'utf8',
    windowsHide: true,
  })
  return { code: r.status ?? 1, out: `${r.stdout || ''}${r.stderr || ''}` }
}

console.log('[1] 帮助与台阶表')
const h = glyph([])
check('无参数 → 退出 0', h.code === 0, `exit=${h.code}`)
check('帮助含「统一入口」', h.out.includes('统一入口'))
for (const s of ['charset', 'fixture', 'bake', 'merge', 'install', 'coverage', 'compare', 'text-fixture', 'text-metrics']) {
  check(`帮助列出 ${s}`, h.out.includes(s))
}
check('-h 与 --help 同效', glyph(['-h']).out === glyph(['--help']).out)

const l = glyph(['list', '--json'])
check('list --json → 退出 0', l.code === 0)
let steps = []
try {
  steps = JSON.parse(l.out)
} catch {
  check('list --json 是合法 JSON', false, l.out.slice(0, 80))
}
if (steps.length) {
  check('九个台阶', steps.length === 9, `实际 ${steps.length}`)
  check('每个台阶文件都在', steps.every((s) => existsSync(resolve(ROOT, s.file))), steps.filter((s) => !existsSync(resolve(ROOT, s.file))).map((s) => s.file).join(','))
  check('runtime 只有 node/python', steps.every((s) => s.runtime === 'node' || s.runtime === 'python'))
  check('chain 只有 prod/ruler', steps.every((s) => s.chain === 'prod' || s.chain === 'ruler'))
  check('都有 brief', steps.every((s) => s.brief && s.brief.length > 4))
  check('名字不重复', new Set(steps.map((s) => s.name)).size === steps.length)
}

console.log('\n[2] 错误路径')
const bad = glyph(['nope'])
check('未知台阶 → 退出 1', bad.code === 1, `exit=${bad.code}`)
check('未知台阶列出可用项', bad.out.includes('plan') && bad.out.includes('charset'))

console.log('\n[3] plan')
const p = glyph(['plan'])
check('plan → 退出 0', p.code === 0)
check('plan 点名人工步骤', p.out.includes('〔人工〕') && p.out.includes('没有脚本入口'))
check('plan 默认工作目录', p.out.includes('C:/Temp/glyph-atlas-work'))
check('plan 六步齐全', [1, 2, 3, 4, 5, 6].every((n) => p.out.includes(`\n${n}.`)))
const pw = glyph(['plan', '--work', 'D:/tmp/glyphwork'])
check('plan --work 替换路径', pw.out.includes('D:/tmp/glyphwork/charset.txt') && !pw.out.includes('C:/Temp/glyph-atlas-work'))

console.log('\n[4] 参数透传（真进引擎）')
const bh = glyph(['bake', '-h'])
check('bake -h → 退出 0', bh.code === 0, `exit=${bh.code}`)
check('透传到 glyph_bake.py（见到 --grid）', bh.out.includes('--grid'))
check('透传后是引擎自己的 help 文案', bh.out.includes('usage: glyph_bake.py'))

console.log('\n' + '-'.repeat(52))
if (fails) {
  console.log(`FAILED ${fails}/${count}`)
  process.exit(1)
}
console.log(`PASSED ${count}/${count}`)