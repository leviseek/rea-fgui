#!/usr/bin/env node
/**
 * 一条命令启动 rea 编辑器（本地 HTTP + 浏览器），专治“点了没反应 / 无法启动”：
 *
 *   node scripts/start-editor.mjs                     # 默认 7878，自动打开浏览器
 *   node scripts/start-editor.mjs --project D:/proj   # 绑定工程（API 只允许该工程）
 *   node scripts/start-editor.mjs --port 8000         # 换端口
 *   node scripts/start-editor.mjs --keep              # 不关已有实例
 *   node scripts/start-editor.mjs --no-build          # 不重新编译，用现有产物
 *
 * 做的事（每一步都会打印结果）：
 *   1. 看端口上是不是已经有一个 rea/fgui-http —— 是的话先让它优雅退出，
 *      否则它会把 exe 占住，`cargo build` 会因为“文件被占用”而失败（这就是最常见的启动失败）。
 *   2. 缺可执行文件、或源码比程序新时，跑一次 `cargo build --release --bin fgui-http`。
 *   3. 启动 exe（`--open` 让程序自己打开**实际**端口，端口被别的程序占了会自动换一个）。
 *   4. 轮询 /api/health，确认真的起来了，再把手里的终端还给你。
 *
 * 只依赖 Node 内置模块。
 */
import { spawn, spawnSync } from 'node:child_process'
import { existsSync, readdirSync, statSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')

function arg(name, fallback = null) {
  const i = process.argv.indexOf(`--${name}`)
  return i >= 0 ? process.argv[i + 1] : fallback
}
const flag = (name) => process.argv.includes(`--${name}`)

const rawPort = arg('port', process.env.REA_PORT || '7878')
const portNum = Number(rawPort)
const basePort = Number.isInteger(portNum) && portNum > 0 && portNum < 65536 ? portNum : 7878
const rawProject = arg('project')
const project = rawProject && !String(rawProject).startsWith('--') ? String(rawProject) : null
const keepExisting = flag('keep')
const forceRestart = flag('force')
const noBuild = flag('no-build')
const exe = join(ROOT, 'target', 'release', process.platform === 'win32' ? 'fgui-http.exe' : 'fgui-http')
const dist = join(ROOT, 'apps', 'viewer', 'dist', 'index.html')

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

async function health(port, timeoutMs = 700) {
  try {
    const ctl = AbortSignal.timeout(timeoutMs)
    const res = await fetch(`http://127.0.0.1:${port}/api/health`, { signal: ctl })
    if (!res.ok) return null
    const data = await res.json()
    return data?.service === 'fgui-http' ? data : null
  } catch {
    return null
  }
}

async function findLive(minPort, span = 25) {
  for (let p = minPort; p < minPort + span; p += 1) {
    if (await health(p)) return p
  }
  return null
}

async function askStop(port) {
  try {
    const res = await fetch(`http://127.0.0.1:${port}/api/shutdown`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: '{}',
      signal: AbortSignal.timeout(2000),
    })
    if (res.ok) return true
    console.log(`  那个实例是旧版本，还没有 /api/shutdown（HTTP ${res.status}）`)
    return false
  } catch (e) {
    // 旧版本（还没有 /api/shutdown 的）会 404：这时只能提示用户手动关窗口。
    console.log(`  旧实例不支持自动退出：${e.message}`)
    return false
  }
}

function newestSourceMtime() {
  let newest = 0
  const walk = (dir, depth = 0) => {
    if (depth > 6 || !existsSync(dir)) return
    for (const name of readdirSync(dir)) {
      if (name === 'target' || name === 'node_modules' || name === 'dist' || name.startsWith('.')) {
        continue
      }
      const p = join(dir, name)
      let st
      try {
        st = statSync(p)
      } catch {
        continue
      }
      if (st.isDirectory()) walk(p, depth + 1)
      else if (/\.(rs|toml)$/.test(name)) newest = Math.max(newest, st.mtimeMs)
    }
  }
  walk(join(ROOT, 'crates'))
  walk(join(ROOT, 'apps'))
  newest = Math.max(newest, statSync(join(ROOT, 'Cargo.toml')).mtimeMs)
  return newest
}

function needsBuild() {
  if (noBuild) return false
  if (!existsSync(exe)) return true
  const built = statSync(exe).mtimeMs
  if (newestSourceMtime() > built + 1000) return true
  // 前端产物是否比源码新（旧 dist 会让界面停在上一版）
  const distMtime = existsSync(dist) ? statSync(dist).mtimeMs : 0
  let viewerNewest = 0
  const walk = (dir) => {
    if (!existsSync(dir)) return
    for (const name of readdirSync(dir)) {
      const p = join(dir, name)
      let st
      try {
        st = statSync(p)
      } catch {
        continue
      }
      if (st.isDirectory()) {
        if (name !== 'node_modules' && name !== 'dist') walk(p)
      } else if (/\.(vue|ts|css|html)$/.test(name)) {
        viewerNewest = Math.max(viewerNewest, st.mtimeMs)
      }
    }
  }
  walk(join(ROOT, 'apps', 'viewer', 'src'))
  return viewerNewest > distMtime + 1000
}

function run(cmd, args, opts = {}) {
  const r = spawnSync(cmd, args, { cwd: ROOT, stdio: 'inherit', shell: false, ...opts })
  return r.status === 0
}

/**
 * 旧版本没有 /api/shutdown 时的兜底：按镜像名结束 fgui-http 进程。
 * 这会结束**所有** fgui-http 实例（它们都是本产品的本地服务），所以只在 --force 时做。
 */
function forceKill() {
  const cmd = process.platform === 'win32' ? 'taskkill' : 'pkill'
  const args =
    process.platform === 'win32' ? ['/IM', 'fgui-http.exe', '/F'] : ['-f', 'fgui-http']
  const r = spawnSync(cmd, args, { stdio: 'inherit' })
  return r.status === 0
}

const main = async () => {
  console.log(`rea 编辑器启动检查（工程根：${ROOT}）`)

  // 1) 先处理“已经有一个实例占着端口和 exe”的情况
  let live = await findLive(basePort)
  if (live && !keepExisting) {
    console.log(`  端口 ${live} 上已经有一个 rea 实例：请求它退出，给新版本腾位置…`)
    const ok = await askStop(live)
    if (ok) {
      for (let i = 0; i < 40; i += 1) {
        if (!(await health(live, 300))) break
        await sleep(250)
      }
    } else if (forceRestart) {
      console.log('  旧实例不支持优雅退出，按 --force 结束 fgui-http 进程…')
      forceKill()
      for (let i = 0; i < 40; i += 1) {
        if (!(await health(live, 300))) break
        await sleep(250)
      }
    }
    live = (await health(live, 400)) ? live : null
    if (live) {
      console.log(
        `  旧实例仍在运行（${live}），它会把 fgui-http.exe 占住导致编译失败。\n` +
          `  关掉那个命令行窗口后重试，或加 --force 让我结束它；\n` +
          `  想直接用现有这份就打开 http://127.0.0.1:${live}/`,
      )
      process.exit(2)
    }
  } else if (live && keepExisting) {
    console.log(`  已有实例在 http://127.0.0.1:${live}/（--keep，不会重启它）`)
    process.exit(0)
  }

  // 2) 前端产物 + Rust 可执行文件
  if (!existsSync(dist)) {
    console.log('  前端产物缺失：先构建 apps/viewer（npm install && npm run build）…')
    if (!run(process.platform === 'win32' ? 'npm.cmd' : 'npm', ['run', 'build'], {
      cwd: join(ROOT, 'apps', 'viewer'),
    })) {
      console.error('  前端构建失败：见上面的输出。')
      process.exit(1)
    }
  }
  if (needsBuild()) {
    console.log('  编译后端（cargo build --release --bin rea --bin fgui-http）…')
    const cargo = process.platform === 'win32' ? 'cargo.exe' : 'cargo'
    if (!run(cargo, ['build', '--release', '--bin', 'rea', '--bin', 'fgui-http'])) {
      console.error(
        '  编译失败。如果错误是“拒绝访问 / Access is denied 且路径指向 fgui-http.exe”，' +
          '说明还有一个旧的 fgui-http 进程占着它：关掉那个窗口，或结束该进程后重试。',
      )
      process.exit(1)
    }
  } else if (!existsSync(exe)) {
    console.error(`  缺少可执行文件：${exe}\n  先跑一次 cargo build --release --bin fgui-http`)
    process.exit(1)
  }

  // 3) 启动（端口被占时程序自己会换，--open 会打开真实地址）
  const args = ['--port', String(basePort), '--static', join(ROOT, 'apps', 'viewer', 'dist'), '--open']
  if (project) args.push('--project', resolve(project))
  console.log(`  启动：${exe} ${args.join(' ')}`)
  const child = spawn(exe, args, { cwd: ROOT, detached: true, stdio: ['ignore', 'inherit', 'inherit'] })
  child.unref()

  // 4) 等它真的应答
  for (let i = 0; i < 80; i += 1) {
    const port = await findLive(basePort)
    if (port) {
      console.log(`  就绪：http://127.0.0.1:${port}/`)
      console.log(
        `  服务在后台运行，关掉这个终端不会停。停止办法：任务管理器结束 fgui-http.exe，` +
          `或 \`curl -X POST http://127.0.0.1:${port}/api/shutdown\``,
      )
      process.exit(0)
    }
    await sleep(250)
  }
  console.error('  20 秒内没能连上服务。看上面 fgui-http 自己的输出（端口/工程路径）。')
  process.exit(1)
}

main().catch((e) => {
  console.error(`启动失败：${e?.stack || e}`)
  process.exit(1)
})
