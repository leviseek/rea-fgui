/**
 * PixiJS 渲染后端（实验）：只负责把 Stage 已算好的平面场景画到 WebGL。
 *
 * 入参的坐标已经是**画布设备像素**（与 Canvas2D 后端同一份 scene），所以这里不重复
 * 布局/关系/gear 计算；调用方只在「场景全部是 image/text/rect/ellipse」时才启用，
 * 其余情况整体回退 Canvas2D（避免半张图混两个后端）。
 *
 * 已知差异：文字走 Pixi 的 canvas 字体栅格（不是官方字模图集），图形边缘是 GPU AA，
 * 因此不参与 291 像素门禁；图片按同一矩形贴图，可与 Canvas2D 逐像素对照。
 */

import type { Application, Texture } from 'pixi.js'

export type PixiImageItem = {
  kind: 'image'
  x: number
  y: number
  w: number
  h: number
  alpha: number
  url: string
  /** 9grid: [x,y,w,h] 源图切片；tile: 平铺 */
  nine?: { grid: [number, number, number, number]; tile: boolean }
}

export type PixiTextItem = {
  kind: 'text'
  x: number
  y: number
  w: number
  h: number
  alpha: number
  text: string
  fontSize: number
  color: string
  bold: boolean
  align: string
  vAlign: string
}

export type PixiGraphItem = {
  kind: 'graph'
  x: number
  y: number
  w: number
  h: number
  alpha: number
  shape: 'rect' | 'ellipse'
  fill: string | null
  stroke: string | null
  lineSize: number
}

export type PixiItem = PixiImageItem | PixiTextItem | PixiGraphItem

export type PixiPlan = {
  width: number
  height: number
  cssWidth: string
  cssHeight: string
  key: string
  scale: number
  items: PixiItem[]
}

let app: Application | null = null
let view: HTMLCanvasElement | null = null
const textures = new Map<string, Texture>()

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

    for (const item of plan.items) {
      if (item.kind === 'image') {
        let tex = textures.get(item.url)
        if (!tex) {
          // /api/asset 的 URL 没有扩展名，Assets 猜不出 loader；直接解码成 HTMLImageElement。
          const img = new Image()
          img.src = item.url
          await img.decode()
          tex = PIXI.Texture.from(img)
          tex.source.scaleMode = 'nearest'
          textures.set(item.url, tex)
        }
        let node: import('pixi.js').Sprite | import('pixi.js').NineSliceSprite | import('pixi.js').TilingSprite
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
          node = new PIXI.Sprite(tex)
        }
        node.position.set(item.x, item.y)
        node.width = item.w
        node.height = item.h
        node.alpha = item.alpha
        node.roundPixels = true
        app.stage.addChild(node)
      } else if (item.kind === 'text') {
        const fill = rgba(item.color) ?? { color: '#000000', alpha: 1 }
        const text = new PIXI.Text({
          text: item.text,
          style: {
            fontFamily: '"Microsoft YaHei", "Segoe UI", sans-serif',
            fontSize: Math.max(1, item.fontSize * plan.scale),
            fontWeight: item.bold ? 'bold' : 'normal',
            fill: fill.color,
            align: item.align === 'center' ? 'center' : item.align === 'right' ? 'right' : 'left',
          },
        })
        text.alpha = item.alpha * fill.alpha
        const ax = item.align === 'center' ? 0.5 : item.align === 'right' ? 1 : 0
        const ay = item.vAlign === 'middle' ? 0.5 : item.vAlign === 'bottom' ? 1 : 0
        text.anchor.set(ax, ay)
        text.position.set(item.x + item.w * ax, item.y + item.h * ay)
        app.stage.addChild(text)
      } else {
        const g = new PIXI.Graphics()
        if (item.shape === 'ellipse') {
          g.ellipse(item.x + item.w / 2, item.y + item.h / 2, item.w / 2, item.h / 2)
        } else {
          g.rect(item.x, item.y, item.w, item.h)
        }
        const fill = rgba(item.fill)
        const stroke = rgba(item.stroke)
        if (fill) g.fill({ color: fill.color, alpha: fill.alpha * item.alpha })
        if (stroke) {
          g.stroke({
            width: Math.max(1, item.lineSize * plan.scale),
            color: stroke.color,
            alpha: stroke.alpha * item.alpha,
          })
        }
        if (fill || stroke) app.stage.addChild(g)
      }
    }
    app.render()
    view.dataset.rendered = String(Date.now())
    view.dataset.key = plan.key
    view.dataset.items = String(plan.items.length)
    return { ok: true }
  } catch (e) {
    view?.style && (view.style.display = 'none')
    return { ok: false, reason: String(e instanceof Error ? e.message : e) }
  }
}

export function hidePixi(): void {
  const v = view
  if (v) v.style.display = 'none'
}

export async function destroyPixi(): Promise<void> {
  textures.clear()
  view = null
  const a = app
  app = null
  if (a) a.destroy(true, { children: true })
}