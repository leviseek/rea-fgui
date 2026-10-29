// FGUI 数值/颜色解析与 9grid 绘制：从 Stage.vue 抽出的纯函数。

export function colorSpec(c?: string): { rgb: string; alpha: number } {
  // FGUI 文本框默认颜色是黑色（WindowFrame 的标题在浅色 caption 上即为黑）
  const raw = c || '#000000'
  if (raw.length === 9 && raw[0] === '#') {
    return { rgb: `#${raw.slice(3)}`, alpha: parseInt(raw.slice(1, 3), 16) / 255 }
  }
  return { rgb: raw, alpha: 1 }
}

export function size(s?: string): [number, number] {
  if (!s) return [0, 0]
  const [w, h] = s.split(',').map((v) => Number(v.trim()))
  return [Number.isFinite(w) ? w : 0, Number.isFinite(h) ? h : 0]
}

// 9grid 参数是 4 元组（x,y,w,h），不能复用只返回 2 个值的 size()
export function size4(s?: string): [number, number, number, number] {
  if (!s) return [0, 0, 0, 0]
  const parts = s.split(',').map((v) => Number(v.trim()))
  const v = (i: number) => (Number.isFinite(parts[i]) ? parts[i] : 0)
  return [v(0), v(1), v(2), v(3)]
}

export function color(c?: string, fallback = 'transparent'): string {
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

export function num(v: string | undefined, d = 0): number {
  if (v === undefined) return d
  const n = Number(v)
  return Number.isFinite(n) ? n : d
}

// C# Mathf.RoundToInt 用银行家舍入（中点取偶），与 JS Math.round 不同
export function roundHalfEven(v: number): number {
  const floor = Math.floor(v)
  if (v - floor === 0.5) return floor % 2 === 0 ? floor : floor + 1
  return Math.round(v)
}

export function drawNineSlice(
  ctx: CanvasRenderingContext2D,
  source: CanvasImageSource,
  box: string,
  w: number,
  h: number,
): void {
  const [gx, gy, gw, gh] = size4(box)
  const iw =
    (source as HTMLImageElement).naturalWidth || (source as HTMLCanvasElement).width
  const ih =
    (source as HTMLImageElement).naturalHeight || (source as HTMLCanvasElement).height
  if (!iw || !ih) return
  if (!gw || !gh || gw >= iw || gh >= ih) {
    ctx.drawImage(source, 0, 0, iw, ih, 0, 0, w, h)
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
      ctx.drawImage(source, sx[i], sy[j], sw[i], sh[j], dx[i], dy[j], dwid[i], dhei[j])
    }
  }
}