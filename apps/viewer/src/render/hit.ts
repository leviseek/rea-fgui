// 交互命中与 resize 手柄：纯函数，场景快照显式传入。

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