// 构建指纹：git rev + viewer 源码指纹 + 后端源码指纹（二进制哈希仅诊断）。
//
// 像素数字只对产出它的那份构建有效：
// - dist 决定前端渲染（Stage.vue 等）；
// - fgui-http 决定后端下发的 JSON（模型/JSON 投影）；
// 两者任何一个变了都必须重抓，否则 ours 图会混构建。
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { join, relative, resolve } from 'node:path'

function walkFiles(dir, acc = []) {
  for (const ent of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, ent.name)
    if (ent.isDirectory()) walkFiles(p, acc)
    else if (ent.isFile()) acc.push(p)
  }
  return acc
}

export function gitFingerprint() {
  const g = (a) => {
    const r = spawnSync('git', a, { encoding: 'utf8' })
    return r.status === 0 ? (r.stdout || '').trim() : null
  }
  const rev = g(['rev-parse', 'HEAD'])
  if (!rev) return null
  // dirty 只看代码/脚本/构建产物；refs/ 下的图片与 results 本身就是跑扫输出。
  const dirty =
    (g(['status', '--porcelain']) || '')
      .split('\n')
      .filter((l) => l && !/^\s*\S+\s+refs\//.test(l)).length > 0
  return { rev, dirty, subject: g(['log', '-1', '--pretty=%s']) }
}

const BINARY_EXT = new Set(['png', 'jpg', 'jpeg', 'webp', 'gif', 'ttf', 'otf', 'woff', 'woff2'])

// dist 字节会随 CRLF/scoped-id 变，不能跨 checkout 复现；渲染语义由前端源码决定。
// 前端指纹 = index/package/lock/vite 配置 + src + public，文本按 LF 归一，二进制原样。
// 这样本地 CRLF 工作区与 CI 的 LF checkout 得到同一个指纹；源码一变门禁仍会红。
export function distFingerprint(root = resolve('.')) {
  const entries = [
    'apps/viewer/index.html',
    'apps/viewer/package.json',
    'apps/viewer/pnpm-lock.yaml',
    'apps/viewer/tsconfig.json',
    'apps/viewer/vite.config.ts',
    'apps/viewer/src',
    'apps/viewer/public',
  ]
  const files = []
  for (const rel of entries) {
    const p = resolve(root, rel)
    if (!existsSync(p)) continue
    if (statSync(p).isDirectory()) walkFiles(p, files)
    else files.push(p)
  }
  files.sort()
  const h = createHash('sha256')
  let bytes = 0
  for (const f of files) {
    const rel = relative(root, f).replace(/\\/g, '/')
    const raw = readFileSync(f)
    const ext = rel.split('.').pop()?.toLowerCase() ?? ''
    const norm = BINARY_EXT.has(ext)
      ? raw
      : Buffer.from(raw.toString('utf8').replace(/\r\n/g, '\n'), 'utf8')
    bytes += norm.length
    h.update(rel)
    h.update(String(norm.length))
    h.update(norm)
  }
  if (!files.length) return null
  return {
    hash: h.digest('hex').slice(0, 16),
    files: files.length,
    bytes,
    scope: 'viewer-src+public+lock',
  }
}

export function httpFingerprint(root = resolve('.')) {
  const p = resolve(root, 'target/release/fgui-http.exe')
  if (!existsSync(p)) return null
  const bytes = readFileSync(p)
  return { hash: createHash('sha256').update(bytes).digest('hex').slice(0, 16), bytes: bytes.length }
}

// 后端行为指纹：不锁本机二进制（CI/换机重建后必然不同），锁影响 viewer JSON 的源码。
// 文本按 LF 归一后哈希，避免 Windows autocrlf 改变结果。
export function backendFingerprint(root = resolve('.')) {
  const entries = [
    'Cargo.toml',
    'Cargo.lock',
    'crates/fgui-xml/src',
    'crates/fgui-model/src',
    'crates/fgui-http/src',
  ]
  const files = []
  for (const rel of entries) {
    const p = resolve(root, rel)
    if (!existsSync(p)) continue
    if (statSync(p).isDirectory()) walkFiles(p, files)
    else files.push(p)
  }
  files.sort()
  const h = createHash('sha256')
  let bytes = 0
  for (const f of files) {
    const rel = relative(root, f).replace(/\\/g, '/')
    const raw = readFileSync(f)
    const norm = Buffer.from(raw.toString('utf8').replace(/\r\n/g, '\n'), 'utf8')
    bytes += norm.length
    h.update(rel)
    h.update(String(norm.length))
    h.update(norm)
  }
  return {
    hash: h.digest('hex').slice(0, 16),
    files: files.length,
    bytes,
    scope: 'fgui-xml+fgui-model+fgui-http+Cargo.toml+Cargo.lock',
  }
}

export function fingerprint() {
  return {
    git: gitFingerprint(),
    dist: distFingerprint(),
    backend: backendFingerprint(),
    http: httpFingerprint(),
  }
}