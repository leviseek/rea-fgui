// 官方 glyph atlas 的加载状态、字模度量与 tint/二值化缓存。
// 加载器仍留在 Stage（依赖图片缓存与 URL 参数）；这里提供数据容器与查询。

export type AtlasGlyph = {
  x: number
  y: number
  w: number
  h: number
  bearingX: number
  bearingY: number
  advance: number
}
export type AtlasData = {
  fontSize: number
  bold?: boolean
  lineHeight: number
  image: string
  glyphs: Record<string, AtlasGlyph>
}
export type AtlasIndex = {
  sizes?: Record<string, string>
  glyphs?: Record<string, AtlasGlyph>
  image?: string
  fontSize?: number
  bold?: boolean
}

const atlasByKey = new Map<string, AtlasData>()
const atlasImageByKey = new Map<string, HTMLImageElement>()
let runtimeMode = false

export function setAtlasRuntimeMode(on: boolean): void {
  runtimeMode = on
}

export function atlasKey(fontSize: number, bold: boolean): string {
  return `${fontSize}${bold ? '|bold' : ''}`
}

export function setAtlas(key: string, data: AtlasData, img: HTMLImageElement): void {
  atlasByKey.set(key, data)
  atlasImageByKey.set(key, img)
}

export function atlasCount(): number {
  return atlasByKey.size
}

export function atlasImageCount(): number {
  return atlasImageByKey.size
}

export function getAtlasByKey(key: string): AtlasData | undefined {
  return atlasByKey.get(key)
}

export function getAtlas(fontSize: number, bold: boolean): AtlasData | undefined {
  return atlasByKey.get(atlasKey(fontSize, bold))
}

// 本次渲染的 atlas 覆盖统计（renderOnce 重置；嵌套组件共用同一份计数）。
// 回退原因分开计：字号档不存在 / 档内缺字形 / atlas 根本没加载。
// ?atlas=off 是显式关闭，不计入回退率。
export const atlasStats = {
  drawn: 0,
  hit: 0,
  noSize: 0,
  missingGlyph: 0,
  notLoaded: 0,
  missingKeys: new Set<string>(),
  missingGlyphs: new Set<string>(),
  textKeys: new Set<string>(),
}

export function resetAtlasStats(): void {
  atlasStats.drawn = 0
  atlasStats.hit = 0
  atlasStats.noSize = 0
  atlasStats.missingGlyph = 0
  atlasStats.notLoaded = 0
  atlasStats.missingKeys.clear()
  atlasStats.missingGlyphs.clear()
  atlasStats.textKeys.clear()
}

export function atlasTextWidth(
  text: string,
  fontSize: number,
  bold: boolean,
  letterSpacing = 0,
): number | null {
  const data = getAtlas(fontSize, bold)
  if (!data) return null
  const chars = Array.from(text)
  let total = 0
  for (const ch of chars) {
    const g = data.glyphs[ch]
    if (!g) return null
    total += g.advance
  }
  return total + letterSpacing * Math.max(0, chars.length - 1)
}

const tintCache = new Map<string, HTMLCanvasElement>()

// 官方 mask 是白色 + alpha；按文本颜色做一张 tinted atlas，保留 alpha
export function tintedAtlas(key: string, rgb: string): HTMLCanvasElement | null {
  const img = atlasImageByKey.get(key)
  if (!img) return null
  const cacheKey = `${key}|${rgb}`
  const hit = tintCache.get(cacheKey)
  if (hit) return hit
  const canvas = document.createElement('canvas')
  canvas.width = img.naturalWidth
  canvas.height = img.naturalHeight
  const ctx = canvas.getContext('2d')
  if (!ctx) return null
  ctx.drawImage(img, 0, 0)
  ctx.globalCompositeOperation = 'source-in'
  ctx.fillStyle = rgb
  ctx.fillRect(0, 0, canvas.width, canvas.height)
  // 运行时模式：官方运行时（TestView 动态字体）的字形覆盖率比设计字模略高，
  // 实测 Button「确定」的边缘 alpha 满足 runtime ≈ design^0.8；只改 alpha、不动 RGB。
  if (runtimeMode) {
    const id = ctx.getImageData(0, 0, canvas.width, canvas.height)
    const px = id.data
    for (let i = 3; i < px.length; i += 4) {
      px[i] = Math.round(255 * Math.pow(px[i] / 255, 0.8))
    }
    ctx.putImageData(id, 0, 0)
  }
  tintCache.set(cacheKey, canvas)
  return canvas
}

const hardCache = new Map<string, HTMLCanvasElement>()

// 编辑器 UI 自己画的占位字（列表的「List」）在官方图里是单色硬边栅格，
// 而字模按覆盖率烘（满覆盖也只有 0.85 alpha）。按阈值二值化后再上色。
// 阈值取 0.5：再高会把 't' 这类细竖笔（覆盖率 0.3~0.7）整段抹掉。
export function hardAtlas(
  key: string,
  rgb: string,
  thr: number,
): HTMLCanvasElement | null {
  const img = atlasImageByKey.get(key)
  if (!img) return null
  const cacheKey = `${key}|${rgb}|${thr}`
  const hit = hardCache.get(cacheKey)
  if (hit) return hit
  const src = document.createElement('canvas')
  src.width = img.naturalWidth
  src.height = img.naturalHeight
  const sctx = src.getContext('2d', { willReadFrequently: true })
  if (!sctx) return null
  sctx.drawImage(img, 0, 0)
  const data = sctx.getImageData(0, 0, src.width, src.height)
  const px = data.data
  const r = parseInt(rgb.slice(1, 3), 16)
  const g = parseInt(rgb.slice(3, 5), 16)
  const b = parseInt(rgb.slice(5, 7), 16)
  const cut = Math.round(thr * 255)
  for (let i = 0; i < px.length; i += 4) {
    if (px[i + 3] >= cut) {
      px[i] = r
      px[i + 1] = g
      px[i + 2] = b
      px[i + 3] = 255
    } else {
      px[i + 3] = 0
    }
  }
  sctx.putImageData(data, 0, 0)
  // 预乘：putImageData 给的是直通 alpha，画到画布上由浏览器合成
  hardCache.set(cacheKey, src)
  return src
}

// 官方设计态占位字「List」的 19x9 硬边位图：编辑器 UI 用自己那套字体（Arial 系）栅格，
// 与工程字体字模不是同一套（字模按分数相位烘，竖笔会摊成 2px；官方是 1px 硬边）。
// 数据取自官方抓图（InspectorView 的 alpha 通道；另有 8 个列表逐像素相同），
// 每行 19 字节的十六进制 alpha，RGB 恒为 #000000。
const CHROME_LIST_HEX =
  'ff000000000000ff000000000000000000b400' +
  'ff00000000000000000000000000000000ff00' +
  'ff000000000000ff00001af5ef9d0f00ffffff' +
  'ff000000000000ff0000f52b001cbc0000ff00' +
  'ff000000000000ff000088751200000000ff00' +
  'ff000000000000ff00000292f3e90a0000ff00' +
  'ff000000000000ff000000000027d10000ff00' +
  'ff000000000000ff0000b21d001af50000f502' +
  'ffffffffffff00ff00000caaf7f51a00006feb'

let chromeListTile: HTMLCanvasElement | null = null

export function chromeListBitmap(): HTMLCanvasElement {
  if (chromeListTile) return chromeListTile
  const canvas = document.createElement('canvas')
  canvas.width = 19
  canvas.height = 9
  const ctx = canvas.getContext('2d')
  if (!ctx) return canvas
  const img = ctx.createImageData(19, 9)
  for (let i = 0; i < 171; i++) {
    img.data[i * 4 + 3] = parseInt(CHROME_LIST_HEX.substr(i * 2, 2), 16)
  }
  ctx.putImageData(img, 0, 0)
  chromeListTile = canvas
  return canvas
}

const tintImgCache = new Map<string, HTMLCanvasElement>()

// loader 的 color 是**乘法**调色（不是 source-in 替换）：官方把位图颜色乘以
// color 的 RGB，保留图形内部的色相（如 FileTabButton 图标的蓝色线条）。
export function tintedRaster(
  img: HTMLImageElement,
  key: string,
  w: number,
  h: number,
  rgb: string,
): HTMLCanvasElement | null {
  const cacheKey = `${key}|${Math.round(w)}|${Math.round(h)}|${rgb}`
  const hit = tintImgCache.get(cacheKey)
  if (hit) return hit
  const canvas = document.createElement('canvas')
  canvas.width = Math.max(1, Math.round(w))
  canvas.height = Math.max(1, Math.round(h))
  const ctx = canvas.getContext('2d')
  if (!ctx) return null
  ctx.drawImage(img, 0, 0, canvas.width, canvas.height)
  ctx.globalCompositeOperation = 'multiply'
  ctx.fillStyle = rgb
  ctx.fillRect(0, 0, canvas.width, canvas.height)
  // multiply 会把透明区域也涂满，再用原图 alpha 裁回形状。
  ctx.globalCompositeOperation = 'destination-in'
  ctx.drawImage(img, 0, 0, canvas.width, canvas.height)
  tintImgCache.set(cacheKey, canvas)
  return canvas
}