<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  api,
  assetUrl,
  type Command,
  type CommandReport,
  type Comp,
  type Elem,
  type Info,
  type Issue,
  type Res,
} from './api'
import Stage from './Stage.vue'
import { size } from './render/geometry'

const STORAGE_KEY = 'fgui.project'

const params = new URLSearchParams(location.search)
const pageState = ref<Record<string, string>>(parsePageQuery(params.get('page') ?? ''))
const project = ref(params.get('project') ?? localStorage.getItem(STORAGE_KEY) ?? 'C:/Temp/fgui-p1')
// 独立查看器（?viewer=1）的网格开关：默认关闭，URL 可复现；官方 Shell 走 View 菜单。
const showGrid = ref(params.get('grid') === '1' || params.get('grid') === 'true')
const snapToGrid = ref(params.get('snapGrid') === '1' || params.get('snapGrid') === 'true')
const gridSize = ref(
  Math.max(2, Math.min(200, Math.round(Number(params.get('gridSize') ?? 30) || 30))),
)
const info = ref<Info | null>(null)
const currentPkg = ref('')
const resources = ref<Res[]>([])
const movieclips = ref<Res[]>([])
const movieclipPreview = ref<{
  name: string
  frames: { delay: number; png: string }[]
  index: number
  playing: boolean
  loop: boolean
  speed: number
} | null>(null)
let movieclipTimer = 0
const filter = ref('')
const comp = ref<Comp | null>(null)
// 文档导航：crumbs[0] 是从左侧列表打开的根文档，后面每层是「进入子组件」。
// pages/selected 跟着每层走，返回上级时原样恢复。
type Crumb = { pkg: string; comp: string; pages: Record<string, string>; selected: string[] }
const crumbs = ref<Crumb[]>([])
const currentCrumb = computed(() => crumbs.value[crumbs.value.length - 1] ?? null)
// 命令必须写到「当前文档所在的包」，不能写左侧面板的包：进入跨包子组件后两者不同。
const docPkg = computed(() => comp.value?.package ?? currentPkg.value)
// 多选：selectedIds 顺序即选择顺序，最后一个为主选中（属性面板显示它）。
const selectedIds = ref<string[]>([])
const selected = computed<Elem | null>(() => {
  const ids = selectedIds.value
  if (!ids.length) return null
  return comp.value?.elements.find((e) => e.id === ids[ids.length - 1]) ?? null
})
const issues = ref<Issue[]>([])
const error = ref('')
const notice = ref('')
const busy = ref(false)
const saving = ref(false)

const draft = ref<Record<string, string>>({})
// P2 命令栈：每项是一批「可以撤销上一步」的命令；重做栈由撤销的返回值填。
type UndoEntry = { commands: Command[]; expect?: Record<string, string> }
const stageRef = ref<InstanceType<typeof Stage> | null>(null)
const undoStack = ref<UndoEntry[]>([])
const redoStack = ref<UndoEntry[]>([])
const UNDO_KEY = 'rea.undo.v1'
const UNDO_LIMIT = 100

function undoStoreKey(root: string): string {
  return `${UNDO_KEY}:${root}`
}

function isUndoEntry(x: unknown): x is UndoEntry {
  return !!x && typeof x === 'object' && Array.isArray((x as UndoEntry).commands)
}

/** 刷新后恢复撤销/重做栈；外部改动仍由每条命令的 expect 哈希拦截。 */
function loadUndoStacks(root: string) {
  undoStack.value = []
  redoStack.value = []
  try {
    const raw = localStorage.getItem(undoStoreKey(root))
    if (!raw) return
    const v = JSON.parse(raw) as { undo?: unknown; redo?: unknown }
    if (Array.isArray(v.undo)) undoStack.value = v.undo.filter(isUndoEntry).slice(-UNDO_LIMIT)
    if (Array.isArray(v.redo)) redoStack.value = v.redo.filter(isUndoEntry).slice(-UNDO_LIMIT)
  } catch {
    // 损坏的本地记录直接忽略，下一次写入会覆盖
  }
}

function saveUndoStacks() {
  try {
    localStorage.setItem(
      undoStoreKey(project.value),
      JSON.stringify({
        undo: undoStack.value.slice(-UNDO_LIMIT),
        redo: redoStack.value.slice(-UNDO_LIMIT),
      }),
    )
  } catch {
    // localStorage 满/禁用时静默降级为仅本次会话
  }
}

watch([undoStack, redoStack], saveUndoStacks, { deep: true })

function remember(rep: CommandReport) {
  undoStack.value.push({ commands: rep.inverse, expect: rep.files })
  redoStack.value = []
}

watch(selected, (s) => {
  draft.value = s ? { ...s.attrs } : {}
})

const packages = computed(() => Object.keys(info.value?.packages ?? {}))
const components = computed(() =>
  resources.value.filter((r) => r.name.toLowerCase().includes(filter.value.toLowerCase())),
)
const selectedAttrs = computed(() =>
  selected.value ? Object.entries(selected.value.attrs).sort(([a], [b]) => a.localeCompare(b)) : [],
)
const dirty = computed(() =>
  selectedAttrs.value
    .map(([k, v]) => [k, draft.value[k] ?? v] as const)
    .filter(([k, v]) => v !== selected.value?.attrs[k]),
)
const errorCount = computed(() => issues.value.filter((i) => i.level === 'error').length)
// 当前选中的是根级组件实例时可进入它的子组件（双击画布/列表同效）。
const selectedChild = computed(() => selected.value?.kind === 'component' && selected.value.depth === 1)
// 进入子组件的单航班门：双击/按钮连发时不能推两层面包屑。
let entering = false

// 结构编辑：只对根级元素开放（嵌套元素属于子组件，后续用「进入子组件」而不是内联改）。
const rootSelection = computed(() =>
  (comp.value?.elements ?? []).filter((e) => e.depth === 1 && selectedIds.value.includes(e.id)),
)
const rootOrder = computed(() => (comp.value?.elements ?? []).filter((e) => e.depth === 1).map((e) => e.id))
const canStruct = computed(() => !busy.value && rootSelection.value.length > 0)
const newKind = ref<'text' | 'graph' | 'image' | 'component'>('text')
// 新增图片/组件用的资源清单：全工程包都列出，跨包时写 `pkg="<包 id>"`（官方 XML 同义）。
const addResources = ref<Res[]>([])
const newRes = ref('')
let addResSeq = 0
const resKey = (r: Res) => `${r.package}/${r.id}`

async function refreshAddResources() {
  const doc = docPkg.value
  const names = packages.value.length ? packages.value : doc ? [doc] : []
  if (!names.length) {
    addResources.value = []
    return
  }
  const seq = ++addResSeq
  const lists = await Promise.all(
    names.map(async (p) => (await resourcesOf(p)).map((r) => ({ ...r, package: r.package || p }))),
  )
  if (seq !== addResSeq) return
  addResources.value = lists.flat().filter((r) => r.kind === 'image' || r.kind === 'component')
}
// 组件不能实例化自己（渲染器会跳过，但写进文件就是坏结构）；只排除同一包内的同名组件。
const selfResKey = computed(() => {
  const name = comp.value?.component
  const pkg = docPkg.value
  const self = addResources.value.find(
    (r) => r.package === pkg && r.kind === 'component' && r.name === name,
  )
  return self ? resKey(self) : ''
})
const addChoices = computed(() =>
  addResources.value
    .filter((r) => r.kind === newKind.value)
    .filter((r) => !(r.kind === 'component' && resKey(r) === selfResKey.value))
    .sort((a, b) => (a.package + a.path + a.name).localeCompare(b.package + b.path + b.name)),
)
const resLabel = (r: Res) => {
  const inner = `${r.path === '/' ? '' : r.path.replace(/^\//, '')}${r.name}`
  return r.package === docPkg.value ? inner : `[${r.package}] ${inner}`
}
watch(
  [project, docPkg, packages],
  () => {
    void refreshAddResources()
  },
  { immediate: true },
)
watch(
  [newKind, addChoices],
  () => {
    if (newKind.value !== 'image' && newKind.value !== 'component') return
    if (!addChoices.value.some((r) => resKey(r) === newRes.value)) {
      newRes.value = addChoices.value[0] ? resKey(addChoices.value[0]) : ''
    }
  },
  { immediate: true },
)

// 控制器页：URL `?page=state:1,type:a`（值 = pages 列表偶数位的页 id）。
function parsePageQuery(s: string): Record<string, string> {
  const out: Record<string, string> = {}
  for (const part of s.split(',')) {
    const i = part.indexOf(':')
    if (i > 0) out[part.slice(0, i).trim()] = part.slice(i + 1).trim()
  }
  return out
}

// `pages="0,a,1,b"`：偶数位是页 id，奇数位是显示名。
function pageOptions(c: { pages?: string }): { id: string; name: string }[] {
  const parts = (c.pages ?? '').split(',')
  const out: { id: string; name: string }[] = []
  for (let i = 0; i < parts.length; i += 2) {
    const id = (parts[i] ?? '').trim()
    if (!id) continue
    out.push({ id, name: (parts[i + 1] ?? '').trim() || id })
  }
  return out
}

function currentPage(c: { name: string; pages?: string }): string {
  return pageState.value[c.name] ?? pageOptions(c)[0]?.id ?? ''
}

function syncPageUrl() {
  const q = new URLSearchParams(location.search)
  const spec = Object.entries(pageState.value)
    .filter(([k, v]) => k && v)
    .map(([k, v]) => `${k}:${v}`)
    .join(',')
  if (spec) q.set('page', spec)
  else q.delete('page')
  history.replaceState(null, '', `${location.pathname}?${q}`)
}

function setPage(c: { name: string; pages?: string }, id: string) {
  pageState.value = { ...pageState.value, [c.name]: id }
  syncPageUrl()
}

// 文档路径进 URL：package/component 是根文档，path 是逐层进入的子组件（`包/组件`，逗号分隔）。
// 刷新后用同一条 URL 能回到同一层，且 page= 仍然只描述**当前**这一层的页状态。
function syncDocUrl() {
  const q = new URLSearchParams(location.search)
  const root = crumbs.value[0]
  if (root) {
    q.set('package', root.pkg)
    q.set('component', root.comp)
    const path = crumbs.value
      .slice(1)
      .map((c) => `${c.pkg}/${c.comp}`)
      .join(',')
    if (path) q.set('path', path)
    else q.delete('path')
  } else {
    q.delete('package')
    q.delete('component')
    q.delete('path')
  }
  history.replaceState(null, '', `${location.pathname}?${q}`)
}

// 切换组件时丢掉不属于当前组件的页状态，避免 URL 里挂着别的组件的控制器。
function prunePages() {
  const names = new Set((comp.value?.controllers ?? []).map((c) => c.name))
  const kept = Object.fromEntries(Object.entries(pageState.value).filter(([k]) => names.has(k)))
  if (Object.keys(kept).length !== Object.keys(pageState.value).length) {
    pageState.value = kept
    syncPageUrl()
  }
}

async function open() {
  busy.value = true
  error.value = ''
  notice.value = ''
  // 重新打开时以**当前 URL** 为准（导航过程中 syncDocUrl 一直在维护它）。
  const url = new URLSearchParams(location.search)
  const path = (url.get('path') ?? '')
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean)
  const pages = parsePageQuery(url.get('page') ?? '')
  const want = url.get('component')
  try {
    localStorage.setItem(STORAGE_KEY, project.value)
    resCache.clear()
    // 有 path 时 page= 属于最深一层（见 syncDocUrl），根文档先用空页状态。
    pageState.value = path.length ? {} : { ...pages }
    info.value = await api.info(project.value)
    loadUndoStacks(project.value)
    const first = url.get('package') ?? Object.keys(info.value.packages)[0] ?? ''
    // 指定了 component 时不要再先打开包内第一个组件：两次异步 render 会叠画
    if (first) await pickPackage(first, !want)
    if (want) await openComponent(want)
    for (const part of path) {
      const i = part.indexOf('/')
      if (i > 0) await enterDocument(part.slice(0, i), part.slice(i + 1))
    }
    if (path.length && Object.keys(pages).length) {
      pageState.value = { ...pages }
      prunePages()
      if (currentCrumb.value) currentCrumb.value.pages = { ...pageState.value }
      syncPageUrl()
      syncDocUrl()
    }
    const v = await api.validate(project.value)
    issues.value = v.issues
  } catch (e) {
    error.value = String(e instanceof Error ? e.message : e)
  } finally {
    busy.value = false
  }
}

async function pickPackage(name: string, openFirst = true) {
  currentPkg.value = name
  comp.value = null
  crumbs.value = []
  selectedIds.value = []
  const [r, mc] = await Promise.all([
    api.resources(project.value, name, 'component'),
    api.movieclips(project.value, name).catch(() => ({ resources: [] as Res[] })),
  ])
  resources.value = r.resources
  movieclips.value = mc.resources
  if (openFirst && r.resources.length) await openComponent(r.resources[0].name)
}

async function openComponent(name: string) {
  error.value = ''
  notice.value = ''
  try {
    const c = await api.component(project.value, currentPkg.value, name)
    comp.value = c
    prunePages()
    crumbs.value = [{ pkg: c.package ?? currentPkg.value, comp: c.component, pages: { ...pageState.value }, selected: [] }]
    selectIds([c.elements[0]?.id ?? ''])
    syncDocUrl()
    syncPageUrl()
  } catch (e) {
    error.value = String(e instanceof Error ? e.message : e)
  }
}

// ---------- 进入子组件 ----------

const pkgIdToName = computed(() => {
  const m = new Map<string, string>()
  for (const [name, p] of Object.entries(info.value?.packages ?? {})) {
    m.set(name, name)
    if (p.id) m.set(p.id, name)
  }
  return m
})

const resCache = new Map<string, Promise<Res[]>>()
function resourcesOf(pkgName: string): Promise<Res[]> {
  const key = `${project.value}|${pkgName}`
  let hit = resCache.get(key)
  if (!hit) {
    hit = api
      .resources(project.value, pkgName)
      .then((r) => r.resources)
      .catch(() => [] as Res[])
    resCache.set(key, hit)
  }
  return hit
}

// 组件实例 → 子组件的（包, 组件名）。官方以 src 资源 id 为准；fileName 可能是旧缓存，
// 只在 src 缺失/查不到时兜底（与 Stage.vue 渲染时的解析口径一致）。
async function resolveChild(elem: Elem | null): Promise<{ package: string; component: string } | null> {
  if (!comp.value || !elem || elem.kind !== 'component' || elem.depth !== 1) return null
  const attrs = elem.attrs ?? {}
  // 跨包引用写了 pkg 但工程里没有这个包 id/名：宁可报错，也不要回退到当前包按 src 误配。
  const pkgRef = (attrs.pkg ?? '').trim()
  const mappedPkg = pkgRef ? pkgIdToName.value.get(pkgRef) : ''
  if (pkgRef && !mappedPkg) return null
  const pkgName = mappedPkg || comp.value.package || currentPkg.value
  const list = (await resourcesOf(pkgName)).filter((r) => r.kind === 'component')
  const base = (s: string) => s.replace(/\\/g, '/').split('/').pop()?.toLowerCase() ?? ''
  const bySrc = attrs.src ? list.find((r) => r.id === attrs.src) : undefined
  if (bySrc) return { package: pkgName, component: bySrc.name }
  const guess = elem.name.toLowerCase().endsWith('.xml') ? elem.name : `${elem.name}.xml`
  for (const want of [attrs.fileName, guess]) {
    if (!want) continue
    const hit = list.find((r) => r.name.toLowerCase() === base(want))
    if (hit) return { package: pkgName, component: hit.name }
  }
  return null
}

function snapshotCurrentCrumb() {
  const c = currentCrumb.value
  if (!c) return
  c.pages = { ...pageState.value }
  c.selected = [...selectedIds.value]
}

function goToCrumb(i: number) {
  const target = crumbs.value[i]
  if (!target || busy.value) return
  snapshotCurrentCrumb()
  busy.value = true
  error.value = ''
  notice.value = ''
  void (async () => {
    try {
      const c = await api.component(project.value, target.pkg, target.comp)
      comp.value = c
      pageState.value = { ...target.pages }
      selectIds(target.selected)
      prunePages()
      crumbs.value = crumbs.value.slice(0, i + 1)
      syncDocUrl()
      syncPageUrl()
    } catch (e) {
      error.value = String(e instanceof Error ? e.message : e)
    } finally {
      busy.value = false
    }
  })()
}

function goUp() {
  if (crumbs.value.length > 1) goToCrumb(crumbs.value.length - 2)
}

async function enterDocument(pkgName: string, compName: string): Promise<boolean> {
  if (entering) return false
  if (crumbs.value.some((c) => c.pkg === pkgName && c.comp === compName)) {
    notice.value = `${pkgName} / ${compName} 已在当前路径里，不能递归进入`
    return false
  }
  const wasBusy = busy.value
  entering = true
  busy.value = true
  try {
    const c = await api.component(project.value, pkgName, compName)
    snapshotCurrentCrumb()
    comp.value = c
    pageState.value = {}
    selectIds([])
    prunePages()
    crumbs.value = [
      ...crumbs.value,
      { pkg: c.package ?? pkgName, comp: c.component, pages: { ...pageState.value }, selected: [] },
    ]
    syncDocUrl()
    syncPageUrl()
    return true
  } catch (e) {
    error.value = String(e instanceof Error ? e.message : e)
    return false
  } finally {
    entering = false
    if (!wasBusy) busy.value = false
  }
}

// 双击进入时先选中这个实例：回到上级后面包屑/选中框都落在它身上。
async function enterChild(elem: Elem | null) {
  if (!elem || busy.value || entering) return
  const target = await resolveChild(elem)
  if (!target) {
    notice.value = `「${elem.name}」不是可进入的组件实例（缺 src/fileName 或资源不存在）`
    return
  }
  await enterDocument(target.package, target.component)
}

function enterSelected() {
  if (selected.value) void enterChild(selected.value)
}

function onCanvasEnter(p: { id: string; name: string }) {
  const el = comp.value?.elements.find((e) => e.depth === 1 && (p.id ? e.id === p.id : e.name === p.name))
  if (!el) return
  if (el.id) selectIds([el.id])
  void enterChild(el)
}

function onListEnter(e: Elem) {
  if (e.depth === 1) void enterChild(e)
}

// 统一走 /api/commands：返回逆命令，直接进撤销栈。成功时刷新组件并保留选中。
async function applyCommands(
  cmds: Command[],
  label: string,
  expect?: Record<string, string>,
) {
  busy.value = true
  error.value = ''
  notice.value = ''
  try {
    const rep = await api.commands({ project: project.value, commands: cmds, expect })
    if (rep.rolled_back) {
      error.value = '写入被回滚：校验发现新错误'
      return null
    }
    if (!rep.written) {
      error.value = '未写入'
      return null
    }
    const keep = [...selectedIds.value]
    if (comp.value) {
      comp.value = await api.component(project.value, comp.value.package ?? currentPkg.value, comp.value.component)
      selectIds(keep)
      if (!selectedIds.value.length) selectIds([comp.value.elements[0]?.id ?? ''])
    }
    const v = await api.validate(project.value)
    issues.value = v.issues
    notice.value = label
    return rep
  } catch (e) {
    error.value = String(e instanceof Error ? e.message : e)
    return null
  } finally {
    busy.value = false
  }
}

async function save() {
  if (!comp.value || !selected.value || !dirty.value.length) return
  saving.value = true
  const attrs = Object.fromEntries(dirty.value)
  const cmds: Command[] = [
    {
      type: 'set',
      package: docPkg.value,
      component: comp.value.component,
      element: selected.value.id || selected.value.name,
      attrs,
    },
  ]
  const rep = await applyCommands(cmds, `已写入 ${Object.keys(attrs).length} 个属性`)
  if (rep) remember(rep)
  saving.value = false
}

async function undo() {
  if (busy.value) return
  const entry = undoStack.value.pop()
  if (!entry) return
  const rep = await applyCommands(entry.commands, '已撤销', entry.expect)
  if (rep) redoStack.value.push({ commands: rep.inverse, expect: rep.files })
  else undoStack.value.push(entry)
}

async function redo() {
  if (busy.value) return
  const entry = redoStack.value.pop()
  if (!entry) return
  const rep = await applyCommands(entry.commands, '已重做', entry.expect)
  if (rep) undoStack.value.push({ commands: rep.inverse, expect: rep.files })
  else redoStack.value.push(entry)
}

function selectIds(ids: string[]) {
  const uniq: string[] = []
  for (const id of ids) {
    if (!id || uniq.includes(id)) continue
    if (comp.value?.elements.some((e) => e.id === id)) uniq.push(id)
  }
  selectedIds.value = uniq
}

function onCanvasSelect(p: { id: string; additive: boolean }) {
  if (p.additive) {
    const cur = selectedIds.value
    selectIds(cur.includes(p.id) ? cur.filter((id) => id !== p.id) : [...cur, p.id])
  } else {
    selectIds([p.id])
  }
}

function onCanvasMarquee(ids: string[]) {
  selectIds(ids)
}

function onListSelect(e: Elem, ev: MouseEvent) {
  onCanvasSelect({ id: e.id, additive: ev.shiftKey })
}

function movieclipDelay(i: number): number {
  const p = movieclipPreview.value
  const base = p?.frames[i]?.delay || 80
  return Math.max(20, base / (p?.speed || 1))
}

function scheduleMovieclip() {
  const preview = movieclipPreview.value
  if (!preview?.playing) return
  if (movieclipTimer) clearTimeout(movieclipTimer)
  movieclipTimer = window.setTimeout(() => {
    const cur = movieclipPreview.value
    if (!cur?.playing) return
    const next = cur.index + 1
    if (next >= cur.frames.length && !cur.loop) {
      movieclipPreview.value = { ...cur, playing: false }
      movieclipTimer = 0
      return
    }
    movieclipPreview.value = { ...cur, index: next % cur.frames.length }
    scheduleMovieclip()
  }, movieclipDelay(preview.index))
}

function rescheduleMovieclip() {
  if (movieclipTimer) clearTimeout(movieclipTimer)
  movieclipTimer = 0
  scheduleMovieclip()
}

function toggleMovieclipPlay() {
  const cur = movieclipPreview.value
  if (!cur) return
  movieclipPreview.value = { ...cur, playing: !cur.playing }
  rescheduleMovieclip()
}

function stepMovieclip(delta: number) {
  const cur = movieclipPreview.value
  if (!cur) return
  const n = cur.frames.length
  movieclipPreview.value = { ...cur, playing: false, index: (cur.index + delta + n) % n }
  rescheduleMovieclip()
}

function seekMovieclip(index: number) {
  const cur = movieclipPreview.value
  if (!cur) return
  const n = cur.frames.length
  const i = Math.max(0, Math.min(n - 1, Math.round(index) || 0))
  movieclipPreview.value = { ...cur, index: i, playing: false }
  rescheduleMovieclip()
}

function setMovieclipSpeed(speed: number) {
  const cur = movieclipPreview.value
  if (!cur) return
  movieclipPreview.value = { ...cur, speed: speed > 0 ? speed : 1 }
  rescheduleMovieclip()
}

function toggleMovieclipLoop() {
  const cur = movieclipPreview.value
  if (!cur) return
  movieclipPreview.value = { ...cur, loop: !cur.loop }
  rescheduleMovieclip()
}

const movieclipDuration = computed(() =>
  (movieclipPreview.value?.frames ?? []).reduce((sum, f) => sum + Math.max(20, f.delay || 80), 0),
)

function onMovieclipSeek(ev: Event) {
  seekMovieclip(Number((ev.target as HTMLInputElement).value))
}

function onMovieclipSpeed(ev: Event) {
  setMovieclipSpeed(Number((ev.target as HTMLSelectElement).value))
}

function closeMovieclip() {
  if (movieclipTimer) clearTimeout(movieclipTimer)
  movieclipTimer = 0
  movieclipPreview.value = null
}

async function previewMovieclip(m: Res) {
  closeMovieclip()
  try {
    const meta = await api.movieclipMeta(project.value, m.package, m.id)
    if (!meta.frames.length) {
      error.value = `${m.name} 没有可预览的帧`
      return
    }
    movieclipPreview.value = {
      name: m.name,
      frames: meta.frames,
      index: 0,
      playing: true,
      loop: true,
      speed: 1,
    }
    scheduleMovieclip()
  } catch (e) {
    error.value = String(e instanceof Error ? e.message : e)
  }
}

async function onCanvasResize(p: { id: string; x: number; y: number; w: number; h: number }) {
  if (!comp.value || busy.value) return
  const cmds: Command[] = [
    {
      type: 'set',
      package: docPkg.value,
      component: comp.value.component,
      element: p.id,
      attrs: { xy: `${p.x},${p.y}`, size: `${p.w},${p.h}` },
    },
  ]
  const rep = await applyCommands(cmds, `已调整尺寸 → ${p.w}×${p.h}`)
  if (rep) remember(rep)
}

// 方向键微调（Shift=10px）；与拖拽同走命令层，撤销一次退一步。
async function nudgeSelection(dx: number, dy: number) {
  if (!comp.value || busy.value) return
  const els = rootSelection.value
  if (!els.length) return
  const cmds: Command[] = els.map((el) => {
    const [x, y] = size(el.attrs.xy)
    return {
      type: 'set',
      package: docPkg.value,
      component: comp.value?.component ?? '',
      element: el.id,
      attrs: { xy: `${x + dx},${y + dy}` },
    }
  })
  const dir = dx < 0 ? '左' : dx > 0 ? '右' : dy < 0 ? '上' : '下'
  const rep = await applyCommands(cmds, `已移动 ${els.length} 个元素 → ${dir} ${Math.abs(dx || dy)}`)
  if (rep) remember(rep)
}

async function onCanvasResizeMany(items: { id: string; x: number; y: number; w: number; h: number }[]) {
  if (!comp.value || busy.value || !items.length) return
  const compName = comp.value.component
  const cmds: Command[] = items.map((t) => ({
    type: 'set',
    package: docPkg.value,
    component: compName,
    element: t.id,
    attrs: { xy: `${t.x},${t.y}`, size: `${t.w},${t.h}` },
  }))
  const rep = await applyCommands(cmds, `已缩放 ${items.length} 个元素`)
  if (rep) remember(rep)
}

async function onCanvasMove(moves: { id: string; x: number; y: number }[]) {
  if (!comp.value || busy.value || !moves.length) return
  const compName = comp.value.component
  const cmds: Command[] = moves.map((m) => ({
    type: 'set',
    package: docPkg.value,
    component: compName,
    element: m.id,
    attrs: { xy: `${m.x},${m.y}` },
  }))
  const label = moves.length > 1 ? `已移动 ${moves.length} 个元素` : `已移动 → ${moves[0].x},${moves[0].y}`
  const rep = await applyCommands(cmds, label)
  if (rep) remember(rep)
}

function structCmd(op: string, element: string, index?: number): Command {
  const cmd: Record<string, unknown> = {
    type: 'struct',
    op,
    package: docPkg.value,
    component: comp.value?.component ?? '',
    element,
  }
  if (index !== undefined) cmd.index = index
  return cmd as Command
}

async function structApply(cmds: Command[], label: string) {
  if (!cmds.length) return null
  const rep = await applyCommands(cmds, label)
  if (rep) remember(rep)
  return rep
}

const ADD_LABEL = { text: '文本', graph: '图形', image: '图片', component: '组件' } as const

// 图片的初始尺寸：package.xml 声明了 width/height（SVG 常见）就用它，否则读位图固有尺寸。
// 9grid 图片也用整图像素尺寸——官方编辑器拖进来的初始框就是源尺寸。
async function imageAssetSize(pkg: string, res: Res): Promise<[number, number]> {
  if (res.width && res.height) return [res.width, res.height]
  const img = new Image()
  img.src = assetUrl({ project: project.value, package: pkg, id: res.id })
  try {
    await img.decode()
  } catch {
    return [0, 0]
  }
  return [img.naturalWidth, img.naturalHeight]
}

const adding = ref(false)
const canAdd = computed(
  () =>
    !busy.value &&
    !adding.value &&
    (newKind.value === 'text' || newKind.value === 'graph' || addChoices.value.length > 0),
)
async function structAdd() {
  if (!comp.value || busy.value || adding.value) return
  adding.value = true
  try {
    const kind = newKind.value
    const pkg = docPkg.value
    const doc = comp.value.component
    let attrs: Record<string, string>
    let name: string = kind
    if (kind === 'text') {
      attrs = { xy: '10,10', size: '80,20', text: 'Text', fontSize: '12', color: '#bdbdbd' }
    } else if (kind === 'graph') {
      attrs = { xy: '10,10', size: '80,40', type: 'rect', lineSize: '1', lineColor: '#ffffff', fillColor: '#3f3f3f' }
    } else {
      const res = addChoices.value.find((r) => resKey(r) === newRes.value)
      if (!res) {
        notice.value = kind === 'image' ? '工程里没有图片资源' : '工程里没有可用组件'
        return
      }
      const resPkg = res.package || pkg
      attrs = { xy: '10,10', src: res.id, fileName: res.name }
      if (resPkg !== pkg) {
        // 官方 XML 的跨包引用写 packageDescription 的 id，不是目录名。
        attrs.pkg = info.value?.packages[resPkg]?.id ?? resPkg
      }
      name = res.name.replace(/\.xml$/i, '')
      if (kind === 'image') {
        const [w, h] = await imageAssetSize(resPkg, res)
        attrs.size = `${w || 100},${h || 100}`
      } else {
        // 组件实例按子组件的声明尺寸落框；拿不到就 100×100（可再 resize）。
        const child = await api.component(project.value, resPkg, res.name).catch(() => null)
        attrs.size = child?.size || '100,100'
      }
    }
    // 读图/读子组件尺寸是异步的：期间换了文档就放弃这次新增，别写错文件。
    if (!comp.value || comp.value.component !== doc || docPkg.value !== pkg) return
    // 插到选中元素之后；没选中就追加到末尾。
    let index: number | undefined
    if (rootSelection.value.length) {
      const order = rootOrder.value
      const max = Math.max(...rootSelection.value.map((e) => order.indexOf(e.id)))
      if (max >= 0) index = max + 1
    }
    const cmd: Record<string, unknown> = {
      type: 'struct',
      op: 'add',
      package: pkg,
      component: comp.value.component,
      kind,
      name,
      attrs,
    }
    if (index !== undefined) cmd.index = index
    const suffix = kind === 'image' || kind === 'component' ? ` ${name}` : ''
    const rep = await structApply([cmd as Command], `已新增${ADD_LABEL[kind]}${suffix}`)
    if (rep) {
      const created = rep.changes.filter((c) => c.kind === 'add_element').map((c) => c.element)
      if (created.length) selectIds(created)
    }
  } finally {
    adding.value = false
  }
}

async function structDelete() {
  if (!comp.value || busy.value) return
  const ids = rootSelection.value.map((e) => e.id)
  if (!ids.length) {
    notice.value = '只支持根级元素（嵌套元素请双击进入子组件）'
    return
  }
  const rep = await structApply(ids.map((id) => structCmd('remove', id)), `已删除 ${ids.length} 个元素`)
  if (rep) selectIds([])
}

async function structClone() {
  if (!comp.value || busy.value) return
  const ids = rootSelection.value.map((e) => e.id)
  if (!ids.length) {
    notice.value = '只支持根级元素（嵌套元素请双击进入子组件）'
    return
  }
  const rep = await structApply(ids.map((id) => structCmd('clone', id)), `已克隆 ${ids.length} 个元素`)
  if (rep) {
    const created = rep.changes.filter((c) => c.kind === 'clone_element').map((c) => c.element)
    selectIds(created.length ? created : ids)
  }
}

async function structMove(dir: -1 | 1) {
  if (!comp.value || busy.value) return
  const ids = rootSelection.value.map((e) => e.id)
  if (!ids.length) {
    notice.value = '只支持根级元素（嵌套元素请双击进入子组件）'
    return
  }
  const sel = new Set(ids)
  const order = rootOrder.value.slice()
  const cmds: Command[] = []
  if (dir < 0) {
    for (let i = 1; i < order.length; i++) {
      if (!sel.has(order[i]) || sel.has(order[i - 1])) continue
      cmds.push(structCmd('move', order[i], i - 1))
      const [x] = order.splice(i, 1)
      order.splice(i - 1, 0, x)
    }
  } else {
    for (let i = order.length - 2; i >= 0; i--) {
      if (!sel.has(order[i]) || sel.has(order[i + 1])) continue
      cmds.push(structCmd('move', order[i], i + 1))
      const [x] = order.splice(i, 1)
      order.splice(i + 1, 0, x)
    }
  }
  if (!cmds.length) {
    notice.value = dir < 0 ? '已经到顶' : '已经到底'
    return
  }
  await structApply(cmds, `${dir < 0 ? '上移' : '下移'} ${ids.length} 个元素`)
}

function onKey(e: KeyboardEvent) {
  const t = e.target as HTMLElement | null
  const inField = !!t && /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)
  if (movieclipPreview.value && !inField) {
    if (e.key === 'Escape') {
      e.preventDefault()
      closeMovieclip()
      return
    }
    if (e.key === ' ') {
      e.preventDefault()
      toggleMovieclipPlay()
      return
    }
    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault()
      stepMovieclip(e.key === 'ArrowLeft' ? -1 : 1)
      return
    }
  }
  if (inField) return
  if (e.key === 'Escape') {
    if (selectedIds.value.length) {
      e.preventDefault()
      selectIds([])
      return
    }
    if (crumbs.value.length > 1) {
      e.preventDefault()
      goUp()
    }
    return
  }
  if (e.ctrlKey || e.metaKey) {
    const k = e.key.toLowerCase()
    if (k === 'z') {
      e.preventDefault()
      if (e.shiftKey) redo()
      else undo()
    } else if (k === 'y') {
      e.preventDefault()
      redo()
    } else if (k === 'd') {
      e.preventDefault()
      void structClone()
    } else if (k === 'a') {
      e.preventDefault()
      selectIds(rootOrder.value)
    }
    return
  }
  if (e.key === 'Delete' || e.key === 'Backspace') {
    e.preventDefault()
    void structDelete()
    return
  }
  if (e.key.startsWith('Arrow')) {
    if (!rootSelection.value.length) return
    e.preventDefault()
    const step = e.shiftKey ? 10 : 1
    const [dx, dy] =
      e.key === 'ArrowLeft'
        ? [-step, 0]
        : e.key === 'ArrowRight'
          ? [step, 0]
          : e.key === 'ArrowUp'
            ? [0, -step]
            : [0, step]
    void nudgeSelection(dx, dy)
  }
}

function revert() {
  if (selected.value) draft.value = { ...selected.value.attrs }
}

onMounted(() => {
  window.addEventListener('keydown', onKey)
  open()
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  if (movieclipTimer) clearTimeout(movieclipTimer)
})
</script>

<template>
  <div class="layout">
    <div class="top">
      <input v-model="project" placeholder="FGUI 工程目录（含 assets/ 与 *.fairy）" @keyup.enter="open" />
      <button :disabled="busy" @click="open">{{ busy ? '打开中…' : '打开' }}</button>
      <button :disabled="!undoStack.length || busy" @click="undo">
        撤销{{ undoStack.length ? ` (${undoStack.length})` : '' }}
      </button>
      <button :disabled="!redoStack.length || busy" @click="redo">
        重做{{ redoStack.length ? ` (${redoStack.length})` : '' }}
      </button>
      <span v-if="info" style="color: var(--dim)">{{ info.root }}</span>
    </div>

    <div class="main">
      <div class="col">
        <div class="section-title">包</div>
        <div
          v-for="p in packages"
          :key="p"
          class="pkg"
          :class="{ active: p === currentPkg }"
          @click="pickPackage(p)"
        >
          {{ p }}
          <span style="color: var(--dim); font-size: 11px">
            · {{ info?.packages[p].resources }} 资源
          </span>
        </div>
        <template v-if="currentPkg">
          <div class="section-title" style="top: 31px">组件</div>
          <div style="padding: 6px 10px">
            <input v-model="filter" placeholder="过滤组件…" style="width: 100%" />
          </div>
          <div
            v-for="c in components"
            :key="c.id"
            class="comp"
            :class="{ active: comp?.component === c.name }"
            :title="c.name"
            @click="openComponent(c.name)"
          >
            {{ c.name }}
          </div>
          <template v-if="movieclips.length">
            <div class="section-title" style="padding: 8px 10px 0">动效资源</div>
            <div
              v-for="m in movieclips"
              :key="m.id"
              class="comp"
              :title="m.name"
              @click="previewMovieclip(m)"
            >
              {{ m.name }}
            </div>
          </template>
        </template>
      </div>

      <div class="col">
        <div class="section-title">预览</div>
        <div v-if="comp" class="crumbs">
          <button class="crumb-up" :disabled="busy || crumbs.length < 2" title="返回上级（Esc）" @click="goUp">←</button>
          <template v-for="(c, i) in crumbs" :key="i">
            <span v-if="i" class="crumb-sep">›</span>
            <button
              class="crumb"
              :class="{ current: i === crumbs.length - 1 }"
              :disabled="busy || i === crumbs.length - 1"
              @click="goToCrumb(i)"
            >
              <span class="crumb-pkg">{{ c.pkg }}</span> / {{ c.comp }}
            </button>
          </template>
          <span style="flex: 1" />
          <button
            class="crumb-enter"
            :disabled="busy || !selectedChild"
            title="也可以双击画布上的组件实例或元素列表"
            @click="enterSelected"
          >
            进入子组件
          </button>
        </div>
        <Stage
          ref="stageRef"
          :comp="comp"
          :project="project"
          :pkg="comp?.package ?? currentPkg"
          :pages="pageState"
          :selected-ids="selectedIds"
          :show-grid="showGrid"
          :snap-to-grid="snapToGrid"
          :grid-size="gridSize"
          @select="onCanvasSelect"
          @marquee="onCanvasMarquee"
          @move="onCanvasMove"
          @resize="onCanvasResize"
          @resize-many="onCanvasResizeMany"
          @enter="onCanvasEnter"
        />
        <div class="section-title">
          {{ comp ? `${comp.package} / ${comp.component}` : '元素' }}
          <span v-if="comp" style="color: var(--dim); text-transform: none; letter-spacing: 0">
            · {{ comp.elements.length }} 个
          </span>
        </div>
        <div class="structbar">
          <select v-model="newKind" :disabled="busy" class="kind">
            <option value="text">文本</option>
            <option value="graph">图形</option>
            <option value="image">图片</option>
            <option value="component">组件</option>
          </select>
          <select
            v-if="newKind === 'image' || newKind === 'component'"
            v-model="newRes"
            :disabled="busy || !addChoices.length"
            class="res"
            :title="addChoices.length ? '选择资源（跨包会写 pkg）' : '工程里没有这类资源'"
          >
            <option v-for="r in addChoices" :key="resKey(r)" :value="resKey(r)">
              {{ resLabel(r) }}
            </option>
          </select>
          <button :disabled="!canAdd" @click="structAdd">新增</button>
          <span v-if="(newKind === 'image' || newKind === 'component') && !addChoices.length" class="hint">
            工程内无此类资源
          </span>
          <span class="sep" />
          <button :disabled="!canStruct" @click="structDelete">删除</button>
          <button :disabled="!canStruct" @click="structClone">克隆</button>
          <button :disabled="!canStruct" @click="structMove(-1)">上移</button>
          <button :disabled="!canStruct" @click="structMove(1)">下移</button>
          <span v-if="selectedIds.length && !rootSelection.length" class="hint">仅根级元素</span>
        </div>
        <div v-if="error" class="empty" style="color: var(--red)">{{ error }}</div>
        <div v-else-if="!comp" class="empty">左侧选一个组件</div>
        <div class="elems">
          <div
            v-for="e in comp?.elements ?? []"
            :key="e.id + e.depth"
            class="elem"
            :class="{ active: selectedIds.includes(e.id) }"
            :style="{ paddingLeft: `${10 + (e.depth - 1) * 14}px` }"
            :title="e.kind === 'component' && e.depth === 1 ? '双击进入子组件' : undefined"
            @click="onListSelect(e, $event)"
            @dblclick="onListEnter(e)"
          >
            <span class="kind">{{ e.kind }}</span>
            <span class="name">{{ e.name }}</span>
            <span class="id">{{ e.id }}</span>
            <span v-if="e.kind === 'component' && e.depth === 1" class="enter-mark">›</span>
          </div>
        </div>
      </div>

      <div class="col">
        <div class="section-title">
          属性 · {{ selected?.name ?? '' }}
          <span v-if="selectedIds.length > 1" style="color: var(--dim); text-transform: none">
            · 已选 {{ selectedIds.length }} 个
          </span>
          <span v-if="dirty.length" style="color: var(--accent); text-transform: none">
            · {{ dirty.length }} 项待保存
          </span>
        </div>
        <div v-if="!selected" class="empty">选一个元素</div>
        <div v-else class="attrs">
          <div v-for="[k, v] in selectedAttrs" :key="k" class="attr">
            <span class="k">{{ k }}</span>
            <input v-model="draft[k]" :placeholder="v" />
          </div>
          <div class="savebar">
            <button :disabled="!dirty.length || saving" @click="save">
              {{ saving ? '保存中…' : '保存' }}
            </button>
            <button :disabled="!dirty.length" @click="revert">撤销</button>
            <span v-if="notice" class="ok">{{ notice }}</span>
            <span v-if="error" class="err">{{ error }}</span>
          </div>
        </div>

        <template v-if="comp && comp.controllers.length">
          <div class="section-title">控制器</div>
          <div v-for="c in comp.controllers" :key="c.name" class="page-row">
            <span class="k">{{ c.name }}</span>
            <div class="page-btns">
              <button
                v-for="p in pageOptions(c)"
                :key="p.id"
                class="page-btn"
                :class="{ on: currentPage(c) === p.id }"
                @click="setPage(c, p.id)"
              >
                {{ p.name }}
              </button>
            </div>
          </div>
        </template>

        <template v-if="comp && comp.transitions?.length">
          <div class="section-title">动效</div>
          <div class="page-row">
            <span class="k">预览</span>
            <div class="page-btns">
              <button
                v-for="t in comp.transitions"
                :key="t.name"
                class="page-btn"
                :title="`${t.items.length} 项${t.autoPlay ? ` · autoPlay${t.autoPlayRepeat === -1 ? ' (循环)' : ''}` : ''}`"
                @click="stageRef?.playTransition(t)"
              >
                {{ t.name || 'transition' }}{{ t.autoPlay ? ' ·auto' : '' }}
              </button>
              <button class="page-btn" @click="stageRef?.stopTransition()">停止</button>
            </div>
          </div>
        </template>

        <template v-if="issues.length">
          <div class="section-title">校验（{{ errorCount }} 错误）</div>
          <div v-for="(i, idx) in issues" :key="idx" class="issue">
            <div class="where">{{ i.package }} / {{ i.component }} / {{ i.element }}</div>
            <div>{{ i.message }}</div>
          </div>
        </template>
      </div>
    </div>

    <div class="status">
      <span>包 {{ packages.length }}</span>
      <span v-if="info">资源 {{ Object.values(info.packages).reduce((a, p) => a + p.resources, 0) }}</span>
      <span v-if="comp">元素 {{ comp.elements.length }}</span>
      <span :class="errorCount ? 'err' : 'ok'">
        {{ errorCount ? `校验 ${errorCount} 错误` : '校验通过' }}
      </span>
    </div>

    <div v-if="movieclipPreview" class="movieclip-modal" @click.self="closeMovieclip">
      <div class="movieclip-card">
        <img
          :src="movieclipPreview.frames[movieclipPreview.index]?.png"
          :alt="movieclipPreview.name"
        />
        <div class="movieclip-controls">
          <button class="page-btn" @click="toggleMovieclipPlay">
            {{ movieclipPreview.playing ? '暂停' : '播放' }}
          </button>
          <button class="page-btn" title="上一帧（←）" @click="stepMovieclip(-1)">◀</button>
          <button class="page-btn" title="下一帧（→）" @click="stepMovieclip(1)">▶</button>
          <input
            class="mc-range"
            type="range"
            min="0"
            :max="movieclipPreview.frames.length - 1"
            :value="movieclipPreview.index"
            aria-label="帧"
            @input="onMovieclipSeek"
          />
          <span class="mc-frame">
            {{ movieclipPreview.index + 1 }}/{{ movieclipPreview.frames.length }}
          </span>
        </div>
        <div class="movieclip-cap">
          <span>
            {{ movieclipPreview.name }} · {{ movieclipPreview.frames[movieclipPreview.index]?.delay || 0 }}ms
            · 共 {{ movieclipDuration }}ms
          </span>
          <label class="mc-loop" title="循环（空格播放/暂停，←→ 切帧）">
            <input type="checkbox" :checked="movieclipPreview.loop" @change="toggleMovieclipLoop" />
            循环
          </label>
          <select class="mc-speed" :value="String(movieclipPreview.speed)" @change="onMovieclipSpeed">
            <option value="0.5">0.5×</option>
            <option value="1">1×</option>
            <option value="2">2×</option>
          </select>
          <button class="page-btn" @click="closeMovieclip">关闭</button>
        </div>
      </div>
    </div>
  </div>
</template>
