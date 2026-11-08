/**
 * Graph 多边形 / 正多边形的几何与 XML 值。
 *
 * FGUI 的 `<graph type="polygon">` 用 `points="x0,y0,x1,y1,..."`（相对元素 xy 的
 * 局部坐标）；`<graph type="regular">` 用 `sides` / `startAngle` /
 * `distances="d0,d1,..."`（每个顶点 0..1 的半径倍率）。官方 Unity 的
 * RegularPolygonMesh 以 `min(w,h)/2` 为半径、圆心 `(radius,radius)`，角度从
 * `startAngle` 开始按 2π/sides 递增；distances 缺省/不足时按 1 处理。
 *
 * 这里只放纯函数，Stage 的渲染、命中与 Shell 的面板/上下文菜单共用同一套。
 */

export type GraphPolygon = {
  type: 'polygon' | 'regular'
  /** 局部坐标点对（polygon 为原始 points；regular 为按 distances 算出的外圈顶点）。 */
  points: number[]
  /** regular 的每个顶点半径倍率；polygon 为空数组。 */
  distances: number[]
  sides: number
  startAngle: number
  width: number
  height: number
  centerX: number
  centerY: number
  radius: number
}

/** 画布本地变换矩阵 [a,b,c,d,e,f]，与 CanvasRenderingContext2D.getTransform 一致。 */
export type Mat2D = [number, number, number, number, number, number]

export function numList(raw: string | null | undefined): number[] {
  return String(raw ?? '')
    .split(',')
    .map((v) => v.trim())
    .filter((v) => v !== '')
    .map((v) => Number(v))
    .filter((v) => Number.isFinite(v))
}

export function evenPoints(raw: string | null | undefined): number[] {
  const list = numList(raw)
  return list.length % 2 ? list.slice(0, -1) : list
}

/** 数字写回 XML：最多 4 位小数，去掉尾随 0；非有限值为 0。 */
export function formatNumber(v: number, digits = 4): string {
  if (!Number.isFinite(v)) return '0'
  const s = Number(v.toFixed(digits)).toString()
  return s === '-0' ? '0' : s
}

export function serializePoints(points: number[]): string {
  const out: string[] = []
  for (let i = 0; i + 1 < points.length; i += 2) {
    out.push(formatNumber(points[i] ?? 0, 3), formatNumber(points[i + 1] ?? 0, 3))
  }
  return out.join(',')
}

/** distances 规范成 sides 个 0..1 的值；缺省补 1，多余截断。 */
export function normalizeDistances(raw: string | null | undefined, sides: number): number[] {
  const n = Math.max(1, Math.floor(Number(sides) || 3))
  const vals = numList(raw)
  const out: number[] = []
  for (let i = 0; i < n; i++) out.push(clamp01(vals[i] ?? 1))
  return out
}

/** 全 1 时返回 null（写回时删除属性，保持官方省略习惯）。 */
export function serializeDistances(distances: number[], sides: number): string | null {
  const vals = normalizeDistances(distances.join(','), sides)
  if (vals.every((v) => Math.abs(v - 1) < 1e-6)) return null
  return vals.map((v) => formatNumber(v, 4)).join(',')
}

export function clamp01(v: number): number {
  if (!Number.isFinite(v)) return 0
  return Math.max(0, Math.min(1, v))
}

export function regularSides(raw: string | null | undefined): number {
  const n = Math.round(Number(raw ?? 3))
  return Number.isFinite(n) ? Math.max(3, Math.min(64, n)) : 3
}

export function regularStartAngle(raw: string | null | undefined): number {
  const n = Number(raw ?? 0)
  return Number.isFinite(n) ? n : 0
}

/** 正多边形外圈顶点（局部坐标）。distances 长度不足时由 normalizeDistances 补齐。 */
export function regularVertices(
  width: number,
  height: number,
  sides: number,
  startAngle: number,
  distances: number[],
): number[] {
  const n = Math.max(3, Math.floor(sides) || 3)
  const radius = Math.max(0, Math.min(Number(width) || 0, Number(height) || 0) / 2)
  const centerX = radius
  const centerY = radius
  const ds = normalizeDistances(distances.join(','), n)
  const out: number[] = []
  const delta = (Math.PI * 2) / n
  const start = ((Number(startAngle) || 0) * Math.PI) / 180
  for (let i = 0; i < n; i++) {
    const a = start + delta * i
    const r = radius * ds[i]
    out.push(centerX + Math.cos(a) * r, centerY + Math.sin(a) * r)
  }
  return out
}

/** 从 `<graph>` 属性解析可编辑几何；非 polygon/regular 返回 null。 */
export function graphPolygon(
  attrs: Record<string, string | undefined>,
  width: number,
  height: number,
): GraphPolygon | null {
  const type = String(attrs.type ?? '')
  const w = Math.max(0, Number(width) || 0)
  const h = Math.max(0, Number(height) || 0)
  if (type === 'polygon') {
    const points = evenPoints(attrs.points)
    return {
      type,
      points,
      distances: [],
      sides: 0,
      startAngle: 0,
      width: w,
      height: h,
      centerX: 0,
      centerY: 0,
      radius: 0,
    }
  }
  if (type === 'regular' || type === 'regular_polygon') {
    const sides = regularSides(attrs.sides)
    const startAngle = regularStartAngle(attrs.startAngle)
    const distances = normalizeDistances(attrs.distances, sides)
    const radius = Math.max(0, Math.min(w, h) / 2)
    return {
      type: 'regular',
      points: regularVertices(w, h, sides, startAngle, distances),
      distances,
      sides,
      startAngle,
      width: w,
      height: h,
      centerX: radius,
      centerY: radius,
      radius,
    }
  }
  return null
}

/** 默认多边形：元素矩形四角。用于把无 points 的 graph 切到 polygon 后立即可编辑。 */
export function defaultPolygonPoints(width: number, height: number): number[] {
  const w = Math.max(1, Math.round(Number(width) || 100))
  const h = Math.max(1, Math.round(Number(height) || 100))
  return [0, 0, w, 0, w, h, 0, h]
}

export function transformPoint(m: Mat2D, x: number, y: number): { x: number; y: number } {
  return { x: m[0] * x + m[2] * y + m[4], y: m[1] * x + m[3] * y + m[5] }
}

export function inverseTransformPoint(m: Mat2D, x: number, y: number): { x: number; y: number } {
  const det = m[0] * m[3] - m[1] * m[2]
  if (!Number.isFinite(det) || Math.abs(det) < 1e-9) return { x: 0, y: 0 }
  const dx = x - m[4]
  const dy = y - m[5]
  return {
    x: (m[3] * dx - m[2] * dy) / det,
    y: (-m[1] * dx + m[0] * dy) / det,
  }
}
