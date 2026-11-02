/**
 * DragonBones 4.0 setup-pose 最小渲染：只支持 JSON 的 image display（无 mesh/deform）。
 * 坐标系沿用 DragonBones 的 Y-down；image 原点在纹理中心，slot 按 z 升序绘制。
 */
export interface DragonTex {
  imagePath: string
  sub: Map<string, { x: number; y: number; w: number; h: number; fx: number; fy: number }>
}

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

function boneFrameValue(anim: any, bone: any, target: number): AnimTransform | null {
  const timeline = (anim?.bone ?? []).find((t: any) => t.name === bone.name)
  if (!timeline?.frame?.length) return null
  const frames = timeline.frame
  let acc = 0
  for (let i = 0; i < frames.length; i++) {
    const f = frames[i]
    const dur = Number(f.duration ?? 0)
    const t = f.transform ?? {}
    // DragonBones 4.0 的 bone 帧 transform 是对 setup 的增量；只取目标所在帧，
    // 未写的字段保持 setup（不是沿用上一帧）。
    if (target < acc + dur || (dur === 0 && target >= acc)) {
      const value: AnimTransform = {}
      for (const k of ['x', 'y', 'skX', 'skY', 'scX', 'scY'] as const) {
        if (t[k] !== undefined) value[k] = Number(t[k])
      }
      return value
    }
    acc += dur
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
): void {
  const arm = ske?.armature?.[0]
  if (!arm) return
  const bones = new Map<string, Mat>()
  const boneList = arm.bone ?? []
  const anim = animationName ? (arm.animation ?? []).find((a: any) => a.name === animationName) : null
  // JSON 顺序通常父先子后；最多迭代到稳定，避免手工排序。
  for (let pass = 0; pass < boneList.length + 1; pass++) {
    let changed = false
    for (const b of boneList) {
      if (bones.has(b.name)) continue
      const parent = b.parent ? bones.get(b.parent) : id()
      if (parent) {
        const t = { ...(b.transform ?? {}) }
        if (anim) {
          const f = boneFrameValue(anim, b, frame)
          if (f) {
            for (const k of ['x', 'y', 'skX', 'skY', 'scX', 'scY'] as const) {
              if (f[k] !== undefined) t[k] = Number(t[k] ?? (k === 'scX' || k === 'scY' ? 1 : 0)) + Number(f[k])
            }
          }
        }
        bones.set(b.name, mul(parent, local(t)))
        changed = true
      }
    }
    if (!changed) break
  }
  const skin = arm.skin?.[0]
  const displays = new Map<string, any>()
  for (const s of skin?.slot ?? []) {
    const d = s.display?.find((it: any) => it?.type === 'image' && it.name)
    if (d) displays.set(s.name, d)
  }
  const slots = (arm.slot ?? []).slice().sort((a: any, b: any) => (a.z ?? 0) - (b.z ?? 0))
  ctx.save()
  ctx.translate(x, y)
  for (const s of slots) {
    const d = displays.get(s.name)
    if (!d) continue
    const sub = tex.sub.get(d.name)
    if (!sub) continue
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
  const sub = new Map<string, { x: number; y: number; w: number; h: number; fx: number; fy: number }>()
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
