//! 官方类型属性面板（Builder/inspectors/*PropsPanel.xml）的字段映射。
//!
//! 面板控件名与 XML 属性名并不总是一致：`cornerRadius` 写的是 `<graph corner>`，
//! 列表/组的列距写的是 `colGap`，`overflow2` 写 `overflow`，`treeViewEnabled` 写
//! `treeView`，宽度/高度/轴心/限制尺寸还要合并成 `size` / `pivot` / `restrictSize`。
//! 这里集中维护这张表，Shell 只负责预填、读回和写盘。
//!
//! 值约定：
//! - `defaultValue` 是 XML 缺属性时的语义默认值（用于预填与下拉选中）。
//! - `removeValues` 里的值在写回时删除属性（官方 XML 对默认值通常省略属性）。
//! - `aliases` 用于兼容旧工程里的别名（如 `eclipse` → 椭圆）。

export interface EnumOption {
  label: string
  value: string
  aliases?: string[]
}

export interface EnumSpec {
  control: string
  attr: string
  options: EnumOption[]
  defaultValue: string
  /** 写回时删除属性的值（通常是默认值）。 */
  removeValues?: string[]
  /** 同时驱动面板根控制器页（如 graph 的 shape、group 的 layout）。 */
  pageController?: string
  pageByValue?: Record<string, string>
}

export interface BoolSpec {
  control: string
  attr: string
  /** XML 缺属性时的语义默认值。 */
  defaultValue: boolean
  /** 由根控制器页表达勾选态时（如 List 的 treeViewEnabled → c1）。 */
  pageController?: string
  pageOn?: string
  pageOff?: string
  /** `mainGridIndex >= 0` 表示开启（Group 的“仅伸缩指定索引元件”）。 */
  special?: 'mainGrid'
}

export interface InputSpec {
  control: string
  attr: string
  /** 空值是否保留（不写 remove）；默认空值删除属性。 */
  allowEmpty?: boolean
  /** 预填时的缺省文本。 */
  defaultValue?: string
}

export interface ColorSpec {
  control: string
  attr: string
  /** #AARRGGBB 或 #RRGGBB；缺属性时给颜色输入框的初始值。 */
  defaultValue: string
}

export interface RadioSpec {
  controls: { control: string; value: string }[]
  attr: string
  defaultValue: string
  pageController: string
}

export type CombinedSpec =
  | { kind: 'xy'; controls: [string, string] }
  | { kind: 'size'; controls: [string, string] }
  | { kind: 'pivot'; controls: [string, string] }
  | { kind: 'restrict'; controls: [string, string, string, string] }
  | { kind: 'repeat'; controls: [string, string] }

export interface PanelSpec {
  inputs: InputSpec[]
  bools: BoolSpec[]
  enums: EnumSpec[]
  colors: ColorSpec[]
  radios: RadioSpec[]
  combined: CombinedSpec[]
}

const TEXT_AUTO_SIZE: EnumOption[] = [
  { label: '自动', value: 'both' },
  { label: '无', value: 'none' },
  { label: '高度', value: 'height' },
  { label: '收缩', value: 'shrink' },
]

const FILL_METHOD: EnumOption[] = [
  { label: '无', value: 'none' },
  { label: '水平', value: 'horizontal' },
  { label: '垂直', value: 'vertical' },
  { label: '径向 90°', value: 'radial90' },
  { label: '径向 180°', value: 'radial180' },
  { label: '径向 360°', value: 'radial360' },
]

const FILL_ORIGIN: EnumOption[] = Array.from({ length: 8 }, (_, i) => ({
  label: String(i),
  value: String(i),
}))

const OVERFLOW: EnumOption[] = [
  { label: '可见', value: 'visible' },
  { label: '隐藏', value: 'hidden' },
  { label: '滚动', value: 'scroll' },
]

const ALIGN_RADIO: RadioSpec['controls'] = [
  { control: 'align', value: 'left' },
  { control: 'btnAlignCenter', value: 'center' },
  { control: 'btnAlignRight', value: 'right' },
]

const VALIGN_RADIO: RadioSpec['controls'] = [
  { control: 'verticalAlign', value: 'top' },
  { control: 'btnAlignMiddle', value: 'middle' },
  { control: 'btnAlignBottom', value: 'bottom' },
]

export const PANEL_SPECS: Record<string, PanelSpec> = {
  text: {
    inputs: [
      { control: 'text', attr: 'text', allowEmpty: true },
      { control: 'font', attr: 'font', allowEmpty: true },
      { control: 'fontSize', attr: 'fontSize' },
      { control: 'leading', attr: 'leading' },
      { control: 'letterSpacing', attr: 'letterSpacing' },
    ],
    bools: [
      { control: 'ubbEnabled', attr: 'ubb', defaultValue: false },
      { control: 'varsEnabled', attr: 'vars', defaultValue: false },
      { control: 'singleLine', attr: 'singleLine', defaultValue: false },
      { control: 'bold', attr: 'bold', defaultValue: false },
      { control: 'italic', attr: 'italic', defaultValue: false },
      { control: 'underline', attr: 'underline', defaultValue: false },
      { control: 'strike', attr: 'strike', defaultValue: false },
      { control: 'clearOnPublish', attr: 'clearOnPublish', defaultValue: false },
    ],
    enums: [
      {
        control: 'autoSize',
        attr: 'autoSize',
        options: TEXT_AUTO_SIZE,
        defaultValue: 'both',
        removeValues: ['both'],
      },
    ],
    colors: [{ control: 'color', attr: 'color', defaultValue: '#ff000000' }],
    radios: [
      { controls: ALIGN_RADIO, attr: 'align', defaultValue: 'left', pageController: 'align' },
      {
        controls: VALIGN_RADIO,
        attr: 'vAlign',
        defaultValue: 'top',
        pageController: 'verticalAlign',
      },
    ],
    combined: [],
  },

  image: {
    inputs: [
      { control: 'brightness', attr: 'brightness' },
      { control: 'fillAmount', attr: 'fillAmount' },
    ],
    bools: [{ control: 'fillClockwise', attr: 'fillClockwise', defaultValue: true }],
    enums: [
      {
        control: 'fillMethod',
        attr: 'fillMethod',
        options: FILL_METHOD,
        defaultValue: 'none',
        removeValues: ['none'],
      },
      {
        control: 'fillOrigin',
        attr: 'fillOrigin',
        options: FILL_ORIGIN,
        defaultValue: '0',
        removeValues: ['0'],
      },
    ],
    colors: [{ control: 'color', attr: 'color', defaultValue: '#ffffffff' }],
    radios: [],
    combined: [],
  },

  graph: {
    inputs: [
      { control: 'lineSize', attr: 'lineSize', defaultValue: '1' },
      // 面板叫 cornerRadius，XML 是 <graph corner>（publish / 渲染都读 corner）。
      { control: 'cornerRadius', attr: 'corner' },
      { control: 'sides', attr: 'sides', defaultValue: '3' },
      { control: 'startAngle', attr: 'startAngle', defaultValue: '0' },
    ],
    bools: [],
    enums: [
      {
        control: 'type',
        attr: 'type',
        options: [
          { label: '无', value: 'blank', aliases: [''] },
          { label: '矩形', value: 'rect' },
          { label: '椭圆', value: 'ellipse', aliases: ['eclipse'] },
          { label: '多边形', value: 'polygon' },
          { label: '正多边形', value: 'regular', aliases: ['regular_polygon'] },
        ],
        defaultValue: 'blank',
        removeValues: ['blank'],
        pageController: 'shape',
        pageByValue: { blank: '0', rect: '1', ellipse: '2', polygon: '4', regular: '5' },
      },
    ],
    colors: [
      { control: 'lineColor', attr: 'lineColor', defaultValue: '#ff000000' },
      { control: 'fillColor', attr: 'fillColor', defaultValue: '#ffffffff' },
    ],
    radios: [],
    combined: [],
  },

  list: {
    inputs: [
      { control: 'lineGap', attr: 'lineGap' },
      { control: 'columnGap', attr: 'colGap' },
      { control: 'margin', attr: 'margin', allowEmpty: true },
      { control: 'apexIndex', attr: 'apexIndex' },
      { control: 'defaultItem', attr: 'defaultItem', allowEmpty: true },
    ],
    bools: [
      {
        control: 'treeViewEnabled',
        attr: 'treeView',
        defaultValue: false,
        pageController: 'c1',
        pageOn: '1',
        pageOff: '0',
      },
    ],
    enums: [
      {
        control: 'layout',
        attr: 'layout',
        options: [
          { label: '单列', value: 'column' },
          { label: '单行', value: 'row' },
          { label: '横向流动', value: 'flow_hz' },
          { label: '纵向流动', value: 'flow_vt' },
          { label: '分页', value: 'pagination' },
        ],
        defaultValue: 'column',
        removeValues: ['column'],
      },
      {
        control: 'overflow2',
        attr: 'overflow',
        options: OVERFLOW,
        defaultValue: 'visible',
        removeValues: ['visible'],
      },
      {
        control: 'childrenRenderOrder',
        attr: 'renderOrder',
        options: [
          { label: '上升', value: '0' },
          { label: '下降', value: '1' },
          { label: '拱形', value: '2' },
        ],
        defaultValue: '0',
        removeValues: ['0'],
      },
      {
        control: 'selectionMode',
        attr: 'selectionMode',
        options: [
          { label: '单选', value: 'single' },
          { label: '多选', value: 'multiple' },
          { label: '多选（单击）', value: 'multipleSingleClick', aliases: ['multiple_singleclick'] },
          { label: '无', value: 'none' },
        ],
        defaultValue: 'single',
        removeValues: ['single'],
      },
    ],
    colors: [],
    radios: [
      { controls: ALIGN_RADIO, attr: 'align', defaultValue: 'left', pageController: 'align' },
      {
        controls: VALIGN_RADIO,
        attr: 'vAlign',
        defaultValue: 'top',
        pageController: 'verticalAlign',
      },
    ],
    combined: [
      { kind: 'repeat', controls: ['repeatY', 'repeatX'] },
    ],
  },

  group: {
    inputs: [
      { control: 'name', attr: 'name', allowEmpty: true },
      { control: 'lineGap', attr: 'lineGap' },
      { control: 'columnGap', attr: 'colGap' },
      { control: 'mainGridIndex', attr: 'mainGridIndex' },
    ],
    bools: [
      { control: 'visible', attr: 'visible', defaultValue: true },
      { control: 'excludeInvisibles', attr: 'excludeInvisibles', defaultValue: false },
      { control: 'autoSizeDisabled', attr: 'autoSizeDisabled', defaultValue: false },
      {
        control: 'hasMainGrid',
        attr: 'mainGridIndex',
        defaultValue: false,
        pageController: 'c1',
        pageOn: '1',
        pageOff: '0',
        special: 'mainGrid',
      },
    ],
    enums: [
      {
        control: 'layout',
        attr: 'layout',
        options: [
          { label: '（无）', value: 'none' },
          { label: '水平布局', value: 'hz' },
          { label: '垂直布局', value: 'vt' },
        ],
        defaultValue: 'none',
        removeValues: ['none'],
        pageController: 'layout',
        pageByValue: { none: '0', hz: '1', vt: '2' },
      },
    ],
    colors: [],
    radios: [
      {
        controls: [
          { control: 'n78', value: 'false' },
          { control: 'advanced', value: 'true' },
        ],
        attr: 'advanced',
        defaultValue: 'false',
        pageController: 'advanced',
      },
    ],
    combined: [
      { kind: 'xy', controls: ['x', 'y'] },
      { kind: 'size', controls: ['width', 'height'] },
    ],
  },

  loader: {
    inputs: [
      { control: 'url', attr: 'url', allowEmpty: true },
      { control: 'frame', attr: 'frame' },
      { control: 'fillAmount', attr: 'fillAmount' },
    ],
    bools: [
      { control: 'autoSize', attr: 'autoSize', defaultValue: false },
      { control: 'clearOnPublish', attr: 'clearOnPublish', defaultValue: false },
      { control: 'shrinkOnly', attr: 'shrinkOnly', defaultValue: false },
      { control: 'playing', attr: 'playing', defaultValue: true },
      { control: 'fillClockwise', attr: 'fillClockwise', defaultValue: true },
    ],
    enums: [
      {
        control: 'fill',
        attr: 'fill',
        options: [
          { label: '不填充', value: 'none' },
          { label: '等比缩放', value: 'scale' },
          { label: '等比缩放（高）', value: 'scaleMatchHeight' },
          { label: '等比缩放（宽）', value: 'scaleMatchWidth' },
          { label: '自由缩放', value: 'scaleFree' },
        ],
        defaultValue: 'none',
        removeValues: ['none'],
      },
      {
        control: 'fillMethod',
        attr: 'fillMethod',
        options: FILL_METHOD,
        defaultValue: 'none',
        removeValues: ['none'],
      },
      {
        control: 'fillOrigin',
        attr: 'fillOrigin',
        options: FILL_ORIGIN,
        defaultValue: '0',
        removeValues: ['0'],
      },
    ],
    colors: [{ control: 'color', attr: 'color', defaultValue: '#ffffffff' }],
    radios: [
      { controls: ALIGN_RADIO, attr: 'align', defaultValue: 'left', pageController: 'align' },
      {
        controls: VALIGN_RADIO,
        attr: 'vAlign',
        defaultValue: 'top',
        pageController: 'verticalAlign',
      },
    ],
    combined: [],
  },

  movieclip: {
    inputs: [
      { control: 'frame', attr: 'frame' },
      { control: 'brightness', attr: 'brightness' },
    ],
    bools: [{ control: 'playing', attr: 'playing', defaultValue: true }],
    enums: [],
    colors: [{ control: 'color', attr: 'color', defaultValue: '#ffffffff' }],
    radios: [],
    combined: [],
  },

  component: {
    inputs: [
      { control: 'initName', attr: 'initName', allowEmpty: true },
      { control: 'margin', attr: 'margin', allowEmpty: true },
    ],
    bools: [
      { control: 'anchor', attr: 'anchor', defaultValue: false },
      { control: 'opaque', attr: 'opaque', defaultValue: true },
      { control: 'bgColorEnabled', attr: 'bgColorEnabled', defaultValue: false },
    ],
    enums: [
      {
        control: 'overflow2',
        attr: 'overflow',
        options: OVERFLOW,
        defaultValue: 'visible',
        removeValues: ['visible'],
      },
    ],
    colors: [{ control: 'bgColor', attr: 'bgColor', defaultValue: '#ffffffff' }],
    radios: [],
    combined: [
      { kind: 'size', controls: ['width', 'height'] },
      { kind: 'pivot', controls: ['pivotX', 'pivotY'] },
      {
        kind: 'restrict',
        // restrictSize 的顺序是 minW,maxW,minH,maxH；面板按 2×2 排列。
        controls: ['minWidth', 'maxWidth', 'minHeight', 'maxHeight'],
      },
    ],
  },
}

export function panelSpec(kind: string | undefined): PanelSpec | null {
  return kind ? (PANEL_SPECS[kind] ?? null) : null
}

export function enumSpec(kind: string | undefined, control: string): EnumSpec | null {
  return panelSpec(kind)?.enums.find((e) => e.control === control) ?? null
}

export function boolSpec(kind: string | undefined, control: string): BoolSpec | null {
  return panelSpec(kind)?.bools.find((b) => b.control === control) ?? null
}

export function radioSpec(kind: string | undefined, control: string): RadioSpec | null {
  return panelSpec(kind)?.radios.find((r) => r.controls.some((c) => c.control === control)) ?? null
}

export function colorSpec(kind: string | undefined, control: string): ColorSpec | null {
  return panelSpec(kind)?.colors.find((c) => c.control === control) ?? null
}

/** 当前属性值 → 下拉标题；缺属性用 defaultValue，别名按 aliases 归一。 */
export function enumLabel(spec: EnumSpec, value: string | undefined): string {
  const v = value === undefined || value === '' ? spec.defaultValue : value
  const opt =
    spec.options.find((o) => o.value === v) ??
    spec.options.find((o) => o.aliases?.includes(v))
  return opt?.label ?? v
}

export function enumValueOfLabel(spec: EnumSpec, label: string): string | null {
  return spec.options.find((o) => o.label === label)?.value ?? null
}

/** restrictSize="minW,maxW,minH,maxH" → 四个输入框的值。 */
export function quad(value: string | undefined): [string, string, string, string] {
  const parts = String(value ?? '')
    .split(',')
    .map((v) => v.trim())
    .filter((v) => v !== '')
  return [parts[0] ?? '', parts[1] ?? '', parts[2] ?? '', parts[3] ?? '']
}

export function pair(value: string | undefined): [string, string] {
  const parts = String(value ?? '')
    .split(',')
    .map((v) => v.trim())
  return [parts[0] ?? '', parts[1] ?? '']
}

/** 颜色输入框只认 #rrggbb；FGUI 的 #aarrggbb 保留 alpha。 */
export function colorToInput(value: string | undefined, fallback: string): string {
  const raw = (value ?? '').trim()
  const hex = raw.startsWith('#') ? raw.slice(1) : raw
  if (/^[0-9a-fA-F]{8}$/.test(hex)) return `#${hex.slice(2)}`.toLowerCase()
  if (/^[0-9a-fA-F]{6}$/.test(hex)) return `#${hex}`.toLowerCase()
  const fb = fallback.replace(/^#/, '')
  if (/^[0-9a-fA-F]{8}$/.test(fb)) return `#${fb.slice(2)}`.toLowerCase()
  if (/^[0-9a-fA-F]{6}$/.test(fb)) return `#${fb}`.toLowerCase()
  return '#ffffff'
}

/** 原生颜色框的 #rrggbb → FGUI #aarrggbb（保留当前 alpha；没有就补 ff）。 */
export function colorFromInput(value: string, current: string | undefined): string {
  const hex = value.replace(/^#/, '')
  const rgb = /^[0-9a-fA-F]{6}$/.test(hex) ? hex.toLowerCase() : 'ffffff'
  const old = (current ?? '').replace(/^#/, '')
  const alpha = /^[0-9a-fA-F]{8}$/.test(old) ? old.slice(0, 2).toLowerCase() : 'ff'
  return `#${alpha}${rgb}`
}