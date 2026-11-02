/**
 * PixiJS 渲染后端（实验）：把 Stage 在 Canvas2D 绘制时同步记录的 draw op 画到 WebGL。
 *
 * op 带 `matrix`（Canvas 当前变换的 a,b,c,d,e,f）与**该元素局部坐标**，因此嵌套组件、
 * 组件内的平移/旋转/缩放都不需要重新算布局。调用方只有在没有未覆盖 op 时才启用 Pixi，
 * 否则整体回退 Canvas2D。
 *
 * 已知差异：文字走 Pixi 的 canvas 字体栅格（不是官方字模图集），图形边缘是 GPU AA，
 * 因此不参与 291 像素门禁；图片按同一矩形贴图，可与 Canvas2D 逐像素对照。
 */

import type { Application, Texture } from 'pixi.js'

export type PixiMatrix = [number, number, number, number, number, number]

export type PixiImageItem = {
  kind: 'image'
  matrix: PixiMatrix
  x: number
  y: number
  w: number
  h: number
  alpha: number
  url: string
  /** 直接来自 canvas（字模图集 / SVG 超采样画布），优先于 url */
  source?: HTMLCanvasElement
  /** canvas 源是否需要线性采样（SVG 超采样降采样；字模图集用 nearest） */
  smooth?: boolean
  /** 源图裁剪 [x,y,w,h]（字模图集用） */
  src?: [number, number, number, number]
  /** 9grid: [x,y,w,h] 源图切片；tile: 平铺 */
  nine?: { grid: [number, number, number, number]; tile: boolean }
  flipX?: boolean
  flipY?: boolean
  tint?: string | null
}

export type PixiTextItem = {
  kind: 'text'
  matrix: PixiMatrix
  x: number
  y: number
  w: number
  h: number
  alpha: number
  text: string
  fontSize: number
  lineHeight: number
  letterSpacing: number
  color: string
  bold: boolean
  align: string
  vAlign: string
}

export type PixiGraphItem = {
  kind: 'graph'
  matrix: PixiMatrix
  x: number
  y: number
  w: number
  h: number
  alpha: number
  shape: 'rect' | 'ellipse' | 'polygon'
  /** polygon 的相对点（x0,y0,x1,y1,...） */
  points?: number[]
  /** 圆角半径（rect 专用，list 滚动条 grip） */
  radius?: number
  fill: string | null
  stroke: string | null
  lineSize: number
}

/** 硬边纯色矩形：用 1x1 白贴图 + tint，避免 Graphics 的 GPU 边缘 AA。 */
export type PixiSolidItem = {
  kind: 'solid'
  matrix: PixiMatrix
  x: number
  y: number
  w: number
  h: number
  alpha: number
  color: string
}

export type PixiClipItem = {
  kind: 'clip'
  matrix: PixiMatrix
  x: number
  y: number
  w: number
  h: number
}

export type PixiUnclipItem = { kind: 'unclip' }

export type PixiItem =
  | PixiImageItem
  | PixiTextItem
  | PixiGraphItem
  | PixiSolidItem
  | PixiClipItem
  | PixiUnclipItem

export type PixiBackground =
  | { kind: 'transparent' }
  | { kind: 'color'; color: string }
  | { kind: 'checker'; square: number; dark: string; light: string }

export type PixiPlan = {
  width: number
  height: number
  cssWidth: string
  cssHeight: string
  key: string
  background: PixiBackground
  items: PixiItem[]
}

let app: Application | null = null
let view: HTMLCanvasElement | null = null
const textures = new Map<string, Texture>()
const canvasTextures = new WeakMap<HTMLCanvasElement, Texture>()
const subTextures = new Map<string, Texture>()
const canvasIds = new WeakMap<HTMLCanvasElement, number>()
let canvasSeq = 0
const checkerTextures = new Map<string, Texture>()

function checkerTexture(
  PIXI: typeof import('pixi.js'),
  square: number,
  dark: string,
  light: string,
): Texture {
  const step = Math.max(1, Math.round(square))
  const key = `${step}|${dark}|${light}`
  const hit = checkerTextures.get(key)
  if (hit) return hit
  const c = document.createElement('canvas')
  c.width = step * 2
  c.height = step * 2
  const g = c.getContext('2d')
  if (!g) return PIXI.Texture.WHITE
  g.fillStyle = dark
  g.fillRect(0, 0, step * 2, step * 2)
  g.fillStyle = light
  g.fillRect(step, 0, step, step)
  g.fillRect(0, step, step, step)
  const tex = PIXI.Texture.from(c)
  tex.source.scaleMode = 'nearest'
  checkerTextures.set(key, tex)
  return tex
}

function rgba(raw: string | null): { color: string; alpha: number } | null {
  if (!raw) return null
  if (raw.length === 9 && raw[0] === '#') {
    return {
      color: `#${raw.slice(3)}`,
      alpha: parseInt(raw.slice(1, 3), 16) / 255,
    }
  }
  return { color: raw, alpha: 1 }
}

/** 清空并重建 Pixi 场景；返回失败原因（调用方据此回退 Canvas2D）。 */
export async function renderPixi(
  host: HTMLElement,
  plan: PixiPlan,
): Promise<{ ok: true } | { ok: false; reason: string }> {
  try {
    const PIXI = await import('pixi.js')
    if (!app) {
      app = new PIXI.Application()
      await app.init({
        width: plan.width,
        height: plan.height,
        backgroundAlpha: 0,
        antialias: true,
        resolution: 1,
        autoStart: false,
        preference: 'webgl',
        preserveDrawingBuffer: true,
      })
      view = app.canvas
      view.className = 'pixi-canvas'
      view.style.position = 'absolute'
      view.style.left = '0'
      view.style.top = '0'
      view.style.pointerEvents = 'none'
      view.style.imageRendering = 'pixelated'
      view.style.boxShadow = '0 0 0 1px #333338'
    }
    if (!app || !view) return { ok: false, reason: 'pixi 初始化失败' }
    const overlay = host.querySelector('.overlay')
    if (view.parentElement !== host) host.insertBefore(view, overlay)
    view.style.width = plan.cssWidth
    view.style.height = plan.cssHeight
    view.style.display = 'block'
    app.renderer.resize(plan.width, plan.height)

    for (const child of app.stage.removeChildren()) child.destroy({ children: true })

    const bg = plan.background
    if (bg.kind === 'color') {
      app.renderer.background.color = parseInt(bg.color.slice(1), 16)
      app.renderer.background.alpha = 1
    } else {
      app.renderer.background.alpha = 0
    }
    if (bg.kind === 'checker') {
      const tile = new PIXI.TilingSprite({
        texture: checkerTexture(PIXI, bg.square, bg.dark, bg.light),
        width: plan.width,
        height: plan.height,
      })
      tile.position.set(0, 0)
      app.stage.addChild(tile)
    }

    let parent: import('pixi.js').Container = app.stage
    const clipStack: import('pixi.js').Container[] = []
    for (const item of plan.items) {
      if (item.kind === 'clip') {
        const box = new PIXI.Container()
        const mask = new PIXI.Graphics()
        mask
          .rect(item.x, item.y, Math.max(0, item.w), Math.max(0, item.h))
          .fill({ color: '#ffffff', alpha: 1 })
        const cm = item.matrix
        mask.setFromMatrix(new PIXI.Matrix(cm[0], cm[1], cm[2], cm[3], cm[4], cm[5]))
        box.addChild(mask)
        box.mask = mask
        parent.addChild(box)
        clipStack.push(parent)
        parent = box
        continue
      }
      if (item.kind === 'unclip') {
        parent = clipStack.pop() ?? app.stage
        continue
      }
      const holder = new PIXI.Container()
      const m = item.matrix
      holder.setFromMatrix(new PIXI.Matrix(m[0], m[1], m[2], m[3], m[4], m[5]))
      holder.alpha = item.alpha
      let node: import('pixi.js').Container | null = null
      if (item.kind === 'solid') {
        const c = rgba(item.color)
        if (c) {
          const sp = new PIXI.Sprite(PIXI.Texture.WHITE)
          sp.position.set(item.x, item.y)
          sp.width = item.w
          sp.height = item.h
          sp.tint = parseInt(c.color.slice(1), 16)
          sp.alpha = c.alpha
          node = sp
        }
      } else if (item.kind === 'image') {
        let tex: Texture | undefined
        if (item.source) {
          tex = canvasTextures.get(item.source)
          if (!tex) {
            tex = PIXI.Texture.from(item.source)
            canvasTextures.set(item.source, tex)
            canvasIds.set(item.source, ++canvasSeq)
          }
          tex.source.scaleMode = item.smooth ? 'linear' : 'nearest'
        } else {
          tex = textures.get(item.url)
          if (!tex) {
            // /api/asset 的 URL 没有扩展名，Assets 猜不出 loader；直接解码成 HTMLImageElement。
            const img = new Image()
            img.src = item.url
            await img.decode()
            tex = PIXI.Texture.from(img)
            tex.source.scaleMode = 'nearest'
            textures.set(item.url, tex)
          }
        }
        if (item.nine?.tile) {
          node = new PIXI.TilingSprite({ texture: tex, width: item.w, height: item.h })
        } else if (item.nine) {
          const [gx, gy, gw, gh] = item.nine.grid
          const rw = tex.width - gx - gw
          const rh = tex.height - gy - gh
          if (gw <= 0 || gh <= 0 || rw < 0 || rh < 0) {
            return { ok: false, reason: '九宫格切片越界' }
          }
          node = new PIXI.NineSliceSprite({
            texture: tex,
            leftWidth: gx,
            topHeight: gy,
            rightWidth: rw,
            bottomHeight: rh,
          })
        } else {
          if (item.src) {
            const cid = item.source ? (canvasIds.get(item.source) ?? 0) : item.url
            const key = `${cid}:${item.src.join(',')}`
            const sub = subTextures.get(key)
            if (sub) tex = sub
            else {
              tex = new PIXI.Texture({ source: tex.source, frame: new PIXI.Rectangle(...item.src) })
              subTextures.set(key, tex)
            }
          }
          node = new PIXI.Sprite(tex)
        }
        node.position.set(item.x, item.y)
        if (item.nine) {
          node.width = item.w
          node.height = item.h
        } else {
          const sprite = node as import('pixi.js').Sprite
          if (item.flipX || item.flipY) {
            sprite.anchor.set(0.5)
            sprite.position.set(item.x + item.w / 2, item.y + item.h / 2)
            sprite.width = item.w * (item.flipX ? -1 : 1)
            sprite.height = item.h * (item.flipY ? -1 : 1)
          } else {
            sprite.width = item.w
            sprite.height = item.h
          }
          if (item.tint && /^#[0-9a-fA-F]{6}$/.test(item.tint)) {
            sprite.tint = parseInt(item.tint.slice(1), 16)
          }
        }
        ;(node as unknown as { roundPixels?: boolean }).roundPixels = true
      } else if (item.kind === 'text') {
        const fill = rgba(item.color) ?? { color: '#000000', alpha: 1 }
        node = new PIXI.Text({
          text: item.text,
          style: {
            fontFamily: '"Microsoft YaHei", "Segoe UI", sans-serif',
            fontSize: Math.max(1, item.fontSize),
            lineHeight: Math.max(1, item.lineHeight),
            letterSpacing: item.letterSpacing,
            fontWeight: item.bold ? 'bold' : 'normal',
            fill: fill.color,
            align: item.align === 'center' ? 'center' : item.align === 'right' ? 'right' : 'left',
          },
        })
        const text = node as import('pixi.js').Text
        text.alpha = fill.alpha
        const ax = item.align === 'center' ? 0.5 : item.align === 'right' ? 1 : 0
        const ay = item.vAlign === 'middle' ? 0.5 : item.vAlign === 'bottom' ? 1 : 0
        text.anchor.set(ax, ay)
        text.position.set(item.x + item.w * ax, item.y + item.h * ay)
      } else {
        const g = new PIXI.Graphics()
        if (item.shape === 'ellipse') {
          g.ellipse(item.x + item.w / 2, item.y + item.h / 2, item.w / 2, item.h / 2)
        } else if (item.shape === 'polygon' && item.points) {
          g.poly(item.points.map((v, i) => (i % 2 ? item.y + v : item.x + v)))
        } else if (item.radius && item.radius > 0) {
          g.roundRect(
            item.x,
            item.y,
            item.w,
            item.h,
            Math.min(item.radius, item.w / 2, item.h / 2),
          )
        } else {
          g.rect(item.x, item.y, item.w, item.h)
        }
        const fill = rgba(item.fill)
        const stroke = rgba(item.stroke)
        if (fill) g.fill({ color: fill.color, alpha: fill.alpha })
        if (stroke) {
          g.stroke({
            width: Math.max(1, item.lineSize),
            color: stroke.color,
            alpha: stroke.alpha,
          })
        }
        node = fill || stroke ? g : null
      }
      if (node) holder.addChild(node)
      parent.addChild(holder)
    }
    app.render()
    view.dataset.rendered = String(Date.now())
    view.dataset.key = plan.key
    view.dataset.items = String(plan.items.length)
    return { ok: true }
  } catch (e) {
    if (view) view.style.display = 'none'
    return { ok: false, reason: String(e instanceof Error ? e.message : e) }
  }
}

export function hidePixi(): void {
  if (view) view.style.display = 'none'
}

export async function destroyPixi(): Promise<void> {
  textures.clear()
  view = null
  const a = app
  app = null
  if (a) a.destroy(true, { children: true })
}