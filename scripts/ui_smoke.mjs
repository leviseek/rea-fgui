/**
 * P2 交互验收：用 CDP 驱动无头 Chrome，真实点击"选中元素 → 改 text → 保存"，
 * 然后校验文件确实被写入（由外部脚本比对 sha256）。
 */
import { spawn } from 'node:child_process'
import { existsSync } from 'node:fs'

const CHROME = 'C:/Program Files/Google/Chrome/Application/chrome.exe'
const PORT = 9223
const URL_BASE = process.env.VIEWER_URL ?? 'http://127.0.0.1:7879/'
const PROFILE = 'C:/Temp/fgui-cdp-profile'

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

async function getTarget() {
  for (let i = 0; i < 40; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${PORT}/json/list`)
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
    const r = await this.send('Runtime.evaluate', {
      expression,
      awaitPromise: true,
      returnByValue: true,
    })
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.text + ' ' + JSON.stringify(r.exceptionDetails.exception?.description ?? ''))
    return r.result.value
  }
}

const script = `(async () => {
  const sleep = (ms) => new Promise(r => setTimeout(r, ms));
  const waitFor = async (fn, ms = 8000) => {
    const t0 = Date.now();
    while (Date.now() - t0 < ms) { const v = fn(); if (v) return v; await sleep(100); }
    return null;
  };
  const elems = await waitFor(() => document.querySelectorAll('.elem').length ? [...document.querySelectorAll('.elem')] : null);
  if (!elems) return { ok: false, step: 'no-elements' };
  const textEl = elems.find(el => el.querySelector('.kind')?.textContent === 'text');
  const target = textEl ?? elems[0];
  target.click();
  await sleep(200);
  const rows = [...document.querySelectorAll('.attr')];
  const row = rows.find(r => r.querySelector('.k')?.textContent === 'text');
  if (!row) return { ok: false, step: 'no-text-attr' };
  const input = row.querySelector('input');
  const oldValue = input.value;
  input.value = 'UI-已保存-' + Date.now();
  input.dispatchEvent(new Event('input', { bubbles: true }));
  await sleep(200);
  const saveBtn = [...document.querySelectorAll('.savebar button')].find(b => b.textContent.trim().startsWith('保存'));
  if (!saveBtn || saveBtn.disabled) return { ok: false, step: 'save-disabled', value: input.value };
  saveBtn.click();
  const notice = await waitFor(() => {
    const n = document.querySelector('.savebar .ok');
    return n && n.textContent.includes('已写入') ? n.textContent : null;
  });
  return {
    ok: !!notice,
    step: 'done',
    oldValue,
    newValue: input.value,
    notice,
    status: document.querySelector('.status')?.textContent?.trim(),
  };
})()`

async function main() {
  if (!existsSync(CHROME)) throw new Error('chrome not found')
  const chrome = spawn(
    CHROME,
    [
      '--headless=new',
      '--disable-gpu',
      '--no-sandbox',
      `--remote-debugging-port=${PORT}`,
      `--user-data-dir=${PROFILE}`,
      '--window-size=1400,860',
      URL_BASE,
    ],
    { stdio: 'ignore' },
  )
  try {
    const wsUrl = await getTarget()
    const ws = new WebSocket(wsUrl)
    await new Promise((res, rej) => {
      ws.addEventListener('open', res)
      ws.addEventListener('error', rej)
    })
    const cdp = new Cdp(ws)
    await cdp.send('Runtime.enable')
    await sleep(2500)
    const out = await cdp.evaluate(script)
    console.log(JSON.stringify(out, null, 2))
    ws.close()
    return out.ok ? 0 : 1
  } finally {
    chrome.kill()
  }
}

main().then((code) => process.exit(code))
