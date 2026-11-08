/**
 * 交互 overlay：选中框、缩放手柄、拖拽/缩放预览、对齐参考线、框选。
 *
 * 从 Stage.vue 抽出；调用方负责重建 canvas 尺寸、flat 模式与 pointer 状态，这里只画。
 * 坐标约定：`scene` 与 rect 都是**画布设备像素**；拖拽的 dx/dy 是 CSS 像素。
 */

export type OverlayRect = { x: number; y: number; w: number; h: number }

export type OverlaySceneItem = OverlayRect & { id: string; depth?: number }

export type OverlayDrag = {
  targets: OverlayRect[]
  /** CSS 像素的指针位移 */
  dx: number
  dy: number
  /** 吸附后的设计单位增量 */
  snapDx: number
  snapDy: number
  /** 组件设计宽度（CSS→设计单位） */
  cw: number
  cssWidth: number
  guideX: number | null
  guideY: number | null
}

export type OverlayResize = {
  multi: boolean
  /** 多选时每个目标缩放后的矩形（设计单位） */
  out: OverlayRect[]
  px: number
  py: number
  pw: number
  ph: number
  cw: number
}

export type OverlayMarquee = { x0: number; y0: number; x1: number; y1: number }

/** Graph 顶点编辑：顶点是画布设备像素，index 为当前顶点点，locked 为“锁定形状”。 */
export type OverlayPolygon = {
  vertices: { x: number; y: number }[]
  index: number
  locked: boolean
  type: 'polygon' | 'regular'
}

/** 文档网格：step 是画布设备像素；亮度由官方 CanvasSettings.gridColor 换算。 */
export type OverlayGrid = { step: number; color: string }

export type OverlayOptions = {
  width: number
  height: number
  clientWidth: number
  /** 设备像素的线宽 */
  lw: number
  scene: OverlaySceneItem[]
  grid: OverlayGrid | null
  selectedIds: string[]
  singleRect: OverlayRect | null
  multiRect: OverlayRect | null
  drag: OverlayDrag | null
  resize: OverlayResize | null
  marquee: OverlayMarquee | null
  polygon: OverlayPolygon | null
}

function drawHandles(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  points: (x: number, y: number, w: number, h: number) => [string, number, number][],
): void {
  const s = 7
  ctx.save()
  ctx.fillStyle = '#ffffff'
  ctx.strokeStyle = '#5b9dff'
  ctx.lineWidth = 2
  for (const [, hx, hy] of points(x, y, w, h)) {
    ctx.fillRect(hx - s / 2, hy - s / 2, s, s)
    ctx.strokeRect(hx - s / 2, hy - s / 2, s, s)
  }
  ctx.restore()
}

export function drawEditorOverlay(
  ctx: CanvasRenderingContext2D,
  handlePoints: (x: number, y: number, w: number, h: number) => [string, number, number][],
  o: OverlayOptions,
): void {
  const { width, height, lw, scene, selectedIds } = o
  // 网格先画，选中框/参考线盖在上面；step 太小时不画，避免糊成一片。
  if (o.grid && o.grid.step >= 4) {
    const step = o.grid.step
    ctx.save()
    ctx.strokeStyle = o.grid.color
    ctx.lineWidth = 1
    ctx.beginPath()
    for (let x = 0; x <= width; x += step) {
      const px = Math.round(x) + 0.5
      ctx.moveTo(px, 0)
      ctx.lineTo(px, height)
    }
    for (let y = 0; y <= height; y += step) {
      const py = Math.round(y) + 0.5
      ctx.moveTo(0, py)
      ctx.lineTo(width, py)
    }
    ctx.stroke()
    ctx.restore()
  }

  selectedIds.forEach((id, i) => {
    const sel =
      scene.find((s) => s.id === id && s.depth === 0) ?? scene.find((s) => s.id === id)
    if (!sel) return
    ctx.lineWidth = i === selectedIds.length - 1 ? lw + 1 : lw
    ctx.strokeStyle = i === selectedIds.length - 1 ? '#5b9dff' : 'rgba(91,157,255,0.55)'
    ctx.strokeRect(sel.x + 0.5, sel.y + 0.5, Math.max(0, sel.w - 1), Math.max(0, sel.h - 1))
  })

  if (!o.drag && !o.resize && !o.polygon) {
    const rect = o.singleRect ?? o.multiRect
    if (rect) drawHandles(ctx, rect.x, rect.y, rect.w, rect.h, handlePoints)
  }

  if (o.polygon) {
    const p = o.polygon
    ctx.save()
    // 顶点连线只做定位辅助；选中框仍是元素矩形。
    if (p.vertices.length > 1) {
      ctx.beginPath()
      p.vertices.forEach((v, i) => (i ? ctx.lineTo(v.x, v.y) : ctx.moveTo(v.x, v.y)))
      ctx.closePath()
      ctx.strokeStyle = p.locked ? 'rgba(255,176,32,0.75)' : 'rgba(91,157,255,0.55)'
      ctx.lineWidth = Math.max(1, lw - 1)
      ctx.setLineDash([4, 3])
      ctx.stroke()
      ctx.setLineDash([])
    }
    const s = Math.max(7, lw + 5)
    p.vertices.forEach((v, i) => {
      const on = i === p.index
      ctx.beginPath()
      ctx.rect(v.x - s / 2, v.y - s / 2, s, s)
      ctx.fillStyle = on ? '#ffb020' : '#ffffff'
      ctx.fill()
      ctx.strokeStyle = on ? '#7a4a00' : '#5b9dff'
      ctx.lineWidth = 2
      ctx.stroke()
    })
    ctx.restore()
  }

  if (o.drag) {
    const d = o.drag
    const dev = width / Math.max(1, d.cw)
    const k = d.cw / Math.max(1, d.cssWidth)
    const dx = d.dx * k + d.snapDx
    const dy = d.dy * k + d.snapDy
    ctx.save()
    ctx.setLineDash([6, 4])
    ctx.lineWidth = lw
    ctx.strokeStyle = '#d8d8e0'
    for (const t of d.targets) {
      ctx.strokeRect((t.x + dx) * dev, (t.y + dy) * dev, t.w * dev, t.h * dev)
    }
    // 对齐参考线（单选/多选并集）
    ctx.setLineDash([4, 4])
    ctx.strokeStyle = '#ff7a7a'
    if (d.guideX !== null) {
      const gx = d.guideX * dev
      ctx.beginPath()
      ctx.moveTo(gx, 0)
      ctx.lineTo(gx, height)
      ctx.stroke()
    }
    if (d.guideY !== null) {
      const gy = d.guideY * dev
      ctx.beginPath()
      ctx.moveTo(0, gy)
      ctx.lineTo(width, gy)
      ctx.stroke()
    }
    ctx.restore()
  }

  if (o.resize) {
    const r = o.resize
    const dev = width / Math.max(1, r.cw)
    const x = r.px * dev
    const y = r.py * dev
    const w = r.pw * dev
    const h = r.ph * dev
    ctx.save()
    ctx.setLineDash([6, 4])
    ctx.lineWidth = lw
    ctx.strokeStyle = '#d8d8e0'
    if (r.multi) {
      for (const t of r.out) ctx.strokeRect(t.x * dev, t.y * dev, t.w * dev, t.h * dev)
    } else {
      ctx.strokeRect(x, y, w, h)
    }
    ctx.restore()
    drawHandles(ctx, x, y, w, h, handlePoints)
  }

  if (o.marquee) {
    const m = o.marquee
    const x = Math.min(m.x0, m.x1)
    const y = Math.min(m.y0, m.y1)
    const w = Math.abs(m.x1 - m.x0)
    const h = Math.abs(m.y1 - m.y0)
    ctx.save()
    ctx.fillStyle = 'rgba(91,157,255,0.08)'
    ctx.fillRect(x, y, w, h)
    ctx.strokeStyle = '#5b9dff'
    ctx.lineWidth = lw
    ctx.setLineDash([4, 4])
    ctx.strokeRect(x + 0.5, y + 0.5, w, h)
    ctx.restore()
  }
}