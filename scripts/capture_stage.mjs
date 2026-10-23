/**
 * 抓取 viewer 画布（仅 canvas 区域）为 PNG，供 imgdiff 做像素对照。
 * 用法：node scripts/capture_stage.mjs --out shot.png [--url "..."] [--port 9224]
 */
import { spawn } from 'node:child_process'
import { writeFileSync, readFileSync, existsSync } from 'node:fs'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}

const CHROME = opt('chrome', 'C:/Program Files/Google/Chrome/Application/chrome.exe')
let PORT = 0 // 由 Chrome 自己分配，避免撞上本机其它服务
const OUT = opt('out', 'C:/Temp/stage.png')
const URL = opt('url', 'http://127.0.0.1:7879/?package=Basic&component=Button.xml')
const SELECTOR = opt('selector', 'canvas')
const READY = opt('ready', '')
const KEY = opt('key', '')
const TRACE = args.includes('--trace')
const CANVAS_DATA = args.includes('--canvas-data')
const EVAL = opt('eval', '')
const PROFILE = `C:/Temp/fgui-cdp-capture-${PORT}-${Date.now()}`

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

async function waitPort() {
  const file = `${PROFILE}/DevToolsActivePort`
  for (let i = 0; i < 100; i++) {
    if (existsSync(file)) {
      const first = readFileSync(file, 'utf8').split(String.fromCharCode(10))[0].trim()
      if (first) return Number(first)
    }
    await sleep(100)
  }
  throw new Error('chrome devtools port not advertised')
}

async function target() {
  for (let i = 0; i < 40; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${PORT}/json/list`, { signal: AbortSignal.timeout(1500) })
      const list = await res.json()
      const page = list.find((t) => t.type === 'page')
      if (page) return page.webSocketDebuggerUrl
    } catch {}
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
    '--no-sandbox',
    `--remote-debugging-port=0`,
    `--user-data-dir=${PROFILE}`,
    '--window-size=1400,900',
    'about:blank',
  ],
  { stdio: 'ignore' },
)

const chrome = launch()

try {
  PORT = await waitPort()
  const ws = new WebSocket(await target())
  await new Promise((res, rej) => {
    ws.addEventListener('open', res)
    ws.addEventListener('error', rej)
  })
  const cdp = new Cdp(ws)
  await cdp.send('Runtime.enable')
  await cdp.send('Page.enable')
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
  ws.close()
  process.exit(0)
} catch (e) {
  console.error(String(e))
  process.exit(1)
} finally {
  chrome.kill()
}
