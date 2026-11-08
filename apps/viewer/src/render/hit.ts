// 交互命中与 resize 手柄：纯函数，场景快照显式传入。

import type { Mat2D } from './polygon'

/** 可编辑 Graph 的几何快照（场景设备像素 + 局部矩阵）。 */
export type ScenePolygon = {
  type: 'polygon' | 'regular'
  /** polygon 的局部点对；regular 为按 distances 算出的外圈顶点。 */
  points: number[]
  /** regular 的半径倍率；polygon 为空。 */
  distances: number[]
  sides: number
  startAngle: number
  width: number
  height: number
  centerX: number
  centerY: number
  radius: number
  /** 顶点在画布设备像素里的位置。 */
  vertices: { x: number; y: number }[]
  /** 局部坐标 → 画布设备像素。 */
  matrix: Mat2D
}

export type SceneItem = {
  id: string
  name: string
  kind: string
  component: string
  depth: number
  x: number
  y: number
  w: number
  h: number
  color?: string | null
  grayed?: boolean
  alpha?: number
  /** 文本对象的内容（菜单项标题等运行时映射用）。 */
  text?: string
  /** 组件实例引用的资源（fileName），用于识别 TextInput 等控件。 */
  source?: string
  /** 文本对象是否声明了 input="true"（官方编辑器可编辑的输入框）。 */
  input?: boolean
  /** 组件实例的 tooltips 文本。 */
  tooltip?: string
  /** List 运行时：项所属的列表 key 与源下标（P4.6/P4.8）。 */
  listKey?: string
  listIndex?: number
  /** List 的 selectionController（运行时点击页签时切换宿主控制器）。 */
  listSelectionController?: string
  /** selectionController 的 pages 定义（`id,label,id,label`）。 */
  listSelectionPages?: string
  /** ComboBox 实例的选项标题（运行时下拉用）。 */
  comboItems?: string[]
  /** ComboBox 当前显示项。 */
  comboSelected?: string
  /** Graph polygon/regular 的可编辑几何（仅 graph 元素）。 */
  polygon?: ScenePolygon
}

export function hitIndex(scene: SceneItem[], px: number, py: number): number {
  for (let i = scene.length - 1; i >= 0; i--) {
    const s = scene[i]
    if (px >= s.x && px <= s.x + s.w && py >= s.y && py <= s.y + s.h) return i
  }
  return -1
}

export function hitTest(scene: SceneItem[], px: number, py: number): SceneItem | null {
  const i = hitIndex(scene, px, py)
  return i >= 0 ? scene[i] : null
}

// 根级宿主：命中嵌套组件内部元素时，选中/拖拽/进入都归到当前文档里的那个实例。
// 场景是按绘制顺序排的，实例的子树紧跟在它后面，所以往回找最近的 depth 0 就是宿主。
export function rootOwnerAt(scene: SceneItem[], idx: number): SceneItem | null {
  for (let i = idx; i >= 0; i--) if (scene[i].depth === 0) return scene[i]
  return null
}

/**
 * UI 事件宿主：命中嵌套按钮内部（icon/text）时，往回找最近的 depth=1 组件实例。
 * 与 rootOwnerAt 的区别：选择/拖拽仍归根文档，UI 点击要归到按钮实例（如 tbSave）。
 */
export function uiOwnerAt(scene: SceneItem[], idx: number, px?: number, py?: number): SceneItem | null {
  for (let i = idx; i >= 0; i--) {
    const s = scene[i]
    if (s.depth !== 1 || s.kind !== 'component' || (!s.id && !s.name)) continue
    if (px !== undefined && py !== undefined) {
      if (px < s.x || px > s.x + s.w || py < s.y || py > s.y + s.h) continue
    }
    return s
  }
  return null
}

// 双击进入子组件：从命中的元素往回找最近的一个**根级**元素（绘制顺序里它的子树紧随其后），
// 那就是当前文档里的组件实例。不能用「矩形包含点」来找实例：Toolbar 这类实例自身没有
// size（靠根 relation 撑开），场景矩形的 w/h 是 0，但它的子元素都在。
export function componentAt(
  scene: SceneItem[],
  px: number,
  py: number,
): SceneItem | null {
  const idx = hitIndex(scene, px, py)
  if (idx >= 0) {
    const s = rootOwnerAt(scene, idx)
    return s && s.kind === 'component' && (s.id || s.name) ? s : null
  }
  // 没有命中（实例背景透明、子元素也没画到这块）：退化为按矩形找最上层的根级组件实例。
  for (let i = scene.length - 1; i >= 0; i--) {
    const s = scene[i]
    if (s.depth !== 0 || s.kind !== 'component' || (!s.id && !s.name)) continue
    if (s.w <= 0 || s.h <= 0) continue
    if (px >= s.x && px <= s.x + s.w && py >= s.y && py <= s.y + s.h) return s
  }
  return null
}

// 官方编辑器的输入控件（TextInput/NumericInput/XYInput/TextArea/ResourceInput…）。
// 场景项的 source 是实例的 fileName（如 `Input/TextInput.xml`）。
export function isInputSource(source?: string): boolean {
  return /(^|\/)Input\/[^/]+\.xml$/.test(source ?? '')
}

/** 命中输入控件内部文本时，往回找最近的输入控件实例（不是文档根组件）。 */
export function inputOwnerAt(
  scene: SceneItem[],
  idx: number,
  px?: number,
  py?: number,
): SceneItem | null {
  for (let i = idx; i >= 0; i--) {
    const s = scene[i]
    if (s.kind !== 'component' || !isInputSource(s.source)) continue
    // 面板里的输入控件实例常不写 size（如 LoaderPropsPanel 的 frame），
    // scene 的 w/h 是 0；此时按绘制顺序认最近的 Input 组件，不再做矩形包含。
    if (px !== undefined && py !== undefined && s.w > 0 && s.h > 0) {
      if (px < s.x || px > s.x + s.w || py < s.y || py > s.y + s.h) continue
    }
    return s
  }
  return null
}

export type ResizeDir = 'nw' | 'n' | 'ne' | 'e' | 'se' | 's' | 'sw' | 'w'

export const RESIZE_CURSOR: Record<ResizeDir, string> = {
  nw: 'nwse-resize',
  se: 'nwse-resize',
  ne: 'nesw-resize',
  sw: 'nesw-resize',
  n: 'ns-resize',
  s: 'ns-resize',
  e: 'ew-resize',
  w: 'ew-resize',
}

export function handlePoints(
  x: number,
  y: number,
  w: number,
  h: number,
): [ResizeDir, number, number][] {
  return [
    ['nw', x, y],
    ['n', x + w / 2, y],
    ['ne', x + w, y],
    ['e', x + w, y + h / 2],
    ['se', x + w, y + h],
    ['s', x + w / 2, y + h],
    ['sw', x, y + h],
    ['w', x, y + h / 2],
  ]
}