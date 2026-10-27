/**
 * 无头 Chrome + CDP 的共用底座：profile 复用 / 锁 / owner 认领 / 端口归属校验 / 进程树收尾。
 *
 * 纪律全文（为什么不能「每次新建档」、四件套各挡什么）：
 * baize-memory `memory/knowledge/cdp-profile-reuse.md`。
 * 使用者：capture_stage.mjs（单发抓图）· capture_batch.mjs（一浏览器多页并发抓图）。
 */
import { spawn, spawnSync, execFileSync } from 'node:child_process'
import {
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

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

export const alive = (pid) => {
  try {
    process.kill(pid, 0)
    return true
  } catch {
    return false
  }
}

// 只认 chrome.exe，避免 pid 被复用时误杀
export const isChrome = (pid) => {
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

export function killTree(pid) {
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

export class Cdp {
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
  close() {
    try {
      this.ws.close()
    } catch {}
  }
}

async function connect(wsUrl) {
  const ws = new WebSocket(wsUrl)
  await new Promise((res, rej) => {
    ws.addEventListener('open', res)
    ws.addEventListener('error', rej)
  })
  return new Cdp(ws)
}

export class Page {
  constructor(cdp, targetId, release) {
    this.cdp = cdp
    this.targetId = targetId
    this.release = release
    this.closed = false
  }
  async init() {
    await this.cdp.send('Runtime.enable')
    await this.cdp.send('Page.enable')
    // 复用档必须自己断掉上一轮的状态：HTTP 缓存会喂旧资源
    await this.cdp.send('Network.enable')
    await this.cdp.send('Network.setCacheDisabled', { cacheDisabled: true })
    // 透明背景：否则截图会把页面底色合成进来
    await this.cdp.send('Emulation.setDefaultBackgroundColorOverride', { color: { r: 0, g: 0, b: 0, a: 0 } })
    return this
  }
  navigate(url) {
    return this.cdp.send('Page.navigate', { url })
  }
  eval(expression) {
    return this.cdp.evaluate(expression)
  }
  // 同一 origin 的存储只清一次（多页并发时由调用方在开页前做）
  async clearOrigin(origin) {
    try {
      await this.cdp.send('Storage.clearDataForOrigin', {
        origin,
        storageTypes: 'local_storage,cookies,indexeddb,cache_storage',
      })
    } catch (e) {
      console.error('clear storage failed: ' + e.message)
    }
  }
  /**
   * 等画布就绪并取 bbox。里面的 80×100ms 是「导航还在进行」的容忍窗，外面 4 次重试是
   * 评估本身偶发失败（页面刚换 document）的兜底——与 capture_stage 历史实现逐字一致。
   */
  async waitCanvas({ selector = 'canvas', ready = '', key = '' } = {}) {
    const expr = `(async () => {
    const sleep = (ms) => new Promise(r => setTimeout(r, ms));
    const ready = ${JSON.stringify(ready)};
    for (let i = 0; i < 80; i++) {
      if (ready && !eval(ready)) { await sleep(100); continue; }
      const c = document.querySelector(${JSON.stringify(selector)});
      if (c) {
        const styleW = c.tagName === 'CANVAS' ? parseInt(c.style.width || '0') : c.clientWidth;
        const keyOk = !${JSON.stringify(key)} || (c.dataset.key || '').toLowerCase() === ${JSON.stringify(key)}.toLowerCase();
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
        rect = await this.eval(expr)
      } catch (e) {
        if (attempt === 3) throw e
        await sleep(600)
      }
    }
    if (!rect) throw new Error('canvas not found')
    return rect
  }
  /** canvas 自身像素（避免宽画布被 viewer 侧栏/浮层盖住） */
  async canvasPng(selector = 'canvas') {
    const dataUrl = await this.eval(`document.querySelector(${JSON.stringify(selector)}).toDataURL("image/png")`)
    return Buffer.from(dataUrl.split(',')[1], 'base64')
  }
  async screenshotClip(rect) {
    const shot = await this.cdp.send('Page.captureScreenshot', {
      format: 'png',
      clip: { x: rect.x, y: rect.y, width: rect.width, height: rect.height, scale: 1 },
      captureBeyondViewport: false,
    })
    return Buffer.from(shot.data, 'base64')
  }
  async close() {
    if (this.closed) return
    this.closed = true
    this.cdp.close()
    try {
      await this.release?.(this.targetId)
    } catch {}
  }
}

/**
 * 起一个浏览器；profile 默认复用固定档（见 knowledge 卡）。
 * `fresh: true` 走一次性临时档，close() 时删除。
 */
export class Browser {
  static async launch({
    chrome = 'C:/Program Files/Google/Chrome/Application/chrome.exe',
    profile = process.env.FGUI_CDP_PROFILE ?? 'C:/Temp/fgui-cdp-capture-profile',
    fresh = false,
    reset = false,
    lockWait = 60000,
    windowSize = '1400,900',
  } = {}) {
    const b = new Browser()
    b.profile = fresh ? mkdtempSync(join(tmpdir(), 'fgui-cdp-fresh-')) : profile
    b.lock = `${b.profile}.lock` // 锁放档外：--reset-profile 清档时不会连锁一起删
    b.owner = join(b.profile, 'owner.json')
    b.fresh = fresh

    if (!fresh) {
      mkdirSync(b.profile, { recursive: true })
      await b.#acquireLock(lockWait)
      b.lockHeld = true
      if (reset) {
        rmSync(b.profile, { recursive: true, force: true })
        mkdirSync(b.profile, { recursive: true })
      }
      await b.#reclaimOrphan()
    }

    b.child = spawn(
      chrome,
      [
        '--headless=new',
        '--disable-gpu',
        '--disable-extensions', // 机器上被强装了「迅雷Chrome支持」扩展，会往每个页面注入 css/js
        '--no-sandbox',
        '--remote-debugging-port=0',
        `--user-data-dir=${b.profile}`,
        `--window-size=${windowSize}`,
        'about:blank',
      ],
      { stdio: 'ignore' },
    )
    b.child.on('exit', () => {
      b.exited = true
    })
    if (!fresh) {
      writeFileSyncExclusive(b.owner, JSON.stringify({ pid: b.child.pid, at: Date.now() }))
      b.ownerWritten = true
    }

    b.port = await b.#waitPort()
    b.browserWs = await b.#verifyPort()
    b.browser = await connect(b.browserWs)
    b.initial = await b.#waitAboutBlank()
    return b
  }

  async #acquireLock(lockWait) {
    const deadline = Date.now() + lockWait
    while (Date.now() < deadline) {
      if (this.#tryLock()) return
      await sleep(200)
    }
    throw new Error(`复用档被另一个 capture 占着：${this.profile}（等 ${lockWait}ms 超时）`)
  }

  #tryLock() {
    mkdirSync(dirname(this.lock), { recursive: true })
    try {
      const fd = openSync(this.lock, 'wx')
      writeSync(fd, String(process.pid))
      closeSync(fd)
      return true
    } catch (e) {
      if (e.code !== 'EEXIST') throw e
      const holder = Number((readFileSync(this.lock, 'utf8') || '0').trim())
      if (!holder || !alive(holder)) {
        rmSync(this.lock, { force: true })
        return this.#tryLock()
      }
      return false
    }
  }

  // 上一轮若被强杀（Ctrl+C / spawnSync 超时），Chrome 会活下来占着这个档：
  // 不先认领它，下一次启动会被 Chrome 单实例语义接管、拿不到新调试口。
  async #reclaimOrphan() {
    try {
      const { pid } = JSON.parse(readFileSync(this.owner, 'utf8'))
      if (pid && alive(pid) && isChrome(pid)) {
        killTree(pid)
        for (let i = 0; i < 30 && alive(pid); i++) await sleep(100)
      }
    } catch {}
    rmSync(this.owner, { force: true })
    rmSync(join(this.profile, 'DevToolsActivePort'), { force: true })
  }

  async #waitPort() {
    const file = join(this.profile, 'DevToolsActivePort')
    for (let i = 0; i < 100; i++) {
      if (existsSync(file)) {
        const first = readFileSync(file, 'utf8').split(String.fromCharCode(10))[0].trim()
        if (first) return Number(first)
      }
      if (this.exited) {
        throw new Error(`chrome 提前退出：${this.profile} 可能被别的实例占着（先 --reset-profile 或杀掉残留）`)
      }
      await sleep(100)
    }
    throw new Error('chrome devtools port not advertised')
  }

  // 09-13 的坑：端口文件可能是上一轮留下的，连上去的是别人的浏览器 —— 图不对还报假红。
  async #verifyPort() {
    for (let i = 0; i < 20; i++) {
      try {
        const res = await fetch(`http://127.0.0.1:${this.port}/json/version`, { signal: AbortSignal.timeout(1500) })
        const info = await res.json()
        const m = String(info.webSocketDebuggerUrl || '').match(/:(\d+)\/devtools\/browser\//)
        if (m && Number(m[1]) === this.port) return info.webSocketDebuggerUrl
        throw new Error(`调试口 ${this.port} 不是本次起的 Chrome（疑似连到残留实例）`)
      } catch (e) {
        if (String(e.message).includes('残留实例')) throw e
        await sleep(100)
      }
    }
    throw new Error(`调试口 ${this.port} 无响应`)
  }

  // 只认刚启动的 about:blank（新档第一张页），别的页都是残留实例
  async #waitAboutBlank() {
    for (let i = 0; i < 40; i++) {
      let list = null
      try {
        const res = await fetch(`http://127.0.0.1:${this.port}/json/list`, { signal: AbortSignal.timeout(1500) })
        list = await res.json()
      } catch {}
      if (list) {
        const page = list.find((t) => t.type === 'page' && t.url === 'about:blank')
        if (page) return page
        const other = list.find((t) => t.type === 'page')
        if (other) throw new Error(`目标页不是 about:blank（${other.url}）——疑似连到了残留实例`)
      }
      await sleep(250)
    }
    throw new Error('chrome target not ready')
  }

  /** 附着到启动时那张 about:blank（单发抓图的路径） */
  async firstPage() {
    const cdp = await connect(this.initial.webSocketDebuggerUrl)
    return new Page(cdp, this.initial.id, null).init()
  }

  /** 新开一张页（批处理路径）；用完必须 close()，否则 200 个 tab 会把内存吃光 */
  async newPage() {
    const { targetId } = await this.browser.send('Target.createTarget', { url: 'about:blank' })
    let info = null
    for (let i = 0; i < 40 && !info; i++) {
      const list = await (await fetch(`http://127.0.0.1:${this.port}/json/list`, { signal: AbortSignal.timeout(1500) })).json()
      info = list.find((t) => t.id === targetId)
      if (!info) await sleep(50)
    }
    if (!info) throw new Error('target not listed: ' + targetId)
    const cdp = await connect(info.webSocketDebuggerUrl)
    return new Page(cdp, targetId, (id) => this.browser.send('Target.closeTarget', { targetId: id })).init()
  }

  async close() {
    // 优雅关浏览器：硬杀（taskkill /F）会让 Chrome 来不及写回 Preferences，
    // 外部强制安装的扩展就会被反复重装（每个 profile 里 648KB × 每次启动）。
    try {
      this.browser?.close()
    } catch {}
    try {
      if (this.browserWs) {
        const bws = new WebSocket(this.browserWs)
        await new Promise((res, rej) => {
          bws.addEventListener('open', res)
          bws.addEventListener('error', rej)
        })
        bws.send(JSON.stringify({ id: 1, method: 'Browser.close' }))
        await sleep(100)
      }
    } catch {}
    if (this.child) {
      for (let i = 0; i < 50 && alive(this.child.pid); i++) await sleep(100)
      killTree(this.child.pid)
    }
    if (this.fresh) {
      rmSync(this.profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
    } else {
      // 只有自己持有的锁 / 写的 owner 才清：等锁超时要原样留给另一个 capture
      if (this.ownerWritten) rmSync(this.owner, { force: true })
      if (this.lockHeld) rmSync(this.lock, { force: true })
    }
  }
}

function writeFileSyncExclusive(path, content) {
  const fd = openSync(path, 'w')
  try {
    writeSync(fd, content)
  } finally {
    closeSync(fd)
  }
}
