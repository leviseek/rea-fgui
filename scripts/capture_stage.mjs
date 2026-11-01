/**
 * 抓取 viewer 画布（仅 canvas 区域）为 PNG，供 imgdiff 做像素对照。
 * 用法：node scripts/capture_stage.mjs --out shot.png [--url "..."] [--fresh-profile]
 *
 * profile 复用（2026-10-25）：默认复用固定档 `C:/Temp/fgui-cdp-capture-profile`；
 * 起手只删档里的 `DevToolsActivePort`、按 `owner.json` 认领上一轮残留的浏览器，
 * 收尾按进程树杀 + 释放锁。`--fresh-profile` 走一次性临时档（用后即删），
 * `--reset-profile` 清空复用档，`--profile <dir>` 换档位，`--lock-wait <ms>` 调等锁上限（默认 60000）。
 * **不要再改成「每次新建档」**：一批 200 张图 = 200 × 14MB = 2.8GB 死档。
 * 底座（锁/认领/端口归属/收尾）在 `scripts/lib/cdp.mjs`，与 `capture_batch.mjs` 共用。
 *
 * `--wait <ms>`：额外等待（默认 0）。过渡定格让首次可见的嵌套组件加载资源时，
 * 1.4s 的默认 settle 会停在冻结前的帧上（MainView 的 newVersionPrompt）。
 *
 * ⚠️ `--timeout`（默认 120000）是**看门狗**：页面挂死时 `Runtime.evaluate` 会一直不 settle
 * （实测 Node 直接以 "unsettled top-level await" 退出，收尾都跑不到）。到点主动报错 + 关浏览器。
 */
import { writeFileSync } from 'node:fs'
import { Browser, sleep } from './lib/cdp.mjs'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}

const CHROME = opt('chrome', 'C:/Program Files/Google/Chrome/Application/chrome.exe')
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
const TIMEOUT = Number(opt('timeout', 120000))
// 额外等待（ms）：过渡定格等异步渲染用；默认 0 保持原行为。
const WAIT = Number(opt('wait', '0')) || 0
const PROFILE = opt('profile', process.env.FGUI_CDP_PROFILE ?? 'C:/Temp/fgui-cdp-capture-profile')

let browser = null
let exitCode = 0
let timer = null

async function run() {
  browser = await Browser.launch({ chrome: CHROME, profile: PROFILE, fresh: FRESH, reset: RESET, lockWait: LOCK_WAIT })
  const page = await browser.firstPage()
  // 复用档必须自己断掉上一轮的站点状态：localStorage 会带旧 project
  await page.clearOrigin(new globalThis.URL(URL).origin) // 模块里的 URL 常量遮蔽了全局 URL 构造器
  await page.navigate(URL)
  await sleep(600)
  await sleep(800)
  if (WAIT > 0) await sleep(WAIT)
  const rect = await page.waitCanvas({ selector: SELECTOR, ready: READY, key: KEY })
  if (EVAL) console.log('EVAL ' + JSON.stringify(await page.eval(EVAL)))
  // 直接取 canvas 像素，避免宽画布被 viewer 侧栏/浮层盖住
  const png = CANVAS_DATA ? await page.canvasPng(SELECTOR) : await page.screenshotClip(rect)
  writeFileSync(OUT, png)
  if (TRACE) console.log(await page.eval('JSON.stringify(window.__trace || [])'))
  console.log(JSON.stringify({ out: OUT, url: URL, css: [rect.width, rect.height], device: [rect.px, rect.py] }))
}

try {
  const watchdog = new Promise((_, rej) => {
    timer = setTimeout(() => rej(new Error(`timeout ${TIMEOUT}ms：页面挂死（evaluate 不返回），先看 viewer 日志/换 --fresh-profile`) ), TIMEOUT)
  })
  await Promise.race([run(), watchdog])
} catch (e) {
  console.error(String(e))
  exitCode = 1
} finally {
  // 先收尾再 exit：process.exit() 不会执行 finally（旧版 chrome.kill() 因此从没跑过）
  if (timer) clearTimeout(timer)
  await browser?.close()
}

process.exit(exitCode)
