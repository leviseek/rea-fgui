/**
 * 抓取 viewer 画布（仅 canvas 区域）为 PNG，供 imgdiff 做像素对照。
 * 用法：node scripts/capture_stage.mjs --out shot.png [--url "..."] [--fresh-profile]
 *
 * profile 复用（2026-10-25）：默认复用固定档 `C:/Temp/fgui-cdp-capture-profile`，
 * 每次只删档里的 `DevToolsActivePort`；起手按 `owner.json` 认领上一轮残留的浏览器，
 * 收尾按进程树杀 + 释放锁。`--fresh-profile` 走一次性临时档（用后即删），
 * `--reset-profile` 清空复用档，`--profile <dir>` 换档位，`--lock-wait <ms>` 调等锁上限（默认 60000）。
 * **不要再改成「每次新建档」**：一批 200 张图 = 200 × 14MB = 2.8GB 死档。
 */
import { spawn, spawnSync, execFileSync } from 'node:child_process'
import {
  writeFileSync,
  readFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  openSync,
  closeSync,
  writeSync,
} from 'node:fs'
import { dirname, join } from 'node:path'
import { tmpdir } from 'node:os'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}

const CHROME = opt('chrome', 'C:/Program Files/Google/Chrome/Application/chrome.exe')
let PORT = 0 // 由 Chrome 自己分配，避免撞上本机其它服务（调用方传的 --port 只是历史参数，这里不读）
const OUT = opt('out', 'C:/Temp/stage.png')
const URL = opt('url', 'http://127.0.0.1:7879/?package=Basic&component=Button.xml')
const SELECTOR = opt('selector', 'canvas')
const READY = opt('ready', '')
const KEY = opt('key', '')
const TRACE = args.includes('--trace')
const CANVAS_DATA = args.includes('--canvas-data')
const EVAL = opt('eval', '')
const FRESH = args.includes('--fresh-profile')
const RESET = args.includes('--reset-profile')
const LOCK_WAIT = Number(opt('lock-wait', 60000))
const PROFILE = FRESH
  ? mkdtempSync(join(tmpdir(), 'fgui-cdp-fresh-'))
  : opt('profile', process.env.FGUI_CDP_PROFILE ?? 'C:/Temp/fgui-cdp-capture-profile')
const LOCK = `${PROFILE}.lock` // 锁放档外：--reset-profile 清档时不会连锁一起删
const OWNER = join(PROFILE, 'owner.json')

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

const alive = (pid) => {
  try {
    process.kill(pid, 0)
    return true
  } catch {
    return false
  }
}

// 只认 chrome.exe，避免 pid 被复用时误杀
const isChrome = (pid) => {
  try {
    const out = execFileSync('tasklist', ['/FI', `PID eq ${pid}`, '/FO', 'CSV', '/NH'], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
      windowsHide: true,
    })
    return /^"chrome\.exe"/i.test(out.trim())
  } catch {
    return false
  }
}

function killTree(pid) {
  if (!pid) return
  if (process.platform === 'win32') {
    // chrome.kill() 只打直接子进程，Windows 上会留整棵浏览器进程树
    spawnSync('taskkill', ['/T', '/F', '/PID', String(pid)], { stdio: 'ignore', windowsHide: true })
  } else {
    try {
      process.kill(-pid, 'SIGKILL')
    } catch {
      try {
        process.kill(pid, 'SIGKILL')
      } catch {}
    }
  }
}

function tryLock() {
  mkdirSync(dirname(LOCK), { recursive: true })
  try {
    const fd = openSync(LOCK, 'wx')
    writeSync(fd, String(process.pid))
    closeSync(fd)
    return true
  } catch (e) {
    if (e.code !== 'EEXIST') throw e
    const holder = Number((readFileSync(LOCK, 'utf8') || '0').trim())
    if (!holder || !alive(holder)) {
      rmSync(LOCK, { force: true })
      return tryLock()
    }
    return false
  }
}

async function acquireLock() {
  const deadline = Date.now() + LOCK_WAIT
  while (Date.now() < deadline) {
    if (tryLock()) return
    await sleep(200)
  }
  throw new Error(`复用档被另一个 capture 占着：${PROFILE}（等 ${LOCK_WAIT}ms 超时）`)
}

// 上一轮若被强杀（Ctrl+C / spawnSync 超时），Chrome 会活下来占着这个档：
// 不先认领它，下一次启动会被 Chrome 单实例语义接管、拿不到新调试口。
async function reclaimOrphan() {
  try {
    const { pid } = JSON.parse(readFileSync(OWNER, 'utf8'))
    if (pid && alive(pid) && isChrome(pid)) {
      killTree(pid)
      for (let i = 0; i < 30 && alive(pid); i++) await sleep(100)
    }
  } catch {}
  rmSync(OWNER, { force: true })
  rmSync(join(PROFILE, 'DevToolsActivePort'), { force: true })
}

let spawned = null
let spawnedExited = false
let browserWs = ''

async function waitPort() {
  const file = join(PROFILE, 'DevToolsActivePort')
  for (let i = 0; i < 100; i++) {
    if (existsSync(file)) {
      const first = readFileSync(file, 'utf8').split(String.fromCharCode(10))[0].trim()
      if (first) return Number(first)
    }
    if (spawnedExited) {
      throw new Error(`chrome 提前退出：${PROFILE} 可能被别的实例占着（先 --reset-profile 或杀掉残留）`)
    }
    await sleep(100)
  }
  throw new Error('chrome devtools port not advertised')
}

// 09-13 的坑：端口文件可能是上一轮留下的，连上去的是别人的浏览器 —— 图不对还报假红。
async function verifyPort() {
  for (let i = 0; i < 20; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${PORT}/json/version`, { signal: AbortSignal.timeout(1500) })
      const info = await res.json()
      const m = String(info.webSocketDebuggerUrl || '').match(/:(\d+)\/devtools\/browser\//)
      if (m && Number(m[1]) === PORT) {
        browserWs = info.webSocketDebuggerUrl
        return
      }
      throw new Error(`调试口 ${PORT} 不是本次起的 Chrome（疑似连到残留实例）`)
    } catch (e) {
      if (String(e.message).includes('残留实例')) throw e
      await sleep(100)
    }
  }
  throw new Error(`调试口 ${PORT} 无响应`)
}

async function target() {
  for (let i = 0; i < 40; i++) {
    let list = null
    try {
      const res = await fetch(`http://127.0.0.1:${PORT}/json/list`, { signal: AbortSignal.timeout(1500) })
      list = await res.json()
    } catch {}
    if (list) {
      // 只认刚启动的 about:blank（新档第一张页），别的页都是残留实例
      const page = list.find((t) => t.type === 'page' && t.url === 'about:blank')
      if (page) return page.webSocketDebuggerUrl
      const other = list.find((t) => t.type === 'page')
      if (other) throw new Error(`目标页不是 about:blank（${other.url}）——疑似连到了残留实例`)
    }
    await sleep(250)
  }
  throw new Error('chrome target not ready')
}

class Cdp {
  constructor(ws) {
    this.ws = ws
    this.id = 0
    this.pending = new Map()
    ws.addEventListener('message', (ev) => {
      const msg = JSON.parse(ev.data)
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id)
        this.pending.delete(msg.id)
        msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result)
      }
    })
  }
  send(method, params = {}) {
    const id = ++this.id
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject })
      this.ws.send(JSON.stringify({ id, method, params }))
    })
  }
  async evaluate(expression) {
    const r = await this.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.text)
    return r.result.value
  }
}

const launch = () => spawn(
  CHROME,
  [
    '--headless=new',
    '--disable-gpu',
    '--disable-extensions', // 机器上被强行装了「迅雷Chrome支持」扩展，会往每个页面注入 css/js
    '--no-sandbox',
    `--remote-debugging-port=0`,
    `--user-data-dir=${PROFILE}`,
    '--window-size=1400,900',
    'about:blank',
  ],
  { stdio: 'ignore' },
)

let ws = null
let exitCode = 0
let lockHeld = false
let ownerWritten = false

// 优雅关浏览器：硬杀（taskkill /F）会让 Chrome 来不及写回 Preferences，
// 外部强制安装的扩展就会被反复重装（每个 profile 里 648KB × 每次启动）。
async function shutdown() {
  if (!spawned) return
  try {
    if (browserWs) {
      const bws = new WebSocket(browserWs)
      await new Promise((res, rej) => {
        bws.addEventListener('open', res)
        bws.addEventListener('error', rej)
      })
      bws.send(JSON.stringify({ id: 1, method: 'Browser.close' }))
      await sleep(100)
    }
  } catch {}
  for (let i = 0; i < 50 && alive(spawned.pid); i++) await sleep(100)
  killTree(spawned.pid)
}

try {
  if (!FRESH) {
    mkdirSync(PROFILE, { recursive: true })
    await acquireLock()
    lockHeld = true
    if (RESET) {
      rmSync(PROFILE, { recursive: true, force: true })
      mkdirSync(PROFILE, { recursive: true })
    }
    await reclaimOrphan()
  }
  spawned = launch()
  spawned.on('exit', () => {
    spawnedExited = true
  })
  if (!FRESH) {
    writeFileSync(OWNER, JSON.stringify({ pid: spawned.pid, at: Date.now() }))
    ownerWritten = true
  }

  PORT = await waitPort()
  await verifyPort()
  ws = new WebSocket(await target())
  await new Promise((res, rej) => {
    ws.addEventListener('open', res)
    ws.addEventListener('error', rej)
  })
  const cdp = new Cdp(ws)
  await cdp.send('Runtime.enable')
  await cdp.send('Page.enable')
  // 复用档必须自己断掉上一轮的状态：HTTP 缓存会喂旧资源，localStorage 会带旧 project
  await cdp.send('Network.enable')
  await cdp.send('Network.setCacheDisabled', { cacheDisabled: true })
  try {
    await cdp.send('Storage.clearDataForOrigin', {
      origin: new globalThis.URL(URL).origin, // 模块里的 URL 常量遮蔽了全局 URL 构造器
      storageTypes: 'local_storage,cookies,indexeddb,cache_storage',
    })
  } catch (e) {
    console.error('clear storage failed: ' + e.message)
  }
  // 透明背景：否则 Chrome 截图会把页面底色合成进来
  await cdp.send('Emulation.setDefaultBackgroundColorOverride', {
    color: { r: 0, g: 0, b: 0, a: 0 },
  })
  await cdp.send('Page.navigate', { url: URL })
  await sleep(600)
  await sleep(800)
  // 等画布出现且有尺寸（页面可能还在导航，重试几次）
  const rectExpr = `(async () => {
    const sleep = (ms) => new Promise(r => setTimeout(r, ms));
    const ready = ${JSON.stringify(READY)};
    for (let i = 0; i < 80; i++) {
      if (ready && !eval(ready)) { await sleep(100); continue; }
      const c = document.querySelector(${JSON.stringify(SELECTOR)});
      if (c) {
        const styleW = c.tagName === 'CANVAS' ? parseInt(c.style.width || '0') : c.clientWidth;
        const keyOk = !${JSON.stringify(KEY)} || c.dataset.key === ${JSON.stringify(KEY)};
        if (c.tagName !== 'CANVAS' || (c.width > 0 && styleW > 0 && c.dataset.rendered && keyOk)) {
          const r = c.getBoundingClientRect();
          return { x: r.x, y: r.y, width: r.width, height: r.height, px: c.width || r.width, py: c.height || r.height };
        }
      }
      await sleep(100);
    }
    return null;
  })()`
  let rect = null
  for (let attempt = 0; attempt < 4 && !rect; attempt++) {
    try {
      rect = await cdp.evaluate(rectExpr)
    } catch (e) {
      if (attempt === 3) throw e
      await sleep(600)
    }
  }
  if (!rect) throw new Error('canvas not found')
  if (EVAL) {
    console.log('EVAL ' + JSON.stringify(await cdp.evaluate(EVAL)))
  }
  if (CANVAS_DATA) {
    // 直接取 canvas 像素，避免宽画布被 viewer 侧栏/浮层盖住
    const dataUrl = await cdp.evaluate('document.querySelector("canvas").toDataURL("image/png")')
    writeFileSync(OUT, Buffer.from(dataUrl.split(',')[1], 'base64'))
  } else {
    const shot = await cdp.send('Page.captureScreenshot', {
      format: 'png',
      clip: { x: rect.x, y: rect.y, width: rect.width, height: rect.height, scale: 1 },
      captureBeyondViewport: false,
    })
    writeFileSync(OUT, Buffer.from(shot.data, 'base64'))
  }
  if (TRACE) {
    const t = await cdp.evaluate('JSON.stringify(window.__trace || [])')
    console.log(t)
  }
  console.log(JSON.stringify({ out: OUT, url: URL, css: [rect.width, rect.height], device: [rect.px, rect.py] }))
} catch (e) {
  console.error(String(e))
  exitCode = 1
} finally {
  // 先收尾再 exit：process.exit() 不会执行 finally（旧版 chrome.kill() 因此从没跑过）
  try {
    ws?.close()
  } catch {}
  await shutdown()
  if (FRESH) {
    rmSync(PROFILE, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
  } else {
    // 只有自己持有的锁/写的 owner 才清：等锁超时要原样留给另一个 capture
    if (ownerWritten) rmSync(OWNER, { force: true })
    if (lockHeld) rmSync(LOCK, { force: true })
  }
}

process.exit(exitCode)
