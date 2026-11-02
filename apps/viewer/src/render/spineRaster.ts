/**
 * 官方 Unity GPU 光栅器的软件近似（Spine 4.2 region/mesh 附件）。
 *
 * 为什么不用 spine-canvas 的 SkeletonRenderer：
 *  - 默认 drawImages 只画 RegionAttachment；
 *  - triangleRendering 用 Canvas 的 affine drawImage + clip 画三角形，quad 实测
 *    16×16 就有 16px 偏差，复杂骨架更明显。
 *
 * 这里按 Unity GPU 的规则做逐像素三角形光栅化：像素中心采样、重心插值 UV、
 * 双线性纹理过滤、预乘 alpha 的 source-over 合成。与官方 spine-unity 的差异
 * 只剩采样细节（MSAA/纹理过滤）。
 */
import {
  MeshAttachment,
  RegionAttachment,
  type Skeleton,
  type Slot,
} from '@esotericsoftware/spine-canvas'


const imageDataCache = new WeakMap<HTMLImageElement | ImageBitmap, ImageData>()
const pmaDataCache = new WeakMap<HTMLImageElement | ImageBitmap, ImageData>()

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

/** Unity 的 Spine 材质按预乘 alpha 采样；非 PMA 图集也会在导入/采样时预乘。 */
function premultipliedOf(image: HTMLImageElement | ImageBitmap): ImageData | null {
  const hit = pmaDataCache.get(image)
  if (hit) return hit
  const src = pixelsOf(image)
  if (!src) return null
  const out = new ImageData(new Uint8ClampedArray(src.data), src.width, src.height)
  const d = out.data
  for (let i = 0; i < d.length; i += 4) {
    const a = d[i + 3] / 255
    d[i] = d[i] * a
    d[i + 1] = d[i + 1] * a
    d[i + 2] = d[i + 2] * a
  }
  pmaDataCache.set(image, out)
  return out
}

type RGBA = [number, number, number, number]

function colorOf(slot: Slot, attachment: RegionAttachment | MeshAttachment): RGBA {
  const skel = slot.bone.skeleton.color
  const sc = slot.color
  const ac = attachment.color
  return [skel.r * sc.r * ac.r, skel.g * sc.g * ac.g, skel.b * sc.b * ac.b, skel.a * sc.a * ac.a]
}

function sampleBilinear(px: ImageData, u: number, v: number): RGBA {
  return sampleBilinearRaw(px, u, v)
}

function sampleBilinearRaw(px: ImageData, u: number, v: number): RGBA {
  const x = u * px.width - 0.5
  const y = v * px.height - 0.5
  const x0 = Math.floor(x)
  const y0 = Math.floor(y)
  const fx = x - x0
  const fy = y - y0
  const d = px.data
  const W = px.width
  const H = px.height
  const wrap = (v: number, n: number): number => ((v % n) + n) % n
  const at = (xx: number, yy: number, c: number): number => {
    const xa = wrap(xx, W)
    const ya = wrap(yy, H)
    return d[(ya * W + xa) * 4 + c]
  }
  const out: RGBA = [0, 0, 0, 0]
  for (let c = 0; c < 4; c++) {
    const a = at(x0, y0, c)
    const b = at(x0 + 1, y0, c)
    const cc = at(x0, y0 + 1, c)
    const dd = at(x0 + 1, y0 + 1, c)
    out[c] = (a * (1 - fx) + b * fx) * (1 - fy) + (cc * (1 - fx) + dd * fx) * fy
  }
  return out
}

/**
 * 预乘源色用 One / OneMinusSrcAlpha；直通源色用 SrcAlpha / OneMinusSrcAlpha。
 * 两者在纹理内部等价，但在双线性过滤出的半透明边缘上不同——官方是前者。
 */
function blendPixel(
  buf: Uint8ClampedArray,
  idx: number,
  src: RGBA,
  color: RGBA,
  pma: boolean,
) {
  const sa = (src[3] / 255) * color[3]
  if (sa <= 0) return
  const da = buf[idx + 3] / 255
  const oa = sa + da * (1 - sa)
  if (oa <= 0) return
  for (let c = 0; c < 3; c++) {
    const s = (src[c] / 255) * color[c] * (pma ? 1 : sa)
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
  mask: Uint8Array | null,
  W: number,
  H: number,
  xs: number[],
  ys: number[],
  us: number[],
  vs: number[],
  tex: ImageData,
  color: RGBA,
  i0: number,
  i1: number,
  i2: number,
  pma: boolean,
) {
  const x0 = xs[i0]
  const y0 = ys[i0]
  const x1 = xs[i1]
  const y1 = ys[i1]
  const x2 = xs[i2]
  const y2 = ys[i2]
  const area = edge(x0, y0, x1, y1, x2, y2)
  if (Math.abs(area) < 1e-6) return
  const sign = area > 0 ? 1 : -1
  const minX = Math.max(0, Math.floor(Math.min(x0, x1, x2)))
  const maxX = Math.min(W - 1, Math.ceil(Math.max(x0, x1, x2)))
  const minY = Math.max(0, Math.floor(Math.min(y0, y1, y2)))
  const maxY = Math.min(H - 1, Math.ceil(Math.max(y0, y1, y2)))
  const u0 = us[i0]
  const v0 = vs[i0]
  const u1 = us[i1]
  const v1 = vs[i1]
  const u2 = us[i2]
  const v2 = vs[i2]
  const inv = 1 / Math.abs(area)
  for (let py = minY; py <= maxY; py++) {
    for (let px = minX; px <= maxX; px++) {
      const cx = px + 0.5
      const cy = py + 0.5
      const w0 = edge(x1, y1, x2, y2, cx, cy) * sign
      const w1 = edge(x2, y2, x0, y0, cx, cy) * sign
      const w2 = edge(x0, y0, x1, y1, cx, cy) * sign
      if (w0 < 0 || w1 < 0 || w2 < 0) continue
      const b0 = w0 * inv
      const b1 = w1 * inv
      const b2 = w2 * inv
      const u = u0 * b0 + u1 * b1 + u2 * b2
      const v = v0 * b0 + v1 * b1 + v2 * b2
      const p = py * W + px
      if (mask) {
        if (mask[p]) continue
        mask[p] = 1
      }
      blendPixel(buf, p * 4, sampleBilinear(tex, u, v), color, pma)
    }
  }
}

/**
 * 把已更新 world transform 的 skeleton 软件光栅化到 ctx。
 * 返回值只用于调试（画了多少附件/三角形）。
 */
export function drawSpineSoftware(
  ctx: CanvasRenderingContext2D,
  skeleton: Skeleton,
  width: number,
  height: number,
  pma = true,
  supersample = 1,
  texturePremult = pma,
  backdrop: ImageData | null = null,
  autoPagePma = false,
): { attachments: number; triangles: number; image: ImageData } {
  const ss = Math.max(1, Math.min(4, Math.floor(supersample)))
  const W = Math.max(1, Math.round(width * ss))
  const H = Math.max(1, Math.round(height * ss))
  const canvas = document.createElement('canvas')
  canvas.width = W
  canvas.height = H
  const off = canvas.getContext('2d')
  if (!off) return { attachments: 0, triangles: 0, image: new ImageData(W, H) }
  const out = off.createImageData(W, H)
  const buf = out.data
  if (backdrop && backdrop.width === W && backdrop.height === H) buf.set(backdrop.data)
  let attachments = 0
  let triangles = 0

  for (const slot of skeleton.drawOrder) {
    if (!slot.bone.active) continue
    const attachment = slot.getAttachment()
    if (!(attachment instanceof RegionAttachment) && !(attachment instanceof MeshAttachment)) continue
    const region = attachment.region as any
    if (!region) continue
    // Spine 4.0: TextureAtlasRegion -> page.texture；4.2 直接 region.texture。
    const texture = region.page?.texture ?? region.texture
    const image = texture.getImage() as HTMLImageElement | ImageBitmap
    const pagePma = Boolean((region as any).page?.pma)
    const tex = texturePremult || (autoPagePma && pagePma) ? premultipliedOf(image) : pixelsOf(image)
    if (!tex) continue
    const color = colorOf(slot, attachment)
    if (color[3] <= 0) continue

    let xs: number[] = []
    let ys: number[] = []
    let us: number[] = []
    let vs: number[] = []
    let tris: number[] = []
    if (attachment instanceof RegionAttachment) {
      const verts = new Array(8).fill(0)
      // Spine 4.0 的 RegionAttachment 取 Bone；4.2 取 Slot。
      attachment.computeWorldVertices(slot.bone, verts, 0, 2)
      for (let i = 0; i < 4; i++) {
        xs.push(verts[i * 2] * ss)
        ys.push(verts[i * 2 + 1] * ss)
      }
      const uvArr = Array.from(attachment.uvs as ArrayLike<number>)
      us = uvArr.filter((_, i) => i % 2 === 0)
      vs = uvArr.filter((_, i) => i % 2 === 1)
      tris = [0, 1, 2, 2, 3, 0]
    } else {
      const mesh = attachment
      const count = mesh.worldVerticesLength / 2
      const verts = new Array(mesh.worldVerticesLength).fill(0)
      mesh.computeWorldVertices(slot, 0, mesh.worldVerticesLength, verts, 0, 2)
      for (let i = 0; i < count; i++) {
        xs.push(verts[i * 2] * ss)
        ys.push(verts[i * 2 + 1] * ss)
      }
      const uvArr = Array.from(mesh.uvs as ArrayLike<number>)
      us = uvArr.filter((_, i) => i % 2 === 0)
      vs = uvArr.filter((_, i) => i % 2 === 1)
      tris = Array.from(mesh.triangles as ArrayLike<number>)
    }
    // region 是一个凸 quad：用 mask 避免对角线两侧重复混合；mesh 的重叠是语义的一部分。
    const mask = attachment instanceof RegionAttachment ? new Uint8Array(W * H) : null
    for (let i = 0; i < tris.length; i += 3) {
      rasterTriangle(
        buf,
        mask,
        W,
        H,
        xs,
        ys,
        us,
        vs,
        tex,
        color,
        tris[i],
        tris[i + 1],
        tris[i + 2],
        pma,
      )
      triangles++
    }
    attachments++
  }

  off.putImageData(out, 0, 0)
  ctx.drawImage(canvas, 0, 0, width, height)
  return { attachments, triangles, image: out }
}