/**
 * 过渡预览的纯计算：ease 曲线、单项进度（repeat/yoyo）、颜色插值。
 * FGUI 的 ease 名称（Penner 曲线）；未知名称按 Linear。这里是预览近似，
 * 不保证与官方运行时逐帧一致（运行时 GTween 的 overshoot/period 参数不同）。
 */

export type TimedItem = {
  time: number
  duration: number
  repeat: number
  yoyo: boolean
  ease: (p: number) => number
}

/** 单项总时长；repeat<0 表示无限循环。 */
export function itemSpan(item: TimedItem): number {
  return item.repeat < 0 ? Infinity : item.duration * (item.repeat + 1)
}

/**
 * 单项在 frame 时刻的进度（0..1），未开始返回 null。
 * repeat=0 播一次；repeat=n 再播 n 次；yoyo 每次往返反向。
 */
export function itemProgress(item: TimedItem, frame: number): number | null {
  if (frame < item.time) return null
  if (item.duration <= 0) return 1
  const local = frame - item.time
  const span = itemSpan(item)
  let cycle = 0
  let inCycle = local
  if (span !== Infinity && local >= span) {
    cycle = item.repeat < 0 ? 0 : item.repeat
    inCycle = item.duration
  } else {
    cycle = Math.floor(local / item.duration)
    inCycle = local - cycle * item.duration
  }
  let p = inCycle / item.duration
  if (item.yoyo && cycle % 2 === 1) p = 1 - p
  return item.ease(p)
}

const EASINGS: Record<string, (t: number) => number> = {
  linear: (t) => t,
  sinein: (t) => 1 - Math.cos((t * Math.PI) / 2),
  sineout: (t) => Math.sin((t * Math.PI) / 2),
  sineinout: (t) => (1 - Math.cos(Math.PI * t)) / 2,
  quadin: (t) => t * t,
  quadout: (t) => t * (2 - t),
  quadinout: (t) => (t < 0.5 ? 2 * t * t : -1 + (4 - 2 * t) * t),
  cubicin: (t) => t ** 3,
  cubicout: (t) => 1 + (t - 1) ** 3,
  cubicinout: (t) => (t < 0.5 ? 4 * t ** 3 : 1 + 4 * (t - 1) ** 3),
  quartin: (t) => t ** 4,
  quartout: (t) => 1 - (t - 1) ** 4,
  quartinout: (t) => (t < 0.5 ? 8 * t ** 4 : 1 - 8 * (t - 1) ** 4),
  quintin: (t) => t ** 5,
  quintout: (t) => 1 + (t - 1) ** 5,
  quintinout: (t) => (t < 0.5 ? 16 * t ** 5 : 1 + 16 * (t - 1) ** 5),
  expoin: (t) => (t === 0 ? 0 : 2 ** (10 * (t - 1))),
  expoout: (t) => (t === 1 ? 1 : 1 - 2 ** (-10 * t)),
  expoinout: (t) =>
    t === 0 ? 0 : t === 1 ? 1 : t < 0.5 ? 2 ** (20 * t - 10) / 2 : (2 - 2 ** (-20 * t + 10)) / 2,
  circin: (t) => 1 - Math.sqrt(1 - t * t),
  circout: (t) => Math.sqrt(1 - (t - 1) ** 2),
  circinout: (t) =>
    t < 0.5
      ? (1 - Math.sqrt(1 - 4 * t * t)) / 2
      : (Math.sqrt(1 - (-2 * t + 2) ** 2) + 1) / 2,
  backin: (t) => t * t * (2.70158 * t - 1.70158),
  backout: (t) => 1 + (t - 1) ** 2 * (2.70158 * (t - 1) + 1.70158),
  backinout: (t) =>
    t < 0.5
      ? ((2 * t) ** 2 * (3.5949095 * 2 * t - 2.5949095)) / 2
      : ((2 * t - 2) ** 2 * (3.5949095 * (2 * t - 2) + 2.5949095) + 2) / 2,
  bounceout: (t) => {
    if (t < 1 / 2.75) return 7.5625 * t * t
    if (t < 2 / 2.75) return 7.5625 * (t - 1.5 / 2.75) ** 2 + 0.75
    if (t < 2.5 / 2.75) return 7.5625 * (t - 2.25 / 2.75) ** 2 + 0.9375
    return 7.5625 * (t - 2.625 / 2.75) ** 2 + 0.984375
  },
  bouncein: (t) => 1 - EASINGS.bounceout(1 - t),
  bounceinout: (t) =>
    t < 0.5 ? (1 - EASINGS.bounceout(1 - 2 * t)) / 2 : (1 + EASINGS.bounceout(2 * t - 1)) / 2,
  elasticin: (t) =>
    t === 0
      ? 0
      : t === 1
        ? 1
        : -(2 ** (10 * t - 10)) * Math.sin((t * 10 - 10.75) * ((2 * Math.PI) / 3)),
  elasticout: (t) =>
    t === 0
      ? 0
      : t === 1
        ? 1
        : 2 ** (-10 * t) * Math.sin((t * 10 - 0.75) * ((2 * Math.PI) / 3)) + 1,
  elasticinout: (t) =>
    t === 0
      ? 0
      : t === 1
        ? 1
        : t < 0.5
          ? -(2 ** (20 * t - 10) * Math.sin((20 * t - 11.125) * ((2 * Math.PI) / 4.5))) / 2
          : (2 ** (-20 * t + 10) * Math.sin((20 * t - 11.125) * ((2 * Math.PI) / 4.5))) / 2 + 1,
}

/** 过渡级总帧：repeat>0 时每轮按 end 回绕，播完整轮后停在末帧。 */
export function transitionFrame(raw: number, end: number, total: number): number {
  if (!Number.isFinite(end)) return raw
  if (total !== Infinity && raw >= total) return end
  return raw % end
}

/**
 * 过渡帧率：XML 的 time/duration 按它折算成秒（官方发布缺省 24）。
 * 查看器实时播放和 `?trans=&at=` 定格都必须走同一口径，否则会比官方快 fps/60 倍。
 */
export function transitionFps(fps: number | undefined | null): number {
  const n = Number(fps)
  return Number.isFinite(n) && n > 0 ? n : 24
}

/** 秒 → 过渡帧。 */
export function secondsToFrames(seconds: number, fps: number | undefined | null): number {
  return Math.max(0, Number(seconds) || 0) * transitionFps(fps)
}

export function easeFn(name: string | undefined): (t: number) => number {
  return EASINGS[(name ?? '').toLowerCase()] ?? EASINGS.linear
}

/** 只认 `#RRGGBB`（FGUI 元素 color 的写法）；其他格式返回 null。 */
export function rgb(value: string | undefined): [number, number, number] | null {
  const m = /^#([0-9a-f]{6})$/i.exec((value ?? '').trim())
  if (!m) return null
  const n = parseInt(m[1], 16)
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255]
}

/** 线性插值两个颜色；任一无法解析返回 null。 */
export function mixColor(
  from: string | undefined,
  to: string | undefined,
  p: number,
): string | null {
  const a = rgb(from)
  const b = rgb(to)
  if (!a || !b) return null
  const mix = a.map((v, i) => Math.round(v + (b[i] - v) * p))
  return `#${mix.map((v) => v.toString(16).padStart(2, '0')).join('')}`
}