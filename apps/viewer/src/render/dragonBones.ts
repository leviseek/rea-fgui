/**
 * DragonBones 4.0/5.5 的轻量渲染：JSON image / mesh display + bone 帧。
 *
 * 坐标系沿用 DragonBones 的 Y-down；image 原点在纹理中心，mesh 顶点在 bone/slot
 * 局部坐标。mesh 用软件三角形光栅器（像素中心 + 双线性 + straight-alpha source-over），
 * 与官方 GPU 的差异只剩边缘 AA；IK/constraint 仍未接。
 */
export interface DragonTex {
  imagePath: string
  sub: Map<string, { x: number; y: number; w: number; h: number; fx: number; fy: number }>
}

type SubTex = { x: number; y: number; w: number; h: number; fx: number; fy: number }
type Mat = { a: number; b: number; c: number; d: number; tx: number; ty: number }

function id(): Mat { return { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 } }
function mul(p: Mat, l: Mat): Mat {
  return {
    a: p.a * l.a + p.c * l.b,
    b: p.b * l.a + p.d * l.b,
    c: p.a * l.c + p.c * l.d,
    d: p.b * l.c + p.d * l.d,
    tx: p.a * l.tx + p.c * l.ty + p.tx,
    ty: p.b * l.tx + p.d * l.ty + p.ty,
  }
}
function local(t: any): Mat {
  const x = Number(t?.x ?? 0), y = Number(t?.y ?? 0)
  const sx = Number(t?.scX ?? 1), sy = Number(t?.scY ?? 1)
  const skX = (Number(t?.skX ?? 0) * Math.PI) / 180
  const skY = (Number(t?.skY ?? 0) * Math.PI) / 180
  return { a: Math.cos(skY) * sx, b: Math.sin(skY) * sx, c: -Math.sin(skX) * sy, d: Math.cos(skX) * sy, tx: x, ty: y }
}

type AnimTransform = { x?: number; y?: number; skX?: number; skY?: number; scX?: number; scY?: number }

function pickTimelineFrame(frames: any[], target: number): any | null {
  if (!Array.isArray(frames) || !frames.length) return null
  let acc = 0
  for (const f of frames) {
    const dur = Number(f.duration ?? 0)
    if (target < acc + dur || (dur === 0 && target >= acc)) return f
    acc += dur
  }
  return frames[frames.length - 1] ?? null
}

type AnimTransform5 = AnimTransform & { absolute?: boolean }

function boneFrameValue(anim: any, bone: any, target: number): AnimTransform5 | null {
  const timeline = (anim?.bone ?? []).find((t: any) => t.name === bone.name)
  if (!timeline) return null
  // DragonBones 5.5：translate/rotate/scale 分时间轴，值是局部变换的绝对值。
  if (timeline.translateFrame?.length || timeline.rotateFrame?.length || timeline.scaleFrame?.length) {
    const out: AnimTransform5 = { absolute: true }
    const tf = pickTimelineFrame(timeline.translateFrame, target)
    if (tf) {
      out.x = Number(tf.x ?? 0)
      out.y = Number(tf.y ?? 0)
    }
    const rf = pickTimelineFrame(timeline.rotateFrame, target)
    if (rf) {
      const deg = (Number(rf.rotate ?? 0) * 180) / Math.PI
      out.skX = deg + (Number(rf.skew ?? 0) * 180) / Math.PI
      out.skY = deg
    }
    const sf = pickTimelineFrame(timeline.scaleFrame, target)
    if (sf) {
      out.scX = Number(sf.x ?? 1)
      out.scY = Number(sf.y ?? 1)
    }
    return out
  }
  const frames = timeline.frame
  if (!Array.isArray(frames) || !frames.length) return null
  let acc = 0
  for (const f of frames) {
    const dur = Number(f.duration ?? 0)
    const t = f.transform ?? {}
    // 4.x 的 bone 帧 transform 是对 setup 的增量；只取目标所在帧，
    // 未写的字段保持 setup（不是沿用上一帧）。
    if (target < acc + dur || (dur === 0 && target >= acc)) {
      const value: AnimTransform5 = {}
      for (const k of ['x', 'y', 'skX', 'skY', 'scX', 'scY'] as const) {
        if (t[k] !== undefined) value[k] = Number(t[k])
      }
      return value
    }
    acc += dur
  }
  return null
}

/** FFD/deform 帧：返回每个顶点相对 setup 的偏移（长度 = 顶点数×2）。 */
function ffdOffsets(anim: any, slotName: string, target: number, count: number): number[] | null {
  const defs = [...(anim?.ffd ?? []), ...(anim?.deform ?? [])]
  const def = defs.find((d: any) => d.slot === slotName || d.name === slotName)
  if (!def?.frame?.length) return null
  let acc = 0
  for (const f of def.frame) {
    const dur = Number(f.duration ?? 0)
    if (target < acc + dur || (dur === 0 && target >= acc)) {
      const v = f.vertices ?? f.offset
      if (!Array.isArray(v)) return null
      const out = new Array(count * 2).fill(0)
      for (let i = 0; i < Math.min(out.length, v.length); i++) out[i] = Number(v[i]) || 0
      return out
    }
    acc += dur
  }
  return null
}

const imageDataCache = new WeakMap<HTMLImageElement | ImageBitmap, ImageData>()

function pixelsOf(image: HTMLImageElement | ImageBitmap): ImageData | null {
  const hit = imageDataCache.get(image)
  if (hit) return hit
  const w = (image as HTMLImageElement).naturalWidth || image.width
  const h = (image as HTMLImageElement).naturalHeight || image.height
  if (!w || !h) return null
  const c = document.createElement('canvas')
  c.width = w
  c.height = h
  const ctx = c.getContext('2d', { willReadFrequently: true })
  if (!ctx) return null
  ctx.drawImage(image as CanvasImageSource, 0, 0)
  const data = ctx.getImageData(0, 0, w, h)
  imageDataCache.set(image, data)
  return data
}

/** 在 atlas 子矩形内做双线性采样，避免采到相邻图集块。 */
function sampleAtlas(tex: ImageData, u: number, v: number, sub: SubTex): [number, number, number, number] {
  const W = tex.width
  const H = tex.height
  const minX = Math.max(0, Math.floor(sub.x))
  const maxX = Math.min(W - 1, Math.ceil(sub.x + sub.w) - 1)
  const minY = Math.max(0, Math.floor(sub.y))
  const maxY = Math.min(H - 1, Math.ceil(sub.y + sub.h) - 1)
  const x = Math.min(maxX, Math.max(minX, sub.x + u * sub.w - 0.5))
  const y = Math.min(maxY, Math.max(minY, sub.y + v * sub.h - 0.5))
  const x0 = Math.floor(x)
  const y0 = Math.floor(y)
  const fx = x - x0
  const fy = y - y0
  const at = (xx: number, yy: number, c: number): number => {
    const xa = Math.min(maxX, Math.max(minX, xx))
    const ya = Math.min(maxY, Math.max(minY, yy))
    return tex.data[(ya * W + xa) * 4 + c]
  }
  const out: [number, number, number, number] = [0, 0, 0, 0]
  for (let c = 0; c < 4; c++) {
    const a = at(x0, y0, c)
    const b = at(x0 + 1, y0, c)
    const cc = at(x0, y0 + 1, c)
    const dd = at(x0 + 1, y0 + 1, c)
    out[c] = (a * (1 - fx) + b * fx) * (1 - fy) + (cc * (1 - fx) + dd * fx) * fy
  }
  return out
}

function blendPixel(buf: Uint8ClampedArray, idx: number, src: [number, number, number, number], alpha: number): void {
  const sa = (src[3] / 255) * alpha
  if (sa <= 0) return
  const da = buf[idx + 3] / 255
  const oa = sa + da * (1 - sa)
  if (oa <= 0) return
  for (let c = 0; c < 3; c++) {
    const s = (src[c] / 255) * sa
    const d = (buf[idx + c] / 255) * da * (1 - sa)
    buf[idx + c] = ((s + d) / oa) * 255
  }
  buf[idx + 3] = oa * 255
}

function edge(ax: number, ay: number, bx: number, by: number, px: number, py: number): number {
  return (px - ax) * (by - ay) - (py - ay) * (bx - ax)
}

function rasterTriangle(
  buf: Uint8ClampedArray,
  W: number,
  H: number,
  xs: number[],
  ys: number[],
  us: number[],
  vs: number[],
  tex: ImageData,
  sub: SubTex,
  alpha: number,
  i0: number,
  i1: number,
  i2: number,
): void {
  const x0 = xs[i0], y0 = ys[i0]
  const x1 = xs[i1], y1 = ys[i1]
  const x2 = xs[i2], y2 = ys[i2]
  const area = edge(x0, y0, x1, y1, x2, y2)
  if (Math.abs(area) < 1e-6) return
  const sign = area > 0 ? 1 : -1
  const minX = Math.max(0, Math.floor(Math.min(x0, x1, x2)))
  const maxX = Math.min(W - 1, Math.ceil(Math.max(x0, x1, x2)))
  const minY = Math.max(0, Math.floor(Math.min(y0, y1, y2)))
  const maxY = Math.min(H - 1, Math.ceil(Math.max(y0, y1, y2)))
  const u0 = us[i0], v0 = vs[i0]
  const u1 = us[i1], v1 = vs[i1]
  const u2 = us[i2], v2 = vs[i2]
  const inv = 1 / Math.abs(area)
  for (let py = minY; py <= maxY; py++) {
    for (let px = minX; px <= maxX; px++) {
      const cx = px + 0.5
      const cy = py + 0.5
      const w0 = edge(x1, y1, x2, y2, cx, cy) * sign
      const w1 = edge(x2, y2, x0, y0, cx, cy) * sign
      const w2 = edge(x0, y0, x1, y1, cx, cy) * sign
      if (w0 < 0 || w1 < 0 || w2 < 0) continue
      const b0 = w0 * inv, b1 = w1 * inv, b2 = w2 * inv
      const u = u0 * b0 + u1 * b1 + u2 * b2
      const v = v0 * b0 + v1 * b1 + v2 * b2
      blendPixel(buf, (py * W + px) * 4, sampleAtlas(tex, u, v, sub), alpha)
    }
  }
}

function meshWorldVertices(
  d: any,
  boneMats: Mat[],
  bonesByName: Map<string, Mat>,
  boneIndex: Map<string, number>,
  slot: any,
  ffd: number[] | null,
): { xs: number[]; ys: number[] } {
  const verts = Array.isArray(d.vertices) ? d.vertices : []
  const count = Math.floor(verts.length / 2)
  const xs: number[] = []
  const ys: number[] = []
  const weights = Array.isArray(d.weights) ? d.weights : null
  const dt = d.transform && Object.keys(d.transform).length ? local(d.transform) : id()
  if (weights && weights.length) {
    let wi = 0
    for (let i = 0; i < count; i++) {
      const n = Math.max(0, Math.floor(Number(weights[wi++] ?? 0)))
      let x = 0, y = 0
      for (let j = 0; j < n; j++) {
        const bi = Math.floor(Number(weights[wi++] ?? 0))
        const w = Number(weights[wi++] ?? 0)
        const ox = Number(weights[wi++] ?? 0)
        const oy = Number(weights[wi++] ?? 0)
        const m = boneMats[bi] ?? id()
        x += w * (m.a * ox + m.c * oy + m.tx)
        y += w * (m.b * ox + m.d * oy + m.ty)
      }
      xs.push(x)
      ys.push(y)
    }
    return { xs, ys }
  }
  const bm = bonesByName.get(String(slot?.parent ?? '')) ??
    boneMats[boneIndex.get(String(slot?.parent ?? '')) ?? -1] ?? id()
  for (let i = 0; i < count; i++) {
    let x = Number(verts[i * 2] ?? 0)
    let y = Number(verts[i * 2 + 1] ?? 0)
    if (ffd) {
      x += ffd[i * 2] ?? 0
      y += ffd[i * 2 + 1] ?? 0
    }
    const lx = dt.a * x + dt.c * y + dt.tx
    const ly = dt.b * x + dt.d * y + dt.ty
    xs.push(bm.a * lx + bm.c * ly + bm.tx)
    ys.push(bm.b * lx + bm.d * ly + bm.ty)
  }
  return { xs, ys }
}

function drawMesh(
  ctx: CanvasRenderingContext2D,
  d: any,
  sub: SubTex,
  image: HTMLImageElement,
  xs: number[],
  ys: number[],
): boolean {
  const tex = pixelsOf(image)
  if (!tex || !xs.length) return false
  const uvs = Array.isArray(d.uvs) ? d.uvs : []
  const tris = Array.isArray(d.triangles) ? d.triangles : []
  if (uvs.length < xs.length * 2 || tris.length < 3) return false
  const minX = Math.floor(Math.min(...xs))
  const maxX = Math.ceil(Math.max(...xs))
  const minY = Math.floor(Math.min(...ys))
  const maxY = Math.ceil(Math.max(...ys))
  const W = maxX - minX + 1
  const H = maxY - minY + 1
  if (W <= 0 || H <= 0 || W > 8192 || H > 8192) return false
  const off = document.createElement('canvas')
  off.width = W
  off.height = H
  const octx = off.getContext('2d')
  if (!octx) return false
  const out = octx.createImageData(W, H)
  const buf = out.data
  const sx = xs.map((v) => v - minX)
  const sy = ys.map((v) => v - minY)
  const us: number[] = []
  const vs: number[] = []
  for (let i = 0; i < xs.length; i++) {
    us.push(Number(uvs[i * 2] ?? 0))
    vs.push(Number(uvs[i * 2 + 1] ?? 0))
  }
  for (let i = 0; i + 2 < tris.length; i += 3) {
    rasterTriangle(buf, W, H, sx, sy, us, vs, tex, sub, ctx.globalAlpha, tris[i], tris[i + 1], tris[i + 2])
  }
  octx.putImageData(out, 0, 0)
  const alpha = ctx.globalAlpha
  ctx.save()
  ctx.globalAlpha = 1
  ctx.drawImage(off, minX, minY)
  ctx.restore()
  ctx.globalAlpha = alpha
  return true
}

/** 动画 slot.displayFrame 在目标帧的 displayIndex；-1 = 隐藏；null = 无时间轴。 */
function slotDisplayIndex(anim: any, slotName: string, target: number): number | null {
  const timeline = (anim?.slot ?? []).find((t: any) => t.name === slotName)
  const frames = timeline?.displayFrame
  if (!Array.isArray(frames) || !frames.length) return null
  let acc = 0
  for (const f of frames) {
    const dur = Number(f.duration ?? 0)
    if (target < acc + dur || (dur === 0 && target >= acc)) {
      return f.value === undefined ? 0 : Number(f.value)
    }
    acc += dur
  }
  for (let i = frames.length - 1; i >= 0; i--) {
    if (frames[i].value !== undefined) return Number(frames[i].value)
  }
  return null
}

export function drawDragonBones(
  ctx: CanvasRenderingContext2D,
  ske: any,
  tex: DragonTex,
  image: HTMLImageElement,
  x: number,
  y: number,
  animationName = '',
  frame = 0,
  scaleX = 1,
  scaleY = 1,
  anchorX = 0,
  anchorY = 0,
): void {
  const arm = ske?.armature?.[0]
  if (!arm) return
  const boneList = arm.bone ?? []
  const bones = new Map<string, Mat>()
  const boneMats: Mat[] = new Array(boneList.length)
  const boneIndex = new Map<string, number>()
  boneList.forEach((b: any, i: number) => boneIndex.set(String(b.name ?? ''), i))
  const anim = animationName ? (arm.animation ?? []).find((a: any) => a.name === animationName) : null
  // 官方 GLoader3D 的 frame 是播放到的帧号；到 duration 时钳到最后一个可播放帧
  // （duration=5 的 5 帧动画，frame=5 等价于 frame=4，而不是 displayIndex=-1 的末态）。
  if (anim) {
    const dur = Number(anim.duration ?? 0)
    if (dur > 0 && frame >= dur) frame = dur - 1
  }
  // JSON 顺序通常父先子后；最多迭代到稳定，避免手工排序。
  for (let pass = 0; pass < boneList.length + 1; pass++) {
    let changed = false
    for (let bi = 0; bi < boneList.length; bi++) {
      const b = boneList[bi]
      if (bones.has(b.name)) continue
      const parent = b.parent ? bones.get(b.parent) : id()
      if (parent) {
        const t = { ...(b.transform ?? {}) }
        if (anim) {
          const f = boneFrameValue(anim, b, frame)
          if (f) {
            for (const k of ['x', 'y', 'skX', 'skY', 'scX', 'scY'] as const) {
              if (f[k] === undefined) continue
              if (f.absolute) t[k] = Number(f[k])
              else t[k] = Number(t[k] ?? (k === 'scX' || k === 'scY' ? 1 : 0)) + Number(f[k])
            }
          }
        }
        const m = mul(parent, local(t))
        bones.set(b.name, m)
        boneMats[bi] = m
        changed = true
      }
    }
    if (!changed) break
  }
  for (let i = 0; i < boneMats.length; i++) if (!boneMats[i]) boneMats[i] = id()

  const skin = arm.skin?.[0]
  const displays = new Map<string, any[]>()
  for (const s of skin?.slot ?? []) {
    displays.set(s.name, Array.isArray(s.display) ? s.display : [])
  }
  const slots = (arm.slot ?? []).slice().sort((a: any, b: any) => (a.z ?? 0) - (b.z ?? 0))
  ctx.save()
  ctx.translate(x, y)
  ctx.scale(scaleX, scaleY)
  // 官方 GLoader3D.SetDragonBones：localPosition=(anchor.x,-anchor.y)（Unity y-up），
  // FairyGUI 屏幕 y-down 等价于 +anchor.y；anchor 是 DragonBones 原点在 loader 内的偏移。
  ctx.translate(anchorX, anchorY)
  for (const s of slots) {
    const list = displays.get(s.name) ?? []
    let displayIndex = Number(s.displayIndex ?? 0)
    if (anim) {
      const animated = slotDisplayIndex(anim, String(s.name ?? ''), frame)
      if (animated !== null) displayIndex = animated
    }
    if (displayIndex < 0) continue
    const d = list[displayIndex]
    if (!d) continue
    const sub = tex.sub.get(String(d.path ?? d.name ?? '').split('/').pop() ?? '')
    if (!sub) continue
    if (d.type === 'mesh' || Array.isArray(d.vertices)) {
      const ffd = anim ? ffdOffsets(anim, String(s.name ?? ''), frame, Math.floor((d.vertices?.length ?? 0) / 2)) : null
      const { xs, ys } = meshWorldVertices(d, boneMats, bones, boneIndex, s, ffd)
      drawMesh(ctx, d, sub, image, xs, ys)
      continue
    }
    const bm = bones.get(s.parent) ?? id()
    const dm = mul(bm, local(d.transform))
    ctx.save()
    ctx.transform(dm.a, dm.b, dm.c, dm.d, dm.tx, dm.ty)
    ctx.drawImage(image, sub.x, sub.y, sub.w, sub.h, -sub.w / 2, -sub.h / 2, sub.w, sub.h)
    ctx.restore()
  }
  ctx.restore()
}

export function parseDragonTex(json: any): DragonTex {
  const sub = new Map<string, SubTex>()
  for (const s of json?.SubTexture ?? []) {
    sub.set(s.name, {
      x: Number(s.x ?? 0),
      y: Number(s.y ?? 0),
      w: Number(s.width ?? 0),
      h: Number(s.height ?? 0),
      fx: Number(s.frameX ?? 0),
      fy: Number(s.frameY ?? 0),
    })
  }
  return { imagePath: String(json?.imagePath ?? ''), sub }
}
