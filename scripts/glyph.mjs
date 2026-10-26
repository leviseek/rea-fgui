#!/usr/bin/env node
/**
 * 字形图集（glyph atlas）统一入口 —— 一个门，九个台阶。
 *
 * 为什么有它：这条链原来是 6 个独立脚本，散在 docs/p3-*.md 的七八处命令里，
 * 每处都自带一长串 `C:/Temp/...` 路径；谁想跑一遍都得翻三个文档拼命令。
 * 现在一律 `node scripts/glyph.mjs <台阶>`，其余参数**原样透传**给原脚本
 * ——所以每个台阶的 `-h` 永远是这个脚本自己的真话，这里不复述、也不可能漂移。
 *
 * 两条纪律（本文件唯一替原脚本做的事）：
 *   1. cwd 固定为仓库根：原脚本的默认值里有 `refs/...`、`apps/viewer/public/glyph-atlas`
 *      这类相对路径，在别的目录里喊它们会静默落错地方。
 *   2. 退出码透传：台阶失败必须让 `&&` 链断掉，不能被门吞成 0。
 *
 * 生产链：charset → fixture →〔编辑器抓图·人工〕→ bake → install → coverage
 *                            └→ merge（往已有字号补烘时，替换 bake+install 的后半段）
 * 回归尺子（不在生产链上）：compare · text-metrics（夹具：text-fixture）
 */
import { spawnSync } from 'node:child_process'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const PYTHON = process.env.PYTHON || 'python'

/** 台阶表：name → 引擎与定位。chain 只用于 --help 的分组展示。 */
const STEPS = [
  {
    name: 'charset',
    file: 'scripts/collect_charset.mjs',
    runtime: 'node',
    chain: 'prod',
    brief: '扫工程 XML 抽字符集（text + 扩展 title；--text-only 只取 text）',
  },
  {
    name: 'fixture',
    file: 'scripts/glyph_fixture.mjs',
    runtime: 'node',
    chain: 'prod',
    brief: '生成 FGUI 探针工程（单字/双字/网格，可 --bold、--chars-file）',
  },
  {
    name: 'bake',
    file: 'scripts/glyph_bake.py',
    runtime: 'python',
    chain: 'prod',
    brief: '抓图 → 切 mask / 求 advance / 算 bearing → 写字号图集',
  },
  {
    name: 'merge',
    file: 'scripts/atlas_merge.py',
    runtime: 'python',
    chain: 'prod',
    brief: '把某字号的补充字模竖向追加进已有图集（补烘用）',
  },
  {
    name: 'install',
    file: 'scripts/install_atlas.mjs',
    runtime: 'node',
    chain: 'prod',
    brief: '安装到 apps/viewer/public/glyph-atlas（整体替换 + 逐套校验）',
  },
  {
    name: 'coverage',
    file: 'scripts/atlas_coverage.mjs',
    runtime: 'node',
    chain: 'prod',
    brief: '覆盖率矩阵（--no-capture 只算字符集，不起浏览器）',
  },
  {
    name: 'compare',
    file: 'scripts/glyph_compare.py',
    runtime: 'python',
    chain: 'ruler',
    brief: '字形级回归尺子：官方截图 vs 我方截图（--freetype 附带候选字模）',
  },
  {
    name: 'text-fixture',
    file: 'scripts/text_fixture.mjs',
    runtime: 'node',
    chain: 'ruler',
    brief: '生成文字行框夹具（17 变体，可重生）',
  },
  {
    name: 'text-metrics',
    file: 'scripts/text_metrics.py',
    runtime: 'python',
    chain: 'ruler',
    brief: '量文字行框：位置参数 <官方目录> <我方目录> [glob]',
  },
]

const byName = new Map(STEPS.map((s) => [s.name, s]))

function pad(s, n) {
  // 中文按两格算，让表格在等宽字体下不歪
  const w = [...s].reduce((a, ch) => a + (ch.charCodeAt(0) > 0x2e80 ? 2 : 1), 0)
  return s + ' '.repeat(Math.max(0, n - w))
}

function help() {
  const prod = STEPS.filter((s) => s.chain === 'prod')
  const ruler = STEPS.filter((s) => s.chain === 'ruler')
  console.log(`字形图集统一入口（node scripts/glyph.mjs <台阶> [原脚本参数...]）

生产链：
  charset ─ fixture ─〔编辑器抓图·人工〕─ bake ─ install ─ coverage
                        └─ merge（补烘同一字号时，替代 bake 的后半段）

${prod.map((s) => `  ${pad(s.name, 14)}${s.brief}`).join('\n')}

回归尺子（不在生产链上）：
${ruler.map((s) => `  ${pad(s.name, 14)}${s.brief}`).join('\n')}

门自己的命令：
  ${pad('plan [--work DIR]', 18)}打印整条链要跑什么、哪里要人、产物落在哪
  ${pad('list', 18)}台阶表（机器可读用 --json）
  ${pad('-h | --help', 18)}本页

约定：
  · 参数**原样透传**：\`node scripts/glyph.mjs bake -h\` 就是 glyph_bake.py 自己的说明，
    默认值以各脚本为准，本文件不复述（也就不存在两处漂移）。
  · cwd 恒为仓库根（${ROOT}），相对路径默认值不会落错地方。
  · 退出码透传：台阶失败则本命令失败，\`&&\` 链会断。
  · 找不到 python 时用 PYTHON 环境变量指定。`)
}

function plan(args) {
  const i = args.indexOf('--work')
  const work = i >= 0 && args[i + 1] ? args[i + 1] : 'C:/Temp/glyph-atlas-work'
  const charset = `${work}/charset.txt`
  const probe = `${work}/fixture`
  const captures = `${work}/official`
  const atlas = `${work}/atlas`

  const lines = [
    `字形图集生产链（工作目录 ${work}）`,
    '',
    `1. 字符集     node scripts/glyph.mjs charset --project <工程> --out ${charset}`,
    `2. 夹具       node scripts/glyph.mjs fixture --grid --out ${probe} --chars-file ${charset} --sizes 10,11,12,13,14,16,18,24,30,36 --cols 24`,
    `3. 抓图       〔人工〕把 tools/editor-capture 复制到 ${probe}/plugins/rea-capture，`,
    `              用 FairyGUI-Editor 打开 ${probe}/*.fairy，输出到 ${captures}`,
    `              —— 这一步没有脚本入口：它必须在编辑器进程内跑，命令行的替代品都不等价。`,
    `4. 烘焙       node scripts/glyph.mjs bake --grid ${probe}/grid-manifest.json --captures ${captures} --out ${atlas} --charset ${charset}`,
    `5. 安装       node scripts/glyph.mjs install --from ${atlas} --to apps/viewer/public/glyph-atlas --charset ${charset}`,
    `6. 覆盖率     node scripts/glyph.mjs coverage`,
    '',
    '补烘（某字号追加若干字，不重跑整条链）：',
    `   node scripts/glyph.mjs merge --dst apps/viewer/public/glyph-atlas --src <新烘的一套> --size <字号>`,
    '',
    '回归尺子：',
    `   node scripts/glyph.mjs compare [--official refs/official] [--ours refs/text-ours] [--freetype]`,
    `   node scripts/glyph.mjs text-fixture && node scripts/glyph.mjs text-metrics refs/official refs/text-ours`,
    '',
    '以上路径是**建议**的：各脚本自己的默认值以 `-h` 为准（门只透传，不覆盖）。',
  ]
  console.log(lines.join('\n'))
}

function list(json) {
  if (json) {
    console.log(JSON.stringify(STEPS.map(({ name, file, runtime, chain, brief }) => ({ name, file, runtime, chain, brief })), null, 2))
    return
  }
  for (const s of STEPS) console.log(`${pad(s.name, 14)}${pad(s.runtime, 8)}${s.file}`)
}

function run(step, rest) {
  const entry = resolve(ROOT, step.file)
  const cmd = step.runtime === 'python' ? PYTHON : process.execPath
  const argv = [entry, ...rest]
  const r = spawnSync(cmd, argv, { cwd: ROOT, stdio: 'inherit', windowsHide: false })
  if (r.error) {
    const why = r.error.code === 'ENOENT' ? `找不到 ${cmd}（python 用 PYTHON 环境变量指定）` : r.error.message
    console.error(`glyph ${step.name}: ${why}`)
    return 1
  }
  return r.status ?? 1
}

const [sub, ...rest] = process.argv.slice(2)

if (!sub || sub === '-h' || sub === '--help' || sub === 'help') {
  help()
  process.exit(0)
}
if (sub === 'plan') {
  plan(rest)
  process.exit(0)
}
if (sub === 'list') {
  list(rest.includes('--json'))
  process.exit(0)
}

const step = byName.get(sub)
if (!step) {
  console.error(`glyph: 没有这个台阶：${sub}`)
  console.error('可用：' + [...byName.keys()].join(' · ') + ' · plan · list')
  process.exit(1)
}
process.exit(run(step, rest))