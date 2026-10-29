// 文本度量：字模 advance 优先，缺字回退 Canvas measureText。
// atlas 数据留在 Stage（与渲染/缓存绑定），这里通过 provider 注入。

import { num, roundHalfEven } from './geometry'

type AtlasWidthProvider = (
  text: string,
  fontSize: number,
  bold: boolean,
  letterSpacing: number,
) => number | null

let atlasWidthProvider: AtlasWidthProvider = () => null
let measureCtx: CanvasRenderingContext2D | null = null

export function setAtlasWidthProvider(provider: AtlasWidthProvider): void {
  atlasWidthProvider = provider
}

export function textAdvance(
  text: string,
  fontSize: number,
  bold: boolean,
  letterSpacing = 0,
): number | null {
  if (!text) return 0
  const adv = atlasWidthProvider(text, fontSize, bold, letterSpacing)
  if (adv !== null) return adv
  if (!measureCtx) measureCtx = document.createElement('canvas').getContext('2d')
  if (!measureCtx) return null
  measureCtx.font = `${bold ? 'bold ' : ''}${fontSize}px "Microsoft YaHei", "Segoe UI", sans-serif`
  const gaps = Math.max(0, Array.from(text).length - 1)
  return Math.round(measureCtx.measureText(text).width) + letterSpacing * gaps
}

// 官方 TextField 的测量宽度（textW）：
// 由编辑器探针实测（FlatTextButton_as / 纯 text autoSize）：「左」16、「左右居中」52、
// 「宽 -> 宽」45、「AB」19、「左A」23、「中 文」31、「左右居中␠」55、「␠」7 →
// textW = Σadvance + 4（空格按官方 3px/4px…，见 atlas 的 space advance）。
export function textMeasureWidth(
  text: string,
  fontSize: number,
  bold: boolean,
  letterSpacing = 0,
): number | null {
  const adv = textAdvance(text, fontSize, bold, letterSpacing)
  if (adv === null) return null
  return adv + 4
}

// 文本框的自然尺寸：与渲染用同一套度量（gutter 2、行高 round(1.25*fontSize)、
// leading 默认 3），供根级 relation 计算用。返回 null 表示文本为空。
export function textNaturalBox(
  attrs: Record<string, string | undefined>,
  text: string,
): { w: number; h: number } | null {
  const raw = String(text ?? '')
  if (!raw) return null
  const fontSize = num(attrs.fontSize, 12)
  const bold = attrs.bold === 'true'
  const letterSpacing = num(attrs.letterSpacing, 0)
  const gutter = 2
  const lineH = roundHalfEven(fontSize * 1.25)
  const leading = num(attrs.leading, 3)
  const lineStep = lineH + (leading > 0 ? leading - 1 : 0)
  const lines = raw.replace(/\[\/?[a-zA-Z]+(=[^\]]*)?\]/g, '').split(/\r?\n/)
  let w = 0
  for (const line of lines) {
    const adv = textMeasureWidth(line, fontSize, bold, letterSpacing)
    if (adv === null) return null
    if (adv > w) w = adv
  }
  const h = lineH + lineStep * (lines.length - 1) + gutter * 2
  return { w, h }
}