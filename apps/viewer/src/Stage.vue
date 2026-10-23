<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount, ref, watch } from 'vue'
import { api, type Comp, type Elem } from './api'

const props = defineProps<{ comp: Comp | null; project: string; pkg: string }>()

const wrap = ref<HTMLDivElement | null>(null)
const canvas = ref<HTMLCanvasElement | null>(null)
const zoom = ref(1)
const missing = ref(0)
const flat = computed(() => new URLSearchParams(location.search).has('flat'))
const trace: unknown[] = []

function traceOn(): boolean {
  return new URLSearchParams(location.search).has('trace')
}

const cache = new Map<string, HTMLImageElement | null>()
// 嵌套组件 JSON 缓存（键含工程，切换工程不会串数据）
const compCache = new Map<string, Promise<Comp | null>>()
// 渲染序号：组件切换时旧 render 可能还停在 await 图片加载，必须让它放弃后续绘制
let renderSeq = 0

// 官方 glyph atlas 原型：?atlas=<index.json | atlas-12.json>
type AtlasGlyph = { x: number; y: number; w: number; h: number; bearingX: number; bearingY: number; advance: number }
type AtlasData = { fontSize: number; bold?: boolean; lineHeight: number; image: string; glyphs: Record<string, AtlasGlyph> }
type AtlasIndex = {
  sizes?: Record<string, string>
  glyphs?: Record<string, AtlasGlyph>
  image?: string
  fontSize?: number
  bold?: boolean
}
const atlasParam = new URLSearchParams(location.search).get('atlas')
const atlasDebug = new URLSearchParams(location.search).has('atlasDebug')
const atlasByKey = new Map<string, AtlasData>()
const atlasImageByKey = new Map<string, HTMLImageElement>()
let atlasReady: Promise<void> | null = null
let atlasFailed = false

function atlasKey(fontSize: number, bold: boolean): string {
  return `${fontSize}${bold ? '|bold' : ''}`
}

async function loadAtlasFile(url: URL, raw: AtlasIndex) {
  if (raw.glyphs && raw.image && raw.fontSize) {
    const img = await loadImage(new URL(raw.image, url).href)
    if (!img) return
    const data = raw as AtlasData
    const key = atlasKey(data.fontSize, !!data.bold)
    atlasByKey.set(key, data)
    atlasImageByKey.set(key, img)
    return
  }
  for (const [key, file] of Object.entries(raw.sizes ?? {})) {
    if (!/^\d+(\|bold)?$/.test(key)) continue
    const oneUrl = new URL(file, url)
    const one = (await fetch(oneUrl).then((r) => r.json())) as AtlasData
    const img = await loadImage(new URL(one.image, oneUrl).href)
    if (!img) continue
    atlasByKey.set(key, one)
    atlasImageByKey.set(key, img)
  }
}

async function ensureAtlas() {
  if (!atlasParam || atlasFailed) return
  if (!atlasReady) {
    atlasReady = (async () => {
      try {
        const url = new URL(atlasParam, location.href)
        const raw = (await fetch(url).then((r) => r.json())) as AtlasIndex
        await loadAtlasFile(url, raw)
        if (atlasByKey.size === 0) throw new Error('no atlas loaded')
      } catch {
        atlasFailed = true
      }
    })()
  }
  await atlasReady
}

function colorSpec(c?: string): { rgb: string; alpha: number } {
  const raw = c || '#ffffff'
  if (raw.length === 9 && raw[0] === '#') {
    return { rgb: `#${raw.slice(3)}`, alpha: parseInt(raw.slice(1, 3), 16) / 255 }
  }
  return { rgb: raw, alpha: 1 }
}

const tintCache = new Map<string, HTMLCanvasElement>()

// 官方 mask 是白色 + alpha；按文本颜色做一张 tinted atlas，保留 alpha
function tintedAtlas(key: string, rgb: string): HTMLCanvasElement | null {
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
  tintCache.set(key, canvas)
  return canvas
}

function size(s?: string): [number, number] {
  if (!s) return [0, 0]
  const [w, h] = s.split(',').map((v) => Number(v.trim()))
  return [Number.isFinite(w) ? w : 0, Number.isFinite(h) ? h : 0]
}

// 9grid 参数是 4 元组（x,y,w,h），不能复用只返回 2 个值的 size()
function size4(s?: string): [number, number, number, number] {
  if (!s) return [0, 0, 0, 0]
  const parts = s.split(',').map((v) => Number(v.trim()))
  const v = (i: number) => (Number.isFinite(parts[i]) ? parts[i] : 0)
  return [v(0), v(1), v(2), v(3)]
}

function color(c?: string, fallback = 'transparent'): string {
  if (!c) return fallback
  if (c.length === 9 && c[0] === '#') {
    const a = parseInt(c.slice(1, 3), 16) / 255
    const r = parseInt(c.slice(3, 5), 16)
    const g = parseInt(c.slice(5, 7), 16)
    const b = parseInt(c.slice(7, 9), 16)
    return `rgba(${r},${g},${b},${a})`
  }
  return c
}

function num(v: string | undefined, d = 0): number {
  if (v === undefined) return d
  const n = Number(v)
  return Number.isFinite(n) ? n : d
}

// C# Mathf.RoundToInt 用银行家舍入（中点取偶），与 JS Math.round 不同
function roundHalfEven(v: number): number {
  const floor = Math.floor(v)
  if (v - floor === 0.5) return floor % 2 === 0 ? floor : floor + 1
  return Math.round(v)
}

function assetUrl(pkg: string, id: string): string {
  const q = new URLSearchParams({ project: props.project, package: pkg, id })
  return `/api/asset?${q.toString()}`
}

function loadImage(url: string): Promise<HTMLImageElement | null> {
  if (cache.has(url)) return Promise.resolve(cache.get(url) ?? null)
  return new Promise((resolve) => {
    const img = new Image()
    img.onload = () => {
      cache.set(url, img)
      resolve(img)
    }
    img.onerror = () => {
      cache.set(url, null)
      resolve(null)
    }
    img.src = url
  })
}

function loadComponent(pkg: string, name: string): Promise<Comp | null> {
  const key = `${props.project}|${pkg}|${name}`
  if (!compCache.has(key)) {
    compCache.set(
      key,
      api.component(props.project, pkg, name).catch(() => null),
    )
  }
  return compCache.get(key) ?? Promise.resolve(null)
}

// 用官方烘焙的 glyph 位图绘制单行文字（支持颜色 tint 与 bold）；返回 false 回退 fillText
function drawAtlasText(
  ctx: CanvasRenderingContext2D,
  text: string,
  fontSize: number,
  bold: boolean,
  a: Record<string, string | undefined>,
  x: number,
  y: number,
  w: number,
  vOff: number,
): boolean {
  if (!text || text.includes('\n')) return false
  const key = atlasKey(fontSize, bold)
  const data = atlasByKey.get(key)
  const spec = colorSpec(a.color)
  const tinted = tintedAtlas(key, spec.rgb)
  if (!data || !tinted) {
    if (atlasDebug) (window as any).__atlasDebug = { key, text, data: !!data, tinted: !!tinted }
    return false
  }
  const chars = Array.from(text)
  if (!chars.every((ch) => data.glyphs[ch])) {
    if (atlasDebug) {
      ;(window as any).__atlasDebug = { key, text, missing: chars.filter((ch) => !data.glyphs[ch]) }
    }
    return false
  }

  const gutter = 2
  const total = chars.reduce((s, ch) => s + data.glyphs[ch].advance, 0)
  if (atlasDebug) (window as any).__atlasDebug = { key, text, hit: true, total }
  let pen =
    a.align === 'center'
      ? x + w / 2 - total / 2
      : a.align === 'right'
        ? x + w - gutter - total
        : x + gutter
  ctx.save()
  ctx.globalAlpha *= spec.alpha
  ctx.imageSmoothingEnabled = false
  for (const ch of chars) {
    const g = data.glyphs[ch]
    if (g.w > 0 && g.h > 0) {
      ctx.drawImage(tinted, g.x, g.y, g.w, g.h, pen + g.bearingX, y + vOff + gutter + g.bearingY, g.w, g.h)
    }
    pen += g.advance
  }
  ctx.restore()
  return true
}

function idOf(image: Elem): string | null {
  return image.attrs.src ?? null
}

function drawNineSlice(
  ctx: CanvasRenderingContext2D,
  img: HTMLImageElement,
  box: string,
  w: number,
  h: number,
) {
  const [gx, gy, gw, gh] = size4(box)
  const iw = img.naturalWidth
  const ih = img.naturalHeight
  if (!gw || !gh || gw >= iw || gh >= ih) {
    ctx.drawImage(img, 0, 0, iw, ih, 0, 0, w, h)
    return
  }
  const right = iw - gx - gw
  const bottom = ih - gy - gh
  const dw = Math.max(0, w - gx - right)
  const dh = Math.max(0, h - gy - bottom)
  const sx = [0, gx, gx + gw]
  const sy = [0, gy, gy + gh]
  const dx = [0, gx, gx + dw]
  const dy = [0, gy, gy + dh]
  const sw = [gx, gw, right]
  const sh = [gy, gh, bottom]
  const dwid = [gx, dw, right]
  const dhei = [gy, dh, bottom]
  for (let i = 0; i < 3; i++) {
    for (let j = 0; j < 3; j++) {
      if (sw[i] <= 0 || sh[j] <= 0 || dwid[i] <= 0 || dhei[j] <= 0) continue
      ctx.drawImage(img, sx[i], sy[j], sw[i], sh[j], dx[i], dy[j], dwid[i], dhei[j])
    }
  }
}

function drawPlaceholder(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  title?: string,
) {
  ctx.strokeStyle = '#4a4a52'
  ctx.setLineDash([4, 3])
  ctx.strokeRect(x + 0.5, y + 0.5, w || 20, h || 20)
  ctx.setLineDash([])
  if (title) {
    ctx.fillStyle = '#9a9aa2'
    ctx.font = '10px "Microsoft YaHei", sans-serif'
    ctx.fillText(title, x + 3, y + 12)
  }
}

async function drawElement(
  ctx: CanvasRenderingContext2D,
  e: Elem,
  seq: number,
  pkg: string,
  stack: string[],
) {
  const a = e.attrs
  if (seq !== renderSeq) return
  if (a.visible === 'false') return
  if (e.gear_hidden) return
  // relation / gear* 是结构元数据，不是显示对象；不能落到 default 分支画占位框
  if (e.kind === 'relation' || e.kind.startsWith('gear')) return
  if (traceOn()) {
    ;(window as any).__trace ??= []
    ;(window as any).__trace.push({
      kind: e.kind,
      name: e.name,
      id: e.id,
      xy: a.xy,
      size: a.size,
      src: a.src,
      text: a.text,
      font: a.fontSize,
      color: a.color,
      align: a.align,
      vAlign: a.vAlign,
    })
  }
  const [x, y] = size(a.xy)
  const [w, h] = size(a.size)
  const alpha = num(a.alpha, 1)
  const rotation = num(a.rotation, 0)

  ctx.save()
  ctx.globalAlpha = Math.max(0, Math.min(1, alpha))
  if (rotation) {
    ctx.translate(x + w / 2, y + h / 2)
    ctx.rotate((rotation * Math.PI) / 180)
    ctx.translate(-(x + w / 2), -(y + h / 2))
  }

  switch (e.kind) {
    case 'image': {
      const src = idOf(e)
      let img: HTMLImageElement | null = null
      if (src) img = await loadImage(assetUrl(pkg, src))
      if (seq !== renderSeq) {
        ctx.restore()
        return
      }
      if (img) {
        const nine = (e as any).nine as
          | { scale?: string | null; grid?: number[] | null; resW?: number; resH?: number }
          | undefined
        const grid = nine?.grid
        // SVG 没有像素尺寸，package.xml 的 width/height 才是显示尺寸（如 12x12 箭头）
        const dw = w || nine?.resW || img.naturalWidth
        const dh = h || nine?.resH || img.naturalHeight
        if (nine?.scale === '9grid' && grid && grid.length === 4) {
          ctx.save()
          ctx.translate(x, y)
          drawNineSlice(ctx, img, grid.join(','), dw, dh)
          ctx.restore()
        } else if (a.scale === '9grid' && a.scale9grid) {
          ctx.save()
          ctx.translate(x, y)
          drawNineSlice(ctx, img, a.scale9grid, dw, dh)
          ctx.restore()
        } else {
          ctx.drawImage(img, x, y, dw, dh)
        }
      } else {
        if (seq === renderSeq) missing.value++
        ctx.strokeStyle = '#5a5a62'
        ctx.setLineDash([3, 3])
        ctx.strokeRect(x + 0.5, y + 0.5, w || 16, h || 16)
      }
      break
    }
    case 'text': {
      ctx.beginPath()
      ctx.rect(x, y, Math.max(1, w), Math.max(1, h))
      ctx.clip()
      const fontSize = num(a.fontSize, 12)
      const bold = a.bold === 'true'
      ctx.fillStyle = color(a.color, '#ffffff')
      ctx.font = `${bold ? 'bold ' : ''}${fontSize}px "Microsoft YaHei", "Segoe UI", sans-serif`
      ctx.textBaseline = 'top'

      // FGUI 文本框内边距 2px（TextField.GUTTER_X / GUTTER_Y）
      const gutter = 2
      const tx =
        a.align === 'center' ? x + w / 2 : a.align === 'right' ? x + w - gutter : x + gutter
      ctx.textAlign = a.align === 'center' ? 'center' : a.align === 'right' ? 'right' : 'left'

      // DynamicFont 行高 = round(1.25 * fontSize)，单行文本高 = 行高 + 上下 2px gutter
      const lineH = roundHalfEven(fontSize * 1.25)
      const textH = lineH + gutter * 2
      let vOff = 0
      if (a.vAlign === 'middle') vOff = Math.max(0, Math.trunc((h - textH) / 2))
      else if (a.vAlign === 'bottom') vOff = Math.max(0, h - textH)

      // 行框顶到字形 ink 顶的距离：2px gutter + (baseline - capHeight)
      const inkOffset = Math.round(0.2727 * fontSize + 1.27)
      const text = (a.text ?? '').replace(/\r?\n/g, ' ')
      // 官方 glyph atlas 原型：有对应字模时直接贴图，否则回退 Canvas 文字
      if (!drawAtlasText(ctx, text, fontSize, bold, a, x, y, w, vOff)) {
        ctx.fillText(text, tx, y + vOff + inkOffset)
      }
      break
    }
    case 'graph': {
      if (a.type === 'ellipse') {
        ctx.beginPath()
        ctx.ellipse(x + w / 2, y + h / 2, w / 2, h / 2, 0, 0, Math.PI * 2)
        ctx.fillStyle = color(a.fillColor, 'transparent')
        ctx.fill()
        if (a.lineColor) {
          ctx.strokeStyle = color(a.lineColor)
          ctx.lineWidth = num(a.lineSize, 1)
          ctx.stroke()
        }
      } else {
        ctx.fillStyle = color(a.fillColor, 'transparent')
        ctx.fillRect(x, y, w, h)
        if (a.lineColor && num(a.lineSize, 0) > 0) {
          ctx.strokeStyle = color(a.lineColor)
          ctx.lineWidth = num(a.lineSize, 1)
          ctx.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1)
        }
      }
      break
    }
    case 'component': {
      const name =
        a.fileName ?? (a.name.endsWith('.xml') ? a.name : `${a.name}.xml`)
      const key = `${pkg}/${name}`
      if (stack.includes(key)) break
      const child = await loadComponent(pkg, name)
      if (seq !== renderSeq) {
        ctx.restore()
        return
      }
      if (!child) {
        drawPlaceholder(ctx, x, y, w, h, a.title ?? name)
        break
      }
      ctx.save()
      ctx.translate(x, y)
      const [cw, ch] = size(child.size)
      if (w > 0 && h > 0 && cw > 0 && ch > 0 && (w !== cw || h !== ch)) {
        ctx.scale(w / cw, h / ch)
      }
      const childPkg = child.package ?? pkg
      for (const ce of child.elements) {
        await drawElement(ctx, ce, seq, childPkg, [...stack, key])
      }
      ctx.restore()
      break
    }
    default: {
      // loader / list / movieclip / spine / dragonbones …
      drawPlaceholder(ctx, x, y, w, h, a.title)
      break
    }
  }
  ctx.restore()
}

let rendering = false
let renderQueued = false

async function render() {
  // 同一时刻只允许一个绘制流程；切换组件时排队重绘，避免两次绘制叠在同一张 canvas 上
  if (rendering) {
    renderQueued = true
    return
  }
  rendering = true
  try {
    do {
      renderQueued = false
      await renderOnce()
    } while (renderQueued)
  } finally {
    rendering = false
  }
}

async function renderOnce() {
  const el = canvas.value
  const box = wrap.value
  if (!el || !box || !props.comp) return
  const seq = ++renderSeq
  const [w, h] = size(props.comp.size)
  const cw = Math.max(w, 1)
  const ch = Math.max(h, 1)
  const qs = new URLSearchParams(location.search)
  const noZoom = qs.has('scale')
  const zoomParam = Number(qs.get('zoom') || 0)
  const z = zoomParam > 0 ? zoomParam : noZoom ? 1 : Math.min((box.clientWidth - 16) / cw, 300 / ch, 1)
  zoom.value = z
  const dpr = window.devicePixelRatio || 1
  el.width = Math.round(cw * z * dpr)
  el.height = Math.round(ch * z * dpr)
  el.style.width = `${Math.round(cw * z)}px`
  el.style.height = `${Math.round(ch * z)}px`
  const ctx = el.getContext('2d')
  if (!ctx) return
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, cw * z, ch * z)

  // 棋盘底（?flat=1 时留透明，便于像素对照）
  const params = new URLSearchParams(location.search)
  const flat = params.has('flat')
  const bg = params.get('bg')
  if (bg) {
    ctx.save()
    ctx.fillStyle = '#' + bg
    ctx.fillRect(0, 0, cw * z, ch * z)
    ctx.restore()
  } else if (!flat) {
    const step = 8
    for (let yy = 0; yy < ch * z; yy += step) {
      for (let xx = 0; xx < cw * z; xx += step) {
        ctx.fillStyle = ((xx / step + yy / step) | 0) % 2 ? '#232326' : '#1e1e21'
        ctx.fillRect(xx, yy, step, step)
      }
    }
  }

  ctx.save()
  ctx.scale(z, z)
  await ensureAtlas()
  if (seq !== renderSeq) {
    ctx.restore()
    return
  }
  missing.value = 0
  for (const e of props.comp.elements) {
    if (seq !== renderSeq) {
      ctx.restore()
      return
    }
    await drawElement(ctx, e, seq, props.pkg, [])
  }
  ctx.restore()
  if (seq !== renderSeq) return
  el.dataset.rendered = String(Date.now())
  el.dataset.key = `${props.pkg}/${props.comp?.component ?? ''}`
  if (traceOn()) (window as any).__trace = (window as any).__trace ?? []
}

let observer: ResizeObserver | null = null
onMounted(() => {
  observer = new ResizeObserver(() => render())
  if (wrap.value) observer.observe(wrap.value)
  render()
})
onBeforeUnmount(() => observer?.disconnect())
watch(() => [props.comp, props.project, props.pkg], render)
</script>

<template>
  <div ref="wrap" class="preview" :class="{ flat }">
    <canvas ref="canvas" />
    <div class="preview-meta">
      <span v-if="comp">{{ comp.size }} · zoom {{ (zoom * 100).toFixed(0) }}%</span>
      <span v-if="missing">· {{ missing }} 张图片缺失</span>
    </div>
  </div>
</template>

<style scoped>
.preview.flat {
  background: transparent !important;
}

.preview {
  padding: 8px;
  background: #1a1a1c;
  border-bottom: 1px solid var(--line);
  min-height: 80px;
  text-align: center;
  overflow: auto;
  max-height: 340px;
}
canvas {
  display: inline-block;
  image-rendering: pixelated;
  box-shadow: 0 0 0 1px #333338;
}
.preview-meta {
  margin-top: 4px;
  color: var(--dim);
  font-size: 11px;
}
</style>
