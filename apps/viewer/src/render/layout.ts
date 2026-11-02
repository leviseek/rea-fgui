// 控制器/gear/分页的纯布局语义：从 Stage.vue 抽出，不依赖 Vue 状态。

import type { Elem } from '../api'

export function gearValue(gear: Elem, page: string | undefined): string | undefined {
  const pages = (gear.attrs.pages ?? '').split(',')
  const i = page === undefined ? -1 : pages.indexOf(page)
  if (i >= 0) {
    const values = (gear.attrs.values ?? '').split('|')
    if (values[i]) return values[i]
  }
  return gear.attrs.default
}

// 实例元素上的 controller="名字,页,名字,页" 覆盖子组件内部控制器选中页。
export function parseControllerOverrides(raw?: string): Map<string, string> {
  const out = new Map<string, string>()
  if (!raw) return out
  const parts = raw.split(',')
  for (let i = 0; i + 1 < parts.length; i += 2) {
    const name = parts[i]?.trim()
    const page = parts[i + 1]?.trim()
    if (name && page !== undefined && page !== '') out.set(name, page)
  }
  return out
}

export function firstPage(c: { pages?: string }): string {
  return (c.pages ?? '').split(',')[0] ?? ''
}

// FairyGUI 的 group 不是显示对象，但它可以挂 gearDisplay 控制整组可见性
// （FrameValuePropsPanel 的 X/Y、Alpha、Text 等分区都是 group + gearDisplay）。
// 被隐藏的组里的元素要跟着一起跳过。这里自己按生效页算，因为设计态下
// 后端返回的 gear_hidden 是按 XML selected 算的，不能直接复用。
// 注意：成员元素的 group 属性可能写组 id（n147_lry0）而不是组名（n147），
// 组还可能嵌套在另一个组里，所以用 id/name 双键 + 不动点传播。
export function computeGearHidden(
  elements: Elem[],
  pages: Map<string, string>,
): { elems: Set<Elem>; groups: Set<string> } {
  const elems = new Set<Elem>()
  const hiddenGroupKeys = new Set<string>()
  const groupKeys = new Map<Elem, string[]>()
  const groupParent = new Map<Elem, string>()
  const groupEls: Elem[] = []
  const gearFailed = new Set<Elem>()
  let current: Elem | null = null
  for (const el of elements) {
    if (el.depth === 1) {
      current = el
      if (el.kind !== 'group') continue
      groupEls.push(el)
      const keys = [el.attrs.name, el.id, el.attrs.id].filter(
        (k): k is string => !!k && k !== '',
      )
      groupKeys.set(el, keys)
      if (el.attrs.group) groupParent.set(el, el.attrs.group)
      // 官方设计视图忽略 group 的 visible 属性（TextInputDialog 的 inputPanel 组
      // visible="false"，编辑器抓图里组员全都 vis=true 并被画出来），所以这里不再
      // 用 visible="false" 隐藏组成员。
      continue
    }
    if (el.depth !== 2 || !current || !el.kind.startsWith('gearDisplay')) continue
    const page = pages.get(el.attrs.controller ?? '') ?? ''
    const allowed = (el.attrs.pages ?? '0').split(',')
    if (!allowed.includes(page)) gearFailed.add(current)
  }
  // group 自身 gearDisplay 不满足 → 整组隐藏
  for (const g of groupEls) {
    if (!gearFailed.has(g)) continue
    for (const k of groupKeys.get(g) ?? []) hiddenGroupKeys.add(k)
  }
  // 嵌套组：父组隐藏时子组也隐藏，迭代到稳定
  for (let changed = true; changed; ) {
    changed = false
    for (const g of groupEls) {
      const parent = groupParent.get(g)
      if (!parent || !hiddenGroupKeys.has(parent)) continue
      for (const k of groupKeys.get(g) ?? []) {
        if (!hiddenGroupKeys.has(k)) {
          hiddenGroupKeys.add(k)
          changed = true
        }
      }
    }
  }
  for (const el of elements) {
    if (el.depth !== 1 || el.kind === 'group') continue
    if (gearFailed.has(el)) elems.add(el)
  }
  return { elems, groups: hiddenGroupKeys }
}