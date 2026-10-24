/**
 * 批量抓图：**一个浏览器 + N 个 tab 并发**（对比：capture_stage 是一次一浏览器）。
 *
 * 为什么不是「N 个进程各起一个 Chrome」：10 路实测 —— 10 浏览器 = 90 进程 / 2.1GB / 2.8s，
 * 1 浏览器 10 tab = 18 进程 / 338MB / 1.8s（同参数、同页面）。差在每份浏览器的启动、
 * profile、cache 都要各来一遍。底座与捕获逻辑见 `scripts/lib/cdp.mjs`（与 capture_stage 共用）。
 *
 * 实测（218 个组件、10/20/30 并发、28 核）：串行 1924ms/张（≈7 分钟）→ 本脚本 c=10 30s、
 * c=20 24s；内存 621MB(c=10) / 2.1GB(c=20) / 2.7GB(c=30)。
 * ‼️ **保真度**：c=10 与串行基线 **218/218 逐字节相同**；c≥20 时固定有 5 张差 8–22 像素
 * （两次运行结果相互一致，不是抖动）⇒ **要拿它生成像素基线就锁 c=10**，靠加并发换速度会换掉保真。
 *
 * 用法：
 *   node scripts/capture_batch.mjs --components keys.txt --out refs/xxx/ours \
 *     [--base http://127.0.0.1:7879] [--project C:/Temp/fgui-baseline2] \
 *     [--concurrency 10] [--sleep 1400] [--timeout 120000] [--report results.json] \
 *     [--eval "expr"] [--screenshot] [--selector canvas] [--profile <dir>] [--fresh-profile]
 *
 * keys.txt：每行 `Pkg/Component.xml`（`#` 开头忽略）。
 * 输出文件名与 pick_components 同口径：`<Pkg>__<Component>.png`。
 * 退出码：全部成功 0，有任何一张失败 1。
 *
 * ⚠️ 多 tab 共享同一 origin 的存储：调用方必须让每条 URL 自带 `project`，
 * 不要依赖 viewer 的 localStorage 兜底（那条兜底在并发下会串工程）。
 */
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { Browser, sleep } from './lib/cdp.mjs'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}

const CHROME = opt('chrome', 'C:/Program Files/Google/Chrome/Application/chrome.exe')
const LIST = opt('components', '')
const OUT = opt('out', 'C:/Temp/capture-batch')
const BASE = opt('base', 'http://127.0.0.1:7879')
const PROJECT = opt('project', '')
const CONCURRENCY = Math.max(1, Number(opt('concurrency', 10)))
const SLEEP = Number(opt('sleep', 0)) // 默认 0：靠 canvas.dataset.rendered + key 等就绪（218/218 与串行基线逐字节相同）；要复刻 capture_stage 的 600+800 盲等传 --sleep 1400
const TIMEOUT = Number(opt('timeout', 120000))
const REPORT = opt('report', '')
const EVAL = opt('eval', '')
const SELECTOR = opt('selector', 'canvas')
const SCREENSHOT = args.includes('--screenshot')
const FRESH = args.includes('--fresh-profile')
const RESET = args.includes('--reset-profile')
const LOCK_WAIT = Number(opt('lock-wait', 60000))
const PROFILE = opt('profile', process.env.FGUI_CDP_PROFILE ?? 'C:/Temp/fgui-cdp-capture-profile')

if (!LIST) {
  console.error('缺 --components <keys.txt>')
  process.exit(2)
}

const keys = readFileSync(LIST, 'utf8')
  .split(/\r?\n/)
  .map((s) => s.trim())
  .filter((s) => s && !s.startsWith('#'))

const slug = (key) => {
  const i = key.lastIndexOf('/')
  return `${key.slice(0, i)}__${key.slice(i + 1).replace(/\.xml$/i, '')}`
}

const urlFor = (key) => {
  const i = key.lastIndexOf('/')
  const u = new globalThis.URL(`${BASE}/`)
  u.searchParams.set('package', key.slice(0, i))
  u.searchParams.set('component', key.slice(i + 1))
  u.searchParams.set('flat', '1')
  u.searchParams.set('scale', '1')
  u.searchParams.set('bg', '202020')
  if (PROJECT) u.searchParams.set('project', PROJECT)
  return u.toString()
}

let browser = null
let failed = 0
const report = []
const t0 = Date.now()

async function captureOne(key) {
  const started = Date.now()
  const out = join(OUT, `${slug(key)}.png`)
  let page = null
  let timer = null
  const timeout = new Promise((_, rej) => {
    timer = setTimeout(() => rej(new Error(`timeout ${TIMEOUT}ms`)), TIMEOUT)
  })
  try {
    page = await browser.newPage()
    const work = (async () => {
      await page.navigate(urlFor(key))
      if (SLEEP) await sleep(SLEEP)
      const rect = await page.waitCanvas({ selector: SELECTOR, key })
      const evaled = EVAL ? await page.eval(EVAL) : undefined
      const png = SCREENSHOT ? await page.screenshotClip(rect) : await page.canvasPng('canvas')
      mkdirSync(dirname(out), { recursive: true })
      writeFileSync(out, png)
      return { rect, evaled }
    })()
    const { rect, evaled } = await Promise.race([work, timeout])
    const rec = { key, out, ok: true, ms: Date.now() - started, css: [rect.width, rect.height], device: [rect.px, rect.py] }
    if (EVAL) rec.eval = evaled
    report.push(rec)
    console.log(JSON.stringify(rec))
  } catch (e) {
    failed++
    const rec = { key, out, ok: false, ms: Date.now() - started, error: String(e.message || e) }
    report.push(rec)
    console.log(JSON.stringify(rec))
  } finally {
    clearTimeout(timer)
    // 每张抓完立刻关页：200 张全开着会把内存吃光
    await page?.close()
  }
}

try {
  browser = await Browser.launch({ chrome: CHROME, profile: PROFILE, fresh: FRESH, reset: RESET, lockWait: LOCK_WAIT })
  // 站点存储只需要在开页前清一次（多页共享同一 origin）
  const origin = new globalThis.URL(BASE).origin
  const probe = await browser.firstPage()
  await probe.clearOrigin(origin)
  await probe.close()

  let next = 0
  const workers = Array.from({ length: Math.min(CONCURRENCY, keys.length) }, async () => {
    for (;;) {
      const i = next++
      if (i >= keys.length) return
      await captureOne(keys[i])
    }
  })
  await Promise.all(workers)
} catch (e) {
  console.error('batch failed: ' + String(e.message || e))
  failed = failed || 1
} finally {
  await browser?.close()
}

const totalMs = Date.now() - t0
const ok = report.filter((r) => r.ok).length
const summary = { total: keys.length, ok, failed, concurrency: CONCURRENCY, sleep: SLEEP, totalMs, msPerItem: Math.round(totalMs / Math.max(1, keys.length)) }
if (REPORT) {
  mkdirSync(dirname(REPORT), { recursive: true })
  writeFileSync(REPORT, JSON.stringify({ summary, items: report }, null, 2))
}
console.error(JSON.stringify(summary))
process.exit(failed ? 1 : 0)
