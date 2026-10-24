/**
 * 看批量抓图的进度：读 `capture_batch.mjs --progress` 写出的那份 JSON。
 *
 * 为什么要有它：一批几十张到几千张，跑起来几分钟到半小时，harness 的工具输出
 * 往往要等进程结束才回传——那就永远「看不到进度」。所以进度落在文件里，这个命令
 * 随时读一下就行，不碰正在跑的进程。
 *
 * 用法：
 *   node scripts/capture_status.mjs --progress refs/sweep/ours/progress.json
 *   node scripts/capture_status.mjs --progress ... --json        # 机器读
 *   node scripts/capture_status.mjs --progress ... --watch 5     # 每 5s 刷新（终端里看）
 *
 * 退出码：0 读到（无论跑完与否）；2 进度文件不存在 / 读不懂。
 */
import { readFileSync, existsSync } from 'node:fs'

const args = process.argv.slice(2)
const opt = (name, fallback) => {
  const i = args.indexOf(`--${name}`)
  return i >= 0 ? args[i + 1] : fallback
}

const FILE = opt('progress', '')
const JSON_ONLY = args.includes('--json')
const WATCH = Number(opt('watch', 0))

if (!FILE) {
  console.error('缺 --progress <file>（就是 capture_batch 的 --progress，默认 <out>/progress.json）')
  process.exit(2)
}

const dur = (ms) => {
  if (ms == null) return '—'
  const s = Math.round(ms / 1000)
  return s < 60 ? `${s}s` : `${Math.floor(s / 60)}m${String(s % 60).padStart(2, '0')}s`
}
const hhmmss = (iso) => (iso ? new Date(iso).toLocaleTimeString('zh-CN', { hour12: false }) : '—')

function read() {
  if (!existsSync(FILE)) return null
  try {
    return JSON.parse(readFileSync(FILE, 'utf8'))
  } catch {
    return null // 正在被原子替换的一瞬间
  }
}

function line(st) {
  const done = st.done
  const pct = st.total ? ((done / st.total) * 100).toFixed(1) : '0.0'
  const state = st.fatal ? `失败：${st.fatal}` : done >= st.total ? '完成' : '运行中'
  const parts = [
    st.phase ? `[${st.phase}]` : null,
    `${done}/${st.total} ${pct}%`,
    `ok ${st.ok} err ${st.failed}${st.skipped ? ` skip ${st.skipped}` : ''}`,
    `${state}`,
    `已 ${dur(st.elapsedMs)}${done < st.total && !st.fatal ? ` 剩 ${dur(st.etaMs)}` : ''}`,
    `${st.ratePerSec}/s`,
    `更新 ${hhmmss(st.updatedAt)}`,
  ]
  if (st.note) parts.push(st.note)
  if (st.inflight?.length) {
    const flying = st.inflight.slice(0, 3).map((x) => `${x.key}(${Math.round(x.ms / 1000)}s)`).join(' ')
    parts.push(`在飞 ${st.inflight.length}: ${flying}${st.inflight.length > 3 ? ' …' : ''}`)
  }
  return parts.filter(Boolean).join(' | ')
}

function once() {
  const st = read()
  if (!st) {
    console.error(`进度文件不可读：${FILE}`)
    return 2
  }
  if (JSON_ONLY) {
    console.log(JSON.stringify(st))
  } else {
    console.log(line(st))
    if (st.failures?.length) {
      for (const f of st.failures.slice(0, 10)) console.log(`  ERR ${f.key}: ${f.error}`)
      if (st.failures.length > 10) console.log(`  …另有 ${st.failures.length - 10} 条失败`)
    }
  }
  return 0
}

if (!WATCH) process.exit(once())

let last = ''
const tick = () => {
  const st = read()
  if (!st) {
    console.error(`${new Date().toLocaleTimeString('zh-CN', { hour12: false })} 进度文件还没出现：${FILE}`)
    return
  }
  const l = line(st)
  if (l !== last) {
    console.log(l)
    last = l
  }
  if (st.done >= st.total) {
    console.error('（已到总数，退出 watch）')
    process.exit(st.fatal ? 1 : 0)
  }
}
tick()
setInterval(tick, Math.max(1, WATCH) * 1000)
