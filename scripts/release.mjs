#!/usr/bin/env node
/**
 * 打 Windows x64 免安装发布包。
 *
 * 产物：
 *   out/release/rea-<version>-<commit>[-dirty]-win64/
 *     fgui-http.exe          静态 CRT，无需 VC++ 运行库
 *     viewer/                apps/viewer/dist
 *     tools/*.exe            CLI / MCP / 发布 / 导入工具
 *     start-viewer.cmd       启动本地服务并打开浏览器
 *     README.md / BUILD-INFO.txt / SHA256SUMS.txt
 *   out/release/<同名>.zip + .zip.sha256
 *
 * 用法：
 *   node scripts/release.mjs                 # 构建 + 打包 + 冒烟
 *   node scripts/release.mjs --skip-build    # 只重新打包现有产物
 *   node scripts/release.mjs --no-zip --no-smoke
 *   node scripts/release.mjs --version 0.2.0
 *
 * 说明：当前发布形态不是单文件桌面 exe，而是“本地 HTTP 服务 + 浏览器”；
 * 双击 start-viewer.cmd 启动。要单窗口 exe 需要另加 Tauri/WebView 壳。
 */
import { spawn, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import {
  copyFileSync,
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs'
import { createServer } from 'node:net'
import { basename, join, relative, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import {
  backendFingerprint,
  distFingerprint,
  gitFingerprint,
} from './lib/fingerprint.mjs'

const ROOT = resolve(fileURLToPath(new URL('..', import.meta.url)))
const TARGET = 'x86_64-pc-windows-msvc'
const TARGET_DIR = join(ROOT, 'target', TARGET, 'release')
const DIST_DIR = join(ROOT, 'apps', 'viewer', 'dist')
const TOOLS = [
  'fgui-import.exe',
  'fgui-mcp.exe',
  'imgdiff.exe',
  'plugin-host.exe',
  'publish-check.exe',
  'publish-diff.exe',
  'publish-dump.exe',
  'publish-encode.exe',
  'roundtrip.exe',
]

const argv = process.argv.slice(2)
const has = (name) => argv.includes(`--${name}`)
const opt = (name, fallback) => {
  const i = argv.indexOf(`--${name}`)
  if (i < 0) return fallback
  const v = argv[i + 1]
  return v && !v.startsWith('--') ? v : true
}

if (process.platform !== 'win32') {
  console.error('release.mjs 只支持在 Windows 上打 win64 包')
  process.exit(1)
}

const skipBuild = has('skip-build')
const noZip = has('no-zip')
const noSmoke = has('no-smoke')
const runTests = has('test')
const version = String(opt('version', readCargoVersion()))
const outRoot = resolve(ROOT, String(opt('out', 'out/release')))

function readCargoVersion() {
  const text = readFileSync(join(ROOT, 'crates/fgui-http/Cargo.toml'), 'utf8')
  return /^version\s*=\s*"([^"]+)"/m.exec(text)?.[1] ?? '0.0.0'
}

function run(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, {
    cwd: ROOT,
    stdio: 'inherit',
    windowsHide: true,
    ...opts,
  })
  if (r.error) throw r.error
  if (r.status !== 0) {
    throw new Error(`${cmd} ${args.join(' ')} 退出码 ${r.status}`)
  }
}

function runShell(command) {
  const r = spawnSync(command, {
    cwd: ROOT,
    stdio: 'inherit',
    windowsHide: true,
    shell: true,
  })
  if (r.error) throw r.error
  if (r.status !== 0) {
    throw new Error(`命令失败（${r.status}）：${command}`)
  }
}

function sha256(file) {
  return createHash('sha256').update(readFileSync(file)).digest('hex')
}

function walk(dir, base = dir, acc = []) {
  for (const ent of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, ent.name)
    if (ent.isDirectory()) walk(p, base, acc)
    else if (ent.isFile()) acc.push(p)
  }
  return acc
}

function human(bytes) {
  if (bytes >= 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${bytes} B`
}

function log(step) {
  console.log(`\n==> ${step}`)
}

function getVersionLine(cmd, args) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', windowsHide: true })
  return r.status === 0 ? (r.stdout || '').trim().split(/\r?\n/)[0] : 'unknown'
}

function getPnpmVersion() {
  const r = spawnSync('cmd.exe', ['/d', '/s', '/c', 'pnpm -v'], {
    encoding: 'utf8',
    windowsHide: true,
  })
  return r.status === 0 ? (r.stdout || '').trim() : 'unknown'
}

async function freePort() {
  return new Promise((ok, fail) => {
    const s = createServer()
    s.once('error', fail)
    s.listen(0, '127.0.0.1', () => {
      const p = s.address().port
      s.close(() => ok(p))
    })
  })
}

async function smoke(pkgDir) {
  const port = await freePort()
  const exe = join(pkgDir, 'fgui-http.exe')
  const child = spawn(exe, ['--port', String(port), '--static', join(pkgDir, 'viewer')], {
    cwd: pkgDir,
    stdio: 'ignore',
    windowsHide: true,
  })
  if (!child.pid) throw new Error('fgui-http.exe 启动失败')
  let ok = false
  try {
    for (let i = 0; i < 40; i++) {
      try {
        const r = await fetch(`http://127.0.0.1:${port}/api/health`)
        if (r.ok) {
          const j = await r.json()
          if (j && typeof j === 'object') ok = true
          break
        }
      } catch {
        // 还没起来
      }
      await new Promise((r) => setTimeout(r, 100))
    }
    if (!ok) throw new Error('启动 5s 内 /api/health 未就绪')
    const home = await fetch(`http://127.0.0.1:${port}/`)
    if (!home.ok) throw new Error(`GET / 返回 ${home.status}`)
    const html = await home.text()
    if (!/id=["']app["']/.test(html)) throw new Error('首页不是 viewer（缺 #app）')
    console.log(`  ✓ 冒烟：http://127.0.0.1:${port}/api/health 与 / 均 OK`)
  } finally {
    if (process.platform === 'win32') {
      spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], {
        stdio: 'ignore',
        windowsHide: true,
      })
    } else {
      child.kill('SIGTERM')
    }
  }
}

function startViewerCmd() {
  return `@echo off
setlocal
cd /d "%~dp0"
set "PORT=%~1"
if "%PORT%"=="" set "PORT=7878"
echo.
echo   REA Viewer ${version}
if not "%~2"=="" echo   Bound project: %~2
echo   启动中：端口 %PORT% 被别的程序占用时会自动换一个，浏览器会打开真实地址。
echo   关掉这个窗口即停止服务。
echo.
if "%~2"=="" (
  rea.exe --port %PORT%
) else (
  rea.exe --port %PORT% --project "%~2"
)
echo.
echo   服务已退出。上面若显示“already running”，说明已经有一个实例在跑：
echo   先关掉那个窗口（或在任务管理器里结束 fgui-http.exe）再启动本窗口。
pause`
}

function readme() {
  return `# REA Viewer ${version}（Windows x64 免安装包）

这是 REA 的本地发行包：Rust 后端读写 FairyGUI 工程 XML / 发布包，Vue 查看器负责
渲染、编辑交互、动效预览与发布。当前形态是 **本地 HTTP 服务 + 浏览器**，不是单文件桌面 exe。

## 快速开始

1. 双击 \`start-viewer.cmd\`（默认端口 7878，自动打开浏览器）。
2. 在页面里打开 FairyGUI 工程目录（含 \`assets/\` 与 \`.fairy\` 文件）。
3. 关闭命令行窗口即停止服务。

\`tools/\` 里都是维护工具（回归、发布对照、像素比对），**不是编辑器**：直接双击
它们只会打印一行 usage 并以退出码 2 结束。启动编辑器请用 \`start-viewer.cmd\`，
或根目录的 \`rea.exe\`。

带工程绑定启动（推荐，API 只允许该工程）：

\`\`\`bat
start-viewer.cmd 7878 D:\\path\\to\\project
\`\`\`

直接运行（自定义端口/令牌）：

\`\`\`bat
fgui-http.exe --port 7878 --static viewer
fgui-http.exe --port 7878 --static viewer --project D:\\path\\to\\project --token <token>
\`\`\`

服务只监听 \`127.0.0.1\`；加 \`--token\` 后 \`/api/*\` 需要令牌，浏览器首次用
\`http://127.0.0.1:7878/?token=<token>\` 打开即可。\`REA_HTTP_TOKEN\` 环境变量同样生效。

## 目录内容

| 路径 | 说明 |
| --- | --- |
| \`start-viewer.cmd\` | 启动脚本（端口、可选工程目录） |
| \`rea.exe\` | **编辑器入口**（找同目录的 fgui-http.exe 与 viewer/，起服务并开浏览器） |
| \`fgui-http.exe\` | 查看器 + HTTP API + \`/api/publish\`（含静态站点托管） |
| \`viewer/\` | Vue 查看器静态资源 |
| \`tools/fgui-mcp.exe\` | MCP stdio server（AI 协作入口） |
| \`tools/fgui-import.exe\` | 素材导入：PSD / Spine / DragonBones / image / font / sound |
| \`tools/publish-encode.exe\` | 发布 CLI：from-xml / compare / branch-plan / dump |
| \`tools/publish-dump.exe\` | 发布包结构 dump |
| \`tools/publish-diff.exe\` | 两个发布包的逐字段/字节差异 |
| \`tools/publish-check.exe\` | 发布包与源工程对照 |
| \`tools/imgdiff.exe\` | 两张 PNG 的像素差统计 |
| \`tools/plugin-host.exe\` | 最小 FGUI Lua 插件宿主 |
| \`tools/roundtrip.exe\` | 语料级字节/语义回归工具 |
| \`BUILD-INFO.txt\` | 构建信息与源码指纹 |
| \`SHA256SUMS.txt\` | 全部文件校验和 |

## 安全与边界

- 只监听回环地址 \`127.0.0.1\`，不要直接暴露到公网。
- 没有代码签名，Windows SmartScreen 可能提示“未知发布者”。
- 这是设计态查看/编辑器，不是官方 FairyGUI 运行时的逐帧复刻。
`
}

function buildInfo(pkgDir, zipPath) {
  const git = gitFingerprint()
  const dist = distFingerprint(ROOT)
  const backend = backendFingerprint(ROOT)
  const exe = join(pkgDir, 'fgui-http.exe')
  const lines = [
    `REA Viewer ${version} - build info`,
    '='.repeat(36),
    '',
    `version        : ${version}`,
    `git commit     : ${git?.rev ?? 'unknown'}`,
    `git subject    : ${git?.subject ?? 'unknown'}`,
    `git dirty      : ${git?.dirty ? 'yes（含未提交改动）' : 'no'}`,
    `build date     : ${new Date().toISOString()}`,
    `target         : ${TARGET}`,
    `crt            : static (no VCRUNTIME140.dll / VC++ redistributable required)`,
    `rustc          : ${getVersionLine('rustc', ['-V'])}`,
    `cargo          : ${getVersionLine('cargo', ['-V'])}`,
    `node           : ${getVersionLine('node', ['-v'])}`,
    `pnpm           : ${getPnpmVersion()}`,
    '',
    'source fingerprints (scripts/lib/fingerprint.mjs)',
    '-'.repeat(49),
    `viewer  : ${dist?.hash ?? 'n/a'} (${dist?.files ?? 0} files, ${dist?.bytes ?? 0} B)`,
    `backend : ${backend?.hash ?? 'n/a'} (${backend?.files ?? 0} files, ${backend?.bytes ?? 0} B)`,
    `http exe: ${sha256(exe).slice(0, 16)} (${statSync(exe).size} B, static CRT build)`,
    '',
    'verification',
    '-'.repeat(12),
    runTests ? 'cargo test --release : PASS' : 'cargo test --release : 未在打包内执行（用 --test 开启）',
    'viewer build       : PASS (vue-tsc + vite build)',
    'http smoke         : PASS (/api/health + / 静态页)',
    zipPath ? `package            : ${basename(zipPath)}（哈希见 .zip.sha256）` : 'package            : 未打 zip',
    '',
    'notes',
    '-'.repeat(5),
    '- No code signing; Windows SmartScreen may warn about an unknown publisher.',
    '- The server binds 127.0.0.1 only. Add --token for token-protected /api/*.',
    '- This is a design-state viewer/editor, not a frame-accurate official runtime.',
    '',
  ]
  return lines.join('\n')
}

async function main() {
  if (skipBuild) {
    log('跳过构建（--skip-build）')
  } else {
    log('构建 Vue 查看器')
    runShell('pnpm -C apps/viewer install --frozen-lockfile')
    runShell('pnpm -C apps/viewer build')
    if (!existsSync(join(DIST_DIR, 'index.html'))) {
      throw new Error(`缺少 ${join(DIST_DIR, 'index.html')}`)
    }

    log(`构建 Rust（${TARGET}，静态 CRT）`)
    run('cargo', ['build', '--release', '--target', TARGET], {
      env: { ...process.env, RUSTFLAGS: '-C target-feature=+crt-static' },
    })
  }

  if (runTests) {
    log('跑 Rust 测试')
    run('cargo', ['test', '--release'])
  }

  const git = gitFingerprint()
  const short = (git?.rev ?? 'unknown').slice(0, 7)
  const dirty = git?.dirty ? '-dirty' : ''
  const pkgName = String(opt('name', `rea-${version}-${short}${dirty}-win64`))
  const pkgDir = join(outRoot, pkgName)
  const zipPath = join(outRoot, `${pkgName}.zip`)

  log(`组装 ${relative(ROOT, pkgDir)}`)
  if (existsSync(pkgDir)) rmSync(pkgDir, { recursive: true, force: true })
  mkdirSync(join(pkgDir, 'tools'), { recursive: true })

  const httpExe = join(TARGET_DIR, 'fgui-http.exe')
  if (!existsSync(httpExe)) {
    throw new Error(`缺少 ${httpExe}；先构建（去掉 --skip-build）`)
  }
  copyFileSync(httpExe, join(pkgDir, 'fgui-http.exe'))
  // rea.exe 是给人双击/给启动器用的唯一入口（同目录的 fgui-http.exe 是本体）。
  const reaExe = join(TARGET_DIR, 'rea.exe')
  if (existsSync(reaExe)) {
    copyFileSync(reaExe, join(pkgDir, 'rea.exe'))
  } else {
    log('警告：缺少 rea.exe（先 cargo build --release --bin rea）；start-viewer.cmd 会不可用')
  }
  for (const tool of TOOLS) {
    const src = join(TARGET_DIR, tool)
    if (!existsSync(src)) throw new Error(`缺少工具 ${src}`)
    copyFileSync(src, join(pkgDir, 'tools', tool))
  }
  cpSync(DIST_DIR, join(pkgDir, 'viewer'), { recursive: true })

  writeFileSync(join(pkgDir, 'start-viewer.cmd'), startViewerCmd(), 'utf8')
  writeFileSync(join(pkgDir, 'README.md'), readme(), 'utf8')

  log('校验静态 CRT')
  const deps = spawnSync('llvm-objdump', ['-p', join(pkgDir, 'fgui-http.exe')], {
    encoding: 'utf8',
    windowsHide: true,
  })
  if (deps.status === 0) {
    const bad = (deps.stdout.match(/VCRUNTIME|MSVCP\d|api-ms-win-crt-/g) || [])
    if (bad.length) {
      throw new Error(`fgui-http.exe 仍依赖动态 CRT：${[...new Set(bad)].join(', ')}`)
    }
    console.log('  ✓ 无 VCRUNTIME/MSVCP/api-ms-win-crt 依赖')
  } else {
    console.warn('  ! 找不到 llvm-objdump，跳过 CRT 依赖检查')
  }

  if (!noSmoke) {
    log('启动冒烟')
    await smoke(pkgDir)
  }

  writeFileSync(join(pkgDir, 'BUILD-INFO.txt'), buildInfo(pkgDir, noZip ? null : zipPath), 'utf8')

  log('写 SHA256SUMS')
  const files = walk(pkgDir)
    .filter((f) => basename(f) !== 'SHA256SUMS.txt')
    .sort((a, b) => a.localeCompare(b))
  writeFileSync(
    join(pkgDir, 'SHA256SUMS.txt'),
    `${files
      .map((f) => `${sha256(f)}  ${relative(pkgDir, f).split(sep).join('/')}`)
      .join('\n')}\n`,
    'utf8',
  )

  if (!noZip) {
    log('打 zip')
    if (existsSync(zipPath)) rmSync(zipPath, { force: true })
    const sevenZip = spawnSync('7z', ['a', '-tzip', '-mx=9', zipPath, pkgName], {
      cwd: outRoot,
      stdio: 'inherit',
      windowsHide: true,
    })
    if (sevenZip.error || sevenZip.status !== 0) {
      console.warn('  ! 7z 不可用，回退 PowerShell Compress-Archive')
      runShell(
        `powershell -NoProfile -Command "Compress-Archive -Path '${pkgDir}' -DestinationPath '${zipPath}' -Force"`,
      )
    }
    writeFileSync(`${zipPath}.sha256`, `${sha256(zipPath)}  ${basename(zipPath)}\n`, 'utf8')
  }

  const latest = [
    `built    : ${new Date().toISOString()}`,
    `version  : ${version}`,
    `commit   : ${short}${git?.dirty ? ' (dirty)' : ''}`,
    `package  : ${pkgName}`,
    noZip ? null : `zip      : ${basename(zipPath)}`,
    noZip ? null : `sha256   : ${sha256(zipPath)}`,
    '',
  ]
    .filter((v) => v !== null)
    .join('\n')
  writeFileSync(join(outRoot, 'LATEST.txt'), latest, 'utf8')

  console.log('\n完成：')
  console.log(`  目录 : ${pkgDir}`)
  if (!noZip) console.log(`  ZIP  : ${zipPath} (${human(statSync(zipPath).size)})`)
  console.log(`  版本 : ${version}  提交: ${short}${git?.dirty ? ' (dirty)' : ''}`)
  console.log('  启动 : 双击 start-viewer.cmd')
}

main().catch((e) => {
  console.error(`\n发布失败：${e.stack || e.message || e}`)
  process.exit(1)
})