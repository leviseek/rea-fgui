<script setup lang="ts">
import { computed, nextTick, onMounted, onBeforeUnmount, ref, watch } from 'vue'
import {
  AnimationState,
  AnimationStateData,
  AtlasAttachmentLoader,
  CanvasTexture,
  Skeleton,
  SkeletonBinary,
  SkeletonJson,
  TextureAtlas,
} from '@esotericsoftware/spine-canvas'
import {
  api,
  assetUrl as apiAssetUrl,
  type Comp,
  type Elem,
  type Res,
  type MovieclipFrame,
  type TransitionInfo,
} from './api'
import {
  color,
  colorSpec,
  drawNineSlice,
  num,
  roundHalfEven,
  size,
  size4,
} from './render/geometry'
import {
  componentAt,
  handlePoints,
  hitIndex,
  hitTest,
  inputOwnerAt,
  isInputSource,
  RESIZE_CURSOR,
  rootOwnerAt,
  uiOwnerAt,
  type ResizeDir,
  type SceneItem,
  type ScenePolygon,
} from './render/hit'
import { drawSpineSoftware } from './render/spineRaster'
import { drawDragonBones, parseDragonTex, type DragonTex } from './render/dragonBones'
import {
  computeGearHidden,
  firstPage,
  gearValue,
  parseControllerOverrides,
} from './render/layout'
import { drawEditorOverlay } from './render/overlay'
import {
  evenPoints,
  graphPolygon,
  inverseTransformPoint,
  regularVertices,
  transformPoint,
  type Mat2D,
} from './render/polygon'
import {
  destroyPixi,
  hidePixi,
  renderPixi,
  type PixiBackground,
  type PixiItem,
  type PixiMatrix,
  type PixiPlan,
} from './render/pixi'
import {
  easeFn,
  secondsToFrames,
  transitionFps,
  transitionFrame,
  itemProgress,
  itemSpan,
  mixColor,
  type TimedItem,
} from './render/transition'
import {
  atlasCount,
  atlasImageCount,
  atlasKey,
  atlasStats,
  atlasTextWidth,
  chromeListBitmap,
  getAtlas,
  getAtlasByKey,
  hardAtlas,
  resetAtlasStats,
  setAtlas,
  setAtlasRuntimeMode,
  tintedAtlas,
  tintedRaster,
  type AtlasData,
  type AtlasIndex,
} from './render/atlas'
import {
  setAtlasWidthProvider,
  textAdvance,
  textMeasureWidth,
  textNaturalBox,
} from './render/text'

const props = defineProps<{
  comp: Comp | null
  project: string
  /** 活跃分支（空 = 主干）；用于资源 URL/组件缓存隔离，避免切分支后吃旧图。 */
  branch?: string
  pkg: string
  pages?: Record<string, string>
  selectedIds?: string[]
  transparent?: boolean
  /** 运行时列表滚动（P4.6）：PopupMenu 等设计高度小于内容高度的列表。 */
  listScroll?: boolean
  /** 运行时树选中项（P4.17）：注入按钮选中页，供 LibraryView 使用。 */
  treeSelected?: number
  /** 编辑器缩放倍数（菜单 View → Zoom In/Out/Reset）。 */
  zoom?: number
  /** 显示网格（View → Toggle show grid / Canvas Settings）。 */
  showGrid?: boolean
  /** 拖拽/resize 吸附到网格（View → Toggle snap to grid）。 */
  snapToGrid?: boolean
  /** 网格大小（设计单位，官方 CanvasSettingsPanel 默认 30）。 */
  gridSize?: number
  /** 网格亮度 0..100（官方 gridColor）。 */
  gridColor?: number
  /** Graph 多边形/正多边形编辑：选中的元素、当前顶点与“锁定形状”。 */
  polygonEdit?: { id: string; index: number; locked: boolean } | null
}>()
const emit = defineEmits<{
  select: [p: { id: string; additive: boolean }]
  marquee: [ids: string[]]
  move: [moves: { id: string; x: number; y: number }[]]
  resize: [p: { id: string; x: number; y: number; w: number; h: number }]
  'resize-many': [items: { id: string; x: number; y: number; w: number; h: number }[]]
  enter: [p: { id: string; name: string }]
  hit: [p: { raw: any; owner: any; comp?: any; clientX?: number; clientY?: number }]
  hover: [p: { text: string; clientX: number; clientY: number } | null]
  rendered: [p: { key: string }]
  /** TextArea 的大文本编辑按钮（官方 textEdit 图标）。 */
  'edit-text': [p: { id: string; name: string }]
  /** 输入控件失焦/回车提交（Canvas Settings 等即时生效字段用）。 */
  'input-commit': [p: { id: string; name: string; value: string }]
  /** 双击 polygon/regular graph，或点面板 polygonEdit 进入顶点编辑。 */
  'polygon-enter': [p: { id: string }]
  /** 双击空白退出顶点编辑。 */
  'polygon-exit': []
  /** 点选顶点（面板 pointIndex 跟随）。 */
  'polygon-vertex': [p: { id: string; index: number }]
  /** 拖动顶点后的完整局部点对（polygon）。 */
  'polygon-points': [p: { id: string; points: number[] }]
  /** 拖动正多边形顶点后的完整 distances（regular）。 */
  'polygon-distances': [p: { id: string; distances: number[] }]
}>()

const wrap = ref<HTMLDivElement | null>(null)
const pixiHost = ref<HTMLDivElement | null>(null)
const canvas = ref<HTMLCanvasElement | null>(null)
const overlay = ref<HTMLCanvasElement | null>(null)
const zoom = ref(1)
// 最近一次 render 的组件逻辑尺寸；captureRect 用它把画布像素换算回组件坐标。
let rootCanvasW = 1
let rootCanvasH = 1
const missing = ref(0)
const flat = computed(() => new URLSearchParams(location.search).has('flat'))
const inputStyle = computed(() => {
  const f = inputFocus.value
  if (!f) return {}
  const z = zoom.value
  return {
    left: `${f.x * z}px`,
    top: `${f.y * z}px`,
    width: `${Math.max(24, f.w * z)}px`,
    height: `${Math.max(12, f.h * z)}px`,
    fontSize: `${Math.max(10, Math.min(18, f.h * z * 0.62))}px`,
  }
})
type ListRect = {
  key: string
  x: number
  y: number
  w: number
  h: number
  viewW: number
  viewH: number
  contentW: number
  contentH: number
  dir: string
}
type ScrollBarRect = {
  key: string
  axis: 'v' | 'h'
  x: number
  y: number
  w: number
  h: number
  gripX: number
  gripY: number
  gripW: number
  gripH: number
  max: number
}
const scrollOffsets = new Map<string, number>()
let listRects: ListRect[] = []
let scrollBars: ScrollBarRect[] = []
let scrollBarDrag: {
  bar: ScrollBarRect
  startX: number
  startY: number
  startOff: number
  moved: boolean
} | null = null
type TreeMeta = { levels: number[]; parents: number[] }
const treeMeta = new Map<string, TreeMeta>()
const collapsedTree = new Set<string>()
type InputFocus = {
  id: string
  name: string
  x: number
  y: number
  w: number
  h: number
  value: string
  /** TextArea 用多行 textarea；其余输入仍用单行 input。 */
  multiline: boolean
}
const textInputValues = new Map<string, string>()
// 面板文本覆盖（搜索计数、日志等运行期显示），只用于 shell 的官方面板。
const textOverrides = new Map<string, string>()
// 运行时 List 的 selectionController 页覆盖（P4.22）：点击官方页签列表时切换宿主控制器。
const runtimePages = new Map<string, string>()
// 官方属性面板的复选框：按实例 id/name 覆盖子组件控制器页（visible/grayed/touchable）。
const componentPageOverrides = new Map<string, Record<string, string>>()
const componentTitleOverrides = new Map<string, string>()
// ComboBox 运行时选中项覆盖（key = 实例 id/name）；Popup 选择后由 Shell 写回。
const comboTitleOverrides = new Map<string, string>()
const comboItemsOverrides = new Map<string, string[]>()
const inputFocus = ref<InputFocus | null>(null)
const inputEl = ref<HTMLInputElement | HTMLTextAreaElement | null>(null)
const gridUnit = computed(() => Math.max(2, Math.round(Number(props.gridSize ?? 30) || 30)))
const gridBrightness = computed(() =>
  Math.max(0, Math.min(100, Number(props.gridColor ?? 30) || 0)),
)
// 实验渲染后端：?renderer=pixi 时尝试用 PixiJS 重画同一份 scene；不支持则整体回退 Canvas2D。
const pixiMode = new URLSearchParams(location.search).get('renderer') === 'pixi'
const pixiState = ref<{ ok: boolean; reason?: string } | null>(null)
let pixiOps: PixiItem[] = []
let pixiUnsupported: string | null = null
function recordPixi(item: PixiItem) {
  if (pixiMode) pixiOps.push(item)
}
function unsupportedPixi(reason: string) {
  if (pixiMode && !pixiUnsupported) pixiUnsupported = reason
}
function pixiMatrixOf(ctx: CanvasRenderingContext2D): PixiMatrix {
  const m = ctx.getTransform()
  return [m.a, m.b, m.c, m.d, m.e, m.f]
}
const trace: unknown[] = []

// 渲染时记录的场景快照（画布像素坐标，含缩放/嵌套位移/旋转后的 AABB）。
// P2 的命中测试只吃这份数据，不再从 attrs 重新推一遍布局。
let scene: SceneItem[] = []
// 运行时 list 预览：?runtime=1&listItems=<name|id>:<count> 用 defaultItem 复刻 N 项，
// 模拟代码 AddItem；不是游戏数据绑定，只影响查看器预览。
let listRuntimeCounts = new Map<string, number>()
const listRuntimeItems = new Map<string, Record<string, string>[]>()
// movieclip 预览：?runtime=1&mc=<name|id>:<frame> 定格到指定帧；没给就画第 0 帧。
let mcFrameMap = new Map<string, number>()
const mcFrameCache = new Map<string, MovieclipFrame[]>()
const resListCache = new Map<string, Res[]>()
const spineCache = new Map<string, any>()
const dragonCache = new Map<string, { ske: any; tex: DragonTex; image: HTMLImageElement } | null>()

async function packageResources(pkg: string): Promise<Res[]> {
  const hit = resListCache.get(pkg)
  if (hit) return hit
  const r = await api.resources(props.project, pkg)
  resListCache.set(pkg, r.resources ?? [])
  return r.resources ?? []
}

/** 解析 Spine 4.2 的 JSON/二进制骨架 + atlas + 纹理（loader3D 用）。 */
async function loadSpineData(pkg: string, spineId: string, requireIds: string[]): Promise<any | null> {
  const key = `${pkg}|${spineId}`
  if (spineCache.has(key)) return spineCache.get(key)!
  const all = await packageResources(pkg)
  const byId = new Map(all.map((r) => [r.id, r]))
  const spine = byId.get(spineId)
  if (!spine) return null
  const req = (requireIds.length ? requireIds : spine.require ?? [])
    .map((id) => byId.get(id))
    .filter(Boolean) as Res[]
  const atlasRes = req.find((r) => r.kind === 'misc' && /\.atlas$/i.test(r.name))
  const texRes = req.filter((r) => r.kind === 'image')
  if (!atlasRes) return null
  let data: any = null
  try {
    const atlasText = await fetch(assetUrl(pkg, atlasRes.id)).then((r) => r.text())
    const atlas = new TextureAtlas(atlasText)
    for (const page of atlas.pages) {
      const match = texRes.find((r) => r.name.toLowerCase() === page.name.toLowerCase()) ?? texRes[0]
      if (!match) continue
      const img = await loadImage(assetUrl(pkg, match.id))
      if (img) page.setTexture(new CanvasTexture(img))
    }
    const bytes = await fetch(assetUrl(pkg, spineId)).then((r) => r.arrayBuffer())
    if (/\.json$/i.test(spine.name)) {
      data = new SkeletonJson(new AtlasAttachmentLoader(atlas)).readSkeletonData(
        new TextDecoder().decode(bytes),
      )
    } else {
      data = new SkeletonBinary(new AtlasAttachmentLoader(atlas)).readSkeletonData(new Uint8Array(bytes))
    }
  } catch (err) {
    data = null
  }
  spineCache.set(key, data)
  return data
}

/** 解析 DragonBones 4.0 的 JSON + texture JSON + PNG（loader3D setup pose 用）。 */
async function loadDragonData(pkg: string, dragonId: string, requireIds: string[]): Promise<{ ske: any; tex: DragonTex; image: HTMLImageElement } | null> {
  const key = `${pkg}|${dragonId}`
  if (dragonCache.has(key)) return dragonCache.get(key)!
  const all = await packageResources(pkg)
  const byId = new Map(all.map((r) => [r.id, r]))
  const dragon = byId.get(dragonId)
  if (!dragon) return null
  const req = (requireIds.length ? requireIds : dragon.require ?? []).map((id) => byId.get(id)).filter(Boolean) as Res[]
  const texJson = req.find((r) => r.kind === 'misc' && /\.json$/i.test(r.name))
  const imgRes = req.find((r) => r.kind === 'image')
  if (!texJson || !imgRes) return null
  try {
    const ske = await fetch(assetUrl(pkg, dragonId)).then((r) => r.json())
    const texRaw = await fetch(assetUrl(pkg, texJson.id)).then((r) => r.json())
    const image = await loadImage(assetUrl(pkg, imgRes.id))
    if (!image) return null
    const data = { ske, tex: parseDragonTex(texRaw), image }
    dragonCache.set(key, data)
    return data
  } catch {
    dragonCache.set(key, null)
    return null
  }
}

/** GLoader3D 的 align/vAlign/fill：返回内容在 loader 框内的偏移与缩放。 */
function loader3dPlacement(
  attrs: Record<string, string>,
  w: number,
  h: number,
  srcW: number,
  srcH: number,
): { nx: number; ny: number; sx: number; sy: number } {
  const sw = Math.max(1, srcW || 0)
  const sh = Math.max(1, srcH || 0)
  const fill = String(attrs.fill ?? 'none')
  let sx = 1
  let sy = 1
  if (fill !== 'none' && w > 0 && h > 0) {
    sx = w / sw
    sy = h / sh
    if (fill === 'scaleMatchHeight') sx = sy
    else if (fill === 'scaleMatchWidth') sy = sx
    else if (fill === 'scale' || fill === 'scaleNoBorder') {
      const s = fill === 'scale' ? Math.min(sx, sy) : Math.max(sx, sy)
      sx = s
      sy = s
    }
    if (attrs.shrinkOnly === 'true') {
      sx = Math.min(1, sx)
      sy = Math.min(1, sy)
    }
  }
  const cw = sw * sx
  const ch = sh * sy
  let nx = 0
  let ny = 0
  if (attrs.align === 'center') nx = Math.floor((w - cw) / 2)
  else if (attrs.align === 'right') nx = w - cw
  if (attrs.vAlign === 'middle') ny = Math.floor((h - ch) / 2)
  else if (attrs.vAlign === 'bottom') ny = h - ch
  return { nx, ny, sx, sy }
}

/** 按官方 SpineLoader 语义画 loader3D：localPosition=(anchor.x,-anchor.y)、scale=1/asset.scale。 */
function drawSpine(
  ctx: CanvasRenderingContext2D,
  data: any,
  x: number,
  y: number,
  w: number,
  h: number,
  attrs: Record<string, string>,
  anchorRaw: string | null | undefined,
) {
  const skel = new Skeleton(data)
  skel.setToSetupPose()
  const skin = String(attrs.skin ?? '').trim()
  if (skin) {
    try {
      skel.setSkinByName(skin)
      skel.setSlotsToSetupPose()
    } catch {}
  }
  const anim = String(attrs.animation ?? '').trim()
  if (anim) {
    try {
      const state = new AnimationState(new AnimationStateData(data))
      state.setAnimation(0, anim, attrs.loop !== 'false')
      const entry = state.getCurrent(0)
      const end = entry?.animationEnd ?? entry?.animation?.duration ?? 0
      const start = entry?.animationStart ?? 0
      const dur = Math.max(0, end - start)
      // 官方 frame 是 0..100 的百分比，不是帧号；?spineTime=<ms> 可定格。
      let pct = Math.max(0, Math.min(100, Number(attrs.frame ?? 0))) / 100
      const fixed = new URLSearchParams(location.search).get('spineTime')
      if (fixed !== null && Number.isFinite(Number(fixed)) && dur > 0) {
        pct = Math.max(0, Number(fixed) / 1000 / dur)
      } else if (runtimeMode && String(attrs.playing ?? '') === 'true' && dur > 0) {
        skeletonActive = true
        pct = ((performance.now() - animStart) / 1000) % dur / dur
      }
      state.update(start + dur * pct)
      state.apply(skel)
    } catch {}
  }
  const [ax, ay] = (anchorRaw ?? '').split(',').map((v) => Number(v.trim()))
  const anchorX = Number.isFinite(ax) ? ax : 0
  const anchorY = Number.isFinite(ay) ? ay : 0
  // Canvas Y-down：官方 localPosition (ax,-ay) + GoWrapper 的 Y 翻转等价于 y=ay、scaleY=-1。
  // 诊断：官方 loader3D 经过 GoWrapper 的相机/RenderTexture，资源 anchor 不等于最终
  // 画布坐标（alien fixture 官方等效 y=374，而资源是 380）。默认仍按资源值。
  const anchorXOverride = new URLSearchParams(location.search).get('spineAnchorX')
  skel.x = anchorXOverride !== null ? Number(anchorXOverride) : anchorX
  const anchorYOverride = new URLSearchParams(location.search).get('spineAnchorY')
  skel.y = anchorYOverride !== null ? Number(anchorYOverride) : anchorY
  skel.scaleX = 1
  skel.scaleY = -1
  skel.updateWorldTransform()
  const dw = Math.max(1, Math.round(w > 0 ? w : data.width || 16))
  const dh = Math.max(1, Math.round(h > 0 ? h : data.height || 16))
  const off = document.createElement('canvas')
  off.width = dw
  off.height = dh
  const octx = off.getContext('2d')
  if (!octx) return
  // 官方 Unity GPU 的软件近似：逐像素三角形 + 双线性采样（见 render/spineRaster.ts）。
  const qp = new URLSearchParams(location.search)
  // 默认官方 straight+One 混合；spinePma=0 / spineSS=2|4 仅用于 A/B 诊断。
  if (qp.get('spineOfficial') !== '0') {
    // 官方 Spine/Skeleton 材质：no _STRAIGHT_ALPHA_INPUT + One/OneMinusSrcAlpha。
    // 非 PMA atlas 输入 straight，shader 不预乘；PMA atlas 才预乘。直接在当前背景上 One 混合。
    let backdrop: ImageData | null = null
    try { backdrop = ctx.getImageData(x, y, dw, dh) } catch { backdrop = null }
    if (backdrop) {
      const r = drawSpineSoftware(octx, skel, dw, dh, true, 1, false, backdrop, true)
      ctx.putImageData(r.image, x, y)
      return
    }
  }
  drawSpineSoftware(octx, skel, dw, dh, qp.get('spinePma') !== '0', Number(qp.get('spineSS') ?? 1))
  ctx.drawImage(off, x, y, dw, dh)
}
// movieclip 播放：?runtime=1 默认按 .jta 的 delay 循环；mcTime=<ms> 定格到播放时刻，
// mc=<name>:<frame> 直接定格到帧（官方向导用）。
let mcTimeMs: number | null = null
let mcStart = 0
let mcCompKey = ''
let mcRaf = 0
let mcLastRender = 0
// Spine / DragonBones 运行时播放：同一个组件用一条共享时钟，按资源时长取模。
let skeletonRaf = 0
let skeletonLastRender = 0
let skeletonActive = false
let animStart = 0
let animCompKey = ''

/** 按 .jta 的 delay 求播放到 ms 时的帧号（循环）。 */
function movieclipFrameAt(frames: MovieclipFrame[], ms: number): number {
  if (!frames.length) return 0
  const total = frames.reduce((sum, f) => sum + Math.max(1, f.delay || 0), 0)
  let t = total > 0 ? Math.max(0, ms) % total : 0
  for (let i = 0; i < frames.length; i++) {
    const d = Math.max(1, frames[i].delay || 0)
    if (t < d) return i
    t -= d
  }
  return frames.length - 1
}

// 选中框 / 拖拽预览画在**独立 overlay canvas** 上：主 canvas 的像素（抓图基准）不受交互影响。
type DragTarget = { id: string; x: number; y: number; w: number; h: number }
let drag: {
  targets: DragTarget[]
  primary: DragTarget
  item: SceneItem
  startX: number
  startY: number
  dx: number
  dy: number
  moved: boolean
  cw: number
  ch: number
  snapDx: number
  snapDy: number
  guideX: number | null
  guideY: number | null
  alt: boolean
} | null = null
let marquee: { x0: number; y0: number; x1: number; y1: number } | null = null

type VertexDrag = {
  id: string
  index: number
  type: 'polygon' | 'regular'
  matrix: Mat2D
  locked: boolean
  points: number[]
  distances: number[]
  sides: number
  startAngle: number
  centerX: number
  centerY: number
  radius: number
  startLocal: { x: number; y: number }
  draftPoints: number[]
  draftDistances: number[]
  moved: boolean
}
let vertexDrag: VertexDrag | null = null

/** 当前选中的可编辑 graph（场景里的 polygon 快照）。 */
function polygonScene(): { item: SceneItem; poly: ScenePolygon } | null {
  const id = props.polygonEdit?.id
  if (!id) return null
  const item = scene.find((s) => s.id === id && s.depth === 0 && s.polygon)
  return item?.polygon ? { item, poly: item.polygon } : null
}

function polyVerticesFor(
  poly: ScenePolygon,
  points: number[],
  distances: number[],
): { x: number; y: number }[] {
  const local =
    poly.type === 'regular'
      ? regularVertices(poly.width, poly.height, poly.sides, poly.startAngle, distances)
      : points
  const out: { x: number; y: number }[] = []
  for (let i = 0; i + 1 < local.length; i += 2) {
    out.push(transformPoint(poly.matrix, local[i], local[i + 1]))
  }
  return out
}

/** overlay 用的顶点：拖动中优先用草稿，松手后回到 scene 快照。 */
function polygonOverlay(): {
  vertices: { x: number; y: number }[]
  index: number
  locked: boolean
  type: 'polygon' | 'regular'
} | null {
  const base = polygonScene()
  if (!base) return null
  const edit = props.polygonEdit
  if (vertexDrag && vertexDrag.id === base.item.id) {
    return {
      vertices: polyVerticesFor(base.poly, vertexDrag.draftPoints, vertexDrag.draftDistances),
      index: vertexDrag.index,
      locked: vertexDrag.locked,
      type: base.poly.type,
    }
  }
  return {
    vertices: base.poly.vertices,
    index: Math.max(0, Number(edit?.index ?? 0)),
    locked: !!edit?.locked,
    type: base.poly.type,
  }
}

function polygonVertexHit(px: number, py: number): number | null {
  const info = polygonOverlay()
  if (!info) return null
  const rad = 8 * Math.max(1, window.devicePixelRatio || 1)
  let best = -1
  let bestD = Infinity
  info.vertices.forEach((v, i) => {
    const d = Math.hypot(px - v.x, py - v.y)
    if (d <= rad && d < bestD) {
      bestD = d
      best = i
    }
  })
  return best >= 0 ? best : null
}

function polygonEdgeHit(px: number, py: number): { index: number; point: { x: number; y: number }; near: boolean } | null {
  const base = polygonScene()
  if (!base) return null
  const info = polygonOverlay()
  if (!info || info.vertices.length < 2) return null
  const pts = info.vertices
  let best = -1
  let bestD = Infinity
  let bestPoint = { x: 0, y: 0 }
  const n = pts.length
  for (let i = 0; i < n; i++) {
    const a = pts[i]
    const b = pts[(i + 1) % n]
    const dx = b.x - a.x
    const dy = b.y - a.y
    const len2 = dx * dx + dy * dy
    const t = len2 > 1e-9 ? Math.max(0, Math.min(1, ((px - a.x) * dx + (py - a.y) * dy) / len2)) : 0
    const cx = a.x + dx * t
    const cy = a.y + dy * t
    const d = Math.hypot(px - cx, py - cy)
    if (d < bestD) {
      bestD = d
      best = i
      bestPoint = { x: cx, y: cy }
    }
  }
  if (best < 0) return null
  // 顶点附近的右键优先选中顶点，不把它当成边。
  if (polygonVertexHit(px, py) !== null) return null
  const rad = 7 * Math.max(1, window.devicePixelRatio || 1)
  return {
    index: best,
    point: inverseTransformPoint(base.poly.matrix, bestPoint.x, bestPoint.y),
    near: bestD <= rad,
  }
}

function startVertexDrag(index: number, e: PointerEvent) {
  const base = polygonScene()
  if (!base) return
  const p = toScene(e)
  if (!p) return
  const poly = base.poly
  vertexDrag = {
    id: base.item.id,
    index,
    type: poly.type,
    matrix: poly.matrix,
    locked: !!props.polygonEdit?.locked,
    points: poly.points.slice(),
    distances: poly.distances.slice(),
    sides: poly.sides,
    startAngle: poly.startAngle,
    centerX: poly.centerX,
    centerY: poly.centerY,
    radius: poly.radius,
    startLocal: inverseTransformPoint(poly.matrix, p.x, p.y),
    draftPoints: poly.points.slice(),
    draftDistances: poly.distances.slice(),
    moved: false,
  }
  emit('polygon-vertex', { id: base.item.id, index })
  try {
    ;(e.currentTarget as HTMLCanvasElement).setPointerCapture(e.pointerId)
  } catch {}
}

function updateVertexDrag(e: PointerEvent) {
  const d = vertexDrag
  if (!d) return
  const p = toScene(e)
  if (!p) return
  const local = inverseTransformPoint(d.matrix, p.x, p.y)
  if (d.type === 'regular') {
    const angle = ((d.startAngle + (360 / Math.max(3, d.sides)) * d.index) * Math.PI) / 180
    const dx = local.x - d.centerX
    const dy = local.y - d.centerY
    const r = dx * Math.cos(angle) + dy * Math.sin(angle)
    const ratio = d.radius > 1e-6 ? Math.max(0, Math.min(1, r / d.radius)) : 0
    d.draftDistances = d.distances.slice()
    d.draftDistances[d.index] = ratio
    if (Math.abs(ratio - (d.distances[d.index] ?? 1)) > 0.002) d.moved = true
  } else {
    if (d.locked) {
      const baseX = d.points[d.index * 2] ?? 0
      const baseY = d.points[d.index * 2 + 1] ?? 0
      const dx = local.x - d.startLocal.x
      const dy = local.y - d.startLocal.y
      d.draftPoints = d.points.map((v, i) => (i % 2 === 0 ? v + dx : v + dy))
      // locked 时被拖的顶点本身也要落在指针上（不是只吃 startLocal 的差）。
      d.draftPoints[d.index * 2] = baseX + dx
      d.draftPoints[d.index * 2 + 1] = baseY + dy
      if (Math.hypot(dx, dy) > 0.5) d.moved = true
    } else {
      d.draftPoints = d.points.slice()
      d.draftPoints[d.index * 2] = local.x
      d.draftPoints[d.index * 2 + 1] = local.y
      const ox = d.points[d.index * 2] ?? 0
      const oy = d.points[d.index * 2 + 1] ?? 0
      if (Math.hypot(local.x - ox, local.y - oy) > 0.5) d.moved = true
    }
  }
  drawOverlay()
}

function finishVertexDrag(e: PointerEvent) {
  const d = vertexDrag
  vertexDrag = null
  if (!d) return
  try {
    ;(e.currentTarget as HTMLCanvasElement).releasePointerCapture(e.pointerId)
  } catch {}
  drawOverlay()
  if (!d.moved) return
  if (d.type === 'regular') {
    emit('polygon-distances', { id: d.id, distances: d.draftDistances })
  } else {
    const points = d.draftPoints.map((v) => Math.round(v))
    emit('polygon-points', { id: d.id, points })
  }
}

type ResizeTarget = { id: string; x: number; y: number; w: number; h: number }
let resize: {
  dir: ResizeDir
  id: string
  ids: string[]
  targets: ResizeTarget[]
  multi: boolean
  x: number
  y: number
  w: number
  h: number
  sceneX: number
  sceneY: number
  sceneW: number
  sceneH: number
  cw: number
  ch: number
  startX: number
  startY: number
  moved: boolean
  px: number
  py: number
  pw: number
  ph: number
  out: ResizeTarget[]
} | null = null

function selectedRootRect(): { id: string; x: number; y: number; w: number; h: number; scene: SceneItem } | null {
  const ids = props.selectedIds ?? []
  if (ids.length !== 1 || !props.comp) return null
  const el = props.comp.elements.find((e) => e.id === ids[0] && e.depth === 1)
  if (!el) return null
  const sc = scene.find((s) => s.id === el.id && s.depth === 0)
  if (!sc) return null
  const [x, y] = size(el.attrs.xy)
  const [w, h] = size(el.attrs.size)
  return { id: el.id, x, y, w, h, scene: sc }
}

type MultiResizeBox = {
  ids: string[]
  targets: ResizeTarget[]
  x: number
  y: number
  w: number
  h: number
  sceneX: number
  sceneY: number
  sceneW: number
  sceneH: number
}

// 多选缩放：只接受无旋转、无缩放的根元素（否则 attrs 的 xy/size 与场景 AABB 不同构）。
function multiResizeBox(): MultiResizeBox | null {
  const ids = props.selectedIds ?? []
  if (ids.length < 2 || !props.comp) return null
  const targets: ResizeTarget[] = []
  let x0 = Infinity
  let y0 = Infinity
  let x1 = -Infinity
  let y1 = -Infinity
  let sx0 = Infinity
  let sy0 = Infinity
  let sx1 = -Infinity
  let sy1 = -Infinity
  for (const id of ids) {
    const el = props.comp.elements.find((e) => e.id === id && e.depth === 1)
    if (!el) return null
    if (num(el.attrs.rotation, 0) !== 0) return null
    const [scx, scy] = size(el.attrs.scale ?? '1,1')
    if (scx !== 1 || scy !== 1) return null
    const sc = scene.find((s) => s.id === id && s.depth === 0)
    if (!sc) return null
    const [x, y] = size(el.attrs.xy)
    const [w, h] = size(el.attrs.size)
    if (w <= 0 || h <= 0) return null
    targets.push({ id, x, y, w, h })
    x0 = Math.min(x0, x)
    y0 = Math.min(y0, y)
    x1 = Math.max(x1, x + w)
    y1 = Math.max(y1, y + h)
    sx0 = Math.min(sx0, sc.x)
    sy0 = Math.min(sy0, sc.y)
    sx1 = Math.max(sx1, sc.x + sc.w)
    sy1 = Math.max(sy1, sc.y + sc.h)
  }
  return {
    ids,
    targets,
    x: x0,
    y: y0,
    w: Math.max(1, x1 - x0),
    h: Math.max(1, y1 - y0),
    sceneX: sx0,
    sceneY: sy0,
    sceneW: Math.max(1, sx1 - sx0),
    sceneH: Math.max(1, sy1 - sy0),
  }
}

function hitHandle(px: number, py: number): ResizeDir | null {
  // 顶点编辑时 8 向 resize 手柄让位给顶点手柄。
  if (props.polygonEdit) return null
  const rad = 7 * Math.max(1, window.devicePixelRatio || 1)
  const r = selectedRootRect()
  if (r) {
    for (const [dir, hx, hy] of handlePoints(r.scene.x, r.scene.y, r.scene.w, r.scene.h)) {
      if (Math.abs(px - hx) <= rad && Math.abs(py - hy) <= rad) return dir
    }
    return null
  }
  const m = multiResizeBox()
  if (m) {
    for (const [dir, hx, hy] of handlePoints(m.sceneX, m.sceneY, m.sceneW, m.sceneH)) {
      if (Math.abs(px - hx) <= rad && Math.abs(py - hy) <= rad) return dir
    }
  }
  return null
}

function startResize(dir: ResizeDir, e: PointerEvent) {
  if (!props.comp) return
  const [cw, ch] = size(props.comp.size)
  const r = selectedRootRect()
  const m = r ? null : multiResizeBox()
  if (!r && !m) return
  const box = r
    ? {
        ids: [r.id],
        targets: [{ id: r.id, x: r.x, y: r.y, w: r.w, h: r.h }],
        x: r.x,
        y: r.y,
        w: r.w,
        h: r.h,
        sceneX: r.scene.x,
        sceneY: r.scene.y,
        sceneW: r.scene.w,
        sceneH: r.scene.h,
      }
    : m!
  resize = {
    dir,
    id: r?.id ?? '',
    ids: box.ids,
    targets: box.targets,
    multi: !r,
    x: box.x,
    y: box.y,
    w: box.w,
    h: box.h,
    sceneX: box.sceneX,
    sceneY: box.sceneY,
    sceneW: box.sceneW,
    sceneH: box.sceneH,
    cw: cw || 1,
    ch: ch || 1,
    startX: e.clientX,
    startY: e.clientY,
    moved: false,
    px: box.x,
    py: box.y,
    pw: box.w,
    ph: box.h,
    out: [],
  }
  try {
    ;(e.currentTarget as HTMLCanvasElement).setPointerCapture(e.pointerId)
  } catch {}
}

function updateResize(e: PointerEvent) {
  if (!resize) return
  const cv = canvas.value
  if (!cv) return
  const k = resize.cw / Math.max(1, cv.clientWidth)
  const dx = (e.clientX - resize.startX) * k
  const dy = (e.clientY - resize.startY) * k
  if (Math.abs(dx) > 1 || Math.abs(dy) > 1) resize.moved = true
  let x = resize.x
  let y = resize.y
  let w = resize.w
  let h = resize.h
  if (resize.dir.includes('e')) w += dx
  if (resize.dir.includes('w')) {
    x += dx
    w -= dx
  }
  if (resize.dir.includes('s')) h += dy
  if (resize.dir.includes('n')) {
    y += dy
    h -= dy
  }
  const min = 1
  if (w < min) {
    if (resize.dir.includes('w')) x -= min - w
    w = min
  }
  if (h < min) {
    if (resize.dir.includes('n')) y -= min - h
    h = min
  }
  // Shift：角手柄保持原始宽高比
  if (e.shiftKey && ['nw', 'ne', 'sw', 'se'].includes(resize.dir)) {
    const ratio = resize.w / Math.max(1, resize.h)
    if (Math.abs(w - resize.w) >= Math.abs(h - resize.h)) h = w / ratio
    else w = h * ratio
    if (resize.dir.includes('w')) x = resize.x + resize.w - w
    if (resize.dir.includes('n')) y = resize.y + resize.h - h
  }
  // 吸附到网格：只贴被拖的那条边，另一条边保持不动；多选缩放不吸附。
  if (props.snapToGrid && !e.shiftKey && !resize.multi) {
    const g = gridUnit.value
    const right = x + w
    const bottom = y + h
    if (resize.dir.includes('w')) x = Math.round(x / g) * g
    if (resize.dir.includes('n')) y = Math.round(y / g) * g
    if (resize.dir.includes('e')) w = Math.round(right / g) * g - x
    else if (resize.dir.includes('w')) w = right - x
    if (resize.dir.includes('s')) h = Math.round(bottom / g) * g - y
    else if (resize.dir.includes('n')) h = bottom - y
    if (w < min) {
      if (resize.dir.includes('w')) x = right - min
      w = min
    }
    if (h < min) {
      if (resize.dir.includes('n')) y = bottom - min
      h = min
    }
  }
  resize.px = x
  resize.py = y
  resize.pw = Math.max(min, w)
  resize.ph = Math.max(min, h)
  if (resize.multi) {
    const sx = resize.pw / Math.max(1, resize.w)
    const sy = resize.ph / Math.max(1, resize.h)
    const r = resize
    r.out = r.targets.map((t) => ({
      id: t.id,
      x: r.px + (t.x - r.x) * sx,
      y: r.py + (t.y - r.y) * sy,
      w: Math.max(1, t.w * sx),
      h: Math.max(1, t.h * sy),
    }))
  }
  cv.style.cursor = RESIZE_CURSOR[resize.dir]
}

function finishResize(e: PointerEvent) {
  if (!resize) return
  const r = resize
  resize = null
  try {
    ;(e.currentTarget as HTMLCanvasElement).releasePointerCapture(e.pointerId)
  } catch {}
  const cv = canvas.value
  if (cv) cv.style.cursor = 'default'
  if (!r.moved) {
    drawOverlay()
    return
  }
  drawOverlay()
  if (r.multi) {
    const out = r.out.map((t) => ({
      id: t.id,
      x: Math.round(t.x),
      y: Math.round(t.y),
      w: Math.max(1, Math.round(t.w)),
      h: Math.max(1, Math.round(t.h)),
    }))
    const changed = out.some((t, i) => {
      const before = r.targets[i]
      return t.x !== before.x || t.y !== before.y || t.w !== before.w || t.h !== before.h
    })
    if (changed) emit('resize-many', out)
    return
  }
  const x = Math.round(r.px)
  const y = Math.round(r.py)
  const w = Math.max(1, Math.round(r.pw))
  const h = Math.max(1, Math.round(r.ph))
  if (x !== r.x || y !== r.y || w !== r.w || h !== r.h) emit('resize', { id: r.id, x, y, w, h })
}

function updateCursor(e: PointerEvent) {
  const cv = canvas.value
  if (!cv || drag || marquee || resize) return
  const p = toScene(e)
  if (!p) return
  if (props.polygonEdit && polygonVertexHit(p.x, p.y) !== null) {
    cv.style.cursor = 'crosshair'
    return
  }
  const dir = hitHandle(p.x, p.y)
  cv.style.cursor = dir ? RESIZE_CURSOR[dir] : hitTest(scene, p.x, p.y) ? 'move' : 'default'
}

// P4.22 Tooltip：从命中点往回找最近的带 tooltips 的组件实例。
let lastHoverText = ''
function updateHover(e: PointerEvent) {
  const p = toScene(e)
  if (!p) return
  const idx = hitIndex(scene, p.x, p.y)
  let text = ''
  for (let i = idx; i >= 0; i--) {
    const s = scene[i]
    if (!s.tooltip) continue
    if (p.x < s.x || p.x > s.x + s.w || p.y < s.y || p.y > s.y + s.h) continue
    text = String(s.tooltip)
    break
  }
  if (text === lastHoverText) return
  lastHoverText = text
  emit('hover', text ? { text, clientX: e.clientX, clientY: e.clientY } : null)
}

function onPointerLeave() {
  if (!lastHoverText) return
  lastHoverText = ''
  emit('hover', null)
}


// 拖拽吸附：把被拖元素的左/中/右、上/中/下与其他根级元素、组件边界对齐。
// 阈值 6 CSS px（换算成设计单位），按住 Alt 临时关闭。多选拖动不吸附。
function computeSnap(d: NonNullable<typeof drag>): { dx: number; dy: number; gx: number | null; gy: number | null } {
  const cv = canvas.value
  if (!cv || !cv.clientWidth) return { dx: 0, dy: 0, gx: null, gy: null }
  const k = d.cw / cv.clientWidth // CSS px -> 设计单位
  const kd = d.cw / cv.width // 设备 px -> 设计单位
  // 多选时按并集包围盒吸附（与主选中元素单一吸附同一套阈值/参考线）。
  let bx = Infinity
  let by = Infinity
  let bx1 = -Infinity
  let by1 = -Infinity
  for (const t of d.targets) {
    bx = Math.min(bx, t.x)
    by = Math.min(by, t.y)
    bx1 = Math.max(bx1, t.x + t.w)
    by1 = Math.max(by1, t.y + t.h)
  }
  if (!Number.isFinite(bx)) return { dx: 0, dy: 0, gx: null, gy: null }
  const bw = bx1 - bx
  const bh = by1 - by
  const rawX = bx + d.dx * k
  const rawY = by + d.dy * k
  // 吸附到网格：按并集左上角取最近网格点（与对齐参考线互斥，Alt 仍可临时关闭）。
  if (props.snapToGrid) {
    const g = gridUnit.value
    return {
      dx: Math.round(rawX / g) * g - rawX,
      dy: Math.round(rawY / g) * g - rawY,
      gx: null,
      gy: null,
    }
  }
  const threshold = 6 * k
  const xs: number[] = [0, d.cw / 2, d.cw]
  const ys: number[] = [0, d.ch / 2, d.ch]
  const skip = new Set(d.targets.map((t) => t.id))
  for (const s of scene) {
    if (s.depth !== 0 || !s.id || skip.has(s.id)) continue
    const sx = s.x * kd
    const sy = s.y * kd
    const sw = s.w * kd
    const sh = s.h * kd
    xs.push(sx, sx + sw / 2, sx + sw)
    ys.push(sy, sy + sh / 2, sy + sh)
  }
  const xEdges = [rawX, rawX + bw / 2, rawX + bw]
  const yEdges = [rawY, rawY + bh / 2, rawY + bh]
  let bestX = threshold + 1
  let dx = 0
  let gx: number | null = null
  for (const t of xs) {
    for (const e of xEdges) {
      const delta = t - e
      if (Math.abs(delta) <= threshold && Math.abs(delta) < Math.abs(bestX)) {
        bestX = delta
        dx = delta
        gx = t
      }
    }
  }
  let bestY = threshold + 1
  let dy = 0
  let gy: number | null = null
  for (const t of ys) {
    for (const e of yEdges) {
      const delta = t - e
      if (Math.abs(delta) <= threshold && Math.abs(delta) < Math.abs(bestY)) {
        bestY = delta
        dy = delta
        gy = t
      }
    }
  }
  return { dx, dy, gx, gy }
}

function drawOverlay() {
  const cv = canvas.value
  const ov = overlay.value
  if (!cv || !ov) return
  if (ov.width !== cv.width) ov.width = cv.width
  if (ov.height !== cv.height) ov.height = cv.height
  ov.style.width = cv.style.width
  ov.style.height = cv.style.height
  const ctx = ov.getContext('2d')
  if (!ctx) return
  ctx.clearRect(0, 0, ov.width, ov.height)
  if (flat.value) return
  const single = selectedRootRect()
  const multi = !drag && !resize && !single ? multiResizeBox() : null
  drawEditorOverlay(ctx, handlePoints, {
    width: cv.width,
    height: cv.height,
    clientWidth: cv.clientWidth,
    lw: Math.max(2, Math.round(window.devicePixelRatio || 1)),
    scene,
    selectedIds: props.selectedIds ?? [],
    singleRect: single
      ? { x: single.scene.x, y: single.scene.y, w: single.scene.w, h: single.scene.h }
      : null,
    multiRect: multi
      ? { x: multi.sceneX, y: multi.sceneY, w: multi.sceneW, h: multi.sceneH }
      : null,
    grid:
      props.showGrid && !flat.value
        ? {
            step: gridUnit.value * (cv.width / Math.max(1, rootCanvasW)),
            color: `rgba(255,255,255,${(0.04 + (gridBrightness.value / 100) * 0.12).toFixed(3)})`,
          }
        : null,
    drag: drag?.moved
      ? {
          targets: drag.targets,
          dx: drag.dx,
          dy: drag.dy,
          snapDx: drag.snapDx,
          snapDy: drag.snapDy,
          cw: drag.cw,
          cssWidth: cv.clientWidth,
          guideX: drag.guideX,
          guideY: drag.guideY,
        }
      : null,
    resize: resize?.moved
      ? {
          multi: resize.multi,
          out: resize.out,
          px: resize.px,
          py: resize.py,
          pw: resize.pw,
          ph: resize.ph,
          cw: resize.cw,
        }
      : null,
    marquee,
    polygon: polygonOverlay(),
  })
}

function toScene(e: { clientX: number; clientY: number }): { x: number; y: number } | null {
  const cv = canvas.value
  if (!cv) return null
  const r = cv.getBoundingClientRect()
  if (!r.width || !r.height) return null
  return { x: ((e.clientX - r.left) * cv.width) / r.width, y: ((e.clientY - r.top) * cv.height) / r.height }
}

function onWheel(e: WheelEvent) {
  if (!props.comp) return
  const p = toScene(e)
  if (!p) return
  for (let i = listRects.length - 1; i >= 0; i--) {
    const r = listRects[i]
    if (p.x < r.x || p.x >= r.x + r.w || p.y < r.y || p.y >= r.y + r.h) continue
    const dir = r.dir
    const vertical = dir === '' || dir.includes('vertical') || dir === 'both'
    const horizontal = dir.includes('horizontal') || dir === 'both'
    const max = vertical ? Math.max(0, r.contentH - r.viewH) : Math.max(0, r.contentW - r.viewW)
    if (max <= 0) return
    const delta = vertical ? e.deltaY : e.deltaX
    if (!delta) return
    const cur = scrollOffsets.get(r.key) ?? 0
    const next = Math.max(0, Math.min(max, cur + delta))
    if (next !== cur) {
      scrollOffsets.set(r.key, next)
      void render()
    }
    e.preventDefault()
    return
  }
}

function scrollBarAt(px: number, py: number): ScrollBarRect | null {
  if (!props.listScroll && !runtimeMode) return null
  for (let i = scrollBars.length - 1; i >= 0; i--) {
    const b = scrollBars[i]
    if (px >= b.x && px < b.x + b.w && py >= b.y && py < b.y + b.h) return b
  }
  return null
}

function startScrollBarDrag(bar: ScrollBarRect, e: PointerEvent, p: { x: number; y: number }) {
  const inGrip =
    p.x >= bar.gripX &&
    p.x < bar.gripX + bar.gripW &&
    p.y >= bar.gripY &&
    p.y < bar.gripY + bar.gripH
  const off = scrollOffsets.get(bar.key) ?? 0
  if (!inGrip) {
    // 点击轨道：把 thumb 中心移到点击位置，然后继续拖动。
    const span = bar.axis === 'v' ? bar.h - bar.gripH : bar.w - bar.gripW
    const pos = bar.axis === 'v' ? p.y - bar.y - bar.gripH / 2 : p.x - bar.x - bar.gripW / 2
    if (span > 0) {
      const next = Math.max(0, Math.min(bar.max, (pos / span) * bar.max))
      scrollOffsets.set(bar.key, next)
      void render()
    }
  }
  scrollBarDrag = {
    bar,
    startX: p.x,
    startY: p.y,
    startOff: inGrip ? off : (scrollOffsets.get(bar.key) ?? 0),
    moved: false,
  }
  try {
    ;(e.currentTarget as HTMLCanvasElement).setPointerCapture(e.pointerId)
  } catch {}
  e.preventDefault()
}

function toggleTreeItem(raw: any): boolean {
  const key = String(raw?.listKey ?? '')
  const idx = Number(raw?.listIndex)
  if (!key || !Number.isFinite(idx)) return false
  const meta = treeMeta.get(key)
  if (!meta) return false
  const nextLv = meta.levels[idx + 1] ?? -1
  if (nextLv <= meta.levels[idx]) return false
  const id = `${key}:${idx}`
  if (collapsedTree.has(id)) collapsedTree.delete(id)
  else collapsedTree.add(id)
  void render()
  return true
}

function openTextInput(owner: any) {
  const id = String(owner.id ?? '')
  inputFocus.value = {
    id,
    name: String(owner.name ?? ''),
    x: Number(owner.x ?? 0),
    y: Number(owner.y ?? 0),
    w: Number(owner.w ?? 0),
    h: Number(owner.h ?? 0),
    value: textInputValues.get(id) ?? '',
    // 官方 Input/TextArea.xml 是多行控件；其余 TextInput/NumericInput 等仍是单行。
    multiline: /Input\/TextArea\.xml$/i.test(String(owner.source ?? owner.component ?? '')),
  }
  void nextTick(() => {
    inputEl.value?.focus()
    if (inputFocus.value?.multiline) {
      const el = inputEl.value as HTMLTextAreaElement
      el.setSelectionRange(el.value.length, el.value.length)
    } else {
      inputEl.value?.select()
    }
  })
}

/** 失焦/回车提交当前输入；Escape 关闭时不提交。 */
function commitTextInput() {
  const f = inputFocus.value
  if (f) emit('input-commit', { id: f.id, name: f.name, value: f.value })
  inputFocus.value = null
}

function closeTextInput() {
  commitTextInput()
}

function cancelTextInput() {
  inputFocus.value = null
}

/** 按实例名/id 打开输入层（官方大文本对话框打开后直接聚焦 TextArea）。 */
function focusInputByName(name: string): boolean {
  const s = findInput(name)
  if (!s) return false
  openTextInput(s)
  return true
}

/** 判断点击是否落在 TextArea 的 textEdit 图标上（官方 OnClickEditText 入口）。 */
function textAreaEditHit(idx: number): boolean {
  for (let i = idx; i >= 0; i--) {
    const s = scene[i]
    if (s.kind === 'component' && /Input\/TextArea\.xml$/i.test(String(s.source ?? ''))) {
      return false
    }
    if (s.name === 'textEdit') return true
    if (Number(s.depth ?? 0) === 0) break
  }
  return false
}

/** 运行时焦点遍历：按场景顺序在可输入控件间移动（Tab / Shift+Tab）。 */
function focusInput(delta: 1 | -1): boolean {
  const list = scene.filter(
    (s) =>
      s.kind === 'component' &&
      (isInputSource(s.source) || /\/Input\/[^/]+\.xml$/.test(String(s.source ?? ''))),
  )
  if (!list.length) return false
  const cur = inputFocus.value?.id ?? ''
  let idx = list.findIndex((s) => s.id === cur)
  if (idx < 0) idx = delta > 0 ? -1 : 0
  const next = (idx + delta + list.length) % list.length
  openTextInput(list[next])
  return true
}

function onTextInput() {
  const f = inputFocus.value
  if (!f) return
  textInputValues.set(f.id, f.value)
  void render()
}

function onDblClick(e: MouseEvent) {
  if (flat.value || !props.comp) return
  const p = toScene(e)
  if (!p) return
  if (props.polygonEdit) {
    // 官方 EditingVerticesBar：“正在编辑路径，双击空白处可退出”。
    if (polygonVertexHit(p.x, p.y) === null) emit('polygon-exit')
    return
  }
  const idx = hitIndex(scene, p.x, p.y)
  if (idx >= 0) {
    const owner = rootOwnerAt(scene, idx)
    if (owner?.id && owner.polygon) {
      emit('polygon-enter', { id: owner.id })
      return
    }
  }
  const s = componentAt(scene, p.x, p.y)
  if (s) emit('enter', { id: s.id, name: s.name })
}

function onPointerDown(e: PointerEvent) {
  if (flat.value || !props.comp) return
  const p = toScene(e)
  if (!p) return
  if (props.polygonEdit && e.button === 0) {
    const vi = polygonVertexHit(p.x, p.y)
    if (vi !== null) {
      startVertexDrag(vi, e)
      return
    }
  }
  const bar = scrollBarAt(p.x, p.y)
  if (bar) {
    startScrollBarDrag(bar, e, p)
    return
  }
  const rh = hitHandle(p.x, p.y)
  if (rh) {
    startResize(rh, e)
    return
  }
  const idx = hitIndex(scene, p.x, p.y)
  const raw = idx >= 0 ? scene[idx] : null
  // UI 点击：命中 icon/text 时取最近的 depth=1 组件；选择和拖拽仍走 rootOwnerAt。
  if (idx >= 0) {
    const ui = uiOwnerAt(scene, idx, p.x, p.y)
    // P4.22：官方输入控件不止 TextInput；XYInput/NumericInput/TextArea 的 input="true"
    // 文本同样可编辑。命中控件内部时把值记在最近的输入控件实例上（不是文档根）。
    const inputHost = inputOwnerAt(scene, idx, p.x, p.y)
    const rawIsInput =
      raw?.input === true || /\/Input\/[^/]+\.xml$/.test(String(raw?.component ?? ''))
    const uiIsInput = isInputSource(ui?.source)
    // 官方 TextArea 的 textEdit 图标走大文本对话框，不再打开行内输入。
    const editText = textAreaEditHit(idx)
    if (!editText) {
      if (inputHost || rawIsInput || uiIsInput) openTextInput(inputHost ?? ui ?? raw)
      else if (inputFocus.value) closeTextInput()
    }
    if (!editText && raw) toggleTreeItem(raw)
    // List 的 selectionController：点击页签第 N 项 → 宿主控制器切到 pages[2N]。
    if (raw?.listSelectionController && Number.isFinite(Number(raw.listIndex))) {
      const pageId = String(raw.listSelectionPages ?? '').split(',')[Number(raw.listIndex) * 2]
      if (pageId) {
        runtimePages.set(String(raw.listSelectionController), pageId)
        void render()
      }
    }
    const rootComp = componentAt(scene, p.x, p.y)
    emit('hit', {
      clientX: e.clientX,
      clientY: e.clientY,
      raw: raw
        ? {
            id: raw.id,
            name: raw.name,
            kind: raw.kind,
            component: raw.component,
            depth: raw.depth,
            x: raw.x,
            y: raw.y,
            w: raw.w,
            h: raw.h,
            source: raw.source,
            text: raw.text,
            input: raw.input,
            tooltip: raw.tooltip,
            listKey: (raw as any).listKey,
            listIndex: (raw as any).listIndex,
            listSelectionController: (raw as any).listSelectionController,
            listSelectionPages: (raw as any).listSelectionPages,
            comboItems: (raw as any).comboItems,
            comboSelected: (raw as any).comboSelected,
          }
        : null,
      owner: ui
        ? {
            id: ui.id,
            name: ui.name,
            kind: ui.kind,
            component: ui.component,
            depth: ui.depth,
            x: ui.x,
            y: ui.y,
            w: ui.w,
            h: ui.h,
            source: ui.source,
            tooltip: ui.tooltip,
            comboItems: (ui as any).comboItems,
            comboSelected: (ui as any).comboSelected,
          }
        : null,
      comp: rootComp
        ? {
            id: rootComp.id,
            name: rootComp.name,
            kind: rootComp.kind,
            component: rootComp.component,
            depth: rootComp.depth,
            x: rootComp.x,
            y: rootComp.y,
            w: rootComp.w,
            h: rootComp.h,
            source: rootComp.source,
            comboItems: (rootComp as any).comboItems,
            comboSelected: (rootComp as any).comboSelected,
          }
        : null,
    })
    if (editText) {
      const owner = inputHost ?? ui ?? raw
      emit('edit-text', { id: String(owner?.id ?? ''), name: String(owner?.name ?? '') })
      return
    }
  }
  // 嵌套元素归到宿主实例：点按钮里的文字 = 选中按钮本身，再拖/双击都作用在实例上。
  const host = idx >= 0 ? rootOwnerAt(scene, idx) : null
  const hit = host?.id ? host : raw
  if (!hit || !hit.id) {
    marquee = { x0: p.x, y0: p.y, x1: p.x, y1: p.y }
    try {
      ;(e.currentTarget as HTMLCanvasElement).setPointerCapture(e.pointerId)
    } catch {}
    return
  }
  if (e.shiftKey) {
    emit('select', { id: hit.id, additive: true })
    return
  }
  const cur = props.selectedIds ?? []
  const inSel = cur.includes(hit.id)
  if (!inSel) emit('select', { id: hit.id, additive: false })
  if (hit.depth !== 0) return
  const ids = inSel && cur.length > 0 ? cur : [hit.id]
  const targets: DragTarget[] = []
  for (const id of ids) {
    const el = props.comp.elements.find((x) => x.id === id && x.depth === 1)
    if (!el) continue
    const [x, y] = size(el.attrs.xy)
    const [w, h] = size(el.attrs.size)
    targets.push({ id, x, y, w, h })
  }
  if (!targets.length) return
  const primary = targets.find((t) => t.id === hit.id) ?? targets[0]
  const [cw, ch] = size(props.comp.size)
  drag = {
    targets,
    primary,
    item: hit,
    startX: e.clientX,
    startY: e.clientY,
    dx: 0,
    dy: 0,
    moved: false,
    cw: cw || 1,
    ch: ch || 1,
    snapDx: 0,
    snapDy: 0,
    guideX: null,
    guideY: null,
    alt: false,
  }
  try {
    ;(e.currentTarget as HTMLCanvasElement).setPointerCapture(e.pointerId)
  } catch {}
}

function onPointerMove(e: PointerEvent) {
  if (vertexDrag) {
    updateVertexDrag(e)
    return
  }
  if (scrollBarDrag) {
    const p = toScene(e)
    if (!p) return
    const d = scrollBarDrag
    const bar = d.bar
    const span = bar.axis === 'v' ? bar.h - bar.gripH : bar.w - bar.gripW
    if (span > 0) {
      const delta = bar.axis === 'v' ? p.y - d.startY : p.x - d.startX
      const next = Math.max(0, Math.min(bar.max, d.startOff + (delta / span) * bar.max))
      if (Math.abs(next - (scrollOffsets.get(bar.key) ?? 0)) > 0.01) {
        scrollOffsets.set(bar.key, next)
        d.moved = true
        void render()
      }
    }
    e.preventDefault()
    return
  }
  if (resize) {
    updateResize(e)
    drawOverlay()
    return
  }
  if (marquee) {
    const p = toScene(e)
    if (p) {
      marquee.x1 = p.x
      marquee.y1 = p.y
      drawOverlay()
    }
    return
  }
  if (!drag) {
    updateCursor(e)
    updateHover(e)
    return
  }
  drag.dx = e.clientX - drag.startX
  drag.dy = e.clientY - drag.startY
  drag.alt = e.altKey
  if (Math.abs(drag.dx) > 2 || Math.abs(drag.dy) > 2) drag.moved = true
  if (drag.moved) {
    if (!e.altKey) {
      const snap = computeSnap(drag)
      drag.snapDx = snap.dx
      drag.snapDy = snap.dy
      drag.guideX = snap.gx
      drag.guideY = snap.gy
    } else {
      drag.snapDx = 0
      drag.snapDy = 0
      drag.guideX = null
      drag.guideY = null
    }
  }
  drawOverlay()
}

function onPointerUp(e: PointerEvent) {
  if (vertexDrag) {
    finishVertexDrag(e)
    return
  }
  if (scrollBarDrag) {
    scrollBarDrag = null
    try {
      ;(e.currentTarget as HTMLCanvasElement).releasePointerCapture(e.pointerId)
    } catch {}
    return
  }
  if (resize) {
    finishResize(e)
    return
  }
  if (marquee) {
    const m = marquee
    marquee = null
    const l = Math.min(m.x0, m.x1)
    const t = Math.min(m.y0, m.y1)
    const r = Math.max(m.x0, m.x1)
    const b = Math.max(m.y0, m.y1)
    const ids = scene
      .filter((s) => s.depth === 0 && s.id && s.x < r && s.x + s.w > l && s.y < b && s.y + s.h > t)
      .map((s) => s.id)
    try {
      ;(e.currentTarget as HTMLCanvasElement).releasePointerCapture(e.pointerId)
    } catch {}
    emit('marquee', ids)
    drawOverlay()
    return
  }
  if (!drag) return
  const d = drag
  drag = null
  try {
    ;(e.currentTarget as HTMLCanvasElement).releasePointerCapture(e.pointerId)
  } catch {}
  if (!d.moved) {
    drawOverlay()
    return
  }
  const cv = canvas.value
  const cssW = cv ? cv.clientWidth : d.cw * zoom.value
  const alt = d.alt || e.altKey
  const k = d.cw / Math.max(1, cssW)
  const snapX = !alt ? d.snapDx : 0
  const snapY = !alt ? d.snapDy : 0
  const moves: { id: string; x: number; y: number }[] = []
  for (const t of d.targets) {
    const x = Math.round(t.x + d.dx * k + snapX)
    const y = Math.round(t.y + d.dy * k + snapY)
    if (x !== t.x || y !== t.y) moves.push({ id: t.id, x, y })
  }
  drawOverlay()
  if (moves.length) emit('move', moves)
}

function traceOn(): boolean {
  return new URLSearchParams(location.search).has('trace')
}

const cache = new Map<string, HTMLImageElement | null>()
// 嵌套组件 JSON 缓存（键含工程，切换工程不会串数据）
const compCache = new Map<string, Promise<Comp | null>>()
// 渲染序号：组件切换时旧 render 可能还停在 await 图片加载，必须让它放弃后续绘制
let renderSeq = 0

// 官方 glyph atlas：默认加载 /glyph-atlas/index.json；
// ?atlas=<index.json | atlas-12.json> 可覆盖，?atlas=off 可禁用。
const atlasQuery = new URLSearchParams(location.search).get('atlas')
const atlasOff = atlasQuery === '0' || atlasQuery === 'off'
const atlasParam = atlasOff ? null : (atlasQuery ?? '/glyph-atlas/index.json')
const atlasDebug = new URLSearchParams(location.search).has('atlasDebug')
let atlasReady: Promise<void> | null = null
let atlasFailed = false

async function loadAtlasFile(url: URL, raw: AtlasIndex) {
  if (raw.glyphs && raw.image && raw.fontSize) {
    const img = await loadImage(new URL(raw.image, url).href)
    if (!img) return
    const data = raw as AtlasData
    const key = atlasKey(data.fontSize, !!data.bold)
    setAtlas(key, data, img)
    return
  }
  for (const [key, file] of Object.entries(raw.sizes ?? {})) {
    if (!/^\d+(\|bold)?$/.test(key)) continue
    const oneUrl = new URL(file, url)
    const one = (await fetch(oneUrl).then((r) => r.json())) as AtlasData
    const img = await loadImage(new URL(one.image, oneUrl).href)
    if (!img) continue
    setAtlas(key, one, img)
  }
}

async function ensureAtlas() {
  if (!atlasParam || atlasFailed) return
  if (!atlasReady) {
    atlasReady = (async () => {
      try {
        const url = new URL(atlasParam, location.href)
        const raw = (await fetch(url).then((r) => r.json())) as AtlasIndex
        await loadAtlasFile(url, raw)
        if (atlasCount() === 0) throw new Error('no atlas loaded')
      } catch {
        atlasFailed = true
      }
    })()
  }
  await atlasReady
}

// 实验开关：是否绘制组件根 bgColor。官方抓图里 ControllerEdit_ActionItem 的面板是
// 56（#383838）而不是 bgColor 的 63（#3f3f3f），疑似编辑器把 graph 半透明 fill 当
// 不透明色覆盖了根 bgColor；先关掉根 bgColor，逐项对比再定语义。
const ROOT_BG_FILL = false

function assetUrl(pkg: string, id: string): string {
  return apiAssetUrl({
    project: props.project,
    package: pkg,
    id,
    branch: props.branch || undefined,
  })
}

// XML 里 image/component 的 pkg 是 package id（如 nk9ejx23），API 要 package name（Basic）。
// ui:// 里的 loader 图标也要先拆成 package id + item id，再换成 asset API 的参数。
const pkgIdToName = new Map<string, string>()
let pkgMapProject = ''
let pkgMapPromise: Promise<void> | null = null

async function ensurePkgMap(): Promise<void> {
  const project = props.project
  if (pkgMapProject === project && pkgMapPromise) return pkgMapPromise
  pkgMapProject = project
  pkgIdToName.clear()
  pkgMapPromise = api
    .info(project)
    .then((info) => {
      for (const [name, p] of Object.entries(info.packages)) {
        pkgIdToName.set(p.id, name)
        pkgIdToName.set(name, name)
      }
    })
    .catch(() => {})
  return pkgMapPromise
}

async function resolvePkg(idOrName?: string): Promise<string> {
  if (!idOrName) return ''
  await ensurePkgMap()
  return pkgIdToName.get(idOrName) ?? idOrName
}

// 组件根级 relation（`<component …><relation target="n0" sidePair="width-width"/></component>`）
// 表示「组件自身尺寸随子元素变化」（如 FlatTextButton_as 的宽度 = 标题文本 + 6）。
// API 的 root_attrs/elements 都不包含它（walk 只遍历 displayList）；这里直接按资源 id
// 取原始 XML（/api/asset 对 .xml 资源返回原文件），供自动尺寸与兄弟 relation 使用。
interface CompXmlNode {
  id: string
  kind: string
  attrs: Record<string, string>
}
interface CompXml {
  root: Record<string, string>
  relations: { target: string; sidePair: string }[]
  children: Map<string, CompXmlNode>
  // 每个 displayList 元素自己的 gear（gearXY/gearSize/gearDisplay）。根级 relation
  // 计算目标盒子的「当前值」时要用（FramePropsPanel 的 group n73 在首页被 gearXY
  // 挪到 y=-25，组底因此从 147 变 48）。
  gears: Map<string, CompXmlNode[]>
  controllers: { name: string; pages?: string; selected?: string }[]
}

const compXmlCache = new Map<string, Promise<CompXml | null>>()

// 从 API 的组件 JSON 组装布局元数据（root relations / displayList 元素 / gear / 控制器）。
// 以前这里用 DOMParser 解析原始 XML —— 违反「文档模型只有一份」，而且 P0 的裸换行坑
// 在文本属性上会直接坏数据。现在 Rust 下发根级 relations，其余都能从 elements 还原。
function compXmlFrom(comp: Comp): CompXml {
  const children = new Map<string, CompXmlNode>()
  const gears = new Map<string, CompXmlNode[]>()
  let lastTop: CompXmlNode | null = null
  for (const e of comp.elements) {
    if (e.depth === 1) {
      lastTop = { id: e.id, kind: e.kind, attrs: e.attrs }
      children.set(e.id, lastTop)
    } else if (e.depth === 2 && lastTop && e.kind.startsWith('gear')) {
      const list = gears.get(lastTop.id) ?? []
      list.push({ id: lastTop.id, kind: e.kind, attrs: e.attrs })
      gears.set(lastTop.id, list)
    }
  }
  return {
    root: (comp.root_attrs ?? {}) as Record<string, string>,
    relations: (comp.relations ?? [])
      .map((r) => ({ target: String(r.target ?? ''), sidePair: String(r.sidePair ?? '') }))
      .filter((r) => r.target),
    children,
    gears,
    controllers: comp.controllers ?? [],
  }
}

function loadComponentXml(pkg: string, src: string): Promise<CompXml | null> {
  const key = `${props.project}|${props.branch ?? ''}|${pkg}|${src}`
  if (!compXmlCache.has(key)) {
    compXmlCache.set(
      key,
      (async () => {
        // src 可能是资源 id（嵌套实例的 src），也可能是组件名（根组件）。
        let name = src
        if (!/\.xml$/i.test(name)) {
          const res = await ensureResMap(pkg)
          name = (res.get(src) ?? '').split('/').pop() ?? ''
        }
        if (!name) return null
        const comp = await loadComponent(pkg, name)
        return comp ? compXmlFrom(comp) : null
      })(),
    )
  }
  return compXmlCache.get(key)!
}

// 组件实例的自然尺寸：根级 relation 的 target 指向子元素，子元素本身的自然尺寸
// 又要递归（RelationLabel.title 是 FlatTextButton_as，其宽度又跟随自己的文本）。
// 返回 null 表示「没有根级 relation 或尺寸不变」。
// 实例扩展与子组件自带扩展的合并：自带的 title/icon 是组件默认值，
// 实例（外层 <Button title>）的优先。
function mergeExt(
  own: Elem | null | undefined,
  outer: Elem | null | undefined,
): Elem | null | undefined {
  if (!outer) return own
  if (!own) return outer
  const attrs = { ...own.attrs }
  for (const k of ['title', 'icon']) {
    if (outer.attrs[k] !== undefined) attrs[k] = outer.attrs[k]
  }
  return { ...own, attrs }
}

async function naturalComponentSize(
  pkg: string,
  src: string,
  attrs: Record<string, string | undefined>,
  ext: Elem | null | undefined,
  depth = 0,
): Promise<{ w: number; h: number } | null> {
  if (!src || depth > 4) return null
  const xml = await loadComponentXml(pkg, src)
  if (!xml || xml.relations.length === 0) return null
  // 被根级 relation 触及的轴，基准是组件自身的声明尺寸（<component size>）——官方设计
  // 视图会把 FlatTextButton_as 实例 49x24 重算成 16 + (45 - 10) = 51、Checkbox_as 实例
  // 宽 = 19 + 标题宽（不是实例宽 + 增量）。**没被触及的轴必须沿用实例声明的尺寸**：
  // addOtherButton 的根 relation 只跟宽度（width-width），实例 83x22 → 高度得保持 22，
  // 用组件设计高 25 会把图标与标题的垂直居中整体压低 2px（GearPropsPanel /
  // RelationPropsPanel 的「添加元素」行）。
  const [dw, dh] = size(xml.root.size)
  const instSize = attrs.size ? size(attrs.size) : null
  const instW = instSize ? instSize[0] : dw
  const instH = instSize ? instSize[1] : dh
  let w = dw
  let h = dh
  let touchW = false
  let touchH = false
  for (const rel of xml.relations) {
    const target = xml.children.get(rel.target)
    if (!target) continue
    const [tw0, th0] = size(target.attrs.size)
    let tw = tw0
    let th = th0
    if (target.kind === 'text' || target.kind === 'richtext') {
      // 扩展组件（<Button title>）改写的标题文本：名为 title，或组件里唯一的
      // 文本子对象（FlatTextButton_as 的 n0）。
      const textKids = Array.from(xml.children.values()).filter(
        (c) => c.kind === 'text' || c.kind === 'richtext',
      )
      const isTitle =
        target.attrs.name === 'title' || (textKids.length === 1 && textKids[0].id === target.id)
      const text =
        (isTitle && ext?.attrs?.title !== undefined ? ext.attrs.title : target.attrs.text) ?? ''
      // autoSize 缺省（旧工程）表示两轴自适应；写了 autoSize 时只在该轴自适应
      // （FileTabButton 的 title 没有 autoSize → 宽度跟随文本，高度不变）。
      const auto = String(target.attrs.autoSize ?? '')
      const box = textNaturalBox(target.attrs, text)
      if (box) {
        // 宽度：autoSize 缺省（旧工程）或写了 width —— FileTabButton 的标题没有
        // autoSize，官方按文本重算宽度后由根级 relation 撑开页签。
        if (auto === '' || auto.includes('width')) tw = box.w
        // 高度只认显式 autoSize 含 height：缺省时很多组件的标题高度是设计态固定值，
        // 跟着行高走会把别处的行高整体顶掉（DocumentView 的页签带）。
        if (auto.includes('height')) th = box.h
      }
    } else if (target.kind === 'component' && target.attrs.src) {
      const tpkg = target.attrs.pkg ? await resolvePkg(target.attrs.pkg) : pkg
      const nat = await naturalComponentSize(tpkg, target.attrs.src, target.attrs, ext, depth + 1)
      if (nat) {
        tw = nat.w
        th = nat.h
      }
    }
    for (const pair of rel.sidePair.split(',')) {
      const [side, rawOther] = pair.split('-')
      const other = rawOther && rawOther.endsWith('%') ? rawOther.slice(0, -1) : rawOther
      if (side === 'width' && other === 'width') {
        w += tw - tw0
        touchW = true
      } else if (side === 'height' && other === 'height') {
        h += th - th0
        touchH = true
      }
      // 文本框的「边扩展」关系：bottomext-bottom = 组件高跟文本实际行高（Checkbox_as
      // 的标题是多行文本时组件跟着长高），rightext-right = 组件宽跟文本实际宽度。
      else if (side === 'bottomext' && other === 'bottom') {
        h += th - th0
        touchH = true
      } else if (side === 'rightext' && other === 'right') {
        w += tw - tw0
        touchW = true
      }
    }
  }
  if (!touchW && !touchH) return null
  const outW = touchW ? w : instW
  const outH = touchH ? h : instH
  return outW === instW && outH === instH ? null : { w: outW, h: outH }
}

// 根级 relation 决定组件**自身**的画布尺寸：FramePropsPanel 声明 270x164，但根
// `<relation target="n73" sidePair="bottomext-bottom"/>` 让高度跟着 group n73 的底边走，
// 而 n73 在首页被 `<gearXY pages="0" values="4,-25"/>` 挪到 y=-25（组底 147 → 48），
// 官方编辑器里的组件对象因此只有 270x65，抓图也按 65 抓。画布尺寸必须跟着算，
// 否则整张图的尺寸都不一致（imgdiff 直接记 100%）。
async function rootCanvasSize(
  pkg: string,
  src: string,
  pages: Map<string, string>,
  cw0: number,
  ch0: number,
): Promise<{ w: number; h: number }> {
  if (!src) return { w: cw0, h: ch0 }
  const xml = await loadComponentXml(pkg, src)
  if (!xml || xml.relations.length === 0) return { w: cw0, h: ch0 }
  let w = cw0
  let h = ch0
  for (const rel of xml.relations) {
    const target = xml.children.get(rel.target)
    if (!target) continue
    const [x0, y0] = size(target.attrs.xy)
    const [w0, h0] = size(target.attrs.size)
    // 目标在当前页上的实际盒子：gearXY 平移、gearSize 改尺寸。
    let x1 = x0
    let y1 = y0
    let w1 = w0
    let h1 = h0
    for (const g of xml.gears.get(target.id) ?? []) {
      const v = gearValue(g as unknown as Elem, pages.get(g.attrs.controller ?? ''))
      if (!v) continue
      if (g.kind === 'gearXY') {
        const [gx, gy] = size(v)
        x1 = gx
        y1 = gy
      } else if (g.kind === 'gearSize') {
        const [gw, gh] = size(v)
        if (gw > 0) w1 = gw
        if (gh > 0) h1 = gh
      }
    }
    for (const pair of rel.sidePair.split(',')) {
      const [side, rawOther] = pair.split('-')
      const other = rawOther?.endsWith('%') ? rawOther.slice(0, -1) : rawOther
      if (side === 'bottomext' && other === 'bottom') h += (y1 + h1) - (y0 + h0)
      else if (side === 'rightext' && other === 'right') w += (x1 + w1) - (x0 + w0)
      else if (side === 'height' && other === 'height') h += h1 - h0
      else if (side === 'width' && other === 'width') w += w1 - w0
    }
  }
  return { w: Math.max(1, Math.round(w)), h: Math.max(1, Math.round(h)) }
}
// 资源 id → 资源名（组件名，含 .xml）。同包嵌套组件在 XML 里只存 src=资源 id，
// 需要通过 /api/resources 反查真实文件名，不能拿元素 name 拼 .xml。
const resMapCache = new Map<string, Promise<Map<string, string>>>()
function ensureResMap(pkgName: string): Promise<Map<string, string>> {
  const key = `${props.project}|${props.branch ?? ''}|${pkgName}`
  if (!resMapCache.has(key)) {
    resMapCache.set(
      key,
      api
        .resources(props.project, pkgName)
        .then((r) => {
          const m = new Map<string, string>()
          for (const res of r.resources) {
            if (!res.id) continue
            const n = res.name || (res.file ? (res.file.split('/').pop() ?? '') : '')
            if (n) {
              m.set(res.id, n)
              // 分支组件可能引用分支包自己的资源 id；/api/resources 把它放在 branchId。
              if (res.branchId) m.set(res.branchId, n)
            }
          }
          return m
        })
        .catch(() => new Map<string, string>()),
    )
  }
  return resMapCache.get(key)!
}

function parseUiUrl(raw?: string): { pkg: string; id: string } | null {
  if (!raw || !raw.startsWith('ui://')) return null
  const rest = raw.slice(5)
  const slash = rest.indexOf('/')
  if (slash > 0) {
    const pid = rest.slice(0, slash)
    return { pkg: pkgIdToName.get(pid) ?? pid, id: rest.slice(slash + 1) }
  }
  // ui://<8 位 package id><item id>；按已知 id 从长到短匹配，兼容非 8 位 id
  const ids = [...pkgIdToName.keys()].sort((a, b) => b.length - a.length)
  for (const id of ids) {
    if (id && rest.startsWith(id) && rest.length > id.length) {
      return { pkg: pkgIdToName.get(id) ?? id, id: rest.slice(id.length) }
    }
  }
  return { pkg: rest.slice(0, 8), id: rest.slice(8) }
}

// SVG 图标没有可靠的自然尺寸（Chrome 可能报 128x128），要用 package.xml 里
// 声明的 width/height 还原官方编辑器的显示尺寸。
const resSize = new Map<string, { w: number; h: number }>()
// 资源是不是 SVG：loader 用 `url="ui://…"` 引用时 XML 上没有 fileName，
// 只能从资源表拿名字判断（否则会走 <img> 的固有尺寸位图拉伸路径）。
const resSvg = new Set<string>()
let resSizeProject = ''
let resSizePromise: Promise<void> | null = null

async function ensureResSizes(): Promise<void> {
  const project = props.project
  if (resSizeProject === project && resSizePromise) return resSizePromise
  resSizeProject = project
  resSize.clear()
  resSvg.clear()
  resSizePromise = api
    .resources(project)
    .then((r) => {
      for (const res of r.resources) {
        if (res.width && res.height) resSize.set(`${res.package}|${res.id}`, { w: res.width, h: res.height })
        if (String(res.name ?? '').toLowerCase().endsWith('.svg')) resSvg.add(`${res.package}|${res.id}`)
      }
    })
    .catch(() => {})
  return resSizePromise
}

function loadImage(url: string): Promise<HTMLImageElement | null> {
  if (cache.has(url)) return Promise.resolve(cache.get(url) ?? null)
  return new Promise((resolve) => {
    const img = new Image()
    img.onload = () => {
      cache.set(url, img)
      resolve(img)
    }
    img.onerror = () => {
      cache.set(url, null)
      resolve(null)
    }
    img.src = url
  })
}

/** movieclip 帧表（data URL）；同一个包/资源只取一次。 */
async function loadMovieclipFrames(pkg: string, id: string): Promise<MovieclipFrame[]> {
  const key = `${pkg}|${id}`
  const hit = mcFrameCache.get(key)
  if (hit) return hit
  try {
    const meta = await api.movieclipMeta(props.project, pkg, id)
    mcFrameCache.set(key, meta.frames)
    return meta.frames
  } catch {
    mcFrameCache.set(key, [])
    return []
  }
}

// 官方编辑器用 Skia 光栅化 SVG；Chrome 在目标尺寸直接栅格化的抗锯齿更“硬”，
// 细斜线会多出 1 段覆盖（TabCloseButton 的 X）。把 SVG 放大若干倍再盒式降采样，
// 逼近 Skia 的覆盖率分布。
// 倍率按目标尺寸分档：大图只 2x（8x 时内存 64 倍）；<=32px 的小图标用 24x
// （实测小图标倍率越高越接近 Skia 的边缘覆盖率）；其余 8x。
function svgSs(w: number, h: number): number {
  const m = Math.max(w, h)
  if (m > 96) return 2
  if (m <= 32) return 24
  return 8
}

const svgRasterCache = new Map<string, HTMLCanvasElement>()
const scaledRasterCache = new Map<string, HTMLCanvasElement>()

/** 位图缩放后的显示尺寸画布：Pixi 用 1:1 贴图，避免 GPU 采样与 Canvas2D 平滑缩放差 1px。 */
function scaledImageRaster(
  img: HTMLImageElement,
  key: string,
  w: number,
  h: number,
): HTMLCanvasElement | null {
  const cw = Math.max(1, Math.round(w))
  const ch = Math.max(1, Math.round(h))
  const ck = `${key}|${cw}x${ch}`
  const hit = scaledRasterCache.get(ck)
  if (hit) return hit
  const c = document.createElement('canvas')
  c.width = cw
  c.height = ch
  const g = c.getContext('2d')
  if (!g) return null
  g.imageSmoothingEnabled = true
  g.imageSmoothingQuality = 'high'
  g.drawImage(img, 0, 0, cw, ch)
  scaledRasterCache.set(ck, c)
  return c
}
// Chrome 对 <img src=xxx.svg> 只按**固有尺寸**栅格化，drawImage 放大时是位图拉伸；
// 要让矢量在目标分辨率上重新栅格化，得把 SVG 源码的 width/height 改写成目标尺寸再当图加载。
// 官方 Skia 是直接按目标尺寸解析矢量，两者在小图标上的覆盖率因此差 1 段 AA
// （RefreshButton / ButtonWithIcon）。这里按 url+尺寸缓存改写后的高分辨率图。
const svgHiCache = new Map<string, HTMLImageElement | null>()
const svgTextCache = new Map<string, string | null>()
async function ensureSvgHi(img: HTMLImageElement, url: string, w: number, h: number): Promise<void> {
  const key = `${url}|${Math.round(w)}x${Math.round(h)}`
  if (svgHiCache.has(key)) return
  let text = svgTextCache.get(url)
  if (text === undefined) {
    try {
      const r = await fetch(url)
      text = r.ok ? await r.text() : null
    } catch {
      text = null
    }
    svgTextCache.set(url, text)
  }
  if (!text) {
    svgHiCache.set(key, null)
    return
  }
  const ss = svgSs(w, h)
  const cw = Math.max(1, Math.round(w * ss))
  const chh = Math.max(1, Math.round(h * ss))
  const sized = text.replace(/<svg\b([^>]*)>/i, (_m, attrs: string) => {
    const cleaned = attrs.replace(/\s(?:width|height)\s*=\s*"[^"]*"/gi, '')
    return `<svg${cleaned} width="${cw}" height="${chh}">`
  })
  const blob = new Blob([sized], { type: 'image/svg+xml' })
  const bUrl = URL.createObjectURL(blob)
  const hi = await new Promise<HTMLImageElement | null>((resolve) => {
    const im = new Image()
    im.onload = () => resolve(im)
    im.onerror = () => resolve(null)
    im.src = bUrl
  })
  if (hi && typeof hi.decode === 'function') {
    try {
      await hi.decode()
    } catch {
      /* 已 onload，decode 失败可忽略 */
    }
  }
  URL.revokeObjectURL(bUrl)
  svgHiCache.set(key, hi)
}
function drawImageMaybeSvg(ctx: CanvasRenderingContext2D, img: HTMLImageElement, x: number, y: number, w: number, h: number, isSvg = false): void {
  const src = img.currentSrc || img.src
  if (isSvg) {
    const hi = svgHiCache.get(`${src}|${Math.round(w)}x${Math.round(h)}`)
    // 缓存键区分「高分辨率矢量重栅格化」与「固有尺寸位图拉伸」：首帧可能还没
    // fetch 完 SVG 源码，若共用键会把模糊版本缓存下来（ButtonWithIcon 7px↔8px 抖动）。
    const c = rasterSvg(hi ?? img, `${src}|${hi ? 'hi' : 'lo'}`, w, h, svgSs(w, h))
    if (c) {
      ctx.drawImage(c, x, y, w, h)
      return
    }
  }
  ctx.drawImage(img, x, y, w, h)
}

function rasterSvg(
  img: HTMLImageElement,
  key: string,
  w: number,
  h: number,
  ss?: number,
): HTMLCanvasElement | null {
  if (ss === undefined) ss = svgSs(w, h)
  const cw = Math.max(1, Math.round(w * ss))
  const ch = Math.max(1, Math.round(h * ss))
  const ck = `${key}|${cw}x${ch}`
  const hit = svgRasterCache.get(ck)
  if (hit) return hit
  const big = document.createElement('canvas')
  big.width = cw
  big.height = ch
  const bx = big.getContext('2d')
  if (!bx) return null
  bx.imageSmoothingEnabled = true
  bx.imageSmoothingQuality = 'medium'
  bx.drawImage(img, 0, 0, cw, ch)

  // 面积平均（盒式）降采样：2x 结果合回目标尺寸，比浏览器 bilinear 更接近
  // Skia 的解析覆盖率，细斜线的 AA 边缘灰阶才能对上。
  const dw = Math.max(1, Math.round(w))
  const dh = Math.max(1, Math.round(h))
  const out = document.createElement('canvas')
  out.width = dw
  out.height = dh
  const ox = out.getContext('2d')
  if (!ox) return null
  const srcData = bx.getImageData(0, 0, cw, ch).data
  const dst = ox.createImageData(dw, dh)
  const d = dst.data
  const fx = cw / dw
  const fy = ch / dh
  for (let y = 0; y < dh; y++) {
    const sy0 = Math.floor(y * fy)
    const sy1 = Math.max(sy0 + 1, Math.floor((y + 1) * fy))
    for (let x = 0; x < dw; x++) {
      const sx0 = Math.floor(x * fx)
      const sx1 = Math.max(sx0 + 1, Math.floor((x + 1) * fx))
      let r = 0, g = 0, b = 0, a = 0, n = 0
      for (let sy = sy0; sy < sy1; sy++) {
        for (let sx = sx0; sx < sx1; sx++) {
          const i = (sy * cw + sx) * 4
          const al = srcData[i + 3]
          // 预乘 alpha 求平均，避免半透明边缘的 RGB 被底色污染
          r += srcData[i] * al
          g += srcData[i + 1] * al
          b += srcData[i + 2] * al
          a += al
          n++
        }
      }
      const i = (y * dw + x) * 4
      if (a > 0) {
        d[i] = Math.round(r / a)
        d[i + 1] = Math.round(g / a)
        d[i + 2] = Math.round(b / a)
      }
      d[i + 3] = Math.round(a / n)
    }
  }
  ox.putImageData(dst, 0, 0)
  svgRasterCache.set(ck, out)
  return out
}

function loadComponent(pkg: string, name: string): Promise<Comp | null> {
  const key = `${props.project}|${props.branch ?? ''}|${pkg}|${name}`
  if (!compCache.has(key)) {
    compCache.set(
      key,
      api.component(props.project, pkg, name).catch(() => null),
    )
  }
  return compCache.get(key) ?? Promise.resolve(null)
}

// 扩展组件（Button/Label/…）的属性挂在父组件 displayList 的 depth-2 子节点上，
// 如 Toolbar 里每个 FlatIconButton 后面的 <Button icon="..."/>。
// 只有 depth-1 是显示对象；扩展属性要回填给前面的 depth-1 元素。
const EXT_KINDS = new Set(['Button', 'Label', 'ComboBox', 'ProgressBar', 'Slider', 'ScrollBar', 'Tree', 'List'])
type ChildItem = { el: Elem; ext: Elem | null }

// 自动高度组件：根级 `<relation target="X" sidePair="height-height"/>` 让组件高度跟着
// 某个子对象走，而那个子对象又用 gearSize 在不同控制器页换高度（ComPropertyInput 的
// 背景 graph n81 在 propertyId=1 页是 270,30，组件因此从 20 长到 30）。
// API 不下发根级 relation，这里按这类组件的共同特征识别：满宽的子对象 + 它的 gearSize
// 在当前页给出与声明不同的高度。
function autoHeightFromGear(child: Comp, overrides?: Map<string, string>): number {
  const [cw, ch] = size(child.size)
  const selected = effectivePages(child.controllers)
  for (const [n, p] of overrides ?? []) selected.set(n, p)
  let cur: Elem | null = null
  for (const el of child.elements) {
    if (el.depth === 1) {
      cur = el
      continue
    }
    if (el.kind !== 'gearSize' || !cur) continue
    const v = gearValue(el, selected.get(el.attrs.controller ?? ''))
    if (!v) continue
    const [gw, gh] = size(v)
    if (Math.abs(gw - cw) > 0.5 || Math.abs(gh - ch) <= 0.5) continue
    return gh
  }
  return 0
}

// 平面抓图（?flat=1）下不能画调试占位框：官方参考图里没有这些东西，
// 占位框会被 imgdiff 当成真实差异。unsupported 计数留给 sweep 归因。
let flatMode = false
// 运行时模式（?runtime=1，干净 oracle 用）：只给运行时语义与设计视图不同的地方开小口，
// 设计视图抓图不带这个参数，291 基线不受影响。
let runtimeMode = false
let unsupportedCount = 0
// 官方编辑器设计视图统一把控制器显示在「首页」（pages 列表的第一个），
// XML 的 selected 只影响运行时；?flat=1 抓参考图时按设计态渲染。
let designMode = false

// 控制器当前页：设计态取首页，运行态取 XML selected；实例 controller 覆盖在外层再叠加。
function effectivePages(
  controllers: { name: string; pages?: string; selected?: string }[] | undefined,
): Map<string, string> {
  const out = new Map<string, string>()
  for (const c of controllers ?? []) out.set(c.name, designMode ? firstPage(c) : (c.selected ?? ''))
  return out
}

async function prepareChild(
  child: Comp,
  targetW: number,
  targetH: number,
  overrides?: Map<string, string>,
  ext: Elem | null = null,
): Promise<ChildItem[]> {
  const [cw, ch] = size(child.size)
  const tw = targetW > 0 ? targetW : cw
  const th = targetH > 0 ? targetH : ch
  const selected = effectivePages(child.controllers)
  // 实例上的 controller="c1,0,bg,1" 覆盖子组件内部控制器页，用于 gearDisplay/gearIcon。
  for (const [name, page] of overrides ?? []) selected.set(name, page)

  const extByEl = new Map<Elem, Elem>()
  const relByEl = new Map<Elem, Elem[]>()
  const gearByEl = new Map<Elem, Elem[]>()
  let current: Elem | null = null
  for (const el of child.elements) {
    if (el.depth === 1) {
      current = el
      ;(el as any).__items = []
      ;(el as any).__itemCount = 0
      relByEl.set(el, [])
      gearByEl.set(el, [])
      continue
    }
    if (!current) continue
    if (EXT_KINDS.has(el.kind)) {
      // 实例上的 <Button checked="true" controller="c4" page="0"/> 表示：宿主
      // 控制器 c4 处于 page 0 时该按钮为选中态（CreateScrollBarDialog 的
      // 「垂直滚动条」单选）。这里先按宿主控制器解析成 __checked，组件层再据此
      // 选中子组件自己的按钮控制器页（down/selectedOver）。
      if (el.kind === 'Button' && (el.attrs.checked !== undefined || (el.attrs.controller && el.attrs.page))) {
        const hostCtl = (el.attrs.controller ?? '').trim()
        const hostPage = (el.attrs.page ?? '').trim()
        const cur = hostCtl ? selected.get(hostCtl) : undefined
        // controller+page 绑定的是「宿主控制器当前页 == page」→ checked，
        // 与扩展上是否写了 checked="true" 无关（写了的只是默认页的初始态）。
        // 之前要求 checked="true" 才判定，导致 page=1/2 的单选永远不亮。
        const bound = hostCtl !== '' && hostPage !== ''
        const on = bound ? cur === hostPage : el.attrs.checked === 'true'
        extByEl.set(current, { ...el, attrs: { ...el.attrs, __checked: on ? 'true' : 'false' } })
      } else {
        extByEl.set(current, el)
      }
    }
    // List 的 <item> 是 list 的子节点（depth 2）。API 把 XML 展平成带 depth 的
    // 数组，这里按深度把 item 挂回所属 list，供 case 'list' 用 defaultItem 实例化。
    if (el.kind === 'item' && el.depth === 2) {
      ;(current as any).__items.push(el)
      ;(current as any).__itemCount = ((current as any).__itemCount ?? 0) + 1
    }
    if (el.kind === 'relation' && el.depth === 2) relByEl.get(current)!.push(el)
    else if (el.kind.startsWith('gear') && el.depth === 2) gearByEl.get(current)!.push(el)
  }
  // ComboBox 扩展：设计态显示的是「选中项」的 title（selectionController 的页号即
  // 选项下标），实例上的 <ComboBox title="自定义"> 只是编辑器下拉里的当前编辑项。
  // item 是 depth 3（挂在 depth 2 的 <ComboBox> 元素下）。
  const comboItems = new Map<Elem, string[]>()
  const comboHosts = new Map<Elem, string>()
  let curCombo: Elem | null = null
  let curHost = ''
  for (const el of child.elements) {
    if (el.depth === 1) {
      curHost = String(el.attrs.id || el.attrs.name || '')
      curCombo = null
      continue
    }
    if (el.depth === 2) {
      curCombo = el.kind === 'ComboBox' ? el : null
      if (curCombo) {
        comboItems.set(curCombo, [])
        comboHosts.set(curCombo, curHost)
      }
      continue
    }
    if (el.depth === 3 && el.kind === 'item' && curCombo) {
      comboItems.get(curCombo)!.push(el.attrs.title ?? '')
    }
  }
  const comboTitles = new Map<Elem, string>()
  for (const [combo, titles] of comboItems) {
    const injected = comboItemsOverrides.get(comboHosts.get(combo) ?? '')
    if (injected?.length) {
      titles.length = 0
      titles.push(...injected)
    }
    const ctlName = (combo.attrs.selectionController ?? '').trim()
    let idx = 0
    if (ctlName) {
      // 有 selectionController 时由宿主控制器页决定选中项（页号即下标）。
      const pageNo = Number(selected.get(ctlName) ?? '0')
      idx = Number.isFinite(pageNo) ? pageNo : 0
    } else {
      // 没有控制器时，实例上的 title 就是「选中的那一项」（是/否、默认/自定义…）。
      const want = (combo.attrs.title ?? '').trim()
      const found = want ? titles.indexOf(want) : -1
      idx = found >= 0 ? found : 0
    }
    idx = Math.max(0, Math.min(idx, titles.length - 1))
    comboTitles.set(combo, titles[idx] ?? '')
  }

  const out: ChildItem[] = []
  const groupDeltas = new Map<string, { dx: number; dy: number }>()
  // left-right 关系的延后平移（见关系循环）与每个元素的设计期/最终位置。
  const followRight: { el: Elem; targetId: string; tx0: number; t0w: number }[] = []
  const finalPos = new Map<string, { x: number; y: number; w: number; h: number }>()
  const tx0Of = new Map<string, number>()
  for (const el0 of child.elements) {
    if (el0.depth === 1 && el0.attrs.id) tx0Of.set(el0.attrs.id, size(el0.attrs.xy)[0])
  }
  const gearHidden = computeGearHidden(child.elements, selected)
  // 组件实例的自然尺寸（根级 relation：宽度/高度跟随子元素，如 FlatTextButton_as
  // 随标题文本变宽）。扩展组件只影响名为 title/icon 的子对象。
  const natById = new Map<string, { w: number; h: number }>()
  const byId = new Map<string, Elem>()
  for (const el of child.elements) {
    if (el.depth !== 1) continue
    if (el.attrs.id) byId.set(el.attrs.id, el)
    if (el.kind !== 'component' || !el.attrs.src) continue
    const elPkg = el.attrs.pkg ? await resolvePkg(el.attrs.pkg) : (child.package ?? '')
    // 元素自己的扩展（如 <component name=n78 RadioButton><Button title="普通组"/>）
    // 决定自然尺寸；实例级扩展（外层 <Button title>）只作用于 title/icon 子对象。
    const ownExt = extByEl.get(el)
    const elExt = mergeExt(
      ownExt,
      ext && (el.attrs.name === 'title' || el.attrs.name === 'icon') ? ext : null,
    )
    const nat = await naturalComponentSize(elPkg, el.attrs.src, el.attrs, elExt)
    if (nat && el.attrs.id) natById.set(el.attrs.id, nat)
  }
  // GTree 的缩进：树项里的空 graph「indent」宽度 = level * indent。官方把缩进
  // 做在组件内部（icon/expandButton 用 relation target=indent 跟随），所以这里
  // 用扩展属性 indent 覆盖它的自然宽度，兄弟 relation 会带动 icon/按钮。
  const treeIndent = ext?.attrs.indent !== undefined ? Number(ext.attrs.indent) : null
  if (treeIndent !== null && Number.isFinite(treeIndent)) {
    for (const el of child.elements) {
      if (el.depth !== 1 || el.attrs.name !== 'indent' || !el.attrs.id) continue
      const [, ih0] = size(el.attrs.size)
      natById.set(el.attrs.id, { w: Math.max(0, treeIndent), h: ih0 })
    }
  }
  // Slider 扩展：进度条「bar」宽度 = 组件宽 × value/max（设计态默认 value=0 → 0），
  // grip 用 relation target=bar right-right 跟随，会落到 bar 右端（值为 0 时贴左边）。
  // 不改的话 bar 一直占满宽度、grip 停在声明位置（TimelineView 的 maxFrame 滑块偏右 112px）。
  const progExt = String(child.root_attrs?.extention ?? '')
  // ProgressBar 只有在实例显式写了 value 时才收窄：设计视图里裸 `<ProgressBar/>`
  // （Basic/ProgressBar 自身）官方画的是满格，按 0 收窄会把参考图的整条黄条抹掉。
  // Slider 同理：`<Slider/>` 既没 max 也没 value 时官方**不跑扩展**（Basic/Slider_HZ 与
  // HueSlider 的 grip 停在声明位置、bar 保持声明长宽）；只有写了 max 或 value 才按
  // value/max 收窄（TimelineView 的 `<Slider max="20"/>` 是真按 0 收到左边）。
  const sliderActive =
    progExt === 'Slider' && (ext?.attrs.value !== undefined || ext?.attrs.max !== undefined)
  // 运行时模式下裸 `<ProgressBar/>` 走 GProgressBar 的运行时默认值（value=50 / max=100），
  // 画半格；设计视图官方画满格，所以只在 runtime 模式收窄，避免改坏 291 设计基线。
  const runtimeBareProgress =
    runtimeMode && progExt === 'ProgressBar' && ext?.attrs.value === undefined
  if (
    sliderActive ||
    (progExt === 'ProgressBar' && (ext?.attrs.value !== undefined || runtimeBareProgress))
  ) {
    const maxV = Number(ext?.attrs.max ?? 100)
    const valueV = Number(ext?.attrs.value ?? (runtimeBareProgress ? 50 : 0))
    const ratio = maxV > 0 ? Math.min(1, Math.max(0, valueV / maxV)) : 0
    // ProgressBar 在组件被拉伸时也要按比例放大满格宽度：官方 FGUI 的
    // _barMaxWidth 会随组件尺寸缩放（DownloadDialog 实例 316 宽 / 组件声明 145 宽，
    // bar 声明 142 → 满格 309.5，value=50 时画 155）；Slider 不缩放。
    const [dw] = size(child.size)
    const scaleW = progExt === 'ProgressBar' && dw > 0 ? tw / dw : 1
    for (const el of child.elements) {
      if (el.depth !== 1 || !el.attrs.id) continue
      // 进度条子对象名不固定：Slider 用 bar、ProgressBar 用 bar/title，
      // HueSlider 用 bar_v（竖直进度）。统一按「名字为 bar/title 或以 bar_ 开头」匹配。
      const elName = el.attrs.name ?? ''
      if (elName !== 'bar' && elName !== 'title' && !elName.startsWith('bar_')) continue
      const [bw, bh] = size(el.attrs.size)
      natById.set(el.attrs.id, bw >= bh
        ? { w: Math.round(bw * scaleW * ratio), h: bh }
        : { w: bw, h: Math.round(bh * ratio) })
    }
  }
  // 只有「靠父容器 relation 撑开」的元素才用固有尺寸做基准：其它没写 size 的 image
  // （9 宫格背景等）官方仍按 0 处理，盲目套固有尺寸会把布局撑坏。
  const stretchSet = new Set<Elem>()
  for (const el of child.elements) {
    const rels: Elem[] | undefined = relByEl.get(el)
    if (!rels || rels.length === 0) continue
    for (const r of rels) {
      if (r.attrs.target) continue
      const pairs = String(r.attrs.sidePair ?? '').split(',')
      const parentRel = pairs.some((pair) => {
        const [side, rawTarget] = pair.split('-')
        const target = rawTarget === undefined ? side : rawTarget.replace(/%$/, '')
        return side === target && (side === 'width' || side === 'height')
      })
      if (parentRel) {
        stretchSet.add(el)
        break
      }
    }
  }
  // 没有 size 的 image：先把图片的固有尺寸取出来，供 relation 的增量基准使用。
  await ensureResSizes()
  const natImgSize = new Map<Elem, { w: number; h: number }>()
  for (const el of child.elements) {
    if (el.depth !== 1 || el.kind !== 'image' || el.attrs.size) continue
    const srcId = el.attrs.src ?? ''
    if (!srcId) continue
    const p2 = el.attrs.pkg ? await resolvePkg(el.attrs.pkg) : (child.package ?? '')
    // SVG 的固有尺寸取 package.xml 里登记的 width/height（add.svg 是 16x16）；
    // 浏览器的 naturalWidth 对 viewBox-only 的 SVG 不可靠（常报 128）。
    const rs = resSize.get(`${p2}|${srcId}`)
    if (rs && rs.w > 0) {
      natImgSize.set(el, { w: rs.w, h: rs.h })
      continue
    }
    const img = await loadImage(assetUrl(p2, srcId))
    if (img && img.naturalWidth > 0) natImgSize.set(el, { w: img.naturalWidth, h: img.naturalHeight })
  }
  for (const el of child.elements) {
    if (el.depth !== 1) continue
    if (gearHidden.elems.has(el)) continue
    const gname = el.attrs.group
    if (gname && gearHidden.groups.has(gname)) continue
    const [declX, declY] = size(el.attrs.xy)
    // gearXY：控制器页可以覆盖元素坐标。XML 里的 xy 记的是「保存时那一页」的值，
    // 所以直接读 xy 会串页——GearPropsItem2 的 controller 元素页 0 是 28（= xy）、
    // 页 1 是 39（= gearXY 的 default），GearPropsPanel 的列表项把 second 覆盖到 1 页，
    // 不取 gearXY 就会把控制器图标画在 28 而不是官方的 39。
    let gxy: string | undefined
    for (const gear of gearByEl.get(el) ?? []) {
      if (gear.kind !== 'gearXY') continue
      const v = gearValue(gear, selected.get(gear.attrs.controller ?? ''))
      if (v) gxy = v
    }
    const [ox, oy] = gxy ? size(gxy) : [declX, declY]
    const [owOrig, ohOrig] = size(el.attrs.size)
    // 没写 size 的 image 用图片固有尺寸作为基准（Button_light 的背景图就是
    // `<image xy="0,0">` + `relation sidePair="width,height"`，靠父容器增量撑开）。
    // SVG 图标没有声明尺寸时按矢量固有尺寸画（Basic 的 add.svg 就是 `<image>`.+
    // middle-middle 关系）；位图仍只在「靠 relation 撑开」时才用固有尺寸。
    const isSvgEl =
      el.attrs.fileName?.toLowerCase().endsWith('.svg') ||
      (() => {
        const sid = el.attrs.src ?? ''
        if (!sid) return false
        const pkgName = el.attrs.pkg ?? child.package ?? ''
        return resSvg.has(`${pkgName}|${sid}`)
      })()
    const natImg =
      !owOrig && !ohOrig && (stretchSet.has(el) || isSvgEl) ? natImgSize.get(el) : undefined
    const ow = natImg ? natImg.w : owOrig
    const oh = natImg ? natImg.h : ohOrig
    // 根级 relation 撑出的自然尺寸作为基准（无则用声明的 size）。
    const nat = el.attrs.id ? natById.get(el.attrs.id) : undefined
    let x = ox
    let y = oy
    let w = nat ? nat.w : ow
    let h = nat ? nat.h : oh
    let attrsChanged = false
    const attrs = { ...el.attrs }
    const baseW = nat ? nat.w : ow
    const baseH = nat ? nat.h : oh
    for (const rel of relByEl.get(el) ?? []) {
      const relTarget = rel.attrs.target
      if (!relTarget) {
        // 相对父容器的 relation。工具栏 FlatIconButton 的 graph/loader 都是
        // width-width,height-height，实例 28x24 时不能整体缩放。
        for (const pair of (rel.attrs.sidePair ?? '').split(',')) {
          // sidePair 可能带百分比后缀（width-width%、height-height%）：设计态按同样
          // 的增量处理（ControllerInput 的 DropdownButton 即 width-width%，实例
          // 120 时子元素要从声明的 152 收到 120）。
          // sidePair 也支持省略目标边的简写「width,height」（等价于 width-width,
          // height-height，目标为空 = 父容器），Button_light 的子元素就是这种写法。
          const [side, rawTarget] = pair.split('-')
          const target = rawTarget === undefined
            ? side
            : rawTarget.endsWith('%') ? rawTarget.slice(0, -1) : rawTarget
          if (side === 'width' && target === 'width') w = baseW + (tw - cw)
          else if (side === 'height' && target === 'height') h = baseH + (th - ch)
          // right-bottom 的语义是「与父容器右/下边缘的距离保持不变」：
          // 原边距 = cw - ox - ow，新坐标 = tw - ow - 原边距 = tw - cw + ox。
          else if (side === 'right' && target === 'right') x = tw - cw + ox
          // left-right「元素左边到父右边的距离不变」与 right-right 同解：
          // TextInput 的 clear 按钮 xy=53（组件宽 71）、实例 139 时落在 x=121。
          else if (side === 'left' && target === 'right') x = tw - cw + ox
          else if (side === 'bottom' && target === 'bottom') y = th - ch + oy
          // center-center 也是四舍五入：DownloadDialog 的提示文本在 360 宽的对话框里
          // (360-125)/2 = 117.5，官方落在 118（trunc 会低 1px，整行文字左移）。
          // ⚠️ 只在**实例尺寸与组件声明尺寸不同**时才重算：官方编辑器打开组件本身时
          // 显示的是 XML 里保存的 xy，不会拿 relation 重新居中（PreviewView 的 play
          // 声明 y=75、居中算出来 68，官方参考图是 75；PopupMenuButton 的箭头 6 vs 5
          // 同理）。relation 是「父容器尺寸变化时按增量移动」，不是每次打开都绝对居中。
          else if (side === 'center' && target === 'center' && tw !== cw) x = Math.round((tw - ow) / 2)
          else if (side === 'middle' && target === 'middle' && (th !== ch || el.kind === 'text' || el.kind === 'richtext')) {
            const ohRel =
              (el.kind === 'text' || el.kind === 'richtext') && el.attrs.autoSize === undefined
                ? roundHalfEven(num(el.attrs.fontSize, 12) * 1.25) + 4
                : oh
            // 文本按实际行高居中后再对齐：官方 FTextField y=4 时文字墨迹从 y=9 起，
            // trunc(4.5)=4 会整体高 1px，这里四舍五入。
            y = Math.round((th - ohRel) / 2)
          }
        }
        continue
      }
      // 兄弟 relation：目标元素尺寸变化时，按同样的增量调整本元素的边。
      // RelationLabel 的 percent/graph 都是 target=title、width-width。
      const targetEl = byId.get(relTarget)
      if (!targetEl) continue
      const [t0w, t0h] = size(targetEl.attrs.size)
      const targetNat = targetEl.attrs.id ? natById.get(targetEl.attrs.id) : undefined
      const twNow = targetNat ? targetNat.w : t0w
      const thNow = targetNat ? targetNat.h : t0h
      for (const pair of (rel.attrs.sidePair ?? '').split(',')) {
        const [side, rawTarget] = pair.split('-')
        const target = rawTarget && rawTarget.endsWith('%') ? rawTarget.slice(0, -1) : rawTarget
        if (side === 'width' && target === 'width') w += twNow - t0w
        else if (side === 'height' && target === 'height') h += thNow - t0h
        else if (side === 'right' && target === 'right') x += twNow - t0w
        // left-right / leftext-right：元素左（或文本左）边与目标右边保持原间距，
        // 目标变宽时元素右移同样增量（TransitionPropsPanel 的 InfoButton 跟着
        // EmCheckbox_as 变窄 1px 落到 168；HierarchyView_item 的标题跟图标走）。
        // left-right / leftext-right：元素左（文本左）边与目标右边保持原间距。
        // 目标的右缘可能因为别的 relation 或树缩进移动，所以这里只登记，
        // 等所有元素的最终位置算完后再按「右缘实际位移」平移（见下方 followRight）。
        else if ((side === 'left' || side === 'leftext') && target === 'right') {
          followRight.push({ el, targetId: relTarget, tx0: tx0Of.get(relTarget) ?? 0, t0w })
        }
        // top-bottom：元素顶边贴目标底边（HueSlider 的 grip 跟 bar_v 的底端走），
        // 与 bottom-bottom 同为「保持原间距」的增量公式。
        else if (side === 'top' && target === 'bottom') y += thNow - t0h
        else if (side === 'bottom' && target === 'bottom') y += thNow - t0h
      }
    }
    // 树项缩进：位于缩进列之后的元素（icon 30、expandButton 15、title 50、sign 45）
    // 整体右移 delta。官方的 relation 链（title→icon→indent）是逐级传播的，
    // 这里按下标的声明 x 统一平移，避免多级链依赖遍历顺序。
    if (treeIndent !== null && Number.isFinite(treeIndent) && ox >= 15) {
      x += treeIndent - 16
    }
    // gearIcon 的当前页值（UserInfo 头像默认页就是 gearIcon 的 default）。
    if (el.kind === 'loader') {
      for (const gear of gearByEl.get(el) ?? []) {
        if (gear.kind !== 'gearIcon') continue
        const v = gearValue(gear, selected.get(gear.attrs.controller))
        if (v && v !== attrs.url) {
          attrs.url = v
          attrsChanged = true
        }
      }
    }
    // gearText 的当前页文本（ControllerEdit_ActionItem 的 n68 用 type 控制器
    // 在「播放动效/切换页面」之间切换）。
    if (el.kind === 'text') {
      for (const gear of gearByEl.get(el) ?? []) {
        if (gear.kind !== 'gearText') continue
        const v = gearValue(gear, selected.get(gear.attrs.controller))
        if (v !== undefined && v !== attrs.text) {
          attrs.text = v
          attrsChanged = true
        }
      }
    }
    // gearSize 的当前页尺寸（值形如 "270,30,1,1" = 宽,高,scaleX,scaleY）。
    // ComPropertyInput 的背景 graph 靠它在 propertyId=1 页长到 270x30。
    {
      for (const gear of gearByEl.get(el) ?? []) {
        if (gear.kind !== 'gearSize') continue
        const v = gearValue(gear, selected.get(gear.attrs.controller ?? ''))
        if (!v) continue
        const [gw, gh] = size(v)
        if (gw > 0 && gh > 0 && (gw !== w || gh !== h)) {
          w = gw
          h = gh
          attrsChanged = true
        }
      }
    }
    // gearColor 的当前页颜色（值形如 "#bdbdbd,#000000|#ffffff,#000000"，每页一对
    // 「文字色,描边色」）。TabButton_as 的选中页签标题在 selectedOver 页是白色，
    // 不取 gearColor 的话所有页签标题都停在声明的 #bdbdbd。
    if (el.kind === 'text' || el.kind === 'richtext' || el.kind === 'image') {
      for (const gear of gearByEl.get(el) ?? []) {
        if (gear.kind !== 'gearColor') continue
        const v = gearValue(gear, selected.get(gear.attrs.controller ?? ''))
        const fg = v !== undefined ? String(v).split(',')[0]?.trim() : undefined
        if (fg && fg !== attrs.color) {
          attrs.color = fg
          // 记下「颜色来自 gearColor」：实例的 titleColor 不应该盖掉控制器的颜色。
          attrs.__gearColor = 'true'
          attrsChanged = true
        }
      }
    }
    // richtext 的 UBB 标记（[url=…]…[/url]、[b]…[/b] 等）只影响样式，静态渲染
    // 先剥成纯文本；[url] 链接在官方是「文字 + 下划线」，整体按下划线处理。
    if (el.kind === 'richtext') {
      const raw = attrs.text ?? ''
      const plain = raw.replace(/\[[^\]]*\]/g, '')
      if (plain !== raw) {
        attrs.text = plain
        attrsChanged = true
      }
      if (raw.includes('[url')) {
        attrs.underline = 'true'
        attrsChanged = true
      }
    }
    // pivot + anchor：`pivot="0,0.5" anchor="true"` 表示 xy 指向组件的枢轴点
    // （HueSlider 的 grip 用左中点在滑轨上对齐），绘制时要把左上角退回半个高度。
    if (el.attrs.anchor === 'true' && el.attrs.pivot) {
      const [px, py] = size(el.attrs.pivot)
      x -= w * px
      y -= h * py
    }
    if (x !== ox || y !== oy || w !== ow || h !== oh) {
      attrs.xy = `${x},${y}`
      attrs.size = `${w},${h}`
      attrsChanged = true
    }
    const baseExt = extByEl.get(el) ?? null
    const comboTitle0 = baseExt ? comboTitles.get(baseExt) : undefined
    const comboHostKey = String(el.attrs.id || el.attrs.name || '')
    const comboTitle =
      comboTitleOverrides.get(comboHostKey) ??
      (el.attrs.name ? comboTitleOverrides.get(String(el.attrs.name)) : undefined) ??
      comboTitle0
    if (baseExt) {
      ;(el as any).__comboItems = comboItems.get(baseExt) ?? []
      ;(el as any).__comboSelected = comboTitle
    }
    // 组自身的 relation 位移记下来，循环结束后再平移到成员上（组不绘制，但成员要跟）。
    // 官方 GGroup.SetXY 就是按增量平移成员，gearXY 换页同理（ReferenceView 的 n24
    // 在 c1 页 1 上是 35,90），所以这里记「相对声明 xy 的总位移」。
    if (el.kind === 'group' && el.attrs.id) {
      const gdx = x - declX
      const gdy = y - declY
      if (gdx || gdy) {
        const prev = groupDeltas.get(el.attrs.id)
        groupDeltas.set(el.attrs.id, { dx: (prev?.dx ?? 0) + gdx, dy: (prev?.dy ?? 0) + gdy })
      }
    }
    if (el.attrs.id) finalPos.set(el.attrs.id, { x, y, w, h })
    out.push({
      el: attrsChanged ? { ...el, attrs } : el,
      ext:
        comboTitle === undefined || !baseExt
          ? baseExt
          : { ...baseExt, attrs: { ...baseExt.attrs, __comboTitle: comboTitle } },
    })
  }
  // 组位移传播：HierarchyView_item 的分隔线/状态按钮都挂在
  // `<group id="n16_un0b" xy="140,0" size="46,22"><relation target="" sidePair="right-right"/></group>`
  // 上，列表项被拉宽时官方把整组右移 79px（140 → 219），成员跟着走。
  if (groupDeltas.size) {
    for (const item of out) {
      const g = item.el.attrs.group
      if (!g) continue
      const d = groupDeltas.get(g)
      if (!d) continue
      const [ix, iy] = size(item.el.attrs.xy)
      item.el = { ...item.el, attrs: { ...item.el.attrs, xy: `${ix + d.dx},${iy + d.dy}` } }
    }
  }
  // left-right 延后平移：目标右缘实际移动了多少（自身位移 + 宽度增量），就移动多少。
  if (followRight.length) {
    for (const f of followRight) {
      const t = finalPos.get(f.targetId)
      if (!t) continue
      const dx = t.x - f.tx0 + (t.w - f.t0w)
      if (!dx) continue
      const item = out.find((o) => o.el === f.el)
      if (!item) continue
      const [ix, iy] = size(item.el.attrs.xy)
      item.el = { ...item.el, attrs: { ...item.el.attrs, xy: `${ix + dx},${iy}` } }
    }
  }
  return out
}

// 扩展组件只改写 host 组件内部的 loader/text，不改变组件自身 XML。
function applyExtension(el: Elem, ext: Elem | null): Elem {
  if (!ext) return el
  const a = { ...el.attrs }
  if (el.kind === 'loader') {
    const icon = ext.attrs.icon ?? ext.attrs.url
    if (icon) a.url = icon
  } else if (el.kind === 'text' || el.kind === 'richtext') {
    // ComboBox 显示的是选中项的 title（prepareChild 已按 selectionController 页算好）。
    const comboTitle = ext.attrs.__comboTitle
    // Button 的选中态用 selectedTitle：GearPropsPanel 的「与/或」按钮是
    // title="与" selectedTitle="或"，实例 controller + page 判定为选中后官方显示「或」。
    const picked = ext.attrs.__checked === 'true' && ext.attrs.selectedTitle !== undefined
    const title = picked ? (ext.attrs.selectedTitle ?? '') : (ext.attrs.title ?? '')
    if (comboTitle !== undefined) a.text = comboTitle
    else if (title !== '') a.text = title
    else if (ext.attrs.prompt !== undefined && !(el.attrs.text ?? '')) {
      // 输入框的 prompt（占位提示）：实例上的 <Label prompt="[color=#959595]查找...[/color]"/>，
      // 当输入文本为空时按 placeholder 显示，UBB 只用来指定颜色。
      const prompt = ext.attrs.prompt
      const m = /\[color=(#[0-9a-fA-F]{6,8})\]([\s\S]*?)\[\/color\]/.exec(prompt)
      a.text = prompt.replace(/\[[^\]]*\]/g, '')
      if (m) a.color = m[1]
    }
    // Button/Label 扩展的标题样式：`<Button title="立即更新" titleColor="#993300"/>`
    // 官方把 titleColor 直接作用到标题文本上（NewVersionPrompt 的「立即更新」是红棕色）。
    // gearColor 优先：控制器换了页的颜色不被实例的 titleColor 盖掉。
    if (ext.attrs.titleColor && !el.attrs.__gearColor) a.color = ext.attrs.titleColor
    if (ext.attrs.titleFontSize && !el.attrs.__gearFontSize) a.fontSize = ext.attrs.titleFontSize
  }
  return { ...el, attrs: a }
}

// 用官方烘焙的 glyph 位图绘制单行文字（支持颜色 tint 与 bold）；返回 false 回退 fillText
function drawAtlasText(
  ctx: CanvasRenderingContext2D,
  text: string,
  fontSize: number,
  bold: boolean,
  a: Record<string, string | undefined>,
  x: number,
  y: number,
  w: number,
  vOff: number,
  underlineOffset?: number,
  hardThr?: number,
): boolean {
  if (!text || text.includes('\n')) return false
  // ?atlas=off 是显式关闭，不参与回退统计
  if (atlasOff) return false
  const key = atlasKey(fontSize, bold)
  atlasStats.drawn++
  atlasStats.textKeys.add(key)
  const data = getAtlasByKey(key)
  if (!data) {
    if (atlasImageCount() === 0) atlasStats.notLoaded++
    else {
      atlasStats.noSize++
      atlasStats.missingKeys.add(key)
    }
    if (atlasDebug) (window as any).__atlasDebug = { key, text, data: false }
    return false
  }
  const spec = colorSpec(a.color)
  const tinted = hardThr ? hardAtlas(key, spec.rgb, hardThr) : tintedAtlas(key, spec.rgb)
  if (!tinted) {
    atlasStats.notLoaded++
    if (atlasDebug) (window as any).__atlasDebug = { key, text, data: !!data, tinted: false }
    return false
  }
  const chars = Array.from(text)
  const letterSpacing = num(a.letterSpacing, 0)
  // 缺字时不再整行回退 fillText：官方 Skia 的光栅比 Chrome 的 13px 中文更细，
  // 整行回退会让「有一个字没烘」的整句都变粗（NewVersionPrompt 的标题就是这样）。
  // 改成缺哪个字就地用 fillText 补那个字，其余照旧贴官方字模。
  const missing = chars.filter((ch) => !data.glyphs[ch])
  if (missing.length > 0) {
    atlasStats.missingGlyph++
    for (const ch of missing) atlasStats.missingGlyphs.add(ch)
    // 调试：按字号收集缺字，供补烘字模时生成字符集（?atlasMiss=1 时挂到 window）
    const bucket = ((window as any).__atlasMissing ??= {}) as Record<string, string[]>
    const list = bucket[key] ?? (bucket[key] = [])
    for (const ch of missing) if (!list.includes(ch)) list.push(ch)
  }
  if (atlasDebug) (window as any).__atlasDebug = { key, text, missing }

  const gutter = 2
  const fallbackAdv = new Map<string, number>()
  ctx.font = `${bold ? 'bold ' : ''}${fontSize}px "Microsoft YaHei", "Segoe UI", sans-serif`
  for (const ch of missing) {
    if (!fallbackAdv.has(ch)) fallbackAdv.set(ch, Math.round(ctx.measureText(ch).width))
  }
  const advOf = (ch: string): number => data.glyphs[ch]?.advance ?? fallbackAdv.get(ch) ?? 0
  const total =
    chars.reduce((s, ch) => s + advOf(ch), 0) +
    letterSpacing * Math.max(0, chars.length - 1)
  if (atlasDebug) (window as any).__atlasDebug = { key, text, hit: true, total, x, y, w, vOff }
  atlasStats.hit++
  let pen =
    a.align === 'center'
      ? Math.trunc(x + w / 2 - total / 2)
      : a.align === 'right'
        ? Math.trunc(x + w - gutter - total)
        : x + gutter
  ctx.save()
  ctx.globalAlpha *= spec.alpha
  ctx.imageSmoothingEnabled = false
  const inkOff = Math.round(0.2727 * fontSize + 1.27)
  for (let ci = 0; ci < chars.length; ci++) {
    const ch = chars[ci]
    const g = data.glyphs[ch]
    if (!g) {
      // 缺失字形：用浏览器字体就地补绘（基线与非字模路径一致）
      ctx.save()
      ctx.globalAlpha = spec.alpha
      ctx.textAlign = 'left'
      ctx.fillStyle = color(a.color, '#000000')
      ctx.fillText(ch, pen, y + vOff + inkOff)
      if (pixiMode) {
        recordPixi({
          kind: 'text',
          matrix: pixiMatrixOf(ctx),
          x: pen,
          y: y + vOff + inkOff,
          w: 0,
          h: fontSize,
          alpha: ctx.globalAlpha,
          text: ch,
          fontSize,
          lineHeight: roundHalfEven(fontSize * 1.25),
          letterSpacing: 0,
          color: a.color ?? '#000000',
          bold,
          align: 'left',
          vAlign: 'top',
        })
      }
      ctx.restore()
    } else if (g.w > 0 && g.h > 0) {
      ctx.drawImage(tinted, g.x, g.y, g.w, g.h, pen + g.bearingX, y + vOff + gutter + g.bearingY, g.w, g.h)
      if (pixiMode) {
        recordPixi({
          kind: 'image',
          matrix: pixiMatrixOf(ctx),
          x: pen + g.bearingX,
          y: y + vOff + gutter + g.bearingY,
          w: g.w,
          h: g.h,
          alpha: ctx.globalAlpha,
          url: '',
          source: tinted as HTMLCanvasElement,
          src: [g.x, g.y, g.w, g.h],
        })
      }
    }
    pen += advOf(ch) + (ci + 1 < chars.length ? letterSpacing : 0)
  }
  ctx.restore()

  // 下划线（TextField.underline=true，LinkButton 等）：线贴文本框底边、宽度等于
  // 文字 advance 之和。官方 LinkButton title 为 53x16@6,1，下划线落在 y+16。
  if (a.underline === 'true') {
    const uh = underlineOffset ?? size(a.size)[1]
    if (uh > 0) {
      ctx.fillStyle = color(a.color, '#000000')
      ctx.fillRect(pen - total, y + vOff + uh, total, 1)
      if (pixiMode) {
        recordPixi({
          kind: 'graph',
          matrix: pixiMatrixOf(ctx),
          x: pen - total,
          y: y + vOff + uh,
          w: total,
          h: 1,
          alpha: ctx.globalAlpha,
          shape: 'rect',
          fill: a.color ?? '#000000',
          stroke: null,
          lineSize: 0,
        })
      }
    }
  }
  return true
}

setAtlasWidthProvider(atlasTextWidth)

// 按可用宽度逐字符折行：官方 TextField 对 CJK 按字符断行（PublishPackageSettings
// 的「…发布包中）」就断在词中间），这里同样不做单词回退。
function wrapLine(
  ctx: CanvasRenderingContext2D,
  text: string,
  fontSize: number,
  bold: boolean,
  avail: number,
  letterSpacing = 0,
): string[] {
  const data = getAtlas(fontSize, bold)
  const advOf = (ch: string): number => {
    const g = data?.glyphs[ch]
    return g ? g.advance : ctx.measureText(ch).width
  }
  const out: string[] = []
  let line = ''
  let width = 0
  for (const ch of Array.from(text)) {
    const adv = advOf(ch)
    const step = line ? adv + letterSpacing : adv
    if (width + step > avail && line) {
      out.push(line)
      line = ch
      width = adv
    } else {
      line += ch
      width += step
    }
  }
  out.push(line)
  return out
}

function idOf(image: Elem): string | null {
  return image.attrs.src ?? null
}

// 官方编辑器的 graph 形状是无抗锯齿栅格化的：EditingTransitionBar 的圆角框在参考图里
// 只有「全有 / 全无」两种 alpha（0 与 158，没有半覆盖像素），UserInfo 的椭圆环顶点是
// 一行 6 个纯色像素而不是渐变。canvas2d 画路径一定带 AA，所以这里把形状按 4 倍超采样
// 画进离屏 canvas，再按像素中心点采样回 1x —— 等价于 1 采样/像素的光栅化，边缘变硬且
// 几何落在正确的像素上。返回 false 表示面积过大、调用方应回退到带 AA 的直接绘制。
const HARD_SHAPE_S = 4
// 椭圆环的实测解：中心 (12,12)、外半径 11.9、内半径 10.9（24×24 的 UserInfo 环，
// 366 个已知像素零误差）。也就是边框画在内沿、且整圈再往内收 0.1px——官方是 GDI+
// 的 1px 笔触，半像素偏置让外沿落在 11.9 而不是 12；4 倍超采样的量化步长是 0.25px，
// 分不出这 0.1px，所以椭圆用 16 倍超采样（步长 0.0625）。
const ELLIPSE_INSET = 0.1
const HARD_ELLIPSE_S = 16
// 官方圆角 mesh 的角是每角 3 个点（30°/60°/90°），第 2 个点内凹 ~0.06r —— 用
// GripButton 胶囊与 InlineSearchBar 环的参考图掩膜逐像素反解出来的（圆弧模型
// 在 45° 会多出 4px，只有这个 2/3 点内凹能同时对上两者的阶梯）。
function dentedPoly(
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
): { x: number; y: number }[] {
  const rr = Math.max(0, Math.min(r, w / 2, h / 2))
  const dent = rr * 0.06
  const pts: { x: number; y: number }[] = []
  const arc = (cx: number, cy: number, a0: number) => {
    for (let i = 1; i <= 3; i++) {
      const a = a0 + (Math.PI / 2) * (i / 3)
      const rad = i === 2 ? rr - dent : rr
      pts.push({ x: cx + rad * Math.cos(a), y: cy + rad * Math.sin(a) })
    }
  }
  pts.push({ x: x + rr, y })
  pts.push({ x: x + w - rr, y })
  arc(x + w - rr, y + rr, -Math.PI / 2)
  pts.push({ x: x + w, y: y + h - rr })
  arc(x + w - rr, y + h - rr, 0)
  pts.push({ x: x + rr, y: y + h })
  arc(x + rr, y + h - rr, Math.PI / 2)
  pts.push({ x, y: y + rr })
  arc(x + rr, y + rr, Math.PI)
  return pts
}
function polyInside(pts: { x: number; y: number }[], px: number, py: number): boolean {
  let c = false
  for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    const a = pts[i]
    const b = pts[j]
    if ((a.y > py) !== (b.y > py) && px < ((b.x - a.x) * (py - a.y)) / (b.y - a.y) + a.x) c = !c
  }
  return c
}
function rgbaOf(css: string | undefined, fallback: string): [number, number, number, number] {
  const s = (css ?? fallback).trim()
  if (/^#[0-9a-fA-F]{8}$/.test(s)) {
    return [
      parseInt(s.slice(3, 5), 16),
      parseInt(s.slice(5, 7), 16),
      parseInt(s.slice(7, 9), 16),
      parseInt(s.slice(1, 3), 16),
    ]
  }
  if (/^#[0-9a-fA-F]{6}$/.test(s)) {
    return [
      parseInt(s.slice(1, 3), 16),
      parseInt(s.slice(3, 5), 16),
      parseInt(s.slice(5, 7), 16),
      255,
    ]
  }
  return [0, 0, 0, 0]
}
// 圆角 graph 的软件光栅器：1 采样/像素（像素中心）+ even-odd，直接写像素而不是
// 让 canvas 先抗锯齿再多数表决——官方的 SourceCopy 环与 2/3 点内凹都依赖这一点。
function roundRectRaster(
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
  ls: number,
  fillCss: string | undefined,
  lineCss: string | undefined,
  fillInvisible: boolean,
  borderOn: boolean,
): { canvas: HTMLCanvasElement; x0: number; y0: number } | null {
  const x0 = Math.floor(x) - 1
  const y0 = Math.floor(y) - 1
  const w0 = Math.ceil(w) + 3
  const h0 = Math.ceil(h) + 3
  if (w0 <= 0 || h0 <= 0 || w0 * h0 > 600000) return null
  const outer = dentedPoly(x, y, w, h, Math.max(0, r))
  const inner = borderOn
    ? dentedPoly(x + ls, y + ls, Math.max(0, w - 2 * ls), Math.max(0, h - 2 * ls), Math.max(0, r - ls))
    : null
  const fill = rgbaOf(fillCss, '#00000000')
  const line = rgbaOf(lineCss, '#00000000')
  const out = document.createElement('canvas')
  out.width = w0
  out.height = h0
  const oc = out.getContext('2d')
  if (!oc) return null
  const img = oc.createImageData(w0, h0)
  const d = img.data
  for (let yy = 0; yy < h0; yy++) {
    for (let xx = 0; xx < w0; xx++) {
      const px = x0 + xx + 0.5
      const py = y0 + yy + 0.5
      let col: [number, number, number, number] | null = null
      if (inner && polyInside(inner, px, py)) {
        if (!fillInvisible) col = fill
      } else if (polyInside(outer, px, py)) {
        col = borderOn ? line : fillInvisible ? null : fill
      }
      if (!col || col[3] === 0) continue
      const di = (yy * w0 + xx) * 4
      d[di] = col[0]
      d[di + 1] = col[1]
      d[di + 2] = col[2]
      d[di + 3] = col[3]
    }
  }
  oc.putImageData(img, 0, 0)
  return { canvas: out, x0, y0 }
}

function rasterizeRoundRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number,
  ls: number,
  fillCss: string | undefined,
  lineCss: string | undefined,
  fillInvisible: boolean,
  borderOn: boolean,
): boolean {
  const r0 = roundRectRaster(x, y, w, h, r, ls, fillCss, lineCss, fillInvisible, borderOn)
  if (!r0) return false
  ctx.drawImage(r0.canvas, r0.x0, r0.y0)
  return true
}

function hardShapeRaster(
  bx: number,
  by: number,
  bw: number,
  bh: number,
  draw: (c: CanvasRenderingContext2D) => void,
  cover = 0.5,
  superSample = HARD_SHAPE_S,
): { canvas: HTMLCanvasElement; x0: number; y0: number } | null {
  const x0 = Math.floor(bx) - 1
  const y0 = Math.floor(by) - 1
  const w0 = Math.ceil(bw) + 3
  const h0 = Math.ceil(bh) + 3
  if (w0 <= 0 || h0 <= 0 || w0 * h0 > 600000) return null
  let S = superSample
  if (w0 * S * h0 * S > 4194304) S = HARD_SHAPE_S
  const big = document.createElement('canvas')
  big.width = w0 * S
  big.height = h0 * S
  const bc = big.getContext('2d')
  if (!bc) return null
  bc.setTransform(S, 0, 0, S, -x0 * S, -y0 * S)
  draw(bc)
  const src = bc.getImageData(0, 0, big.width, big.height).data
  const out = document.createElement('canvas')
  out.width = w0
  out.height = h0
  const oc = out.getContext('2d')
  if (!oc) return null
  const img = oc.createImageData(w0, h0)
  const dst = img.data
  // 官方是「1 采样/像素」的硬光栅化（参考图里没有任何半覆盖像素），所以这里不能只取
  // 中心那一个超采样点 —— 边缘上的点本身还被超采样栅格化抗锯齿过，会留下 1/S 像素的
  // 灰边。改成块内多数表决：块内过半覆盖才算覆盖（cover 是门槛，官方圆角矩形的角比
  // 真圆更「收」，实测要 0.75）。
  // 颜色取**中心那一格**超采样点，而不是块内 alpha 最大的那个：块内 alpha 都是 255 时
  // 「最大」会挑到先画的边框色，椭圆环的内沿就会整圈变粗一格（UserInfo 环 2px 粗）。
  const need = Math.max(1, Math.round(S * S * cover))
  const cc = (S - 1) / 2
  for (let yy = 0; yy < h0; yy++) {
    for (let xx = 0; xx < w0; xx++) {
      let amax = 0
      let count = 0
      let best = -1
      let bestD = Infinity
      for (let sy = 0; sy < S; sy++) {
        for (let sx = 0; sx < S; sx++) {
          const si = (((yy * S + sy) * big.width) + (xx * S + sx)) * 4
          const al = src[si + 3]
          if (al > amax) amax = al
        }
      }
      if (amax > 0) {
        for (let sy = 0; sy < S; sy++) {
          for (let sx = 0; sx < S; sx++) {
            const si = (((yy * S + sy) * big.width) + (xx * S + sx)) * 4
            if (src[si + 3] * 2 >= amax) {
              count++
              if (src[si + 3] >= amax) {
                const d = (sx - cc) * (sx - cc) + (sy - cc) * (sy - cc)
                if (d < bestD) {
                  bestD = d
                  best = si
                }
              }
            }
          }
        }
      }
      if (best < 0 || count < need) continue
      const di = (yy * w0 + xx) * 4
      dst[di] = src[best]
      dst[di + 1] = src[best + 1]
      dst[di + 2] = src[best + 2]
      dst[di + 3] = src[best + 3]
    }
  }
  oc.putImageData(img, 0, 0)
  return { canvas: out, x0, y0 }
}

function drawHardShape(
  ctx: CanvasRenderingContext2D,
  bx: number,
  by: number,
  bw: number,
  bh: number,
  draw: (c: CanvasRenderingContext2D) => void,
  cover = 0.5,
  superSample = HARD_SHAPE_S,
): boolean {
  const r = hardShapeRaster(bx, by, bw, bh, draw, cover, superSample)
  if (!r) return false
  ctx.drawImage(r.canvas, r.x0, r.y0)
  return true
}

function polygonRaster(
  x: number,
  y: number,
  points: number[],
  draw: (c: CanvasRenderingContext2D) => void,
): { canvas: HTMLCanvasElement; x0: number; y0: number } | null {
  if (points.length < 6) return null
  let minX = Infinity
  let minY = Infinity
  let maxX = -Infinity
  let maxY = -Infinity
  for (let i = 0; i + 1 < points.length; i += 2) {
    const px = x + (points[i] || 0)
    const py = y + (points[i + 1] || 0)
    minX = Math.min(minX, px)
    minY = Math.min(minY, py)
    maxX = Math.max(maxX, px)
    maxY = Math.max(maxY, py)
  }
  const x0 = Math.floor(minX) - 2
  const y0 = Math.floor(minY) - 2
  const w0 = Math.ceil(maxX - minX) + 5
  const h0 = Math.ceil(maxY - minY) + 5
  if (w0 <= 0 || h0 <= 0 || w0 * h0 > 600000) return null
  const out = document.createElement('canvas')
  out.width = w0
  out.height = h0
  const oc = out.getContext('2d')
  if (!oc) return null
  oc.translate(-x0, -y0)
  draw(oc)
  return { canvas: out, x0, y0 }
}

function drawPlaceholder(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  title?: string,
) {
  ctx.strokeStyle = '#4a4a52'
  ctx.setLineDash([4, 3])
  ctx.strokeRect(x + 0.5, y + 0.5, w || 20, h || 20)
  ctx.setLineDash([])
  if (title) {
    ctx.fillStyle = '#9a9aa2'
    ctx.font = '10px "Microsoft YaHei", sans-serif'
    ctx.fillText(title, x + 3, y + 12)
  }
}

// 滚动条显示策略有两个写法：旧编辑器写 scrollBar="visible|auto|hidden"，新编辑器
// 改写 scrollBarFlags（本工程既有只有 scrollBarFlags 的，也有两个都写的）。实测
// flags 的 bit2（值 4）置位时官方一律不画轨道：InspectorView 的 list（flags=4、
// 无 scrollBar）、MultiObjectSelectPanel（flags=4）、ComboBoxPopup / PopupMenu2 /
// PopupMenu_check（flags=4 且 scrollBar=visible）五例的官方参考图里 12px 轨道
// 区域都是纯底色，而按旧属性画会多出 8928 / 4512 / 672 / 1380 / 552 px 灰块。
// 因此 flags 存在时以它为准（bit2 → hidden），否则退回 scrollBar。
function effectiveScrollBar(a: Record<string, string | undefined> | undefined): string {
  const flags = a?.scrollBarFlags
  if (flags !== undefined && flags !== '' && Number.isFinite(Number(flags)) && (Number(flags) & 4) !== 0) {
    return 'hidden'
  }
  return String(a?.scrollBar ?? '')
}

/** 当前 canvas 变换下的矩形 → 场景（设备像素）AABB；滚动条命中用。 */
function canvasRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
): { x: number; y: number; w: number; h: number } {
  const m = ctx.getTransform()
  const xs = [x, x + w, x + w, x]
  const ys = [y, y, y + h, y + h]
  let x0 = Infinity
  let y0 = Infinity
  let x1 = -Infinity
  let y1 = -Infinity
  for (let i = 0; i < 4; i++) {
    const wx = m.a * xs[i] + m.c * ys[i] + m.e
    const wy = m.b * xs[i] + m.d * ys[i] + m.f
    x0 = Math.min(x0, wx)
    y0 = Math.min(y0, wy)
    x1 = Math.max(x1, wx)
    y1 = Math.max(y1, wy)
  }
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
}

// List 的设计态外框（官方编辑器绘制、运行时没有）：顶部居中占位字「List」，
// 以及右侧 12px 滚动条轨道（空列表也画轨道）；内容超出时再画 10px 圆角 grip。
// 逐文档设计态抓图只关心像素，滚动位置为 0（grip 贴顶）。
function drawListChrome(
  ctx: CanvasRenderingContext2D,
  a: Record<string, string | undefined>,
  w: number,
  h: number,
  mt: number,
  mb: number,
  itemCount: number,
  itemH: number,
  gap: number,
  itemW = 0,
  originX = 0,
  originY = 0,
  scrollKey = '',
  contentW = 0,
  contentH = 0,
  maxScrollY = 0,
  offY = 0,
): void {
  // 设计态「List」占位字是引导符，不是组件内容；官方预览/TestView 不画它。
  if (designMode && !runtimeMode) {
    // 官方占位字是一张固定的 19x9 硬边位图：水平居中于列表宽度、顶边下移 5px。
    // 逐个列表核对（InspectorView / GearPropsPanel / RelationPropsPanel /
    // MultiObjectSelectPanel / ComboBoxPopup / PopupMenu2 / PopupMenu_check /
    // PopupMenu / SaveConfirmDialog）：ink 左上角恒等于
    // (listX + round((listW - 19) / 2), listY + 5)。
    ctx.drawImage(chromeListBitmap(), Math.floor((w - 19) / 2 + 0.5), 5)
  }
  if (a.overflow !== 'scroll' || effectiveScrollBar(a) === 'hidden') return
  const trackX = w - 12
  // scroll="both"（TimelineView 帧列表）时底部 12px 被横向条占用，
  // 纵向轨道与 grip 只到 h-12（官方 grip 高度也按这段算）。
  const barH = a.scroll === 'both' ? Math.max(1, h - 12) : h
  ctx.fillStyle = '#3f3f3f'
  ctx.fillRect(trackX, 0, 12, barH)
  // 横向列表（layout=row，TimelineView 的刻度尺）只在内容超宽时出水平 grip，
  // 设计视图里不画纵向轨道（该列表 scrollBar=hidden 时也不会走到这里）。
  const contentHFinal =
    contentH ||
    (itemW > 0
      ? mt + mb + Math.ceil(itemCount / Math.max(1, Math.floor(h / Math.max(1, itemH)))) * (itemH + gap)
      : mt + mb + itemCount * (itemH + gap))
  if (contentHFinal > barH) {
    const gh = Math.max(20, Math.round((barH * barH) / contentHFinal))
    const gy = maxScrollY > 0 ? Math.round((barH - gh) * Math.max(0, Math.min(1, offY / maxScrollY))) : 0
    ctx.fillStyle = '#505050'
    ctx.beginPath()
    ;(ctx as any).roundRect(trackX + 1, 1 + gy, 10, Math.max(2, gh - 2), 5)
    ctx.fill()
    if (scrollKey) {
      const track = canvasRect(ctx, trackX, 0, 12, barH)
      const grip = canvasRect(ctx, trackX + 1, 1 + gy, 10, Math.max(2, gh - 2))
      scrollBars.push({
        key: scrollKey,
        axis: 'v',
        x: track.x,
        y: track.y,
        w: track.w,
        h: track.h,
        gripX: grip.x,
        gripY: grip.y,
        gripW: grip.w,
        gripH: grip.h,
        max: maxScrollY,
      })
    }
  }
  void contentW
}

// 组件根 overflow=scroll（PublishPackageSettings 这类整页滚动面板）：设计视图会画
// 右侧滚动条；内容高度取子元素下边界，grip 高度按 h*h/contentH 缩放。
function drawScrollPaneChrome(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  contentH: number,
  scroll: string,
  scrollBar: string,
): void {
  // 官方设计视图会画出滚动条轨道（scrollBar 默认 visible，与内容是否超出无关：
  // DocumentView 的 DocContainer 400x400 空内容，实例 672x619，官方仍画出右侧
  // 12px 纵向轨道与底部 12px 横向轨道，颜色 #3f3f3f）；scrollBar="hidden" 或
  // scroll="horizontal"（TimelinePanelInner）时官方没有纵向条，画了会多出灰块。
  if (scrollBar === 'hidden') return
  if (h <= 0 || w <= 0) return
  const overflowV = contentH > h
  if (scrollBar === 'auto' && !overflowV) return
  const both = scroll === 'both'
  // scroll="both" 时纵向轨道让出底部 12px、横向轨道让出右侧 12px（官方 dump：
  // 纵向 12x607、横向 660x12，内容区 672x619）。
  const vTrackH = both ? Math.max(0, h - 12) : h
  const vTrackX = Math.max(0, w - 12)
  if (scroll !== 'horizontal') {
    ctx.fillStyle = '#3f3f3f'
    ctx.fillRect(vTrackX, 0, 12, vTrackH)
    if (overflowV) {
      const gh = Math.max(20, Math.round((vTrackH * vTrackH) / contentH))
      ctx.fillStyle = '#505050'
      ctx.beginPath()
      ;(ctx as any).roundRect(vTrackX + 1, 1, 10, Math.max(2, gh - 2), 5)
      ctx.fill()
    }
  }
  if (both) {
    ctx.fillStyle = '#3f3f3f'
    ctx.fillRect(0, Math.max(0, h - 12), Math.max(0, w - 12), 12)
  }
}

// Pixi 后端录制 chrome：与上面两个 Canvas2D 函数逐项对应（坐标/颜色/圆角一致），
// 否则 Pixi 模式会少画占位字与滚动条。
function recordScrollPaneChrome(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  contentH: number,
  scroll: string,
  scrollBar: string,
): void {
  if (!pixiMode) return
  if (scrollBar === 'hidden') return
  if (h <= 0 || w <= 0) return
  const overflowV = contentH > h
  if (scrollBar === 'auto' && !overflowV) return
  const both = scroll === 'both'
  const vTrackH = both ? Math.max(0, h - 12) : h
  const vTrackX = Math.max(0, w - 12)
  const matrix = pixiMatrixOf(ctx)
  const alpha = ctx.globalAlpha
  const base = {
    kind: 'graph' as const,
    matrix,
    alpha,
    shape: 'rect' as const,
    stroke: null,
    lineSize: 0,
  }
  if (scroll !== 'horizontal') {
    recordPixi({
      kind: 'solid',
      matrix,
      alpha,
      x: vTrackX,
      y: 0,
      w: 12,
      h: vTrackH,
      color: '#3f3f3f',
    })
    if (overflowV) {
      const gh = Math.max(20, Math.round((vTrackH * vTrackH) / contentH))
      recordPixi({
        ...base,
        x: vTrackX + 1,
        y: 1,
        w: 10,
        h: Math.max(2, gh - 2),
        radius: 5,
        fill: '#505050',
      })
    }
  }
  if (both) {
    recordPixi({
      kind: 'solid',
      matrix,
      alpha,
      x: 0,
      y: Math.max(0, h - 12),
      w: Math.max(0, w - 12),
      h: 12,
      color: '#3f3f3f',
    })
  }
}

function recordListChrome(
  ctx: CanvasRenderingContext2D,
  a: Record<string, string | undefined>,
  w: number,
  h: number,
  mt: number,
  mb: number,
  itemCount: number,
  itemH: number,
  gap: number,
  itemW = 0,
  contentH = 0,
  maxScrollY = 0,
  offY = 0,
): void {
  if (!pixiMode) return
  const matrix = pixiMatrixOf(ctx)
  const alpha = ctx.globalAlpha
  if (designMode && !runtimeMode) {
    const bmp = chromeListBitmap()
    recordPixi({
      kind: 'image',
      matrix,
      x: Math.floor((w - 19) / 2 + 0.5),
      y: 5,
      w: bmp.width,
      h: bmp.height,
      alpha,
      url: '',
      source: bmp,
    })
  }
  if (a.overflow !== 'scroll' || effectiveScrollBar(a) === 'hidden') return
  const trackX = w - 12
  const barH = a.scroll === 'both' ? Math.max(1, h - 12) : h
  const base = {
    kind: 'graph' as const,
    matrix,
    alpha,
    shape: 'rect' as const,
    stroke: null,
    lineSize: 0,
  }
  recordPixi({
    kind: 'solid',
    matrix,
    alpha,
    x: trackX,
    y: 0,
    w: 12,
    h: barH,
    color: '#3f3f3f',
  })
  const contentHFinal =
    contentH ||
    (itemW > 0
      ? mt +
        mb +
        Math.ceil(itemCount / Math.max(1, Math.floor(h / Math.max(1, itemH)))) * (itemH + gap)
      : mt + mb + itemCount * (itemH + gap))
  if (contentHFinal > barH) {
    const gh = Math.max(20, Math.round((barH * barH) / contentHFinal))
    const gy = maxScrollY > 0 ? Math.round((barH - gh) * Math.max(0, Math.min(1, offY / maxScrollY))) : 0
    recordPixi({
      ...base,
      x: trackX + 1,
      y: 1 + gy,
      w: 10,
      h: Math.max(2, gh - 2),
      radius: 5,
      fill: '#505050',
    })
  }
}

async function drawElement(
  ctx: CanvasRenderingContext2D,
  e: Elem,
  seq: number,
  pkg: string,
  stack: string[],
  ext: Elem | null = null,
  path = '',
) {
  e = applyExtension(e, ext)
  const a = e.attrs
  const textOv = textOverrides.get(String(e.id ?? e.name ?? ''))
  if (textOv !== undefined && (e.kind === 'text' || e.kind === 'richtext')) a.text = textOv
  if (seq !== renderSeq) return
  if (a.visible === 'false') return
  // 设计态（flat 抓图）控制器在首页，后端的 gear_hidden 按 XML selected 算，会误藏元素；
  // 可见性统一由 computeGearHidden 按生效页计算。
  if (e.gear_hidden && !designMode) return
  // relation / gear* / group 是结构元数据，不是显示对象；不能落到 default 分支画占位框
  if (e.kind === 'relation' || e.kind === 'group' || e.kind.startsWith('gear')) return
  if (traceOn()) {
    ;(window as any).__trace ??= []
    ;(window as any).__trace.push({
      kind: e.kind,
      name: e.name,
      id: e.id,
      xy: a.xy,
      size: a.size,
      src: a.src,
      text: a.text,
      font: a.fontSize,
      color: a.color,
      align: a.align,
      vAlign: a.vAlign,
    })
  }
  const [x, y] = size(a.xy)
  const [w, h] = size(a.size)
  const alpha = num(a.alpha, 1)
  // 设计视图里 `grayed="true"` 的对象按 50% 不透明度画（官方 GObject.grayed 的可见效果）。
  // 组件实例的 grayed 由 prepareChild 映射到子组件同名控制器页，这里只管图形/图片类对象。
  const grayedAlpha = e.kind !== 'component' && a.grayed === 'true' ? 0.5 : 1
  const rotation = num(a.rotation, 0)

  ctx.save()
  ctx.globalAlpha = Math.max(0, Math.min(1, alpha * grayedAlpha))
  // 官方旋转/缩放围绕 pivot（默认 0.5,0.5）；anchor=true 时 xy 已经是 pivot 位置。
  const pivotRaw = String(a.pivot ?? '').trim()
  const pivotParts = /^-?\d+(?:\.\d+)?,-?\d+(?:\.\d+)?$/.test(pivotRaw)
    ? size(pivotRaw)
    : [0.5, 0.5]
  const originX = a.anchor === 'true' ? x : x + w * pivotParts[0]
  const originY = a.anchor === 'true' ? y : y + h * pivotParts[1]
  if (rotation) {
    ctx.translate(originX, originY)
    ctx.rotate((rotation * Math.PI) / 180)
    ctx.translate(-originX, -originY)
  }
  const scaleRaw = String(a.scale ?? '').trim()
  const scaleParts = /^-?\d+(?:\.\d+)?,-?\d+(?:\.\d+)?$/.test(scaleRaw)
    ? size(scaleRaw)
    : [1, 1]
  if (scaleParts[0] !== 1 || scaleParts[1] !== 1) {
    ctx.translate(originX, originY)
    ctx.scale(scaleParts[0], scaleParts[1])
    ctx.translate(-originX, -originY)
  }
  const pixiMatrix = pixiMode ? pixiMatrixOf(ctx) : null
  if (e.id || e.name) {
    // 元素矩形的四个角经当前变换（DPR×zoom、父组件 translate、旋转）映射到画布像素。
    const m = ctx.getTransform()
    const xs = [x, x + w, x + w, x]
    const ys = [y, y, y + h, y + h]
    let x0 = Infinity
    let y0 = Infinity
    let x1 = -Infinity
    let y1 = -Infinity
    for (let i = 0; i < 4; i++) {
      const wx = m.a * xs[i] + m.c * ys[i] + m.e
      const wy = m.b * xs[i] + m.d * ys[i] + m.f
      x0 = Math.min(x0, wx)
      y0 = Math.min(y0, wy)
      x1 = Math.max(x1, wx)
      y1 = Math.max(y1, wy)
    }
    let polygon: ScenePolygon | undefined
    if (e.kind === 'graph') {
      const pg = graphPolygon(a, w, h)
      if (pg) {
        const matrix: Mat2D = [m.a, m.b, m.c, m.d, m.e, m.f]
        const vertices: { x: number; y: number }[] = []
        for (let i = 0; i + 1 < pg.points.length; i += 2) {
          vertices.push(transformPoint(matrix, pg.points[i], pg.points[i + 1]))
        }
        polygon = {
          type: pg.type,
          points: pg.points,
          distances: pg.distances,
          sides: pg.sides,
          startAngle: pg.startAngle,
          width: pg.width,
          height: pg.height,
          centerX: pg.centerX,
          centerY: pg.centerY,
          radius: pg.radius,
          vertices,
          matrix,
        }
      }
    }
    scene.push({
      id: e.id || '',
      name: e.name || '',
      kind: e.kind,
      component: stack[stack.length - 1] ?? '',
      depth: stack.length,
      x: x0,
      y: y0,
      w: x1 - x0,
      h: y1 - y0,
      // 分页语义 oracle 用：gearColor 之后的最终颜色 / grayed / 局部 alpha
      color: (e.attrs.color ?? '').trim() || null,
      grayed: e.attrs.grayed === 'true',
      alpha: alpha * grayedAlpha,
      // 组件实例的资源名（如 Input/TextInput.xml）与 tooltips；文本的 input 标记。
      source: String(a.fileName ?? ''),
      text: e.kind === 'text' || e.kind === 'richtext' ? String(a.text ?? '') : undefined,
      tooltip: String(a.tooltips ?? ''),
      input: e.kind === 'text' && a.input === 'true',
      comboItems: (e as any).__comboItems,
      comboSelected: (e as any).__comboSelected,
      polygon,
    })
  }

  if (
    pixiMode &&
    !['image', 'text', 'richtext', 'graph', 'component', 'loader', 'list'].includes(e.kind)
  ) {
    unsupportedPixi(`类型 ${e.kind}`)
  }

  switch (e.kind) {
    case 'image': {
      const src = idOf(e)
      let img: HTMLImageElement | null = null
      if (src) {
        if (src.startsWith('ui://')) await ensurePkgMap()
        const ui = parseUiUrl(src)
        const imgPkg = ui ? ui.pkg : a.pkg ? await resolvePkg(a.pkg) : pkg
        const imgId = ui ? ui.id : src
        img = await loadImage(assetUrl(imgPkg, imgId))
      }
      if (seq !== renderSeq) {
        ctx.restore()
        return
      }
      if (img) {
        const nine = (e as any).nine as
          | { scale?: string | null; grid?: number[] | null; resW?: number; resH?: number }
          | undefined
        const grid = nine?.grid
        // SVG 没有像素尺寸，package.xml 的 width/height 才是显示尺寸（如 12x12 箭头）
        const dw = w || nine?.resW || img.naturalWidth
        const dh = h || nine?.resH || img.naturalHeight
        // FGUI 的 flip 语义：hz=水平镜像，vt=垂直镜像（HueSlider_grip 的右箭头用 hz）
        const flipRaw = a.flip ?? ''
        const flipX = flipRaw.includes('hz') || flipRaw === 'h'
        const flipY = flipRaw.includes('vt') || flipRaw === 'v'
        // 普通 SVG（非九宫格/非平铺）在下面 ensureSvgHi 之后按 Canvas2D 实际使用的
        // 超采样画布录制，避免 Pixi 直接上传原始 SVG 产生不同的矢量栅格 AA。
        const nineSlice =
          (nine?.scale === '9grid' && !!nine?.grid) || (a.scale === '9grid' && !!a.scale9grid)
        const isSvg = !!a.fileName?.toLowerCase().endsWith('.svg')
        const svgPlain = isSvg && !nineSlice && nine?.scale !== 'tile'
        const rasterPlain = !isSvg && !nineSlice && nine?.scale !== 'tile'
        const svgNine =
          (nine?.scale === '9grid' || a.scale === '9grid') && isSvg
        const svgNineRaster =
          svgNine &&
          !!nine?.resW &&
          !!nine?.resH &&
          img.naturalWidth / nine.resW > 1.5 &&
          img.naturalHeight / nine.resH > 1.5
        if (pixiMatrix) {
          if (!img) unsupportedPixi('图片缺失')
          else if (svgNine && !svgNineRaster) unsupportedPixi('SVG 九宫格')
          else if (svgPlain || rasterPlain || svgNineRaster) {
            /* 延迟到栅格化/缩放之后再录 */
          } else {
            const gridArr =
              nine?.scale === '9grid' && grid && grid.length === 4
                ? [grid[0], grid[1], grid[2], grid[3]]
                : a.scale === '9grid' && a.scale9grid
                  ? size4(a.scale9grid)
                  : null
            if (a.scale === '9grid' && !gridArr) unsupportedPixi('九宫格缺少切片')
            else {
              const tintRaw = String(a.color ?? '').trim()
              const tint = /^#[0-9a-fA-F]{6}$/.test(tintRaw) ? tintRaw : null
              recordPixi({
                kind: 'image',
                matrix: pixiMatrix,
                x,
                y,
                w: dw,
                h: dh,
                alpha: ctx.globalAlpha,
                url: img.currentSrc || img.src,
                nine: gridArr
                  ? { grid: gridArr as [number, number, number, number], tile: false }
                  : nine?.scale === 'tile'
                    ? { grid: [0, 0, 0, 0], tile: true }
                    : undefined,
                flipX,
                flipY,
                tint,
              })
            }
          }
        }
        if (flipX || flipY) {
          ctx.save()
          ctx.translate(x + dw / 2, y + dh / 2)
          ctx.scale(flipX ? -1 : 1, flipY ? -1 : 1)
          ctx.translate(-(x + dw / 2), -(y + dh / 2))
        }
        // 九宫格/平铺走原图切片。但 SVG 的 9 宫格坐标是**资源坐标**（add.svg 在
        // package.xml 里声明 16x16，Chrome 却把位图栅格成 128x128），按位图切会切出
        // 116px 的边角把图形挤出画布；所以先按资源声明尺寸把矢量重新栅格化，再照常切片。
        let sliceSource: CanvasImageSource = img
        if (
          nineSlice &&
          isSvg &&
          nine?.resW &&
          nine?.resH &&
          img.naturalWidth / nine.resW > 1.5 &&
          img.naturalHeight / nine.resH > 1.5
        ) {
          const url = img.currentSrc || img.src
          // 按资源声明尺寸让浏览器**原生**栅格化一次（不加超采样再盒式降采样），
          // 覆盖率才和官方那条解析光栅化路径同档：add.svg 的加号端点像素参考图是
          // 0.42 覆盖，24 倍超采样降采样会给 0.47。
          await ensureSvgHi(img, url, nine.resW, nine.resH)
          if (seq !== renderSeq) {
            ctx.restore()
            return
          }
          const hi = svgHiCache.get(
            `${url}|${Math.round(nine.resW)}x${Math.round(nine.resH)}`,
          )
          const base = rasterSvg(hi ?? img, `${url}|16`, nine.resW, nine.resH)
          if (base) sliceSource = base
          if (pixiMatrix) {
            const gridArr =
              nine?.scale === '9grid' && grid && grid.length === 4
                ? ([grid[0], grid[1], grid[2], grid[3]] as [number, number, number, number])
                : (size4(a.scale9grid) as [number, number, number, number])
            if (base) {
              recordPixi({
                kind: 'image',
                matrix: pixiMatrix,
                x,
                y,
                w: dw,
                h: dh,
                alpha: ctx.globalAlpha,
                url: '',
                source: base,
                nine: { grid: gridArr, tile: false },
                flipX,
                flipY,
              })
            } else {
              unsupportedPixi('SVG 九宫格栅格化失败')
            }
          }
        } else if (!nineSlice && isSvg) {
          await ensureSvgHi(img, img.currentSrc || img.src, dw, dh)
          if (seq !== renderSeq) {
            ctx.restore()
            return
          }
          if (pixiMatrix) {
            const src = img.currentSrc || img.src
            const hi = svgHiCache.get(`${src}|${Math.round(dw)}x${Math.round(dh)}`)
            const raster = rasterSvg(hi ?? img, `${src}|${hi ? 'hi' : 'lo'}`, dw, dh, svgSs(dw, dh))
            const tintRaw = String(a.color ?? '').trim()
            const tintedSvg =
              /^#[0-9a-fA-F]{6}$/.test(tintRaw) && tintRaw.toLowerCase() !== '#ffffff'
                ? tintedRaster(img, src, dw, dh, tintRaw)
                : null
            const source = tintedSvg ?? raster
            if (source) {
              recordPixi({
                kind: 'image',
                matrix: pixiMatrix,
                x,
                y,
                w: dw,
                h: dh,
                alpha: ctx.globalAlpha,
                url: '',
                source,
                smooth: true,
                flipX,
                flipY,
              })
            } else {
              recordPixi({
                kind: 'image',
                matrix: pixiMatrix,
                x,
                y,
                w: dw,
                h: dh,
                alpha: ctx.globalAlpha,
                url: src,
                flipX,
                flipY,
                tint: /^#[0-9a-fA-F]{6}$/.test(tintRaw) ? tintRaw : null,
              })
            }
          }
        }
        if (nine?.scale === '9grid' && grid && grid.length === 4) {
          ctx.save()
          ctx.translate(x, y)
          drawNineSlice(ctx, sliceSource, grid.join(','), dw, dh)
          ctx.restore()
        } else if (a.scale === '9grid' && a.scale9grid) {
          ctx.save()
          ctx.translate(x, y)
          drawNineSlice(ctx, sliceSource, a.scale9grid, dw, dh)
          ctx.restore()
        } else if (nine?.scale === 'tile') {
          // package.xml 里 scale="tile" 的图（如透明度棋盘 a17.png 7x6）按原尺寸平铺，
          // 编辑器不拉伸；ColorPickerPopup 的色块底就是棋盘平铺出来的。
          const pat = ctx.createPattern(img, 'repeat')
          if (pat) {
            ctx.save()
            ctx.translate(x, y)
            ctx.fillStyle = pat
            ctx.fillRect(0, 0, dw, dh)
            ctx.restore()
          } else {
            drawImageMaybeSvg(ctx, img, x, y, dw, dh, !!a.fileName?.toLowerCase().endsWith('.svg'))
          }
        } else {
          // gearColor 给 image 指定的颜色（ComboBox 箭头的 grayed 页是 #a7a7a7）按乘法调色；
          // 官方 Skia 也是「位图 × 颜色」，这里用离屏 canvas 的 multiply + destination-in 复刻。
          const tintHex = String(a.color ?? '').trim()
          const tinted =
            /^#[0-9a-fA-F]{6}$/.test(tintHex) && tintHex.toLowerCase() !== '#ffffff'
              ? tintedRaster(img, img.currentSrc || img.src, dw, dh, tintHex)
              : null
          if (pixiMatrix && rasterPlain) {
            const src = img.currentSrc || img.src
            const scaled =
              !tinted && (dw !== img.naturalWidth || dh !== img.naturalHeight)
                ? scaledImageRaster(img, src, dw, dh)
                : null
            const source = tinted ?? scaled
            recordPixi({
              kind: 'image',
              matrix: pixiMatrix,
              x,
              y,
              w: dw,
              h: dh,
              alpha: ctx.globalAlpha,
              url: source ? '' : src,
              source: source ?? undefined,
              smooth: !!source,
              flipX,
              flipY,
              tint: !source && /^#[0-9a-fA-F]{6}$/.test(tintHex) ? tintHex : null,
              nine: nine?.scale === 'tile' ? { grid: [0, 0, 0, 0], tile: true } : undefined,
            })
          }
          if (tinted) ctx.drawImage(tinted, x, y, dw, dh)
          else drawImageMaybeSvg(ctx, img, x, y, dw, dh, !!a.fileName?.toLowerCase().endsWith('.svg'))
        }
        if (flipX || flipY) ctx.restore()
      } else {
        if (seq === renderSeq) missing.value++
        if (!flatMode) {
          ctx.strokeStyle = '#5a5a62'
          ctx.setLineDash([3, 3])
          ctx.strokeRect(x + 0.5, y + 0.5, w || 16, h || 16)
          ctx.setLineDash([])
        }
      }
      break
    }
    case 'text':
    case 'richtext': {
      const fontSize = num(a.fontSize, 12)
      const bold = a.bold === 'true'
      const letterSpacing = num(a.letterSpacing, 0)
      // 文本模板（`vars="true"`）：`{名字=默认值}` 用变量值替换，未定义时用默认值。
      // ReferenceView 的「4个结果 在1个文件」在设计态就是靠这个（{count=4} / {file_count=1}）。
      const textRaw =
        a.vars === 'true'
          ? (a.text ?? '').replace(/\{([^{}=]+)(?:=([^{}]*))?\}/g, (_, _n: string, d?: string) => d ?? '')
          : (a.text ?? '')
      ctx.fillStyle = color(a.color, '#000000')
      ctx.font = `${bold ? 'bold ' : ''}${fontSize}px "Microsoft YaHei", "Segoe UI", sans-serif`
      ctx.textBaseline = 'top'

      // FGUI 文本框内边距 2px（TextField.GUTTER_X / GUTTER_Y）
      const gutter = 2
      // DynamicFont 行高 = round(1.25 * fontSize)；多行文本按 \n 分行。
      // 官方行距还受 leading 影响：lead=6 时实测行距 20（CreateScrollBarDialog
      // n17 的 line[1].y - line[0].y），即 lineH + leading - 1。
      const lineH = roundHalfEven(fontSize * 1.25)
      // FGUI TextField 的 leading 默认是 3（不是 0）：12px 无 leading 的折行文本行距
      // 实测 17（= 15 + 3 - 1，PublishPackageSettings n183），leading="6" 实测 20。
      const leading = num(a.leading, 3)
      const lineStep = lineH + (leading > 0 ? leading - 1 : 0)
      let lines = textRaw.split(/\r?\n/)
      // UBB 文本（ubb="true"）：`[color=#xxxxxx]…[/color]` 在设计态按行上色。
      // RegisterNoticeDialog 的两段公告就是整行单色，标签必须剥掉否则会当正文画出来。
      let lineColors: (string | null)[] = lines.map(() => null)
      if (a.ubb === 'true') {
        lines = lines.map((ln, li) => {
          const m = /^\[color=(#[0-9a-fA-F]{6,8})\]([\s\S]*?)\[\/color\]$/.exec(ln)
          if (m) {
            lineColors[li] = m[1]
            return m[2]
          }
          return ln.replace(/\[\/?[a-zA-Z]+(=[^\]]*)?\]/g, '')
        })
      }
      const textH0 = lineH + lineStep * (lines.length - 1) + gutter * 2
      // 省略 autoSize 属性的旧工程文本框，官方编辑器按文本自动尺寸处理；复刻后
      // title 的居中 pen 才会与官方一致（TextButton: XML 30x18 -> 28x19, pen 5->4）。
      let tw = w
      let th = h
      if (a.autoSize === undefined && textRaw) {
        let adv = 0
        for (const line of lines) {
          const lineAdv =
            atlasTextWidth(line, fontSize, bold, letterSpacing) ??
            Math.round(ctx.measureText(line).width) +
              letterSpacing * Math.max(0, Array.from(line).length - 1)
          adv = Math.max(adv, lineAdv)
        }
        if (adv > 0) {
          tw = adv + gutter * 2
          th = textH0
        }
      }
      // 固定宽度的文本框会按宽度自动折行（FGUI TextField 默认 wordWrap；官方
      // PublishPackageSettings 的排除说明 476x36 autoSize=none 就折成两行）。
      // autoSize 非 none 时文本框随文本增长，不折行。
      const fixedWidth = (a.autoSize === 'none' || a.autoSize === undefined) && a.singleLine !== 'true'
      if (fixedWidth && textRaw) {
        const avail = Math.max(1, tw - gutter * 2)
        const wrapped: string[] = []
        const wrappedColors: (string | null)[] = []
        for (let li = 0; li < lines.length; li++) {
          const frags = wrapLine(ctx, lines[li], fontSize, bold, avail, letterSpacing)
          for (const frag of frags) {
            wrapped.push(frag)
            wrappedColors.push(lineColors[li] ?? null)
          }
        }
        if (wrapped.length > lines.length) {
          lines = wrapped
          lineColors = wrappedColors
          th = Math.max(th, lineH + lineStep * (lines.length - 1) + gutter * 2)
        }
      }
      const textH = lineH + lineStep * (lines.length - 1) + gutter * 2

      ctx.beginPath()
      ctx.rect(x, y, Math.max(1, tw), Math.max(1, th))
      ctx.clip()
      if (pixiMode) {
        recordPixi({
          kind: 'clip',
          matrix: pixiMatrixOf(ctx),
          x,
          y,
          w: Math.max(1, tw),
          h: Math.max(1, th),
        })
      }

      const tx =
        a.align === 'center' ? x + tw / 2 : a.align === 'right' ? x + tw - gutter : x + gutter
      ctx.textAlign = a.align === 'center' ? 'center' : a.align === 'right' ? 'right' : 'left'
      ;(ctx as any).letterSpacing = `${letterSpacing}px`

      let vOff = 0
      if (a.vAlign === 'middle') vOff = Math.max(0, Math.trunc((th - textH) / 2))
      else if (a.vAlign === 'bottom') vOff = Math.max(0, th - textH)

      // 行框顶到字形 ink 顶的距离：2px gutter + (baseline - capHeight)
      const inkOffset = Math.round(0.2727 * fontSize + 1.27)
      for (let i = 0; i < lines.length; i++) {
        const line = lines[i]
        const lineY = y + vOff + i * lineStep
        const lineA = lineColors[i] ? { ...a, color: lineColors[i] as string } : a
        // 官方 glyph atlas 原型：有对应字模时直接贴图，否则回退 Canvas 文字
        if (!drawAtlasText(ctx, line, fontSize, bold, lineA, x, lineY, tw, 0, e.kind === 'richtext' ? roundHalfEven(fontSize * 1.25) : undefined)) {
          ctx.fillStyle = color(lineA.color, '#000000')
          ctx.fillText(line, tx, lineY + inkOffset)
          if (pixiMode) {
            recordPixi({
              kind: 'text',
              matrix: pixiMatrixOf(ctx),
              x: tx,
              y: lineY + inkOffset,
              w: 0,
              h: lineH,
              alpha: ctx.globalAlpha,
              text: line,
              fontSize,
              lineHeight: lineStep,
              letterSpacing,
              color: lineA.color ?? '#000000',
              bold,
              align: a.align ?? 'left',
              vAlign: 'top',
            })
          }
        }
      }
      ;(ctx as any).letterSpacing = '0px'
      if (pixiMode) recordPixi({ kind: 'unclip' })
      break
    }
    case 'graph': {
      // 形状类型（type="rect"/"ellipse"/"polygon"）在官方设计视图里有默认样式：
      // 未写 fillColor 时填白色、未写 lineColor 时画 1px 黑边（ProbeGraph 实测：
      // `<graph type="rect"/>` = 白底黑边，`<graph/>` 无 type = 什么都不画）。
      // alpha="0" 的 graph 整块不可见（TitleBar 的按钮热区）。
      if (a.alpha !== undefined && Number(a.alpha) === 0) break
      const shapeType = a.type !== undefined && a.type !== ''
      const shapeFill = a.fillColor ?? (shapeType ? '#ffffff' : undefined)
      // #AARRGGBB 里 alpha=00 的填充等于不填充，但仍要画边框（ProbeGraph 的 g4）。
      const fillInvisible =
        typeof shapeFill === 'string' && /^#[0-9a-fA-F]{2}0{6}$/.test(shapeFill)
      const shapeLine = a.lineColor ?? (shapeType || a.fillColor !== undefined ? '#000000' : undefined)
      if (pixiMatrix) {
        if (a.type === 'polygon' && a.points) {
          /* 延迟到 AA 光栅之后录制 */
        } else if (
          num(a.corner, 0) > 0 &&
          a.type !== 'ellipse' &&
          a.type !== 'eclipse'
        ) {
          const corner = num(a.corner, 0)
          const rrLs = a.lineSize === undefined ? (shapeLine ? 1 : 0) : num(a.lineSize, 0)
          const rrBorder = !!shapeLine && rrLs > 0
          const rr = roundRectRaster(
            x,
            y,
            w,
            h,
            Math.min(corner, w / 2, h / 2),
            rrLs,
            shapeFill,
            shapeLine,
            fillInvisible,
            rrBorder,
          )
          if (rr) {
            recordPixi({
              kind: 'image',
              matrix: pixiMatrix,
              x: rr.x0,
              y: rr.y0,
              w: rr.canvas.width,
              h: rr.canvas.height,
              alpha: ctx.globalAlpha,
              url: '',
              source: rr.canvas,
            })
          } else {
            unsupportedPixi('圆角图形')
          }
        }
        else if (a.type === 'rect') {
          // 官方 rect 用 fillRect + 四条独立边条（硬边、无 AA）。Pixi 用 1x1 白贴图
          // 逐条 tint，等价于无 AA 的 fillRect；Graphics 的 GPU 边缘 AA 会多出 1px 灰边。
          const ls = a.lineSize === undefined ? (shapeLine ? 1 : 0) : num(a.lineSize, 0)
          const borderOn = !!shapeLine && ls > 0
          const base = { kind: 'solid' as const, matrix: pixiMatrix, alpha: ctx.globalAlpha }
          const fill = fillInvisible ? null : (shapeFill ?? null)
          if (fill) {
            const iw = borderOn ? w - 2 * ls : w
            const ih = borderOn ? h - 2 * ls : h
            if (iw > 0 && ih > 0) {
              recordPixi({
                ...base,
                x: borderOn ? x + ls : x,
                y: borderOn ? y + ls : y,
                w: iw,
                h: ih,
                color: fill,
              })
            }
          }
          if (borderOn) {
            const line = String(shapeLine)
            recordPixi({ ...base, x, y, w, h: ls, color: line })
            recordPixi({ ...base, x, y: y + h - ls, w, h: ls, color: line })
            const vh = Math.max(0, h - 2 * ls)
            if (vh > 0) {
              recordPixi({ ...base, x, y: y + ls, w: ls, h: vh, color: line })
              recordPixi({ ...base, x: x + w - ls, y: y + ls, w: ls, h: vh, color: line })
            }
          }
        } else if (a.type === 'ellipse' || a.type === 'eclipse') {
          /* 延迟到硬光栅之后录制 */
        } else if (a.type !== undefined && a.type !== '') {
          unsupportedPixi(`图形 ${a.type}`)
        } else if (a.fillColor !== undefined || a.lineColor !== undefined) {
          unsupportedPixi('无类型图形')
        }
      }
      const drawShape = (c: CanvasRenderingContext2D) => {
        if (a.type === 'regular' || a.type === 'regular_polygon') {
          // 官方 RegularPolygonMesh：圆心 (radius,radius)、半径 min(w,h)/2，
          // 外圈是线色，内圈（半径 - lineWidth）才是填充色。
          const g = graphPolygon(a, w, h)
          if (!g || g.radius <= 0 || g.sides < 3) return
          const ls = a.lineSize === undefined ? (shapeLine ? 1 : 0) : Math.max(0, num(a.lineSize, 0))
          const path = (pts: number[]) => {
            c.beginPath()
            for (let i = 0; i + 1 < pts.length; i += 2) {
              const px = x + pts[i]
              const py = y + pts[i + 1]
              if (i === 0) c.moveTo(px, py)
              else c.lineTo(px, py)
            }
            c.closePath()
          }
          if (shapeLine && ls > 0) {
            path(g.points)
            c.fillStyle = color(shapeLine)
            c.fill()
          }
          if (!fillInvisible && shapeFill) {
            const innerScale = Math.max(0, (g.radius - ls) / g.radius)
            const inner =
              shapeLine && ls > 0
                ? regularVertices(
                    w,
                    h,
                    g.sides,
                    g.startAngle,
                    g.distances.map((d) => d * innerScale),
                  )
                : g.points
            if (inner.length >= 6) {
              path(inner)
              c.fillStyle = color(shapeFill, 'transparent')
              c.fill()
            }
          }
          return
        }
        if (a.type === 'ellipse' || a.type === 'eclipse') {
          // 官方把椭圆边框画在形状**内沿**（UserInfo 参考图：r=12 的外椭圆里，环占
          // r∈(11,12]、内圈是填充色），不是 canvas 那样沿路径居中描边（那样会外扩
          // 半个线宽，顶行多出 4 个像素）。所以先用边框色填外椭圆，再用填充色盖住
          // 半径减去线宽的内椭圆。
          const rx = Math.max(0, w / 2 - ELLIPSE_INSET)
          const ry = Math.max(0, h / 2 - ELLIPSE_INSET)
          const cx = x + w / 2
          const cy = y + h / 2
          const ls = shapeLine ? num(a.lineSize, 1) : 0
          if (shapeLine && ls > 0) {
            c.beginPath()
            c.ellipse(cx, cy, rx, ry, 0, 0, Math.PI * 2)
            c.fillStyle = color(shapeLine)
            c.fill()
          }
          if (!fillInvisible && (rx > 0 || ry > 0)) {
            // 内圈半径：小椭圆（<=16px）官方 1px 环在 45° 的 4 个像素是填充色，
            // 内沿要收到 5.0（外 5.9/内 4.9 会把 4.95 那格判成描边）；24px 的
            // UserInfo 环仍是 10.9，不能统一加（+0.1 会让头像环下面 6px 变填充）。
            const eInset = Math.max(w, h) <= 16 ? 0.1 : 0
            const irx = Math.max(0, rx - (shapeLine && ls > 0 ? ls : 0) + eInset)
            const iry = Math.max(0, ry - (shapeLine && ls > 0 ? ls : 0) + eInset)
            if (irx > 0 && iry > 0) {
              c.beginPath()
              c.ellipse(cx, cy, irx, iry, 0, 0, Math.PI * 2)
              c.fillStyle = color(shapeFill, 'transparent')
              c.fill()
            }
          }
          return
        }
        if (a.type === 'polygon') {
          // 多边形（CurveGraph 的 refShape/pathShape）：points 是相对元素 xy 的
          // 坐标对，编辑器按封闭路径填充；没有点时不画（官方 PolygonMesh 点数 <3 直接返回）。
          const pts = evenPoints(a.points)
          if (pts.length < 6) return
          c.beginPath()
          for (let i = 0; i + 1 < pts.length; i += 2) {
            const px = x + (pts[i] || 0)
            const py = y + (pts[i + 1] || 0)
            if (i === 0) c.moveTo(px, py)
            else c.lineTo(px, py)
          }
          c.closePath()
          c.fillStyle = color(a.fillColor, 'transparent')
          if (a.fillColor) c.fill()
          const ls = a.lineSize === undefined ? (a.lineColor ? 1 : 0) : num(a.lineSize, 0)
          if (a.lineColor && ls > 0) {
            c.strokeStyle = color(a.lineColor)
            c.lineWidth = ls
            c.stroke()
          }
          return
        }
        // FGUI 的 Graph.corner 是圆角半径（滚动条 grip 的胶囊形状）；圆角矩形
        // 的填充/描边都要走路径，不能用 fillRect。
        const corner = num(a.corner, 0)
        const ls = a.lineSize === undefined ? (shapeLine ? 1 : 0) : num(a.lineSize, 0)
        const borderOn = !!shapeLine && ls > 0
        if (corner > 0) {
          const r = Math.min(corner, w / 2, h / 2)
          const iw = w - 2 * ls
          const ih = h - 2 * ls
          if (!fillInvisible) {
            c.beginPath()
            if (borderOn) {
              if (iw > 0 && ih > 0) {
                ;(c as any).roundRect(x + ls, y + ls, iw, ih, Math.max(0, r + 0.5 - ls))
                c.fillStyle = color(shapeFill, 'transparent')
                c.fill()
              }
            } else {
              ;(c as any).roundRect(x, y, w, h, r)
              c.fillStyle = color(shapeFill, 'transparent')
              c.fill()
            }
          }
          if (borderOn) {
            c.beginPath()
            ;(c as any).roundRect(x + 0.5, y + 0.5, Math.max(0, w - 1), Math.max(0, h - 1), Math.max(0.5, r))
            c.strokeStyle = color(shapeLine)
            c.lineWidth = ls
            c.stroke()
          }
          return
        }
        const iw = borderOn ? w - 2 * ls : w
        const ih = borderOn ? h - 2 * ls : h
        if (!fillInvisible && iw > 0 && ih > 0) {
          c.fillStyle = color(shapeFill, 'transparent')
          c.fillRect(borderOn ? x + ls : x, borderOn ? y + ls : y, iw, ih)
        }
        // FGUI 的 Graph.lineSize 默认 1：XML 只写 lineColor 时编辑器仍画 1px 边框
        // （ControllerEdit_ActionItem 的面板边框即如此）；写 type 的 shape 未写
        // fillColor/lineColor 时官方也补白底 + 黑色 1px 边框（ProbeGraph 实测）。
        // 边框是四条独立的边条（不是 strokeRect）：1px 宽的分隔线左右两条边落在
        // 同一列上、alpha 叠加成 0.856（EditingTransitionBar 的分隔线参考图里因此
        // 比单次描边亮一档），strokeRect 复现不出这个叠加。
        if (borderOn) {
          c.fillStyle = color(shapeLine)
          c.fillRect(x, y, w, ls)
          c.fillRect(x, y + h - ls, w, ls)
          // 左右两条边条**夹在上下边条之间**（官方边框环只合成一次）：边条若整高，
          // 四个角会被顶/底边条与左/右边条叠加两次——TimelineSelection2（8x18 矩形、
          // ls=3、线色 #ccd5a100）的参考图四角 alpha=0xcc=单次，而我们叠成
          // 1-(1-0.8)^2=0.96（显示域 205 vs 官方 176），18% 像素因此 FAIL。
          const vh = Math.max(0, h - 2 * ls)
          c.fillRect(x, y + ls, ls, vh)
          c.fillRect(x + w - ls, y + ls, ls, vh)
        }
      }
      // 官方对这些形状不做抗锯齿（见 drawHardShape 的注释），所以先按超采样点采样
      // 栅格化；面积超限时回退到带 AA 的直接绘制。多边形不在此列：CurveGraph 的
      // 参考图里 392 个半透明像素、64 档 alpha，说明它带正常抗锯齿。
      const hardNeeded =
        a.type === 'ellipse' || a.type === 'eclipse' || num(a.corner, 0) > 0
      const roundedRect = a.type !== 'ellipse' && a.type !== 'eclipse' && num(a.corner, 0) > 0
      const isEllipse = a.type === 'ellipse' || a.type === 'eclipse'
      const rrR = Math.min(num(a.corner, 0), w / 2, h / 2)
      const rrLs = a.lineSize === undefined ? (shapeLine ? 1 : 0) : num(a.lineSize, 0)
      if (
        roundedRect &&
        rasterizeRoundRect(ctx, x, y, w, h, rrR, rrLs, shapeFill, shapeLine, fillInvisible, !!shapeLine && rrLs > 0)
      ) {
        break
      }
      if (a.type === 'polygon' && a.points) {
        // Canvas2D 仍走原来的直接 AA 绘制（缩放/DPR 下不失真）；Pixi 只在 1:1 预览时
        // 复用同一份 1x 光栅画布，避免 GPU 与 Canvas2D 的 AA 差。
        if (pixiMatrix) {
          const pts = String(a.points).split(',').map((v) => Number(v) || 0)
          const pr = polygonRaster(x, y, pts, drawShape)
          if (pr) {
            recordPixi({
              kind: 'image',
              matrix: pixiMatrix,
              x: pr.x0,
              y: pr.y0,
              w: pr.canvas.width,
              h: pr.canvas.height,
              alpha: ctx.globalAlpha,
              url: '',
              source: pr.canvas,
            })
          } else {
            recordPixi({
              kind: 'graph',
              matrix: pixiMatrix,
              x,
              y,
              w,
              h,
              alpha: ctx.globalAlpha,
              shape: 'polygon',
              points: pts,
              fill: a.fillColor ?? null,
              stroke: a.lineColor ?? null,
              lineSize: a.lineSize === undefined ? (a.lineColor ? 1 : 0) : num(a.lineSize, 0),
            })
          }
        }
        drawShape(ctx)
        break
      }
      if (isEllipse) {
        const hr = hardShapeRaster(x, y, w, h, drawShape, 0.5, HARD_ELLIPSE_S)
        if (hr) {
          if (pixiMatrix) {
            recordPixi({
              kind: 'image',
              matrix: pixiMatrix,
              x: hr.x0,
              y: hr.y0,
              w: hr.canvas.width,
              h: hr.canvas.height,
              alpha: ctx.globalAlpha,
              url: '',
              source: hr.canvas,
            })
          }
          ctx.drawImage(hr.canvas, hr.x0, hr.y0)
        } else {
          if (pixiMatrix) {
            recordPixi({
              kind: 'graph',
              matrix: pixiMatrix,
              x,
              y,
              w,
              h,
              alpha: ctx.globalAlpha,
              shape: 'ellipse',
              fill: fillInvisible ? null : (shapeFill ?? null),
              stroke: shapeLine ?? null,
              lineSize: num(a.lineSize, shapeLine ? 1 : 0),
            })
          }
          drawShape(ctx)
        }
        break
      }
      if (
        !hardNeeded ||
        !drawHardShape(
          ctx,
          x,
          y,
          w,
          h,
          drawShape,
          roundedRect ? 0.75 : 0.5,
          isEllipse ? HARD_ELLIPSE_S : HARD_SHAPE_S,
        )
      ) {
        drawShape(ctx)
      }
      break
    }
    case 'component': {
      const childPkgName = a.pkg ? await resolvePkg(a.pkg) : pkg
      // 同包嵌套组件常只写 src（资源 id），没有 fileName 缓存；必须按
      // package.xml 的资源 id → name 解析，否则会去查 frame.xml 这类不存在的
      // 文件名（ColorPickerDialog 的 frame/ok/hueSlider 都属此类）。
      let name = (a.fileName ?? '').trim()
      if (!name) {
        const resMap = await ensureResMap(childPkgName)
        const resName = resMap.get(a.src ?? '')
        if (resName) name = resName
      }
      if (!name) name = a.name.endsWith('.xml') ? a.name : `${a.name}.xml`
      // fileName 是资源相对路径（Button/FlatIconButton.xml），API 按资源名
      // （FlatIconButton.xml）查组件。
      const resName = name.split('/').pop() ?? name
      const key = `${childPkgName}/${name}`
      if (stack.includes(key)) break
      let child = await loadComponent(childPkgName, resName)
      // fileName 可能是旧缓存：ControllerEdit_ActionPropsPanel 的 stopOnExit 写
      // fileName="Checkbox/AutoSizeCheckbox.xml"，但 package.xml 里 src=rm0l7v
      // 实际登记的是 Checkbox_as.xml；官方编辑器以 src id 为准，这里按 id 反查
      // 资源名再试一次（否则整个复选框被当成 unsupported 跳过，整行 734px 缺失）。
      if (!child && a.src) {
        const resMapSrc = await ensureResMap(childPkgName)
        const viaSrc = resMapSrc.get(a.src)
        if (viaSrc) child = await loadComponent(childPkgName, viaSrc.split('/').pop() ?? viaSrc)
      }
      if (seq !== renderSeq) {
        ctx.restore()
        return
      }
      if (!child) {
        if (flatMode) unsupportedCount++
        else drawPlaceholder(ctx, x, y, w, h, a.title ?? name)
        break
      }
      ctx.save()
      ctx.translate(x, y)
      // 编辑器设计态绘制组件根 bgColor（运行时由容器决定，文档根不画，故只对
      // 嵌套实例生效）；ControllerEdit_ActionItem 的面板底色即来自这里。
      const rootBg = child.root_attrs as any
      if (ROOT_BG_FILL && rootBg?.bgColorEnabled === 'true' && rootBg.bgColor) {
        ctx.fillStyle = color(rootBg.bgColor, 'transparent')
        ctx.fillRect(0, 0, w, h)
      }
      // 根 overflow=scroll：内容必须裁到组件边界，否则 ProjectSettings_quick
      // 这类 420 高的页面会把 colorScheme 的 134 高输入框画到对话框按钮上，
      // 挡住「应用/确定/取消」的命中（P4.25 页签切换后 apply 失效）。
      if (String(rootBg?.overflow ?? '') === 'scroll') {
        ctx.beginPath()
        ctx.rect(0, 0, w, h)
        ctx.clip()
      }
      const childPkg = child.package ?? childPkgName
      const overrides = parseControllerOverrides(a.controller)
      const pageOv = componentPageOverrides.get(String(a.id ?? a.name ?? ''))
      if (pageOv) for (const [k, v] of Object.entries(pageOv)) overrides.set(k, v)
      const childCtrls: any[] = child.controllers
        ? Array.isArray(child.controllers)
          ? child.controllers
          : [child.controllers]
        : []
      // 组件实例上的布尔属性映射到同名子控制器：`<component grayed="true">` 表示把
      // TextInput/NumericInput 的 grayed 控制器切到「是」页（官方设计视图即此，
      // BasicPropsInTransPanel 的输入框因此是灰色底）。true → 页 1，false → 页 0。
      for (const c of childCtrls) {
        const nm = String(c?.name ?? '')
        if (!nm || overrides.has(nm)) continue
        const v = a[nm]
        if (v === 'true') overrides.set(nm, '1')
        else if (v === 'false') overrides.set(nm, '0')
      }
      // <Button checked>：把实例选中态映射到子组件自己的按钮控制器。RadioButton
      // 的 XML 默认 selected=1（down=选中），未选中的实例必须显式回到 up 页。
      // TabButton_as 这类「已选中」态用的是 selectedOver 页（gearColor 在该页给
      // #ffffff），官方设计视图里选中的页签标题是白色，所以优先取 selectedOver。
      const extChecked = ext?.attrs?.__checked
      if (ext?.kind === 'Button' && extChecked !== undefined) {
        for (const c of childCtrls) {
          const ids = String(c?.pages ?? '').split(',')
          const di = ids.indexOf('down')
          if (di > 0 && di % 2 === 1) {
            const down = ids[di - 1]
            const upIdx = ids.indexOf('up')
            const soi = ids.indexOf('selectedOver')
            const sel = soi > 0 ? ids[soi - 1] : down
            overrides.set(c.name, extChecked === 'true' ? sel : upIdx > 0 ? ids[upIdx - 1] : down)
            break
          }
        }
      }
      // 过渡 Text/Icon 动作作用在组件实例上时，映射到子对象的 title/icon。
      let selfExt: Elem | null | undefined = ext
      const titleOv = componentTitleOverrides.get(String(a.id ?? a.name ?? ''))
      if (titleOv !== undefined) {
        selfExt = mergeExt(selfExt, {
          id: '',
          name: '',
          kind: 'Label',
          depth: 2,
          attrs: { title: titleOv },
        })
      }
      if (a.icon) {
        selfExt = mergeExt(selfExt, {
          id: '',
          name: '',
          kind: 'Loader',
          depth: 2,
          attrs: { icon: a.icon, url: a.icon },
        })
      }
      if (a.title !== undefined) {
        selfExt = mergeExt(selfExt, {
          id: '',
          name: '',
          kind: 'Label',
          depth: 2,
          attrs: { title: a.title },
        })
      }
      const items = await prepareChild(child, w, h, overrides, selfExt ?? null)
      const nOv = nestedOverrideMap.get(path)
      if (nOv) {
        for (const item of items) {
          const k = String(item.el.attrs.id ?? item.el.attrs.name ?? '')
          const diff = nOv[k]
          if (diff) item.el = { ...item.el, attrs: { ...item.el.attrs, ...diff } }
        }
      }
      // 滚动容器：内容按实例矩形裁剪，画完再补右侧滚动条。
      const scrollRoot = rootBg?.overflow === 'scroll'
      if (scrollRoot) {
        ctx.beginPath()
        ctx.rect(0, 0, w, h)
        ctx.clip()
        if (pixiMode) {
          recordPixi({
            kind: 'clip',
            matrix: pixiMatrixOf(ctx),
            x: 0,
            y: 0,
            w,
            h,
          })
        }
      }
      let contentH = 0
      for (const item of items) {
        const [iw, ih] = size(item.el.attrs.size)
        const [, ey] = size(item.el.attrs.xy)
        if (iw > 0 && ih > 0 && ey + ih > contentH) contentH = ey + ih
      }
      // 实例扩展里的 title 只能作用到「标题对象」：约定名 title；组件没有 title 时
      // 取唯一的 text/richtext 子对象（FlatTextButton_as/XYInput 的文本名不是 title）。
      // 不能广播给所有文本，否则 XYInput 的 "X" 标签会被实例标题覆盖。
      const textItems = items.filter((i) => i.el.kind === 'text' || i.el.kind === 'richtext')
      const titleItem =
        textItems.find((i) => i.el.attrs.name === 'title') ??
        (textItems.length === 1 ? textItems[0] : null)
      // P4.7/P4.22：输入控件（TextInput/NumericInput/XYInput/TextArea/ResourceInput…）
      // 的运行时输入值，作为标题扩展叠到 title 文本上。
      const typed = isInputSource(key) ? textInputValues.get(String(a.id ?? '')) : undefined
      const selfExtLive =
        typed === undefined
          ? selfExt
          : ({
              ...(selfExt ?? { id: '', name: '', kind: 'Label', depth: 0, attrs: {} }),
              attrs: { ...(selfExt?.attrs ?? {}), title: typed },
            } as Elem)
      for (const item of items) {
        // 当前组件实例的扩展属性（如 <Button icon>）要作用到它的直接 loader/text；
        // 嵌套组件自身也可能带默认扩展（如 RelationLabel 的 title 是
        // FlatTextButton_as + <Button title="Bottom"/>），实例上的 <Label title>
        // 必须覆盖它，因此对 name=title/icon 的子对象优先传外层扩展。
        const cname = item.el.attrs.name
        let childExt: Elem | null = item.ext
        if (selfExtLive && (cname === 'title' || cname === 'icon')) childExt = selfExtLive
        else if (selfExtLive && titleItem && item.el === titleItem.el) childExt = selfExtLive
        else if (selfExtLive && ['text', 'value', 'path', 'label', 'branchName'].includes(cname)) {
          // 列表项组件（ProjectProps_item 的 text/value、Lang_item 的 path）用子对象
          // 名当字段名；把 item 的 text/value/path 覆盖成该子对象标题。
          const av = String(selfExtLive.attrs[cname] ?? '')
          if (av) {
            childExt = {
              id: '',
              name: '',
              kind: 'Label',
              depth: 2,
              attrs: { title: av },
            }
          }
        }
        const childId = String(item.el.attrs.id ?? item.el.attrs.name ?? '')
        const childPath = childId ? (path ? `${path}/${childId}` : childId) : path
        await drawElement(ctx, item.el, seq, childPkg, [...stack, key], childExt, childPath)
      }
      if (scrollRoot) {
        recordScrollPaneChrome(
          ctx,
          w,
          h,
          contentH,
          String(rootBg?.scroll ?? ''),
          effectiveScrollBar(rootBg),
        )
        drawScrollPaneChrome(
          ctx,
          w,
          h,
          contentH,
          String(rootBg?.scroll ?? ''),
          effectiveScrollBar(rootBg),
        )
      }
      if (scrollRoot && pixiMode) recordPixi({ kind: 'unclip' })
      ctx.restore()
      break
    }
    case 'movieclip': {
      const raw = a.src ?? a.url ?? ''
      if (!raw) break
      const ui = raw.startsWith('ui://') ? parseUiUrl(raw) : null
      const mcPkg = ui ? ui.pkg : a.pkg ? await resolvePkg(a.pkg) : pkg
      const mcId = ui ? ui.id : raw
      const frames = await loadMovieclipFrames(mcPkg, mcId)
      if (seq !== renderSeq) {
        ctx.restore()
        return
      }
      if (!frames.length) break
      const key = String(a.id ?? a.name ?? '')
      // 过渡 Animation 动作会写 frame/playing；显式 mc= / mcTime= 之外也认这个。
      const attrFrameRaw = String(a.frame ?? '')
      const attrFrame =
        attrFrameRaw !== '' && Number.isFinite(Number(attrFrameRaw))
          ? Math.max(0, Math.floor(Number(attrFrameRaw)))
          : undefined
      const explicit =
        mcFrameMap.get(key) ??
        mcFrameMap.get(String(a.name ?? '')) ??
        mcFrameMap.get(String(a.id ?? '')) ??
        attrFrame
      const idx =
        explicit !== undefined
          ? Math.max(0, Math.min(frames.length - 1, explicit))
          : runtimeMode
            ? movieclipFrameAt(frames, mcTimeMs ?? performance.now() - mcStart)
            : 0
      if (canvas.value) canvas.value.dataset.mcFrame = `${key}:${idx}`
      const img = await loadImage(frames[idx].png)
      if (seq !== renderSeq) {
        ctx.restore()
        return
      }
      if (!img) break
      // 元素没写 size 时用帧的自然尺寸（loading.jta 是 21x19）。
      const dw = w > 0 ? w : img.naturalWidth
      const dh = h > 0 ? h : img.naturalHeight
      ctx.drawImage(img, x, y, dw, dh)
      if (pixiMatrix) {
        recordPixi({
          kind: 'image',
          matrix: pixiMatrix,
          x,
          y,
          w: dw,
          h: dh,
          alpha: ctx.globalAlpha,
          url: img.currentSrc || img.src,
        })
      }
      break
    }
    case 'loader3D': {
      const raw = a.url ?? a.icon ?? ''
      if (!raw.startsWith('ui://')) break
      await ensurePkgMap()
      const ui = parseUiUrl(raw)
      if (!ui) break
      const spPkg = await resolvePkg(ui.pkg)
      const all = await packageResources(spPkg)
      const res = all.find((r) => r.id === ui.id)
      if (!res) break
      if (res.kind === 'spine') {
        const data = await loadSpineData(spPkg, res.id, res.require ?? [])
        if (seq !== renderSeq) {
          ctx.restore()
          return
        }
        if (!data) break
        const dw = w > 0 ? w : res.width || data.width || 16
        const dh = h > 0 ? h : res.height || data.height || 16
        const place = loader3dPlacement(a, dw, dh, res.width || data.width || dw, res.height || data.height || dh)
        drawSpine(ctx, data, x + place.nx, y + place.ny, dw, dh, a, res.anchor)
        if (pixiMatrix) unsupportedPixi('loader3D/spine')
        break
      }
      if (res.kind === 'dragonbones') {
        const data = await loadDragonData(spPkg, res.id, res.require ?? [])
        if (seq !== renderSeq) {
          ctx.restore()
          return
        }
        if (!data) break
        let dragonFrame = Number(a.frame ?? 0)
        const dragonAnim = String(a.animation ?? '')
        if (dragonAnim) {
          const arm = data.ske?.armature?.[0]
          const animDef = (arm?.animation ?? []).find((it: any) => it.name === dragonAnim)
          const dur = Number(animDef?.duration ?? 0)
          const fps = Number(data.ske?.frameRate ?? 24)
          const fixed = new URLSearchParams(location.search).get('dragonTime')
          if (fixed !== null && Number.isFinite(Number(fixed)) && dur > 0) {
            dragonFrame = (Math.max(0, Number(fixed)) / 1000) * fps % dur
          } else if (runtimeMode && String(a.playing ?? '') === 'true' && dur > 0) {
            skeletonActive = true
            dragonFrame = ((performance.now() - animStart) / 1000) * fps % dur
          }
        }
        const aabb = data.ske?.armature?.[0]?.aabb
        const srcW = res.width || Number(aabb?.width) || w || 0
        const srcH = res.height || Number(aabb?.height) || h || 0
        const place = loader3dPlacement(a, w, h, srcW, srcH)
        const [dax, day] = String(res.anchor ?? '')
          .split(',')
          .map((v) => Number(v.trim()))
        drawDragonBones(
          ctx,
          data.ske,
          data.tex,
          data.image,
          x + place.nx,
          y + place.ny,
          dragonAnim,
          dragonFrame,
          place.sx,
          place.sy,
          Number.isFinite(dax) ? dax : 0,
          Number.isFinite(day) ? day : 0,
        )
        if (pixiMatrix) unsupportedPixi('loader3D/dragonbones')
        break
      }
      // DragonBones 4.0 还未接：预览模式画占位框，flat 抓图计入 unsupported。
      if (flatMode) unsupportedCount++
      else drawPlaceholder(ctx, x, y, w || res.width || 16, h || res.height || 16, a.name ?? res.name)
      break
    }
    case 'loader': {
      const raw = a.url ?? a.icon
      if (!raw) break
      if (raw.startsWith('ui://')) await ensurePkgMap()
      const ui = parseUiUrl(raw)
      const imgPkg = ui ? ui.pkg : a.pkg ? await resolvePkg(a.pkg) : pkg
      const imgId = ui ? ui.id : raw
      await ensureResSizes()
      const img = await loadImage(assetUrl(imgPkg, imgId))
      if (seq !== renderSeq) {
        ctx.restore()
        return
      }
      if (!img) {
        if (seq === renderSeq) missing.value++
        break
      }
      const iw = img.naturalWidth
      const ih = img.naturalHeight
      const meta = resSize.get(`${imgPkg}|${imgId}`)
      let dw = meta?.w ?? iw
      let dh = meta?.h ?? ih
      // GLoader 默认 fill=none：保持原图尺寸，按 align/vAlign 放进 loader 框。
      // 工具栏 FlatIconButton 是 22x22 loader + 16x16 icon + 居中，不能拉伸。
      // shrinkOnly：内容比 loader 框小时保持原尺寸（16x16 icon 放进 20x20 框不放大）。
      if (a.fill === 'scale' || a.fill === 'scaleFree') {
        if (a.shrinkOnly === 'true' || a.shrinkOnly === '1') {
          const mw = meta?.w ?? iw
          const mh = meta?.h ?? ih
          const s = Math.min((w || mw) / mw, (h || mh) / mh, 1)
          dw = mw * s
          dh = mh * s
        } else {
          dw = w || iw
          dh = h || ih
        }
      } else if (a.fill === 'scaleMatchWidth' || a.fill === 'scaleMatchHeight') {
        if (w > 0) {
          dw = w
          dh = ih * (w / iw)
        }
        if (a.fill === 'scaleMatchHeight' && h > 0) {
          dh = h
          dw = iw * (h / ih)
        }
      }
      // 对齐偏移取整：官方 GLoader 用整数偏移，(w-dw)/2 的 .5 会让图标落在半像素上
      // 被重采样成糊的（AlignToolbar 的 15x15 icon 在 22 宽框里正是 3.5）。
      const dx = Math.trunc(
        a.align === 'center' ? x + (w - dw) / 2 : a.align === 'right' ? x + w - dw : x,
      )
      const dy = Math.trunc(
        a.vAlign === 'middle' ? y + (h - dh) / 2 : a.vAlign === 'bottom' ? y + h - dh : y,
      )
      const loaderSvg =
        !!a.fileName?.toLowerCase().endsWith('.svg') || resSvg.has(`${imgPkg}|${imgId}`)
      if (loaderSvg) {
        await ensureSvgHi(img, img.currentSrc || img.src, dw, dh)
        if (seq !== renderSeq) return
        if (pixiMatrix) {
          const src = img.currentSrc || img.src
          const hi = svgHiCache.get(`${src}|${Math.round(dw)}x${Math.round(dh)}`)
          const raster = rasterSvg(hi ?? img, `${src}|${hi ? 'hi' : 'lo'}`, dw, dh, svgSs(dw, dh))
          const tintRaw = String(a.color ?? '').trim()
          const tintedSvg =
            /^#[0-9a-fA-F]{6}$/.test(tintRaw) && tintRaw.toLowerCase() !== '#ffffff'
              ? tintedRaster(img, src, dw, dh, tintRaw)
              : null
          const source = tintedSvg ?? raster
          recordPixi(
            source
              ? {
                  kind: 'image',
                  matrix: pixiMatrix,
                  x: dx,
                  y: dy,
                  w: dw,
                  h: dh,
                  alpha: ctx.globalAlpha,
                  url: '',
                  source,
                  smooth: true,
                }
              : {
                  kind: 'image',
                  matrix: pixiMatrix,
                  x: dx,
                  y: dy,
                  w: dw,
                  h: dh,
                  alpha: ctx.globalAlpha,
                  url: src,
                  tint: /^#[0-9a-fA-F]{6}$/.test(tintRaw) ? tintRaw : null,
                },
          )
        }
        drawImageMaybeSvg(ctx, img, dx, dy, dw, dh, true)
        break
      }
      const tint = String(a.color ?? '').trim()
      const tintOk = /^#[0-9a-fA-F]{6}$/.test(tint) && tint.toLowerCase() !== '#ffffff'
      if (tintOk) {
        const tinted = tintedRaster(img, img.currentSrc || img.src, dw, dh, tint)
        if (tinted) {
          if (pixiMatrix) {
            recordPixi({
              kind: 'image',
              matrix: pixiMatrix,
              x: dx,
              y: dy,
              w: dw,
              h: dh,
              alpha: ctx.globalAlpha,
              url: '',
              source: tinted,
              smooth: true,
            })
          }
          ctx.drawImage(tinted, dx, dy, dw, dh)
          break
        }
      }
      if (pixiMatrix) {
        recordPixi({
          kind: 'image',
          matrix: pixiMatrix,
          x: dx,
          y: dy,
          w: dw,
          h: dh,
          alpha: ctx.globalAlpha,
          url: img.currentSrc || img.src,
          tint: null,
        })
      }
      ctx.drawImage(img, dx, dy, dw, dh)
      break
    }
    case 'list': {
      // 列表项来自 XML 的 <item> 子节点 + defaultItem 组件。设计态/抓图按 XML
      // 里的 item 顺序实例化（运行时是代码 AddItem，静态抓图看不到那些项）。
      const listName = String(a.name ?? '')
      const listId = String(a.id ?? '')
      const itemKey = (n: string) => `${props.pkg}/${props.comp?.file ?? ''}:${n}`
      const override = runtimeMode
        ? listRuntimeItems.get(itemKey(listName)) ?? listRuntimeItems.get(itemKey(listId))
        : undefined
      const previewCount = runtimeMode
        ? (listRuntimeCounts.get(listName) ?? listRuntimeCounts.get(listId))
        : undefined
      const items = override
        ? (override.map((attrs) => ({ id: '', name: '', kind: 'item', depth: 2, attrs: { ...attrs } })) as Elem[])
        : previewCount !== undefined
          ? (Array.from({ length: previewCount }, () => ({
              id: '',
              name: '',
              kind: 'item',
              depth: 2,
              attrs: {},
            })) as Elem[])
          : (((e as any).__items ?? []) as Elem[])
      const def = (a.defaultItem ?? '').trim()
      // FGUI 的 Margin.parse 顺序是 **上,下,左,右**（不是 CSS 的左/上/右/下）：
      // TimelineView 的 list margin="0,3,0,0" 官方顶边从 y=23 起（上=0），若按
      // 左,上,右,下 读会把内容压到 y=26。对称 margin（4,4,4,4）两读法一致。
      const [mTop, mBottom, mLeft, mRight] = size4(a.margin)
      const ml = mLeft
      const mt = mTop
      const mr = mRight
      const mb = mBottom
      if (!items.length) {
        // 空列表（PublishPackageSettings 的 excludedList）只有 chrome（设计态占位字、
        // 可见滚动条轨道），不需要 defaultItem；Pixi 后端同样按 op 重画。
        ctx.save()
        ctx.translate(x, y)
        recordListChrome(ctx, a, w, h, mt, mb, 0, 0, 0)
        drawListChrome(ctx, a, w, h, mt, mb, 0, 0, 0)
        ctx.restore()
        break
      }
      if (!def.startsWith('ui://')) {
        unsupportedPixi('List 缺少 defaultItem')
        unsupportedCount++
        // 无法实例化 item 时官方仍画占位字与轨道（与旧行为一致，Canvas2D 像素不变）。
        ctx.save()
        ctx.translate(x, y)
        drawListChrome(ctx, a, w, h, mt, mb, 0, 0, 0)
        ctx.restore()
        break
      }
      await ensurePkgMap()
      const ui = parseUiUrl(def)
      if (!ui) {
        unsupportedPixi('List defaultItem 无法解析')
        if (flatMode) unsupportedCount++
        break
      }
      const lpkg = await resolvePkg(ui.pkg)
      const resMap = await ensureResMap(lpkg)
      const resName = resMap.get(ui.id)
      if (!resName) {
        unsupportedPixi('List defaultItem 资源缺失')
        if (flatMode) unsupportedCount++
        break
      }
      const listKey = `${lpkg}/${resName}#list`
      if (stack.includes(listKey)) break
      const child = await loadComponent(lpkg, resName.split('/').pop() ?? resName)
      if (seq !== renderSeq) {
        ctx.restore()
        return
      }
      if (!child) {
        unsupportedPixi('List defaultItem 组件缺失')
        if (flatMode) unsupportedCount++
        break
      }
      const [iw, ih] = size(child.size)
      // List.layout：
      //  - "row"：横向排布（TimelineView 的 timeTitles 刻度尺），item 沿 x 累加；
      //  - "flow_hz"：横向流式排布（DocumentView 的 ControllerPanel），item 按自身
      //    宽度挨着放、超出换行，换行间距是 lineGap；
      //  - 缺省：纵向单列。
      const layoutMode = String(a.layout ?? '')
      const flowHz = layoutMode === 'flow_hz'
      const horizontal = layoutMode === 'row' || flowHz
      // 横向间距是 colGap（DocumentView 的页签 colGap="-1"，item 77 宽时官方步进 76）；
      // flow_hz 不设 colGap 时 item 紧挨（ControllerPanel 的 38/45/38/45/82 首尾相接）。
      const gap = flowHz
        ? num(a.colGap, 0)
        : num(horizontal ? (a.colGap ?? a.lineGap) : a.lineGap, 0)
      // 换行时的行距（flow_hz）用 lineGap。
      const lineStep = num(a.lineGap, 0)
      // GTree（treeView="true"）：树项宽度铺满列表可视宽度，缩进做在组件内部，
      // 并用 leaf/expanded 控制器切换展开箭头与叶子状态（设计视图默认展开）。
      const tree = (a.treeView ?? '') === 'true'
      const indentStep = num(a.indent, 0)
      const ctArr = child.controllers
        ? Array.isArray(child.controllers)
          ? child.controllers
          : [child.controllers]
        : []
      const leafCtrl = (ctArr as any[]).find((c) => c?.name === 'leaf')?.name as string | undefined
      const expCtrl = (ctArr as any[]).find(
        (c) => c?.name === 'expanded' || c?.name === 'expaned',
      )?.name as string | undefined
      // 带 selectionController 的 List（PreferencesDialog/ProjectSettingsDialog 的
      // 页签）：官方设计视图默认选中第一项，item 组件处于 down 页（蓝底白字）。
      // 复刻时只对第 0 项注入 item 面板控制器的 down 页，其余项保持默认页。
      let firstSelected = ''
      if ((a.selectionController ?? '').trim()) {
        const ctrls = child.controllers
          ? Array.isArray(child.controllers)
            ? child.controllers
            : [child.controllers]
          : []
        for (const c of ctrls as any[]) {
          const pages = String(c?.pages ?? '')
          const ids = pages.split(',')
          const di = ids.indexOf('down')
          if (di > 0 && di % 2 === 1) {
            firstSelected = `${c.name},${ids[di - 1]}`
            break
          }
        }
      }
      // margin 是 FList 内容区的内边距，与 overflow 无关：ProjectSettingsDialog 的
      // 页签列表（visible）margin=1,1,1,1，官方首项从 y=24(=23+1) 起；PreferencesDialog
      // 的 tab list margin 上/下按 FGUI 顺序（上,下,左,右）解析后上=0，不受影响。
      const scrollable = a.overflow === 'scroll' || props.listScroll === true
      const ml0 = ml
      const mt0 = mt
      // GList 的 autoResizeItem（编辑器序列化成 autoItemSize，缺省 **开**：全工程只有
      // DocumentView 的页签列表显式写了 autoItemSize="false"）：
      //  · 单列（无 layout）：item 宽铺满可视宽（PreferencesDialog 的页签 item 声明 105，
      //    官方按 140 铺满；item 内部的 `<relation target="" sidePair="width-width,height-height"/>`
      //    再把背景图拉开），item 高仍用自身声明高、按 lineGap 堆叠；
      //  · 单行（layout="row"）：item **高**铺满可视高（GList.updateBounds 走
      //    `child.setSize(child.width, viewHeight, true)`，宽度还是自己的）——GroupPathBar 的
      //    22x22 图标按钮在 24 高的列表里被拉成 22x24，内部 vAlign=middle 的图标因此从
      //    y=3 落到 y=4，与官方一致（此前我方图标整格偏上 1px）；
      //  · flow_hz/flow_vt 只在声明了 columnCount/lineCount 时按比例拉伸（本工程没有）。
      const autoItem = String(a.autoItemSize ?? 'true') !== 'false'
      const stretchW = autoItem && (tree || !horizontal)
      const stretchH = autoItem && layoutMode === 'row'
      const itemW = stretchW ? Math.max(0, w - ml0 - mr - (scrollable ? 12 : 0)) : iw
      // 每个 item 可以用自己的 url 指定不同组件（ControllerPanel：`<item/>` 用
      // defaultItem 的 38x23，`<item url="…#au3n3g"/>` 是 45x25 的下拉框，最后一个是
      // 82x25 的「增加控制器」按钮）。这里先把每项的组件、尺寸解析出来。
      const itemDefs: { pkg: string; resName: string; src: string; iw: number; ih: number }[] = []
      for (const it of items) {
        let dPkg = lpkg
        let dName = resName
        let dSrc = ui.id
        let dW = iw
        let dH = ih
        const rawUrl = String(it.attrs.url ?? '')
        if (rawUrl.startsWith('ui://')) {
          const u2 = parseUiUrl(rawUrl)
          if (u2) {
            const p2 = await resolvePkg(u2.pkg)
            const m2 = await ensureResMap(p2)
            const n2 = m2.get(u2.id)
            const c2 = n2 ? await loadComponent(p2, n2.split('/').pop() ?? n2) : null
            if (n2 && c2) {
              const [w2, h2] = size(c2.size)
              dPkg = p2
              dName = n2
              dSrc = u2.id
              dW = w2
              dH = h2
            }
          }
        }
        itemDefs.push({ pkg: dPkg, resName: dName, src: dSrc, iw: dW, ih: dH })
      }
      // 逐项高度：`<item controllers="propertyId,1"/>` 把子组件控制器切页，自动高度组件
      // （根级 height-height 关系 + 满宽背景 graph 的 gearSize）因此每项高度不同：
      // ListItemPropsPanel 的三项是 20 / 30 / 20，行高差 6 之外整体错位。
      // （这遍在 itemExtOf 定义之后执行，见下方 autoH 预扫。）
      // item 扩展与自然宽度预扫：`scrollBar="auto"` 时轨道是否出现取决于内容是否
      // 超出，而可视区裁剪又依赖轨道占位，所以先算一遍每项宽度（DocumentView 的
      // 页签列表 scroll=horizontal + scrollBar=auto，内容 231 < 690，官方不画轨道、
      // 可视区高度仍是 32）。
      const itemExtOf = (it: any): Elem | null => {
        const needExt = tree || it.attrs.title !== undefined || it.attrs.icon !== undefined
        if (!needExt) return null
        return {
          id: '',
          name: '',
          kind: 'Label',
          depth: 2,
          attrs: {
            ...it.attrs,
            ...(tree ? { indent: String(Number(it.attrs.level ?? 0) * indentStep) } : {}),
          },
        }
      }
      // 逐项尺寸：组件**根级 relation**（只有 raw XML 有，/api/component 不下发）
      // 决定内容自适应的那一轴，列表项按 defaultItem 的声明尺寸铺，所以要把增量补上：
      //  · `width-width` 跟标题文本 → DocumentView 页签 55 → 77（FileTabButton 的
      //    根级 relation target="n2"；标题没有 autoSize，只有宽度自适应）
      //  · `height-height` / `bottomext-bottom` 跟 autoSize=height 的文本行高 →
      //    ConsoleView_item 22 → 23（标题 18 → 19）
      // 原先宽度只在横向列表里按自然宽算、高度另用「子对象超出声明高的最大值」近似，
      // 现在两轴都走同一条关系链（自然尺寸本身由 naturalComponentSize 递归算）。
      const itemWidths: number[] = []
      for (let ii = 0; ii < items.length; ii++) {
        const d = itemDefs[ii]
        const nat = await naturalComponentSize(
          d.pkg,
          d.resName,
          { size: `${d.iw},${d.ih}` },
          itemExtOf(items[ii]),
        )
        if (nat) {
          if (nat.w > d.iw) d.iw = nat.w
          if (nat.h > d.ih) d.ih = nat.h
        }
        itemWidths.push(d.iw)
        // `<item controllers="propertyId,1"/>` 切页后满宽背景 graph 的 gearSize 变高，
        // 组件跟着长高（ListItemPropsPanel 三项 20 / 30 / 20）。这条来自 gearSize 而不是
        // relation，所以单独算，取两者较大的高度。
        const comp = await loadComponent(d.pkg, d.resName.split('/').pop() ?? d.resName)
        if (!comp) continue
        const ov = parseControllerOverrides(String(items[ii].attrs.controllers ?? ''))
        const autoH = ov.size > 0 ? autoHeightFromGear(comp, ov) : 0
        if (autoH > d.ih) {
          d.ih = autoH
          continue
        }
        // 没有根级 relation 的组件：仍按「子对象超出行高」兜底（旧工程里 autoSize 缺省
        // 的文本行高比声明高 1px，官方同样会让组件长高；DocumentView 的左侧树用这条）。
        if (!nat) {
          const laid = await prepareChild(comp, d.iw, d.ih, ov, itemExtOf(items[ii]))
          const design = new Map<string, number>()
          for (const el of comp.elements) {
            if (el.depth === 1 && el.attrs.id) design.set(el.attrs.id, size(el.attrs.size)[1])
          }
          let delta = 0
          for (const li of laid) {
            const dh0 = design.get(li.el.attrs.id ?? '')
            if (dh0 === undefined) continue
            const h1 = size(li.el.attrs.size)[1]
            if (h1 > dh0) delta = Math.max(delta, h1 - dh0)
          }
          if (delta > 0) d.ih += delta
        }
      }
      const levels = items.map((it) => Number(it.attrs.level ?? 0))
      const parents = new Array<number>(levels.length).fill(-1)
      const ancestorStack: number[] = []
      for (let i = 0; i < levels.length; i++) {
        while (ancestorStack.length && levels[ancestorStack[ancestorStack.length - 1]] >= levels[i]) {
          ancestorStack.pop()
        }
        parents[i] = ancestorStack.length ? ancestorStack[ancestorStack.length - 1] : -1
        ancestorStack.push(i)
      }
      const scrollKey = `${stack.join('/')}:${String(a.name ?? a.id ?? 'list')}`
      const visibleFlags: boolean[] = []
      for (let i = 0; i < levels.length; i++) {
        const p = parents[i]
        visibleFlags.push(p < 0 || (!collapsedTree.has(`${scrollKey}:${p}`) && visibleFlags[p]))
      }
      const visibleIndices = items.map((_, i) => i).filter((i) => visibleFlags[i])
      if (tree) treeMeta.set(scrollKey, { levels, parents })
      const hContentTotal = horizontal
        ? visibleIndices.reduce((s, i) => s + itemWidths[i], 0) +
          Math.max(0, visibleIndices.length - 1) * gap
        : 0
      const vContentTotal =
        mt0 +
        visibleIndices.reduce((s, i) => s + itemDefs[i].ih, 0) +
        Math.max(0, visibleIndices.length - 1) * lineStep
      const viewW = Math.max(0, w - ml0 - mr - (scrollable ? 12 : 0))
      const viewH = Math.max(0, h - mt0 - mb - (scrollable ? 12 : 0))
      const maxScrollX = scrollable ? Math.max(0, hContentTotal - viewW) : 0
      const maxScrollY = scrollable ? Math.max(0, vContentTotal - viewH) : 0
      const offX = Math.max(0, Math.min(scrollOffsets.get(scrollKey) ?? 0, maxScrollX))
      const offY = Math.max(0, Math.min(scrollOffsets.get(scrollKey) ?? 0, maxScrollY))
      if (scrollable) {
        scrollOffsets.set(scrollKey, offY)
        listRects.push({ key: scrollKey, x, y, w, h, viewW, viewH, contentW: hContentTotal, contentH: vContentTotal, dir: String(a.scroll ?? '') })
      }
      ctx.save()
      ctx.translate(x, y)
      ctx.beginPath()
      // 官方把内容裁剪到 margin 内框（实测：ControllerEditDialog 的 actionList
      // 高 356、margin 上下各 4，ref 里子项在 y=479 就被截断，即 483-4）。
      // 依据：ref 列 x=403 的 item 左边框只到 row 478，479..482 是列表底色。
      // 官方 FList 的可视区会扣掉滚动条自身占位（编辑器 dump：479x78 的帧列表
      // 内容区是 467x66，横向条 xy=104,66 363x12、纵向条 xy=467,0 12x66）。
      // 纵向条只占宽度、横向条只占高度（DocumentView 的页签列表 scroll=horizontal，
      // 高度 32 不会被扣成 20）；scrollBar="auto" 且没超出时不占位。
      const scrollDir = String(a.scroll ?? '')
      const sbMode = effectiveScrollBar(a)
      const autoSkip = sbMode === 'auto'
      const wantsV = scrollDir === '' || scrollDir.includes('vertical') || scrollDir === 'both'
      const wantsH = scrollDir.includes('horizontal') || scrollDir === 'both'
      const barShownV =
        scrollable && sbMode !== 'hidden' && wantsV && (!autoSkip || vContentTotal > h - mt0 - mb)
      const barShownH =
        scrollable && sbMode !== 'hidden' && wantsH && (!autoSkip || hContentTotal > w - ml0 - mr)
      const barW = barShownV ? 12 : 0
      const barH = barShownH ? 12 : 0
      // 单行列表（layout=row）的 item 渲染高度 = 内容区可视高（与 FGUI 的 ScrollPane
      // viewHeight 同口径：高度扣 margin，再扣水平滚动条占位）。
      const rowItemH = stretchH ? Math.max(0, h - mt0 - mb - barH) : 0
      ctx.rect(ml0, mt0, Math.max(0, w - ml0 - mr - barW), Math.max(0, h - mt0 - mb - barH))
      ctx.clip()
      if (pixiMode) {
        recordPixi({
          kind: 'clip',
          matrix: pixiMatrixOf(ctx),
          x: ml0,
          y: mt0,
          w: Math.max(0, w - ml0 - mr - barW),
          h: Math.max(0, h - mt0 - mb - barH),
        })
      }
      let oy = mt0 - offY
      let ox = ml0 - offX
      let hContentW = 0
      let lineMaxH = 0
      for (const srcIndex of visibleIndices) {
        if (seq !== renderSeq) {
          ctx.restore()
          return
        }
        const it = items[srcIndex]
        const d = itemDefs[srcIndex]
        // 单行列表的 item 高由列表可视高决定（见 stretchH 注释），其余布局用自身高度。
        const ihRender = stretchH ? rowItemH : d.ih
        const ctlParts = [it.attrs.controllers, srcIndex === 0 ? firstSelected : '']
        if (tree) {
          const lv = levels[srcIndex]
          const nextLv = levels[srcIndex + 1] ?? -1
          const hasChildren = nextLv > lv
          const isCollapsed = collapsedTree.has(`${scrollKey}:${srcIndex}`)
          if (leafCtrl) ctlParts.push(`${leafCtrl},${hasChildren ? 0 : 1}`)
          if (expCtrl) ctlParts.push(`${expCtrl},${hasChildren && !isCollapsed ? 1 : 0}`)
          if (props.treeSelected === srcIndex) ctlParts.push('button,3')
        }
        const ctl = ctlParts.filter(Boolean).join(',')
        const itemEl: Elem = {
          id: '',
          name: '',
          kind: 'component',
          depth: 2,
          attrs: {
            src: d.src,
            fileName: d.resName,
            pkg: d.pkg,
            xy: horizontal ? `${ox},${oy}` : `${ml0},${oy}`,
            size: `${itemW},${ihRender}`,
            ...(ctl ? { controller: ctl } : {}),
          },
        }
        // item 上的 title/icon/url 覆盖等价于实例扩展：传给 defaultItem 的
        // title/icon 子对象（drawElement case 'component' 的 childExt 逻辑）。
        const itemExt = itemExtOf(it)
        // 横向列表（DocumentView 的页签）item 宽度由组件根级 relation 决定：
        // FileTabButton 声明 55x28，官方按标题文本算成 77x28（图标 + 文本 + 内边距），
        // 再用 relation 把背景图拉开。autoItemSize="false" 也不影响这个自然尺寸。
        // 宽度已在预扫里算好（itemWidths），这里直接用。
        const itemWRender = horizontal ? itemWidths[srcIndex] ?? d.iw : itemW
        if (flowHz && ox > ml0 - offX && ox - (ml0 - offX) + itemWRender > w - ml0 - mr) {
          ox = ml0 - offX
          oy += lineMaxH + lineStep
          lineMaxH = 0
        }
        itemEl.attrs.xy = horizontal ? `${ox},${oy}` : `${ml0},${oy}`
        itemEl.attrs.size = `${itemWRender},${ihRender}`
        const sceneStart = scene.length
        await drawElement(ctx, itemEl, seq, d.pkg, [...stack, listKey], itemExt)
        // P4.22：官方 ProjectSettings/Preferences 的页签列表用 selectionController 切页。
        // 把控制器名与 pages 带给点击方；Scene 自身也在点击时切运行时页。
        const listSelCtrl = String(a.selectionController ?? '').trim()
        const listSelPages = listSelCtrl
          ? String(
              (props.comp?.controllers ?? []).find((c) => c.name === listSelCtrl)?.pages ?? '',
            )
          : ''
        for (let si = sceneStart; si < scene.length; si++) {
          ;(scene[si] as any).listKey = scrollKey
          ;(scene[si] as any).listIndex = srcIndex
          if (listSelCtrl) {
            ;(scene[si] as any).listSelectionController = listSelCtrl
            ;(scene[si] as any).listSelectionPages = listSelPages
          }
        }
        if (horizontal) {
          hContentW = Math.max(hContentW, ox - ml0 + itemWRender)
          ox += itemWRender + gap
          lineMaxH = Math.max(lineMaxH, ihRender)
        } else oy += d.ih + gap
      }
      // 内容裁剪到此为止：占位字与滚动条属于列表自身，画在 margin 框外。
      ctx.restore()
      if (pixiMode) recordPixi({ kind: 'unclip' })
      ctx.save()
      ctx.translate(x, y)
      // 编辑器设计态会在 List 顶部居中画占位文字「List」（官方抓图里存在，
      // 运行时没有），它压在 item 之上，因此放在 item 循环之后、滚动条之前。
      recordListChrome(
        ctx,
        a,
        w,
        h,
        mt,
        mb,
        items.length,
        ih,
        gap,
        horizontal ? iw : 0,
        vContentTotal,
        maxScrollY,
        offY,
      )
      drawListChrome(
        ctx,
        a,
        w,
        h,
        mt,
        mb,
        items.length,
        ih,
        gap,
        horizontal ? iw : 0,
        x,
        y,
        scrollKey,
        hContentTotal,
        vContentTotal,
        maxScrollY,
        offY,
      )
      // 横向滚动条（scroll="both" 的列表，TimelineView 的帧轨道）：设计视图画一条
      // 12px 轨道，位置/宽度由 scrollBarMargin 的内边距决定（margin 顺序是
      // 上,下,左,右：scrollBarMargin="0,0,104,0" 时轨道从 x=ml+104 起、右边缘贴到 w-mr）。
      // 是否出现已在裁剪前按 scrollBar="auto" 的内容宽度判定（barShownH）。
      if (barShownH) {
        const [sTop, sBottom, sLeft, sRight] = size4(a.scrollBarMargin)
        const barHpx = 12
        const bx0 = ml0 + sLeft
        const bx1 = w - mr - sRight - 12
        const by = h - barHpx - (Number.isFinite(sBottom) ? sBottom : 0)
        if (bx1 > bx0 && by > mt0) {
          const contentW = horizontal ? Math.max(hContentW, hContentTotal) : itemW
          const trackW = bx1 - bx0
          const gw =
            horizontal && contentW > trackW
              ? Math.max(20, Math.round((trackW * trackW) / contentW))
              : 0
          ctx.fillStyle = '#3f3f3f'
          ctx.fillRect(bx0, by, bx1 - bx0, barHpx)
          if (pixiMode) {
            const matrix = pixiMatrixOf(ctx)
            const alpha = ctx.globalAlpha
            recordPixi({
              kind: 'solid',
              matrix,
              x: bx0,
              y: by,
              w: bx1 - bx0,
              h: barHpx,
              alpha,
              color: '#3f3f3f',
            })
            if (gw > 0) {
              recordPixi({
                kind: 'graph',
                matrix,
                x: bx0 + 1,
                y: by + 1,
                w: Math.max(2, gw - 2),
                h: barHpx - 2,
                alpha,
                shape: 'rect',
                radius: 5,
                fill: '#505050',
                stroke: null,
                lineSize: 0,
              })
            }
          }
          if (gw > 0) {
            const maxS = horizontal ? Math.max(0, hContentTotal - (w - ml0 - mr)) : 0
            const gx =
              maxS > 0
                ? Math.round((trackW - gw) * Math.max(0, Math.min(1, offX / maxS)))
                : 0
            ctx.fillStyle = '#505050'
            ctx.beginPath()
            ;(ctx as any).roundRect(bx0 + 1 + gx, by + 1, Math.max(2, gw - 2), barHpx - 2, 5)
            ctx.fill()
            const track = canvasRect(ctx, bx0, by, bx1 - bx0, barHpx)
            const grip = canvasRect(ctx, bx0 + 1 + gx, by + 1, Math.max(2, gw - 2), barHpx - 2)
            scrollBars.push({
              key: scrollKey,
              axis: 'h',
              x: track.x,
              y: track.y,
              w: track.w,
              h: track.h,
              gripX: grip.x,
              gripY: grip.y,
              gripW: grip.w,
              gripH: grip.h,
              max: maxS,
            })
          }
        }
      }
      ctx.restore()
      break
    }
    default: {
      // movieclip / spine / dragonbones / richtext 等暂不支持
      if (flatMode) unsupportedCount++
      else drawPlaceholder(ctx, x, y, w, h, a.title)
      break
    }
  }
  ctx.restore()
}

let rendering = false
let renderQueued = false

async function render() {
  // 同一时刻只允许一个绘制流程；切换组件时排队重绘，避免两次绘制叠在同一张 canvas 上
  if (rendering) {
    renderQueued = true
    return
  }
  rendering = true
  try {
    do {
      renderQueued = false
      await renderOnce()
    } while (renderQueued)
  } finally {
    rendering = false
  }
  // autoPlay 只在交互界面触发（?flat=1 抓图不播），且每个组件只自动播一次。
  const key = `${props.project}|${props.pkg}|${props.comp?.file ?? ''}`
  const q = new URLSearchParams(location.search)
  const freezeName = q.get('trans')
  const freezeAt = q.get('at')
  const preName = q.get('pre')
  const preAtRaw = q.get('preT')
  const preAt =
    preAtRaw !== null && Number.isFinite(Number(preAtRaw)) ? Number(preAtRaw) : undefined
  const pre = preName && preAt !== undefined ? { name: preName, at: preAt } : undefined
  // 过渡定格（官方运行时 oracle 用）：?runtime=1&trans=<name>&at=<秒>[&pre=<name>&preT=<秒>]
  // 只算目标时刻的 attrs、渲染一次，不启动 RAF；设计视图/291 抓图不带这些参数。
  const frozen =
    runtimeMode && !!freezeName && freezeAt !== null && Number.isFinite(Number(freezeAt))
  if (frozen) {
    const freezeKey = `${key}|${freezeName}|${freezeAt}|${pre?.name ?? ''}|${pre?.at ?? ''}`
    if (freezeKey !== transitionFreezeKey) {
      transitionFreezeKey = freezeKey
      stopTransition(false)
      const t = props.comp?.transitions?.find((x) => x.name === freezeName)
      if (t) void freezeTransition(t, Number(freezeAt), pre)
    }
    return
  }
  transitionFreezeKey = ''
  if (key !== transitionAutoKey) {
    stopTransition(false)
    transitionAutoKey = key
    const auto = props.comp?.transitions?.find((t) => t.autoPlay)
    if (auto && !flatMode) playTransition(auto, autoRepeatCount(auto))
  }
  startMovieclipPlayback()
  startSkeletonPlayback()
}

// 过渡预览：只改目标元素的临时 attrs，停止/切换时恢复原值。
// 设计视图默认不播放，抓图不会触发；这是预览，不是官方运行时动画的逐帧复刻。
let transitionRaf = 0
let transitionGen = 0
let transitionOriginal: [Elem, Record<string, string>][] = []
let transitionAutoKey = ''
let transitionFreezeKey = ''
let transitionAudios: HTMLAudioElement[] = []
// 嵌套过渡：外层 Transition 动作触发子组件自己的 transition 时，把子元素属性覆盖
// 暂存在这里（按宿主实例 id 索引），渲染子组件时合并，不改共享的子组件定义。
const nestedOverrideMap = new Map<string, Record<string, Record<string, string>>>()

function stopTransition(redraw = true) {
  transitionGen++
  if (transitionRaf) cancelAnimationFrame(transitionRaf)
  transitionRaf = 0
  for (const audio of transitionAudios) {
    try {
      audio.pause()
    } catch {}
  }
  transitionAudios = []
  nestedOverrideMap.clear()
  if (canvas.value) {
    delete canvas.value.dataset.transition
    delete canvas.value.dataset.transitionNested
    delete canvas.value.dataset.transitionActions
  }
  if (!transitionOriginal.length) return
  for (const [el, attrs] of transitionOriginal) el.attrs = { ...attrs }
  transitionOriginal = []
  if (redraw) void renderOnce()
}

function pairAt(value: string | undefined, old: string | undefined): [number, number] {
  const parts = (value ?? '').split(',')
  const cur = (old ?? '0,0').split(',')
  const pick = (i: number): number => {
    const p = (parts[i] ?? '').trim()
    if (p && p !== '-' && Number.isFinite(Number(p))) return Number(p)
    const c = Number((cur[i] ?? '0').trim())
    return Number.isFinite(c) ? c : 0
  }
  return [pick(0), pick(1)]
}

function scalarAt(value: string | undefined, old: string | undefined, fallback: number): number {
  const v = (value ?? '').trim()
  if (v && v !== '-' && Number.isFinite(Number(v))) return Number(v)
  const o = Number((old ?? '').trim())
  return Number.isFinite(o) ? o : fallback
}

async function childCompFor(el: Elem): Promise<Comp | null> {
  const a = el.attrs
  let pkgName = a.pkg ? await resolvePkg(a.pkg) : (props.pkg ?? '')
  let fileName = String(a.fileName ?? '')
  if (!fileName && a.src) {
    await ensurePkgMap()
    const ui = parseUiUrl(a.src)
    if (ui) {
      const p2 = await resolvePkg(ui.pkg)
      const map = await ensureResMap(p2)
      fileName = map.get(ui.id) ?? ''
      if (fileName) pkgName = p2
    }
  }
  if (!fileName) return null
  return await loadComponent(pkgName, fileName.split('/').pop() ?? fileName)
}

function applyTransitionItem(
  el: Elem,
  a: Record<string, string>,
  original: Record<string, string> | undefined,
  p: number,
  local = 0,
  fps = 24,
) {
  const type = (a.type ?? '').toLowerCase()
  if (type === 'xy') {
    const [x0, y0] = pairAt(a.startValue, original?.xy)
    const [x1, y1] = pairAt(a.endValue, original?.xy)
    el.attrs.xy = `${Math.round(x0 + (x1 - x0) * p)},${Math.round(y0 + (y1 - y0) * p)}`
  } else if (type === 'rotation') {
    const start = scalarAt(a.startValue, original?.rotation, 0)
    const finish = scalarAt(a.endValue, original?.rotation, start)
    el.attrs.rotation = String(start + (finish - start) * p)
  } else if (type === 'alpha') {
    const start = scalarAt(a.startValue, original?.alpha, 1)
    const finish = scalarAt(a.endValue, original?.alpha, start)
    el.attrs.alpha = String(start + (finish - start) * p)
  } else if (type === 'scale') {
    const [x0, y0] = pairAt(a.startValue, original?.scale ?? '1,1')
    const [x1, y1] = pairAt(a.endValue, original?.scale ?? '1,1')
    el.attrs.scale = `${x0 + (x1 - x0) * p},${y0 + (y1 - y0) * p}`
  } else if (type === 'size') {
    const [w0, h0] = pairAt(a.startValue, original?.size)
    const [w1, h1] = pairAt(a.endValue, original?.size)
    el.attrs.size = `${Math.round(w0 + (w1 - w0) * p)},${Math.round(h0 + (h1 - h0) * p)}`
  } else if (type === 'visible') {
    el.attrs.visible = a.value === 'true' ? 'true' : 'false'
  } else if (type === 'color' && a.endValue) {
    el.attrs.color = mixColor(a.startValue ?? original?.color, a.endValue, p) ?? a.endValue
  } else if (type === 'pivot') {
    const start = a.startValue ?? a.value
    const [x0, y0] = pairAt(start, original?.pivot ?? '0.5,0.5')
    const [x1, y1] = pairAt(a.endValue ?? start, original?.pivot ?? '0.5,0.5')
    el.attrs.pivot = `${x0 + (x1 - x0) * p},${y0 + (y1 - y0) * p}`
  } else if (type === 'skew') {
    const start = a.startValue ?? a.value
    const [x0, y0] = pairAt(start, original?.skew ?? '0,0')
    const [x1, y1] = pairAt(a.endValue ?? start, original?.skew ?? '0,0')
    el.attrs.skew = `${x0 + (x1 - x0) * p},${y0 + (y1 - y0) * p}`
  } else if (type === 'animation') {
    const parts = String(a.value ?? a.startValue ?? '').split(',')
    const frame = Number(parts[0])
    if (Number.isFinite(frame) && frame >= 0) el.attrs.frame = String(frame)
    if (parts.length > 1) {
      el.attrs.playing = parts[1] === 'p' || parts[1] === 'true' ? 'true' : 'false'
    }
  } else if (type === 'shake') {
    const [ampRaw, durRaw] = String(a.value ?? a.startValue ?? '').split(',')
    const amp = Number(ampRaw) || 0
    // Shake 的 value 是「幅度,秒」，官方 GTween 的 duration 也用秒；换成本过渡的帧。
    const durFrames = Math.max(1, (Number(durRaw) || 0.3) * fps)
    const base = pairAt(original?.xy, '0,0')
    if (local < durFrames) {
      const r = amp * (1 - local / durFrames)
      const ox = r * (Math.random() > 0.5 ? 1 : -1)
      const oy = r * (Math.random() > 0.5 ? 1 : -1)
      el.attrs.xy = `${Math.round(base[0] + ox)},${Math.round(base[1] + oy)}`
    } else {
      el.attrs.xy = `${Math.round(base[0])},${Math.round(base[1])}`
    }
  } else if (type === 'colorfilter') {
    el.attrs.colorFilter = String(a.value ?? a.startValue ?? '')
  } else if (type === 'text') {
    const v = String(a.value ?? a.startValue ?? '')
    el.attrs.text = v
    el.attrs.title = v
  } else if (type === 'icon') {
    const v = String(a.value ?? a.startValue ?? '')
    el.attrs.icon = v
    el.attrs.url = v
  }
}

type TimedTransitionItem = TimedItem & { attrs: Record<string, string> }

type NestedTimeline = {
  /** 该过渡所属组件实例的路径（顶层实例 id，逐层用 / 拼接）。 */
  path: string
  start: number
  items: TimedTransitionItem[]
  targets: Map<string, Elem>
  originals: Map<Elem, Record<string, string>>
  playedSounds: Set<number>
}

function timedTransitionItems(raw: Record<string, string>[]): TimedTransitionItem[] {
  return raw.map((it) => ({
    attrs: it,
    time: num(it.time, 0),
    duration: num(it.duration, 0),
    repeat: num(it.repeat, 0),
    yoyo: it.yoyo === 'true',
    ease: easeFn(it.ease),
  }))
}

function transitionTargets(comp: Comp, items: TimedTransitionItem[]): Map<string, Elem> {
  const out = new Map<string, Elem>()
  for (const it of items) {
    const key = it.attrs.target
    if (!key) continue
    const el =
      comp.elements.find((e) => e.depth === 1 && (e.id === key || e.name === key)) ??
      comp.elements.find((e) => e.id === key || e.name === key)
    if (el) out.set(key, el)
  }
  return out
}

/** 递归展开 Transition 动作：返回这条过渡（含所有后代）的最晚结束帧。 */
async function buildNestedTimelines(
  comp: Comp,
  transition: TransitionInfo,
  path: string,
  start: number,
  depth: number,
  out: NestedTimeline[],
): Promise<number> {
  if (depth > 8) return start
  const items = timedTransitionItems(transition.items ?? [])
  if (!items.length) return start
  const targets = transitionTargets(comp, items)
  const hasSound = items.some((it) => (it.attrs.type ?? '').toLowerCase() === 'sound')
  let end = start + Math.max(...items.map((it) => it.time + itemSpan(it)), 1)
  if (targets.size || hasSound) {
    out.push({
      path,
      start,
      items,
      targets,
      originals: new Map([...targets.values()].map((e) => [e, { ...e.attrs }])),
      playedSounds: new Set(),
    })
  }
  for (const it of items) {
    if ((it.attrs.type ?? '').toLowerCase() !== 'transition') continue
    const key = it.attrs.target
    if (!key) continue
    const el = targets.get(key) ?? comp.elements.find((e) => e.id === key || e.name === key)
    if (!el || el.kind !== 'component') continue
    const tname = String(it.attrs.value ?? it.attrs.transition ?? it.attrs.transitionName ?? '').trim()
    if (!tname) continue
    const child = await childCompFor(el)
    const ct = child?.transitions?.find((x) => x.name === tname)
    if (!child || !ct?.items?.length) continue
    const childId = String(el.attrs.id ?? el.attrs.name ?? '')
    if (!childId) continue
    const childPath = path ? `${path}/${childId}` : childId
    const childEnd = await buildNestedTimelines(
      child,
      ct,
      childPath,
      start + it.time,
      depth + 1,
      out,
    )
    end = Math.max(end, childEnd)
  }
  return end
}

/** 官方 autoPlay 的 times 语义（1 = 一次，-1 = 无限）→ 预览的 repeat 语义（0 = 一次）。 */
function autoRepeatCount(t: TransitionInfo): number {
  const n = t.autoPlayTimes ?? t.autoPlayRepeat ?? 1
  if (n < 0) return -1
  return Math.max(0, n - 1)
}

async function playTransition(t: TransitionInfo, repeat = 0) {
  stopTransition(false)
  const gen = ++transitionGen
  const comp = props.comp
  if (!comp || !t.items?.length) return
  const fps = transitionFps(t.fps)
  if (t.items.some((i) => (i.type ?? '').toLowerCase() === 'sound')) await ensurePkgMap()

  const hasSound = t.items.some((i) => (i.type ?? '').toLowerCase() === 'sound')
  const targets = new Map<string, Elem>()
  for (const item of t.items) {
    const key = item.target
    if (!key) continue
    const el =
      comp.elements.find((e) => e.depth === 1 && (e.id === key || e.name === key)) ??
      comp.elements.find((e) => e.id === key || e.name === key)
    if (el) targets.set(key, el)
  }
  if (!targets.size && !hasSound) return
  if (canvas.value) canvas.value.dataset.transition = `${t.name}:${targets.size}`

  transitionOriginal = [...targets.values()].map((el) => [el, { ...el.attrs }])
  const items: (TimedItem & { attrs: Record<string, string> })[] = t.items.map((item) => ({
    attrs: item,
    time: num(item.time, 0),
    duration: num(item.duration, 0),
    repeat: num(item.repeat, 0),
    yoyo: item.yoyo === 'true',
    ease: easeFn(item.ease),
  }))
  if (canvas.value) {
    const acts = [...new Set(items.map((it) => (it.attrs.type ?? '').toLowerCase()).filter(Boolean))]
    canvas.value.dataset.transitionActions = acts.sort().join(',')
  }
  let end = Math.max(...items.map((item) => item.time + itemSpan(item)), 1)
  // 过渡级重复：0 = 一次，n = 再播 n 次，-1 = 一直播（autoPlayRepeat 同义）。
  let total = repeat < 0 ? Infinity : end * (repeat + 1)
  const nestedTimelines: NestedTimeline[] = []
  let nestedPending = 0
  // 子组件定义异步取；外层先按已知时长跑，子过渡加载完再并入同一时钟。
  // 加载期间用 nestedPending 保持 RAF 存活，避免 0 时长的 Transition 动作提前收尾。
  for (const item of items) {
    if ((item.attrs.type ?? '').toLowerCase() !== 'transition') continue
    const key = item.attrs.target
    if (!key) continue
    const root = targets.get(key)
    if (!root) continue
    const tname = String(item.attrs.value ?? item.attrs.transition ?? item.attrs.transitionName ?? '').trim()
    if (!tname) continue
    nestedPending++
    void (async () => {
      try {
        const child = await childCompFor(root)
        if (gen !== transitionGen) return
        const ct = child?.transitions?.find((x) => x.name === tname)
        if (!child || !ct?.items?.length) return
        const rootId = String(root.attrs.id ?? root.attrs.name ?? '')
        if (!rootId) return
        const nestedEnd = await buildNestedTimelines(
          child,
          ct,
          rootId,
          item.time,
          1,
          nestedTimelines,
        )
        if (gen !== transitionGen) return
        if (nestedEnd > end) {
          end = nestedEnd
          total = repeat < 0 ? Infinity : end * (repeat + 1)
        }
        if (canvas.value) {
          canvas.value.dataset.transitionNested = String(nestedTimelines.length)
        }
      } finally {
        nestedPending--
      }
    })()
  }
  const started = performance.now()
  let playedCycle = -1
  const playedSounds = new Set<number>()

  const playSound = (raw: string, volume: number) => {
    const ui = raw.startsWith('ui://') ? parseUiUrl(raw) : null
    const url = ui ? assetUrl(ui.pkg, ui.id) : raw ? assetUrl(props.pkg, raw) : null
    if (!url) return
    const audio = new Audio(url)
    audio.volume = Math.max(0, Math.min(1, volume))
    transitionAudios.push(audio)
    void audio.play().catch(() => {})
    if (canvas.value) {
      const n = Number(canvas.value.dataset.transitionSound ?? '0') + 1
      canvas.value.dataset.transitionSound = String(n)
    }
  }

  const tick = () => {
    // XML 的帧按过渡自己的 fps 折算，不再假定 60fps（否则 24fps 的过渡会快 2.5 倍）。
    const raw = ((performance.now() - started) / 1000) * fps
    const frame = transitionFrame(raw, end, total)
    const cycle = end > 0 && Number.isFinite(end) ? Math.floor(raw / end) : 0
    // 最后一帧 raw>=total 时不再开启新一轮，否则 0 时长的 Sound 会被重放一次。
    if (raw < total && cycle !== playedCycle) {
      playedCycle = cycle
      playedSounds.clear()
    }
    for (const [key, el] of targets) {
      const original = transitionOriginal.find(([e]) => e === el)?.[1]
      for (const item of items) {
        const a = item.attrs
        if (!a.target || a.target !== key) continue
        const p = itemProgress(item, frame)
        if (p === null) continue
        applyTransitionItem(el, a, original, p, frame - item.time, fps)
      }
    }
    for (const n of nestedTimelines) nestedOverrideMap.delete(n.path)
    for (const n of nestedTimelines) {
      const local = frame - n.start
      if (local < 0) continue
      const overrides: Record<string, Record<string, string>> = {}
      for (const [key, cel] of n.targets) {
        const orig = n.originals.get(cel)
        if (!orig) continue
        const copy: Elem = { ...cel, attrs: { ...cel.attrs } }
        for (const it of n.items) {
          if (it.attrs.target !== key) continue
          const p = itemProgress(it, local)
          if (p === null) continue
          applyTransitionItem(copy, it.attrs, orig, p, local - it.time, fps)
        }
        const diff: Record<string, string> = {}
        for (const k of Object.keys(copy.attrs)) {
          if (copy.attrs[k] !== orig[k]) diff[k] = copy.attrs[k]
        }
        if (Object.keys(diff).length) overrides[key] = diff
      }
      nestedOverrideMap.set(n.path, overrides)
    }
    for (const n of nestedTimelines) {
      const local = frame - n.start
      if (local < 0) continue
      for (let i = 0; i < n.items.length; i++) {
        const a = n.items[i].attrs
        if ((a.type ?? '').toLowerCase() !== 'sound' || n.playedSounds.has(i)) continue
        if (local < n.items[i].time) continue
        n.playedSounds.add(i)
        playSound(String(a.sound ?? a.value ?? a.url ?? ''), num(a.volume, 1))
      }
    }
    for (let i = 0; i < items.length; i++) {
      const a = items[i].attrs
      if ((a.type ?? '').toLowerCase() !== 'sound' || frame < items[i].time) continue
      if (playedSounds.has(i)) continue
      playedSounds.add(i)
      playSound(String(a.sound ?? a.value ?? a.url ?? ''), num(a.volume, 1))
    }
    void renderOnce()
    if (raw < total || nestedPending > 0) transitionRaf = requestAnimationFrame(tick)
    else transitionRaf = 0
  }
  transitionRaf = requestAnimationFrame(tick)
}

type FreezePre = { name: string; at: number }

/** 过渡的目标元素：先按根级 id/name，再退回任意深度。 */
function transitionTargetsOf(comp: Comp, tr: TransitionInfo): Map<string, Elem> {
  const out = new Map<string, Elem>()
  for (const item of tr.items ?? []) {
    const key = item.target
    if (!key) continue
    const el =
      comp.elements.find((e) => e.depth === 1 && (e.id === key || e.name === key)) ??
      comp.elements.find((e) => e.id === key || e.name === key)
    if (el) out.set(key, el)
  }
  return out
}

/**
 * 把一条过渡在 `atSeconds` 的属性套到元素上（不渲染）。
 * `base` 取套用前的 attrs：`-` 占位和缺省值都从它来；originals 只在第一次见该元素时记录，
 * 供 stopTransition 恢复（pre + 主过渡叠在一起也只回到最初状态）。
 */
function applyTransitionAt(comp: Comp, tr: TransitionInfo, atSeconds: number): number {
  const targets = transitionTargetsOf(comp, tr)
  if (!targets.size) return 0
  const base = new Map([...targets.values()].map((el) => [el, { ...el.attrs }]))
  for (const el of targets.values()) {
    if (!transitionOriginal.some(([e]) => e === el)) {
      transitionOriginal.push([el, { ...el.attrs }])
    }
  }
  const fps = transitionFps(tr.fps)
  const items = timedTransitionItems(tr.items ?? [])
  const end = Math.max(...items.map((it) => it.time + itemSpan(it)), 1)
  // 官方 PlayTransition 一次只播一轮：t ≥ 总时长应停在末帧，不能按循环回绕到 0。
  // （item 自己 repeat=-1 时 end=Infinity，transitionFrame 会原样返回 raw。）
  const frame = transitionFrame(secondsToFrames(atSeconds, tr.fps), end, end)
  for (const [key, el] of targets) {
    for (const item of items) {
      const a = item.attrs
      if (!a.target || a.target !== key) continue
      const p = itemProgress(item, frame)
      if (p === null) continue
      applyTransitionItem(el, a, base.get(el), p, frame - item.time, fps)
    }
  }
  return targets.size
}

/**
 * 把一条过渡定格在 `atSeconds`：只算目标元素的临时 attrs、单次渲染，不启动 RAF。
 * 官方运行时 oracle 用 `?runtime=1&trans=<name>&at=<秒>` 对照同一时刻的 TestView 画面。
 * `pre` 先按它的结束态铺一遍（hide 前先 show）：官方 TestView 一次只能播一条过渡，
 * 插件先播 pre、再播主过渡；查看器按同样顺序叠两条的 attrs。
 */
async function freezeTransition(t: TransitionInfo, atSeconds: number, pre?: FreezePre) {
  stopTransition(false)
  const comp = props.comp
  if (!comp || !t.items?.length) return
  if (pre) {
    const pt = comp.transitions?.find((x) => x.name === pre.name)
    if (pt?.items?.length) applyTransitionAt(comp, pt, pre.at)
  }
  const n = applyTransitionAt(comp, t, atSeconds)
  if (!n) return
  if (canvas.value) {
    canvas.value.dataset.transition = `${t.name}:${n}`
    canvas.value.dataset.transitionAt = String(atSeconds)
    if (pre) canvas.value.dataset.transitionPre = `${pre.name}:${pre.at}`
  }
  try {
    await renderOnce()
  } catch (err) {
    // 首次显示嵌套组件要加载资源；失败时留个痕，别让 capture 静默拿旧帧。
    if (canvas.value) canvas.value.dataset.freezeErr = String(err)
  }
}

function stopMovieclipPlayback() {
  if (mcRaf) cancelAnimationFrame(mcRaf)
  mcRaf = 0
}

/**
 * 运行时 movieclip 播放：按 .jta delay 逐帧重绘（30fps 节流）。
 * `?flat=1` / `mcTime` / `mc=name:frame` 下定格，不启动循环；设计视图画第 0 帧。
 */
function startMovieclipPlayback() {
  stopMovieclipPlayback()
  if (!runtimeMode || flatMode || mcTimeMs !== null || mcFrameMap.size) return
  if (
    !props.comp?.elements.some(
      (e) =>
        e.kind === 'movieclip' && e.attrs.playing !== 'false' && e.attrs.frame === undefined,
    )
  )
    return
  const step = (ts: number) => {
    mcRaf = 0
    if (!runtimeMode || flatMode || mcTimeMs !== null || mcFrameMap.size || transitionRaf) return
    if (ts - mcLastRender < 1000 / 30) {
      mcRaf = requestAnimationFrame(step)
      return
    }
    mcLastRender = ts
    void renderOnce().finally(() => {
      if (!runtimeMode || flatMode || mcTimeMs !== null || mcFrameMap.size || transitionRaf) return
      mcRaf = requestAnimationFrame(step)
    })
  }
  mcRaf = requestAnimationFrame(step)
}

function stopSkeletonPlayback() {
  if (skeletonRaf) cancelAnimationFrame(skeletonRaf)
  skeletonRaf = 0
}

/**
 * 运行时 Spine / DragonBones 播放：只在 `playing="true"` 且 runtime 模式启用，
 * 30fps 节流重绘；`?spineTime` / `?dragonTime` 定格时不动画。
 */
function startSkeletonPlayback() {
  stopSkeletonPlayback()
  if (!runtimeMode || flatMode || !skeletonActive) return
  if (new URLSearchParams(location.search).has('spineTime')) return
  if (new URLSearchParams(location.search).has('dragonTime')) return
  const step = (ts: number) => {
    skeletonRaf = 0
    if (!runtimeMode || flatMode || !skeletonActive) return
    if (ts - skeletonLastRender < 1000 / 30) {
      skeletonRaf = requestAnimationFrame(step)
      return
    }
    skeletonLastRender = ts
    void renderOnce().finally(() => {
      if (!runtimeMode || flatMode || !skeletonActive) return
      skeletonRaf = requestAnimationFrame(step)
    })
  }
  skeletonRaf = requestAnimationFrame(step)
}

function collapseAllTrees() {
  for (const [key, meta] of treeMeta) {
    for (let i = 0; i < meta.levels.length; i++) {
      if ((meta.levels[i + 1] ?? -1) > meta.levels[i]) collapsedTree.add(`${key}:${i}`)
    }
  }
  void render()
}

/** 展开目标行（index）的所有祖先，供 Locate Current Document / Show In Library 使用。 */
function expandTreeTo(index: number): boolean {
  let changed = false
  for (const [key, meta] of treeMeta) {
    if (index < 0 || index >= meta.parents.length) continue
    let p = meta.parents[index]
    while (p >= 0) {
      if (collapsedTree.delete(`${key}:${p}`)) changed = true
      p = meta.parents[p]
    }
  }
  if (changed) void render()
  return true
}

function expandAllTrees(): boolean {
  const had = collapsedTree.size > 0
  collapsedTree.clear()
  if (had) void render()
  return true
}

function setListItems(name: string, items: Record<string, string>[]): boolean {
  listRuntimeItems.set(`${props.pkg}/${props.comp?.file ?? ''}:${name}`, items.map((x) => ({ ...x })))
  void render()
  return true
}

/** 清空外部注入的 List/ComboBox 运行时数据（回到 XML 定义/默认值）。 */
function clearRuntimeData(): boolean {
  listRuntimeItems.clear()
  comboItemsOverrides.clear()
  comboTitleOverrides.clear()
  void render()
  return true
}

function findInput(name: string): SceneItem | null {
  const direct = scene.find(
    (s) =>
      s.kind === 'component' &&
      (s.name === name || s.id === name) &&
      isInputSource(s.source),
  )
  if (direct) return direct
  // 复合输入控件（FontSizeInput / FontInput）本身不是 Input/ 源，
  // 真正可编辑的是它内部的 NumericInput/ResourceInput。
  const hostAt = scene.findIndex(
    (s) => s.kind === 'component' && (s.name === name || s.id === name),
  )
  if (hostAt < 0) return null
  const depth = Number(scene[hostAt].depth ?? 0)
  for (let i = hostAt + 1; i < scene.length; i++) {
    const s = scene[i]
    if (Number(s.depth ?? 0) <= depth) break
    if (s.kind === 'component' && isInputSource(s.source)) return s
  }
  return null
}

/** 设置输入控件实例（按实例名或 id）的运行时文本；供官方对话框预填/读取。 */
function setInput(name: string, value: string): boolean {
  const s = findInput(name)
  if (!s) return false
  textInputValues.set(s.id, value)
  if (inputFocus.value?.id === s.id) inputFocus.value.value = value
  void render()
  return true
}

function getInput(name: string): string {
  const s = findInput(name)
  return s ? (textInputValues.get(s.id) ?? '') : ''
}

/** 覆盖文本对象的显示文本（搜索结果计数、日志等）。 */
function setText(name: string, value: string): boolean {
  const s = scene.find(
    (x) => (x.kind === 'text' || x.kind === 'richtext') && (x.name === name || x.id === name),
  )
  if (!s) return false
  textOverrides.set(s.id || s.name, value)
  void render()
  return true
}

/** 给没有 XML <item> 的 ComboBox 注入运行时选项（如 ProjectSettings 的项目类型）。 */
function setComboBoxItems(name: string, items: string[]): boolean {
  const s = scene.find((x) => x.kind === 'component' && (x.name === name || x.id === name))
  if (!s) return false
  comboItemsOverrides.set(s.id || s.name, [...items])
  void render()
  return true
}

/** 读取 ComboBox 当前显示项（运行时选择后的覆盖值）。 */
function getComboTitle(name: string): string {
  const s = scene.find((x) => x.kind === 'component' && (x.name === name || x.id === name))
  return String(s?.comboSelected ?? '')
}

/** 设置 ComboBox 实例的当前选中项标题（运行时下拉选择后写回）。 */
function setComboTitle(name: string, value: string): boolean {
  const s = scene.find((x) => x.kind === 'component' && (x.name === name || x.id === name))
  if (!s) return false
  comboTitleOverrides.set(s.id || s.name, value)
  void render()
  return true
}

/** 覆盖组件实例的 title（官方 BasicPropsPanel 的名称框等）。 */
function setComponentTitle(name: string, value: string): boolean {
  const s = scene.find((x) => x.kind === 'component' && (x.name === name || x.id === name))
  if (!s) return false
  componentTitleOverrides.set(s.id, value)
  void render()
  return true
}

/** 设置任意组件实例（按 name/id）的子控制器页；供官方 BasicPropsPanel 复选框等使用。 */
function setComponentPage(name: string, ctrl: string, page: string): boolean {
  const s = scene.find(
    (x) => x.kind === 'component' && (x.name === name || x.id === name),
  )
  if (!s) return false
  const cur = componentPageOverrides.get(s.id) ?? {}
  componentPageOverrides.set(s.id, { ...cur, [ctrl]: page })
  void render()
  return true
}

/** 客户端坐标 → 设计坐标（拖放/截图脚本用）。 */
function toSceneAt(clientX: number, clientY: number) {
  return toScene({ clientX, clientY })
}

/** 设计坐标 → 客户端坐标；面板被缩放/根级 relation 撑高时也能精确落点。 */
function toClientAt(x: number, y: number) {
  const cv = canvas.value
  if (!cv) return null
  const r = cv.getBoundingClientRect()
  const sx = r.width / Math.max(1e-6, rootCanvasW)
  const sy = r.height / Math.max(1e-6, rootCanvasH)
  return { x: r.left + x * sx, y: r.top + y * sy, sx, sy }
}

/** 客户端坐标下的场景项（含 listIndex/tooltip/source）。 */
function hitAt(clientX: number, clientY: number): SceneItem | null {
  const p = toSceneAt(clientX, clientY)
  if (!p) return null
  const idx = hitIndex(scene, p.x, p.y)
  return idx >= 0 ? scene[idx] : null
}

function getScene(): SceneItem[] {
  return scene
}

function canvasToClient(x: number, y: number): { x: number; y: number } | null {
  const cv = canvas.value
  if (!cv) return null
  const r = cv.getBoundingClientRect()
  if (!r.width || !r.height) return null
  return { x: r.left + (x / cv.width) * r.width, y: r.top + (y / cv.height) * r.height }
}

/** 右键菜单用：命中顶点/最近边（边返回局部坐标插入点）。 */
function polygonHitAt(
  clientX: number,
  clientY: number,
): { kind: 'vertex'; index: number } | { kind: 'edge'; index: number; point: { x: number; y: number }; near: boolean } | null {
  const p = toSceneAt(clientX, clientY)
  if (!p) return null
  const vi = polygonVertexHit(p.x, p.y)
  if (vi !== null) return { kind: 'vertex', index: vi }
  const edge = polygonEdgeHit(p.x, p.y)
  return edge ? { kind: 'edge', index: edge.index, point: edge.point, near: edge.near } : null
}

/** 顶点在客户端坐标里的位置（冒烟脚本拖拽用）。 */
function polygonVerticesClient(): { x: number; y: number }[] {
  const info = polygonOverlay()
  if (!info) return []
  return info.vertices.map((v) => canvasToClient(v.x, v.y) ?? v)
}

function polygonInfo(): {
  id: string
  type: 'polygon' | 'regular'
  index: number
  locked: boolean
  points: number[]
  distances: number[]
  sides: number
  vertices: { x: number; y: number }[]
} | null {
  const base = polygonScene()
  const info = polygonOverlay()
  if (!base || !info) return null
  return {
    id: base.item.id,
    type: base.poly.type,
    index: info.index,
    locked: info.locked,
    points: base.poly.points.slice(),
    distances: base.poly.distances.slice(),
    sides: base.poly.sides,
    vertices: polygonVerticesClient(),
  }
}

function listScroll(): [string, number][] {
  return [...scrollOffsets.entries()]
}

/** 把名为 name 的 List 滚到 offset（Show In Library / Locate Current Document 用）。 */
function scrollListTo(name: string, offset: number): boolean {
  const target = [...listRects].reverse().find((r) => r.key.endsWith(`:${name}`))
  if (!target) return false
  const max = Math.max(0, target.contentH - target.viewH)
  const next = Math.max(0, Math.min(max, offset))
  scrollOffsets.set(target.key, next)
  void render()
  return true
}

/**
 * 把组件坐标系里的矩形抓成 PNG data URL。
 * 画布像素 = 组件坐标 × zoom × devicePixelRatio；用 el.width / rootCanvasW 反推，避免依赖
 * props.zoom（浮窗/停靠态共用）。Convert To Bitmap 用它把选中内容变成图片资源。
 */
function captureRect(x: number, y: number, w: number, h: number): string | null {
  const el = canvas.value
  if (!el || !el.dataset.rendered || !(w > 0) || !(h > 0)) return null
  const sx = el.width / Math.max(1e-6, rootCanvasW)
  const sy = el.height / Math.max(1e-6, rootCanvasH)
  const out = document.createElement('canvas')
  out.width = Math.max(1, Math.round(w * sx))
  out.height = Math.max(1, Math.round(h * sy))
  const ctx = out.getContext('2d')
  if (!ctx) return null
  ctx.drawImage(el, x * sx, y * sy, w * sx, h * sy, 0, 0, out.width, out.height)
  return out.toDataURL('image/png')
}

function scrollBarRects(): ScrollBarRect[] {
  return scrollBars.map((b) => ({ ...b }))
}

defineExpose({
  playTransition,
  stopTransition,
  freezeTransition,
  setListItems,
  clearRuntimeData,
  collapseAllTrees,
  expandTreeTo,
  expandAllTrees,
  setInput,
  getInput,
  focusInput,
  focusInputByName,
  setComboTitle,
  setComboBoxItems,
  getComboTitle,
  setComponentPage,
  setComponentTitle,
  setText,
  toSceneAt,
  toClientAt,
  hitAt,
  getScene,
  polygonHitAt,
  polygonVerticesClient,
  polygonInfo,
  listScroll,
  scrollListTo,
  captureRect,
  scrollBarRects,
})

async function renderOnce() {
  const el = canvas.value
  const box = wrap.value
  if (!el || !box || !props.comp) return
  const seq = ++renderSeq
  pixiOps = []
  pixiUnsupported = null
  const compKey = `${props.pkg}|${props.comp.file ?? ''}`
  if (compKey !== mcCompKey) {
    mcCompKey = compKey
    mcStart = performance.now()
    mcLastRender = 0
  }
  const [w0, h0] = size(props.comp.size)
  // 根级 relation 会改组件自身尺寸（见 rootCanvasSize），画布必须按同一份尺寸建。
  const flatNow = new URLSearchParams(location.search).has('flat')
  const pagesNow = new Map<string, string>()
  for (const c of props.comp.controllers ?? []) {
    const name = String(c.name ?? '')
    // URL / props 指定的页优先；其次是运行时点击 selectionController 页签产生的覆盖。
    const override = props.pages?.[name] ?? runtimePages.get(name)
    pagesNow.set(
      name,
      override ?? (flatNow ? firstPage(c) : String(c.selected ?? '')),
    )
  }
  const rootSize = await rootCanvasSize(
    props.pkg ?? props.comp.package ?? '',
    props.comp.component ?? props.comp.file ?? '',
    pagesNow,
    w0,
    h0,
  )
  const w = rootSize.w
  const h = rootSize.h
  const cw = Math.max(w, 1)
  const ch = Math.max(h, 1)
  rootCanvasW = cw
  rootCanvasH = ch
  const qs = new URLSearchParams(location.search)
  const noZoom = qs.has('scale')
  const zoomParam = Number(qs.get('zoom') || 0)
  const baseZ = zoomParam > 0 ? zoomParam : noZoom ? 1 : Math.min((box.clientWidth - 16) / cw, 300 / ch, 1)
  const z = baseZ * (props.zoom && props.zoom > 0 ? props.zoom : 1)
  zoom.value = z
  const dpr = window.devicePixelRatio || 1
  el.width = Math.round(cw * z * dpr)
  el.height = Math.round(ch * z * dpr)
  el.style.width = `${Math.round(cw * z)}px`
  el.style.height = `${Math.round(ch * z)}px`
  const ctx = el.getContext('2d')
  if (!ctx) return
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, cw * z, ch * z)

  // 棋盘底（?flat=1 或 popup 的 transparent 时留透明）
  const params = new URLSearchParams(location.search)
  const flat = params.has('flat') || props.transparent
  const bg = params.get('bg')
  if (bg && !props.transparent) {
    ctx.save()
    ctx.fillStyle = '#' + bg
    ctx.fillRect(0, 0, cw * z, ch * z)
    ctx.restore()
  } else if (!flat) {
    const step = 8
    for (let yy = 0; yy < ch * z; yy += step) {
      for (let xx = 0; xx < cw * z; xx += step) {
        ctx.fillStyle = ((xx / step + yy / step) | 0) % 2 ? '#232326' : '#1e1e21'
        ctx.fillRect(xx, yy, step, step)
      }
    }
  }

  ctx.save()
  ctx.scale(z, z)
  flatMode = flat
  designMode = flat
  runtimeMode = qs.get('runtime') === '1'
  listRuntimeCounts = new Map()
  for (const part of (qs.get('listItems') ?? '').split(',')) {
    const [name, raw] = part.split(':')
    const n = Number(raw)
    if (name && Number.isFinite(n) && n >= 0) listRuntimeCounts.set(name.trim(), Math.floor(n))
  }
  mcFrameMap = new Map()
  for (const part of (qs.get('mc') ?? '').split(',')) {
    const [name, raw] = part.split(':')
    const n = Number(raw)
    if (name && Number.isFinite(n) && n >= 0) mcFrameMap.set(name.trim(), Math.floor(n))
  }
  const mt = qs.get('mcTime')
  mcTimeMs = mt !== null && Number.isFinite(Number(mt)) ? Math.max(0, Number(mt)) : null
  setAtlasRuntimeMode(runtimeMode)
  unsupportedCount = 0
  resetAtlasStats()
  await ensureAtlas()
  if (seq !== renderSeq) {
    ctx.restore()
    return
  }
  missing.value = 0
  scene = []
  listRects = []
  scrollBars = []
  skeletonActive = false
  if (compKey !== animCompKey) {
    animCompKey = compKey
    animStart = performance.now()
  }
  // 根组件也用 prepareChild：根层元素同样可能带扩展实例（如 FrameValuePropsPanel
  // 里 NumericInput 上的 <Label title="100000"/>），扩展属性要作用到子组件的 text。
  const rootPages = new Map(Object.entries(props.pages ?? {}))
  const rootItems = await prepareChild(props.comp, cw, ch, rootPages, null)
  for (const item of rootItems) {
    if (seq !== renderSeq) {
      ctx.restore()
      return
    }
    const rootPath = String(item.el.attrs.id ?? item.el.attrs.name ?? '')
    await drawElement(ctx, item.el, seq, props.pkg, [], item.ext, rootPath)
  }
  ctx.restore()
  if (seq !== renderSeq) return
  el.dataset.rendered = String(Date.now())
  el.dataset.key = `${props.pkg}/${props.comp?.component ?? ''}`
  el.dataset.pages = JSON.stringify(props.pages ?? {})
  el.dataset.sceneCount = String(scene.length)
  ;(window as any).__reaScene = scene
  ;(el as any).__scene = scene
  ;(el as any).__listScroll = () => [...scrollOffsets.entries()]
  ;(el as any).__textInputs = () => [...textInputValues.entries()]
  ;(el as any).__scrollBars = scrollBars.map((b) => ({ ...b }))
  ;(window as any).__reaHitTest = (px: number, py: number) => hitTest(scene, px, py)
  ;(window as any).__reaListRects = listRects
  ;(window as any).__reaListScroll = () => [...scrollOffsets.entries()]
  ;(window as any).__reaTextInputs = () => [...textInputValues.entries()]
  ;(window as any).__reaHitTestCss = (clientX: number, clientY: number) => {
    const cv = canvas.value
    if (!cv) return null
    const r = cv.getBoundingClientRect()
    if (!r.width || !r.height) return null
    return hitTest(
      scene,
      ((clientX - r.left) * cv.width) / r.width,
      ((clientY - r.top) * cv.height) / r.height,
    )
  }
  el.dataset.unsupported = String(unsupportedCount)
  const atlasFallback = atlasStats.noSize + atlasStats.missingGlyph + atlasStats.notLoaded
  el.dataset.atlasText = String(atlasStats.drawn)
  el.dataset.atlasHit = String(atlasStats.hit)
  el.dataset.atlasFallback = String(atlasFallback)
  el.dataset.atlasFallbackNoSize = String(atlasStats.noSize)
  el.dataset.atlasFallbackMissingGlyph = String(atlasStats.missingGlyph)
  el.dataset.atlasFallbackNotLoaded = String(atlasStats.notLoaded)
  el.dataset.atlasFallbackRate = `${atlasStats.drawn ? ((atlasFallback / atlasStats.drawn) * 100).toFixed(2) : '0.00'}%`
  el.dataset.atlasFallbackGlyphs = JSON.stringify([...atlasStats.missingGlyphs].sort())
  el.dataset.atlasMissingKey = [...atlasStats.missingKeys].sort().join(',')
  el.dataset.atlasTextKeys = [...atlasStats.textKeys].sort().join(',')
  if (pixiMode) {
    // 空 plan 是合法的（组件本来就没有可见内容/全是alpha=0）；只有录制到未覆盖
    // 类型或失败原因时才整体回退 Canvas2D。
    const reason = pixiUnsupported
    if (reason) {
      hidePixi()
      el.style.opacity = ''
      el.dataset.renderer = 'canvas'
      pixiState.value = { ok: false, reason }
    } else {
      const deviceScale = el.width / Math.max(1e-6, cw * z)
      const background: PixiBackground = bg
        ? { kind: 'color', color: `#${bg}` }
        : flat
          ? { kind: 'transparent' }
          : { kind: 'checker', square: 8 * deviceScale, dark: '#1e1e21', light: '#232326' }
      const plan: PixiPlan = {
        width: el.width,
        height: el.height,
        cssWidth: el.style.width,
        cssHeight: el.style.height,
        key: `${props.pkg}/${props.comp?.component ?? ''}`,
        background,
        items: pixiOps.slice(),
      }
      const r = await renderPixi(pixiHost.value!, plan)
      if (seq !== renderSeq) return
      if (r.ok) {
        el.style.opacity = '0'
        el.dataset.renderer = 'pixi'
        pixiState.value = { ok: true }
      } else {
        hidePixi()
        el.style.opacity = ''
        el.dataset.renderer = 'canvas'
        pixiState.value = { ok: false, reason: r.reason }
      }
    }
  }
  drawOverlay()
  emit('rendered', { key: `${props.pkg}/${props.comp?.component ?? ''}` })
  if (traceOn()) (window as any).__trace = (window as any).__trace ?? []
}

let observer: ResizeObserver | null = null
onMounted(() => {
  // 运行时 list 数据预览（模拟代码 AddItem）：items 是 item 的属性数组，
  // 如 [{title:'A', icon:'ui://...'}]；仅运行态生效，不是游戏数据绑定。
  const listKey = (name: string) => `${props.pkg}/${props.comp?.file ?? ''}:${name}`
  ;(window as any).__reaSetListItems = (name: string, items: Record<string, string>[]) => {
    listRuntimeItems.set(listKey(name), items.map((x) => ({ ...x })))
    render()
  }
  ;(window as any).__reaClearListItems = (name: string) => {
    listRuntimeItems.delete(listKey(name))
    render()
  }
  observer = new ResizeObserver(() => render())
  if (wrap.value) observer.observe(wrap.value)
  render()
})
onBeforeUnmount(() => {
  stopMovieclipPlayback()
  stopSkeletonPlayback()
  stopTransition(false)
  observer?.disconnect()
  void destroyPixi()
})
watch(
  () => [props.comp, props.project, props.branch ?? '', props.pkg, JSON.stringify(props.pages ?? {})],
  () => {
    runtimePages.clear()
    render()
  },
)
watch(() => props.selectedIds, () => drawOverlay())
watch(
  () => [props.polygonEdit?.id ?? '', props.polygonEdit?.index ?? 0, !!props.polygonEdit?.locked],
  () => drawOverlay(),
)
watch(
  () => [props.showGrid, props.gridSize, props.gridColor],
  () => drawOverlay(),
)
watch(() => props.zoom, () => { void render() })
</script>

<template>
  <div ref="wrap" class="preview" :class="{ flat }">
    <div ref="pixiHost" class="canvas-box">
      <canvas
        ref="canvas"
        tabindex="0"
        @keydown.tab.prevent.stop="focusInput($event.shiftKey ? -1 : 1)"
        @pointerdown="onPointerDown"
        @pointermove="onPointerMove"
        @pointerup="onPointerUp"
        @pointercancel="onPointerUp"
        @pointerleave="onPointerLeave"
        @dblclick="onDblClick"
        @wheel.prevent="onWheel"
      />
      <canvas ref="overlay" class="overlay" />
      <textarea
        v-if="inputFocus && inputFocus.multiline"
        ref="inputEl"
        v-model="inputFocus.value"
        class="stage-input multiline"
        :style="inputStyle"
        spellcheck="false"
        @input="onTextInput"
        @blur="closeTextInput"
        @keydown.escape.stop.prevent="cancelTextInput"
        @keydown.tab.prevent.stop="focusInput($event.shiftKey ? -1 : 1)"
      />
      <input
        v-else-if="inputFocus"
        ref="inputEl"
        v-model="inputFocus.value"
        class="stage-input"
        :style="inputStyle"
        @input="onTextInput"
        @blur="closeTextInput"
        @keydown.enter.stop.prevent="commitTextInput"
        @keydown.escape.stop.prevent="cancelTextInput"
        @keydown.tab.prevent.stop="focusInput($event.shiftKey ? -1 : 1)"
      />
    </div>
    <div v-if="pixiMode" class="pixi-note" :class="{ ok: pixiState?.ok }">
      {{
        pixiState?.ok
          ? 'Pixi 渲染（实验：图片/文字/图形/组件/list）'
          : `Pixi 未覆盖：${pixiState?.reason ?? '初始化中'}（回退 Canvas2D）`
      }}
    </div>
    <div class="preview-meta">
      <span v-if="comp">{{ comp.size }} · zoom {{ (zoom * 100).toFixed(0) }}%</span>
      <span v-if="missing">· {{ missing }} 张图片缺失</span>
    </div>
  </div>
</template>

<style scoped>
.preview.flat {
  background: transparent !important;
}

.preview {
  padding: 8px;
  background: #1a1a1c;
  border-bottom: 1px solid var(--line);
  min-height: 80px;
  text-align: center;
  overflow: auto;
  max-height: 340px;
}
.canvas-box {
  position: relative;
  display: inline-block;
  line-height: 0;
}

.canvas-box > canvas:first-child {
  display: block;
  image-rendering: pixelated;
  box-shadow: 0 0 0 1px #333338;
  touch-action: none;
}

.canvas-box .stage-input {
  position: absolute;
  box-sizing: border-box;
  z-index: 3;
  padding: 0 3px;
  border: 1px solid #3b82f6;
  outline: none;
  color: #e8e8e8;
  background: rgba(20, 20, 22, 0.92);
  font-family: Arial, sans-serif;
}
.canvas-box .stage-input.multiline {
  padding: 4px 6px;
  line-height: 1.35;
  resize: none;
  white-space: pre-wrap;
  overflow: auto;
}
.canvas-box .overlay {
  position: absolute;
  left: 0;
  top: 0;
  pointer-events: none;
}
.pixi-note {
  margin-top: 4px;
  font-size: 11px;
  color: #d0a45a;
}
.pixi-note.ok {
  color: #6fbf73;
}
.preview-meta {
  margin-top: 4px;
  color: var(--dim);
  font-size: 11px;
}
</style>




