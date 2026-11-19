<script setup lang="ts">
/**
 * P4.0：官方编辑器 MainView 作为应用壳。
 *
 * 这是壳，不是完整编辑器：MainView 的 menu/toolbar 先通过命令总线接出来；
 * 业务命令的完整实现仍在 Rust / 后续 P4.1/P4.2。
 */
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  api,
  assetUrl,
  type Command,
  type CommandReport,
  type Comp,
  type Elem,
  type MovieclipEditFrame,
  type PackageBundleInfo,
  type Res,
  type TransitionInfo,
} from './api'
import { size } from './render/geometry'
import {
  defaultPolygonPoints,
  evenPoints,
  formatNumber,
  normalizeDistances,
  regularSides,
  serializeDistances,
  serializePoints,
} from './render/polygon'
import {
  boolSpec,
  colorFromInput,
  colorSpec,
  colorToInput,
  enumLabel,
  enumSpec,
  enumValueOfLabel,
  panelSpec,
  pair,
  quad,
  radioSpec,
  type BoolSpec,
  type CombinedSpec,
  type EnumSpec,
  type RadioSpec,
} from './editor/typePanels'
import Stage from './Stage.vue'

const params = new URLSearchParams(location.search)
const project = params.get('project') ?? 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const pkg = params.get('package') ?? 'Builder'
const component = params.get('component') ?? 'MainView.xml'
const showLibrary = params.get('library') !== '0'
const branchParam = params.get('branch') ?? ''
const BRANCH_KEY = `rea.branch.v1:${project}`
/** 当前活跃分支；空 = 主干。分支状态由后端按工程保存，这里负责 UI 与持久化。 */
const activeBranch = ref('')
const branchList = ref<string[]>([])
const branchBusy = ref(false)
const branchManagerOpen = ref(false)
const branchManagerError = ref('')
type LeftTab = 'library' | 'favorites' | 'search' | 'console'
type WorkspacePrefs = {
  showGrid: boolean
  snapToGrid: boolean
  gridSize: number
  gridColor: number
  leftPanel: boolean
  inspector: boolean
  timeline: boolean
  leftTab: LeftTab
  libraryWidth: number
}
const WORKSPACE_KEY = `rea.workspace.v1:${project}`
function loadWorkspacePrefs(): Partial<WorkspacePrefs> {
  try {
    const raw = localStorage.getItem(WORKSPACE_KEY)
    if (!raw) return {}
    const v = JSON.parse(raw) as Partial<WorkspacePrefs>
    return v && typeof v === 'object' ? v : {}
  } catch {
    return {}
  }
}
const workspacePrefs = loadWorkspacePrefs()
const clampedGrid = (n: unknown) => Math.max(2, Math.min(200, Math.round(Number(n) || 30)))
const showGrid = ref(workspacePrefs.showGrid === true)
const snapToGrid = ref(workspacePrefs.snapToGrid === true)
const gridSize = ref(clampedGrid(workspacePrefs.gridSize))
const gridColor = ref(Math.max(0, Math.min(100, Math.round(Number(workspacePrefs.gridColor ?? 30) || 30))))
const libraryPanelVisible = ref(showLibrary && workspacePrefs.leftPanel !== false)
const inspectorVisible = ref(workspacePrefs.inspector !== false)
const timelineVisible = ref(workspacePrefs.timeline !== false)
const leftTab = ref<LeftTab>(
  workspacePrefs.leftTab === 'favorites' ||
    workspacePrefs.leftTab === 'search' ||
    workspacePrefs.leftTab === 'console'
    ? workspacePrefs.leftTab
    : 'library',
)

const shellEl = ref<HTMLDivElement | null>(null)
const comp = ref<Comp | null>(null)
const error = ref('')
const ready = ref(false)
const lastHit = ref<unknown>(null)
const lastCommand = ref<unknown>(null)
const hits: unknown[] = []
// 官方 editor 的 MenuBar 是代码 AddItem；这里用 strings2 的顶层菜单名复刻。
// 菜单项点击只进命令总线；PopupMenu 的展开留给 P4.2 的 popup/window 层。
const MENU_LABELS = ['File', 'Edit', 'View', 'Tool', 'Help']
type MenuSpot = { x: number; y: number; w: number; h: number; label: string; command: string }
const menuSpots = ref<MenuSpot[]>([])
const lastMenu = ref<MenuSpot | null>(null)
type MenuItem = { title: string; command: string; submenu?: boolean }
type PopupState = { menu: string; x: number; y: number; items: MenuItem[] }
const MENU_ITEMS: Record<string, MenuItem[]> = {
  File: [
    { title: 'New Project', command: 'menu.file.newProject' },
    { title: 'Open Project...', command: 'menu.file.openProject' },
    { title: 'Open Recent', command: 'menu.file.openRecent', submenu: true },
    { title: 'Publish', command: 'menu.file.publish' },
    { title: 'Project Settings...', command: 'menu.file.projectSettings' },
    { title: 'New Window', command: 'menu.file.newWindow' },
    { title: 'Close Project', command: 'menu.file.closeProject' },
    { title: 'Save', command: 'menu.file.save' },
    { title: 'Save All', command: 'menu.file.saveAll' },
    { title: 'Publish Settings...', command: 'menu.file.publishSettings' },
    { title: 'Import Resource...', command: 'menu.file.import' },
    { title: 'Revert File', command: 'menu.file.revertFile' },
    { title: 'Import Package...', command: 'menu.file.importPackage' },
    { title: 'Export Package...', command: 'menu.file.exportPackage' },
    { title: 'Import Standard Package...', command: 'menu.file.importStandard' },
    { title: 'Close Window', command: 'menu.file.closeWindow' },
    { title: 'Quit', command: 'menu.file.quit' },
  ],
  Edit: [
    { title: 'Undo', command: 'menu.edit.undo' },
    { title: 'Redo', command: 'menu.edit.redo' },
    { title: 'Cut', command: 'menu.edit.cut' },
    { title: 'Copy', command: 'menu.edit.copy' },
    { title: 'Paste', command: 'menu.edit.paste' },
    { title: 'Paste In Center', command: 'menu.edit.pasteInCenter' },
    { title: 'Paste In Place', command: 'menu.edit.pasteInPlace' },
    { title: 'Preferences...', command: 'menu.edit.preferences' },
    { title: 'Delete', command: 'menu.edit.delete' },
    { title: 'Select All', command: 'menu.edit.selectAll' },
    { title: 'Unselect All', command: 'menu.edit.unselectAll' },
    { title: 'Select Reversed', command: 'menu.edit.selectReversed' },
    { title: 'Arrange Top', command: 'menu.edit.arrangeTop' },
    { title: 'Arrange Up', command: 'menu.edit.arrangeUp' },
    { title: 'Arrange Down', command: 'menu.edit.arrangeDown' },
    { title: 'Arrange Bottom', command: 'menu.edit.arrangeBottom' },
    { title: 'Align Left', command: 'menu.edit.alignLeft' },
    { title: 'Align Center', command: 'menu.edit.alignCenter' },
    { title: 'Align Right', command: 'menu.edit.alignRight' },
    { title: 'Align Top', command: 'menu.edit.alignTop' },
    { title: 'Align Middle', command: 'menu.edit.alignMiddle' },
    { title: 'Align Bottom', command: 'menu.edit.alignBottom' },
    { title: 'Same Width', command: 'menu.edit.sameWidth' },
    { title: 'Same Height', command: 'menu.edit.sameHeight' },
    { title: 'Uniform Row Spacing...', command: 'menu.edit.uniformRow' },
    { title: 'Uniform Column spacing...', command: 'menu.edit.uniformColumn' },
    { title: 'Grid layout...', command: 'menu.edit.gridLayout' },
    { title: 'Exchange Position', command: 'menu.edit.exchange' },
    { title: 'Replace Element...', command: 'menu.edit.replace' },
    { title: 'Convert To Component...', command: 'menu.edit.convertComponent' },
    { title: 'Convert To Bitmap...', command: 'menu.edit.convertBitmap' },
    { title: 'Show In Library', command: 'menu.edit.showInLibrary' },
    { title: 'Group', command: 'menu.edit.group' },
    { title: 'Ungroup', command: 'menu.edit.ungroup' },
    { title: 'Close Document', command: 'menu.edit.closeDocument' },
    { title: 'Close Others', command: 'menu.edit.closeOthers' },
    { title: 'Close to the Right', command: 'menu.edit.closeRight' },
    { title: 'Close All', command: 'menu.edit.closeAll' },
    { title: 'Find...', command: 'menu.edit.find' },
  ],
  View: [
    { title: 'Zoom In', command: 'menu.view.zoomIn' },
    { title: 'Zoom Out', command: 'menu.view.zoomOut' },
    { title: 'Reset Zoom', command: 'menu.view.resetZoom' },
    { title: 'Toggle show grid', command: 'menu.view.toggleGrid' },
    { title: 'Toggle snap to grid', command: 'menu.view.toggleSnapToGrid' },
    { title: 'Library', command: 'menu.view.library' },
    { title: 'Favorites', command: 'menu.view.favorites' },
    { title: 'Search', command: 'menu.view.search' },
    { title: 'Inspector', command: 'menu.view.inspector' },
    { title: 'Timeline', command: 'menu.view.timeline' },
    { title: 'Console', command: 'menu.view.console' },
    { title: 'Reset Layout', command: 'menu.view.resetLayout' },
    { title: 'Big Text Edit...', command: 'menu.view.bigText' },
    { title: 'AI Console...', command: 'menu.view.aiConsole' },
    { title: 'Preview Data...', command: 'menu.view.previewData' },
    { title: 'Settings JSON...', command: 'menu.view.settingsJson' },
    { title: 'Quick Find', command: 'menu.view.quickFind' },
    { title: 'Preview Components', command: 'menu.view.previewComponents' },
  ],
  Tool: [
    { title: 'Create Package...', command: 'menu.tool.newPackage' },
    { title: 'Create Component...', command: 'menu.tool.newComponent' },
    { title: 'Create Button...', command: 'menu.tool.newButton' },
    { title: 'Create Label...', command: 'menu.tool.newLabel' },
    { title: 'Create ComboBox...', command: 'menu.tool.newComboBox' },
    { title: 'Create ProgressBar...', command: 'menu.tool.newProgressBar' },
    { title: 'Create Slider...', command: 'menu.tool.newSlider' },
    { title: 'Create ScrollBar...', command: 'menu.tool.newScrollBar' },
    { title: 'Create Bitmap Font...', command: 'menu.tool.newBitmapFont' },
    { title: 'Create MovieClip...', command: 'menu.tool.newMovieClip' },
    { title: 'Import Resource...', command: 'menu.tool.import' },
    { title: 'Test', command: 'menu.tool.test' },
    { title: 'Canvas Settings...', command: 'menu.tool.canvas' },
    { title: 'Publish Settings...', command: 'menu.tool.publishSettings' },
    { title: 'Branch...', command: 'menu.tool.branch' },
    { title: 'Language...', command: 'menu.tool.lang' },
  ],
  Help: [
    { title: 'About FairyGUI Editor', command: 'menu.help.about' },
    { title: 'Documentation', command: 'menu.help.docs' },
    { title: 'Report Issue', command: 'menu.help.issue' },
  ],
}
const popup = ref<PopupState | null>(null)
const popupComp = ref<Comp | null>(null)
type RecentProject = { name: string; path: string; at?: number }
const recentProjects = ref<RecentProject[]>([])
const recentPopup = ref<{ x: number; y: number; items: MenuItem[] } | null>(null)
const recentPopupComp = ref<Comp | null>(null)
const recentPopupStage = ref<any>(null)
const importPackageComp = ref<Comp | null>(null)
const importPackageStage = ref<any>(null)
const importPackageKind = ref<'package' | 'standard'>('package')
const importPackageMode = ref<0 | 1>(0)
const importBundleName = ref('')
const importBundleBase64 = ref('')
const importBundleSource = ref('')
const importPreview = ref<PackageBundleInfo | null>(null)
const importPackageError = ref('')
const importPackageBusy = ref(false)
const importTargetPackages = ref<string[]>([])
const importTargetPackage = ref('')
const importNewPackageName = ref('ImportedPackage')
const importBundleInput = ref<HTMLInputElement | null>(null)
const exportPackageComp = ref<Comp | null>(null)
const exportPackageStage = ref<any>(null)
const exportPackages = ref<string[]>([])
const exportSelected = ref(0)
const exportOut = ref('')
const exportPackageError = ref('')
const exportPackageBusy = ref(false)
const about = ref<Comp | null>(null)
const prefs = ref<Comp | null>(null)
const settings = ref<Comp | null>(null)
const canvasSettings = ref<Comp | null>(null)
const scrollSettings = ref<Comp | null>(null)
const scrollSettingsStage = ref<any>(null)
const scrollSettingsError = ref('')
const scrollSettingsPrefilled = ref(false)
const scrollSettingsTarget = ref<{
  docKey: string
  /** `list` 写元件的 `scrollBarRes="vt,hz"`；`component` 写组件根的 vt/hz 两个属性 */
  kind: 'list' | 'component'
  package: string
  component: string
  element: string
} | null>(null)
const canvasSettingsStage = ref<any>(null)
const canvasSettingsRenderedKey = ref('')
// ListPropsPanel 的 layoutEdit / treeOption 弹层（官方 ListLayoutPropsPanel / TreeSettingsPanel）。
const listLayout = ref<Comp | null>(null)
const listLayoutStage = ref<any>(null)
const listLayoutError = ref('')
const listLayoutPrefilled = ref(false)
const listLayoutTarget = ref<{
  docKey: string
  package: string
  component: string
  element: string
} | null>(null)
const listLayoutDraft = ref({
  autoResizeItem: true,
  foldInvisibleItems: false,
  scrollItemToViewOnClick: true,
})
const listTree = ref<Comp | null>(null)
const listTreeStage = ref<any>(null)
const listTreeError = ref('')
const listTreePrefilled = ref(false)
const listTreeTarget = ref<{
  docKey: string
  package: string
  component: string
  element: string
} | null>(null)
const listTreeDraft = ref({ indent: 15, clickToExpand: 0 })
// ListItemsEditDialog：官方对话框壳 + HTML 行编辑器（行字段映射 <item> 属性）。
type ListItemRow = {
  uid: number
  url: string
  title: string
  icon: string
  name: string
  level: string
}
type ListItemBaseline = ListItemRow & { attrs: Record<string, string> }
const listItems = ref<{
  docKey: string
  package: string
  component: string
  element: string
  listName: string
  rows: ListItemRow[]
  baseline: ListItemBaseline[]
  baselineClear: boolean
  clearOnPublish: boolean
  selected: number
  dirty: boolean
  busy: boolean
  error: string
  prefilled: boolean
} | null>(null)
const listItemsView = ref<Comp | null>(null)
const listItemsStage = ref<any>(null)
let listItemUid = 1
// 官方 TextInputDialog（871×453）大文本编辑窗；入口是 TextArea 的 textEdit 图标。
const bigTextView = ref<Comp | null>(null)
const bigTextStage = ref<any>(null)
const bigTextTarget = ref<Elem | null>(null)
const bigTextTargetDoc = ref('')
const bigTextInitial = ref('')
const bigTextRendered = ref(false)
const bigTextError = ref('')
const redoCommands = ref<Command[] | null>(null)
const library = ref<Comp | null>(null)
const libraryStage = ref<any>(null)
const favoritesComp = ref<Comp | null>(null)
const favoritesStage = ref<any>(null)
const favoritesRows = ref<LibraryRow[]>([])
const favoriteSelectedIndex = ref(-1)
const lastFavoriteHit = ref<{ index: number; at: number } | null>(null)
const libraryPackages = ref<string[]>([])
const mainStage = ref<any>(null)
const popupStage = ref<any>(null)
const docStage = ref<any>(null)
const packageIds = ref<Record<string, string>>({})
const dragDrop = ref<{ row: LibraryRow; x: number; y: number; active: boolean } | null>(null)
let dropStart: { row: LibraryRow; x: number; y: number } | null = null
const selectedLibraryIndex = ref(-1)
const settingsJson = ref<string | null>(null)
const settingsJsonName = ref('Adaptation')
const settingsJsonError = ref('')
const publishSettingsOpen = ref(false)
const publishSettingsError = ref('')
const publishSettingsBusy = ref(false)
const publishForm = ref<Record<string, any>>({})
const filterOpen = ref(false)
const filterText = ref('')
const appliedFilter = ref('')
// P4.22 Tooltip：官方 UI 的 tooltips 文本，悬停 450ms 后显示。
const tooltipComp = ref<Comp | null>(null)
const tooltipText = ref('')
const tooltipVisible = ref(false)
const tooltipPos = ref({ x: 0, y: 0 })
let tooltipTimer = 0
// P4.23 新建包/组件对话框。
const createComp = ref<Comp | null>(null)
const createStage = ref<any>(null)
const createKind = ref<'package' | 'component'>('package')
const createExtension = ref<string | null>(null)
const createError = ref('')
// P4.24 资产导入。
const importOpen = ref(false)
const importError = ref('')
const importBusy = ref(false)
const importData = ref<string | null>(null)
const importDataName = ref('')
const importForm = ref({ package: 'Basic', kind: 'image', source: '', name: '', path: '/', exported: true })
const importPackages = ref<string[]>([])
// P4.25 官方 ProjectSettingsDialog 的 Adaptation 字段绑定。
const settingsTab = ref('0')
const settingsStage = ref<any>(null)
const settingsError = ref('')
const adaptation = ref<Record<string, unknown> | null>(null)
// P4.26 窗口管理：对话框拖动 / Library 面板宽度。
const dialogOffsets = ref<Record<string, { x: number; y: number }>>({})
const libraryWidth = ref(
  Math.max(220, Math.min(620, Math.round(Number(workspacePrefs.libraryWidth ?? 280) || 280))),
)
function saveWorkspacePrefs() {
  try {
    localStorage.setItem(
      WORKSPACE_KEY,
      JSON.stringify({
        showGrid: showGrid.value,
        snapToGrid: snapToGrid.value,
        gridSize: gridSize.value,
        gridColor: gridColor.value,
        leftPanel: libraryPanelVisible.value,
        inspector: inspectorVisible.value,
        timeline: timelineVisible.value,
        leftTab: leftTab.value,
        libraryWidth: libraryWidth.value,
      }),
    )
  } catch {
    // localStorage 不可用/已满：仅本次会话生效
  }
}
watch([showGrid, snapToGrid, gridSize, gridColor, libraryPanelVisible, inspectorVisible, timelineVisible, leftTab, libraryWidth], saveWorkspacePrefs)
// P4.29：编辑器缩放 / 剪贴板 / ComboBox 运行时弹层 / 工程对话框。
const viewZoom = ref(1)
type DocClipboardItem = { id: string; name: string; kind: string; attrs: Record<string, string> }
const docClipboard = ref<{
  package: string
  component: string
  items: DocClipboardItem[]
} | null>(null)
type ComboPopupState = {
  ownerId: string
  ownerName: string
  index: number
  items: string[]
  comp: Comp
  stage: any
}
const comboPopup = ref<ComboPopupState | null>(null)
const comboPopupComp = ref<Comp | null>(null)
const comboPopupStage = ref<any>(null)
const comboPopupPos = ref({ x: 0, y: 0 })
const newProjectComp = ref<Comp | null>(null)
const newProjectStage = ref<any>(null)
const newProjectError = ref('')
const newProjectBusy = ref(false)
const openProjectOpen = ref(false)
const openProjectPath = ref('')
const openProjectError = ref('')
const openProjectBusy = ref(false)
// P4.30 运行时数据：按 `<package>/<component.xml>` 给 List/ComboBox 注入预览数据。
const previewData = ref<Record<string, any>>({})
// P4.29 DocumentView 页签拖动排序（dock 的最小切片）。
let docTabDrag: { index: number; startX: number; startY: number; moved: boolean } | null = null
let dragState: { key: string; startX: number; startY: number; ox: number; oy: number } | null = null
let testWindow: Window | null = null
let resizeState: { startX: number; startW: number } | null = null
// P4.27 AI 命令台：与 MCP 共用 /api/commands 命令层。
const aiOpen = ref(false)
const aiText = ref('{\n  "commands": []\n}')
const aiResult = ref('')
const aiError = ref('')
const status = ref('')
type LibraryRow = {
  title: string
  level: string
  resource?: {
    package: string
    id: string
    name: string
    file: string
    kind: string
    path: string
    exported?: boolean
    width?: number | null
    height?: number | null
    /** 图片缩放方式：`9grid` / `tile` / null */
    scale?: string | null
    /** 九宫格切片 x,y,w,h */
    scale9?: number[] | null
    /** 该资源在活跃分支下有副本（Library 视图已用分支文件覆盖） */
    branchOwned?: boolean
    /** 分支包里的资源 id */
    branchId?: string | null
  }
  /** 仅文件夹行：包内路径 `/Tree/`。 */
  folder?: { package: string; path: string }
  /** 仅包行。 */
  packageName?: string
}
type LibraryFavorite = { package: string; id: string }
type LibraryGroup = { name: string; packages: string[] }
type LibraryPrefs = {
  favorites: LibraryFavorite[]
  groups: LibraryGroup[]
  activeGroup: string
}
const libraryPrefs = ref<LibraryPrefs>({ favorites: [], groups: [], activeGroup: 'All Packages' })
const libraryRows = ref<LibraryRow[]>([])
const lastLibraryHit = ref<{ index: number; at: number } | null>(null)
const libraryAction = ref<{
  mode: 'rename' | 'renameFolder' | 'move' | 'copy' | 'folder'
  row: LibraryRow
  value: string
} | null>(null)
const libraryActionError = ref('')
const libraryActionBusy = ref(false)
const librarySelectedRow = computed(() => libraryRows.value[selectedLibraryIndex.value] ?? null)
const librarySelectedResource = computed(() => librarySelectedRow.value?.resource ?? null)
const libraryMenu = ref<{ x: number; y: number; rowIndex: number } | null>(null)
const clipboardText = ref('')
/** Library 剪贴板：Copy 记录资源，Paste All 贴到目标文件夹（可跨包）。 */
const libraryClipboard = ref<{ package: string; id: string; name: string }[]>([])
const libraryUpdate = ref<{
  row: LibraryRow
  source: string
  dataBase64: string
  fileName: string
  error: string
  busy: boolean
} | null>(null)
const updateFileInput = ref<HTMLInputElement | null>(null)
const packageSettings = ref<{
  package: string
  id: string
  dir: string
  resources: number
  exported: number
  jpegQuality: string
  compressPng: string
  error: string
  busy: boolean
} | null>(null)
const groupsOpen = ref(false)
const groupsDraft = ref<LibraryGroup[]>([])
const groupsActive = ref(0)
const groupsNewName = ref('')
const groupsError = ref('')
const searchComp = ref<Comp | null>(null)
const searchStage = ref<any>(null)
const consoleComp = ref<Comp | null>(null)
const consoleStage = ref<any>(null)
const searchResults = ref<Res[]>([])
const lastSearchHit = ref<{ index: number; at: number } | null>(null)
const editorLog = ref<{ text: string; level: string }[]>([])
type DocUndoEntry = { commands: Command[]; expect?: Record<string, string> }
type DocTab = {
  key: string
  name: string
  comp: Comp
  selected: string[]
  pages: Record<string, string>
  undo: DocUndoEntry[]
  redo: DocUndoEntry[]
  /** 浮动文档：从 DocumentView 页签拖出后独立成窗；激活时与停靠态共用编辑/保存。 */
  floating?: { x: number; y: number; w: number; h: number }
}
const docs = ref<DocTab[]>([])
const activeDoc = ref(-1)
const dockedDocs = computed(() =>
  docs.value.map((doc, index) => ({ doc, index })).filter((x) => !x.doc.floating),
)
const floatingTab = computed(() => docs.value.find((d) => d.floating) ?? null)
const floatingIndex = computed(() => docs.value.findIndex((d) => d.floating))
const activeDocTab = computed<DocTab | null>(() =>
  activeDoc.value >= 0 ? docs.value[activeDoc.value] ?? null : null,
)
const doc = computed<Comp | null>(() => activeDocTab.value?.comp ?? null)
const docSelectedIds = computed<string[]>(() => docs.value[activeDoc.value]?.selected ?? [])
const docPages = computed<Record<string, string>>(() => docs.value[activeDoc.value]?.pages ?? {})
const docUndoCount = computed(() => docs.value[activeDoc.value]?.undo.length ?? 0)
const docRedoCount = computed(() => docs.value[activeDoc.value]?.redo.length ?? 0)
const docSelected = computed<Elem | null>(() => {
  const ids = docSelectedIds.value
  return doc.value?.elements.find((e) => e.id === ids[ids.length - 1]) ?? null
})
const docRootSelection = computed(() =>
  (doc.value?.elements ?? []).filter((e) => e.depth === 1 && docSelectedIds.value.includes(e.id)),
)
const docRootOrder = computed(() =>
  (doc.value?.elements ?? []).filter((e) => e.depth === 1).map((e) => e.id),
)
const docSelectedAttrs = computed(() =>
  docSelected.value
    ? Object.entries(docSelected.value.attrs).sort(([a], [b]) => a.localeCompare(b))
    : [],
)
const docDirty = computed(() =>
  docSelectedAttrs.value
    .map(([k, v]) => [k, docDraft.value[k] ?? v] as const)
    .filter(([k, v]) => v !== docSelected.value?.attrs[k]),
)
const docCanStruct = computed(() => !docBusy.value && docRootSelection.value.length > 0)
const docCanGroup = computed(() => !docBusy.value && docRootSelection.value.length >= 2)
const docCanUngroup = computed(
  () => !docBusy.value && docRootSelection.value.some((e) => (e.attrs.group ?? '') !== ''),
)
const docTransitionsDirty = computed(
  () => JSON.stringify(docTransitions.value) !== JSON.stringify(doc.value?.transitions ?? []),
)
const currentTransition = computed<TransitionInfo | null>(
  () => docTransitions.value[timelineIndex.value] ?? null,
)
const timelineFps = computed(() => {
  const fps = Number(currentTransition.value?.fps ?? 24)
  return Number.isFinite(fps) && fps > 0 ? fps : 24
})
const timelineFrames = computed(() => {
  const t = currentTransition.value
  let max = 60
  for (const it of t?.items ?? []) {
    max = Math.max(max, (Number(it.time) || 0) + (Number(it.duration) || 0))
  }
  return Math.max(1, Math.round(max + 10))
})
const playheadPct = computed(() =>
  Math.max(0, Math.min(100, (timelinePlayhead.value / timelineFrames.value) * 100)),
)
const timelineTicks = computed(() => {
  const total = timelineFrames.value
  const step = Math.max(1, Math.round(total / 4))
  return [0, step, step * 2, step * 3, total].map((f) => ({
    frame: f,
    left: Math.max(0, Math.min(100, (f / total) * 100)),
  }))
})

watch(
  () => [docKeyOf(), docTransitions.value.length, timelineIndex.value],
  () => {
    if (timelineIndex.value >= docTransitions.value.length) timelineIndex.value = 0
    timelineKeyIndex.value = -1
    timelinePlayhead.value = 0
  },
)
const docSelectedChild = computed(
  () => docSelected.value?.kind === 'component' && docSelected.value.depth === 1,
)
const docNewKind = ref<'text' | 'graph' | 'image' | 'component'>('text')
const docNewRes = ref('')
const docAddResources = ref<Res[]>([])
const docBusy = ref(false)
const docAdding = ref(false)
const docNotice = ref('')
const docError = ref('')
const docDraft = ref<Record<string, string>>({})
// 文档操作/对齐：官方 CustomArrangePanel（均匀行距/列距/表格）与替换元件选择器。
type ArrangeMode = 0 | 1 | 2
const arrangeComp = ref<Comp | null>(null)
const arrangeStage = ref<any>(null)
const arrangeMode = ref<ArrangeMode>(0)
const arrangeError = ref('')
const arrangeBusy = ref(false)
let arrangeSeq = 0
const replaceOpen = ref(false)
const replaceValue = ref('')
const replaceError = ref('')
const docMenu = ref<{ x: number; y: number } | null>(null)
const docTransitions = ref<TransitionInfo[]>([])
const timelineIndex = ref(0)
const timelinePlayhead = ref(0)
const timelineKeyIndex = ref(-1)
type TimelineDrag = { mode: 'scrub' | 'move' | 'resize'; index: number; startX: number; startFrame: number; startDuration: number; width: number }
const timelineDrag = ref<TimelineDrag | null>(null)
type MovieclipPreview = {
  name: string
  package: string
  id: string
  frames: { delay: number; png: string }[]
  index: number
  playing: boolean
  loop: boolean
  speed: number
}
const movieclipPreview = ref<MovieclipPreview | null>(null)
let movieclipTimer = 0
type MovieclipEditDoc = {
  fps: number
  fpsRaw: number
  speed: number
  repeatDelay: number
  swing: boolean
  width: number
  height: number
  frames: MovieclipEditFrame[]
  textures: { mime: string; data: string }[]
}
type MovieclipEditor = {
  package: string
  id: string
  name: string
  file: string
  version: number
  hash: string
  doc: MovieclipEditDoc
  saved: MovieclipEditDoc
  index: number
  undo: MovieclipEditDoc[]
  redo: MovieclipEditDoc[]
  saveUndo: { doc: MovieclipEditDoc; hash: string }[]
  dirty: boolean
  playing: boolean
  error: string
  notice: string
}
const movieclipEditor = ref<MovieclipEditor | null>(null)
const movieclipEditFileInput = ref<HTMLInputElement | null>(null)
const movieclipEditFileMode = ref<'add' | 'replace'>('add')
let movieclipEditTimer = 0
const docNewNodeKind = ref('relation')
const docNodeDraft = ref<Record<string, string>[]>([])
const docFrame = ref<Comp | null>(null)
const docFrameStage = ref<any>(null)
const basicProps = ref<Comp | null>(null)
const basicPropsStage = ref<any>(null)
const hierarchyComp = ref<Comp | null>(null)
const hierarchyStage = ref<any>(null)
const timelineComp = ref<Comp | null>(null)
const timelineStage = ref<any>(null)
const controllerPanel = ref<Comp | null>(null)
const controllerPanelStage = ref<any>(null)
const typePanel = ref<Comp | null>(null)
const typePanelStage = ref<any>(null)
const typePanelCache = new Map<string, Comp | null>()
type GraphEditState = { id: string; index: number; locked: boolean }
const graphEdit = ref<GraphEditState | null>(null)
const vertexBar = ref<Comp | null>(null)
const graphMenuHit = ref<
  | { kind: 'vertex'; index: number }
  | { kind: 'edge'; index: number; point: { x: number; y: number }; near: boolean }
  | null
>(null)
const lastHierarchyHit = ref<{ index: number; at: number } | null>(null)
const docFrameScale = 0.9
let docResSeq = 0
const TYPE_PANELS: Record<string, string> = {
  text: 'TextPropsPanel.xml',
  image: 'ImagePropsPanel.xml',
  graph: 'GraphPropsPanel.xml',
  component: 'ComPropsPanel.xml',
  list: 'ListPropsPanel.xml',
  group: 'GroupPropsPanel.xml',
  loader: 'LoaderPropsPanel.xml',
  movieclip: 'MovieClipPropsPanel.xml',
}
const typePanelKey = computed(() => TYPE_PANELS[docSelected.value?.kind ?? ''] ?? '')
const graphSelected = computed<Elem | null>(() => {
  const s = docSelected.value
  return s && s.kind === 'graph' && s.depth === 1 ? s : null
})
const graphType = computed(() => String(graphSelected.value?.attrs.type ?? ''))
const graphEditableType = computed(
  () => graphType.value === 'polygon' || graphType.value === 'regular' || graphType.value === 'regular_polygon',
)
const graphRawPoints = computed(() => evenPoints(graphSelected.value?.attrs.points))
const graphSides = computed(() => regularSides(graphSelected.value?.attrs.sides))
const graphRawDistances = computed(() =>
  normalizeDistances(graphSelected.value?.attrs.distances, graphSides.value),
)
const graphPointCount = computed(() => {
  if (graphType.value === 'regular' || graphType.value === 'regular_polygon') {
    return graphSides.value
  }
  return Math.max(1, Math.floor(graphRawPoints.value.length / 2))
})
const graphPointIndex = computed(() => {
  const s = graphSelected.value
  if (!s) return 0
  if (graphEdit.value?.id !== s.id) return 0
  return Math.max(0, Math.min(graphPointCount.value - 1, graphEdit.value.index))
})
const docAddChoices = computed(() =>
  docAddResources.value
    .filter((r) => r.kind === docNewKind.value)
    .sort((a, b) => (a.package + a.path + a.name).localeCompare(b.package + b.path + b.name)),
)
const hierarchyElements = computed(() =>
  (doc.value?.elements ?? []).filter(
    (e) =>
      e.depth >= 1 &&
      e.kind !== 'relation' &&
      e.kind !== 'item' &&
      !e.kind.startsWith('gear'),
  ),
)
const hierarchySelectedIndex = computed(() => {
  const id = docSelected.value?.id
  if (!id) return -1
  return hierarchyElements.value.findIndex((e) => e.id === id)
})
type DocNodeChild = { kind: string; index: number; attrs: Record<string, string> }
const docNodeChildren = computed<DocNodeChild[]>(() => {
  const sel = docSelected.value
  const els = doc.value?.elements ?? []
  if (!sel) return []
  const at = els.findIndex((e) => e === sel)
  if (at < 0) return []
  const out: DocNodeChild[] = []
  const counts = new Map<string, number>()
  for (let i = at + 1; i < els.length; i++) {
    const e = els[i]
    if (e.depth <= sel.depth) break
    if (e.depth !== sel.depth + 1) continue
    if (e.kind !== 'relation' && !e.kind.startsWith('gear')) continue
    const index = counts.get(e.kind) ?? 0
    counts.set(e.kind, index + 1)
    out.push({ kind: e.kind, index, attrs: { ...e.attrs } })
  }
  return out
})

function resetDocNodeDraft() {
  docNodeDraft.value = docNodeChildren.value.map((n) => ({ ...n.attrs }))
}

watch(
  () => docNodeChildren.value.map((n) => `${n.kind}:${n.index}`).join('|'),
  () => resetDocNodeDraft(),
  { immediate: true },
)
const docResKey = (r: Res) => `${r.package}/${r.id}`
const docResLabel = (r: Res) => {
  const inner = `${r.path === '/' ? '' : r.path.replace(/^\//, '')}${r.name}`
  return r.package === doc.value?.package ? inner : `[${r.package}] ${inner}`
}

function currentDocTab(): DocTab | null {
  return activeDoc.value >= 0 ? (docs.value[activeDoc.value] ?? null) : null
}

function docKeyOf(): string {
  return doc.value ? `${doc.value.package}/${doc.value.component}` : ''
}

function selectDocIds(ids: string[]) {
  const tab = currentDocTab()
  if (!tab) return
  const uniq: string[] = []
  for (const id of ids) {
    if (!id || uniq.includes(id)) continue
    if (tab.comp.elements.some((e) => e.id === id)) uniq.push(id)
  }
  tab.selected = uniq
}

watch(
  () => [docKeyOf(), docSelected.value?.id ?? ''],
  () => {
    docDraft.value = docSelected.value ? { ...docSelected.value.attrs } : {}
  },
  { immediate: true },
)

watch(
  () => [docNewKind.value, docAddChoices.value],
  () => {
    if (docNewKind.value !== 'image' && docNewKind.value !== 'component') return
    if (!docAddChoices.value.some((r) => docResKey(r) === docNewRes.value)) {
      docNewRes.value = docAddChoices.value[0] ? docResKey(docAddChoices.value[0]) : ''
    }
  },
  { immediate: true },
)

async function refreshDocAddResources() {
  const seq = ++docResSeq
  try {
    const r = await api.resources(project)
    if (seq !== docResSeq) return
    docAddResources.value = r.resources.filter((x) => x.kind === 'image' || x.kind === 'component')
  } catch {
    if (seq === docResSeq) docAddResources.value = []
  }
}
async function loadEditorPanels() {
  const loadOne = async (name: string) => {
    try {
      return await api.component(project, 'Builder', name)
    } catch {
      return null
    }
  }
  const [df, bp, hv, tv, cp, sv, cv] = await Promise.all([
    loadOne('DocumentView.xml'),
    loadOne('BasicPropsPanel.xml'),
    loadOne('HierarchyView.xml'),
    loadOne('TimelineView.xml'),
    loadOne('ControllerPanel.xml'),
    loadOne('SearchView.xml'),
    loadOne('ConsoleView.xml'),
  ])
  docFrame.value = df
  basicProps.value = bp
  hierarchyComp.value = hv
  timelineComp.value = tv
  controllerPanel.value = cp
  searchComp.value = sv
  consoleComp.value = cv
  await nextTick()
  setTimeout(() => {
    void syncOfficialPanels()
  }, 260)
}

watch(
  () => [docFrame.value, basicProps.value, hierarchyComp.value, timelineComp.value, controllerPanel.value, searchComp.value, consoleComp.value],
  () => {
    void syncOfficialPanels()
  },
)

function hierarchyItems(): Record<string, string>[] {
  return hierarchyElements.value.map((e) => ({
    title: e.name || e.kind || e.id,
    level: String(Math.max(0, e.depth - 1)),
  }))
}

function setBasicInput(name: string, value: string, tries = 12) {
  const ok = basicPropsStage.value?.setInput?.(name, value)
  if (!ok && tries > 0) setTimeout(() => setBasicInput(name, value, tries - 1), 120)
}

function setBasicPage(name: string, ctrl: string, page: string, tries = 12) {
  const ok = basicPropsStage.value?.setComponentPage?.(name, ctrl, page)
  if (!ok && tries > 0) setTimeout(() => setBasicPage(name, ctrl, page, tries - 1), 120)
}

function setBasicTitle(name: string, value: string, tries = 12) {
  const ok = basicPropsStage.value?.setComponentTitle?.(name, value)
  if (!ok && tries > 0) setTimeout(() => setBasicTitle(name, value, tries - 1), 120)
}

function prefillBasicProps() {
  const s = docSelected.value
  if (!s) return
  setBasicTitle('name', s.name || s.id)
  const [x, y] = size(s.attrs.xy)
  const [w, h] = size(s.attrs.size)
  setBasicInput('x', String(x))
  setBasicInput('y', String(y))
  setBasicInput('width', String(w))
  setBasicInput('height', String(h))
  const alpha = Number(s.attrs.alpha ?? 1)
  setBasicInput('alpha', String(Math.round((Number.isFinite(alpha) ? alpha : 1) * 100)))
  setBasicInput('rotation', String(Number(s.attrs.rotation ?? 0) || 0))
  setBasicPage('visible', 'button', s.attrs.visible === 'false' ? '1' : '0')
  setBasicPage('grayed', 'button', s.attrs.grayed === 'true' ? '1' : '0')
  setBasicPage('touchable', 'button', s.attrs.touchable === 'false' ? '1' : '0')
}

const typePanelPageOverride = ref<Record<string, string>>({})
const typePanelRenderedKey = ref('')
type TypeColorBox = {
  control: string
  attr: string
  value: string
  left: number
  top: number
  width: number
  height: number
}
const typeColorBoxes = ref<TypeColorBox[]>([])
type TypeControllerBox = {
  control: string
  attr: string
  value: string
  left: number
  top: number
  width: number
  height: number
  options: string[]
}
const typeControllerBoxes = ref<TypeControllerBox[]>([])
let typeColorSeq = 0
let typeControllerSeq = 0

function boolValue(attrs: Record<string, string>, spec: BoolSpec): boolean {
  if (spec.special === 'mainGrid') {
    const idx = Number(attrs.mainGridIndex ?? -1)
    return Number.isFinite(idx) && idx >= 0
  }
  const v = attrs[spec.attr]
  if (v === undefined) return spec.defaultValue
  return v === 'true' || v === '1'
}

function radioPage(spec: RadioSpec, value: string): string {
  const idx = spec.controls.findIndex((c) => c.value === value)
  return String(Math.max(0, idx))
}

function enumPage(spec: EnumSpec, value: string | undefined): string {
  const raw = value === undefined || value === '' ? spec.defaultValue : value
  const opt =
    spec.options.find((o) => o.value === raw) ??
    spec.options.find((o) => o.aliases?.includes(raw))
  return spec.pageByValue?.[opt?.value ?? spec.defaultValue] ?? '0'
}

const typePanelPages = computed<Record<string, string>>(() => {
  const s = docSelected.value
  const spec = panelSpec(s?.kind)
  if (!s || !spec) return {} as Record<string, string>
  const pages: Record<string, string> = {}
  for (const r of spec.radios) {
    pages[r.pageController] = radioPage(r, String(s.attrs[r.attr] ?? r.defaultValue))
  }
  for (const b of spec.bools) {
    if (!b.pageController) continue
    pages[b.pageController] = boolValue(s.attrs, b) ? (b.pageOn ?? '1') : (b.pageOff ?? '0')
  }
  for (const e of spec.enums) {
    if (!e.pageController) continue
    pages[e.pageController] = enumPage(e, s.attrs[e.attr])
  }
  if (s.kind === 'graph') {
    // 官方面板把 pointIndex/pointX/pointY/distance/shapeLocked 放在 group n82，
    // 该组由 gearDisplay(shape=4,5) + gearDisplay2(verticesEditing=1) 双重控制：
    // 只有进入顶点编辑时才显示这些字段。
    pages.verticesEditing = graphEdit.value?.id === s.id ? '1' : '0'
  }
  return { ...pages, ...typePanelPageOverride.value }
})

function setTypeInput(name: string, value: string, tries = 40) {
  const ok = typePanelStage.value?.setInput?.(name, value)
  if (!ok && tries > 0) setTimeout(() => setTypeInput(name, value, tries - 1), 120)
}

function setTypePage(name: string, ctrl: string, page: string, tries = 40) {
  const ok = typePanelStage.value?.setComponentPage?.(name, ctrl, page)
  if (!ok && tries > 0) setTimeout(() => setTypePage(name, ctrl, page, tries - 1), 120)
}

function setTypeCombo(control: string, labels: string[], title: string, tries = 40) {
  const st = typePanelStage.value
  const itemsOk = st?.setComboBoxItems?.(control, labels)
  const titleOk = st?.setComboTitle?.(control, title)
  if ((!itemsOk || !titleOk) && tries > 0) {
    setTimeout(() => setTypeCombo(control, labels, title, tries - 1), 120)
  }
}

async function loadTypePanel(name: string) {
  if (!name) {
    typePanel.value = null
    typeColorBoxes.value = []
    typeControllerBoxes.value = []
    return
  }
  if (!typePanelCache.has(name)) {
    try {
      typePanelCache.set(name, await api.component(project, 'Builder', name))
    } catch {
      typePanelCache.set(name, null)
    }
  }
  typePanel.value = typePanelCache.get(name) ?? null
}

function combinedAttr(c: CombinedSpec): string {
  if (c.kind === 'xy') return 'xy'
  if (c.kind === 'size') return 'size'
  if (c.kind === 'pivot') return 'pivot'
  if (c.kind === 'restrict') return 'restrictSize'
  return 'lineItemCount'
}

function combinedPrefill(c: CombinedSpec, attrs: Record<string, string>): string[] {
  if (c.kind === 'xy') return pair(attrs.xy)
  if (c.kind === 'size') return pair(attrs.size)
  if (c.kind === 'pivot') {
    const [x, y] = pair(attrs.pivot)
    return [x || '0.5', y || '0.5']
  }
  if (c.kind === 'restrict') return quad(attrs.restrictSize)
  // repeatY / repeatX 都显示 lineItemCount；具体哪个生效由 layout 决定。
  const count = attrs.lineItemCount ?? ''
  return [count, count]
}

/** 组合属性的输入框值 → 单个 XML 属性；null 表示删除属性。 */
function combinedBuild(c: CombinedSpec, values: string[], attrs: Record<string, string>): string | null {
  if (c.kind === 'xy' || c.kind === 'size') {
    if (!values[0] && !values[1]) return null
    return `${values[0] || '0'},${values[1] || '0'}`
  }
  if (c.kind === 'pivot') {
    if (!values[0] && !values[1]) return null
    const next = `${values[0] || '0.5'},${values[1] || '0.5'}`
    return next === '0.5,0.5' ? null : next
  }
  if (c.kind === 'restrict') {
    const next = values.map((v) => v || '0')
    return next.every((v) => v === '0') ? null : next.join(',')
  }
  const layout = String(attrs.layout ?? 'column')
  const before = attrs.lineItemCount ?? ''
  const changed = values.filter((v) => v !== before)
  const raw =
    layout === 'flow_hz' ? values[1] : layout === 'flow_vt' ? values[0] : (changed[0] ?? values[0])
  return raw === '' ? null : raw
}

function refreshTypeColorBoxes(tries = 40) {
  const seq = ++typeColorSeq
  const st = typePanelStage.value
  const s = docSelected.value
  const spec = panelSpec(s?.kind)
  if (!st || !s || !spec || !spec.colors.length) {
    typeColorBoxes.value = []
    return
  }
  const cv = (st as any).$el?.querySelector?.('canvas') as HTMLCanvasElement | null
  const sr = shellEl.value?.getBoundingClientRect()
  const scene = (st.getScene?.() ?? []) as any[]
  if (!cv || !sr) {
    if (tries > 0) {
      setTimeout(() => {
        if (seq === typeColorSeq) refreshTypeColorBoxes(tries - 1)
      }, 120)
    }
    return
  }
  const boxes: TypeColorBox[] = []
  for (const c of spec.colors) {
    const item = scene
      .filter((x) => x.kind === 'component' && x.name === c.control)
      .sort((a, b) => Number(a.depth ?? 0) - Number(b.depth ?? 0))[0]
    if (!item) continue
    // ColorInputWithPreset 实例没有写 size，scene 里的 w/h 可能是 0；
    // 官方控件本体是 55x16（30x16 色块 + 19x16 下拉箭头），缺省按它算。
    const iw = Number(item.w ?? 0) > 0 ? Number(item.w) : 55
    const ih = Number(item.h ?? 0) > 0 ? Number(item.h) : 16
    const at = st.toClientAt?.(Number(item.x ?? 0), Number(item.y ?? 0))
    if (!at) continue
    // 颜色框是 .shell 的绝对定位子元素（不再被 inspector 裁剪）；滚出视口时隐藏。
    const ins = document.querySelector('.shell-inspector')?.getBoundingClientRect()
    const top = at.y - sr.top
    const insTop = ins ? ins.top - sr.top : 0
    if (ins && (top + ih * at.sy < insTop || top > ins.bottom - sr.top)) continue
    boxes.push({
      control: c.control,
      attr: c.attr,
      value: colorToInput(s.attrs[c.attr], c.defaultValue),
      left: at.x - sr.left,
      top,
      width: Math.max(16, iw * at.sx),
      height: Math.max(12, ih * at.sy),
    })
  }
  typeColorBoxes.value = boxes
  if (boxes.length < spec.colors.length && tries > 0) {
    setTimeout(() => {
      if (seq === typeColorSeq) refreshTypeColorBoxes(tries - 1)
    }, 120)
  }
}

/** ListPropsPanel 的 selectionController/pageController 是官方 ControllerInput：
 *  用原生 select 覆盖在控件上，选项来自当前组件的 controllers，写 selectionController/
 *  pageController 属性（空值删除）。 */
function refreshTypeControllerBoxes(tries = 40) {
  const seq = ++typeControllerSeq
  const st = typePanelStage.value
  const s = docSelected.value
  if (!inspectorVisible.value || !st || !s || s.kind !== 'list') {
    typeControllerBoxes.value = []
    return
  }
  const cv = (st as any).$el?.querySelector?.('canvas') as HTMLCanvasElement | null
  const sr = shellEl.value?.getBoundingClientRect()
  const scene = (st.getScene?.() ?? []) as any[]
  if (!cv || !sr) {
    if (tries > 0) {
      setTimeout(() => {
        if (seq === typeControllerSeq) refreshTypeControllerBoxes(tries - 1)
      }, 120)
    }
    return
  }
  const names = (doc.value?.controllers ?? []).map((c) => String(c.name ?? '')).filter(Boolean)
  const boxes: TypeControllerBox[] = []
  for (const [control, attr] of [
    ['selectionController', 'selectionController'],
    ['pageController', 'pageController'],
  ] as const) {
    const item = scene
      .filter((x) => x.kind === 'component' && x.name === control)
      .sort((a, b) => Number(a.depth ?? 0) - Number(b.depth ?? 0))[0]
    if (!item) continue
    const iw = Number(item.w ?? 0) > 0 ? Number(item.w) : 152
    const ih = Number(item.h ?? 0) > 0 ? Number(item.h) : 20
    const at = st.toClientAt?.(Number(item.x ?? 0), Number(item.y ?? 0))
    if (!at) continue
    const ins = document.querySelector('.shell-inspector')?.getBoundingClientRect()
    const top = at.y - sr.top
    const insTop = ins ? ins.top - sr.top : 0
    if (ins && (top + ih * at.sy < insTop || top > ins.bottom - sr.top)) continue
    const value = String(s.attrs[attr] ?? '')
    const options = [...names]
    if (value && !options.includes(value)) options.push(value)
    boxes.push({
      control,
      attr,
      value,
      left: at.x - sr.left,
      top,
      width: Math.max(80, iw * at.sx),
      height: Math.max(18, ih * at.sy),
      options,
    })
  }
  typeControllerBoxes.value = boxes
  if (boxes.length < 2 && tries > 0) {
    setTimeout(() => {
      if (seq === typeControllerSeq) refreshTypeControllerBoxes(tries - 1)
    }, 120)
  }
}

/** 类型面板的根控件是 depth=0（主文档才是 depth=1）；按绘制顺序取最近的根组件。 */
function typePanelControlAt(p: { raw: any; owner: any; clientX?: number; clientY?: number }): any {
  const st = typePanelStage.value
  const raw = st?.hitAt?.(Number(p.clientX ?? 0), Number(p.clientY ?? 0))
  if (st && raw) {
    const scene = (st.getScene?.() ?? []) as any[]
    const idx = scene.indexOf(raw)
    if (idx >= 0) {
      if (Number(raw.depth ?? 0) === 0) return raw.kind === 'component' ? raw : null
      for (let i = idx; i >= 0; i--) {
        const s = scene[i]
        if (Number(s.depth ?? 0) !== 0) continue
        return s.kind === 'component' ? s : null
      }
    }
  }
  return p.owner ?? (p.raw ? { name: p.raw.name, source: p.raw.source, depth: p.raw.depth } : null)
}

/** 面板 Stage 首次渲染后预填：慢面板（Group/Text 冷启动约 5s）不再靠固定重试预算。 */
function onTypePanelRendered(p: { key: string }) {
  const s = docSelected.value
  // 切面板时旧 Stage 可能补发一次 rendered；只认当前 typePanel 的 key，
  // 否则会把“已预填”标记提前占掉，真正的新面板就再也等不到预填。
  if (!typePanel.value || p.key !== `Builder/${typePanel.value.component}`) return
  const key = `${typePanelKey.value}:${s?.id ?? ''}`
  if (!s || typePanelRenderedKey.value === key) return
  typePanelRenderedKey.value = key
  setTimeout(() => prefillTypePanel(0), 60)
}

function prefillTypePanel(tries = 60) {
  const s = docSelected.value
  const stage = typePanelStage.value
  if (!s || !stage) return
  const spec = panelSpec(s.kind)
  if (!spec) return
  if (!(stage.getScene?.() ?? []).length) {
    if (tries > 0) setTimeout(() => prefillTypePanel(tries - 1), 120)
    return
  }
  typePanelPageOverride.value = {}
  const filled = new Set<string>()
  const put = (control: string, value: string) => {
    filled.add(control)
    setTypeInput(control, value)
  }
  for (const f of spec.inputs) {
    put(f.control, s.attrs[f.attr] ?? f.defaultValue ?? '')
  }
  for (const c of spec.combined) {
    const values = combinedPrefill(c, s.attrs)
    c.controls.forEach((control, i) => put(control, values[i] ?? ''))
  }
  for (const e of spec.enums) {
    setTypeCombo(e.control, e.options.map((o) => o.label), enumLabel(e, s.attrs[e.attr]))
  }
  for (const b of spec.bools) {
    if (b.pageController) continue
    setTypePage(b.control, 'button', boolValue(s.attrs, b) ? '1' : '0')
  }
  if (s.kind === 'image') {
    const flip = String(s.attrs.flip ?? '')
    setTypePage('flipHZ', 'button', flip === 'hz' || flip === 'both' ? '1' : '0')
    setTypePage('flipVT', 'button', flip === 'vt' || flip === 'both' ? '1' : '0')
  }
  // 注册表以外：官方面板里所有 Input 控件的名字与元素属性同名时自动预填。
  for (const el of (stage.getScene?.() ?? []) as any[]) {
    if (el.kind !== 'component' || !String(el.source ?? '').includes('Input/')) continue
    const n = String(el.name ?? '')
    if (!n || filled.has(n) || s.attrs[n] === undefined) continue
    put(n, s.attrs[n])
  }
  if (s.kind === 'graph') syncGraphPanel()
  refreshTypeColorBoxes()
  refreshTypeControllerBoxes()
}

function setTypeText(name: string, value: string, tries = 40) {
  const ok = typePanelStage.value?.setText?.(name, value)
  if (!ok && tries > 0) setTimeout(() => setTypeText(name, value, tries - 1), 120)
}

async function ensureVertexBar() {
  if (vertexBar.value) return
  try {
    vertexBar.value = await api.component(project, 'Builder', 'EditingVerticesBar.xml')
  } catch {
    vertexBar.value = null
  }
}

/** 把当前顶点/距离/锁定状态回填到官方 GraphPropsPanel（点X/点Y、distance、pointIndex）。 */
function syncGraphPanel() {
  const s = graphSelected.value
  if (!s) return
  const idx = graphPointIndex.value
  const type = graphType.value
  const pointType = type === 'polygon' || type === 'regular' || type === 'regular_polygon'
  if (!pointType) return
  const editing = graphEdit.value?.id === s.id
  setTypePage('polygonEdit', 'button', editing ? '1' : '0')
  if (!editing) return
  setTypeText('pointIndex', `点${idx}`)
  if (type === 'polygon') {
    const pts = graphRawPoints.value
    setTypeInput('pointX', formatNumber(pts[idx * 2] ?? 0, 3))
    setTypeInput('pointY', formatNumber(pts[idx * 2 + 1] ?? 0, 3))
  } else {
    const ds = graphRawDistances.value
    setTypeInput('distance', formatNumber(ds[idx] ?? 1, 4))
  }
  if (type === 'polygon') {
    setTypePage('shapeLocked', 'button', graphEdit.value?.locked ? '1' : '0')
  }
}

async function ensureGraphPoints(s: Elem): Promise<boolean> {
  if (String(s.attrs.type ?? '') !== 'polygon') return true
  if (evenPoints(s.attrs.points).length >= 6) return true
  const [w, h] = size(s.attrs.size)
  const points = defaultPolygonPoints(w || 100, h || 100)
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value?.package ?? '',
        component: doc.value?.component ?? '',
        element: s.id || s.name,
        attrs: { points: serializePoints(points) },
      },
    ],
    '已初始化多边形顶点',
  )
  if (rep) rememberDoc(rep)
  return !!rep
}

async function enterGraphEdit(id?: string) {
  const s = id
    ? doc.value?.elements.find((e) => e.id === id && e.kind === 'graph' && e.depth === 1)
    : graphSelected.value
  if (!s) {
    docNotice.value = '先选中一个图形元素'
    return { entered: false, reason: 'no-graph' }
  }
  const type = String(s.attrs.type ?? '')
  if (type !== 'polygon' && type !== 'regular' && type !== 'regular_polygon') {
    docNotice.value = '只有多边形或正多边形可以编辑顶点'
    return { entered: false, reason: 'not-polygon' }
  }
  selectDocIds([s.id])
  await nextTick()
  if (!(await ensureGraphPoints(s))) return { entered: false, reason: 'write-failed' }
  graphEdit.value = { id: s.id, index: 0, locked: false }
  void ensureVertexBar()
  await nextTick()
  syncGraphPanel()
  docNotice.value = '正在编辑路径，双击空白处可退出'
  return { entered: true, id: s.id, type }
}

function exitGraphEdit() {
  if (!graphEdit.value) return { exited: false }
  graphEdit.value = null
  syncGraphPanel()
  docNotice.value = '已退出路径编辑'
  return { exited: true }
}

function selectGraphVertex(index: number) {
  const s = graphSelected.value
  if (!s) return { selected: false }
  const count = Math.max(1, graphPointCount.value)
  const next = Math.max(0, Math.min(count - 1, Math.round(index)))
  if (graphEdit.value?.id === s.id) graphEdit.value = { ...graphEdit.value, index: next }
  else graphEdit.value = { id: s.id, index: next, locked: false }
  syncGraphPanel()
  return { selected: true, index: next }
}

async function applyGraphPoints(points: number[], label: string) {
  const s = graphSelected.value
  if (!s) return null
  if (points.length < 6 || points.length % 2) {
    docNotice.value = '多边形至少需要 3 个顶点'
    return null
  }
  if (graphEdit.value?.id === s.id) {
    const count = Math.floor(points.length / 2)
    graphEdit.value = { ...graphEdit.value, index: Math.min(count - 1, graphEdit.value.index) }
  }
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value?.package ?? '',
        component: doc.value?.component ?? '',
        element: s.id || s.name,
        attrs: { points: serializePoints(points) },
      },
    ],
    label,
  )
  if (rep) rememberDoc(rep)
  syncGraphPanel()
  return rep
}

async function applyGraphDistances(distances: number[], label: string) {
  const s = graphSelected.value
  if (!s) return null
  const sides = graphSides.value
  const normalized = normalizeDistances(distances.join(','), sides)
  const next = serializeDistances(normalized, sides)
  if (next === null && s.attrs.distances === undefined) {
    syncGraphPanel()
    return null
  }
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  if (next === null) remove.push('distances')
  else attrs.distances = next
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value?.package ?? '',
        component: doc.value?.component ?? '',
        element: s.id || s.name,
        attrs,
        remove,
      },
    ],
    label,
  )
  if (rep) rememberDoc(rep)
  syncGraphPanel()
  return rep
}

async function graphResetDistances() {
  const s = graphSelected.value
  if (!s) return { reset: false }
  if (s.attrs.distances === undefined) {
    docNotice.value = '顶点距离已经是默认值'
    return { reset: false }
  }
  if (graphEdit.value?.id === s.id) graphEdit.value = { ...graphEdit.value, index: 0 }
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value?.package ?? '',
        component: doc.value?.component ?? '',
        element: s.id || s.name,
        attrs: {},
        remove: ['distances'],
      },
    ],
    '已重置全部顶点距离',
  )
  if (rep) rememberDoc(rep)
  syncGraphPanel()
  return { reset: !!rep }
}

function graphToggleLock() {
  const s = graphSelected.value
  if (!s) return { locked: false }
  if (graphEdit.value?.id !== s.id) graphEdit.value = { id: s.id, index: 0, locked: true }
  else graphEdit.value = { ...graphEdit.value, locked: !graphEdit.value.locked }
  syncGraphPanel()
  docNotice.value = graphEdit.value.locked ? '已锁定形状：拖动任一顶点会整体平移' : '已解除锁定形状'
  return { locked: !!graphEdit.value.locked }
}

function graphToggleEdit() {
  if (graphEdit.value) return exitGraphEdit()
  return enterGraphEdit()
}

async function graphAddVertex(hit?: typeof graphMenuHit.value) {
  const s = graphSelected.value
  if (!s || graphType.value !== 'polygon') {
    docNotice.value = '正多边形的顶点数由“边数”决定，不能单独增删'
    return { added: false }
  }
  if (graphEdit.value?.id !== s.id) await enterGraphEdit(s.id)
  let points = graphRawPoints.value.slice()
  if (points.length < 6) points = defaultPolygonPoints(...size(s.attrs.size))
  let index = Math.max(0, Math.floor(points.length / 2))
  let x = 0
  let y = 0
  const h = hit ?? graphMenuHit.value
  if (h?.kind === 'edge') {
    index = h.index + 1
    x = Math.round(h.point.x)
    y = Math.round(h.point.y)
  } else {
    // 没有命中边（例如从菜单直接调用）：插在最后一个顶点到第一个顶点的中点。
    const n = Math.floor(points.length / 2)
    const ax = points[(n - 1) * 2]
    const ay = points[(n - 1) * 2 + 1]
    x = Math.round((ax + points[0]) / 2)
    y = Math.round((ay + points[1]) / 2)
  }
  points.splice(index * 2, 0, x, y)
  if (graphEdit.value) graphEdit.value = { ...graphEdit.value, index }
  const rep = await applyGraphPoints(points, `已添加顶点（第 ${index} 点）`)
  return { added: !!rep, index, x, y }
}

async function graphDeleteVertex(index?: number) {
  const s = graphSelected.value
  if (!s || graphType.value !== 'polygon') {
    docNotice.value = '正多边形的顶点数由“边数”决定，不能单独增删'
    return { deleted: false }
  }
  const points = graphRawPoints.value.slice()
  const count = Math.floor(points.length / 2)
  if (count <= 3) {
    docNotice.value = '多边形至少保留 3 个顶点'
    return { deleted: false }
  }
  const at = Math.max(0, Math.min(count - 1, Math.round(index ?? graphPointIndex.value)))
  points.splice(at * 2, 2)
  if (graphEdit.value) {
    graphEdit.value = { ...graphEdit.value, index: Math.max(0, Math.min(at, count - 2)) }
  }
  const rep = await applyGraphPoints(points, `已删除顶点（第 ${at} 点）`)
  return { deleted: !!rep, index: at }
}

function onDocPolygonEnter(p: { id: string }) {
  void enterGraphEdit(p.id)
}

function onDocPolygonExit() {
  exitGraphEdit()
}

function onDocPolygonVertex(p: { id: string; index: number }) {
  if (graphEdit.value?.id === p.id) graphEdit.value = { ...graphEdit.value, index: p.index }
  else graphEdit.value = { id: p.id, index: p.index, locked: false }
  syncGraphPanel()
}

function onDocPolygonPoints(p: { id: string; points: number[] }) {
  if (graphSelected.value?.id !== p.id) return
  void applyGraphPoints(p.points, '已移动多边形顶点')
}

function onDocPolygonDistances(p: { id: string; distances: number[] }) {
  if (graphSelected.value?.id !== p.id) return
  void applyGraphDistances(p.distances, '已调整正多边形顶点距离')
}

/**
 * 组件定义（`<component>` 根元素）属性编辑。
 * 官方面板里 mask / hitTestSource（ChildObjectInput）、reversedMask、fitSize、
 * extentionId 都是**组件定义根**上的属性，不是元件实例上的，所以走 `element: ''`
 * 的命令（命令层已支持空元素 = 组件根），实例面板不碰它们。
 */
type ComponentPropField = {
  key: string
  label: string
  kind: 'child' | 'bool' | 'text'
  hint?: string
}
const COMPONENT_PROP_FIELDS: ComponentPropField[] = [
  { key: 'mask', label: 'mask（遮罩子元件）', kind: 'child' },
  { key: 'hitTest', label: 'hitTestSource（点击测试子元件）', kind: 'child' },
  { key: 'reversedMask', label: 'reversedMask（反向遮罩）', kind: 'bool' },
  { key: 'fitSize', label: 'fitSize（尺寸跟随内容）', kind: 'bool' },
  { key: 'extentionId', label: 'extentionId（扩展 id）', kind: 'text' },
]
const componentPropsOpen = ref(false)
const componentPropsDraft = ref<Record<string, string>>({})
const componentPropsError = ref('')
const componentPropsBusy = ref(false)

/** 组件定义里可被 mask/hitTest 引用的子元件（显示列表里的直接子级）。 */
const componentChildChoices = computed(() => {
  const comp = doc.value
  if (!comp) return [] as { id: string; label: string }[]
  const out: { id: string; label: string }[] = []
  for (const e of comp.elements ?? []) {
    if (e.depth !== 1 || !e.id) continue
    out.push({ id: e.id, label: `${e.id}${e.name ? ` (${e.name})` : ''} · ${e.kind}` })
  }
  return out
})

function setComponentPropBool(key: string, ev: Event) {
  const el = ev.target as HTMLInputElement | null
  componentPropsDraft.value[key] = el?.checked ? 'true' : ''
}

/** `pkg/Name`（不带 .xml），用来比较“当前打开的是不是这个组件”。 */
function componentKeyOf(pkg: string, name: string): string {
  return `${pkg}/${String(name ?? '').replace(/\.xml$/i, '')}`
}

async function openComponentProps(row?: LibraryRow | null) {
  const res = row?.resource
  if (res && res.kind === 'component') {
    const want = componentKeyOf(res.package, res.name)
    const cur = doc.value ? componentKeyOf(doc.value.package, doc.value.component) : ''
    if (want !== cur) {
      // 直接在 Library 上点“组件属性…”时，先把那个组件打开，不要提示“请先打开”。
      await openDoc({ package: res.package, name: res.name })
    }
  }
  const comp = doc.value
  if (!comp) {
    status.value = '先打开一个组件文档'
    return { opened: false }
  }
  const root = comp.root_attrs ?? {}
  const draft: Record<string, string> = {}
  for (const f of COMPONENT_PROP_FIELDS) draft[f.key] = String(root[f.key] ?? '')
  componentPropsDraft.value = draft
  componentPropsError.value = ''
  componentPropsOpen.value = true
  return { opened: true }
}

function closeComponentProps() {
  componentPropsOpen.value = false
  componentPropsError.value = ''
}

async function saveComponentProps() {
  const comp = doc.value
  if (!comp) return { saved: false }
  const root = comp.root_attrs ?? {}
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  for (const f of COMPONENT_PROP_FIELDS) {
    const next = String(componentPropsDraft.value[f.key] ?? '').trim()
    const cur = root[f.key]
    if (f.kind === 'bool') {
      const on = next === 'true'
      const wasOn = cur === 'true'
      if (on === wasOn) continue
      if (on) attrs[f.key] = 'true'
      else remove.push(f.key)
      continue
    }
    if (next === (cur ?? '')) continue
    if (next) attrs[f.key] = next
    else if (cur !== undefined) remove.push(f.key)
  }
  if (!Object.keys(attrs).length && !remove.length) {
    componentPropsOpen.value = false
    return { saved: false }
  }
  componentPropsBusy.value = true
  componentPropsError.value = ''
  try {
    const rep = await applyDocCommands(
      [
        {
          type: 'set',
          package: comp.package,
          component: comp.component,
          element: '',
          attrs,
          remove,
        },
      ],
      '已更新组件属性',
    )
    if (!rep) {
      componentPropsError.value = docError.value || '写入失败'
      return { saved: false }
    }
    rememberDoc(rep)
    componentPropsOpen.value = false
    return { saved: true }
  } finally {
    componentPropsBusy.value = false
  }
}

// ---------------------------------------------------------------------------
// 图片编辑（官方「图片编辑」对话框）：九宫格 / 平铺。
// 写的是 package.xml 里 <image> 的 `scale` / `scale9grid`，对所有引用它的元件生效，
// 所以走资源端点 /api/resource/scale9，不进文档撤销栈。
// ---------------------------------------------------------------------------
type ImageEditorMode = 'normal' | '9grid' | 'tile'
const IMAGE_EDITOR_BOX = 300
const imageEditor = ref<{
  open: boolean
  package: string
  id: string
  name: string
  url: string
  width: number
  height: number
  busy: boolean
  error: string
} | null>(null)
const imageEditorDraft = ref<{
  mode: ImageEditorMode
  x: string
  y: string
  w: string
  h: string
}>({ mode: 'normal', x: '', y: '', w: '', h: '' })
const imageEditorNotice = ref('')

function imageEditorInt(key: 'x' | 'y' | 'w' | 'h'): number {
  const n = Number(String(imageEditorDraft.value[key] ?? '').trim())
  return Number.isFinite(n) ? Math.round(n) : 0
}

/** 已填好的九宫格（四项都是整数且宽高为正）；不合法时 null。 */
const imageEditorGrid = computed<[number, number, number, number] | null>(() => {
  const x = imageEditorInt('x')
  const y = imageEditorInt('y')
  const w = imageEditorInt('w')
  const h = imageEditorInt('h')
  if (w <= 0 || h <= 0) return null
  return [x, y, w, h]
})

/** 预览区：图片按最大 300px 等比缩放，四条线用同一个比例换算。 */
const imageEditorView = computed(() => {
  const e = imageEditor.value
  if (!e || !e.width || !e.height) return null
  const fit = Math.min(1, IMAGE_EDITOR_BOX / Math.max(e.width, e.height))
  const g = imageEditorGrid.value
  return {
    fit,
    w: Math.round(e.width * fit),
    h: Math.round(e.height * fit),
    left: g ? Math.round(g[0] * fit) : 0,
    top: g ? Math.round(g[1] * fit) : 0,
    right: g ? Math.round((g[0] + g[2]) * fit) : 0,
    bottom: g ? Math.round((g[1] + g[3]) * fit) : 0,
  }
})

/** 右侧“拉伸后”预览：用 CSS border-image 画九宫格，改一条线就能立刻看到效果。 */
const imageEditorPreviewStyle = computed(() => {
  const e = imageEditor.value
  const g = imageEditorGrid.value
  if (!e || !g || !e.width || !e.height) return null
  const [x, y, w, h] = g
  const right = Math.max(0, e.width - x - w)
  const bottom = Math.max(0, e.height - y - h)
  return {
    borderImageSource: `url("${e.url}")`,
    borderImageSlice: `${y} ${right} ${bottom} ${x} fill`,
    borderImageWidth: `${y}px ${right}px ${bottom}px ${x}px`,
    borderImageRepeat: 'stretch',
    width: '220px',
    height: '140px',
  }
})

async function openImageEditor(row?: LibraryRow | null) {
  return openImageEditorFor(row?.resource?.package ?? '', row?.resource?.id ?? '')
}

/** 按 包 + 资源 id 打开图片编辑对话框（Library 右键、元件面板、测试脚本都走这里）。 */
async function openImageEditorFor(packageName: string, id: string) {
  if (!packageName || !id) {
    status.value = '先选一张图片资源'
    return { opened: false }
  }
  let res: Res | undefined
  try {
    const list = await api.resources(project, packageName)
    res = list.resources.find((r) => r.id === id || r.name === id)
  } catch (err) {
    status.value = err instanceof Error ? err.message : String(err)
    return { opened: false }
  }
  if (!res) {
    status.value = `找不到资源 ${packageName}/${id}`
    return { opened: false }
  }
  if (res.kind !== 'image') {
    status.value = `${res.name} 不是图片资源，没有九宫格设置`
    return { opened: false }
  }
  const width = res.width ?? 0
  const height = res.height ?? 0
  const mode: ImageEditorMode =
    res.scale === '9grid' ? '9grid' : res.scale === 'tile' ? 'tile' : 'normal'
  const saved = Array.isArray(res.scale9) && res.scale9.length === 4 ? res.scale9 : null
  const fallback = {
    x: width ? Math.round(width / 4) : 0,
    y: height ? Math.round(height / 4) : 0,
    w: width ? Math.max(1, Math.round(width / 2)) : 1,
    h: height ? Math.max(1, Math.round(height / 2)) : 1,
  }
  const grid = saved
    ? { x: saved[0], y: saved[1], w: saved[2], h: saved[3] }
    : fallback
  imageEditorDraft.value = {
    mode,
    x: String(grid.x),
    y: String(grid.y),
    w: String(grid.w),
    h: String(grid.h),
  }
  imageEditor.value = {
    open: true,
    package: packageName,
    id: res.id,
    name: res.name,
    url: assetUrl({ project, package: packageName, id: res.id }),
    width,
    height,
    busy: false,
    error: '',
  }
  imageEditorNotice.value = ''
  return { opened: true, mode, width, height, scale9: saved }
}

/** 从当前选中的图片元件的 src/url 找到资源，打开图片编辑（官方双击图片的入口）。 */
async function openImageEditorForSelected() {
  const el = docSelected.value
  if (!el) return openImageEditor()
  await ensurePackageIds()
  let packageName = doc.value?.package ?? ''
  let id = String(el.attrs.src ?? '')
  const pkgId = String(el.attrs.pkg ?? '')
  if (!id) {
    const parsed = parseUiUrl(String(el.attrs.url ?? ''))
    if (!parsed) {
      status.value = '这个元件没有图片资源（文本/图形等）'
      return { opened: false }
    }
    packageName = packageNameOfId(parsed.packageId)
    id = parsed.id
  } else if (pkgId) {
    packageName = packageNameOfId(pkgId)
  }
  return openImageEditorFor(packageName, id)
}

/** 图片加载完才知道像素尺寸（package.xml 没写 width/height 的 PNG 靠这一步）。 */
function onImageEditorLoaded(ev: Event) {
  const e = imageEditor.value
  const img = ev.target as HTMLImageElement | null
  if (!e || !img) return
  if (!e.width || !e.height) {
    e.width = img.naturalWidth
    e.height = img.naturalHeight
    // 打开时不知道像素尺寸（package.xml 没写 width/height），默认九宫格只是占位；
    // 图片加载完按真实尺寸重算一次四等分。
    const w = Math.max(1, Math.round(e.width / 2))
    const h = Math.max(1, Math.round(e.height / 2))
    imageEditorDraft.value = {
      ...imageEditorDraft.value,
      x: String(Math.max(0, Math.round((e.width - w) / 2))),
      y: String(Math.max(0, Math.round((e.height - h) / 2))),
      w: String(w),
      h: String(h),
    }
  }
}

function setImageEditorField(key: 'x' | 'y' | 'w' | 'h', value: string | number) {
  imageEditorDraft.value = { ...imageEditorDraft.value, [key]: String(value ?? '') }
  return { ...imageEditorDraft.value }
}

function setImageEditorMode(mode: string) {
  const next: ImageEditorMode = mode === '9grid' || mode === 'tile' ? mode : 'normal'
  imageEditorDraft.value = { ...imageEditorDraft.value, mode: next }
  return { mode: next }
}

function closeImageEditor() {
  imageEditor.value = null
  imageEditorNotice.value = ''
}

/** 拖线：把指针位置换算成图片像素（四舍五入到整像素）。 */
let imageEditorDrag: { edge: 'x' | 'y' | 'w' | 'h'; rect: DOMRect } | null = null

function imageEditorLineDown(edge: 'x' | 'y' | 'w' | 'h', ev: PointerEvent) {
  const target = ev.currentTarget as HTMLElement | null
  const box = target?.parentElement?.getBoundingClientRect()
  if (!box) return
  imageEditorDrag = { edge, rect: box }
  ev.preventDefault()
  ev.stopPropagation()
  window.addEventListener('pointermove', onImageEditorPointerMove)
  window.addEventListener('pointerup', stopImageEditorDrag)
}

function onImageEditorPointerMove(ev: PointerEvent) {
  const drag = imageEditorDrag
  const e = imageEditor.value
  if (!drag || !e) return
  const px = Math.round(((ev.clientX - drag.rect.left) / drag.rect.width) * e.width)
  const py = Math.round(((ev.clientY - drag.rect.top) / drag.rect.height) * e.height)
  const d = imageEditorDraft.value
  const x = imageEditorInt('x')
  const y = imageEditorInt('y')
  const w = imageEditorInt('w')
  const h = imageEditorInt('h')
  if (drag.edge === 'x') {
    d.x = String(Math.max(0, Math.min(px, x + w - 1)))
    d.w = String(Math.max(1, x + w - Math.max(0, Math.min(px, x + w - 1))))
  } else if (drag.edge === 'y') {
    d.y = String(Math.max(0, Math.min(py, y + h - 1)))
    d.h = String(Math.max(1, y + h - Math.max(0, Math.min(py, y + h - 1))))
  } else if (drag.edge === 'w') {
    d.w = String(Math.max(1, Math.min(px, e.width) - x))
  } else {
    d.h = String(Math.max(1, Math.min(py, e.height) - y))
  }
  imageEditorDraft.value = { ...d }
}

function stopImageEditorDrag() {
  imageEditorDrag = null
  window.removeEventListener('pointermove', onImageEditorPointerMove)
  window.removeEventListener('pointerup', stopImageEditorDrag)
}

/** 应用：normal 清掉九宫格、tile 平铺、9grid 写切片；失败保留对话框并显示原因。 */
async function applyImageEditor() {
  const e = imageEditor.value
  if (!e) return { saved: false }
  const mode = imageEditorDraft.value.mode
  const grid = imageEditorGrid.value
  if (mode === '9grid' && !grid) {
    e.error = '九宫格宽高必须是正整数'
    return { saved: false, error: e.error }
  }
  e.busy = true
  e.error = ''
  imageEditorNotice.value = ''
  try {
    const rep = await api.setResourceScale9({
      project,
      package: e.package,
      id: e.id,
      mode,
      scale9grid: mode === '9grid' && grid ? grid.join(',') : undefined,
    })
    if (rep.width && rep.height) {
      e.width = rep.width
      e.height = rep.height
    }
    if (rep.mode === '9grid' && rep.scale9?.length === 4) {
      imageEditorDraft.value = {
        mode: '9grid',
        x: String(rep.scale9[0]),
        y: String(rep.scale9[1]),
        w: String(rep.scale9[2]),
        h: String(rep.scale9[3]),
      }
    }
    status.value =
      rep.mode === '9grid'
        ? `已设置九宫格 ${rep.scale9?.join(',')}：${rep.name}`
        : rep.mode === 'tile'
          ? `已设为平铺：${rep.name}`
          : `已取消缩放设置：${rep.name}`
    await refreshLibrary()
    await reloadActiveDoc()
    imageEditor.value = null
    return { saved: true, mode: rep.mode, scale9: rep.scale9 }
  } catch (err) {
    e.error = err instanceof Error ? err.message : String(err)
    return { saved: false, error: e.error }
  } finally {
    if (imageEditor.value) imageEditor.value.busy = false
  }
}

/** 清除九宫格（对话框里的“清除”按钮）：直接按 normal 写盘。 */
async function clearImageEditorScale9() {
  imageEditorDraft.value = { ...imageEditorDraft.value, mode: 'normal' }
  return applyImageEditor()
}

// ---------------------------------------------------------------------------
// 位图字体编辑（官方 Builder/FontEditDialog.xml + 自建行输入层）
//
// 官方 FontEditDialog 的 list 由代码注入行；这里按 ListItemsEditDialog 的做法，
// 在画布上叠一层与官方列位置一致的 HTML 输入层（列位置来自 FontEdit_item.xml：
// 图片 1–181、字符 184–244、偏移X 245–305、偏移Y 307–367、占位 370–430）。
// 资源级写入不进文档撤销栈（与图片编辑一致）。
// ---------------------------------------------------------------------------
type FontGlyphRow = {
  uid: number
  id: number
  ch: string
  img: string
  x: number
  y: number
  width: number
  height: number
  xoffset: string
  yoffset: string
  xadvance: string
  page: number
  chnl: number
}

const fontEditor = ref<{
  package: string
  id: string
  name: string
  file: string
  hash: string
  format: string
  face: string
  size: string
  lineHeight: string
  defaultAdvance: string
  resizable: boolean
  colored: boolean
  atlas: string
  atlasImage: string
  imageNames: Record<string, string>
  glyphs: FontGlyphRow[]
  selected: number
  busy: boolean
  error: string
  dirty: boolean
  prefilled: boolean
} | null>(null)
const fontEditorView = ref<Comp | null>(null)
const fontEditorAddImage = ref('')
const fontEditorStage = ref<any>(null)
let fontGlyphUid = 1

function fontGlyphRow(g: {
  id: number
  ch: string
  img: string | null
  x: number
  y: number
  width: number
  height: number
  xoffset: number
  yoffset: number
  xadvance: number
  page: number
  chnl: number
}): FontGlyphRow {
  return {
    uid: fontGlyphUid++,
    id: g.id,
    ch: g.ch,
    img: g.img ?? '',
    x: g.x,
    y: g.y,
    width: g.width,
    height: g.height,
    xoffset: String(g.xoffset),
    yoffset: String(g.yoffset),
    xadvance: String(g.xadvance),
    page: g.page,
    chnl: g.chnl,
  }
}

function fontGlyphImageName(g: FontGlyphRow | null | undefined): string {
  if (!g) return ''
  const e = fontEditor.value
  if (!g.img) return e?.atlas ? `${e.atlas}（纹理集）` : ''
  return e?.imageNames[g.img] ?? g.img
}

const fontEditorPreviewUrl = computed(() => {
  const e = fontEditor.value
  if (!e || e.selected < 0) return ''
  const g = e.glyphs[e.selected]
  const id = g?.img || e.atlasImage
  if (!id) return ''
  return assetUrl({ project, package: e.package, id })
})

function fontEditorPrefill(tries = 40) {
  const e = fontEditor.value
  const stage = fontEditorStage.value
  if (!e || !stage) return
  if (!(stage.getScene?.() ?? []).length) {
    if (tries > 0) setTimeout(() => fontEditorPrefill(tries - 1), 120)
    return
  }
  stage.setInput?.('size', e.size)
  stage.setInput?.('xadvance', e.defaultAdvance)
  stage.setComponentPage?.('ttf', 'page', '0')
  stage.setComponentPage?.('resizable', 'button', e.resizable ? '1' : '0')
  stage.setComponentPage?.('colored', 'button', e.colored ? '1' : '0')
  const g = e.selected >= 0 ? e.glyphs[e.selected] : null
  stage.setText?.('imageInfo', fontGlyphImageName(g))
}

function onFontEditorRendered(p: { key: string }) {
  if (!fontEditorView.value || p.key !== 'Builder/FontEditDialog.xml') return
  const e = fontEditor.value
  if (!e || e.prefilled) return
  e.prefilled = true
  setTimeout(() => fontEditorPrefill(0), 60)
}

async function openFontEditorFor(packageName: string, id: string): Promise<boolean> {
  fontEditor.value = {
    package: packageName,
    id,
    name: '',
    file: '',
    hash: '',
    format: 'uibuilder',
    face: '',
    size: '0',
    lineHeight: '0',
    defaultAdvance: '0',
    resizable: false,
    colored: false,
    atlas: '',
    atlasImage: '',
    imageNames: {},
    glyphs: [],
    selected: -1,
    busy: false,
    error: '',
    dirty: false,
    prefilled: false,
  }
  fontEditorAddImage.value = ''
  try {
    const st = await api.fontState(project, packageName, id)
    const images = await api.resources(project, packageName, 'image')
    const imageNames: Record<string, string> = {}
    for (const r of images.resources) imageNames[r.id] = r.name
    if (!fontEditor.value) return false
    fontEditor.value = {
      ...fontEditor.value,
      name: st.name,
      file: st.file,
      hash: st.hash,
      format: st.format,
      face: st.face,
      size: String(st.size),
      lineHeight: String(st.lineHeight),
      defaultAdvance: String(st.defaultAdvance),
      resizable: st.resizable,
      colored: st.colored,
      atlas: st.atlas ?? '',
      atlasImage: st.atlasImage ?? '',
      imageNames,
      glyphs: st.glyphs.map(fontGlyphRow),
      selected: st.glyphs.length ? 0 : -1,
    }
    fontEditorView.value = await api.component(project, 'Builder', 'FontEditDialog.xml')
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err)
    status.value = msg
    fontEditor.value = null
    fontEditorView.value = null
    return false
  }
  await nextTick()
  setTimeout(() => fontEditorPrefill(), 260)
  return true
}

async function openFontEditor(row?: LibraryRow | null): Promise<boolean> {
  const res = row?.resource
  if (!res) {
    status.value = '先选一个字体资源'
    return false
  }
  if (res.kind !== 'font') {
    status.value = `${res.name} 不是字体资源`
    return false
  }
  if (!/\.fnt$/i.test(res.name)) {
    status.value = 'TTF 字体请用「字体信息」对话框（当前只接了位图 .fnt）'
    return false
  }
  return openFontEditorFor(res.package, res.id)
}

function closeFontEditor() {
  if (fontEditor.value?.busy) return
  fontEditor.value = null
  fontEditorView.value = null
  fontEditorStage.value = null
}

function fontEditorPick(index: number) {
  const e = fontEditor.value
  if (!e) return
  e.selected = Math.max(0, Math.min(e.glyphs.length - 1, index))
  fontEditorStage.value?.setText?.('imageInfo', fontGlyphImageName(e.glyphs[e.selected]))
}

function fontEditorMarkDirty() {
  if (fontEditor.value) fontEditor.value.dirty = true
}

function onFontGlyphField(index: number, key: 'ch' | 'xoffset' | 'yoffset' | 'xadvance', ev: Event) {
  const e = fontEditor.value
  if (!e) return
  const g = e.glyphs[index]
  if (!g) return
  const input = ev.target as HTMLInputElement
  g[key] = input.value
  fontEditorMarkDirty()
  if (key === 'ch') {
    fontEditorStage.value?.setText?.('imageInfo', fontGlyphImageName(g))
  }
}

function fontEditorAddGlyph(img = '', ch = ''): boolean {
  const e = fontEditor.value
  if (!e) return false
  // 拖入图片时如果末尾是一条空图片行，直接给它填图，避免重复空行。
  const empty = e.glyphs.findIndex((g) => !g.img && !g.ch && g.id === 0)
  if (img && empty >= 0) {
    e.glyphs[empty].img = img
    e.selected = empty
  } else {
    e.glyphs.push({
      uid: fontGlyphUid++,
      id: 0,
      ch,
      img,
      x: 0,
      y: 0,
      width: 0,
      height: 0,
      xoffset: '0',
      yoffset: '0',
      xadvance: '0',
      page: 0,
      chnl: 15,
    })
    e.selected = e.glyphs.length - 1
  }
  fontEditorMarkDirty()
  fontEditorStage.value?.setText?.('imageInfo', fontGlyphImageName(e.glyphs[e.selected]))
  return true
}

/** 对话框里的图片下拉（浏览器壳没有把 Library 做成可拖进模态窗，这里给一个等价入口）。 */
function fontEditorAddFromPicker(): boolean {
  const id = fontEditorAddImage.value
  if (!id) return false
  const ok = fontEditorAddGlyph(id)
  if (ok) fontEditorAddImage.value = ''
  return ok
}

function fontEditorDeleteGlyph(): boolean {
  const e = fontEditor.value
  if (!e || e.selected < 0) return false
  e.glyphs.splice(e.selected, 1)
  e.selected = Math.min(e.selected, e.glyphs.length - 1)
  fontEditorMarkDirty()
  return true
}

function fontEditorToggleFlag(key: 'resizable' | 'colored') {
  const e = fontEditor.value
  if (!e) return
  e[key] = !e[key]
  e.dirty = true
  fontEditorStage.value?.setComponentPage?.(key, 'button', e[key] ? '1' : '0')
}

/** 冒烟/脚本入口：改一行字形字段（不经过 DOM 事件）。 */
function setFontGlyphField(
  index: number,
  key: 'ch' | 'xoffset' | 'yoffset' | 'xadvance',
  value: string,
) {
  const e = fontEditor.value
  const g = e?.glyphs[index]
  if (!e || !g) return false
  g[key] = String(value)
  fontEditorMarkDirty()
  fontEditorStage.value?.setText?.('imageInfo', fontGlyphImageName(g))
  return { ...g }
}

/** 冒烟/脚本入口：改字体级字段。 */
function setFontEditorField(
  key: 'size' | 'lineHeight' | 'defaultAdvance',
  value: string,
) {
  const e = fontEditor.value
  if (!e) return false
  e[key] = String(value)
  e.dirty = true
  fontEditorStage.value?.setInput?.(key === 'defaultAdvance' ? 'xadvance' : key, String(value))
  return { ...e, glyphs: e.glyphs.map((g) => ({ ...g })) }
}

function fontEditorInt(value: string): number {
  const n = Number(String(value ?? '').trim())
  return Number.isFinite(n) ? Math.round(n) : 0
}

async function applyFontEditor(closeAfter = false): Promise<{ saved: boolean; error?: string }> {
  const e = fontEditor.value
  if (!e || e.busy) return { saved: false }
  const glyphs: {
    id: number
    ch?: string
    img?: string
    x: number
    y: number
    width: number
    height: number
    xoffset: number
    yoffset: number
    xadvance: number
    page: number
    chnl: number
  }[] = []
  const ids = new Set<number>()
  for (let i = 0; i < e.glyphs.length; i += 1) {
    const g = e.glyphs[i]
    // 不去 trim：空格（U+0020）也是合法字符。
    const ch = String(g.ch ?? '')
    let id = g.id
    if (ch) {
      const chars = Array.from(ch)
      if (chars.length !== 1) {
        e.error = `第 ${i + 1} 行的字符必须是单个字符`
        return { saved: false, error: e.error }
      }
      id = ch.codePointAt(0) ?? 0
    }
    if (!id && !ch) {
      e.error = `第 ${i + 1} 行还没有字符`
      return { saved: false, error: e.error }
    }
    if (e.format === 'uibuilder' && !g.img) {
      e.error = `第 ${i + 1} 行没有图片资源`
      return { saved: false, error: e.error }
    }
    if (ids.has(id)) {
      e.error = `字符 ${String.fromCodePoint(id)}（id=${id}）重复`
      return { saved: false, error: e.error }
    }
    ids.add(id)
    glyphs.push({
      id,
      ch: ch || undefined,
      img: g.img || undefined,
      x: g.x,
      y: g.y,
      width: g.width,
      height: g.height,
      xoffset: fontEditorInt(g.xoffset),
      yoffset: fontEditorInt(g.yoffset),
      xadvance: fontEditorInt(g.xadvance),
      page: g.page,
      chnl: g.chnl,
    })
  }
  e.busy = true
  e.error = ''
  try {
    const rep = await api.saveFont({
      project,
      package: e.package,
      id: e.id,
      expect: e.hash,
      size: fontEditorInt(e.size),
      lineHeight: fontEditorInt(e.lineHeight),
      defaultAdvance: fontEditorInt(e.defaultAdvance),
      resizable: e.resizable,
      colored: e.colored,
      glyphs,
    })
    e.hash = rep.hash
    e.dirty = false
    // closeFontEditor 会拒绝在 busy 时关闭，先落回空闲再关。
    e.busy = false
    status.value = `已保存字体 ${e.name}（${rep.glyphCount} 个字符）`
    if (closeAfter) closeFontEditor()
    return { saved: true }
  } catch (err) {
    e.error = err instanceof Error ? err.message : String(err)
    return { saved: false, error: e.error }
  } finally {
    if (fontEditor.value) fontEditor.value.busy = false
  }
}

function onFontEditorHit(p: { raw: any; owner: any; comp?: any }) {
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  const title = String(p.raw?.text ?? p.comp?.text ?? '')
  if (name === 'save' || title === '保存') void applyFontEditor(true)
  else if (name === 'apply' || title === '应用') void applyFontEditor(false)
  else if (name === 'cancel' || title === '取消') closeFontEditor()
  else if (name === 'deleteChar') fontEditorDeleteGlyph()
  else if (name === 'resizable') fontEditorToggleFlag('resizable')
  else if (name === 'colored') fontEditorToggleFlag('colored')
}

// ---------------------------------------------------------------------------
// 分支包副本（官方：项目设置建分支 → 切到分支 → 资源库右键包「创建分支」）
//
// `.package_branch.xml` 是空的 `branchDescription > resources` 骨架；官方分支只放
// 与主干有差别的内容，所以这里不复制主干资源。分支编辑/切换仍是后续工作。
// ---------------------------------------------------------------------------
const branchPackage = ref<{
  packageName: string
  branches: string[]
  existing: { branch: string; file: string; resources: number }[]
  branch: string
  newBranch: string
  busy: boolean
  error: string
  notice: string
} | null>(null)
const branchPackageNewName = ref('')

async function openBranchPackage(row?: LibraryRow | null): Promise<boolean> {
  const packageName =
    row?.packageName ?? row?.folder?.package ?? row?.resource?.package ?? ''
  if (!packageName) {
    status.value = '先选一个包'
    return false
  }
  branchPackageNewName.value = ''
  try {
    const [b, existing] = await Promise.all([
      api.branches(project),
      api.branchPackages(project, packageName),
    ])
    const done = new Set(existing.branches.map((x) => x.branch))
    const first =
      activeBranch.value && !done.has(activeBranch.value)
        ? activeBranch.value
        : b.branches.find((name) => !done.has(name)) ?? b.branches[0] ?? ''
    branchPackage.value = {
      packageName,
      branches: b.branches,
      existing: existing.branches,
      branch: first,
      newBranch: '',
      busy: false,
      error: '',
      notice: existing.branches.length
        ? `已有 ${existing.branches.length} 个分支副本`
        : '',
    }
    return true
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
    branchPackage.value = null
    return false
  }
}

function closeBranchPackage() {
  if (branchPackage.value?.busy) return
  branchPackage.value = null
  branchPackageNewName.value = ''
}

function branchPackageExisting(name: string) {
  return branchPackage.value?.existing.some((x) => x.branch === name) ?? false
}

async function createBranchPackage(): Promise<{ created: boolean; error?: string }> {
  const st = branchPackage.value
  if (!st || st.busy) return { created: false }
  st.busy = true
  st.error = ''
  st.notice = ''
  try {
    let branch = st.branch
    const fresh = branchPackageNewName.value.trim()
    if (fresh) {
      if (!/^[A-Za-z0-9_-]+$/.test(fresh)) {
        st.error = '分支名只能是 ASCII 字母/数字/下划线/短横线'
        return { created: false, error: st.error }
      }
      if (!st.branches.includes(fresh)) {
        await api.editBranch({ project, action: 'create', name: fresh })
        st.branches = [...st.branches, fresh].sort()
        if (!branchList.value.includes(fresh)) {
          branchList.value = [...branchList.value, fresh].sort()
        }
      }
      branch = fresh
      branchPackageNewName.value = ''
    }
    if (!branch) {
      st.error = '没有可用的分支；先新建一个分支'
      return { created: false, error: st.error }
    }
    if (branchPackageExisting(branch)) {
      st.error = `分支包已存在：${branch}/${st.packageName}`
      return { created: false, error: st.error }
    }
    const rep = await api.createPackageBranch({
      project,
      branch,
      package: st.packageName,
      dry_run: false,
    })
    st.existing = [
      ...st.existing,
      { branch: rep.branch, file: rep.file, resources: rep.resources },
    ].sort((a, b) => a.branch.localeCompare(b.branch))
    st.branch = branch
    st.notice = `已创建 ${rep.branch}/${rep.package}（空分支包）`
    status.value = `已创建分支包 ${rep.branch}/${rep.package}`
    return { created: true }
  } catch (e) {
    st.error = e instanceof Error ? e.message : String(e)
    return { created: false, error: st.error }
  } finally {
    if (branchPackage.value) branchPackage.value.busy = false
  }
}

// ---------------------------------------------------------------------------
// 分支切换 / 分支内编辑
//
// 官方分支是主干的“部分替换”：assets_<branch>/<pkg>/package_branch.xml 里出现的
// 资源按 类型+path+name 覆盖主干。后端按活跃分支返回叠加后的工程视图；这里只负责
// 选择分支、刷新 Library/文档，以及把主干资源复制进分支（copy-on-write 入口）。
// ---------------------------------------------------------------------------
async function refreshBranchList(): Promise<void> {
  try {
    const st = await api.branchActive(project)
    branchList.value = st.branches
  } catch (e) {
    branchManagerError.value = e instanceof Error ? e.message : String(e)
  }
}

async function initBranch(): Promise<void> {
  let target: string | null = null
  if (params.has('branch')) {
    target = branchParam === 'main' ? '' : branchParam
  } else {
    let stored: string | null = null
    try {
      stored = localStorage.getItem(BRANCH_KEY)
    } catch {
      stored = null
    }
    if (stored !== null) target = stored
  }
  try {
    const cur = await api.branchActive(project)
    branchList.value = cur.branches
    const want = target ?? (cur.branch || '')
    if (want !== cur.branch) {
      const st = await api.setActiveBranch(project, want)
      activeBranch.value = st.branch
      branchList.value = st.branches
    } else {
      activeBranch.value = cur.branch
    }
  } catch (e) {
    // 本地记录的分支已被删除 / 服务端状态失效：退回主干，不让整个编辑器打不开。
    activeBranch.value = ''
    try {
      const st = await api.setActiveBranch(project, '')
      branchList.value = st.branches
    } catch {
      branchList.value = []
    }
    status.value = `分支初始化失败，已回主干：${e instanceof Error ? e.message : String(e)}`
  }
  try {
    localStorage.setItem(BRANCH_KEY, activeBranch.value)
  } catch {
    // localStorage 不可用时仅本次会话生效
  }
}

async function setActiveBranch(name: string): Promise<boolean> {
  if (branchBusy.value) return false
  const target = name.trim() === 'main' ? '' : name.trim()
  if (target === activeBranch.value) return true
  if (docDirty.value.length) {
    const ok = window.confirm('切换分支会重新加载已打开的文档，未保存的修改会丢失。继续？')
    if (!ok) return false
  }
  branchBusy.value = true
  branchManagerError.value = ''
  try {
    const st = await api.setActiveBranch(project, target)
    activeBranch.value = st.branch
    branchList.value = st.branches
    try {
      localStorage.setItem(BRANCH_KEY, st.branch)
    } catch {
      // ignore
    }
    const url = new URL(location.href)
    if (st.branch) url.searchParams.set('branch', st.branch)
    else url.searchParams.delete('branch')
    history.replaceState(null, '', url)
    // 文档可能来自另一个分支；重新载入并清掉撤销栈，避免把逆命令写回错的分支。
    for (const tab of docs.value) {
      tab.undo = []
      tab.redo = []
      try {
        const c = await api.component(project, tab.comp.package, tab.comp.component)
        tab.comp = c
        tab.selected = tab.selected.filter((id) => c.elements.some((e) => e.id === id))
        if (!tab.selected.length) tab.selected = [c.elements[0]?.id ?? '']
      } catch {
        // 分支里没有这个组件时保留旧画面，不阻断切换。
      }
    }
    await load()
    if (showLibrary) {
      try {
        library.value = await api.component(project, 'Builder', 'LibraryView.xml')
        await nextTick()
      } catch {
        // 忽略：Library 组合加载失败不影响分支状态
      }
    }
    await refreshLibrary()
    void loadEditorPanels()
    void refreshDocAddResources()
    status.value = st.branch ? `分支：${st.branch}` : '分支：主干'
    return true
  } catch (e) {
    branchManagerError.value = e instanceof Error ? e.message : String(e)
    status.value = branchManagerError.value
    return false
  } finally {
    branchBusy.value = false
  }
}

function openBranchManager(): void {
  branchManagerOpen.value = true
  branchManagerError.value = ''
  void refreshBranchList()
}

function closeBranchManager(): void {
  branchManagerOpen.value = false
}

async function createBranchFromManager(): Promise<void> {
  const name = window.prompt('新分支名（assets_<name>）', 'dev')
  if (!name?.trim()) return
  try {
    await api.editBranch({ project, action: 'create', name: name.trim() })
    await refreshBranchList()
    status.value = `分支 +${name.trim()}`
  } catch (e) {
    branchManagerError.value = e instanceof Error ? e.message : String(e)
  }
}

/** 把一行 Library 资源复制到当前分支；之后打开/编辑该资源只写分支文件。 */
async function copyRowToBranch(row?: LibraryRow | null): Promise<boolean> {
  const res = row?.resource
  if (!res) {
    status.value = '先在 Library 选一个资源'
    return false
  }
  if (!activeBranch.value) {
    status.value = '先切换到分支再复制资源'
    return false
  }
  if (res.branchOwned) {
    status.value = `${res.name} 已在分支 ${activeBranch.value}`
    return true
  }
  if (branchBusy.value) return false
  branchBusy.value = true
  try {
    const rep = await api.copyResourceToBranch({
      project,
      branch: activeBranch.value,
      package: res.package,
      id: res.id,
    })
    const tab = docs.value.find((d) => d.key === `${res.package}/${res.name}`)
    if (tab) {
      try {
        tab.comp = await api.component(project, res.package, res.name)
        tab.undo = []
        tab.redo = []
      } catch {
        // 保持旧画面
      }
    }
    await refreshLibrary()
    status.value = `已复制到分支 ${rep.branch}：${rep.path}${rep.name}`
    return true
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
    return false
  } finally {
    branchBusy.value = false
  }
}

async function copySelectedToBranch(): Promise<boolean> {
  return copyRowToBranch(librarySelectedRow.value)
}

async function applyTypeAttrs(
  attrs: Record<string, string>,
  remove: string[],
  label: string,
): Promise<CommandReport | null> {
  const s = docSelected.value
  if (!s) return null
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value?.package ?? '',
        component: doc.value?.component ?? '',
        element: s.id || s.name,
        attrs,
        remove,
      },
    ],
    label,
  )
  if (rep) rememberDoc(rep)
  return rep
}

async function toggleTypeBool(b: BoolSpec) {
  const s = docSelected.value
  if (!s) return
  const on = boolValue(s.attrs, b)
  const next = !on
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  if (b.special === 'mainGrid') {
    if (next) attrs.mainGridIndex = '0'
    else remove.push('mainGridIndex')
  } else if (next === b.defaultValue) {
    if (s.attrs[b.attr] !== undefined) remove.push(b.attr)
  } else {
    attrs[b.attr] = next ? 'true' : 'false'
  }
  if (b.pageController) {
    typePanelPageOverride.value = {
      ...typePanelPageOverride.value,
      [b.pageController]: next ? (b.pageOn ?? '1') : (b.pageOff ?? '0'),
    }
  } else {
    setTypePage(b.control, 'button', next ? '1' : '0')
  }
  if (!Object.keys(attrs).length && !remove.length) return
  await applyTypeAttrs(attrs, remove, `已切换 ${b.control}`)
}

async function applyTypeRadio(r: RadioSpec, value: string) {
  const s = docSelected.value
  if (!s) return
  typePanelPageOverride.value = {
    ...typePanelPageOverride.value,
    [r.pageController]: radioPage(r, value),
  }
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  if (value === r.defaultValue) {
    if (s.attrs[r.attr] !== undefined) remove.push(r.attr)
  } else {
    attrs[r.attr] = value
  }
  if (!Object.keys(attrs).length && !remove.length) return
  await applyTypeAttrs(attrs, remove, `已设置 ${r.attr}`)
}

async function applyTypeEnum(spec: EnumSpec, value: string, label: string) {
  const s = docSelected.value
  if (!s) return
  setTypeCombo(spec.control, spec.options.map((o) => o.label), label)
  if (spec.pageController && spec.pageByValue) {
    typePanelPageOverride.value = {
      ...typePanelPageOverride.value,
      [spec.pageController]: spec.pageByValue[value] ?? '0',
    }
  }
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  if ((spec.removeValues ?? []).includes(value)) {
    if (s.attrs[spec.attr] !== undefined) remove.push(spec.attr)
  } else attrs[spec.attr] = value
  if (s.kind === 'graph' && spec.attr === 'type') {
    if (value === 'polygon' && evenPoints(s.attrs.points).length < 6) {
      attrs.points = serializePoints(defaultPolygonPoints(...size(s.attrs.size)))
    }
    if (value !== 'polygon' && value !== 'regular' && value !== 'regular_polygon') {
      if (graphEdit.value?.id === s.id) graphEdit.value = null
    }
  }
  if (!Object.keys(attrs).length && !remove.length) return
  const rep = await applyTypeAttrs(attrs, remove, `已设置 ${spec.control}`)
  if (rep && s.kind === 'graph') {
    if (value === 'polygon' || value === 'regular' || value === 'regular_polygon') {
      if (graphEdit.value?.id !== s.id) graphEdit.value = { id: s.id, index: 0, locked: false }
      await nextTick()
      syncGraphPanel()
    }
  }
}

async function onTypeColorInput(box: TypeColorBox, e: Event) {
  const s = docSelected.value
  const spec = colorSpec(s?.kind, box.control)
  if (!s || !spec) return
  const input = e.target as HTMLInputElement
  const value = colorFromInput(input.value, s.attrs[spec.attr])
  const local = typeColorBoxes.value.find((c) => c.control === box.control)
  if (local) local.value = input.value
  await applyTypeAttrs({ [spec.attr]: value }, [], `已设置 ${spec.attr}`)
}

async function onTypeControllerChange(box: TypeControllerBox, e: Event) {
  const s = docSelected.value
  if (!s) return
  const input = e.target as HTMLSelectElement
  const value = input.value.trim()
  const local = typeControllerBoxes.value.find((c) => c.control === box.control)
  if (local) local.value = value
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  if (value) attrs[box.attr] = value
  else if (s.attrs[box.attr] !== undefined) remove.push(box.attr)
  if (!Object.keys(attrs).length && !remove.length) return
  await applyTypeAttrs(
    attrs,
    remove,
    value ? `已设置 ${box.attr} = ${value}` : `已清除 ${box.attr}`,
  )
  refreshTypeControllerBoxes()
}

function onTypePanelHit(p: { raw: any; owner: any; comp?: any; clientX?: number; clientY?: number }) {
  const s = docSelected.value
  if (!s) return
  const control = typePanelControlAt(p)
  const name = String(control?.name ?? p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (s.kind === 'list' && name === 'scrollEdit') {
    void openScrollSettings('list')
    return
  }
  if (s.kind === 'component' && name === 'scrollEdit') {
    void openScrollSettings('component')
    return
  }
  if (s.kind === 'list' && name === 'layoutEdit') {
    void openListLayout()
    return
  }
  if (s.kind === 'list' && name === 'treeOption') {
    void openListTree()
    return
  }
  if (s.kind === 'list' && name === 'editItems') {
    void openListItems()
    return
  }
  if (s.kind === 'graph') {
    if (name === 'polygonEdit') {
      void graphToggleEdit()
      return
    }
    if (name === 'resetAll') {
      void graphResetDistances()
      return
    }
    if (name === 'shapeLocked') {
      graphToggleLock()
      return
    }
  }
  const e = enumSpec(s.kind, name)
  if (e) {
    void maybeOpenCombo(control, typePanel.value, typePanelStage.value)
    return
  }
  const b = boolSpec(s.kind, name)
  if (b) {
    void toggleTypeBool(b)
    return
  }
  const r = radioSpec(s.kind, name)
  if (r) {
    const hit = r.controls.find((c) => c.control === name)
    if (hit) void applyTypeRadio(r, hit.value)
    return
  }
  if (s.kind === 'image' && (name === 'flipHZ' || name === 'flipVT')) {
    const cur = String(s.attrs.flip ?? '')
    const hz = cur === 'hz' || cur === 'both'
    const vt = cur === 'vt' || cur === 'both'
    const nh = name === 'flipHZ' ? !hz : hz
    const nv = name === 'flipVT' ? !vt : vt
    const next = nh && nv ? 'both' : nh ? 'hz' : nv ? 'vt' : ''
    setTypePage(name, 'button', (name === 'flipHZ' ? nh : nv) ? '1' : '0')
    const attrs: Record<string, string> = {}
    const remove: string[] = []
    if (next) attrs.flip = next
    else remove.push('flip')
    void applyTypeAttrs(attrs, remove, '已切换翻转')
  }
}

async function saveTypePanel() {
  const s = docSelected.value
  const stage = typePanelStage.value
  if (!s || !stage) return
  const spec = panelSpec(s.kind)
  if (!spec) return
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  const values = new Set<string>()
  const val = (control: string) => String(stage.getInput?.(control) ?? '')
  for (const f of spec.inputs) {
    values.add(f.control)
    const v = val(f.control)
    const before = s.attrs[f.attr] ?? f.defaultValue ?? ''
    if (v === before) continue
    if (v === '') {
      if (f.allowEmpty) attrs[f.attr] = ''
      else remove.push(f.attr)
      continue
    }
    attrs[f.attr] = v
  }
  for (const c of spec.combined) {
    c.controls.forEach((control) => values.add(control))
    const next = c.controls.map(val)
    const before = combinedPrefill(c, s.attrs)
    if (next.join('\u0001') === before.join('\u0001')) continue
    const built = combinedBuild(c, next, s.attrs)
    const attr = combinedAttr(c)
    if (built === null) {
      if (s.attrs[attr] !== undefined) remove.push(attr)
    } else {
      attrs[attr] = built
    }
  }
  if (s.kind === 'graph') {
    // 这三个控件不是同名 XML 属性：pointX/pointY 是 points 的一项，
    // distance 是 distances 的一项；先占住名字，避免走下面的同名兜底。
    values.add('pointX')
    values.add('pointY')
    values.add('distance')
    const idx = graphPointIndex.value
    if (graphType.value === 'polygon') {
      const points = graphRawPoints.value.slice()
      if (points.length >= 6) {
        const px = Number(val('pointX'))
        const py = Number(val('pointY'))
        const ox = points[idx * 2] ?? 0
        const oy = points[idx * 2 + 1] ?? 0
        const nx = Number.isFinite(px) ? Math.round(px) : ox
        const ny = Number.isFinite(py) ? Math.round(py) : oy
        if (nx !== ox || ny !== oy) {
          points[idx * 2] = nx
          points[idx * 2 + 1] = ny
          attrs.points = serializePoints(points)
        }
      }
    } else if (graphType.value === 'regular' || graphType.value === 'regular_polygon') {
      // 边数也可能同时被改：distances 必须跟新的 sides 对齐，否则发布/运行时会按
      // 官方 RegularPolygonMesh 的“distances.Length < sides”拒绝绘制。
      const rawSides = Math.round(Number(val('sides')))
      const sides = Number.isFinite(rawSides)
        ? Math.max(3, Math.min(64, rawSides))
        : graphSides.value
      const ds = normalizeDistances(graphRawDistances.value.join(','), sides)
      const raw = Number(val('distance'))
      if (Number.isFinite(raw) && idx < sides) ds[idx] = Math.max(0, Math.min(1, raw))
      const ser = serializeDistances(ds, sides)
      const before = s.attrs.distances && s.attrs.distances.trim() ? s.attrs.distances : null
      if (ser !== before) {
        if (ser === null) {
          if (s.attrs.distances !== undefined) remove.push('distances')
        } else attrs.distances = ser
      }
    }
  }
  // 注册表以外：面板里所有 Input 控件按同名属性写回（空值视为未填）。
  for (const el of (stage.getScene?.() ?? []) as any[]) {
    if (el.kind !== 'component' || !String(el.source ?? '').includes('Input/')) continue
    const n = String(el.name ?? '')
    if (!n || values.has(n)) continue
    const v = String(stage.getInput?.(n) ?? '')
    if (v === '') continue
    if (s.attrs[n] !== v) attrs[n] = v
  }
  if (!Object.keys(attrs).length && !remove.length) {
    docNotice.value = '类型属性没有变化'
    return
  }
  const rep = await applyTypeAttrs(
    attrs,
    [...new Set(remove)],
    `已写入 ${Object.keys(attrs).length + remove.length} 个类型属性`,
  )
  if (rep) {
    if (s.kind === 'graph') syncGraphPanel()
    refreshTypeColorBoxes()
    refreshTypeControllerBoxes()
  }
}

function setScrollSettingsInput(name: string, value: string, tries = 40) {
  const ok = scrollSettingsStage.value?.setInput?.(name, value)
  if (!ok && tries > 0) setTimeout(() => setScrollSettingsInput(name, value, tries - 1), 120)
}

function prefillScrollSettings(tries = 40) {
  const st = scrollSettingsStage.value
  const target = scrollSettingsTarget.value
  if (!st || !target || docKeyOf() !== target.docKey) return
  if (!(st.getScene?.() ?? []).length) {
    if (tries > 0) setTimeout(() => prefillScrollSettings(tries - 1), 120)
    return
  }
  let vt = ''
  let hz = ''
  if (target.kind === 'component') {
    // 组件根用的是两个独立属性（官方 ScrollPropsPanel / publish 都读这两个）。
    const root = doc.value?.root_attrs ?? {}
    vt = String(root.vtScrollBarRes ?? '')
    hz = String(root.hzScrollBarRes ?? '')
  } else {
    const s = docSelected.value
    if (!s) return
    ;[vt, hz] = pair(String(s.attrs.scrollBarRes ?? ''))
  }
  setScrollSettingsInput('vtScrollBar', vt)
  setScrollSettingsInput('hzScrollBar', hz)
}

function onScrollSettingsRendered(p: { key: string }) {
  if (!scrollSettings.value || p.key !== 'Builder/ScrollBarSettingDialog.xml') return
  // Stage 每次 render（包括输入框获得焦点）都会发 rendered；只预填一次，
  // 否则用户正在输入的值会被空 attrs 覆盖。
  if (scrollSettingsPrefilled.value) return
  scrollSettingsPrefilled.value = true
  setTimeout(() => prefillScrollSettings(0), 60)
}

/**
 * 官方 `ScrollBarSettingDialog.xml`（vt/hz 两个 ResourceInput）。两处入口：
 * - List 面板的 `scrollEdit` → 写 list 元件的 `scrollBarRes="vt,hz"`；
 * - Com 面板的 `scrollEdit` → 写组件定义根的 `vtScrollBarRes` / `hzScrollBarRes`
 *   （官方 FComponent 只有这两个独立属性，`scrollBarRes` 是 list 专用的合写形式）。
 */
async function openScrollSettings(kind: 'list' | 'component' = 'list') {
  const s = docSelected.value
  if (!doc.value) {
    docNotice.value = '先打开一个组件文档'
    return false
  }
  if (kind === 'list' && (!s || s.kind !== 'list')) {
    docNotice.value = '先选中一个列表'
    return false
  }
  if (kind === 'component' && (!s || s.kind !== 'component')) {
    docNotice.value = '先选中一个组件实例'
    return false
  }
  scrollSettingsError.value = ''
  scrollSettingsPrefilled.value = false
  scrollSettingsTarget.value = {
    docKey: docKeyOf(),
    kind,
    package: doc.value.package,
    component: doc.value.component,
    element: kind === 'component' ? '' : s?.id || s?.name || '',
  }
  try {
    scrollSettings.value = await api.component(project, 'Builder', 'ScrollBarSettingDialog.xml')
  } catch (e) {
    scrollSettingsError.value = e instanceof Error ? e.message : String(e)
    scrollSettings.value = null
    scrollSettingsTarget.value = null
    return false
  }
  await nextTick()
  setTimeout(() => {
    if (scrollSettingsPrefilled.value) return
    scrollSettingsPrefilled.value = true
    prefillScrollSettings()
  }, 260)
  return true
}

function closeScrollSettings() {
  scrollSettings.value = null
  scrollSettingsStage.value = null
  scrollSettingsError.value = ''
  scrollSettingsPrefilled.value = false
  scrollSettingsTarget.value = null
}

async function applyScrollSettings(): Promise<boolean> {
  const s = docSelected.value
  const st = scrollSettingsStage.value
  const target = scrollSettingsTarget.value
  if (!s || !st || !target) return false
  if (docKeyOf() !== target.docKey) {
    scrollSettingsError.value = '文档已切换，取消写入'
    return false
  }
  const vt = String(st.getInput?.('vtScrollBar') ?? '').trim()
  const hz = String(st.getInput?.('hzScrollBar') ?? '').trim()
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  if (target.kind === 'component') {
    const root = doc.value?.root_attrs ?? {}
    const beforeVt = String(root.vtScrollBarRes ?? '')
    const beforeHz = String(root.hzScrollBarRes ?? '')
    if (vt === beforeVt && hz === beforeHz) {
      closeScrollSettings()
      docNotice.value = '滚动条资源没有变化'
      return false
    }
    if (vt) attrs.vtScrollBarRes = vt
    else if (root.vtScrollBarRes !== undefined) remove.push('vtScrollBarRes')
    if (hz) attrs.hzScrollBarRes = hz
    else if (root.hzScrollBarRes !== undefined) remove.push('hzScrollBarRes')
  } else {
    let next = ''
    if (vt && hz) next = `${vt},${hz}`
    else if (vt) next = vt
    else if (hz) next = `,${hz}`
    const before = String(s.attrs.scrollBarRes ?? '')
    if (next === before) {
      closeScrollSettings()
      docNotice.value = '滚动条资源没有变化'
      return false
    }
    if (next) attrs.scrollBarRes = next
    else remove.push('scrollBarRes')
  }
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: target.package,
        component: target.component,
        element: target.element,
        attrs,
        remove,
      },
    ],
    '已设置滚动条资源',
  )
  if (!rep) return false
  rememberDoc(rep)
  closeScrollSettings()
  return true
}

function onScrollSettingsHit(p: { raw: any; owner: any; comp?: any }) {
  hideTooltip()
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  const title = String(p.raw?.text ?? p.comp?.text ?? '')
  if (name === 'n1' || name === 'ok' || name === 'confirm' || title === '确定') {
    void applyScrollSettings()
    return
  }
  if (name === 'n6' || name === 'cancel' || name === 'close' || title === '取消') {
    closeScrollSettings()
  }
}

function onBasicPropsHit(p: { raw: any; owner: any; comp?: any }) {
  const s = docSelected.value
  if (!s) return
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  const toggle = async (attr: string, next: string, label: string) => {
    const rep = await applyDocCommands(
      [
        {
          type: 'set',
          package: doc.value?.package ?? '',
          component: doc.value?.component ?? '',
          element: s.id || s.name,
          attrs: { [attr]: next },
        },
      ],
      label,
    )
    if (rep) rememberDoc(rep)
  }
  if (name === 'visible') {
    const next = s.attrs.visible === 'false' ? 'true' : 'false'
    basicPropsStage.value?.setComponentPage?.('visible', 'button', next === 'false' ? '1' : '0')
    void toggle('visible', next, next === 'false' ? '已设为不可见' : '已设为可见')
  } else if (name === 'grayed') {
    const next = s.attrs.grayed === 'true' ? 'false' : 'true'
    basicPropsStage.value?.setComponentPage?.('grayed', 'button', next === 'true' ? '1' : '0')
    void toggle('grayed', next, next === 'true' ? '已变灰' : '已取消变灰')
  } else if (name === 'touchable') {
    const next = s.attrs.touchable === 'false' ? 'true' : 'false'
    basicPropsStage.value?.setComponentPage?.('touchable', 'button', next === 'false' ? '1' : '0')
    void toggle('touchable', next, next === 'false' ? '已设为不可触摸' : '已设为可触摸')
  }
}

// ---------------------------------------------------------------------------
// List 布局 / 树设置 / 列表项编辑（官方 ListLayoutPropsPanel、TreeSettingsPanel、
// ListItemsEditDialog 的字段与语义）
// ---------------------------------------------------------------------------

function listSelection(): Elem | null {
  const s = docSelected.value
  return s && s.kind === 'list' ? s : null
}

function listTargetOf(s: Elem) {
  return {
    docKey: docKeyOf(),
    package: doc.value?.package ?? '',
    component: doc.value?.component ?? '',
    element: s.id || s.name,
  }
}

function listTargetAlive(target: { docKey: string; element: string } | null): boolean {
  const s = listSelection()
  return !!s && !!target && docKeyOf() === target.docKey && (s.id || s.name) === target.element
}

function listAutoItemDefault(attrs: Record<string, string>): boolean {
  const layout = String(attrs.layout ?? 'column')
  return layout !== 'flow_hz' && layout !== 'flow_vt' && layout !== 'pagination'
}

function syncListLayoutDraft() {
  const s = listSelection()
  if (!s) return
  const auto = s.attrs.autoItemSize ?? s.attrs.autoResizeItem
  listLayoutDraft.value = {
    autoResizeItem:
      auto === undefined ? listAutoItemDefault(s.attrs) : auto === 'true' || auto === '1',
    foldInvisibleItems: (s.attrs.foldInvisibleItems ?? '') === 'true',
    scrollItemToViewOnClick: (s.attrs.scrollItemToViewOnClick ?? '') !== 'false',
  }
}

function setListLayoutPage(control: string, on: boolean) {
  listLayoutStage.value?.setComponentPage?.(control, 'button', on ? '1' : '0')
}

function syncListLayoutPages() {
  const d = listLayoutDraft.value
  setListLayoutPage('autoResizeItem', d.autoResizeItem)
  setListLayoutPage('foldInvisibleItems', d.foldInvisibleItems)
  setListLayoutPage('scrollItemToViewOnClick', d.scrollItemToViewOnClick)
}

function onListLayoutRendered(p: { key: string }) {
  if (!listLayout.value || p.key !== 'Builder/ListLayoutPropsPanel.xml') return
  if (listLayoutPrefilled.value) return
  listLayoutPrefilled.value = true
  setTimeout(() => syncListLayoutPages(), 60)
}

async function openListLayout(): Promise<boolean> {
  const s = listSelection()
  if (!s || !doc.value) {
    docNotice.value = '先选中一个列表'
    return false
  }
  closeListTree()
  listLayoutError.value = ''
  listLayoutPrefilled.value = false
  listLayoutTarget.value = listTargetOf(s)
  syncListLayoutDraft()
  try {
    listLayout.value = await api.component(project, 'Builder', 'ListLayoutPropsPanel.xml')
  } catch (e) {
    listLayoutError.value = e instanceof Error ? e.message : String(e)
    listLayout.value = null
    listLayoutTarget.value = null
    return false
  }
  await nextTick()
  setTimeout(() => {
    if (!listLayoutPrefilled.value) {
      listLayoutPrefilled.value = true
      syncListLayoutPages()
    }
  }, 260)
  return true
}

function closeListLayout() {
  listLayout.value = null
  listLayoutStage.value = null
  listLayoutError.value = ''
  listLayoutPrefilled.value = false
  listLayoutTarget.value = null
}

async function setListLayoutField(
  key: 'autoResizeItem' | 'foldInvisibleItems' | 'scrollItemToViewOnClick',
  on: boolean,
): Promise<boolean> {
  const s = listSelection()
  const target = listLayoutTarget.value
  if (!s || !target || !listTargetAlive(target)) {
    listLayoutError.value = '当前选中的列表已改变'
    return false
  }
  listLayoutDraft.value = { ...listLayoutDraft.value, [key]: on }
  setListLayoutPage(key, on)
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  if (key === 'autoResizeItem') {
    if (on === listAutoItemDefault(s.attrs)) {
      if (s.attrs.autoItemSize !== undefined) remove.push('autoItemSize')
      if (s.attrs.autoResizeItem !== undefined) remove.push('autoResizeItem')
    } else {
      attrs.autoItemSize = on ? 'true' : 'false'
      if (s.attrs.autoResizeItem !== undefined) remove.push('autoResizeItem')
    }
  } else if (key === 'foldInvisibleItems') {
    if (on) {
      if (s.attrs.foldInvisibleItems !== 'true') attrs.foldInvisibleItems = 'true'
    } else if (s.attrs.foldInvisibleItems !== undefined) remove.push('foldInvisibleItems')
  } else if (on) {
    if (s.attrs.scrollItemToViewOnClick !== undefined) remove.push('scrollItemToViewOnClick')
  } else if (s.attrs.scrollItemToViewOnClick !== 'false') {
    attrs.scrollItemToViewOnClick = 'false'
  }
  if (!Object.keys(attrs).length && !remove.length) return true
  const rep = await applyTypeAttrs(attrs, remove, `已设置 ${key}`)
  if (!rep) {
    syncListLayoutDraft()
    syncListLayoutPages()
    return false
  }
  syncListLayoutDraft()
  syncListLayoutPages()
  return true
}

function onListLayoutHit(p: { raw: any; owner: any; comp?: any }) {
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  const d = listLayoutDraft.value
  if (name === 'autoResizeItem') void setListLayoutField('autoResizeItem', !d.autoResizeItem)
  else if (name === 'foldInvisibleItems') {
    void setListLayoutField('foldInvisibleItems', !d.foldInvisibleItems)
  } else if (name === 'scrollItemToViewOnClick') {
    void setListLayoutField('scrollItemToViewOnClick', !d.scrollItemToViewOnClick)
  }
}

function listTreeDefaults(s: Elem) {
  const rawIndent = Number(s.attrs.indent ?? 15)
  const indent = Number.isFinite(rawIndent)
    ? Math.max(0, Math.min(200, Math.round(rawIndent)))
    : 15
  const rawClick = Number(s.attrs.clickToExpand ?? 0)
  const clickToExpand = Number.isFinite(rawClick)
    ? Math.max(0, Math.min(2, Math.round(rawClick)))
    : 0
  return { indent, clickToExpand }
}

function syncListTreeDraft() {
  const s = listSelection()
  if (!s) return
  listTreeDraft.value = listTreeDefaults(s)
}

const TREE_CLICK_LABELS = ['否', '单击', '双击']

function setListTreeInput(name: string, value: string, tries = 40) {
  const ok = listTreeStage.value?.setInput?.(name, value)
  if (!ok && tries > 0) setTimeout(() => setListTreeInput(name, value, tries - 1), 120)
}

function setListTreeCombo(tries = 40) {
  const st = listTreeStage.value
  const label = TREE_CLICK_LABELS[listTreeDraft.value.clickToExpand] ?? '否'
  const itemsOk = st?.setComboBoxItems?.('clickToExpand', TREE_CLICK_LABELS)
  const titleOk = st?.setComboTitle?.('clickToExpand', label)
  if ((!itemsOk || !titleOk) && tries > 0) {
    setTimeout(() => setListTreeCombo(tries - 1), 120)
  }
}

function prefillListTree() {
  setListTreeInput('indent', String(listTreeDraft.value.indent))
  setListTreeCombo()
}

function onListTreeRendered(p: { key: string }) {
  if (!listTree.value || p.key !== 'Builder/TreeSettingsPanel.xml') return
  if (listTreePrefilled.value) return
  listTreePrefilled.value = true
  setTimeout(() => prefillListTree(), 60)
}

async function openListTree(): Promise<boolean> {
  const s = listSelection()
  if (!s || !doc.value) {
    docNotice.value = '先选中一个列表'
    return false
  }
  if ((s.attrs.treeView ?? '') !== 'true') {
    docNotice.value = '先勾选 Tree View 再设置树选项'
    return false
  }
  closeListLayout()
  listTreeError.value = ''
  listTreePrefilled.value = false
  listTreeTarget.value = listTargetOf(s)
  syncListTreeDraft()
  try {
    listTree.value = await api.component(project, 'Builder', 'TreeSettingsPanel.xml')
  } catch (e) {
    listTreeError.value = e instanceof Error ? e.message : String(e)
    listTree.value = null
    listTreeTarget.value = null
    return false
  }
  await nextTick()
  setTimeout(() => {
    if (!listTreePrefilled.value) {
      listTreePrefilled.value = true
      prefillListTree()
    }
  }, 260)
  return true
}

function closeListTree() {
  listTree.value = null
  listTreeStage.value = null
  listTreeError.value = ''
  listTreePrefilled.value = false
  listTreeTarget.value = null
}

function onListTreeHit(p: { raw: any; owner: any; comp?: any }) {
  const owner = p.comp ?? p.owner ?? p.raw
  if (isComboOwner(owner)) {
    void maybeOpenCombo(owner, listTree.value, listTreeStage.value)
  }
}

async function applyListTreeIndent(value: string): Promise<boolean> {
  const s = listSelection()
  const target = listTreeTarget.value
  if (!s || !target || !listTargetAlive(target)) {
    listTreeError.value = '当前选中的列表已改变'
    return false
  }
  const raw = Number(String(value).trim())
  const indent = Number.isFinite(raw) ? Math.max(0, Math.min(200, Math.round(raw))) : 15
  listTreeDraft.value = { ...listTreeDraft.value, indent }
  setListTreeInput('indent', String(indent))
  if (String(s.attrs.indent ?? '') === String(indent)) return true
  const rep = await applyTypeAttrs({ indent: String(indent) }, [], '已设置树缩进')
  if (!rep) {
    syncListTreeDraft()
    prefillListTree()
    return false
  }
  syncListTreeDraft()
  prefillListTree()
  return true
}

async function applyListTreeClickToExpand(value: number): Promise<boolean> {
  const s = listSelection()
  const target = listTreeTarget.value
  if (!s || !target || !listTargetAlive(target)) {
    listTreeError.value = '当前选中的列表已改变'
    return false
  }
  const idx = Math.max(0, Math.min(2, Math.round(value)))
  listTreeDraft.value = { ...listTreeDraft.value, clickToExpand: idx }
  setListTreeCombo()
  if (String(s.attrs.clickToExpand ?? '0') === String(idx)) return true
  const rep = await applyTypeAttrs({ clickToExpand: String(idx) }, [], '已设置点击展开方式')
  if (!rep) {
    syncListTreeDraft()
    prefillListTree()
    return false
  }
  syncListTreeDraft()
  prefillListTree()
  return true
}

function onListTreeInputCommit(p: { name: string; value: string }) {
  // TreeSettingsPanel 只有一个可编辑输入（indent）；NumericInput 内部的真实输入名
  // 不一定是宿主名，所以按“当前树设置面板的输入提交”处理。
  if (listTree.value) void applyListTreeIndent(p.value)
}

/** 官方 ListItemsEditDialog 的行数据：<list> 直接子级里的 <item>。 */
function listItemRowsFromDoc(list: Elem): ListItemBaseline[] {
  const els = doc.value?.elements ?? []
  let at = els.indexOf(list)
  if (at < 0) {
    at = els.findIndex((e) => (list.id && e.id === list.id) || (!list.id && e.name === list.name))
  }
  if (at < 0) return []
  const out: ListItemBaseline[] = []
  for (let i = at + 1; i < els.length; i++) {
    const e = els[i]
    if (e.depth <= list.depth) break
    if (e.depth !== list.depth + 1 || e.kind !== 'item') continue
    const attrs = { ...e.attrs }
    out.push({
      uid: listItemUid++,
      url: String(attrs.url ?? ''),
      title: String(attrs.title ?? ''),
      icon: String(attrs.icon ?? ''),
      name: String(attrs.name ?? ''),
      level: String(attrs.level ?? ''),
      attrs,
    })
  }
  return out
}

function listItemRowFor(attrs: Record<string, string>): ListItemRow {
  return {
    uid: listItemUid++,
    url: String(attrs.url ?? ''),
    title: String(attrs.title ?? ''),
    icon: String(attrs.icon ?? ''),
    name: String(attrs.name ?? ''),
    level: String(attrs.level ?? ''),
  }
}

function listItemAttrs(row: ListItemRow): Record<string, string> {
  const attrs: Record<string, string> = {}
  for (const k of ['url', 'title', 'icon', 'name', 'level'] as const) {
    if (row[k] !== '') attrs[k] = row[k]
  }
  return attrs
}

function listItemDiff(row: ListItemRow, base: ListItemRow) {
  const attrs: Record<string, string> = {}
  const remove: string[] = []
  for (const k of ['url', 'title', 'icon', 'name', 'level'] as const) {
    if (row[k] === base[k]) continue
    if (row[k] === '') remove.push(k)
    else attrs[k] = row[k]
  }
  return { attrs, remove }
}

function listItemsMarkDirty() {
  if (listItems.value) listItems.value.dirty = true
}

function onListItemField(index: number, field: string, e: Event): void {
  const st = listItems.value
  const row = st?.rows[index]
  if (!st || !row) return
  const value = (e.target as HTMLInputElement).value
  if (field === 'url') row.url = value
  else if (field === 'title') row.title = value
  else if (field === 'icon') row.icon = value
  else if (field === 'name') row.name = value
  else if (field === 'level') row.level = value
  st.dirty = true
}

function syncListItemsClearPage() {
  const st = listItems.value
  listItemsStage.value?.setComponentPage?.(
    'clearOnPublish',
    'button',
    st?.clearOnPublish ? '1' : '0',
  )
}

function onListItemsRendered(p: { key: string }) {
  if (!listItemsView.value || p.key !== 'Builder/ListItemsEditDialog.xml') return
  if (!listItems.value || listItems.value.prefilled) return
  listItems.value.prefilled = true
  setTimeout(() => syncListItemsClearPage(), 60)
}

async function openListItems(): Promise<boolean> {
  const s = listSelection()
  if (!s || !doc.value) {
    docNotice.value = '先选中一个列表'
    return false
  }
  const rows = listItemRowsFromDoc(s)
  listItems.value = {
    docKey: docKeyOf(),
    package: doc.value.package,
    component: doc.value.component,
    element: s.id || s.name,
    listName: s.name || s.id,
    rows: rows.map(({ attrs: _attrs, ...r }) => ({ ...r })),
    baseline: rows,
    baselineClear: (s.attrs.clearOnPublish ?? '') === 'true',
    clearOnPublish: (s.attrs.clearOnPublish ?? '') === 'true',
    selected: rows.length ? 0 : -1,
    dirty: false,
    busy: false,
    error: '',
    prefilled: false,
  }
  try {
    listItemsView.value = await api.component(project, 'Builder', 'ListItemsEditDialog.xml')
  } catch (e) {
    if (listItems.value) listItems.value.error = e instanceof Error ? e.message : String(e)
    listItemsView.value = null
    listItems.value = null
    return false
  }
  await nextTick()
  setTimeout(() => syncListItemsClearPage(), 260)
  return true
}

function closeListItems() {
  if (listItems.value?.busy) return
  listItems.value = null
  listItemsView.value = null
  listItemsStage.value = null
}

function listItemsPick(index: number) {
  if (!listItems.value) return
  listItems.value.selected = Math.max(0, Math.min(listItems.value.rows.length - 1, index))
}

function listItemsAdd(kind: 'add' | 'insert' = 'add') {
  const st = listItems.value
  if (!st) return
  const row = listItemRowFor({})
  if (kind === 'insert' && st.selected >= 0 && st.selected < st.rows.length) {
    st.rows.splice(st.selected, 0, row)
  } else {
    st.rows.push(row)
    st.selected = st.rows.length - 1
  }
  st.dirty = true
}

function listItemsInsert() {
  listItemsAdd('insert')
}

function listItemsRemove() {
  const st = listItems.value
  if (!st || st.selected < 0 || st.selected >= st.rows.length) return
  st.rows.splice(st.selected, 1)
  st.selected = Math.max(0, Math.min(st.selected, st.rows.length - 1))
  st.dirty = true
}

function listItemsMove(delta: number) {
  const st = listItems.value
  if (!st) return
  const from = st.selected
  const to = from + delta
  if (from < 0 || from >= st.rows.length || to < 0 || to >= st.rows.length) return
  const [row] = st.rows.splice(from, 1)
  st.rows.splice(to, 0, row)
  st.selected = to
  st.dirty = true
}

function listItemsToggleClear() {
  const st = listItems.value
  if (!st) return
  st.clearOnPublish = !st.clearOnPublish
  st.dirty = true
  syncListItemsClearPage()
}

function buildListItemCommands(st: NonNullable<typeof listItems.value>): Command[] {
  const cmds: Command[] = []
  const pkg = st.package
  const comp = st.component
  const element = st.element
  const cur = st.baseline.map((r) => r.uid)
  st.rows.forEach((row, i) => {
    const pos = cur.indexOf(row.uid)
    if (pos < 0) {
      cmds.push({
        type: 'list_item',
        op: 'insert',
        package: pkg,
        component: comp,
        element,
        index: i,
        attrs: listItemAttrs(row),
      })
      cur.splice(i, 0, row.uid)
    } else if (pos !== i) {
      cmds.push({
        type: 'list_item',
        op: 'move',
        package: pkg,
        component: comp,
        element,
        index: pos,
        to: i,
      })
      cur.splice(pos, 1)
      cur.splice(i, 0, row.uid)
    }
  })
  while (cur.length > st.rows.length) {
    const index = cur.length - 1
    cmds.push({ type: 'list_item', op: 'remove', package: pkg, component: comp, element, index })
    cur.pop()
  }
  st.rows.forEach((row, i) => {
    const base = st.baseline.find((b) => b.uid === row.uid)
    if (!base) return
    const { attrs, remove } = listItemDiff(row, base)
    if (!Object.keys(attrs).length && !remove.length) return
    cmds.push({
      type: 'list_item',
      op: 'set',
      package: pkg,
      component: comp,
      element,
      index: i,
      attrs,
      remove,
    })
  })
  if (st.clearOnPublish !== st.baselineClear) {
    if (st.clearOnPublish) {
      cmds.push({
        type: 'set',
        package: pkg,
        component: comp,
        element,
        attrs: { clearOnPublish: 'true' },
      })
    } else {
      cmds.push({
        type: 'set',
        package: pkg,
        component: comp,
        element,
        remove: ['clearOnPublish'],
      })
    }
  }
  return cmds
}

async function applyListItems(closeAfter = true): Promise<boolean> {
  const st = listItems.value
  if (!st) return false
  if (st.busy) return false
  if (docKeyOf() !== st.docKey) {
    st.error = '文档已切换，取消写入'
    return false
  }
  const s = listSelection()
  if (!s || (s.id || s.name) !== st.element) {
    st.error = '当前选中的列表已改变'
    return false
  }
  const cmds = buildListItemCommands(st)
  if (!cmds.length) {
    st.dirty = false
    st.baseline = st.rows.map((r) => ({ ...r, attrs: {} }))
    st.baselineClear = st.clearOnPublish
    if (closeAfter) closeListItems()
    docNotice.value = '列表项没有变化'
    return true
  }
  st.busy = true
  st.error = ''
  try {
    const rep = await applyDocCommands(cmds, `已写入 ${cmds.length} 条列表项修改`)
    if (!rep) {
      st.error = docError.value || '写入失败'
      return false
    }
    rememberDoc(rep)
    st.baseline = st.rows.map((r) => ({ ...r, attrs: {} }))
    st.baselineClear = st.clearOnPublish
    st.dirty = false
    st.busy = false
    if (closeAfter) closeListItems()
    return true
  } finally {
    if (listItems.value === st) st.busy = false
  }
}

function onListItemsHit(p: { raw: any; owner: any; comp?: any }) {
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  const title = String(p.raw?.text ?? p.comp?.text ?? '')
  if (name === 'addItem') listItemsAdd('add')
  else if (name === 'insertItem') listItemsInsert()
  else if (name === 'removeItem') listItemsRemove()
  else if (name === 'moveUp') listItemsMove(-1)
  else if (name === 'moveDown') listItemsMove(1)
  else if (name === 'clearOnPublish') listItemsToggleClear()
  else if (name === 'save' || title === '保存') void applyListItems(true)
  else if (name === 'apply' || title === '应用') void applyListItems(false)
  else if (name === 'cancel' || title === '取消') closeListItems()
}
async function syncOfficialPanels() {
  await nextTick()
  setTimeout(() => {
    docFrameStage.value?.setListItems?.(
      'tabs',
      dockedDocs.value.map((x) => ({ title: x.doc.name })),
    )
    hierarchyStage.value?.setListItems?.('list', hierarchyItems())
    timelineStage.value?.setListItems?.(
      'nameList',
      docTransitions.value.map((t) => ({ title: t.name || 'transition' })),
    )
    controllerPanelStage.value?.setListItems?.('list', controllerPanelMeta.value.items)
    prefillBasicProps()
    prefillTypePanel()
  }, 220)
}

watch(
  () => [comp.value?.component ?? '', comp.value?.package ?? '', JSON.stringify(previewData.value)],
  async () => {
    await nextTick()
    applyPreviewLater(mainStage, comp)
  },
  { immediate: true },
)

watch(
  () => [docKeyOf(), JSON.stringify(previewData.value)],
  async () => {
    await nextTick()
    applyPreviewLater(docStage, doc)
  },
  { immediate: true },
)

watch(
  () => [typePanelKey.value, docSelected.value?.id ?? ''],
  async () => {
    typePanelPageOverride.value = {}
    typeColorBoxes.value = []
    typePanelRenderedKey.value = ''
    await loadTypePanel(typePanelKey.value)
    await nextTick()
    setTimeout(() => prefillTypePanel(), 260)
  },
  { immediate: true },
)

watch(
  () => [
    graphSelected.value?.id ?? '',
    graphType.value,
    graphSelected.value?.attrs.points ?? '',
    graphSelected.value?.attrs.distances ?? '',
  ],
  () => {
    const s = graphSelected.value
    if (graphEdit.value && (!s || s.id !== graphEdit.value.id || !graphEditableType.value)) {
      graphEdit.value = null
    }
    if (s) syncGraphPanel()
  },
)

watch(
  () => [
    docKeyOf(),
    docSelected.value?.id ?? '',
    docs.value.map((d) => d.key).join('|'),
    activeDoc.value,
    docTransitions.value.map((t) => t.name).join('|'),
    JSON.stringify(docPages.value),
    hierarchyElements.value.length,
  ],
  () => {
    void syncOfficialPanels()
  },
  { immediate: true },
)

// 官方 AlignToolbar.xml 的 11 个按钮（y 偏移来自 DocumentView.xml 的 alignToolbar 实例）。
const ALIGN_TOOLBAR_OWNERS: Record<string, string> = {
  n33: 'menu.edit.alignLeft',
  n34: 'menu.edit.alignCenter',
  n35: 'menu.edit.alignRight',
  n36: 'menu.edit.alignTop',
  n37: 'menu.edit.alignMiddle',
  n38: 'menu.edit.alignBottom',
  n39: 'menu.edit.sameWidth',
  n40: 'menu.edit.sameHeight',
  n41: 'menu.edit.uniformRow',
  n96: 'menu.edit.uniformColumn',
  n97: 'menu.edit.gridLayout',
}

const ALIGN_TOOLBAR_BUTTONS: { y: number; command: string }[] = [
  { y: 4, command: 'menu.edit.alignLeft' },
  { y: 31, command: 'menu.edit.alignCenter' },
  { y: 58, command: 'menu.edit.alignRight' },
  { y: 92, command: 'menu.edit.alignTop' },
  { y: 119, command: 'menu.edit.alignMiddle' },
  { y: 146, command: 'menu.edit.alignBottom' },
  { y: 180, command: 'menu.edit.sameWidth' },
  { y: 207, command: 'menu.edit.sameHeight' },
  { y: 240, command: 'menu.edit.uniformRow' },
  { y: 267, command: 'menu.edit.uniformColumn' },
  { y: 294, command: 'menu.edit.gridLayout' },
]

function onDocFrameHit(p: { raw: any; owner: any; clientX?: number; clientY?: number }) {
  const raw = p.raw
  const comp = String(raw?.component ?? '')
  const ownerName = String(p.owner?.name ?? '')
  // 侧边对齐工具条：按钮实例名来自 AlignToolbar.xml（n33..n41/n96/n97）。
  const toolbarCommand = ALIGN_TOOLBAR_OWNERS[ownerName]
  if (toolbarCommand) {
    void dispatch(toolbarCommand)
    return
  }
  // 命中的 owner 若被提升到工具条本身（0 尺寸实例），再按局部 y 兜底。
  if (ownerName === 'alignToolbar' || comp.includes('AlignToolbar')) {
    const localY = Number(raw?.y ?? 0) - Number(p.owner?.y ?? 0)
    let best: { y: number; command: string } | null = null
    let bestDist = Infinity
    for (const b of ALIGN_TOOLBAR_BUTTONS) {
      const d = Math.abs(localY - (b.y + 12))
      if (d < bestDist) {
        best = b
        bestDist = d
      }
    }
    if (best && bestDist <= 14) void dispatch(best.command)
    return
  }
  const idx = Number(raw?.listIndex)
  if (!Number.isFinite(idx)) return
  const docIndex = dockedDocs.value[idx]?.index ?? -1
  if (docIndex < 0) return
  const name = String(p.owner?.name ?? raw?.name ?? '')
  if (name === 'closeButton' || comp.includes('TabCloseButton')) {
    closeDoc(docIndex)
    return
  }
  if (comp.includes('FileTabButton') || comp.includes('TabButton') || comp.includes('MenuBarItem')) {
    // 浮动窗与停靠页签共用一套文档状态；切到停靠页签时先把浮窗停靠，避免两个入口同时编辑。
    if (floatingIndex.value >= 0 && floatingIndex.value !== docIndex) dockFloating()
    activeDoc.value = docIndex
    docTabDrag = {
      index: docIndex,
      startX: Number(p.clientX ?? 0),
      startY: Number(p.clientY ?? 0),
      moved: false,
    }
  }
}

function onDocTabPointerMove(e: PointerEvent) {
  if (!docTabDrag) return
  if (Math.hypot(e.clientX - docTabDrag.startX, e.clientY - docTabDrag.startY) > 4) {
    docTabDrag.moved = true
  }
}

function onDocTabPointerUp(e: PointerEvent) {
  const d = docTabDrag
  docTabDrag = null
  if (!d?.moved) return
  const hit = docFrameStage.value?.hitAt?.(e.clientX, e.clientY) as any
  const targetTab = Number(hit?.listIndex)
  const el = shellEl.value?.querySelector('.shell-doc') as HTMLElement | null
  const rect = el?.getBoundingClientRect()
  const outside =
    !rect ||
    e.clientX < rect.left ||
    e.clientX > rect.right ||
    e.clientY < rect.top ||
    e.clientY > rect.bottom
  if (!Number.isFinite(targetTab) || outside) {
    undockDoc(d.index, e.clientX, e.clientY)
    return
  }
  const target = dockedDocs.value[targetTab]?.index ?? -1
  if (target < 0 || target === d.index) return
  if (d.index < 0 || d.index >= docs.value.length) return
  const [moved] = docs.value.splice(d.index, 1)
  if (!moved) return
  const to = Math.max(0, Math.min(docs.value.length, target))
  docs.value.splice(to, 0, moved)
  activeDoc.value = to
  void syncOfficialPanels()
  status.value = `Tab ${moved.name} → #${to + 1}`
}

function undockDoc(index: number, clientX: number, clientY: number) {
  const tab = docs.value[index]
  if (!tab || tab.floating) return
  // 一次只保留一个浮动窗；先把旧的停靠回去。
  if (floatingIndex.value >= 0) dockFloating()
  const sr = shellEl.value?.getBoundingClientRect()
  const w = 480
  const h = 360
  const maxX = (shellEl.value?.clientWidth ?? 1200) - 120
  const maxY = (shellEl.value?.clientHeight ?? 800) - 80
  const x = Math.max(8, Math.min(maxX, (sr ? clientX - sr.left : clientX) - w / 2))
  const y = Math.max(8, Math.min(maxY, (sr ? clientY - sr.top : clientY) - 24))
  tab.floating = { x, y, w, h }
  // 浮动窗就是当前文档：保留 activeDoc 指向它，右侧 Inspector / 保存/撤销继续可用。
  activeDoc.value = index
  void syncOfficialPanels()
  status.value = `已浮动 ${tab.name}`
}

function dockFloating() {
  const idx = floatingIndex.value
  if (idx < 0) return
  delete docs.value[idx].floating
  activeDoc.value = idx
  void syncOfficialPanels()
  status.value = `已停靠 ${docs.value[idx].name}`
}

/** 点击浮动窗时把它设为当前文档（右侧 Inspector / 快捷键都跟它走）。 */
function focusFloating() {
  const idx = floatingIndex.value
  if (idx >= 0 && activeDoc.value !== idx) {
    activeDoc.value = idx
    void syncOfficialPanels()
  }
}

function closeFloating() {
  const idx = floatingIndex.value
  if (idx >= 0) closeDoc(idx)
}

let floatingDrag: { startX: number; startY: number; ox: number; oy: number } | null = null
function beginFloatingDrag(e: PointerEvent) {
  const f = floatingTab.value?.floating
  if (!f) return
  floatingDrag = { startX: e.clientX, startY: e.clientY, ox: f.x, oy: f.y }
  window.addEventListener('pointermove', onFloatingDrag)
  window.addEventListener('pointerup', endFloatingDrag)
}
function onFloatingDrag(e: PointerEvent) {
  if (!floatingDrag) return
  const idx = floatingIndex.value
  const f = idx >= 0 ? docs.value[idx].floating : null
  if (!f) return
  f.x = Math.max(0, Math.min((shellEl.value?.clientWidth ?? 1200) - 120, floatingDrag.ox + e.clientX - floatingDrag.startX))
  f.y = Math.max(0, Math.min((shellEl.value?.clientHeight ?? 800) - 40, floatingDrag.oy + e.clientY - floatingDrag.startY))
}
function endFloatingDrag() {
  floatingDrag = null
  window.removeEventListener('pointermove', onFloatingDrag)
  window.removeEventListener('pointerup', endFloatingDrag)
}

function onHierarchyHit(p: { raw: any; owner: any }) {
  const raw = p.raw
  const idx = Number(raw?.listIndex)
  if (!Number.isFinite(idx)) return
  const el = hierarchyElements.value[idx]
  if (!el?.id) return
  selectDocIds([el.id])
  const now = Date.now()
  const prev = lastHierarchyHit.value
  if (prev && prev.index === idx && now - prev.at < 450) {
    lastHierarchyHit.value = null
    if (el.kind === 'component' && el.depth === 1) void enterDocChild(el)
    return
  }
  lastHierarchyHit.value = { index: idx, at: now }
}

async function saveBasicProps() {
  const s = docSelected.value
  const stage = basicPropsStage.value
  if (!s || !stage) return
  const num = (name: string) => Number.parseFloat(String(stage.getInput?.(name) ?? ''))
  const x = num('x')
  const y = num('y')
  const w = num('width')
  const h = num('height')
  const alpha = num('alpha')
  const rotation = num('rotation')
  const attrs: Record<string, string> = {}
  if (Number.isFinite(x) && Number.isFinite(y)) attrs.xy = `${x},${y}`
  if (Number.isFinite(w) && Number.isFinite(h)) attrs.size = `${w},${h}`
  if (Number.isFinite(alpha) && (s.attrs.alpha !== undefined || Math.abs(alpha - 100) > 0.01)) {
    attrs.alpha = String(alpha / 100)
  }
  if (Number.isFinite(rotation) && (s.attrs.rotation !== undefined || Math.abs(rotation) > 0.01)) {
    attrs.rotation = String(rotation)
  }
  const changed = Object.entries(attrs).filter(([k, v]) => s.attrs[k] !== v)
  if (!changed.length) {
    docNotice.value = '基本属性没有变化'
    return
  }
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value?.package ?? '',
        component: doc.value?.component ?? '',
        element: s.id || s.name,
        attrs: Object.fromEntries(changed),
      },
    ],
    `已写入 ${changed.length} 个基本属性`,
  )
  if (rep) rememberDoc(rep)
}

function onTimelineHit(p: { raw: any; owner: any }) {
  const idx = Number(p.raw?.listIndex)
  if (!Number.isFinite(idx)) return
  const t = docTransitions.value[idx]
  if (t) docStage.value?.playTransition?.(t)
}

const settingsPages = computed<Record<string, string>>(() => ({ c1: settingsTab.value }))
const leftPanelOpen = computed(() => showLibrary && libraryPanelVisible.value)
watch([inspectorVisible, leftPanelOpen], () => {
  void nextTick(() => {
    refreshTypeColorBoxes()
    refreshTypeControllerBoxes()
    if (leftPanelOpen.value) syncLibraryGroupCombo()
  })
})
const libraryStyle = computed(() => ({ width: `${libraryWidth.value}px` }))
const docStyle = computed(() => ({ left: `${leftPanelOpen.value ? libraryWidth.value + 6 : 4}px` }))
const tooltipView = computed<Comp | null>(() => {
  const c = tooltipComp.value
  if (!c) return null
  const text = tooltipText.value || ' '
  const lines = text.split('\n')
  const ctx = document.createElement('canvas').getContext('2d')
  if (ctx) ctx.font = '12px Arial, sans-serif'
  const maxLine = Math.max(...lines.map((line) => (ctx ? ctx.measureText(line).width : line.length * 7)))
  const w = Math.max(40, Math.min(420, Math.ceil(maxLine) + 14))
  const h = Math.max(30, lines.length * 18 + 12)
  return {
    ...c,
    size: `${w},${h}`,
    elements: c.elements.map((el) => {
      if (el.kind === 'text' && el.attrs.name === 'title') {
        return { ...el, attrs: { ...el.attrs, text, size: `${w - 10},${h - 10}` } }
      }
      if (el.kind === 'graph') {
        return { ...el, attrs: { ...el.attrs, size: `${w},${h}` } }
      }
      return el
    }),
  }
})
const tooltipStyle = computed(() => {
  const c = tooltipView.value
  const [w, h] = (c?.size ?? '40,30').split(',').map(Number)
  const x = Math.max(2, Math.min(1198 - (w || 40), tooltipPos.value.x))
  const y = Math.max(2, Math.min(798 - (h || 30), tooltipPos.value.y))
  return { left: `${x}px`, top: `${y}px` }
})

type ShellCommand = {
  name: string
  payload?: unknown
  at: string
  result?: unknown
}

async function dispatch(name: string, payload?: unknown): Promise<ShellCommand> {
  const at = new Date().toISOString()
  let result: unknown = null
  // Tool 菜单与工具栏共用一套命令名；menu.tool.* 只做前缀归一化。
  if (name.startsWith('menu.tool.')) name = name.slice('menu.tool.'.length)
  try {
    if (name === 'validate') result = await api.validate(project)
    else if (name === 'info') result = await api.info(project)
    else if (name === 'menu.view.zoomIn' || name === 'zoomIn') {
      viewZoom.value = Math.min(4, Math.round((viewZoom.value + 0.1) * 100) / 100)
      result = { zoom: viewZoom.value }
    } else if (name === 'menu.view.zoomOut' || name === 'zoomOut') {
      viewZoom.value = Math.max(0.25, Math.round((viewZoom.value - 0.1) * 100) / 100)
      result = { zoom: viewZoom.value }
    } else if (name === 'menu.view.resetZoom' || name === 'resetZoom') {
      viewZoom.value = 1
      result = { zoom: viewZoom.value }
    } else if (name === 'menu.view.toggleGrid') {
      showGrid.value = !showGrid.value
      status.value = showGrid.value ? '网格显示已开启' : '网格显示已关闭'
      result = { showGrid: showGrid.value }
    } else if (name === 'menu.view.toggleSnapToGrid') {
      snapToGrid.value = !snapToGrid.value
      status.value = snapToGrid.value ? '吸附到网格已开启' : '吸附到网格已关闭'
      result = { snapToGrid: snapToGrid.value }
    } else if (name === 'menu.view.library') {
      result = toggleLeftPanel('library')
    } else if (name === 'menu.view.favorites') {
      result = toggleLeftPanel('favorites')
    } else if (name === 'menu.view.search') {
      result = toggleLeftPanel('search')
    } else if (name === 'menu.view.console') {
      result = toggleLeftPanel('console')
    } else if (name === 'menu.view.inspector') {
      inspectorVisible.value = !inspectorVisible.value
      status.value = inspectorVisible.value ? 'Inspector 面板已显示' : 'Inspector 面板已隐藏'
      result = { inspector: inspectorVisible.value }
    } else if (name === 'menu.view.timeline') {
      timelineVisible.value = !timelineVisible.value
      status.value = timelineVisible.value ? 'Timeline 面板已显示' : 'Timeline 面板已隐藏'
      result = { timeline: timelineVisible.value }
    } else if (name === 'menu.view.resetLayout') {
      libraryPanelVisible.value = true
      inspectorVisible.value = true
      timelineVisible.value = true
      leftTab.value = 'library'
      libraryWidth.value = 280
      status.value = '视图布局已恢复默认'
      result = { reset: true }
    } else if (name === 'menu.view.bigText') {
      result = { opened: await openBigText() }
    } else if (name === 'menu.file.newWindow') {
      window.open(location.href, '_blank', 'noopener')
      result = { window: 'new' }
    } else if (name === 'menu.file.newProject') {
      await openNewProject()
      result = { dialog: 'newProject' }
    } else if (name === 'menu.file.openProject') {
      openOpenProject()
      result = { dialog: 'openProject' }
    } else if (name === 'menu.file.closeProject') {
      docs.value = []
      activeDoc.value = -1
      status.value = '项目已关闭（内核仍绑定当前工程）'
      result = { closed: true }
    } else if (name === 'menu.file.publishSettings') {
      await openPublishSettings()
      result = { dialog: 'publishSettings' }
    } else if (name === 'menu.file.import') {
      await openImport()
      result = { dialog: 'import' }
    } else if (name === 'menu.file.openRecent') {
      await openRecentMenu()
      result = { menu: 'recent', items: recentProjects.value.length }
    } else if (name.startsWith('menu.file.recent:')) {
      result = await openRecentProjectAt(Number(name.slice('menu.file.recent:'.length)))
    } else if (name === 'menu.file.clearRecent') {
      clearRecentProjects()
      result = { cleared: true }
    } else if (name === 'menu.file.revertFile') {
      result = await revertCurrentDoc()
    } else if (name === 'menu.file.closeWindow') {
      result = requestWindowClose('close')
    } else if (name === 'menu.file.quit') {
      result = requestWindowClose('quit')
    } else if (name === 'menu.file.importPackage') {
      await openImportPackage('package')
      result = { dialog: 'importPackage' }
    } else if (name === 'menu.file.importStandard') {
      await openImportPackage('standard')
      result = { dialog: 'importPackage', standard: true }
    } else if (name === 'menu.file.exportPackage') {
      await openExportPackage()
      result = { dialog: 'exportPackage' }
    } else if (name === 'menu.edit.delete') {
      await docStructDelete()
      result = { deleted: docSelectedIds.value.length }
    } else if (name === 'menu.edit.selectAll') {
      selectDocIds(docRootOrder.value)
      result = { selected: docSelectedIds.value.length }
    } else if (name === 'menu.edit.unselectAll') {
      selectDocIds([])
      result = { selected: 0 }
    } else if (
      name === 'menu.edit.arrangeTop' ||
      name === 'menu.edit.arrangeUp' ||
      name === 'menu.edit.arrangeDown' ||
      name === 'menu.edit.arrangeBottom'
    ) {
      const where = name.slice('menu.edit.arrange'.length).toLowerCase() as 'top' | 'up' | 'down' | 'bottom'
      if (where === 'up' || where === 'down') await docStructMove(where === 'up' ? -1 : 1)
      else await docArrange(where)
      result = { arranged: where }
    } else if (name === 'menu.edit.group') {
      await docStructGroup()
      result = { grouped: true }
    } else if (name === 'menu.edit.ungroup') {
      await docStructUngroup()
      result = { ungrouped: true }
    } else if (name === 'menu.edit.closeDocument') {
      closeDoc()
      result = { closed: true }
    } else if (name === 'menu.edit.closeOthers') {
      closeOtherDocs()
      result = { closedOthers: true }
    } else if (name === 'menu.edit.closeRight') {
      closeDocsToRight()
      result = { closedRight: true }
    } else if (name === 'menu.edit.closeAll') {
      closeAllDocs()
      result = { closedAll: true }
    } else if (name === 'menu.edit.find') {
      if (showLibrary) {
        libraryPanelVisible.value = true
        leftTab.value = 'library'
        filterOpen.value = true
      }
      result = { find: true }
    } else if (name === 'menu.edit.copy') {
      result = copyDocSelection()
    } else if (name === 'menu.edit.cut') {
      result = await cutDocSelection()
    } else if (name === 'menu.edit.paste') {
      result = await pasteDocClipboard()
    } else if (name === 'menu.edit.pasteInCenter') {
      result = await pasteDocClipboard('center')
    } else if (name === 'menu.edit.pasteInPlace') {
      result = await pasteDocClipboard('place')
    } else if (name === 'menu.edit.selectReversed') {
      result = docSelectReversed()
    } else if (name === 'menu.edit.alignLeft') {
      result = await docAlign('left')
    } else if (name === 'menu.edit.alignCenter') {
      result = await docAlign('center')
    } else if (name === 'menu.edit.alignRight') {
      result = await docAlign('right')
    } else if (name === 'menu.edit.alignTop') {
      result = await docAlign('top')
    } else if (name === 'menu.edit.alignMiddle') {
      result = await docAlign('middle')
    } else if (name === 'menu.edit.alignBottom') {
      result = await docAlign('bottom')
    } else if (name === 'menu.edit.sameWidth') {
      result = await docSameSize('width')
    } else if (name === 'menu.edit.sameHeight') {
      result = await docSameSize('height')
    } else if (name === 'menu.edit.uniformRow') {
      result = await openArrange(0)
    } else if (name === 'menu.edit.uniformColumn') {
      result = await openArrange(1)
    } else if (name === 'menu.edit.gridLayout') {
      result = await openArrange(2)
    } else if (name === 'menu.edit.exchange') {
      result = await docExchangePosition()
    } else if (name === 'menu.edit.replace') {
      result = await openReplaceElement()
    } else if (name === 'menu.edit.showInLibrary') {
      result = await docShowInLibrary()
    } else if (name === 'menu.edit.convertComponent') {
      result = await docConvertToComponent()
    } else if (name === 'menu.edit.convertBitmap') {
      result = await docConvertToBitmap()
    } else if (name === 'createProject') {
      const c = (payload ?? {}) as { dir?: string; name?: string; type?: string }
      result = await api.createProject({
        dir: String(c.dir ?? ''),
        name: String(c.name ?? ''),
        project_type: c.type,
      })
    } else if (name === 'open') {
      await load()
      result = { component: comp.value?.component ?? component }
    } else if (name === 'publish' || name === 'toolbar.publish' || name === 'menu.file.publish') {
      result = await api.publish({
        project,
        package: 'Basic',
        out: '_rea-shell-publish/Basic.bytes',
      })
    } else if (name === 'undo' || name === 'menu.edit.undo' || name === 'toolbar.undo') {
      if (doc.value && (currentDocTab()?.undo.length ?? 0) > 0) {
        result = await docUndo()
      } else {
        const r = await api.undo(project)
        const inv = (r.report as any)?.inverse
        redoCommands.value = r.undone && Array.isArray(inv) ? (inv as Command[]) : null
        result = r
      }
    } else if (name === 'redo' || name === 'menu.edit.redo' || name === 'toolbar.redo') {
      if (doc.value && (currentDocTab()?.redo.length ?? 0) > 0) {
        result = await docRedo()
      } else if (!redoCommands.value?.length) result = { redone: false, reason: 'no-undo' }
      else {
        result = await api.commands({ project, commands: redoCommands.value })
        redoCommands.value = null
      }
    } else if (name === 'settings.read' || name === 'settings.write') {
      const p = (payload ?? {}) as { name?: string; value?: unknown }
      const settingsName = String(p.name ?? 'Adaptation')
      if (name === 'settings.read') result = await api.settings(project, settingsName)
      else result = await api.writeSettings(project, settingsName, p.value)
    } else if (name === 'reload' || name === 'toolbar.reload') {
      docs.value = []
      activeDoc.value = -1
      await load()
      result = { reloaded: true }
    } else if (
      name === 'save' ||
      name === 'saveAll' ||
      name === 'menu.file.saveAll' ||
      name === 'toolbar.save' ||
      name === 'toolbar.saveAll' ||
      name === 'menu.file.save'
    ) {
      if (doc.value && (docDirty.value.length || docTransitionsDirty.value)) {
        const ok = await saveAllDoc()
        result = { saved: ok, errors: ok ? 0 : 1, mode: 'editor' }
      } else {
        const v = await api.validate(project)
        result = { saved: true, errors: v.errors, total: v.total, mode: 'validate' }
      }
    } else if (name === 'commands') {
      const p = (payload ?? {}) as {
        commands?: Command[]
        expect?: Record<string, string>
        dry_run?: boolean
      }
      result = await api.commands({
        project,
        commands: p.commands ?? (Array.isArray(payload) ? (payload as Command[]) : []),
        expect: p.expect,
        dry_run: p.dry_run === true,
      })
    } else if (name === 'createPackage') {
      const p = (payload ?? {}) as { name?: string }
      result = await api.createPackage({ project, name: String(p.name ?? '') })
    } else if (name === 'createComponent') {
      const p = (payload ?? {}) as {
        package?: string
        name?: string
        path?: string
        width?: number
        height?: number
        extension?: string | null
      }
      result = await api.createComponent({
        project,
        package: String(p.package ?? pkg),
        name: String(p.name ?? ''),
        path: p.path,
        width: p.width,
        height: p.height,
        extension: p.extension ?? null,
      })
    } else if (name === 'importAsset') {
      result = await api.importAsset({ project, ...(payload as any) })
    } else if (name === 'menu.help.about') {
      await openAbout()
      result = { dialog: 'about' }
    } else if (name === 'menu.help.docs') {
      window.open('https://fairygui.com/docs/', '_blank', 'noopener')
      result = { opened: 'docs' }
    } else if (name === 'menu.help.issue') {
      window.open('https://github.com/fairygui/FairyGUI-unity/issues', '_blank', 'noopener')
      result = { opened: 'issue' }
    } else if (name === 'menu.edit.preferences') {
      await openPrefs()
      result = { dialog: 'preferences' }
    } else if (name === 'menu.file.projectSettings') {
      await openSettings()
      result = { dialog: 'projectSettings' }
    } else if (name === 'newPackage' || name === 'toolbar.newPackage') {
      await openCreatePackage()
      result = { dialog: 'createPackage' }
    } else if (name === 'newComponent' || name === 'toolbar.newComponent') {
      await openCreateComponent(null)
      result = { dialog: 'createComponent' }
    } else if (
      name === 'newButton' ||
      name === 'newLabel' ||
      name === 'newComboBox' ||
      name === 'newProgressBar' ||
      name === 'newSlider' ||
      name === 'newScrollBar' ||
      name === 'toolbar.newButton' ||
      name === 'toolbar.newLabel' ||
      name === 'toolbar.newComboBox' ||
      name === 'toolbar.newProgressBar' ||
      name === 'toolbar.newSlider' ||
      name === 'toolbar.newScrollBar'
    ) {
      const ext = name.replace('toolbar.', '').replace('new', '')
      await openCreateComponent(ext)
      result = { dialog: 'createComponent', extension: ext }
    } else if (name === 'import' || name === 'toolbar.import') {
      await openImport()
      result = { dialog: 'import' }
    } else if (name === 'newFont' || name === 'newBitmapFont' || name === 'toolbar.newFont') {
      await openImport('font')
      result = { dialog: 'import', kind: 'font' }
    } else if (name === 'newMovieClip' || name === 'toolbar.newMovieClip') {
      await openImport('movieclip')
      result = { dialog: 'import', kind: 'movieclip' }
    } else if (name === 'canvas' || name === 'toolbar.canvas') {
      await openCanvasSettings()
      result = { dialog: 'canvasSettings' }
    } else if (name === 'publishSettings' || name === 'toolbar.publishSettings') {
      await openPublishSettings()
      result = { dialog: 'publishSettings' }
    } else if (name === 'branch' || name === 'toolbar.branch') {
      openBranchManager()
      result = { dialog: 'branchManager', branch: activeBranch.value }
    } else if (name === 'publishDesc' || name === 'toolbar.publishDesc') {
      await openSettingsJson('Publish')
      result = { dialog: 'settingsJson', name: 'Publish' }
    } else if (name === 'lang' || name === 'toolbar.lang') {
      await openSettingsJson('i18n')
      result = { dialog: 'settingsJson', name: 'i18n' }
    } else if (name === 'previewData' || name === 'menu.view.previewData') {
      await openSettingsJson('PreviewData')
      result = { dialog: 'settingsJson', name: 'PreviewData' }
    } else if (name === 'settingsJson' || name === 'menu.view.settingsJson') {
      await openSettingsJson('Adaptation')
      result = { dialog: 'settingsJson', name: 'Adaptation' }
    } else if (name === 'aiConsole' || name === 'menu.view.aiConsole') {
      openAiConsole()
      result = { dialog: 'aiConsole' }
    } else if (name === 'test' || name === 'toolbar.test') {
      const target = doc.value
        ? { package: doc.value.package, component: doc.value.component }
        : comp.value
          ? { package: comp.value.package ?? pkg, component: comp.value.component }
          : null
      if (!target) {
        result = { testMode: 'open', error: '没有可测试的组件' }
      } else {
        const q = new URLSearchParams({
          project,
          package: target.package,
          component: target.component,
          runtime: '1',
          scale: '1',
        })
        testWindow?.close()
        testWindow = window.open(`/?${q}`, 'rea-test', 'width=1280,height=800')
        result = { testMode: 'open', ...target }
        status.value = `Test → ${target.package}/${target.component}`
      }
    } else if (name === 'stopTest' || name === 'toolbar.stopTest') {
      testWindow?.close()
      testWindow = null
      status.value = 'Test stopped'
      result = { testMode: 'stop' }
    } else {
      // 明确未实现的编辑器动作（不是静默吞掉）：调用方能在 lastCommand.result 看到。
      result = { unsupported: true, command: name }
    }
  } catch (e) {
    result = { error: e instanceof Error ? e.message : String(e) }
  }
  const cmd: ShellCommand = { name, payload, at, result }
  lastCommand.value = cmd
  const err = (result as any)?.error
  logEditor(err ? `${name}: ${err}` : name, err ? 'error' : 'info')
  window.dispatchEvent(new CustomEvent('rea-shell-command', { detail: cmd }))
  return cmd
}

async function load() {
  error.value = ''
  try {
    comp.value = await api.component(project, pkg, component)
    ready.value = true
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e)
    ready.value = false
  }
}

// ---------------------------------------------------------------------------
// P4.30 PreviewData：工程 settings/PreviewData.json → List/ComboBox 运行时注入
// ---------------------------------------------------------------------------
function previewItems(v: unknown): Record<string, string>[] {
  if (!Array.isArray(v)) return []
  return v.map((it, i) => {
    if (typeof it === 'string') return { title: it }
    if (it && typeof it === 'object') return Object.fromEntries(
      Object.entries(it as Record<string, unknown>).map(([k, x]) => [k, String(x ?? '')]),
    )
    return { title: String(it ?? i) }
  })
}

function previewComboItems(v: unknown): string[] {
  if (!Array.isArray(v)) return []
  return v.map((it) => {
    if (typeof it === 'string') return it
    if (it && typeof it === 'object') {
      const o = it as Record<string, unknown>
      return String(o.title ?? o.name ?? o.text ?? '')
    }
    return String(it ?? '')
  }).filter(Boolean)
}

function previewEntry(comp: Comp | null) {
  if (!comp) return null
  const keys = [
    `${comp.package}/${comp.component}`,
    `${comp.package}/${comp.file ?? ''}`,
    comp.component,
    comp.component.replace(/\.xml$/i, ''),
  ]
  for (const k of keys) {
    const hit = previewData.value[k]
    if (hit && typeof hit === 'object') return hit as Record<string, unknown>
  }
  return null
}

function applyPreviewData(stage: any, comp: Comp | null): boolean {
  const entry = previewEntry(comp)
  if (!entry || !stage) return false
  let ok = true
  const lists = entry.lists as Record<string, unknown> | undefined
  if (lists && typeof lists === 'object') {
    for (const [name, values] of Object.entries(lists)) {
      stage.setListItems?.(name, previewItems(values))
    }
  }
  const combos = entry.combos as Record<string, unknown> | undefined
  if (combos && typeof combos === 'object') {
    for (const [name, values] of Object.entries(combos)) {
      const items = previewComboItems(values)
      if (items.length && stage.setComboBoxItems?.(name, items) === false) ok = false
    }
  }
  return ok
}

// ---------------------------------------------------------------------------
// 运行时数据源协议：外部游戏逻辑/调试脚本可注入 List/ComboBox 数据。
// 这是“查看器数据预览”的公开入口，不执行游戏代码；数据只覆盖当前画布。
// ---------------------------------------------------------------------------
function runtimeStages(): any[] {
  const out: any[] = []
  for (const st of [mainStage.value, docStage.value]) {
    if (st && !out.includes(st)) out.push(st)
  }
  return out
}

/** `window.__reaRuntime.setListItems(name, [{title,icon,url}...])`。 */
function runtimeSetListItems(name: string, items: unknown): boolean {
  const rows = previewItems(items)
  let ok = false
  for (const st of runtimeStages()) {
    ok = st.setListItems?.(name, rows) === true || ok
  }
  return ok
}

/** `window.__reaRuntime.setComboBoxItems(name, ['A','B'])`。 */
function runtimeSetComboBoxItems(name: string, items: unknown): boolean {
  const titles = previewComboItems(items)
  if (!titles.length) return false
  let ok = false
  for (const st of runtimeStages()) {
    ok = st.setComboBoxItems?.(name, titles) === true || ok
  }
  return ok
}

/** 设置 ComboBox 当前选中项（同时写回显示文本）。 */
function runtimeSetComboTitle(name: string, value: string): boolean {
  let ok = false
  for (const st of runtimeStages()) {
    ok = st.setComboTitle?.(name, String(value)) === true || ok
  }
  return ok
}

/** 清空所有外部注入的 List/ComboBox 数据。 */
function runtimeClear(): boolean {
  let ok = false
  for (const st of runtimeStages()) {
    ok = st.clearRuntimeData?.() === true || ok
  }
  return ok
}

async function loadPreviewData() {
  try {
    const r = await api.settings(project, 'PreviewData')
    previewData.value = (r.value && typeof r.value === 'object' ? r.value : {}) as Record<string, any>
  } catch {
    previewData.value = {}
  }
}

function applyPreviewLater(stageRef: { value: any }, compRef: { value: Comp | null }, tries = 12) {
  setTimeout(() => {
    if (!stageRef.value && tries > 0) {
      applyPreviewLater(stageRef, compRef, tries - 1)
      return
    }
    const ok = applyPreviewData(stageRef.value, compRef.value)
    if (!ok && tries > 0) applyPreviewLater(stageRef, compRef, tries - 1)
  }, 260)
}

/** P4.11：真实工程 → LibraryView 的包/目录树（含空文件夹）。 */
async function buildLibraryItems(filter = appliedFilter.value): Promise<Record<string, string>[]> {
  const [{ resources: allResources, folders: allFolders = [] }, info] = await Promise.all([
    api.resources(project),
    api.info(project),
  ])
  libraryPackages.value = Object.keys(info.packages).sort()
  packageIds.value = Object.fromEntries(
    Object.entries(info.packages).map(([key, value]) => [key, value.id]),
  )
  const needle = filter.trim().toLowerCase()
  const group = libraryPrefs.value.groups.find((g) => g.name === libraryPrefs.value.activeGroup)
  const allowed = group ? new Set(group.packages) : null
  type RowRes = {
    id: string
    name: string
    file: string
    kind: string
    path: string
    exported?: boolean
    width?: number | null
    height?: number | null
    scale?: string | null
    scale9?: number[] | null
    branchOwned?: boolean
    branchId?: string | null
  }
  const byPkg = new Map<string, Map<string, RowRes[]>>()
  for (const r of allResources) {
    if (allowed && !allowed.has(r.package)) continue
    const paths = byPkg.get(r.package) ?? new Map<string, RowRes[]>()
    const arr = paths.get(r.path) ?? []
    arr.push({
      id: r.id,
      name: r.name,
      file: r.file ?? '',
      kind: r.kind,
      path: r.path,
      exported: r.exported,
      width: r.width,
      height: r.height,
      scale: r.scale ?? null,
      scale9: r.scale9 ?? null,
      branchOwned: r.branchOwned === true,
      branchId: r.branchId ?? null,
    })
    paths.set(r.path, arr)
    byPkg.set(r.package, paths)
  }
  const folderByPkg = new Map<string, Set<string>>()
  for (const f of allFolders) {
    if (allowed && !allowed.has(f.package)) continue
    const set = folderByPkg.get(f.package) ?? new Set<string>()
    set.add(f.path)
    folderByPkg.set(f.package, set)
  }
  const items: Record<string, string>[] = []
  const rows: LibraryRow[] = []
  const push = (row: LibraryRow) => {
    rows.push(row)
    items.push({ title: row.title, level: row.level })
  }
  for (const pkgName of libraryPackages.value) {
    if (allowed && !allowed.has(pkgName)) continue
    const paths = byPkg.get(pkgName) ?? new Map<string, RowRes[]>()
    const matchRows = [...paths.values()].reduce((n, list) => n + list.length, 0)
    if (needle && !pkgName.toLowerCase().includes(needle) && matchRows === 0) continue
    push({ title: pkgName, level: '0', packageName: pkgName })
    const rootRows = paths.get('/') ?? []
    for (const r of [...rootRows].sort((a, b) => a.name.localeCompare(b.name))) {
      if (needle && !r.name.toLowerCase().includes(needle)) continue
      push({
        title: r.name,
        level: '1',
        resource: { package: pkgName, ...r },
      })
    }
    const folders = new Set<string>([...paths.keys(), ...(folderByPkg.get(pkgName) ?? [])])
    const keys = [...folders].filter((p) => p && p !== '/').sort((a, b) => a.localeCompare(b))
    for (const p of keys) {
      const segs = p.split('/').filter(Boolean)
      const rowsAt = paths.get(p) ?? []
      const matched = needle
        ? rowsAt.filter((r) => r.name.toLowerCase().includes(needle))
        : rowsAt
      const name = segs[segs.length - 1] ?? p
      if (needle && matched.length === 0 && !name.toLowerCase().includes(needle)) continue
      push({
        title: `${name} (${matched.length})`,
        level: String(segs.length),
        folder: { package: pkgName, path: p },
      })
      for (const r of [...matched].sort((a, b) => a.name.localeCompare(b.name))) {
        push({
          title: r.name,
          level: String(segs.length + 1),
          resource: { package: pkgName, ...r },
        })
      }
    }
  }
  libraryRows.value = rows
  ;(window as any).__reaLibraryRows = rows
  return items
}

async function openDoc(r: { package: string; name: string; file?: string | null }) {
  const key = `${r.package}/${r.name}`
  const existing = docs.value.findIndex((d) => d.key === key)
  if (existing >= 0) {
    if (docs.value[existing].floating) {
      delete docs.value[existing].floating
      void syncOfficialPanels()
    }
    activeDoc.value = existing
    return
  }
  try {
    const c = await api.component(project, r.package, r.name)
    docs.value.push({
      key,
      name: r.name,
      comp: c,
      selected: [c.elements[0]?.id ?? ''],
      pages: {},
      undo: [],
      redo: [],
    })
    activeDoc.value = docs.value.length - 1
    void refreshDocAddResources()
  } catch {
    // 资源不是可打开组件/加载失败时保持当前文档
  }
}

function closeDoc(index = activeDoc.value) {
  if (index < 0 || index >= docs.value.length) return
  docs.value.splice(index, 1)
  if (!docs.value.length) activeDoc.value = -1
  else if (index < activeDoc.value) activeDoc.value--
  else if (index === activeDoc.value) activeDoc.value = Math.min(index, docs.value.length - 1)
  void syncOfficialPanels()
}

function closeOtherDocs() {
  const cur = activeDoc.value
  if (cur < 0 || cur >= docs.value.length) return
  docs.value = [docs.value[cur]]
  activeDoc.value = 0
  void syncOfficialPanels()
}

function closeDocsToRight() {
  const cur = activeDoc.value
  if (cur < 0) return
  docs.value = docs.value.slice(0, cur + 1)
  void syncOfficialPanels()
}

function closeAllDocs() {
  docs.value = []
  activeDoc.value = -1
  void syncOfficialPanels()
}

async function applyLibraryFilter() {
  appliedFilter.value = filterText.value.trim()
  selectedLibraryIndex.value = -1
  const items = await buildLibraryItems()
  await nextTick()
  libraryStage.value?.setListItems?.('treeView', items)
  syncLibraryGroupCombo()
  filterOpen.value = false
}

async function clearLibraryFilter() {
  filterText.value = ''
  appliedFilter.value = ''
  selectedLibraryIndex.value = -1
  const items = await buildLibraryItems()
  await nextTick()
  libraryStage.value?.setListItems?.('treeView', items)
  syncLibraryGroupCombo()
  filterOpen.value = false
}

async function refreshLibrary() {
  const items = await buildLibraryItems()
  await nextTick()
  libraryStage.value?.setListItems?.('treeView', items)
  syncLibraryGroupCombo()
  if (favoritesComp.value) void refreshFavorites()
}

async function onLibraryHit(p: { raw: any; owner: any; comp?: any }) {
  hideTooltip()
  const comboOwner =
    p.comp && (p.comp.comboItems?.length || /ComboBox\.xml$/i.test(String(p.comp.source ?? '')))
      ? p.comp
      : p.owner
  if (await maybeOpenCombo(comboOwner, library.value, libraryStage.value)) return
  const owner = String(p.owner?.name ?? (p as any).comp?.name ?? '')
  if (owner === 'btnCollapseAll') {
    libraryStage.value?.collapseAllTrees?.()
    return
  }
  if (owner === 'btnRefresh') {
    void refreshLibrary()
    return
  }
  if (owner === 'btnLocate') {
    void locateCurrentDocument()
    return
  }
  const raw = p.raw
  const idx = Number(raw?.listIndex)
  if (!Number.isFinite(idx)) return
  selectedLibraryIndex.value = idx
  const row = libraryRows.value[idx]
  if (!row?.resource) return
  const now = Date.now()
  const prev = lastLibraryHit.value
  if (prev && prev.index === idx && now - prev.at < 450) {
    lastLibraryHit.value = null
    activateLibraryRow(row)
    return
  }
  lastLibraryHit.value = { index: idx, at: now }
}



function defaultCopyName(name: string): string {
  const i = name.lastIndexOf('.')
  return i > 0 ? `${name.slice(0, i)}_copy${name.slice(i)}` : `${name}_copy`
}

function openLibraryAction(mode: 'rename' | 'move' | 'copy') {
  const row = libraryRows.value[selectedLibraryIndex.value]
  const res = row?.resource
  if (!res) {
    status.value = '先在 Library 选一个资源'
    return
  }
  libraryActionError.value = ''
  libraryAction.value = {
    mode,
    row,
    value: mode === 'rename' ? res.name : mode === 'move' ? res.path : defaultCopyName(res.name),
  }
}

async function deleteLibraryResource() {
  const row = libraryRows.value[selectedLibraryIndex.value]
  const res = row?.resource
  if (!res) {
    status.value = '先在 Library 选一个资源'
    return
  }
  if (!window.confirm(`删除资源 ${res.package}/${res.name}？此操作会删除文件与 package.xml 登记。`)) return
  libraryActionBusy.value = true
  try {
    await api.deleteResource({ project, package: res.package, id: res.id })
    status.value = `已删除 ${res.name}`
    const key = `${res.package}/${res.name}`
    const tab = docs.value.findIndex((d) => d.key === key)
    if (tab >= 0) closeDoc(tab)
    await refreshLibrary()
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
  } finally {
    libraryActionBusy.value = false
  }
}

async function submitLibraryAction() {
  const a = libraryAction.value
  if (!a) return
  const name = a.value.trim()
  if (!name) {
    libraryActionError.value = '名称不能为空'
    return
  }
  libraryActionError.value = ''
  libraryActionBusy.value = true
  try {
    if (a.mode === 'folder') {
      const packageName = a.row.packageName ?? a.row.folder?.package ?? a.row.resource?.package ?? ''
      const path = a.row.folder?.path ?? a.row.resource?.path ?? '/'
      await api.createFolder({ project, package: packageName, path, name })
      status.value = `已新建文件夹 ${packageName}${path}${name}`
    } else if (a.mode === 'renameFolder') {
      const folder = a.row.folder
      if (!folder) return
      await api.renameFolder({ project, package: folder.package, path: folder.path, name })
      status.value = `已重命名文件夹 ${folder.path} → ${name}`
    } else {
      const res = a.row.resource
      if (!res) return
      if (a.mode === 'rename') {
        await api.renameResource({ project, package: res.package, id: res.id, name })
        status.value = `已重命名 ${res.name} → ${name}`
      } else if (a.mode === 'move') {
        await api.moveResource({ project, package: res.package, id: res.id, path: name || '/' })
        status.value = `已移动 ${res.name} → ${name || '/'}`
      } else {
        const r = await api.copyResource({ project, package: res.package, id: res.id, name })
        status.value = `已复制 ${res.name} → ${r.name}`
      }
    }
    libraryAction.value = null
    await refreshLibrary()
  } catch (e) {
    libraryActionError.value = e instanceof Error ? e.message : String(e)
  } finally {
    libraryActionBusy.value = false
  }
}

// ---------------------------------------------------------------------------
// Library 右键菜单 / 文件夹 / 收藏 / 分组 / 包级操作
// ---------------------------------------------------------------------------
const favoriteSelectedResource = computed(
  () => favoritesRows.value[favoriteSelectedIndex.value]?.resource ?? null,
)

function favoriteKey(packageName: string, id: string): string {
  return `${packageName}/${id}`
}

function isFavorite(res: { package: string; id: string } | null | undefined): boolean {
  return !!res && libraryPrefs.value.favorites.some((f) => f.package === res.package && f.id === res.id)
}

async function persistLibraryPrefs() {
  try {
    await api.writeSettings(project, 'Library', libraryPrefs.value)
  } catch (e) {
    status.value = `保存 Library 设置失败：${e instanceof Error ? e.message : String(e)}`
  }
}

async function loadLibraryPrefs() {
  try {
    const r = await api.settings(project, 'Library')
    const v = (r.value ?? {}) as Record<string, any>
    const favorites = Array.isArray(v.favorites)
      ? v.favorites
          .filter((f: any) => f && typeof f.package === 'string' && typeof f.id === 'string')
          .map((f: any) => ({ package: f.package, id: f.id }))
      : []
    const groups = Array.isArray(v.groups)
      ? v.groups
          .filter((g: any) => g && typeof g.name === 'string' && g.name.trim())
          .map((g: any) => ({
            name: g.name.trim(),
            packages: Array.isArray(g.packages) ? g.packages.filter((p: any) => typeof p === 'string') : [],
          }))
      : []
    libraryPrefs.value = {
      favorites,
      groups,
      activeGroup: typeof v.activeGroup === 'string' ? v.activeGroup : 'All Packages',
    }
    if (
      libraryPrefs.value.activeGroup !== 'All Packages' &&
      !groups.some((g: LibraryGroup) => g.name === libraryPrefs.value.activeGroup)
    ) {
      libraryPrefs.value.activeGroup = 'All Packages'
    }
  } catch {
    libraryPrefs.value = { favorites: [], groups: [], activeGroup: 'All Packages' }
  }
}

async function refreshFavorites() {
  const { resources } = await api.resources(project)
  const wanted = new Set(libraryPrefs.value.favorites.map((f) => favoriteKey(f.package, f.id)))
  const byPkg = new Map<string, Res[]>()
  for (const r of resources) {
    if (!wanted.has(favoriteKey(r.package, r.id))) continue
    const list = byPkg.get(r.package) ?? []
    list.push(r)
    byPkg.set(r.package, list)
  }
  const rows: LibraryRow[] = []
  const items: Record<string, string>[] = []
  const push = (row: LibraryRow) => {
    rows.push(row)
    items.push({ title: row.title, level: row.level })
  }
  for (const packageName of [...byPkg.keys()].sort()) {
    push({ title: packageName, level: '0', packageName })
    for (const r of [...(byPkg.get(packageName) ?? [])].sort((a, b) => a.name.localeCompare(b.name))) {
      push({
        title: r.name,
        level: '1',
        resource: {
          package: packageName,
          id: r.id,
          name: r.name,
          file: r.file ?? '',
          kind: r.kind,
          path: r.path,
          exported: r.exported,
          width: r.width,
          height: r.height,
          scale: r.scale ?? null,
          scale9: r.scale9 ?? null,
          branchOwned: r.branchOwned === true,
          branchId: r.branchId ?? null,
        },
      })
    }
  }
  favoritesRows.value = rows
  if (favoriteSelectedIndex.value >= rows.length) favoriteSelectedIndex.value = -1
  ;(window as any).__reaFavoritesRows = rows
  await nextTick()
  favoritesStage.value?.setListItems?.('treeView', items)
}

async function ensureFavoritesView() {
  if (!favoritesComp.value) {
    try {
      favoritesComp.value = await api.component(project, 'Builder', 'FavoritesView.xml')
      await nextTick()
      setTimeout(() => void refreshFavorites(), 350)
    } catch {
      favoritesComp.value = null
    }
    return
  }
  void refreshFavorites()
}

function activateLibraryRow(row: LibraryRow | null | undefined) {
  const res = row?.resource
  if (!res) return
  if (res.kind === 'movieclip') void previewMovieclip(res)
  else if (res.kind === 'font' && /\.fnt$/i.test(res.name)) void openFontEditor(row)
  else if (res.kind === 'font') status.value = 'TTF 字体信息对话框未接（当前只支持位图 .fnt）'
  else void openDoc(res)
}

function onFavoritesHit(p: { raw: any; owner: any }) {
  const owner = String(p.owner?.name ?? '')
  if (owner === 'btnCollapseAll') {
    favoritesStage.value?.collapseAllTrees?.()
    return
  }
  if (owner === 'btnExpandAll') {
    favoritesStage.value?.expandAllTrees?.()
    return
  }
  const idx = Number(p.raw?.listIndex)
  if (!Number.isFinite(idx)) return
  favoriteSelectedIndex.value = idx
  const row = favoritesRows.value[idx]
  if (!row?.resource) return
  const now = Date.now()
  const prev = lastFavoriteHit.value
  if (prev && prev.index === idx && now - prev.at < 450) {
    lastFavoriteHit.value = null
    activateLibraryRow(row)
    return
  }
  lastFavoriteHit.value = { index: idx, at: now }
}

function groupNames(): string[] {
  return ['All Packages', ...libraryPrefs.value.groups.map((g) => g.name)]
}

function resetLibraryScroll(tries = 12) {
  const stage = libraryStage.value
  if (!stage?.scrollListTo) {
    if (tries > 0) setTimeout(() => resetLibraryScroll(tries - 1), 200)
    return
  }
  const ok = stage.scrollListTo('treeView', 0)
  const off = (stage.listScroll?.() as [string, number][] | undefined)?.find((x) =>
    String(x[0]).endsWith(':treeView'),
  )?.[1]
  if ((!ok || (off ?? 0) !== 0) && tries > 0) {
    setTimeout(() => resetLibraryScroll(tries - 1), 200)
  }
}

function syncLibraryGroupCombo(tries = 20) {
  const stage = libraryStage.value
  if (!stage?.setComboBoxItems) {
    if (tries > 0) setTimeout(() => syncLibraryGroupCombo(tries - 1), 250)
    return
  }
  const itemsOk = stage.setComboBoxItems('group', groupNames())
  const titleOk = stage.setComboTitle('group', libraryPrefs.value.activeGroup)
  if ((!itemsOk || !titleOk) && tries > 0) {
    setTimeout(() => syncLibraryGroupCombo(tries - 1), 250)
  }
}

async function applyLibraryGroup(name: string) {
  libraryPrefs.value.activeGroup = name || 'All Packages'
  await persistLibraryPrefs()
  selectedLibraryIndex.value = -1
  await refreshLibrary()
  resetLibraryScroll()
  syncLibraryGroupCombo()
  status.value = `Library 分组 → ${libraryPrefs.value.activeGroup}`
}

function openGroupsEditor() {
  groupsDraft.value = libraryPrefs.value.groups.map((g) => ({ name: g.name, packages: [...g.packages] }))
  groupsActive.value = 0
  groupsNewName.value = ''
  groupsError.value = ''
  groupsOpen.value = true
}

function closeGroupsEditor() {
  groupsOpen.value = false
  groupsError.value = ''
}

function addGroupDraft() {
  const name = groupsNewName.value.trim()
  if (!name) {
    groupsError.value = '分组名不能为空'
    return
  }
  if (name === 'All Packages' || groupsDraft.value.some((g) => g.name === name)) {
    groupsError.value = `分组已存在：${name}`
    return
  }
  groupsDraft.value.push({ name, packages: [] })
  groupsActive.value = groupsDraft.value.length - 1
  groupsNewName.value = ''
  groupsError.value = ''
}

function removeGroupDraft() {
  if (!groupsDraft.value.length) return
  groupsDraft.value.splice(groupsActive.value, 1)
  groupsActive.value = Math.max(0, Math.min(groupsActive.value, groupsDraft.value.length - 1))
}

function toggleGroupDraftPackage(packageName: string) {
  const group = groupsDraft.value[groupsActive.value]
  if (!group) return
  const i = group.packages.indexOf(packageName)
  if (i >= 0) group.packages.splice(i, 1)
  else group.packages.push(packageName)
}

async function saveGroupsEditor() {
  libraryPrefs.value.groups = groupsDraft.value.map((g) => ({
    name: g.name,
    packages: [...g.packages],
  }))
  if (
    libraryPrefs.value.activeGroup !== 'All Packages' &&
    !libraryPrefs.value.groups.some((g) => g.name === libraryPrefs.value.activeGroup)
  ) {
    libraryPrefs.value.activeGroup = 'All Packages'
  }
  await persistLibraryPrefs()
  groupsOpen.value = false
  await refreshLibrary()
  syncLibraryGroupCombo()
  status.value = 'Library 分组已保存'
}

async function toggleFavorite(row: LibraryRow | null | undefined) {
  const res = row?.resource
  if (!res) {
    status.value = '先选一个资源'
    return
  }
  const key = favoriteKey(res.package, res.id)
  const i = libraryPrefs.value.favorites.findIndex((f) => favoriteKey(f.package, f.id) === key)
  if (i >= 0) {
    libraryPrefs.value.favorites.splice(i, 1)
    status.value = `已取消收藏 ${res.name}`
  } else {
    libraryPrefs.value.favorites.push({ package: res.package, id: res.id })
    status.value = `已收藏 ${res.name}`
  }
  await persistLibraryPrefs()
  if (leftTab.value === 'favorites' || favoritesComp.value) void refreshFavorites()
}

async function removeFavoriteSelection() {
  const res = favoriteSelectedResource.value
  if (!res) return
  libraryPrefs.value.favorites = libraryPrefs.value.favorites.filter(
    (f) => !(f.package === res.package && f.id === res.id),
  )
  await persistLibraryPrefs()
  await refreshFavorites()
  status.value = `已取消收藏 ${res.name}`
}

function libraryMenuOpen(e: MouseEvent) {
  if (leftTab.value !== 'library' || !showLibrary) return
  const hit = libraryStage.value?.hitAt?.(e.clientX, e.clientY)
  const idx = Number(hit?.listIndex)
  if (!Number.isFinite(idx) || !libraryRows.value[idx]) return
  selectedLibraryIndex.value = idx
  const rect = shellEl.value?.getBoundingClientRect()
  libraryMenu.value = {
    x: Math.max(4, e.clientX - (rect?.left ?? 0)),
    y: Math.max(4, e.clientY - (rect?.top ?? 0)),
    rowIndex: idx,
  }
}

function libraryMenuRow(): LibraryRow | null {
  const state = libraryMenu.value
  return state ? libraryRows.value[state.rowIndex] ?? null : null
}

function openLibraryMenuAt(index: number) {
  if (!Number.isFinite(index) || !libraryRows.value[index]) return false
  selectedLibraryIndex.value = index
  libraryMenu.value = { x: 40, y: 80, rowIndex: index }
  return true
}

async function copyText(text: string) {
  clipboardText.value = text
  try {
    if (!navigator.clipboard?.writeText) throw new Error('clipboard unavailable')
    await navigator.clipboard.writeText(text)
  } catch {
    try {
      const ta = document.createElement('textarea')
      ta.value = text
      ta.style.position = 'fixed'
      ta.style.opacity = '0'
      document.body.appendChild(ta)
      ta.select()
      document.execCommand('copy')
      ta.remove()
    } catch {
      // 剪贴板不可用时至少保留 clipboardText，状态栏可见。
    }
  }
  status.value = `已复制：${text}`
}

async function revealLibraryRow(row: LibraryRow | null | undefined, dryRun = false) {
  if (!row) return { path: '', spawned: false }
  try {
    const r = await api.reveal({
      project,
      package: row.packageName ?? row.folder?.package ?? row.resource?.package ?? '',
      id: row.resource?.id,
      path: row.folder?.path,
      dry_run: dryRun,
    })
    status.value = dryRun ? `将打开 ${r.path}` : `资源管理器 → ${r.path}`
    return r
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
    return { path: '', spawned: false }
  }
}

function openFolderCreate(row: LibraryRow | null | undefined) {
  if (!row) return
  libraryActionError.value = ''
  libraryAction.value = { mode: 'folder', row, value: 'NewFolder' }
}

/** 行对应的“当前文件夹”：文件夹行=自身，资源行=所在目录，包行=包根目录。 */
function libraryRowFolderPath(row: LibraryRow): { package: string; path: string } {
  if (row.folder) return { package: row.folder.package, path: row.folder.path }
  if (row.resource) return { package: row.resource.package, path: row.resource.path }
  return { package: row.packageName ?? '', path: '/' }
}

function openFolderRename(row: LibraryRow | null | undefined) {
  if (!row?.folder) {
    status.value = '先在 Library 选一个文件夹'
    return
  }
  const name = row.folder.path.split('/').filter(Boolean).pop() ?? ''
  libraryActionError.value = ''
  libraryAction.value = { mode: 'renameFolder', row, value: name }
}

async function pasteAllInto(row: LibraryRow | null | undefined) {
  if (!row) return { pasted: 0 }
  if (!libraryClipboard.value.length) {
    status.value = '剪贴板里没有资源：先在资源上 Copy'
    return { pasted: 0 }
  }
  const target = libraryRowFolderPath(row)
  if (!target.package) {
    status.value = '目标行不属于任何包'
    return { pasted: 0 }
  }
  libraryActionBusy.value = true
  try {
    const rep = await api.pasteResources({
      project,
      package: target.package,
      path: target.path,
      items: libraryClipboard.value.map((x) => ({ package: x.package, id: x.id })),
    })
    status.value = `已粘贴 ${rep.items.length} 个资源 → ${target.package}${target.path}`
    await refreshLibrary()
    return { pasted: rep.items.length }
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
    return { pasted: 0 }
  } finally {
    libraryActionBusy.value = false
  }
}

/** Duplicate Folder：整目录复制到 `<名>_copy`，资源 id 全部重新分配。 */
async function duplicateLibraryFolder(row: LibraryRow | null | undefined) {
  if (!row?.folder) {
    status.value = '先在 Library 选一个文件夹'
    return { created: '', resources: 0 }
  }
  libraryActionBusy.value = true
  try {
    const rep = await api.duplicateFolder({
      project,
      package: row.folder.package,
      path: row.folder.path,
    })
    status.value = `已复制文件夹 ${rep.path} → ${rep.new_path}（${rep.resources.length} 个资源）`
    await refreshLibrary()
    return { created: rep.new_path, resources: rep.resources.length }
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
    return { created: '', resources: 0 }
  } finally {
    libraryActionBusy.value = false
  }
}

async function deleteLibraryFolder(row: LibraryRow | null | undefined, force = false) {
  if (!row?.folder) {
    status.value = '先在 Library 选一个文件夹'
    return { removed: false, resources: 0, references: [] as string[] }
  }
  const packageName = row.folder.package
  const path = row.folder.path
  libraryActionBusy.value = true
  try {
    const dry = await api.deleteFolder({ project, package: packageName, path, dryRun: true })
    const listed = dry.resources.length
    if (!force) {
      const msg = dry.references.length
        ? `文件夹 ${path} 下有 ${listed} 个资源，仍被 ${dry.references.length} 个组件引用（如 ${dry.references.slice(0, 3).join('、')}）。强行删除会让这些引用失效，继续？`
        : `删除文件夹 ${path} 及其下 ${listed} 个资源？会删除文件与 package.xml 登记。`
      if (!window.confirm(msg)) return { removed: false, resources: listed, references: dry.references }
    }
    const done = await api.deleteFolder({
      project,
      package: packageName,
      path,
      force: force || dry.references.length > 0,
    })
    if (done.dry_run) return { removed: false, resources: listed, references: dry.references }
    status.value = `已删除文件夹 ${path}（${done.resources.length} 个资源）`
    await refreshLibrary()
    return { removed: done.removed, resources: done.resources.length, references: done.references }
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
    return { removed: false, resources: 0, references: [] as string[] }
  } finally {
    libraryActionBusy.value = false
  }
}

/** Open with Default：用系统默认程序打开资源文件（目录退回资源管理器）。 */
async function openLibraryRowDefault(row: LibraryRow | null | undefined, dryRun = false) {
  if (!row) return { path: '', spawned: false }
  try {
    const r = await api.openExternal({
      project,
      package: row.resource?.package ?? row.folder?.package ?? row.packageName ?? '',
      id: row.resource?.id,
      path: row.folder?.path,
      dryRun,
    })
    status.value = dryRun ? `将用默认程序打开 ${r.path}` : `默认程序 → ${r.path}`
    return r
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
    return { path: '', spawned: false }
  }
}

async function setLibraryRowExported(row: LibraryRow, exported: boolean) {
  const res = row.resource
  if (!res) return
  try {
    await api.setResourceExported({ project, package: res.package, id: res.id, exported })
    status.value = `${exported ? '已设为导出' : '已取消导出'}：${res.name}`
    await refreshLibrary()
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
  }
}

function startUpdateResource(row: LibraryRow) {
  if (!row.resource) return
  libraryUpdate.value = {
    row,
    source: '',
    dataBase64: '',
    fileName: '',
    error: '',
    busy: false,
  }
}

function closeLibraryUpdate() {
  libraryUpdate.value = null
}

function readFileBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => {
      const text = String(reader.result ?? '')
      resolve(text.includes(',') ? text.slice(text.indexOf(',') + 1) : text)
    }
    reader.onerror = () => reject(reader.error ?? new Error('读取文件失败'))
    reader.readAsDataURL(file)
  })
}

async function onUpdateFilePicked(e: Event) {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file || !libraryUpdate.value) return
  try {
    libraryUpdate.value.dataBase64 = await readFileBase64(file)
    libraryUpdate.value.source = ''
    libraryUpdate.value.fileName = file.name
    libraryUpdate.value.error = ''
  } catch (err) {
    libraryUpdate.value.error = err instanceof Error ? err.message : String(err)
  } finally {
    input.value = ''
  }
}

async function submitLibraryUpdate() {
  const up = libraryUpdate.value
  const res = up?.row.resource
  if (!up || !res) return
  if (!up.source.trim() && !up.dataBase64) {
    up.error = '先选择一个文件，或填写服务器上的源文件路径'
    return
  }
  up.error = ''
  up.busy = true
  try {
    await api.replaceResource({
      project,
      package: res.package,
      id: res.id,
      source: up.source.trim() || undefined,
      data_base64: up.dataBase64 || undefined,
      name: up.fileName || res.name,
    })
    status.value = `已更新资源 ${res.name}`
    libraryUpdate.value = null
    await refreshLibrary()
    if (res.kind === 'component') await reloadActiveDoc()
  } catch (e) {
    up.error = e instanceof Error ? e.message : String(e)
  } finally {
    up.busy = false
  }
}

async function openPackageSettings(packageName: string) {
  try {
    const info = await api.packageInfo(project, packageName)
    packageSettings.value = {
      package: info.package,
      id: info.id,
      dir: info.dir,
      resources: info.resources,
      exported: info.exported,
      jpegQuality: info.jpeg_quality === null ? '' : String(info.jpeg_quality),
      compressPng: info.compress_png === null ? 'inherit' : info.compress_png ? 'true' : 'false',
      error: '',
      busy: false,
    }
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
  }
}

function closePackageSettings() {
  packageSettings.value = null
}

async function savePackageSettings() {
  const st = packageSettings.value
  if (!st) return
  const raw = String(st.jpegQuality ?? '').trim()
  let jpeg: number | null = null
  if (raw) {
    const n = Number(raw)
    if (!Number.isInteger(n) || n < 0 || n > 100) {
      st.error = 'JPEG 质量必须是 0..100 的整数'
      return
    }
    jpeg = n
  }
  const compress = st.compressPng === 'inherit' ? null : st.compressPng === 'true'
  st.error = ''
  st.busy = true
  try {
    const info = await api.writePackageSettings({
      project,
      package: st.package,
      jpeg_quality: jpeg,
      compress_png: compress,
    })
    packageSettings.value = {
      ...st,
      resources: info.resources,
      exported: info.exported,
      jpegQuality: info.jpeg_quality === null ? '' : String(info.jpeg_quality),
      compressPng: info.compress_png === null ? 'inherit' : info.compress_png ? 'true' : 'false',
      busy: false,
    }
    status.value = `包设置已保存：${st.package}`
  } catch (e) {
    st.error = e instanceof Error ? e.message : String(e)
  } finally {
    st.busy = false
  }
}

async function removePackage(packageName: string) {
  try {
    const dry = await api.removePackage({ project, package: packageName, dry_run: true })
    const branchHint = dry.branch_dirs.length ? `\n分支副本仍保留：${dry.branch_dirs.join(', ')}` : ''
    if (!window.confirm(`删除包 ${packageName}？此操作会移除 assets/${packageName}，不可撤销。${branchHint}`)) {
      return
    }
    await api.removePackage({ project, package: packageName })
    docs.value = docs.value.filter((d) => d.comp.package !== packageName)
    if (activeDoc.value >= docs.value.length) activeDoc.value = docs.value.length - 1
    void syncOfficialPanels()
    status.value = `已删除包 ${packageName}`
    await refreshLibrary()
    if (favoritesComp.value) void refreshFavorites()
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
  }
}

async function locateCurrentDocument() {
  const cur = doc.value
  if (!cur) {
    status.value = '没有活动文档'
    return { located: false }
  }
  leftTab.value = 'library'
  if (appliedFilter.value) await clearLibraryFilter()
  let idx = libraryRows.value.findIndex(
    (r) => r.resource && r.resource.package === cur.package && r.resource.name === cur.component,
  )
  if (idx < 0 && libraryPrefs.value.activeGroup !== 'All Packages') {
    libraryPrefs.value.activeGroup = 'All Packages'
    await persistLibraryPrefs()
    await refreshLibrary()
    syncLibraryGroupCombo()
    idx = libraryRows.value.findIndex(
      (r) => r.resource && r.resource.package === cur.package && r.resource.name === cur.component,
    )
  }
  if (idx < 0) {
    status.value = `Library 中找不到当前文档 ${cur.package}/${cur.component}`
    return { located: false }
  }
  selectedLibraryIndex.value = idx
  libraryStage.value?.expandTreeTo?.(idx)
  await nextTick()
  libraryStage.value?.scrollListTo?.('treeView', Math.max(0, idx * 22 - 4 * 22))
  status.value = `定位当前文档 → ${cur.package}/${cur.component}`
  return { located: true, index: idx }
}

async function libraryMenuAction(action: string) {
  const row = libraryMenuRow()
  libraryMenu.value = null
  if (!row) return
  switch (action) {
    case 'open':
      activateLibraryRow(row)
      return
    case 'editMovieClip':
      if (row.resource?.kind === 'movieclip') {
        void openMovieclipEditor(row.resource.package, row.resource.name)
      }
      return
    case 'editFont':
      if (row.resource?.kind === 'font') {
        void openFontEditor(row)
      }
      return
    case 'rename':
    case 'move':
    case 'copy':
      openLibraryAction(action)
      return
    case 'copyForPaste': {
      const res = row.resource
      if (!res) return
      libraryClipboard.value = [
        ...libraryClipboard.value.filter((x) => !(x.package === res.package && x.id === res.id)),
        { package: res.package, id: res.id, name: res.name },
      ]
      status.value = `已复制 ${res.name}（剪贴板 ${libraryClipboard.value.length} 项）`
      return
    }
    case 'pasteAll':
      await pasteAllInto(row)
      return
    case 'renameFolder':
      openFolderRename(row)
      return
    case 'deleteFolder':
      await deleteLibraryFolder(row)
      return
    case 'duplicateFolder':
      await duplicateLibraryFolder(row)
      return
    case 'openDefault':
      await openLibraryRowDefault(row)
      return
    case 'componentProps':
      await openComponentProps(row)
      return
    case 'imageEditor': {
      const res = row.resource
      if (res) await openImageEditorFor(res.package, res.id)
      return
    }
    case 'branchPackage':
      await openBranchPackage(row)
      return
    case 'copyToBranch':
      await copyRowToBranch(row)
      return
    case 'delete':
      await deleteLibraryResource()
      return
    case 'copyUrl': {
      const res = row.resource
      if (!res) return
      const pid = await packageIdOf(res.package)
      await copyText(pid ? `ui://${pid}${res.id}` : `ui://${res.package}/${res.name}`)
      return
    }
    case 'copyName': {
      const name =
        row.resource?.name ??
        (row.folder ? row.folder.path.split('/').filter(Boolean).pop() : row.packageName) ??
        row.title
      await copyText(name)
      return
    }
    case 'toggleExported': {
      const res = row.resource
      if (res) await setLibraryRowExported(row, !res.exported)
      return
    }
    case 'update':
      startUpdateResource(row)
      return
    case 'reveal':
      await revealLibraryRow(row)
      return
    case 'newFolder':
      openFolderCreate(row)
      return
    case 'packageSettings':
      if (row.packageName) await openPackageSettings(row.packageName)
      return
    case 'removePackage':
      if (row.packageName) await removePackage(row.packageName)
      return
    case 'toggleFavorite':
      await toggleFavorite(row)
      return
    case 'locate':
      await locateCurrentDocument()
      return
    case 'editGroups':
      openGroupsEditor()
      return
    default:
      status.value = `未实现的 Library 菜单：${action}`
  }
}

function logEditor(text: string, level = 'info') {
  editorLog.value.push({ text, level })
  if (editorLog.value.length > 200) editorLog.value.shift()
  void syncConsole()
}

async function syncConsole() {
  await nextTick()
  setTimeout(() => {
    consoleStage.value?.setListItems?.(
      'list',
      editorLog.value.map((l) => ({ title: l.text })),
    )
  }, 120)
}

function switchLeftTab(tab: LeftTab) {
  leftTab.value = tab
  if (tab === 'favorites') void ensureFavoritesView()
  if (tab === 'search') void syncSearchList()
  if (tab === 'console') void syncConsole()
}

/** View → Library/Favorites/Search/Console：左栏只有一个容器，按 tab 显隐。 */
function toggleLeftPanel(tab: LeftTab): { shown: boolean; tab: LeftTab; reason?: string } {
  if (!showLibrary) {
    status.value = 'Library 面板被当前 URL 的 library=0 禁用'
    return { shown: false, tab, reason: 'disabled' }
  }
  if (libraryPanelVisible.value && leftTab.value === tab) {
    libraryPanelVisible.value = false
    status.value = `${tab} 面板已隐藏`
    return { shown: false, tab }
  }
  libraryPanelVisible.value = true
  switchLeftTab(tab)
  status.value = `${tab} 面板已显示`
  return { shown: true, tab }
}

function onConsoleHit(p: { raw: any; owner: any; comp?: any }) {
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (name === 'btnClear') {
    editorLog.value = []
    void syncConsole()
    return
  }
  if (name === 'btnCopy') {
    const text = editorLog.value.map((l) => l.text).join(String.fromCharCode(10))
    void navigator.clipboard?.writeText(text)
    status.value = 'Console 已复制'
  }
}

async function syncSearchList() {
  await nextTick()
  setTimeout(() => {
    searchStage.value?.setListItems?.(
      'list',
      searchResults.value.map((r) => ({
        title: `${r.package} / ${r.path === '/' ? '' : r.path.slice(1)}${r.name}`,
      })),
    )
    searchStage.value?.setText?.('result', `${searchResults.value.length}个结果`)
  }, 180)
}

async function performSearch() {
  const keyword = String(searchStage.value?.getInput?.('keyword') ?? '').trim()
  try {
    const r = await api.resources(project)
    const needle = keyword.toLowerCase()
    searchResults.value = needle
      ? r.resources.filter((x) => x.name.toLowerCase().includes(needle))
      : r.resources
    await syncSearchList()
    status.value = `搜索：${searchResults.value.length} 个结果`
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
  }
}

function onSearchHit(p: { raw: any; owner: any; comp?: any }) {
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (name === 'find') {
    void performSearch()
    return
  }
  const idx = Number(p.raw?.listIndex)
  if (!Number.isFinite(idx)) return
  const res = searchResults.value[idx]
  if (!res) return
  const now = Date.now()
  const prev = lastSearchHit.value
  if (prev && prev.index === idx && now - prev.at < 450) {
    lastSearchHit.value = null
    if (res.kind === 'movieclip') void previewMovieclip(res)
    else void openDoc(res)
    return
  }
  lastSearchHit.value = { index: idx, at: now }
}

async function packageIdOf(name: string): Promise<string> {
  if (!packageIds.value[name]) {
    const info = await api.info(project)
    packageIds.value = Object.fromEntries(
      Object.entries(info.packages).map(([key, value]) => [key, value.id]),
    )
  }
  return packageIds.value[name] ?? ''
}

async function reloadActiveDoc() {
  const cur = doc.value
  if (!cur) return
  try {
    const c = await api.component(project, cur.package, cur.component)
    const i = activeDoc.value
    if (i >= 0 && docs.value[i]) docs.value.splice(i, 1, { ...docs.value[i], comp: c })
  } catch {
    // 保持旧画面
  }
}

// ---------------------------------------------------------------------------
// 文档区真编辑：选中 / 拖拽 / resize / 结构增删 / 属性写回 / 撤销
// ---------------------------------------------------------------------------

function rememberDoc(rep: CommandReport) {
  const tab = currentDocTab()
  if (!tab) return
  tab.undo.push({ commands: rep.inverse, expect: rep.files })
  tab.redo = []
}

async function applyDocCommands(
  cmds: Command[],
  label: string,
  expect?: Record<string, string>,
): Promise<CommandReport | null> {
  const key = docKeyOf()
  if (!key || !cmds.length) return null
  docBusy.value = true
  docError.value = ''
  docNotice.value = ''
  try {
    const rep = await api.commands({ project, commands: cmds, expect })
    if (rep.rolled_back) {
      docError.value = '写入被回滚：校验发现新错误'
      return null
    }
    if (!rep.written) {
      docError.value = '未写入'
      return null
    }
    const tab = docs.value.find((d) => d.key === key)
    if (tab) {
      const keep = [...tab.selected]
      const c = await api.component(project, tab.comp.package, tab.comp.component)
      tab.comp = c
      tab.selected = keep.filter((id) => c.elements.some((e) => e.id === id))
      if (!tab.selected.length) tab.selected = [c.elements[0]?.id ?? '']
    }
    docNotice.value = label
    return rep
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
    return null
  } finally {
    docBusy.value = false
  }
}

async function docUndo(): Promise<{ undone: boolean; report: CommandReport | null }> {
  const tab = currentDocTab()
  if (!tab || docBusy.value) return { undone: false, report: null }
  const entry = tab.undo.pop()
  if (!entry) {
    docNotice.value = '没有可撤销的操作'
    return { undone: false, report: null }
  }
  const rep = await applyDocCommands(entry.commands, '已撤销', entry.expect)
  if (rep) {
    tab.redo.push({ commands: rep.inverse, expect: rep.files })
    return { undone: true, report: rep }
  }
  tab.undo.push(entry)
  return { undone: false, report: null }
}

async function docRedo(): Promise<{ undone: boolean; report: CommandReport | null }> {
  const tab = currentDocTab()
  if (!tab || docBusy.value) return { undone: false, report: null }
  const entry = tab.redo.pop()
  if (!entry) {
    docNotice.value = '没有可重做的操作'
    return { undone: false, report: null }
  }
  const rep = await applyDocCommands(entry.commands, '已重做', entry.expect)
  if (rep) {
    tab.undo.push({ commands: rep.inverse, expect: rep.files })
    return { undone: true, report: rep }
  }
  tab.redo.push(entry)
  return { undone: false, report: null }
}

watch(
  () => [docKeyOf(), JSON.stringify(doc.value?.transitions ?? [])],
  () => {
    docTransitions.value = JSON.parse(JSON.stringify(doc.value?.transitions ?? [])) as TransitionInfo[]
  },
  { immediate: true },
)

async function saveDocTransitions() {
  if (!doc.value) return
  docBusy.value = true
  docError.value = ''
  docNotice.value = ''
  try {
    const payload = docTransitions.value.map((t) => {
      const copy: Record<string, unknown> = { ...t }
      // API 会把缺省值补成 false/0/24；写回时去掉这些默认值，避免 XML 被无意义膨胀。
      if (copy.autoPlay === false) delete copy.autoPlay
      if (copy.autoPlayRepeat === 0) delete copy.autoPlayRepeat
      if (copy.fps === 24) delete copy.fps
      if (copy.options === '') delete copy.options
      return copy
    })
    await api.saveTransitions({
      project,
      package: doc.value.package,
      component: doc.value.component,
      transitions: payload as unknown as TransitionInfo[],
    })
    const tab = currentDocTab()
    if (tab) {
      const c = await api.component(project, tab.comp.package, tab.comp.component)
      const keep = [...tab.selected]
      tab.comp = c
      tab.selected = keep.filter((id) => c.elements.some((e) => e.id === id))
    }
    docTransitions.value = JSON.parse(
      JSON.stringify(currentDocTab()?.comp.transitions ?? []),
    ) as TransitionInfo[]
    docNotice.value = '动效已保存'
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  } finally {
    docBusy.value = false
  }
}

function freezeTimelineAt(frame: number) {
  const t = currentTransition.value
  timelinePlayhead.value = Math.max(0, Math.round(frame))
  if (!t) return
  void docStage.value?.freezeTransition?.(t, timelinePlayhead.value / timelineFps.value)
}

function startTimelineScrub(e: PointerEvent) {
  const t = currentTransition.value
  if (!t) return
  const el = e.currentTarget as HTMLElement
  const rect = el.getBoundingClientRect()
  timelineDrag.value = {
    mode: 'scrub',
    index: -1,
    startX: e.clientX,
    startFrame: 0,
    startDuration: 0,
    width: rect.width || 1,
  }
  const move = (ev: PointerEvent) => {
    const d = timelineDrag.value
    if (!d || d.mode !== 'scrub') return
    const pct = Math.max(0, Math.min(1, (ev.clientX - rect.left) / d.width))
    freezeTimelineAt(pct * timelineFrames.value)
  }
  move(e)
  window.addEventListener('pointermove', move)
  window.addEventListener(
    'pointerup',
    () => {
      window.removeEventListener('pointermove', move)
      timelineDrag.value = null
    },
    { once: true },
  )
}

function playTimeline() {
  const t = currentTransition.value
  if (t) void docStage.value?.playTransition?.(t)
}

function stopTimeline() {
  docStage.value?.stopTransition?.()
}

function addTimelineKeyframe() {
  const t = currentTransition.value
  if (!t) return
  t.items.push({
    time: String(Math.max(0, Math.round(timelinePlayhead.value))),
    type: 'XY',
    target: '',
    value: '',
  })
  timelineKeyIndex.value = t.items.length - 1
}

function removeTimelineKeyframe() {
  const t = currentTransition.value
  if (!t || timelineKeyIndex.value < 0) return
  t.items.splice(timelineKeyIndex.value, 1)
  timelineKeyIndex.value = -1
}

function startKeyframeDrag(e: PointerEvent, mode: 'move' | 'resize', index: number) {
  const t = currentTransition.value
  const item = t?.items[index]
  if (!t || !item) return
  const key = e.currentTarget as HTMLElement
  const track = key.closest('.shell-timeline-track') as HTMLElement | null
  const width = track?.getBoundingClientRect().width || 1
  timelineKeyIndex.value = index
  timelineDrag.value = {
    mode,
    index,
    startX: e.clientX,
    startFrame: Number(item.time) || 0,
    startDuration: Number(item.duration) || 0,
    width,
  }
  const move = (ev: PointerEvent) => {
    const d = timelineDrag.value
    if (!d || d.mode === 'scrub') return
    const delta = ((ev.clientX - d.startX) / d.width) * timelineFrames.value
    const cur = currentTransition.value?.items[d.index]
    if (!cur) return
    if (d.mode === 'move') {
      cur.time = String(Math.max(0, Math.round(d.startFrame + delta)))
      timelinePlayhead.value = Number(cur.time) || 0
    } else {
      cur.duration = String(Math.max(0, Math.round(d.startDuration + delta)))
    }
  }
  window.addEventListener('pointermove', move)
  window.addEventListener(
    'pointerup',
    () => {
      window.removeEventListener('pointermove', move)
      timelineDrag.value = null
      freezeTimelineAt(timelinePlayhead.value)
    },
    { once: true },
  )
  e.preventDefault()
}

function keyframeStyle(item: Record<string, string>) {
  const total = timelineFrames.value
  const left = Math.max(0, Math.min(100, ((Number(item.time) || 0) / total) * 100))
  const dur = Math.max(0, Number(item.duration) || 0)
  const width = Math.max(2, Math.min(100 - left, (dur / total) * 100))
  return { left: `${left}%`, width: `${width}%` }
}

function revertDocTransitions() {
  docTransitions.value = JSON.parse(
    JSON.stringify(currentDocTab()?.comp.transitions ?? []),
  ) as TransitionInfo[]
}

async function saveAllDoc(): Promise<boolean> {
  let ok = true
  if (docTransitionsDirty.value) {
    await saveDocTransitions()
    if (docError.value) ok = false
  }
  if (docDirty.value.length) {
    const rep = await saveDocProps()
    if (!rep) ok = false
  }
  return ok
}

async function saveDocProps(): Promise<CommandReport | null> {
  if (!doc.value || !docSelected.value || !docDirty.value.length) return null
  const attrs = Object.fromEntries(docDirty.value)
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value.package,
        component: doc.value.component,
        element: docSelected.value.id || docSelected.value.name,
        attrs,
      },
    ],
    `已写入 ${Object.keys(attrs).length} 个属性`,
  )
  if (rep) rememberDoc(rep)
  return rep
}

function revertDocDraft() {
  docDraft.value = docSelected.value ? { ...docSelected.value.attrs } : {}
}

/**
 * 可直接输入的属性面板（真正的 HTML 输入框，不依赖画布命中）。
 *
 * 官方面板是画在画布上的虚拟控件：只有 Stage 把指针/键盘映射进面板内部时才能输入。
 * 在浏览器里这一步很容易完全失效，表现就是「打开组件后属性一个也改不了」。
 * 所以这里另给一套 DOM 输入框：元件的位置/尺寸/旋转/透明度/缩放/名称/可见，
 * 以及组件根的尺寸。写盘全部走命令层（`set`），因此照样能撤销/重做。
 */
const quickEl = ref<Record<string, string>>({})
const quickRoot = ref<{ w: string; h: string }>({ w: '', h: '' })
const quickNotice = ref('')

function splitPairRaw(raw: string | undefined): [string, string] {
  if (raw === undefined) return ['', '']
  const parts = String(raw).split(',')
  return [(parts[0] ?? '').trim(), (parts[1] ?? '').trim()]
}

function pairOr(raw: string | undefined, d0: string, d1: string): [string, string] {
  const [a, b] = splitPairRaw(raw)
  return [a || d0, b || d1]
}

function resetQuickDraft() {
  const root = doc.value?.root_attrs ?? {}
  const [rw, rh] = splitPairRaw(root.size)
  quickRoot.value = { w: rw, h: rh }
  const s = docSelected.value
  if (!s) {
    quickEl.value = {}
    return
  }
  const a = s.attrs
  const [x, y] = pairOr(a.xy, '0', '0')
  const [w, h] = splitPairRaw(a.size)
  const [sx, sy] = pairOr(a.scale, '1', '1')
  const alpha = a.alpha === undefined ? '100' : String(Math.round(Number(a.alpha) * 1000) / 10)
  quickEl.value = {
    name: a.name ?? s.name ?? '',
    x,
    y,
    w,
    h,
    rotation: a.rotation === undefined ? '0' : String(a.rotation),
    alpha: Number.isFinite(Number(alpha)) ? alpha : '100',
    scaleX: sx,
    scaleY: sy,
    visible: a.visible === 'false' ? 'false' : 'true',
    touchable: a.touchable === 'false' ? 'false' : 'true',
    grayded: a.grayed === 'true' ? 'true' : 'false',
  }
}

function quickNum(v: string | undefined): number {
  return Number.parseFloat(String(v ?? '').trim().replace(',', '.'))
}

function quickFlag(key: string, on: boolean) {
  quickEl.value[key] = on ? 'true' : 'false'
}

/** 不点画布也能选中元件（画布命中有问题时这是保底入口）。 */
function quickPickElement(id: string) {
  const v = String(id ?? '')
  if (!v) {
    selectDocIds([])
    return { selected: [] as string[] }
  }
  selectDocIds([v])
  return { selected: [...docSelectedIds.value] }
}

const quickElementChoices = computed(() =>
  (doc.value?.elements ?? [])
    .filter((e) => e.id)
    .map((e) => ({
      id: e.id,
      label: `${'  '.repeat(Math.max(0, e.depth - 1))}${e.name || e.id} · ${e.kind}`,
    })),
)

// 选中/文档切换时刷新“可直接输入”的草稿。注册在这里（而不是文件顶部），
// 因为 quickEl / quickRoot 这些 ref 在其上方还没初始化。
watch(
  () => [docKeyOf(), docSelected.value?.id ?? ''],
  () => {
    resetQuickDraft()
    quickNotice.value = ''
  },
  { immediate: true },
)

/** 组件根（`<component>`）的尺寸。写的是根元素，所以 element 传空串。 */
async function applyQuickRoot() {
  const comp = doc.value
  if (!comp || docBusy.value) return { saved: false }
  const [cw, ch] = splitPairRaw((comp.root_attrs ?? {}).size)
  const w = quickNum(quickRoot.value.w)
  const h = quickNum(quickRoot.value.h)
  if (!Number.isFinite(w) || !Number.isFinite(h)) {
    quickNotice.value = '组件宽度/高度要填数字'
    return { saved: false }
  }
  const next = `${w},${h}`
  if (next === `${cw},${ch}`) {
    quickNotice.value = '组件尺寸没有变化'
    return { saved: false }
  }
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: comp.package,
        component: comp.component,
        element: '',
        attrs: { size: next },
      },
    ],
    `已设置组件尺寸 ${next}`,
  )
  if (!rep) {
    quickNotice.value = docError.value || '写入失败'
    return { saved: false }
  }
  rememberDoc(rep)
  resetQuickDraft()
  return { saved: true }
}

/** 选中元件的常用属性。空着的数字输入框表示“不改”。 */
async function applyQuickEl() {
  const s = docSelected.value
  const comp = doc.value
  if (!s || !comp || docBusy.value) return { saved: false }
  const a = s.attrs
  const d = quickEl.value
  const attrs: Record<string, string> = {}
  const remove: string[] = []

  const name = String(d.name ?? '').trim()
  if (name && name !== (a.name ?? '')) attrs.name = name

  const [cx, cy] = pairOr(a.xy, '0', '0')
  const x = quickNum(d.x)
  const y = quickNum(d.y)
  if (Number.isFinite(x) && Number.isFinite(y) && (`${x},${y}` !== `${cx},${cy}`)) {
    attrs.xy = `${x},${y}`
  }

  const [cw, ch] = splitPairRaw(a.size)
  const w = quickNum(d.w)
  const h = quickNum(d.h)
  if (Number.isFinite(w) && Number.isFinite(h) && `${w},${h}` !== `${cw},${ch}`) {
    attrs.size = `${w},${h}`
  }

  const rot = quickNum(d.rotation)
  if (Number.isFinite(rot)) {
    if (Math.abs(rot) < 0.0001) {
      if (a.rotation !== undefined) remove.push('rotation')
    } else if (String(rot) !== (a.rotation ?? '')) {
      attrs.rotation = String(rot)
    }
  }

  const alphaPct = quickNum(d.alpha)
  if (Number.isFinite(alphaPct)) {
    const frac = Math.round((alphaPct / 100) * 10000) / 10000
    if (Math.abs(frac - 1) < 0.0001) {
      if (a.alpha !== undefined) remove.push('alpha')
    } else if (String(frac) !== (a.alpha ?? '')) {
      attrs.alpha = String(frac)
    }
  }

  const [csx, csy] = pairOr(a.scale, '1', '1')
  const sx = quickNum(d.scaleX)
  const sy = quickNum(d.scaleY)
  if (Number.isFinite(sx) && Number.isFinite(sy)) {
    const next = `${sx},${sy}`
    if (sx === 1 && sy === 1) {
      if (a.scale !== undefined) remove.push('scale')
    } else if (next !== `${csx},${csy}`) {
      attrs.scale = next
    }
  }

  // visible / touchable 缺省为“开”，属性值 `false` 表示关；grayed 相反（缺省关，`true` 表示开）。
  const bool = (key: string, attr: string, offValue: string, defaultOn: boolean) => {
    const want = (d[key] ?? (defaultOn ? 'true' : 'false')) === 'true'
    const has = a[attr] !== undefined
    const on = has ? (a[attr] === offValue ? !defaultOn : defaultOn) : defaultOn
    if (want === on) return
    if (want === defaultOn) {
      if (has) remove.push(attr)
    } else {
      attrs[attr] = offValue
    }
  }
  bool('visible', 'visible', 'false', true)
  bool('touchable', 'touchable', 'false', true)
  bool('grayded', 'grayed', 'true', false)

  if (!Object.keys(attrs).length && !remove.length) {
    quickNotice.value = '没有改动'
    return { saved: false }
  }
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: comp.package,
        component: comp.component,
        element: s.id || s.name,
        attrs,
        remove,
      },
    ],
    `已写入 ${Object.keys(attrs).length} 个属性`,
  )
  if (!rep) {
    quickNotice.value = docError.value || '写入失败'
    return { saved: false }
  }
  rememberDoc(rep)
  resetQuickDraft()
  return { saved: true }
}

function onDocSelect(p: { id: string; additive: boolean }) {
  if (p.additive) {
    const cur = docSelectedIds.value
    selectDocIds(cur.includes(p.id) ? cur.filter((id) => id !== p.id) : [...cur, p.id])
  } else {
    selectDocIds([p.id])
  }
}

function onDocMarquee(ids: string[]) {
  selectDocIds(ids)
}

async function onDocResize(p: { id: string; x: number; y: number; w: number; h: number }) {
  if (!doc.value || docBusy.value) return
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value.package,
        component: doc.value.component,
        element: p.id,
        attrs: { xy: `${p.x},${p.y}`, size: `${p.w},${p.h}` },
      },
    ],
    `已调整尺寸 → ${p.w}×${p.h}`,
  )
  if (rep) rememberDoc(rep)
}

async function onDocResizeMany(items: { id: string; x: number; y: number; w: number; h: number }[]) {
  if (!doc.value || docBusy.value || !items.length) return
  const comp = doc.value
  const rep = await applyDocCommands(
    items.map((t) => ({
      type: 'set',
      package: comp.package,
      component: comp.component,
      element: t.id,
      attrs: { xy: `${t.x},${t.y}`, size: `${t.w},${t.h}` },
    })),
    `已缩放 ${items.length} 个元素`,
  )
  if (rep) rememberDoc(rep)
}

async function onDocMove(moves: { id: string; x: number; y: number }[]) {
  if (!doc.value || docBusy.value || !moves.length) return
  const comp = doc.value
  const rep = await applyDocCommands(
    moves.map((m) => ({
      type: 'set',
      package: comp.package,
      component: comp.component,
      element: m.id,
      attrs: { xy: `${m.x},${m.y}` },
    })),
    moves.length > 1 ? `已移动 ${moves.length} 个元素` : `已移动 → ${moves[0].x},${moves[0].y}`,
  )
  if (rep) rememberDoc(rep)
}

async function nudgeDocSelection(dx: number, dy: number) {
  if (!doc.value || docBusy.value) return
  const els = docRootSelection.value
  if (!els.length) return
  const comp = doc.value
  const rep = await applyDocCommands(
    els.map((el) => {
      const [x, y] = size(el.attrs.xy)
      return {
        type: 'set',
        package: comp.package,
        component: comp.component,
        element: el.id,
        attrs: { xy: `${x + dx},${y + dy}` },
      }
    }),
    `已移动 ${els.length} 个元素`,
  )
  if (rep) rememberDoc(rep)
}

function docStructCmd(op: string, element: string, index?: number): Command {
  const cmd: Record<string, unknown> = {
    type: 'struct',
    op,
    package: doc.value?.package ?? '',
    component: doc.value?.component ?? '',
    element,
  }
  if (index !== undefined) cmd.index = index
  return cmd as Command
}

async function docStructApply(cmds: Command[], label: string) {
  if (!cmds.length) return null
  const rep = await applyDocCommands(cmds, label)
  if (rep) rememberDoc(rep)
  return rep
}

async function docStructAdd() {
  if (!doc.value || docBusy.value || docAdding.value) return
  docAdding.value = true
  try {
    const kind = docNewKind.value
    const pkg = doc.value.package
    const docName = doc.value.component
    let attrs: Record<string, string>
    let name: string = kind
    if (kind === 'text') {
      attrs = { xy: '10,10', size: '80,20', text: 'Text', fontSize: '12', color: '#bdbdbd' }
    } else if (kind === 'graph') {
      attrs = {
        xy: '10,10',
        size: '80,40',
        type: 'rect',
        lineSize: '1',
        lineColor: '#ffffff',
        fillColor: '#3f3f3f',
      }
    } else {
      const res = docAddChoices.value.find((r) => docResKey(r) === docNewRes.value)
      if (!res) {
        docNotice.value = kind === 'image' ? '工程里没有图片资源' : '工程里没有可用组件'
        return
      }
      attrs = { xy: '10,10', src: res.id, fileName: res.name }
      if (res.package !== pkg) {
        const pid = await packageIdOf(res.package)
        if (pid) attrs.pkg = pid
      }
      name = res.name.replace(/\.xml$/i, '')
      if (kind === 'image') {
        attrs.size = `${res.width ?? 100},${res.height ?? 100}`
      } else {
        const child = await api.component(project, res.package, res.name).catch(() => null)
        attrs.size = child?.size || '100,100'
      }
    }
    if (!doc.value || doc.value.component !== docName || doc.value.package !== pkg) return
    let index: number | undefined
    if (docRootSelection.value.length) {
      const order = docRootOrder.value
      const max = Math.max(...docRootSelection.value.map((e) => order.indexOf(e.id)))
      if (max >= 0) index = max + 1
    }
    const cmd: Record<string, unknown> = {
      type: 'struct',
      op: 'add',
      package: pkg,
      component: docName,
      kind,
      name,
      attrs,
    }
    if (index !== undefined) cmd.index = index
    const label = kind === 'text' ? '已新增文本' : kind === 'graph' ? '已新增图形' : `已新增 ${name}`
    const rep = await docStructApply([cmd as Command], label)
    if (rep) {
      const created = rep.changes
        .filter((c) => c.kind === 'add_element')
        .map((c) => c.element)
      if (created.length) selectDocIds(created)
    }
  } finally {
    docAdding.value = false
  }
}

async function docStructDelete() {
  if (!doc.value || docBusy.value) return
  const ids = docRootSelection.value.map((e) => e.id)
  if (!ids.length) {
    docNotice.value = '只支持根级元素（嵌套元素请双击进入子组件）'
    return
  }
  await docStructApply(ids.map((id) => docStructCmd('remove', id)), `已删除 ${ids.length} 个元素`)
  selectDocIds([])
}

async function docStructClone() {
  if (!doc.value || docBusy.value) return
  const ids = docRootSelection.value.map((e) => e.id)
  if (!ids.length) {
    docNotice.value = '只支持根级元素（嵌套元素请双击进入子组件）'
    return
  }
  const rep = await docStructApply(ids.map((id) => docStructCmd('clone', id)), `已克隆 ${ids.length} 个元素`)
  if (rep) {
    const created = rep.changes
      .filter((c) => c.kind === 'clone_element')
      .map((c) => c.element)
    selectDocIds(created.length ? created : ids)
  }
}

function nextGroupId(): string {
  let max = 0
  for (const e of doc.value?.elements ?? []) {
    const m = /^n(\d+)(?:_|$)/.exec(e.id || '')
    if (m) max = Math.max(max, Number(m[1]))
  }
  return `n${max + 1}_grp`
}

async function docStructGroup() {
  if (!doc.value || docBusy.value) return
  const els = docRootSelection.value
  if (els.length < 2) {
    docNotice.value = '至少选两个元件才能成组'
    return
  }
  let x0 = Infinity
  let y0 = Infinity
  let x1 = -Infinity
  let y1 = -Infinity
  for (const e of els) {
    const [x, y] = size(e.attrs.xy)
    const [w, h] = size(e.attrs.size)
    x0 = Math.min(x0, x)
    y0 = Math.min(y0, y)
    x1 = Math.max(x1, x + w)
    y1 = Math.max(y1, y + h)
  }
  const gid = nextGroupId()
  const comp = doc.value
  const cmds: Command[] = [
    {
      type: 'struct',
      op: 'add',
      package: comp.package,
      component: comp.component,
      kind: 'group',
      name: 'group',
      new_id: gid,
      attrs: {
        xy: `${Math.round(x0)},${Math.round(y0)}`,
        size: `${Math.max(1, Math.round(x1 - x0))},${Math.max(1, Math.round(y1 - y0))}`,
        advanced: 'true',
      },
    } as Command,
    ...els.map(
      (e) =>
        ({
          type: 'set',
          package: comp.package,
          component: comp.component,
          element: e.id,
          attrs: { group: gid },
        }) as Command,
    ),
  ]
  const rep = await applyDocCommands(cmds, `已成组（${els.length} 个元件）`)
  if (rep) {
    rememberDoc(rep)
    selectDocIds([gid])
  }
}

async function docStructUngroup() {
  if (!doc.value || docBusy.value) return
  const comp = doc.value
  const els = docRootSelection.value.filter((e) => (e.attrs.group ?? '') !== '')
  if (!els.length) {
    docNotice.value = '选中的元件不在组里'
    return
  }
  const groups = new Set(els.map((e) => String(e.attrs.group)))
  const cmds: Command[] = els.map(
    (e) =>
      ({
        type: 'set',
        package: comp.package,
        component: comp.component,
        element: e.id,
        remove: ['group'],
      }) as Command,
  )
  for (const gid of groups) {
    const members = (doc.value?.elements ?? []).filter((e) => e.attrs.group === gid)
    if (members.every((e) => docSelectedIds.value.includes(e.id))) {
      cmds.push(docStructCmd('remove', gid))
    }
  }
  const rep = await docApplyBatch(cmds, '已解组')
  if (rep) rememberDoc(rep)
}

// ---------------------------------------------------------------------------
// 文档操作/对齐：Align ×6 / Same Width/Height / Uniform spacing / Grid layout /
// Exchange / Paste In Center/Place / Replace / Show In Library / Convert
// ---------------------------------------------------------------------------
// 官方语义（fairygui.com/docs/editor）：选中多个元件时彼此对齐；只选一个时对容器
// 组件对齐（相同宽/高同理）。组按一个单元处理：组本身是结构节点，位移要同步到成员。
type DocLayoutUnit = {
  main: Elem
  members: Elem[]
  x: number
  y: number
  w: number
  h: number
}

function docLayoutUnits(): DocLayoutUnit[] {
  const all = doc.value?.elements ?? []
  const selected = docRootSelection.value
  const selectedIds = new Set(selected.map((e) => e.id))
  const consumed = new Set<string>()
  const units: DocLayoutUnit[] = []
  for (const el of selected) {
    if (consumed.has(el.id)) continue
    if (el.kind === 'group') {
      const members = all.filter((m) => m.attrs.group === el.id)
      consumed.add(el.id)
      for (const m of members) consumed.add(m.id)
      const [x, y] = size(el.attrs.xy)
      const [w, h] = size(el.attrs.size)
      units.push({ main: el, members: [el, ...members], x, y, w, h })
    } else {
      const gid = String(el.attrs.group ?? '')
      // 组已选中时，成员由组单元统一处理；组在选中数组后面也成立（此处先跳过）。
      if (gid && selectedIds.has(gid)) continue
      consumed.add(el.id)
      const [x, y] = size(el.attrs.xy)
      const [w, h] = size(el.attrs.size)
      units.push({ main: el, members: [el], x, y, w, h })
    }
  }
  return units
}

function docUnitMoves(unit: DocLayoutUnit, nx: number, ny: number) {
  const dx = Math.round(nx - unit.x)
  const dy = Math.round(ny - unit.y)
  if (!dx && !dy) return [] as { element: string; attrs: Record<string, string> }[]
  return unit.members.map((m) => {
    const [mx, my] = size(m.attrs.xy)
    return { element: m.id, attrs: { xy: `${mx + dx},${my + dy}` } }
  })
}

async function docApplyMoves(
  moves: { element: string; attrs: Record<string, string> }[],
  label: string,
) {
  if (!doc.value || !moves.length) return null
  const comp = doc.value
  const rep = await applyDocCommands(
    moves.map((m) => ({
      type: 'set' as const,
      package: comp.package,
      component: comp.component,
      element: m.element,
      attrs: m.attrs,
    })),
    label,
  )
  if (rep) rememberDoc(rep)
  return rep
}

type AlignWhere = 'left' | 'center' | 'right' | 'top' | 'middle' | 'bottom'

async function docAlign(where: AlignWhere) {
  if (!doc.value || docBusy.value) return { aligned: 0 }
  const units = docLayoutUnits()
  if (!units.length) {
    docNotice.value = '先选中元件（对齐工具只处理根级元件）'
    return { aligned: 0 }
  }
  const [cw, ch] = size(doc.value.size)
  const single = units.length === 1
  const minX = Math.min(...units.map((u) => u.x))
  const minY = Math.min(...units.map((u) => u.y))
  const maxX = Math.max(...units.map((u) => u.x + u.w))
  const maxY = Math.max(...units.map((u) => u.y + u.h))
  const moves: { element: string; attrs: Record<string, string> }[] = []
  for (const u of units) {
    let nx = u.x
    let ny = u.y
    if (where === 'left') nx = single ? 0 : minX
    else if (where === 'right') nx = single ? cw - u.w : maxX - u.w
    else if (where === 'center') nx = single ? (cw - u.w) / 2 : (minX + maxX - u.w) / 2
    else if (where === 'top') ny = single ? 0 : minY
    else if (where === 'bottom') ny = single ? ch - u.h : maxY - u.h
    else if (where === 'middle') ny = single ? (ch - u.h) / 2 : (minY + maxY - u.h) / 2
    moves.push(...docUnitMoves(u, nx, ny))
  }
  if (!moves.length) {
    docNotice.value = '已经对齐'
    return { aligned: 0 }
  }
  const label = {
    left: '左对齐',
    center: '水平居中',
    right: '右对齐',
    top: '上对齐',
    middle: '垂直居中',
    bottom: '下对齐',
  }[where]
  const rep = await docApplyMoves(moves, `${label}（${units.length} 个元件）`)
  return { aligned: rep ? moves.length : 0 }
}

async function docSameSize(axis: 'width' | 'height') {
  if (!doc.value || docBusy.value) return { resized: 0 }
  const units = docLayoutUnits()
  if (!units.length) {
    docNotice.value = '先选中元件（相同宽/高只处理根级元件）'
    return { resized: 0 }
  }
  if (units.some((u) => u.members.length > 1)) {
    docNotice.value = '组尺寸缩放尚未接入；请先解组或用基本属性逐个调整'
    return { resized: 0 }
  }
  const [cw, ch] = size(doc.value.size)
  const primaryId = docSelectedIds.value[0]
  const ref = singleRef(units, primaryId)
  const targetW = units.length === 1 ? cw : ref.w
  const targetH = units.length === 1 ? ch : ref.h
  const comp = doc.value
  const cmds: Command[] = []
  for (const u of units) {
    // 只量化目标轴，另一轴保持原值（避免把小数尺寸四舍五入掉）。
    const w = axis === 'width' ? Math.max(1, Math.round(targetW)) : u.w
    const h = axis === 'height' ? Math.max(1, Math.round(targetH)) : u.h
    if (w === u.w && h === u.h) continue
    cmds.push({
      type: 'set',
      package: comp.package,
      component: comp.component,
      element: u.main.id,
      attrs: { size: `${w},${h}` },
    })
  }
  if (!cmds.length) {
    docNotice.value = axis === 'width' ? '宽度已经一致' : '高度已经一致'
    return { resized: 0 }
  }
  const rep = await applyDocCommands(
    cmds,
    axis === 'width' ? `相同宽度 → ${Math.round(targetW)}` : `相同高度 → ${Math.round(targetH)}`,
  )
  if (rep) rememberDoc(rep)
  return { resized: rep ? cmds.length : 0 }
}

function singleRef(units: DocLayoutUnit[], primaryId: string | undefined): DocLayoutUnit {
  return units.find((u) => u.members.some((m) => m.id === primaryId)) ?? units[0]
}

function median(nums: number[]): number {
  if (!nums.length) return 0
  const sorted = [...nums].sort((a, b) => a - b)
  const mid = Math.floor(sorted.length / 2)
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2
}

function docArrangeDefaults(mode: ArrangeMode): { line: number; column: number; count: number } {
  const units = docLayoutUnits()
  const rowGaps: number[] = []
  const colGaps: number[] = []
  const byY = [...units].sort((a, b) => a.y - b.y || a.x - b.x)
  for (let i = 1; i < byY.length; i++) rowGaps.push(byY[i].y - (byY[i - 1].y + byY[i - 1].h))
  const byX = [...units].sort((a, b) => a.x - b.x || a.y - b.y)
  for (let i = 1; i < byX.length; i++) colGaps.push(byX[i].x - (byX[i - 1].x + byX[i - 1].w))
  return {
    line: Math.round(median(rowGaps)),
    column: Math.round(median(colGaps)),
    count: Math.max(1, Math.ceil(Math.sqrt(Math.max(1, units.length)))),
  }
}

const arrangePages = computed<Record<string, string>>(() => ({ c1: String(arrangeMode.value) }))

async function openArrange(mode: ArrangeMode) {
  if (!doc.value || docBusy.value) return { dialog: false }
  const units = docLayoutUnits()
  if (units.length < 2) {
    docNotice.value = '至少选中两个元件才能排列'
    return { dialog: false, reason: 'selection' }
  }
  arrangeMode.value = mode
  arrangeError.value = ''
  arrangeBusy.value = false
  const seq = ++arrangeSeq
  const defaults = docArrangeDefaults(mode)
  try {
    arrangeComp.value = await api.component(project, 'Builder', 'CustomArrangePanel.xml')
  } catch (e) {
    arrangeComp.value = null
    docError.value = e instanceof Error ? e.message : String(e)
    return { dialog: false, error: docError.value }
  }
  await nextTick()
  prefillArrange(mode, defaults, 24, seq)
  return { dialog: 'customArrange', mode }
}

/** 官方 CustomArrangePanel 首次渲染要等嵌套 NumericInput/atlas，输入控件可能还没进 scene。 */
function prefillArrange(
  mode: ArrangeMode,
  defaults: { line: number; column: number; count: number },
  tries: number,
  seq: number,
) {
  setTimeout(() => {
    if (seq !== arrangeSeq || !arrangeComp.value) return
    const stage = arrangeStage.value
    if (!stage) return
    const okLine = mode === 1 ? true : stage.setInput?.('lineSpacing', String(defaults.line)) === true
    const okColumn =
      mode === 0 ? true : stage.setInput?.('columnSpacing', String(defaults.column)) === true
    const okCount = mode === 2 ? stage.setInput?.('columnCount', String(defaults.count)) === true : true
    if ((!okLine || !okColumn || !okCount) && tries > 0) {
      prefillArrange(mode, defaults, tries - 1, seq)
    }
  }, 200)
}

function closeArrange() {
  arrangeSeq++
  arrangeComp.value = null
  arrangeError.value = ''
}

function onArrangeHit(p: { raw: any; owner: any }) {
  const owner = String(p.owner?.name ?? '')
  if (owner === 'ok' || String(p.raw?.component ?? '').includes('Button/Button.xml')) {
    void submitArrange()
  }
}

async function submitArrange() {
  if (!doc.value || !arrangeComp.value || arrangeBusy.value) return
  const stage = arrangeStage.value
  const num = (name: string, fallback = 0) => {
    const n = Number.parseFloat(String(stage?.getInput?.(name) ?? ''))
    return Number.isFinite(n) ? n : fallback
  }
  const line = num('lineSpacing')
  const column = num('columnSpacing')
  const rawCount = num('columnCount')
  const count =
    rawCount > 0
      ? Math.max(1, Math.round(rawCount))
      : Math.max(1, Math.ceil(Math.sqrt(docLayoutUnits().length)))
  arrangeBusy.value = true
  arrangeError.value = ''
  try {
    const r = await docArrangeApply(arrangeMode.value, line, column, count)
    if (r.moved) closeArrange()
    else arrangeError.value = docNotice.value || '排列没有产生位移'
  } finally {
    arrangeBusy.value = false
  }
}

async function docArrangeApply(mode: ArrangeMode, lineGap: number, colGap: number, columns: number) {
  if (!doc.value || docBusy.value) return { moved: 0 }
  const units = docLayoutUnits()
  if (units.length < 2) {
    docNotice.value = '至少选中两个元件才能排列'
    return { moved: 0 }
  }
  const order = docRootOrder.value
  const byOrder = (a: DocLayoutUnit, b: DocLayoutUnit) =>
    order.indexOf(a.main.id) - order.indexOf(b.main.id)
  const moves: { element: string; attrs: Record<string, string> }[] = []
  if (mode === 0) {
    const sorted = [...units].sort((a, b) => a.y - b.y || a.x - b.x || byOrder(a, b))
    let cursor = sorted[0].y
    for (const u of sorted) {
      moves.push(...docUnitMoves(u, u.x, cursor))
      cursor += u.h + lineGap
    }
  } else if (mode === 1) {
    const sorted = [...units].sort((a, b) => a.x - b.x || a.y - b.y || byOrder(a, b))
    let cursor = sorted[0].x
    for (const u of sorted) {
      moves.push(...docUnitMoves(u, cursor, u.y))
      cursor += u.w + colGap
    }
  } else {
    const sorted = [...units].sort(byOrder)
    const originX = Math.min(...units.map((u) => u.x))
    const originY = Math.min(...units.map((u) => u.y))
    const cellW = Math.max(...units.map((u) => u.w))
    const cellH = Math.max(...units.map((u) => u.h))
    const cols = Math.max(1, columns)
    sorted.forEach((u, i) => {
      const col = i % cols
      const row = Math.floor(i / cols)
      moves.push(
        ...docUnitMoves(u, originX + col * (cellW + colGap), originY + row * (cellH + lineGap)),
      )
    })
  }
  if (!moves.length) {
    docNotice.value = '已经是目标排列'
    return { moved: 0 }
  }
  const label =
    mode === 0
      ? `均匀行距（${lineGap}）`
      : mode === 1
        ? `均匀列距（${colGap}）`
        : `表格排列 ${columns} 列`
  const rep = await docApplyMoves(moves, label)
  return { moved: rep ? moves.length : 0 }
}

async function docExchangePosition() {
  if (!doc.value || docBusy.value) return { exchanged: false }
  const units = docLayoutUnits()
  if (units.length !== 2) {
    docNotice.value = '交换位置需要正好选中两个元件'
    return { exchanged: false }
  }
  const [a, b] = units
  const moves = [...docUnitMoves(a, b.x, b.y), ...docUnitMoves(b, a.x, a.y)]
  if (!moves.length) {
    docNotice.value = '两个元件位置相同'
    return { exchanged: false }
  }
  const rep = await docApplyMoves(moves, '已交换位置')
  return { exchanged: !!rep }
}

function docSelectReversed() {
  const selected = new Set(docSelectedIds.value)
  selectDocIds(docRootOrder.value.filter((id) => !selected.has(id)))
  return { selected: docSelectedIds.value.length }
}

async function ensurePackageIds() {
  if (Object.keys(packageIds.value).length) return packageIds.value
  await packageIdOf('')
  return packageIds.value
}

function packageNameOfId(id: string): string {
  const hit = Object.entries(packageIds.value).find(([, pid]) => pid === id)
  return hit ? hit[0] : ''
}

/** 在 Library 中选中并滚动到指定资源（Show In Library / Locate Current Document）。 */
async function revealLibraryResource(packageName: string, id: string) {
  if (!showLibrary) {
    status.value = 'Library 面板当前隐藏（?library=0）'
    return { revealed: false }
  }
  libraryPanelVisible.value = true
  leftTab.value = 'library'
  if (appliedFilter.value) await clearLibraryFilter()
  await nextTick()
  let idx = libraryRows.value.findIndex(
    (r) => r.resource && r.resource.package === packageName && r.resource.id === id,
  )
  if (idx < 0 && libraryPrefs.value.activeGroup !== 'All Packages') {
    libraryPrefs.value.activeGroup = 'All Packages'
    await persistLibraryPrefs()
    await refreshLibrary()
    idx = libraryRows.value.findIndex(
      (r) => r.resource && r.resource.package === packageName && r.resource.id === id,
    )
  }
  if (idx < 0) {
    status.value = `Library 中找不到 ${packageName}/${id}`
    return { revealed: false }
  }
  selectedLibraryIndex.value = idx
  libraryStage.value?.expandTreeTo?.(idx)
  await nextTick()
  // 22px 是官方 LibraryView 树的行高；留 4 行上下文。
  libraryStage.value?.scrollListTo?.('treeView', Math.max(0, idx * 22 - 4 * 22))
  status.value = `Library → ${packageName}/${libraryRows.value[idx].title}`
  return { revealed: true, index: idx }
}

function parseUiUrl(url: string): { packageId: string; id: string } | null {
  if (!url.startsWith('ui://')) return null
  const tail = url.slice('ui://'.length)
  const ids = Object.values(packageIds.value)
    .filter(Boolean)
    .sort((a, b) => b.length - a.length)
  for (const pid of ids) {
    if (tail.startsWith(pid)) return { packageId: pid, id: tail.slice(pid.length) }
  }
  return null
}

async function docShowInLibrary() {
  const el = docSelected.value
  if (!el) {
    docNotice.value = '先选中一个引用资源的元件'
    return { revealed: false }
  }
  await ensurePackageIds()
  let packageName = doc.value?.package ?? ''
  let id = String(el.attrs.src ?? '')
  const pkgId = String(el.attrs.pkg ?? '')
  if (!id) {
    // loader 用 url="ui://<pkgId><resId>"，没有 src/pkg 属性。
    const parsed = parseUiUrl(String(el.attrs.url ?? ''))
    if (!parsed) {
      docNotice.value = '该元件没有资源 URL（文本/图形等）'
      return { revealed: false }
    }
    packageName = packageNameOfId(parsed.packageId)
    id = parsed.id
  } else if (pkgId) {
    packageName = packageNameOfId(pkgId)
  }
  return revealLibraryResource(packageName, id)
}

async function openReplaceElement() {
  if (!doc.value) return { dialog: false }
  if (docRootSelection.value.length !== 1) {
    docNotice.value = '替换元件需要正好选中一个元件'
    return { dialog: false }
  }
  if (!docAddResources.value.length) await refreshDocAddResources()
  replaceError.value = ''
  const el = docSelected.value
  const current = el ? docAddResources.value.find((r) => r.id === el.attrs.src) : null
  replaceValue.value = current
    ? docResKey(current)
    : docAddResources.value[0]
      ? docResKey(docAddResources.value[0])
      : ''
  replaceOpen.value = true
  return { dialog: 'replaceElement' }
}

function closeReplaceElement() {
  replaceOpen.value = false
  replaceError.value = ''
}

const REPLACE_COMMON_ATTRS = [
  'xy',
  'size',
  'alpha',
  'rotation',
  'pivot',
  'anchor',
  'visible',
  'touchable',
  'grayed',
  'scale',
  'skew',
  'group',
  'tooltips',
  'blend',
  'customData',
]

async function submitReplaceElement() {
  const el = docSelected.value
  const comp = doc.value
  if (!el || !comp || !replaceOpen.value) return
  const res = docAddResources.value.find((r) => docResKey(r) === replaceValue.value)
  if (!res) {
    replaceError.value = '先选择一个图片/组件资源'
    return
  }
  await ensurePackageIds()
  const samePkg = res.package === comp.package
  const pkgId = samePkg ? '' : (packageIds.value[res.package] ?? '')
  try {
    if (el.kind === res.kind && (res.kind === 'image' || res.kind === 'component')) {
      const attrs: Record<string, string> = { src: res.id, fileName: res.name }
      if (pkgId) attrs.pkg = pkgId
      const cmd: Command = {
        type: 'set',
        package: comp.package,
        component: comp.component,
        element: el.id,
        attrs,
        remove: samePkg && el.attrs.pkg ? ['pkg'] : [],
      }
      const rep = await applyDocCommands([cmd], `已替换为 ${res.name}`)
      if (!rep) {
        replaceError.value = docError.value || '替换失败'
        return
      }
      rememberDoc(rep)
      replaceOpen.value = false
      return
    }
    // 跨类型替换：保留公共几何/外观属性，重建元素；子节点（Button title 等）不保留。
    const attrs: Record<string, string> = {}
    for (const key of REPLACE_COMMON_ATTRS) if (el.attrs[key] !== undefined) attrs[key] = el.attrs[key]
    attrs.size = el.attrs.size ?? `${res.width ?? 100},${res.height ?? 100}`
    attrs.src = res.id
    attrs.fileName = res.name
    if (pkgId) attrs.pkg = pkgId
    const index = docRootOrder.value.indexOf(el.id)
    const rep = await applyDocCommands(
      [
        docStructCmd('remove', el.id),
        {
          type: 'struct',
          op: 'add',
          package: comp.package,
          component: comp.component,
          kind: res.kind,
          name: el.name || res.name.replace(/\.xml$/i, ''),
          new_id: el.id,
          attrs,
          index: Math.max(0, index),
        } as Command,
      ],
      `已替换为 ${res.name}`,
    )
    if (!rep) {
      replaceError.value = docError.value || '替换失败（可能被关系/校验阻止）'
      return
    }
    rememberDoc(rep)
    selectDocIds([el.id])
    replaceOpen.value = false
  } catch (e) {
    replaceError.value = e instanceof Error ? e.message : String(e)
  }
}

function replaceChoices(): Res[] {
  const kind = docSelected.value?.kind
  return docAddResources.value
    .filter((r) => (kind === 'image' || kind === 'component' ? r.kind === kind : true))
    .sort((a, b) => (a.package + a.path + a.name).localeCompare(b.package + b.path + b.name))
}

function docMenuOpen(e: MouseEvent) {
  if (!doc.value) return
  const rect = shellEl.value?.getBoundingClientRect()
  graphMenuHit.value =
    graphEdit.value && docStage.value?.polygonHitAt
      ? docStage.value.polygonHitAt(e.clientX, e.clientY)
      : null
  docMenu.value = {
    x: Math.max(4, e.clientX - (rect?.left ?? 0)),
    y: Math.max(4, e.clientY - (rect?.top ?? 0)),
  }
}

function docMenuRun(command: string) {
  docMenu.value = null
  graphMenuHit.value = null
  void dispatch(command)
}

function docMenuAddVertex() {
  const hit = graphMenuHit.value
  docMenu.value = null
  graphMenuHit.value = null
  void graphAddVertex(hit)
}

function docMenuDeleteVertex() {
  const hit = graphMenuHit.value
  docMenu.value = null
  graphMenuHit.value = null
  void graphDeleteVertex(hit?.kind === 'vertex' ? hit.index : graphPointIndex.value)
}

function docMenuExitPolygon() {
  docMenu.value = null
  graphMenuHit.value = null
  exitGraphEdit()
}

/** 选中元件转成新组件（内容复制进新组件，原位置替换成组件实例）。 */
async function docConvertToComponent() {
  if (!doc.value || docBusy.value) return { converted: false }
  const comp = doc.value
  const units = docLayoutUnits()
  if (!units.length) {
    docNotice.value = '先选中要转换的元件'
    return { converted: false }
  }
  const baseName =
    (docSelected.value?.name || 'Converted').replace(/[^A-Za-z0-9_]/g, '') || 'Converted'
  const name = window.prompt('新组件名（英文）', `${baseName}Com`)
  if (!name?.trim()) return { converted: false }
  const x0 = Math.min(...units.map((u) => u.x))
  const y0 = Math.min(...units.map((u) => u.y))
  const x1 = Math.max(...units.map((u) => u.x + u.w))
  const y1 = Math.max(...units.map((u) => u.y + u.h))
  const bw = Math.max(1, Math.round(x1 - x0))
  const bh = Math.max(1, Math.round(y1 - y0))
  let created: { id: string; name: string; package: string; path: string; size: string } | null = null
  try {
    created = await api.createComponent({
      project,
      package: comp.package,
      name: name.trim(),
      path: '/',
      width: bw,
      height: bh,
    })
    const compName = created.name
    const copyIds = new Set<string>()
    if (units.length === 1) copyIds.add(units[0].main.id)
    else for (const u of units) for (const m of u.members) copyIds.add(m.id)
    const copyEls = (comp.elements ?? []).filter((e) => copyIds.has(e.id))
    const groupIds = new Set(copyEls.filter((e) => e.kind === 'group').map((e) => e.id))
    const addCmds: Command[] = copyEls.map((e) => {
      const attrs: Record<string, string> = { ...e.attrs }
      delete attrs.id
      delete attrs.name
      const [ex, ey] = size(e.attrs.xy)
      attrs.xy = `${Math.round(ex - x0)},${Math.round(ey - y0)}`
      if (attrs.group && !groupIds.has(attrs.group)) delete attrs.group
      return {
        type: 'struct',
        op: 'add',
        package: comp.package,
        component: compName,
        kind: e.kind,
        name: e.name || e.kind,
        attrs,
      } as Command
    })
    if (addCmds.length) {
      const fill = await api.commands({ project, commands: addCmds })
      if (!fill.written || fill.rolled_back) {
        throw new Error('把内容写入新组件失败（已创建空组件）')
      }
    }
    const removeEls = new Set<string>()
    if (units.length === 1) removeEls.add(units[0].main.id)
    else for (const u of units) for (const m of u.members) removeEls.add(m.id)
    const order = docRootOrder.value
    const indexes = [...removeEls].map((id) => order.indexOf(id)).filter((i) => i >= 0)
    const minIndex = indexes.length ? Math.min(...indexes) : order.length
    const removeCmds: Command[] = [...removeEls]
      .sort((a, b) => order.indexOf(b) - order.indexOf(a))
      .map((id) => docStructCmd('remove', id))
    const addCmd: Command = {
      type: 'struct',
      op: 'add',
      package: comp.package,
      component: comp.component,
      kind: 'component',
      name: compName.replace(/\.xml$/i, ''),
      attrs: {
        xy: `${Math.round(x0)},${Math.round(y0)}`,
        size: `${bw},${bh}`,
        src: created.id,
        fileName: compName,
      },
      index: Math.max(0, minIndex),
    } as Command
    const rep = await applyDocCommands([...removeCmds, addCmd], `已转换为组件 ${compName}`)
    if (!rep) {
      docError.value = `${docError.value || '替换原元件失败'}；新组件 ${compName} 已创建`
      return { converted: false, component: compName }
    }
    rememberDoc(rep)
    const newId = rep.changes.filter((c) => c.kind === 'add_element').map((c) => c.element).pop()
    if (newId) selectDocIds([newId])
    await refreshLibrary()
    void refreshDocAddResources()
    return { converted: true, component: compName }
  } catch (e) {
    docError.value = `${e instanceof Error ? e.message : String(e)}${created ? `（新组件 ${created.name} 已创建）` : ''}`
    return { converted: false, component: created?.name }
  }
}

/** 选中元件转成位图：抓当前文档画布 → 导入图片 → 原位置换成一个图片元件。 */
async function docConvertToBitmap() {
  if (!doc.value || docBusy.value) return { converted: false }
  const comp = doc.value
  const units = docLayoutUnits()
  if (!units.length) {
    docNotice.value = '先选中要转换的元件'
    return { converted: false }
  }
  const x0 = Math.min(...units.map((u) => u.x))
  const y0 = Math.min(...units.map((u) => u.y))
  const x1 = Math.max(...units.map((u) => u.x + u.w))
  const y1 = Math.max(...units.map((u) => u.y + u.h))
  const bw = Math.max(1, Math.round(x1 - x0))
  const bh = Math.max(1, Math.round(y1 - y0))
  const uri = docStage.value?.captureRect?.(x0, y0, bw, bh) as string | null | undefined
  if (!uri?.includes(',')) {
    docError.value = '抓取选中区域失败（画布未就绪）'
    return { converted: false }
  }
  const baseName =
    (docSelected.value?.name || 'Bitmap').replace(/[^A-Za-z0-9_]/g, '') || 'Bitmap'
  const rawName = window.prompt('新图片资源名（英文）', `${baseName}Bitmap`)
  if (!rawName?.trim()) return { converted: false }
  const name = rawName.trim().toLowerCase().endsWith('.png')
    ? rawName.trim()
    : `${rawName.trim()}.png`
  try {
    const img = await api.importAsset({
      project,
      package: comp.package,
      kind: 'image',
      data_base64: uri.slice(uri.indexOf(',') + 1),
      name,
      path: '/',
      exported: false,
    })
    const removeEls = new Set<string>()
    if (units.length === 1) removeEls.add(units[0].main.id)
    else for (const u of units) for (const m of u.members) removeEls.add(m.id)
    const order = docRootOrder.value
    const indexes = [...removeEls].map((id) => order.indexOf(id)).filter((i) => i >= 0)
    const minIndex = indexes.length ? Math.min(...indexes) : order.length
    const removeCmds: Command[] = [...removeEls]
      .sort((a, b) => order.indexOf(b) - order.indexOf(a))
      .map((id) => docStructCmd('remove', id))
    const addCmd: Command = {
      type: 'struct',
      op: 'add',
      package: comp.package,
      component: comp.component,
      kind: 'image',
      name: name.replace(/\.png$/i, ''),
      attrs: {
        xy: `${Math.round(x0)},${Math.round(y0)}`,
        size: `${bw},${bh}`,
        src: img.id,
        fileName: img.name,
      },
      index: Math.max(0, minIndex),
    } as Command
    const rep = await applyDocCommands([...removeCmds, addCmd], `已转换为位图 ${img.name}`)
    if (!rep) {
      docError.value = `${docError.value || '替换原元件失败'}；图片 ${img.name} 已导入`
      return { converted: false, image: img.name }
    }
    rememberDoc(rep)
    const newId = rep.changes.filter((c) => c.kind === 'add_element').map((c) => c.element).pop()
    if (newId) selectDocIds([newId])
    await refreshLibrary()
    void refreshDocAddResources()
    return { converted: true, image: img.name }
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
    return { converted: false }
  }
}

async function docApplyBatch(cmds: Command[], label: string) {
  return applyDocCommands(cmds, label)
}

async function reloadDocOnly() {
  const tab = currentDocTab()
  if (!tab) return
  try {
    const c = await api.component(project, tab.comp.package, tab.comp.component)
    const keep = [...tab.selected]
    tab.comp = c
    tab.selected = keep.filter((id) => c.elements.some((e) => e.id === id))
  } catch {
    // 保持画面
  }
}

async function addDocNode() {
  const s = docSelected.value
  if (!s || !doc.value) return
  const kind = docNewNodeKind.value
  let attrs: Record<string, string> = {}
  if (kind === 'relation') {
    attrs = { target: '', sidePair: 'center-center' }
  } else if (kind.startsWith('gear')) {
    const c = doc.value.controllers[0]
    attrs = {
      controller: c?.name ?? '',
      pages: c ? (docPageOptions(c)[0]?.id ?? '0') : '0',
    }
    if (kind === 'gearColor') attrs.values = '#ffffff'
    if (kind === 'gearText') attrs.values = ''
    if (kind === 'gearIcon') attrs.values = ''
  }
  try {
    await api.editNode({
      project,
      package: doc.value.package,
      component: doc.value.component,
      parent: s.id || s.name,
      kind,
      action: 'add',
      attrs,
    })
    await reloadDocOnly()
    docNotice.value = `已添加 ${kind}`
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  }
}

async function saveDocNode(i: number) {
  const s = docSelected.value
  const n = docNodeChildren.value[i]
  if (!s || !n || !doc.value) return
  try {
    await api.editNode({
      project,
      package: doc.value.package,
      component: doc.value.component,
      parent: s.id || s.name,
      kind: n.kind,
      index: n.index,
      action: 'set',
      attrs: docNodeDraft.value[i] ?? {},
    })
    await reloadDocOnly()
    docNotice.value = `已保存 ${n.kind}`
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  }
}

async function removeDocNode(i: number) {
  const s = docSelected.value
  const n = docNodeChildren.value[i]
  if (!s || !n || !doc.value) return
  try {
    await api.editNode({
      project,
      package: doc.value.package,
      component: doc.value.component,
      parent: s.id || s.name,
      kind: n.kind,
      index: n.index,
      action: 'remove',
    })
    await reloadDocOnly()
    docNotice.value = `已删除 ${n.kind}`
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  }
}

async function docArrange(where: 'top' | 'bottom') {
  if (!doc.value || docBusy.value) return
  const ids = docRootSelection.value.map((e) => e.id)
  if (!ids.length) {
    docNotice.value = '只支持根级元素（嵌套元素请双击进入子组件）'
    return
  }
  const selected = new Set(ids)
  const root = docRootOrder.value.slice()
  const picked = root.filter((id) => selected.has(id))
  const rest = root.filter((id) => !selected.has(id))
  const target = where === 'top' ? [...picked, ...rest] : [...rest, ...picked]
  const cur = root.slice()
  const cmds: Command[] = []
  for (let i = 0; i < target.length; i++) {
    const id = target[i]
    const from = cur.indexOf(id)
    if (from < 0 || from === i) continue
    cmds.push(docStructCmd('move', id, i))
    const [x] = cur.splice(from, 1)
    cur.splice(i, 0, x)
  }
  if (!cmds.length) {
    docNotice.value = where === 'top' ? '已经在最上层' : '已经在最下层'
    return
  }
  await docStructApply(cmds, where === 'top' ? `置顶 ${ids.length} 个元素` : `置底 ${ids.length} 个元素`)
}

async function docStructMove(dir: -1 | 1) {
  if (!doc.value || docBusy.value) return
  const ids = docRootSelection.value.map((e) => e.id)
  if (!ids.length) {
    docNotice.value = '只支持根级元素（嵌套元素请双击进入子组件）'
    return
  }
  const sel = new Set(ids)
  const order = docRootOrder.value.slice()
  const cmds: Command[] = []
  if (dir < 0) {
    for (let i = 1; i < order.length; i++) {
      if (!sel.has(order[i]) || sel.has(order[i - 1])) continue
      cmds.push(docStructCmd('move', order[i], i - 1))
      const [x] = order.splice(i, 1)
      order.splice(i - 1, 0, x)
    }
  } else {
    for (let i = order.length - 2; i >= 0; i--) {
      if (!sel.has(order[i]) || sel.has(order[i + 1])) continue
      cmds.push(docStructCmd('move', order[i], i + 1))
      const [x] = order.splice(i, 1)
      order.splice(i + 1, 0, x)
    }
  }
  if (!cmds.length) {
    docNotice.value = dir < 0 ? '已经到顶' : '已经到底'
    return
  }
  await docStructApply(cmds, `${dir < 0 ? '上移' : '下移'} ${ids.length} 个元素`)
}

function docPageOptions(c: { pages?: string }): { id: string; name: string }[] {
  const parts = (c.pages ?? '').split(',')
  const out: { id: string; name: string }[] = []
  for (let i = 0; i < parts.length; i += 2) {
    const id = (parts[i] ?? '').trim()
    if (!id) continue
    out.push({ id, name: (parts[i + 1] ?? '').trim() || id })
  }
  return out
}

function docCurrentPage(c: { name: string; pages?: string }): string {
  return docPages.value[c.name] ?? docPageOptions(c)[0]?.id ?? ''
}

function setDocPage(c: { name: string }, id: string) {
  const tab = currentDocTab()
  if (!tab) return
  tab.pages = { ...tab.pages, [c.name]: id }
}

const controllerPanelView = computed<Comp | null>(() =>
  controllerPanel.value ? { ...controllerPanel.value, size: '672,32' } : null,
)
const controllerPanelMeta = computed(() => {
  const items: Record<string, string>[] = []
  const map: { name: string; page?: string }[] = []
  for (const c of doc.value?.controllers ?? []) {
    items.push({ title: c.name })
    map.push({ name: c.name })
    for (const p of docPageOptions(c)) {
      items.push({ title: p.name, url: 'ui://2pshu6oiau3n3g' })
      map.push({ name: c.name, page: p.id })
    }
  }
  return { items, map }
})
const controllerPanelSelectedIndex = computed(() => {
  const sel = docPages.value
  const map = controllerPanelMeta.value.map
  for (let i = 0; i < map.length; i++) {
    const m = map[i]
    if (m.page !== undefined && (sel[m.name] ?? docPageOptions(doc.value?.controllers.find((c) => c.name === m.name) ?? { name: m.name })[0]?.id) === m.page) {
      return i
    }
  }
  return -1
})

function onControllerPanelHit(p: { raw: any; owner: any }) {
  const idx = Number(p.raw?.listIndex)
  if (!Number.isFinite(idx)) return
  const m = controllerPanelMeta.value.map[idx]
  if (m?.page !== undefined) setDocPage({ name: m.name }, m.page)
}

async function enterDocChild(el: Elem) {
  if (!doc.value || el.kind !== 'component' || el.depth !== 1) return
  const attrs = el.attrs ?? {}
  const info = await api.info(project)
  let pkgName = doc.value.package
  const pkgRef = (attrs.pkg ?? '').trim()
  if (pkgRef) {
    const found = Object.entries(info.packages).find(([name, p]) => name === pkgRef || p.id === pkgRef)
    if (!found) {
      docNotice.value = `跨包引用 ${pkgRef} 不存在`
      return
    }
    pkgName = found[0]
  }
  const { resources } = await api.resources(project, pkgName)
  const base = (s: string) => s.replace(/\\/g, '/').split('/').pop()?.toLowerCase() ?? ''
  const list = resources.filter((r) => r.kind === 'component')
  const hit =
    (attrs.src ? list.find((r) => r.id === attrs.src) : undefined) ??
    list.find((r) => r.name.toLowerCase() === base(attrs.fileName ?? '')) ??
    list.find((r) => r.name.toLowerCase() === base(el.name))
  if (!hit) {
    docNotice.value = `「${el.name}」不是可进入的组件实例`
    return
  }
  if (pkgName === doc.value.package && hit.name === doc.value.component) {
    docNotice.value = '不能进入自身'
    return
  }
  await openDoc({ package: pkgName, name: hit.name, file: hit.file ?? '' })
}

function onDocEnter(p: { id: string; name: string }) {
  const el = doc.value?.elements.find(
    (e) => e.depth === 1 && (p.id ? e.id === p.id : e.name === p.name),
  )
  if (!el) return
  if (el.id) selectDocIds([el.id])
  void enterDocChild(el)
}

async function dropResource(row: LibraryRow, e: PointerEvent) {
  const res = row.resource
  const cur = doc.value
  if (!res || !cur) return
  if (res.kind !== 'image' && res.kind !== 'component') {
    status.value = `Drop ${res.kind} is not supported yet`
    return
  }
  const p = docStage.value?.toSceneAt?.(e.clientX, e.clientY)
  if (!p) return
  const fileName = `${res.path.replace(/^\/+/, '')}${res.name}`
  const attrs: Record<string, string> = {
    src: res.id,
    fileName,
    xy: `${Math.round(p.x)},${Math.round(p.y)}`,
  }
  if (res.kind === 'image') attrs.size = `${res.width ?? 64},${res.height ?? 64}`
  if (res.package !== cur.package) {
    const pid = await packageIdOf(res.package)
    if (pid) attrs.pkg = pid
  }
  const name = res.name.replace(/\.[^.]+$/, '')
  const cmd = await dispatch('commands', {
    commands: [
      {
        type: 'struct',
        op: 'add',
        package: cur.package,
        component: cur.component,
        kind: res.kind,
        name,
        attrs,
      },
    ],
  })
  const result = cmd.result as any
  if (result?.error) {
    status.value = String(result.error)
    return
  }
  status.value = `Dropped ${res.name} into ${cur.component}`
  await reloadActiveDoc()
}

function onLibraryDragMove(e: PointerEvent) {
  if (!dropStart) return
  const dx = e.clientX - dropStart.x
  const dy = e.clientY - dropStart.y
  if (!dragDrop.value && Math.hypot(dx, dy) > 4) {
    dragDrop.value = { row: dropStart.row, x: e.clientX, y: e.clientY, active: true }
  } else if (dragDrop.value) {
    dragDrop.value = { ...dragDrop.value, x: e.clientX, y: e.clientY }
  }
}

function endLibraryDrag() {
  dropStart = null
  dragDrop.value = null
  window.removeEventListener('pointermove', onLibraryDragMove)
  window.removeEventListener('pointerup', onLibraryDragUp)
}

function onLibraryDragUp(e: PointerEvent) {
  const drop = dragDrop.value
  const wasActive = !!drop?.active
  const row = drop?.row
  const docEl = shellEl.value?.querySelector('.shell-doc') as HTMLElement | null
  const rect = docEl?.getBoundingClientRect()
  const fontEl = shellEl.value?.querySelector('.shell-fonteditor-rows') as HTMLElement | null
  const fontRect = fontEl?.getBoundingClientRect()
  endLibraryDrag()
  if (!wasActive || !row) return
  // 字体编辑：官方是从资源库把图片拖进字体编辑窗口；拖到行区就加一个字符。
  if (fontRect) {
    const inside =
      e.clientX >= fontRect.left &&
      e.clientX <= fontRect.right &&
      e.clientY >= fontRect.top &&
      e.clientY <= fontRect.bottom
    if (inside) {
      if (row.resource?.kind === 'image') {
        fontEditorAddGlyph(row.resource.id)
        status.value = `已添加字符图片 ${row.resource.name}，请填字符`
      } else {
        status.value = '字体只接受图片资源'
      }
      return
    }
  }
  if (!rect) return
  if (e.clientX < rect.left || e.clientX > rect.right || e.clientY < rect.top || e.clientY > rect.bottom) return
  void dropResource(row, e)
}

function onLibraryPointerDown(e: PointerEvent) {
  if (e.button !== 0) return
  const hit = libraryStage.value?.hitAt?.(e.clientX, e.clientY)
  const idx = Number(hit?.listIndex)
  const row = Number.isFinite(idx) ? libraryRows.value[idx] : null
  if (!row?.resource) return
  dropStart = { row, x: e.clientX, y: e.clientY }
  window.addEventListener('pointermove', onLibraryDragMove)
  window.addEventListener('pointerup', onLibraryDragUp)
}

function movieclipDelay(i: number): number {
  const p = movieclipPreview.value
  const base = p?.frames[i]?.delay || 80
  return Math.max(20, base / (p?.speed || 1))
}

function scheduleMovieclip() {
  const p = movieclipPreview.value
  if (!p?.playing) return
  if (movieclipTimer) window.clearTimeout(movieclipTimer)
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
  }, movieclipDelay(p.index))
}

async function previewMovieclip(res: { package: string; name: string; id: string }) {
  try {
    const meta = await api.movieclipMeta(project, res.package, res.id)
    if (!meta.frames.length) {
      docNotice.value = `${res.name} 没有可预览的帧`
      return
    }
    movieclipPreview.value = {
      name: res.name,
      package: res.package,
      id: res.id,
      frames: meta.frames,
      index: 0,
      playing: false,
      loop: true,
      speed: 1,
    }
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  }
}

function closeMovieclip() {
  if (movieclipTimer) window.clearTimeout(movieclipTimer)
  movieclipTimer = 0
  movieclipPreview.value = null
}

function toggleMovieclip() {
  const p = movieclipPreview.value
  if (!p) return
  movieclipPreview.value = { ...p, playing: !p.playing }
  scheduleMovieclip()
}

function stepMovieclip(delta: number) {
  const p = movieclipPreview.value
  if (!p) return
  const n = p.frames.length
  movieclipPreview.value = { ...p, playing: false, index: (p.index + delta + n) % n }
  scheduleMovieclip()
}

function seekMovieclip(e: Event) {
  const p = movieclipPreview.value
  if (!p) return
  const i = Math.max(0, Math.min(p.frames.length - 1, Number((e.target as HTMLInputElement).value) || 0))
  movieclipPreview.value = { ...p, index: i, playing: false }
  scheduleMovieclip()
}

function setMovieclipSpeed(e: Event) {
  const p = movieclipPreview.value
  if (!p) return
  const v = Number((e.target as HTMLSelectElement).value) || 1
  movieclipPreview.value = { ...p, speed: v }
  scheduleMovieclip()
}

function toggleMovieclipLoop() {
  const p = movieclipPreview.value
  if (!p) return
  movieclipPreview.value = { ...p, loop: !p.loop }
  scheduleMovieclip()
}

// ---------------------------------------------------------------------------
// MovieClip 帧编辑（.jta 增删/重排/替换帧；与预览播放器分开）
// ---------------------------------------------------------------------------

const movieclipEditBusy = ref(false)

function cloneMovieclipDoc(doc: MovieclipEditDoc): MovieclipEditDoc {
  return {
    ...doc,
    frames: doc.frames.map((f) => ({ ...f })),
    textures: doc.textures.map((t) => ({ ...t })),
  }
}

function movieclipEditDocFromState(state: {
  fps: number
  fpsRaw: number
  speed: number
  repeatDelay: number
  swing: boolean
  width: number
  height: number
  frames: MovieclipEditFrame[]
  textures: { mime: string; data: string }[]
}): MovieclipEditDoc {
  return {
    fps: state.fps,
    fpsRaw: state.fpsRaw,
    speed: state.speed,
    repeatDelay: state.repeatDelay,
    swing: state.swing,
    width: state.width,
    height: state.height,
    frames: state.frames.map((f) => ({ ...f })),
    textures: state.textures.map((t) => ({ ...t })),
  }
}

function movieclipTextureUrl(index: number): string {
  const ed = movieclipEditor.value
  const texture = index >= 0 ? ed?.doc.textures[index] : null
  if (!texture) return ''
  return `data:${texture.mime || 'image/png'};base64,${texture.data}`
}

function movieclipBoundWidth(): number {
  const ed = movieclipEditor.value
  if (!ed) return 1
  const maxFrame = Math.max(1, ...ed.doc.frames.map((f) => f.x + f.width))
  return Math.max(1, ed.doc.width || maxFrame)
}

function movieclipBoundHeight(): number {
  const ed = movieclipEditor.value
  if (!ed) return 1
  const maxFrame = Math.max(1, ...ed.doc.frames.map((f) => f.y + f.height))
  return Math.max(1, ed.doc.height || maxFrame)
}

function movieclipStageStyle() {
  const w = movieclipBoundWidth()
  const h = movieclipBoundHeight()
  const scale = Math.min(16, 560 / w, 430 / h)
  return {
    width: `${Math.max(1, Math.round(w * scale))}px`,
    height: `${Math.max(1, Math.round(h * scale))}px`,
  }
}

function movieclipFrameStyle(frame: MovieclipEditFrame) {
  const w = movieclipBoundWidth()
  const h = movieclipBoundHeight()
  return {
    left: `${(frame.x / w) * 100}%`,
    top: `${(frame.y / h) * 100}%`,
    width: `${(frame.width / w) * 100}%`,
    height: `${(frame.height / h) * 100}%`,
  }
}

function movieclipEditorFrameDelay(index = movieclipEditor.value?.index ?? 0): number {
  const ed = movieclipEditor.value
  const frame = ed?.doc.frames[index]
  if (!ed || !frame) return 80
  const ms = 1000 / Math.max(1, ed.doc.fps)
  return Math.max(20, ms * Math.max(1, ed.doc.speed) * Math.max(1, frame.delay || 1))
}

function scheduleMovieclipEdit() {
  const ed = movieclipEditor.value
  if (!ed?.playing || !ed.doc.frames.length) return
  if (movieclipEditTimer) window.clearTimeout(movieclipEditTimer)
  movieclipEditTimer = window.setTimeout(() => {
    const cur = movieclipEditor.value
    if (!cur?.playing || !cur.doc.frames.length) return
    cur.index = (cur.index + 1) % cur.doc.frames.length
    scheduleMovieclipEdit()
  }, movieclipEditorFrameDelay())
}

function toggleMovieclipEditPlay() {
  const ed = movieclipEditor.value
  if (!ed) return
  ed.playing = !ed.playing
  ed.notice = ''
  scheduleMovieclipEdit()
}

function stopMovieclipEditPlay() {
  const ed = movieclipEditor.value
  if (ed) ed.playing = false
  if (movieclipEditTimer) window.clearTimeout(movieclipEditTimer)
  movieclipEditTimer = 0
}

function selectMovieclipFrame(index: number): boolean {
  const ed = movieclipEditor.value
  if (!ed || !ed.doc.frames.length) return false
  ed.playing = false
  if (movieclipEditTimer) window.clearTimeout(movieclipEditTimer)
  movieclipEditTimer = 0
  ed.index = Math.max(0, Math.min(ed.doc.frames.length - 1, index))
  return true
}

function stepMovieclipEdit(delta: number) {
  const ed = movieclipEditor.value
  if (!ed) return
  const n = ed.doc.frames.length
  if (!n) return
  selectMovieclipFrame((ed.index + delta + n) % n)
}

function pushMovieclipEditUndo() {
  const ed = movieclipEditor.value
  if (!ed) return
  ed.undo.push(cloneMovieclipDoc(ed.doc))
  if (ed.undo.length > 100) ed.undo.shift()
  ed.redo = []
  ed.dirty = true
  ed.notice = ''
}

function movieclipUndo(): boolean {
  const ed = movieclipEditor.value
  const prev = ed?.undo.pop()
  if (!ed || !prev) {
    if (ed) ed.notice = '没有可撤销的帧修改'
    return false
  }
  ed.redo.push(cloneMovieclipDoc(ed.doc))
  ed.doc = prev
  ed.index = Math.max(0, Math.min(prev.frames.length - 1, ed.index))
  ed.dirty = JSON.stringify(ed.doc) !== JSON.stringify(ed.saved)
  ed.notice = '已撤销帧修改'
  return true
}

function movieclipRedo(): boolean {
  const ed = movieclipEditor.value
  const next = ed?.redo.pop()
  if (!ed || !next) {
    if (ed) ed.notice = '没有可重做的帧修改'
    return false
  }
  ed.undo.push(cloneMovieclipDoc(ed.doc))
  ed.doc = next
  ed.index = Math.max(0, Math.min(next.frames.length - 1, ed.index))
  ed.dirty = JSON.stringify(ed.doc) !== JSON.stringify(ed.saved)
  ed.notice = '已重做帧修改'
  return true
}

function appendMovieclipTexture(data: string, mime: string): number {
  const ed = movieclipEditor.value
  if (!ed) return -1
  ed.doc.textures.push({ data, mime })
  return ed.doc.textures.length - 1
}

function expandMovieclipBounds(width: number, height: number) {
  const ed = movieclipEditor.value
  if (!ed) return
  ed.doc.width = Math.max(0, Math.min(65535, Math.max(ed.doc.width, Math.ceil(width))))
  ed.doc.height = Math.max(0, Math.min(65535, Math.max(ed.doc.height, Math.ceil(height))))
}

function movieclipAddFrame(): boolean {
  const ed = movieclipEditor.value
  if (!ed) return false
  const current = ed.doc.frames[ed.index]
  if (!current) {
    ed.error = '没有可复制的当前帧；请先从图片添加帧'
    return false
  }
  pushMovieclipEditUndo()
  const frame = { ...current }
  ed.doc.frames.splice(ed.index + 1, 0, frame)
  ed.index += 1
  ed.error = ''
  ed.notice = `已复制为第 ${ed.index + 1} 帧`
  return true
}

function movieclipDeleteFrame(): boolean {
  const ed = movieclipEditor.value
  if (!ed) return false
  if (ed.doc.frames.length <= 1) {
    ed.notice = '至少保留一帧'
    return false
  }
  pushMovieclipEditUndo()
  ed.doc.frames.splice(ed.index, 1)
  ed.index = Math.max(0, Math.min(ed.doc.frames.length - 1, ed.index))
  ed.error = ''
  ed.notice = `已删除帧，当前第 ${ed.index + 1} / ${ed.doc.frames.length} 帧`
  return true
}

function movieclipMoveFrame(delta: number): boolean {
  const ed = movieclipEditor.value
  if (!ed) return false
  const from = ed.index
  const to = from + delta
  if (to < 0 || to >= ed.doc.frames.length || from === to) return false
  pushMovieclipEditUndo()
  const [frame] = ed.doc.frames.splice(from, 1)
  ed.doc.frames.splice(to, 0, frame)
  ed.index = to
  ed.error = ''
  ed.notice = `已移动到第 ${to + 1} 帧`
  return true
}

function movieclipMoveFrameTo(from: number, to: number): boolean {
  const ed = movieclipEditor.value
  if (!ed || from === to) return false
  if (from < 0 || from >= ed.doc.frames.length || to < 0 || to >= ed.doc.frames.length) return false
  pushMovieclipEditUndo()
  const [frame] = ed.doc.frames.splice(from, 1)
  ed.doc.frames.splice(to, 0, frame)
  ed.index = to
  ed.error = ''
  ed.notice = `已移动到第 ${to + 1} 帧`
  return true
}

function applyMovieclipTextureToFrame(
  data: string,
  mime: string,
  width: number,
  height: number,
  replace: boolean,
): boolean {
  const ed = movieclipEditor.value
  if (!ed) return false
  const w = Math.max(1, Math.round(width))
  const h = Math.max(1, Math.round(height))
  if (w > 32767 || h > 32767) {
    ed.error = '图片尺寸超过 .jta 的 i16 范围'
    return false
  }
  const current = ed.doc.frames[ed.index]
  if (replace && !current) {
    ed.error = '当前没有可替换的帧'
    return false
  }
  pushMovieclipEditUndo()
  const texture = appendMovieclipTexture(data, mime)
  if (replace) {
    const frame = current
    frame.texture = texture
    frame.width = w
    frame.height = h
    frame.x = 0
    frame.y = 0
    ed.notice = `已替换第 ${ed.index + 1} 帧图片`
  } else {
    const base = ed.doc.frames[ed.index]
    const frame: MovieclipEditFrame = {
      delay: base?.delay ?? 1,
      x: 0,
      y: 0,
      width: w,
      height: h,
      texture,
    }
    ed.doc.frames.splice(ed.index + 1, 0, frame)
    ed.index += 1
    ed.notice = `已从图片添加第 ${ed.index + 1} 帧`
  }
  expandMovieclipBounds(w, h)
  ed.error = ''
  return true
}

function movieclipAddFrameFromBase64(
  data: string,
  width: number,
  height: number,
  mime = 'image/png',
): boolean {
  return applyMovieclipTextureToFrame(data, mime, width, height, false)
}

function movieclipReplaceFrameFromBase64(
  data: string,
  width: number,
  height: number,
  mime = 'image/png',
): boolean {
  return applyMovieclipTextureToFrame(data, mime, width, height, true)
}

async function decodeMovieclipImage(file: File): Promise<{
  data: string
  mime: string
  width: number
  height: number
}> {
  if (!/^image\/(png|jpeg)$/i.test(file.type)) {
    throw new Error(`${file.name} 不是 PNG/JPEG（.jta 纹理只支持这两种）`)
  }
  const bytes = new Uint8Array(await file.arrayBuffer())
  const mime = file.type.toLowerCase()
  const bitmap = await createImageBitmap(new Blob([bytes], { type: mime }))
  const result = {
    data: bytesToBase64(bytes),
    mime,
    width: bitmap.width,
    height: bitmap.height,
  }
  bitmap.close?.()
  return result
}

function pickMovieclipEditFiles(mode: 'add' | 'replace') {
  if (!movieclipEditor.value) return
  movieclipEditFileMode.value = mode
  const input = movieclipEditFileInput.value
  if (!input) return
  input.multiple = mode === 'add'
  input.value = ''
  input.click()
}

async function onMovieclipEditFilesPicked(e: Event) {
  const input = e.target as HTMLInputElement
  const files = [...(input.files ?? [])]
  input.value = ''
  const ed = movieclipEditor.value
  if (!ed || !files.length) return
  try {
    movieclipEditBusy.value = true
    if (movieclipEditFileMode.value === 'replace') {
      const image = await decodeMovieclipImage(files[0])
      movieclipReplaceFrameFromBase64(image.data, image.width, image.height, image.mime)
      return
    }
    const images = []
    for (const file of files) images.push(await decodeMovieclipImage(file))
    if (!images.length) return
    pushMovieclipEditUndo()
    for (const image of images) {
      const texture = appendMovieclipTexture(image.data, image.mime)
      const base = ed.doc.frames[ed.index]
      ed.doc.frames.splice(ed.index + 1, 0, {
        delay: base?.delay ?? 1,
        x: 0,
        y: 0,
        width: image.width,
        height: image.height,
        texture,
      })
      ed.index += 1
      expandMovieclipBounds(image.width, image.height)
    }
    ed.error = ''
    ed.notice = `已添加 ${images.length} 帧`
  } catch (err) {
    ed.error = err instanceof Error ? err.message : String(err)
  } finally {
    movieclipEditBusy.value = false
  }
}

function movieclipSetFrameField(
  field: 'delay' | 'x' | 'y' | 'width' | 'height',
  value: number | string,
) {
  const ed = movieclipEditor.value
  const frame = ed?.doc.frames[ed.index]
  if (!ed || !frame) return false
  const n = Math.round(Number(value))
  if (!Number.isFinite(n)) return false
  let v = n
  if (field === 'delay') v = Math.max(0, Math.min(32767, v))
  else if (field === 'width' || field === 'height') v = Math.max(0, Math.min(32767, v))
  else v = Math.max(-32768, Math.min(32767, v))
  if (frame[field] === v) return true
  pushMovieclipEditUndo()
  frame[field] = v
  if (field === 'width' || field === 'height') {
    expandMovieclipBounds(frame.x + frame.width, frame.y + frame.height)
  }
  ed.error = ''
  return true
}

function movieclipSetMeta(
  field: 'fps' | 'speed' | 'repeatDelay' | 'width' | 'height' | 'swing',
  value: number | boolean | string,
) {
  const ed = movieclipEditor.value
  if (!ed) return false
  let next: number | boolean
  if (field === 'swing') {
    next = Boolean(value)
  } else {
    const n = Math.round(Number(value))
    if (!Number.isFinite(n)) return false
    if (field === 'fps') next = Math.max(1, Math.min(127, n))
    else if (field === 'speed') next = Math.max(1, Math.min(255, n))
    else if (field === 'repeatDelay') next = Math.max(0, Math.min(255, n))
    else next = Math.max(0, Math.min(65535, n))
  }
  if (ed.doc[field] === next) return true
  pushMovieclipEditUndo()
  ;(ed.doc as any)[field] = next
  if (field === 'fps') ed.doc.fpsRaw = next as number
  ed.error = ''
  return true
}

async function openMovieclipEditor(pkg: string, name: string): Promise<boolean> {
  try {
    const state = await api.movieclipState(project, pkg, name)
    const doc = movieclipEditDocFromState(state)
    if (movieclipEditTimer) window.clearTimeout(movieclipEditTimer)
    movieclipEditTimer = 0
    movieclipEditor.value = {
      package: state.package,
      id: state.id,
      name: state.name,
      file: state.file,
      version: state.version,
      hash: state.hash,
      doc,
      saved: cloneMovieclipDoc(doc),
      index: 0,
      undo: [],
      redo: [],
      saveUndo: [],
      dirty: false,
      playing: false,
      error: '',
      notice: '',
    }
    status.value = `帧编辑 ${state.name} · ${doc.frames.length} 帧`
    return true
  } catch (e) {
    status.value = e instanceof Error ? e.message : String(e)
    return false
  }
}

function editMovieclipPreview() {
  const p = movieclipPreview.value
  if (!p) return
  const pkg = p.package
  const name = p.name
  closeMovieclip()
  void openMovieclipEditor(pkg, name)
}

function closeMovieclipEditor(force = false): boolean {
  const ed = movieclipEditor.value
  if (!ed) return false
  if (ed.dirty && !force) {
    if (!window.confirm('帧修改尚未保存，确定关闭？')) return false
  }
  stopMovieclipEditPlay()
  movieclipEditor.value = null
  status.value = '已关闭 MovieClip 帧编辑'
  return true
}

async function persistMovieclipDoc(doc: MovieclipEditDoc, expect: string) {
  const ed = movieclipEditor.value
  if (!ed) throw new Error('没有打开的 MovieClip')
  return api.saveMovieclip({
    project,
    package: ed.package,
    id: ed.id,
    expect,
    doc: {
      fps: doc.fps,
      fps_raw: doc.fpsRaw,
      speed: doc.speed,
      repeat_delay: doc.repeatDelay,
      swing: doc.swing,
      width: doc.width,
      height: doc.height,
      frames: doc.frames,
      textures: doc.textures.map((t) => t.data),
    },
  })
}

async function movieclipSave(): Promise<boolean> {
  const ed = movieclipEditor.value
  if (!ed || movieclipEditBusy.value) return false
  if (!ed.doc.frames.length) {
    ed.error = '至少需要一帧才能保存'
    return false
  }
  movieclipEditBusy.value = true
  ed.error = ''
  ed.notice = ''
  try {
    const previousSaved = cloneMovieclipDoc(ed.saved)
    const changed = JSON.stringify(ed.doc) !== JSON.stringify(ed.saved)
    const report = await persistMovieclipDoc(ed.doc, ed.hash)
    if (!changed) {
      ed.notice = '没有需要保存的修改'
      ed.dirty = false
      return true
    }
    ed.saveUndo.push({ doc: previousSaved, hash: ed.hash })
    if (ed.saveUndo.length > 20) ed.saveUndo.shift()
    ed.saved = cloneMovieclipDoc(ed.doc)
    ed.hash = report.hash
    ed.dirty = false
    ed.notice = `已保存 ${report.bytes} B · ${report.frameCount} 帧 / ${report.textureCount} 纹理`
    status.value = `已保存 ${ed.name}`
    return true
  } catch (e) {
    ed.error = e instanceof Error ? e.message : String(e)
    return false
  } finally {
    movieclipEditBusy.value = false
  }
}

async function movieclipUndoSave(): Promise<boolean> {
  const ed = movieclipEditor.value
  if (!ed || movieclipEditBusy.value) return false
  const prev = ed.saveUndo.pop()
  if (!prev) {
    ed.notice = '没有可撤销的保存'
    return false
  }
  if (ed.dirty && !window.confirm('有未保存的帧修改；撤销保存会丢弃它们，继续？')) {
    ed.saveUndo.push(prev)
    return false
  }
  const current = cloneMovieclipDoc(ed.doc)
  const currentHash = ed.hash
  movieclipEditBusy.value = true
  ed.error = ''
  try {
    const report = await persistMovieclipDoc(prev.doc, ed.hash)
    ed.doc = cloneMovieclipDoc(prev.doc)
    ed.saved = cloneMovieclipDoc(prev.doc)
    ed.hash = report.hash
    ed.index = Math.max(0, Math.min(ed.doc.frames.length - 1, ed.index))
    ed.undo = []
    ed.redo = []
    ed.dirty = false
    ed.notice = `已撤销上次保存（${report.bytes} B）`
    status.value = `已撤销 ${ed.name} 的上次保存`
    return true
  } catch (e) {
    ed.saveUndo.push(prev)
    ed.doc = current
    ed.hash = currentHash
    ed.error = e instanceof Error ? e.message : String(e)
    return false
  } finally {
    movieclipEditBusy.value = false
  }
}

function movieclipRestoreSaved(): boolean {
  const ed = movieclipEditor.value
  if (!ed) return false
  if (JSON.stringify(ed.doc) === JSON.stringify(ed.saved)) {
    ed.notice = '当前已是上次保存的版本'
    return false
  }
  pushMovieclipEditUndo()
  ed.doc = cloneMovieclipDoc(ed.saved)
  ed.index = Math.max(0, Math.min(ed.doc.frames.length - 1, ed.index))
  ed.dirty = false
  ed.error = ''
  ed.notice = '已还原到上次保存（尚未写盘）'
  return true
}

function onMovieclipFrameInput(field: 'delay' | 'x' | 'y' | 'width' | 'height', e: Event) {
  movieclipSetFrameField(field, (e.target as HTMLInputElement).value)
}

function onMovieclipMetaInput(
  field: 'fps' | 'speed' | 'repeatDelay' | 'width' | 'height' | 'swing',
  e: Event,
) {
  const target = e.target as HTMLInputElement
  movieclipSetMeta(field, field === 'swing' ? target.checked : target.value)
}

let movieclipDragFrom = -1

function onMovieclipFrameDragStart(index: number, e: DragEvent) {
  movieclipDragFrom = index
  e.dataTransfer?.setData('text/plain', String(index))
  if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move'
}

function onMovieclipFrameDragOver(e: DragEvent) {
  e.preventDefault()
  if (e.dataTransfer) e.dataTransfer.dropEffect = 'move'
}

function onMovieclipFrameDrop(index: number, e: DragEvent) {
  e.preventDefault()
  const from = movieclipDragFrom
  movieclipDragFrom = -1
  if (from >= 0) movieclipMoveFrameTo(from, index)
}

function movieclipEditorSummary() {
  const ed = movieclipEditor.value
  if (!ed) return null
  return {
    name: ed.name,
    package: ed.package,
    id: ed.id,
    file: ed.file,
    version: ed.version,
    hash: ed.hash,
    fps: ed.doc.fps,
    fpsRaw: ed.doc.fpsRaw,
    speed: ed.doc.speed,
    repeatDelay: ed.doc.repeatDelay,
    swing: ed.doc.swing,
    width: ed.doc.width,
    height: ed.doc.height,
    frames: ed.doc.frames.map((f) => ({ ...f })),
    textures: ed.doc.textures.map((t) => t.mime),
    index: ed.index,
    dirty: ed.dirty,
    playing: ed.playing,
    error: ed.error,
    notice: ed.notice,
    undoCount: ed.undo.length,
    redoCount: ed.redo.length,
    saveUndoCount: ed.saveUndo.length,
  }
}

function onSelect(p: { id: string; additive: boolean }) {
  const el = comp.value?.elements.find((e) => e.id === p.id)
  const hit = { id: p.id, name: el?.name ?? '', kind: el?.kind ?? '', at: new Date().toISOString() }
  hits.push(hit)
  if (hits.length > 100) hits.shift()
}

const TOOLBAR_COMMANDS: Record<string, string> = {
  tbCreatePkg: 'newPackage',
  tbCreateCom: 'newComponent',
  tbCreateButton: 'newButton',
  tbCreateLabel: 'newLabel',
  tbCreateComboBox: 'newComboBox',
  tbCreateProgressBar: 'newProgressBar',
  tbCreateSlider: 'newSlider',
  tbCreateFont: 'newFont',
  tbCreateMc: 'newMovieClip',
  tbImport: 'import',
  tbSave: 'save',
  tbSaveAll: 'saveAll',
  tbPublish: 'publish',
  tbPublishSettings: 'publishSettings',
  tbPublishDesc: 'publishDesc',
  tbTest: 'test',
  tbStopTest: 'stopTest',
  tbCanvas: 'canvas',
  tbReload: 'reload',
  tbBranch: 'branch',
  tbLang: 'lang',
}

/** Stage 的 UI 事件：最深 depth=1 组件名（tbSave 等）→ 命令总线。 */
function onHit(p: { raw: any; owner: any }) {
  lastHit.value = p
  hideTooltip()
  if (isComboOwner(p.owner)) {
    void maybeOpenCombo(p.owner, comp.value, mainStage.value)
    return
  }
  closeCombo()
  const raw = p.raw
  if (popup.value && raw?.component !== 'Basic/MenuBarItem.xml') closePopup()
  else if (recentPopup.value && raw?.component !== 'Basic/MenuBarItem.xml') closeRecentPopup()
  if (raw?.component === 'Basic/MenuBarItem.xml' && raw.name === 'title') {
    const label = String(raw.text ?? '').trim()
    if (label) {
      const spot: MenuSpot = {
        x: Number(raw.x ?? 0),
        y: Number(raw.y ?? 0),
        w: Number(raw.w ?? 0),
        h: Number(raw.h ?? 0),
        label,
        command: `menu.${label.toLowerCase()}`,
      }
      lastMenu.value = spot
      void dispatch(spot.command)
      void openMenu(spot)
      return
    }
  }
  const name = p.owner?.name ?? p.raw?.name ?? ''
  const cmd = TOOLBAR_COMMANDS[name]
  if (cmd) void dispatch(`toolbar.${cmd}`)
}

// ---------------------------------------------------------------------------
// P4.29 ComboBox 运行时下拉
// ---------------------------------------------------------------------------
function isComboOwner(owner: any): boolean {
  return /ComboBox\.xml$/i.test(String(owner?.source ?? '')) || owner?.kind === 'ComboBox'
}

/** 从组件展平元素里取某个 ComboBox 实例的 item 标题（depth 3 的 <item>）。 */
function comboItemsFor(comp: Comp | null, key: string): string[] {
  if (!comp || !key) return []
  const els = comp.elements
  let host = -1
  for (let i = 0; i < els.length; i++) {
    const e = els[i]
    if (e.depth === 1 && (e.id === key || e.name === key)) {
      host = i
      break
    }
  }
  if (host < 0) return []
  let combo = -1
  for (let i = host + 1; i < els.length; i++) {
    const e = els[i]
    if (e.depth <= 1) break
    if (e.depth === 2 && e.kind === 'ComboBox') {
      combo = i
      break
    }
  }
  if (combo < 0) return []
  const out: string[] = []
  for (let i = combo + 1; i < els.length; i++) {
    const e = els[i]
    if (e.depth <= 2) break
    if (e.depth === 3 && e.kind === 'item') out.push(String(e.attrs.title ?? ''))
  }
  return out
}

function comboPopupPosition(stage: any, owner: any) {
  const cv = stage?.$el?.querySelector?.('canvas') as HTMLCanvasElement | null
  const sr = shellEl.value?.getBoundingClientRect()
  if (!cv || !sr) return { x: 4, y: 4 }
  const r = cv.getBoundingClientRect()
  const sx = cv.width ? r.width / cv.width : 1
  const sy = cv.height ? r.height / cv.height : 1
  const x = r.left - sr.left + Number(owner?.x ?? 0) * sx
  const y = r.top - sr.top + (Number(owner?.y ?? 0) + Number(owner?.h ?? 0)) * sy
  return {
    x: Math.max(4, Math.min((shellEl.value?.clientWidth ?? 1200) - 170, x)),
    y: Math.max(4, Math.min((shellEl.value?.clientHeight ?? 800) - 70, y)),
  }
}

async function maybeOpenCombo(owner: any, comp: Comp | null, stage: any): Promise<boolean> {
  if (!owner || !isComboOwner(owner)) return false
  const key = String(owner.id || owner.name || '')
  const items = Array.isArray(owner.comboItems) && owner.comboItems.length
    ? (owner.comboItems as string[])
    : comboItemsFor(comp, key)
  if (!items.length) return false
  if (comboPopup.value?.ownerId === key) {
    closeCombo()
    return true
  }
  closeCombo()
  const selectedIdx = Math.max(0, items.indexOf(String(owner.comboSelected ?? '')))
  comboPopup.value = {
    ownerId: key,
    ownerName: String(owner.name || key),
    index: selectedIdx,
    items,
    comp: (comp ?? { package: '', component: '', file: '', size: '', controllers: [], elements: [] }) as Comp,
    stage,
  }
  comboPopupPos.value = comboPopupPosition(stage, owner)
  comboPopupComp.value = null
  stage?.setComponentPage?.(owner.name, 'button', '1')
  try {
    comboPopupComp.value = await api.component(project, 'Basic', 'ComboBoxPopup.xml')
  } catch {
    comboPopupComp.value = null
    comboPopup.value = null
    return true
  }
  await nextTick()
  setTimeout(() => {
    comboPopupStage.value?.setListItems?.(
      'list',
      items.map((title) => ({ title })),
    )
  }, 220)
  return true
}

function closeCombo() {
  const st = comboPopup.value
  if (st) st.stage?.setComponentPage?.(st.ownerName, 'button', '0')
  comboPopup.value = null
  comboPopupComp.value = null
}

function onComboPopupHit(p: { raw: any; owner: any }) {
  const st = comboPopup.value
  if (!st) return
  const raw = p.raw
  if (!String(raw?.component ?? '').includes('ComboBoxItem')) return
  const offRaw = comboPopupStage.value?.listScroll?.() as [string, number][] | undefined
  const off = Array.isArray(offRaw) && offRaw.length ? offRaw[0][1] : 0
  const idx = Math.max(
    0,
    Math.min(st.items.length - 1, Math.floor((Number(raw.y ?? 0) + off - 1) / 19)),
  )
  const title = st.items[idx]
  if (title !== undefined) {
    st.stage?.setComboTitle?.(st.ownerName, title)
    st.index = idx
    status.value = `ComboBox → ${title}`
    if (st.stage === typePanelStage.value) {
      const spec = enumSpec(docSelected.value?.kind, st.ownerName)
      if (spec) {
        const value = enumValueOfLabel(spec, title)
        closeCombo()
        if (value !== null) void applyTypeEnum(spec, value, title)
        return
      }
    }
    if (st.ownerName === 'group' && leftTab.value === 'library') {
      closeCombo()
      void applyLibraryGroup(title)
      return
    }
    if (st.stage === listTreeStage.value && st.ownerName === 'clickToExpand') {
      closeCombo()
      void applyListTreeClickToExpand(idx)
      return
    }
  }
  closeCombo()
}

// ---------------------------------------------------------------------------
// P4.29 剪贴板：Copy / Cut / Paste（根级元素；同组件克隆保留子节点）
// ---------------------------------------------------------------------------
function copyDocSelection(): { copied: number } {
  if (!doc.value) return { copied: 0 }
  const items = docRootSelection.value.map((e) => ({
    id: e.id,
    name: e.name,
    kind: e.kind,
    attrs: { ...e.attrs },
  }))
  if (!items.length) {
    docNotice.value = '没有可复制的根级元素'
    return { copied: 0 }
  }
  docClipboard.value = {
    package: doc.value.package,
    component: doc.value.component,
    items,
  }
  docNotice.value = `已复制 ${items.length} 个元素`
  return { copied: items.length }
}

async function cutDocSelection(): Promise<{ cut: number }> {
  const r = copyDocSelection()
  if (!r.copied) return { cut: 0 }
  await docStructDelete()
  docNotice.value = `已剪切 ${r.copied} 个元素`
  return { cut: r.copied }
}

async function pasteDocClipboard(
  mode: 'default' | 'place' | 'center' = 'default',
): Promise<{ pasted: number }> {
  const clip = docClipboard.value
  const comp = doc.value
  if (!comp || !clip || !clip.items.length) {
    docNotice.value = '剪贴板为空'
    return { pasted: 0 }
  }
  // Paste In Center：把整组剪贴内容的包围盒中心对到组件中心；Paste In Place 保持原坐标。
  let dx = 0
  let dy = 0
  if (mode === 'center') {
    const [cw, ch] = size(comp.size)
    let x0 = Infinity
    let y0 = Infinity
    let x1 = -Infinity
    let y1 = -Infinity
    for (const it of clip.items) {
      const [x, y] = size(it.attrs.xy)
      const [w, h] = size(it.attrs.size)
      x0 = Math.min(x0, x)
      y0 = Math.min(y0, y)
      x1 = Math.max(x1, x + w)
      y1 = Math.max(y1, y + h)
    }
    dx = (cw - (x1 - x0)) / 2 - x0
    dy = (ch - (y1 - y0)) / 2 - y0
  }
  const same = clip.package === comp.package && clip.component === comp.component
  const cloneFlags = clip.items.map(
    (it) => same && (comp.elements ?? []).some((e) => e.id === it.id),
  )
  const cmds: Command[] = clip.items.map((it, i) => {
    if (cloneFlags[i]) {
      return {
        type: 'struct',
        op: 'clone',
        package: comp.package,
        component: comp.component,
        element: it.id,
      } as Command
    }
    const attrs: Record<string, string> = { ...it.attrs }
    delete attrs.id
    delete attrs.name
    if (mode === 'center' && (dx || dy)) {
      const [x, y] = size(attrs.xy)
      attrs.xy = `${Math.round(x + dx)},${Math.round(y + dy)}`
    }
    return {
      type: 'struct',
      op: 'add',
      package: comp.package,
      component: comp.component,
      kind: it.kind,
      name: it.name || it.kind,
      attrs,
    } as Command
  })
  const label =
    mode === 'center'
      ? `已粘贴到中心（${cmds.length} 个元素）`
      : mode === 'place'
        ? `已粘贴到原位（${cmds.length} 个元素）`
        : `已粘贴 ${cmds.length} 个元素`
  const tab = currentDocTab()
  const rep = await applyDocCommands(cmds, label)
  if (!rep) return { pasted: 0 }
  const created = rep.changes
    .filter((c) => c.kind === 'clone_element' || c.kind === 'add_element')
    .map((c) => c.element)
  const needOffset = mode === 'center' && (dx || dy) && cloneFlags.some(Boolean)
  if (needOffset && created.length === clip.items.length) {
    // clone 命令不支持同时改 xy：第二批把克隆体挪到中心。两次写入合成一条撤销记录，
    // 撤销时先还原第二批（xy），再还原第一批（删除克隆体）。
    const sets: Command[] = created.map((id, i) => {
      const [x, y] = size(clip.items[i]?.attrs.xy)
      return {
        type: 'set',
        package: comp.package,
        component: comp.component,
        element: id,
        attrs: { xy: `${Math.round(x + dx)},${Math.round(y + dy)}` },
      } as Command
    })
    const rep2 = await applyDocCommands(sets, label)
    if (rep2) {
      if (tab) {
        tab.undo.push({ commands: [...rep2.inverse, ...(rep.inverse as Command[])], expect: rep2.files })
        tab.redo = []
      }
    } else {
      // 第二批失败：克隆体仍在原位，至少把第一批记进撤销栈。
      rememberDoc(rep)
    }
  } else {
    rememberDoc(rep)
  }
  if (created.length) selectDocIds(created)
  return { pasted: cmds.length }
}

// ---------------------------------------------------------------------------
// File 剩余项：Open Recent / Revert File / Close Window / Quit / 资源包
// ---------------------------------------------------------------------------
const RECENT_KEY = 'rea.recentProjects'

function basename(path: string): string {
  const p = path.replace(/[\\/]+$/, '')
  const i = Math.max(p.lastIndexOf('/'), p.lastIndexOf('\\'))
  return i >= 0 ? p.slice(i + 1) : p
}

function normalizeRecentPath(path: string): string {
  return path.trim().replace(/\\/g, '/').replace(/\/+$/, '')
}

function recentKey(path: string): string {
  return normalizeRecentPath(path).toLowerCase()
}

function readLocalRecent(): RecentProject[] {
  try {
    const raw = JSON.parse(localStorage.getItem(RECENT_KEY) ?? '[]')
    if (!Array.isArray(raw)) return []
    return raw
      .map((x: any) => ({
        name: String(x?.name ?? ''),
        path: normalizeRecentPath(String(x?.path ?? '')),
        at: Number(x?.at ?? 0),
      }))
      .filter((x) => x.path)
  } catch {
    return []
  }
}

function mergeRecent(...lists: RecentProject[][]): RecentProject[] {
  const out: RecentProject[] = []
  const seen = new Set<string>()
  for (const list of lists) {
    for (const entry of list) {
      const path = normalizeRecentPath(entry.path)
      if (!path) continue
      const key = recentKey(path)
      if (seen.has(key)) continue
      seen.add(key)
      out.push({ name: entry.name || basename(path), path, at: entry.at })
    }
  }
  return out.slice(0, 20)
}

function persistRecent() {
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(recentProjects.value))
  } catch {
    // localStorage 不可用时只保留内存中的最近工程
  }
  void api.writeSettings(project, 'Recent', recentProjects.value).catch(() => {
    // 工程目录只读时仍可用 localStorage
  })
}

async function loadRecentProjects() {
  let fromProject: RecentProject[] = []
  try {
    const r = await api.settings(project, 'Recent')
    const value = r.value as any
    const list = Array.isArray(value) ? value : Array.isArray(value?.items) ? value.items : []
    fromProject = list
      .map((x: any) => ({
        name: String(x?.name ?? ''),
        path: normalizeRecentPath(String(x?.path ?? '')),
        at: Number(x?.at ?? 0),
      }))
      .filter((x: RecentProject) => x.path)
  } catch {
    fromProject = []
  }
  const merged = mergeRecent(readLocalRecent(), fromProject)
  const current = { name: basename(project), path: normalizeRecentPath(project), at: Date.now() }
  const key = recentKey(current.path)
  recentProjects.value = merged.some((x) => recentKey(x.path) === key)
    ? merged
    : mergeRecent([current], merged)
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(recentProjects.value))
  } catch {
    // ignore
  }
}

function rememberRecent(path: string, name?: string) {
  const entry = {
    name: name || basename(path),
    path: normalizeRecentPath(path),
    at: Date.now(),
  }
  recentProjects.value = mergeRecent([entry], recentProjects.value)
  persistRecent()
}

function clearRecentProjects() {
  recentProjects.value = []
  persistRecent()
  closeRecentPopup()
  closePopup()
  status.value = '最近工程列表已清空'
}

async function openRecentProjectAt(
  index: number,
): Promise<{ opened: boolean; project?: string; error?: string }> {
  const entry = recentProjects.value[index]
  if (!entry?.path) return { opened: false, error: '没有这个最近工程' }
  status.value = `正在打开 ${entry.path}…`
  try {
    const info = await api.info(entry.path)
    const pkgNames = Object.keys(info.packages).sort()
    if (!pkgNames.length) throw new Error('工程里没有包')
    let chosenPkg = pkgNames[0]
    let chosenComp = ''
    for (const p of pkgNames) {
      const { resources } = await api.resources(entry.path, p)
      const c = resources.find((r) => r.kind === 'component')
      if (c) {
        chosenPkg = p
        chosenComp = c.name
        break
      }
    }
    rememberRecent(entry.path, entry.name)
    const u = new URL(location.href)
    u.searchParams.set('project', entry.path)
    u.searchParams.set('package', chosenPkg)
    if (chosenComp) u.searchParams.set('component', chosenComp)
    u.searchParams.set('library', '1')
    location.href = u.toString()
    return { opened: true, project: entry.path }
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    status.value = `打开最近工程失败：${msg}`
    return { opened: false, project: entry.path, error: msg }
  }
}

async function revertCurrentDoc(): Promise<{
  reverted: boolean
  reason?: string
  undoCleared?: boolean
}> {
  const tab = currentDocTab()
  if (!tab) {
    status.value = '没有打开的文档；Revert File 只作用于当前文档'
    return { reverted: false, reason: 'no-document' }
  }
  const hasDraft = docDirty.value.length > 0 || docTransitionsDirty.value
  if (hasDraft) {
    const ok = window.confirm(`从磁盘重载 ${tab.name}？当前未应用的属性/动效草稿会丢失。`)
    if (!ok) return { reverted: false, reason: 'cancelled' }
  }
  try {
    const c = await api.component(project, tab.comp.package, tab.comp.component)
    tab.comp = c
    tab.selected = tab.selected.filter((id) => c.elements.some((e) => e.id === id))
    tab.undo = []
    tab.redo = []
    docDraft.value = {}
    docTransitions.value = JSON.parse(
      JSON.stringify(c.transitions ?? []),
    ) as TransitionInfo[]
    timelineIndex.value = 0
    docNotice.value = `已从磁盘重载 ${tab.name}（撤销栈已清空）`
    status.value = `Revert File：${tab.comp.package}/${tab.comp.component}`
    return { reverted: true, undoCleared: true }
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    status.value = `Revert File 失败：${msg}`
    return { reverted: false, reason: msg }
  }
}

type WindowCloseKind = 'close' | 'quit'
type WindowCloseResult = {
  closed: boolean
  requested: boolean
  kind: WindowCloseKind
  reason: string
}

/**
 * 官方 File → Close Window / Help → Quit 关闭的是编辑器窗口/进程；
 * 浏览器壳只能请求 window.close()。未由脚本打开的标签页会被浏览器拒绝，
 * 这里明确返回边界而不是清空页签冒充“关闭”。
 */
function requestWindowClose(kind: WindowCloseKind, dryRun = false): WindowCloseResult {
  const hasDraft = docDirty.value.length > 0 || docTransitionsDirty.value
  if (hasDraft && !dryRun) {
    const ok = window.confirm(
      kind === 'quit'
        ? '仍有未应用的草稿，确定退出？'
        : '仍有未应用的草稿，确定关闭窗口？',
    )
    if (!ok) {
      return { closed: false, requested: false, kind, reason: 'cancelled' }
    }
  }
  const reason =
    kind === 'quit'
      ? '浏览器不允许脚本退出进程；请直接关闭标签页或结束浏览器进程'
      : '浏览器只允许脚本关闭由脚本打开的窗口；主标签页请手动关闭'
  if (!dryRun) {
    status.value = kind === 'quit' ? '已请求退出（浏览器边界）' : '已请求关闭窗口（浏览器边界）'
    try {
      window.close()
    } catch {
      // 浏览器拒绝时下面统一给提示
    }
    setTimeout(() => {
      if (!window.closed) status.value = reason
    }, 80)
  }
  return { closed: false, requested: !dryRun, kind, reason }
}

async function openImportPackage(kind: 'package' | 'standard' = 'package') {
  importPackageKind.value = kind
  importPackageError.value = ''
  importPackageBusy.value = false
  importPackageMode.value = 0
  importNewPackageName.value = 'ImportedPackage'
  importBundleName.value = ''
  importBundleBase64.value = ''
  importBundleSource.value = ''
  importPreview.value = null
  try {
    importPackageComp.value = await api.component(project, 'Builder', 'ImportPackageDialog.xml')
    const info = await api.info(project)
    importTargetPackages.value = Object.keys(info.packages).sort()
    importTargetPackage.value = importTargetPackages.value[0] ?? ''
    await nextTick()
    prefillImportDialog()
    setTimeout(() => {
      if (kind === 'standard') importBundleInput.value?.click()
    }, 650)
  } catch (e) {
    importPackageComp.value = null
    status.value = e instanceof Error ? e.message : String(e)
  }
}

function applyImportInputs(name = importNewPackageName.value, location?: string) {
  let tries = 0
  const attempt = () => {
    const st = importPackageStage.value
    if (!st) return false
    const ok = st.setInput?.('targetPackage', name || 'ImportedPackage') ?? false
    if (location !== undefined) st.setInput?.('targetLocation', location)
    return ok
  }
  if (attempt()) return true
  const timer = window.setInterval(() => {
    tries++
    if (attempt() || tries >= 25) window.clearInterval(timer)
  }, 100)
  return false
}

function prefillImportDialog() {
  setTimeout(() => {
    applyImportInputs(
      importNewPackageName.value || 'ImportedPackage',
      importTargetPackages.value[0] ? `${importTargetPackages.value[0]}/` : '/',
    )
  }, 280)
}

function closeImportPackage() {
  importPackageComp.value = null
  importBundleName.value = ''
  importBundleBase64.value = ''
  importBundleSource.value = ''
  importPreview.value = null
  importPackageError.value = ''
  importPackageBusy.value = false
  if (importBundleInput.value) importBundleInput.value.value = ''
}

function chooseImportBundle() {
  importBundleInput.value?.click()
}

async function onImportBundlePicked(e: Event) {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  try {
    importPackageBusy.value = true
    importPackageError.value = ''
    const bytes = new Uint8Array(await file.arrayBuffer())
    importBundleName.value = file.name
    importBundleBase64.value = bytesToBase64(bytes)
    importBundleSource.value = ''
    const suggested =
      file.name
        .replace(/\.fairypackage$/i, '')
        .replace(/\.zip$/i, '')
        .replace(/[^A-Za-z0-9_-]+/g, '_')
        .replace(/^_+|_+$/g, '') || 'ImportedPackage'
    importNewPackageName.value = suggested
    importPackageStage.value?.setInput?.('targetPackage', suggested)
    await previewImportBundle()
  } catch (err) {
    importPackageError.value = err instanceof Error ? err.message : String(err)
  } finally {
    importPackageBusy.value = false
    input.value = ''
  }
}

async function previewImportBundle() {
  const source = importBundleSource.value.trim()
  if (!source && !importBundleBase64.value) return
  importPackageBusy.value = true
  importPackageError.value = ''
  try {
    const info = await api.inspectPackage(
      source ? { project, source } : { project, data_base64: importBundleBase64.value },
    )
    importPreview.value = info
    const items: Record<string, string>[] = [
      {
        title: `package.xml · ${info.package_id || '(no id)'} · ${info.resources.length} resources`,
        level: '0',
      },
      ...info.resources.map((r) => ({
        title: `${r.path}${r.name}`,
        level: '1',
      })),
    ]
    importPackageStage.value?.setListItems?.('list', items)
    await nextTick()
    setTimeout(() => applyImportInputs(importNewPackageName.value), 120)
    if (info.missing.length) {
      importPackageError.value = `清单缺少 ${info.missing.length} 个文件：${info.missing
        .slice(0, 3)
        .join(', ')}`
    }
  } catch (e) {
    importPreview.value = null
    importPackageError.value = e instanceof Error ? e.message : String(e)
    importPackageStage.value?.setListItems?.('list', [
      { title: '资源包解析失败', level: '0' },
    ])
  } finally {
    importPackageBusy.value = false
  }
}

async function loadImportBundleFromSource() {
  const source = importBundleSource.value.trim()
  if (!source) {
    importPackageError.value = '服务器路径不能为空'
    return
  }
  importBundleName.value = basename(source)
  importBundleBase64.value = ''
  const suggested =
    basename(source)
      .replace(/\.fairypackage$/i, '')
      .replace(/\.zip$/i, '')
      .replace(/[^A-Za-z0-9_-]+/g, '_')
      .replace(/^_+|_+$/g, '') || 'ImportedPackage'
  importNewPackageName.value = suggested
  importPackageStage.value?.setInput?.('targetPackage', suggested)
  await previewImportBundle()
}

function pickImportTargetPackage() {
  const name = window.prompt(
    `目标包（${importTargetPackages.value.join(', ') || '无'}）`,
    importTargetPackages.value[0] ?? '',
  )
  if (!name) return
  if (!importTargetPackages.value.includes(name)) {
    importPackageError.value = `目标包不存在：${name}`
    return
  }
  importTargetPackage.value = name
  importPackageStage.value?.setInput?.('targetLocation', `${name}/`)
}

function onImportPackageHit(p: { raw: any; owner: any; comp?: any }) {
  hideTooltip()
  const owner = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (owner === 'cancel') {
    closeImportPackage()
    return
  }
  if (owner === 'ok') {
    void submitImportPackage()
    return
  }
  if (owner === 'n48' || owner.startsWith('n48')) {
    importPackageMode.value = 0
    prefillImportDialog()
    return
  }
  if (owner === 'n49' || owner.startsWith('n49')) {
    importPackageMode.value = 1
    prefillImportDialog()
    return
  }
  if (owner === 'browse') {
    if (importPackageMode.value === 0) chooseImportBundle()
    else pickImportTargetPackage()
  }
}

async function submitImportPackage() {
  if (importPackageBusy.value) return
  if (!importBundleBase64.value && !importBundleSource.value.trim()) {
    importPackageError.value = '请先选择 .fairypackage 文件或填写服务器路径'
    chooseImportBundle()
    return
  }
  if (importPreview.value?.missing.length) {
    importPackageError.value = '资源包清单缺少文件，先修复资源包'
    return
  }
  const stage = importPackageStage.value
  const newName = (String(stage?.getInput?.('targetPackage') ?? '').trim() || importNewPackageName.value || '').trim()
  const location = String(stage?.getInput?.('targetLocation') ?? '').trim()
  const parts = location.split('/').filter(Boolean)
  const targetPkg = parts.shift() ?? ''
  const targetPath = parts.length ? `/${parts.join('/')}/` : '/'
  if (importPackageMode.value === 0 && !newName) {
    importPackageError.value = '新包名不能为空'
    return
  }
  if (importPackageMode.value === 1 && !targetPkg) {
    importPackageError.value = '导入位置必须包含目标包名，例如 Builder/imported/'
    return
  }
  importPackageBusy.value = true
  importPackageError.value = ''
  try {
    const source = importBundleSource.value.trim()
    const rep = await api.importPackage({
      project,
      ...(source ? { source } : { data_base64: importBundleBase64.value }),
      mode: importPackageMode.value === 0 ? 'new' : 'existing',
      package: importPackageMode.value === 0 ? newName : targetPkg,
      path: importPackageMode.value === 0 ? undefined : targetPath,
    })
    status.value = `已导入资源包 → ${rep.package}（${rep.resources} 个资源）`
    closeImportPackage()
    await refreshLibrary()
  } catch (e) {
    importPackageError.value = e instanceof Error ? e.message : String(e)
  } finally {
    importPackageBusy.value = false
  }
}

async function openExportPackage() {
  exportPackageError.value = ''
  exportPackageBusy.value = false
  try {
    exportPackageComp.value = await api.component(project, 'Builder', 'ExportPackageDialog.xml')
    const info = await api.info(project)
    exportPackages.value = Object.keys(info.packages).sort()
    if (!exportPackages.value.length) throw new Error('工程里没有包')
    const current = doc.value?.package ?? ''
    const at = exportPackages.value.indexOf(current)
    exportSelected.value = at >= 0 ? at : 0
    exportOut.value = `out/${exportPackages.value[exportSelected.value]}.fairypackage`
    await nextTick()
    setTimeout(() => {
      exportPackageStage.value?.setListItems?.(
        'list',
        exportPackages.value.map((p, i) => ({
          title: `${p}${i === exportSelected.value ? '  (selected)' : ''}`,
          level: '0',
        })),
      )
    }, 280)
  } catch (e) {
    exportPackageComp.value = null
    status.value = e instanceof Error ? e.message : String(e)
  }
}

function closeExportPackage() {
  exportPackageComp.value = null
  exportPackageError.value = ''
  exportPackageBusy.value = false
}

function selectExportPackage(index: number) {
  if (index < 0 || index >= exportPackages.value.length) return
  exportSelected.value = index
  exportOut.value = `out/${exportPackages.value[index]}.fairypackage`
  exportPackageStage.value?.setListItems?.(
    'list',
    exportPackages.value.map((p, i) => ({
      title: `${p}${i === index ? '  (selected)' : ''}`,
      level: '0',
    })),
  )
}

function onExportPackageHit(p: { raw: any; owner: any; comp?: any }) {
  hideTooltip()
  const owner = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (owner === 'cancel') {
    closeExportPackage()
    return
  }
  if (owner === 'ok') {
    void submitExportPackage()
    return
  }
  const idx = Number(p.raw?.listIndex)
  if (Number.isFinite(idx)) selectExportPackage(idx)
}

async function submitExportPackage() {
  if (exportPackageBusy.value) return
  const packageName = exportPackages.value[exportSelected.value]
  if (!packageName) {
    exportPackageError.value = '先选择一个包'
    return
  }
  exportPackageBusy.value = true
  exportPackageError.value = ''
  try {
    const rep = await api.exportPackage({
      project,
      package: packageName,
      out: exportOut.value.trim() || `out/${packageName}.fairypackage`,
    })
    status.value = `已导出 ${packageName} → ${rep.out}（${rep.files} 个文件，${rep.bytes} B）`
    closeExportPackage()
  } catch (e) {
    exportPackageError.value = e instanceof Error ? e.message : String(e)
  } finally {
    exportPackageBusy.value = false
  }
}

// ---------------------------------------------------------------------------
// P4.29 New / Open Project
// ---------------------------------------------------------------------------
async function openNewProject() {
  newProjectError.value = ''
  newProjectBusy.value = false
  try {
    newProjectComp.value = await api.component(project, 'Builder', 'CreateProjectDialog.xml')
    await nextTick()
    const parent = project.replace(/[\\/][^\\/]+$/, '') || project
    setTimeout(() => {
      newProjectStage.value?.setInput?.('name', 'NewProject')
      newProjectStage.value?.setInput?.('path', parent)
    }, 320)
  } catch (e) {
    newProjectComp.value = null
    status.value = e instanceof Error ? e.message : String(e)
  }
}

function closeNewProject() {
  newProjectComp.value = null
  newProjectError.value = ''
}

async function submitNewProject() {
  if (!newProjectComp.value || newProjectBusy.value) return
  const name = String(newProjectStage.value?.getInput?.('name') ?? '').trim()
  const dir = String(newProjectStage.value?.getInput?.('path') ?? '').trim()
  if (!name || !dir) {
    newProjectError.value = '项目名称与位置不能为空'
    return
  }
  newProjectBusy.value = true
  newProjectError.value = ''
  try {
    const cmd = await dispatch('createProject', { dir, name, type: 'Unity' })
    const res = cmd.result as any
    if (res?.error) throw new Error(String(res.error))
    if (!res?.root) throw new Error('创建工程没有返回路径')
    rememberRecent(res.root, name)
    const u = new URL(location.href)
    u.searchParams.set('project', res.root)
    u.searchParams.set('package', res.package)
    u.searchParams.set('component', res.component)
    u.searchParams.set('library', '1')
    location.href = u.toString()
  } catch (e) {
    newProjectError.value = e instanceof Error ? e.message : String(e)
  } finally {
    newProjectBusy.value = false
  }
}

function onNewProjectHit(p: { raw: any; owner: any; comp?: any }) {
  hideTooltip()
  if (isComboOwner(p.owner)) {
    void maybeOpenCombo(p.owner, newProjectComp.value, newProjectStage.value)
    return
  }
  closeCombo()
  const owner = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (owner === 'cancel' || owner === 'n7') {
    closeNewProject()
    return
  }
  if (owner === 'ok' || owner === 'n6') void submitNewProject()
}

function openOpenProject() {
  openProjectPath.value = project
  openProjectError.value = ''
  openProjectBusy.value = false
  openProjectOpen.value = true
}

function closeOpenProject() {
  openProjectOpen.value = false
  openProjectError.value = ''
}

async function submitOpenProject() {
  if (openProjectBusy.value) return
  openProjectBusy.value = true
  openProjectError.value = ''
  try {
    const path = openProjectPath.value.trim().replace(/^"|"$/g, '')
    if (!path) throw new Error('工程路径不能为空')
    const info = await api.info(path)
    const pkgNames = Object.keys(info.packages).sort()
    if (!pkgNames.length) throw new Error('工程里没有包')
    let chosenPkg = pkgNames[0]
    let chosenComp = ''
    for (const p of pkgNames) {
      const { resources } = await api.resources(path, p)
      const c = resources.find((r) => r.kind === 'component')
      if (c) {
        chosenPkg = p
        chosenComp = c.name
        break
      }
    }
    rememberRecent(path, basename(path))
    const u = new URL(location.href)
    u.searchParams.set('project', path)
    u.searchParams.set('package', chosenPkg)
    if (chosenComp) u.searchParams.set('component', chosenComp)
    u.searchParams.set('library', '1')
    location.href = u.toString()
  } catch (e) {
    openProjectError.value = e instanceof Error ? e.message : String(e)
  } finally {
    openProjectBusy.value = false
  }
}

// ---------------------------------------------------------------------------
// P4.29 控制器新建/删除/重命名/改页
// ---------------------------------------------------------------------------
async function addDocController() {
  if (!doc.value || docBusy.value) return
  const name = window.prompt('控制器名', `c${(doc.value.controllers?.length ?? 0) + 1}`)
  if (!name) return
  try {
    await api.editController({
      project,
      package: doc.value.package,
      component: doc.value.component,
      action: 'add',
      name: name.trim(),
      pages: '0,Page1',
      selected: '0',
    })
    await reloadDocOnly()
    docNotice.value = `已新建控制器 ${name.trim()}`
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  }
}

async function renameDocController(c: { name: string }) {
  if (!doc.value || docBusy.value) return
  const name = window.prompt('重命名控制器', c.name)
  if (!name || name.trim() === c.name) return
  try {
    await api.editController({
      project,
      package: doc.value.package,
      component: doc.value.component,
      action: 'rename',
      name: c.name,
      new_name: name.trim(),
    })
    await reloadDocOnly()
    docNotice.value = `控制器 ${c.name} → ${name.trim()}`
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  }
}

async function removeDocController(c: { name: string }) {
  if (!doc.value || docBusy.value) return
  if (!window.confirm(`删除控制器 ${c.name}？引用它的 gear/页签会留下悬空引用。`)) return
  try {
    await api.editController({
      project,
      package: doc.value.package,
      component: doc.value.component,
      action: 'remove',
      name: c.name,
    })
    await reloadDocOnly()
    docNotice.value = `已删除控制器 ${c.name}`
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  }
}

async function editDocControllerPages(c: { name: string; pages?: string }) {
  if (!doc.value || docBusy.value) return
  const pages = window.prompt('控制器页（格式 id,标签,id,标签）', c.pages ?? '0,Page1')
  if (pages === null) return
  try {
    await api.editController({
      project,
      package: doc.value.package,
      component: doc.value.component,
      action: 'set',
      name: c.name,
      pages,
    })
    await reloadDocOnly()
    docNotice.value = `已更新控制器 ${c.name} 的页`
  } catch (e) {
    docError.value = e instanceof Error ? e.message : String(e)
  }
}

function buildMenuSpots() {
  const scene = (mainStage.value?.getScene?.() ?? (window as any).__reaScene) as any[] | undefined
  if (!scene) return
  const titles = scene
    .filter((s) => s.component === 'Basic/MenuBarItem.xml' && s.name === 'title')
    .sort((a, b) => a.x - b.x)
  menuSpots.value = titles.map((s) => {
    const label = String(s.text ?? '').trim()
    return {
      x: s.x,
      y: s.y,
      w: s.w,
      h: s.h,
      label,
      command: `menu.${label.toLowerCase()}`,
    }
  })
}

function menuItemTitle(item: MenuItem): string {
  const checked =
    (item.command === 'menu.view.toggleGrid' && showGrid.value) ||
    (item.command === 'menu.view.toggleSnapToGrid' && snapToGrid.value) ||
    (item.command === 'menu.view.library' && leftPanelOpen.value && leftTab.value === 'library') ||
    (item.command === 'menu.view.favorites' && leftPanelOpen.value && leftTab.value === 'favorites') ||
    (item.command === 'menu.view.search' && leftPanelOpen.value && leftTab.value === 'search') ||
    (item.command === 'menu.view.console' && leftPanelOpen.value && leftTab.value === 'console') ||
    (item.command === 'menu.view.inspector' && inspectorVisible.value) ||
    (item.command === 'menu.view.timeline' && timelineVisible.value)
  return checked ? `✓ ${item.title}` : item.title
}

async function openMenu(spot: MenuSpot) {
  if (popup.value?.menu === spot.label) {
    closePopup()
    return
  }
  const items = (MENU_ITEMS[spot.label] ?? []).map((it) => ({
    ...it,
    title: menuItemTitle(it),
  }))
  popup.value = { menu: spot.label, x: Math.max(0, spot.x - 2), y: 22, items }
  popupComp.value = null
  try {
    popupComp.value = await api.component(project, 'Basic', 'PopupMenu.xml')
  } catch {
    popupComp.value = null
    return
  }
  await nextTick()
  setTimeout(() => {
    popupStage.value?.setListItems?.('list', items.map((it) => ({ title: it.title })))
  }, 250)
}

function closePopup() {
  closeRecentPopup()
  popup.value = null
  popupComp.value = null
}

function popupScrollOffset(): number {
  const rows = popupStage.value?.listScroll?.() as [string, number][] | undefined
  return Array.isArray(rows) && rows.length ? rows[0][1] : 0
}

function onPopupHit(p: { raw: any; owner: any }) {
  hideTooltip()
  const raw = p.raw
  if (!popup.value || raw?.component !== 'Basic/PopupMenuItem.xml') return
  const idx = Math.max(
    0,
    Math.min(
      popup.value.items.length - 1,
      Math.floor((raw.y + popupScrollOffset() - 1) / 22),
    ),
  )
  const item = popup.value.items[idx]
  if (!item) return
  if (item.command === 'menu.file.openRecent') {
    void openRecentMenu()
    return
  }
  void dispatch(item.command)
  closePopup()
}

// 官方 Open Recent 是 File 下的二级菜单（RecentItem），这里用官方 PopupMenu
// 打开一个动态子菜单；路径来自工程 settings/Recent.json + 浏览器 localStorage。
async function openRecentMenu() {
  const items: MenuItem[] =
    recentProjects.value.length > 0
      ? recentProjects.value.map((r, i) => ({
          title: `${r.name || basename(r.path)}  ·  ${r.path}`,
          command: `menu.file.recent:${i}`,
        }))
      : [{ title: 'No recent projects', command: '' }]
  items.push({ title: 'Clear Recent', command: 'menu.file.clearRecent' })
  const idx = Math.max(
    0,
    MENU_ITEMS.File.findIndex((it) => it.command === 'menu.file.openRecent'),
  )
  const x = Math.min(900, (popup.value?.x ?? 0) + 202)
  const y = Math.min(720, (popup.value?.y ?? 22) + 1 + idx * 22)
  recentPopup.value = { x, y, items }
  recentPopupComp.value = null
  try {
    recentPopupComp.value = await api.component(project, 'Basic', 'PopupMenu.xml')
  } catch {
    recentPopupComp.value = null
    return
  }
  await nextTick()
  setTimeout(() => {
    recentPopupStage.value?.setListItems?.('list', items.map((it) => ({ title: it.title })))
  }, 200)
}

function closeRecentPopup() {
  recentPopup.value = null
  recentPopupComp.value = null
}

function recentPopupScrollOffset(): number {
  const rows = recentPopupStage.value?.listScroll?.() as [string, number][] | undefined
  return Array.isArray(rows) && rows.length ? rows[0][1] : 0
}

function onRecentPopupHit(p: { raw: any }) {
  hideTooltip()
  const raw = p.raw
  if (!recentPopup.value || raw?.component !== 'Basic/PopupMenuItem.xml') return
  const idx = Math.max(
    0,
    Math.min(
      recentPopup.value.items.length - 1,
      Math.floor((raw.y + recentPopupScrollOffset() - 1) / 22),
    ),
  )
  const item = recentPopup.value.items[idx]
  if (!item) return
  if (item.command) void dispatch(item.command)
  closeRecentPopup()
  closePopup()
}

async function openAbout() {
  try {
    about.value = await api.component(project, 'Builder', 'AboutDialog.xml')
  } catch {
    about.value = null
  }
}

function closeAbout() {
  about.value = null
}

async function openPrefs() {
  try {
    prefs.value = await api.component(project, 'Builder', 'PreferencesDialog.xml')
  } catch {
    prefs.value = null
  }
}

function closePrefs() {
  prefs.value = null
}

async function openCanvasSettings() {
  canvasSettingsRenderedKey.value = ''
  try {
    canvasSettings.value = await api.component(project, 'Builder', 'CanvasSettingsPanel.xml')
  } catch {
    canvasSettings.value = null
  }
}

function prefillCanvasSettings(tries = 40) {
  const st = canvasSettingsStage.value
  if (!st || !(st.getScene?.() ?? []).length) {
    if (tries > 0) setTimeout(() => prefillCanvasSettings(tries - 1), 120)
    return
  }
  st.setComponentPage?.('showGrid', 'button', showGrid.value ? '1' : '0')
  st.setComponentPage?.('snapToGrid', 'button', snapToGrid.value ? '1' : '0')
  st.setInput?.('gridSize', String(gridSize.value))
  st.setInput?.('gridColor', String(gridColor.value))
}

function onCanvasSettingsRendered(p: { key: string }) {
  if (!canvasSettings.value || p.key !== `Builder/${canvasSettings.value.component}`) return
  if (canvasSettingsRenderedKey.value === p.key) return
  canvasSettingsRenderedKey.value = p.key
  setTimeout(() => prefillCanvasSettings(0), 60)
}

function onCanvasSettingsHit(p: { raw: any; owner: any; comp?: any }) {
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (name === 'showGrid') {
    showGrid.value = !showGrid.value
    canvasSettingsStage.value?.setComponentPage?.('showGrid', 'button', showGrid.value ? '1' : '0')
    status.value = showGrid.value ? '网格显示已开启' : '网格显示已关闭'
  } else if (name === 'snapToGrid') {
    snapToGrid.value = !snapToGrid.value
    canvasSettingsStage.value?.setComponentPage?.(
      'snapToGrid',
      'button',
      snapToGrid.value ? '1' : '0',
    )
    status.value = snapToGrid.value ? '吸附到网格已开启' : '吸附到网格已关闭'
  }
}

function onCanvasInputCommit(p: { name: string; value: string }) {
  if (p.name === 'gridSize') {
    gridSize.value = clampedGrid(p.value)
    canvasSettingsStage.value?.setInput?.('gridSize', String(gridSize.value))
    status.value = `网格大小 = ${gridSize.value}`
  } else if (p.name === 'gridColor') {
    const n = Math.round(Number(p.value) || 30)
    gridColor.value = Math.max(0, Math.min(100, n))
    canvasSettingsStage.value?.setInput?.('gridColor', String(gridColor.value))
  }
}

function closeCanvasSettings() {
  const st = canvasSettingsStage.value
  if (st) {
    const sizeValue = String(st.getInput?.('gridSize') ?? '')
    const colorValue = String(st.getInput?.('gridColor') ?? '')
    if (sizeValue) gridSize.value = clampedGrid(sizeValue)
    if (colorValue) gridColor.value = Math.max(0, Math.min(100, Math.round(Number(colorValue) || 30)))
  }
  canvasSettings.value = null
  canvasSettingsStage.value = null
  canvasSettingsRenderedKey.value = ''
}

// ---------------------------------------------------------------------------
// 大文本编辑（官方 TextArea.OnClickEditText → TextInputDialog 871×453）
// ---------------------------------------------------------------------------
function bigTextTargetOf(el: Elem | null | undefined): Elem | null {
  if (!el) return null
  return el.kind === 'text' || el.kind === 'richtext' ? el : null
}

async function openBigText(target?: Elem | null): Promise<boolean> {
  const el = bigTextTargetOf(target ?? docSelected.value)
  if (!el) {
    status.value = '请先选择一个文本元素，再打开大文本编辑'
    return false
  }
  if (!doc.value) {
    status.value = '没有打开的文档'
    return false
  }
  bigTextTarget.value = el
  bigTextTargetDoc.value = docKeyOf()
  bigTextInitial.value = String(el.attrs.text ?? '')
  bigTextRendered.value = false
  bigTextError.value = ''
  try {
    bigTextView.value = await api.component(project, 'Builder', 'TextInputDialog.xml')
  } catch (e) {
    bigTextView.value = null
    status.value = e instanceof Error ? e.message : String(e)
    return false
  }
  return true
}

function onBigTextRendered(p: { key: string }) {
  if (!bigTextView.value || p.key !== `Builder/${bigTextView.value.component}`) return
  if (bigTextRendered.value) return
  bigTextRendered.value = true
  void nextTick(() => {
    const st = bigTextStage.value
    if (!st) return
    st.setInput?.('input', bigTextInitial.value)
    setTimeout(() => st.focusInputByName?.('input'), 80)
  })
}

function setBigText(value: string): boolean {
  return !!bigTextStage.value?.setInput?.('input', value)
}

function bigTextValue(): string {
  return String(bigTextStage.value?.getInput?.('input') ?? '')
}

/** 官方面板/对话框里的 depth=0 控件矩形（零尺寸宿主取第一个有尺寸的子元素）。 */
function stageControlRect(st: any, name: string) {
  const scene = (st?.getScene?.() ?? []) as any[]
  const it = scene.find(
    (x) => x.kind === 'component' && Number(x.depth ?? 0) === 0 && x.name === name,
  )
  if (!it) return null
  let x = Number(it.x ?? 0)
  let y = Number(it.y ?? 0)
  let w = Number(it.w ?? 0)
  let h = Number(it.h ?? 0)
  if (!(w > 0 && h > 0)) {
    const idx = scene.indexOf(it)
    for (let i = idx + 1; i < scene.length; i++) {
      const child = scene[i]
      if (Number(child.depth ?? 0) <= Number(it.depth ?? 0)) break
      if (Number(child.w ?? 0) > 0 && Number(child.h ?? 0) > 0) {
        x = Number(child.x ?? 0)
        y = Number(child.y ?? 0)
        w = Number(child.w ?? 0)
        h = Number(child.h ?? 0)
        break
      }
    }
  }
  const at = st?.toClientAt?.(x, y)
  if (!at) return null
  return { x: at.x, y: at.y, w: w * at.sx, h: h * at.sy, sx: at.sx, sy: at.sy }
}

function bigTextControlRect(name: string) {
  return stageControlRect(bigTextStage.value, name)
}

function canvasSettingsControlRect(name: string) {
  return stageControlRect(canvasSettingsStage.value, name)
}

function scrollSettingsControlRect(name: string) {
  return stageControlRect(scrollSettingsStage.value, name)
}

async function applyBigText(): Promise<boolean> {
  const target = bigTextTarget.value
  if (!target || !doc.value) return false
  if (bigTextTargetDoc.value !== docKeyOf()) {
    bigTextError.value = '当前文档已切换，请重新打开大文本编辑'
    return false
  }
  const value = bigTextValue()
  if (value === bigTextInitial.value) {
    closeBigText()
    return true
  }
  const rep = await applyDocCommands(
    [
      {
        type: 'set',
        package: doc.value.package ?? '',
        component: doc.value.component ?? '',
        element: target.id || target.name,
        attrs: { text: value },
      },
    ],
    '已更新文本',
  )
  if (!rep) {
    bigTextError.value = docError.value || '写入失败'
    return false
  }
  rememberDoc(rep)
  closeBigText()
  prefillTypePanel(0)
  return true
}

function closeBigText() {
  bigTextView.value = null
  bigTextStage.value = null
  bigTextTarget.value = null
  bigTextTargetDoc.value = ''
  bigTextInitial.value = ''
  bigTextRendered.value = false
  bigTextError.value = ''
}

function onBigTextHit(p: { raw: any; owner: any; comp?: any }) {
  const name = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (name === 'ok') void applyBigText()
  else if (name === 'cancel') closeBigText()
}

function onTypePanelEditText() {
  void openBigText(docSelected.value)
}

async function openSettings() {
  try {
    settingsTab.value = '0'
    settingsError.value = ''
    settings.value = await api.component(project, 'Builder', 'ProjectSettingsDialog.xml')
    await nextTick()
    setTimeout(() => prefillSettingsTab(), 350)
  } catch {
    settings.value = null
  }
}

function closeSettings() {
  settings.value = null
}

async function openPublishSettings() {
  try {
    const r = await api.settings(project, 'Publish')
    const v = (r.value ?? {}) as Record<string, any>
    if (!v.atlasSetting || typeof v.atlasSetting !== 'object') v.atlasSetting = {}
    publishForm.value = v
    publishSettingsError.value = ''
    publishSettingsOpen.value = true
  } catch (e) {
    publishSettingsError.value = e instanceof Error ? e.message : String(e)
  }
}

function closePublishSettings() {
  publishSettingsOpen.value = false
  publishSettingsError.value = ''
}

async function savePublishSettings() {
  publishSettingsBusy.value = true
  publishSettingsError.value = ''
  try {
    await api.writeSettings(project, 'Publish', publishForm.value)
    status.value = '发布设置已保存'
    publishSettingsOpen.value = false
  } catch (e) {
    publishSettingsError.value = e instanceof Error ? e.message : String(e)
  } finally {
    publishSettingsBusy.value = false
  }
}

async function openSettingsJson(name = 'Adaptation') {
  try {
    settingsJsonName.value = name
    const r = await api.settings(project, settingsJsonName.value)
    settingsJsonError.value = ''
    settingsJson.value = JSON.stringify(r.value, null, 2)
  } catch (e) {
    settingsJson.value = null
    settingsJsonError.value = e instanceof Error ? e.message : String(e)
  }
}

function closeSettingsJson() {
  settingsJson.value = null
  settingsJsonError.value = ''
}

async function saveSettingsJson() {
  try {
    const value = JSON.parse(settingsJson.value ?? '{}')
    settingsJsonError.value = ''
    await api.writeSettings(project, settingsJsonName.value, value)
    settingsJson.value = JSON.stringify(value, null, 2)
    if (settingsJsonName.value === 'PreviewData') await loadPreviewData()
  } catch (e) {
    settingsJsonError.value = e instanceof Error ? e.message : String(e)
  }
}

// ---------------------------------------------------------------------------
// P4.22 Tooltip
// ---------------------------------------------------------------------------
async function ensureTooltip() {
  if (tooltipComp.value) return
  try {
    tooltipComp.value = await api.component(project, 'Basic', 'TooltipsWin.xml')
  } catch {
    tooltipComp.value = null
  }
}

async function onHover(p: { text: string; clientX: number; clientY: number } | null) {
  if (!p) {
    hideTooltip()
    return
  }
  const rect = shellEl.value?.getBoundingClientRect()
  tooltipPos.value = {
    x: p.clientX - (rect?.left ?? 0) + 14,
    y: p.clientY - (rect?.top ?? 0) + 18,
  }
  const same = tooltipText.value === p.text && tooltipVisible.value
  tooltipText.value = p.text
  if (same) return
  tooltipVisible.value = false
  window.clearTimeout(tooltipTimer)
  await ensureTooltip()
  tooltipTimer = window.setTimeout(() => {
    tooltipVisible.value = true
  }, 450)
}

function hideTooltip() {
  window.clearTimeout(tooltipTimer)
  tooltipVisible.value = false
  tooltipText.value = ''
}

// ---------------------------------------------------------------------------
// P4.23 新建包 / 新建组件
// ---------------------------------------------------------------------------
function closeCreate() {
  createComp.value = null
  createError.value = ''
}

function setCreateInput(name: string, value: string, tries = 12) {
  const ok = createStage.value?.setInput?.(name, value)
  if (!ok && tries > 0) setTimeout(() => setCreateInput(name, value, tries - 1), 120)
}

async function openCreatePackage() {
  createKind.value = 'package'
  createExtension.value = null
  createError.value = ''
  try {
    createComp.value = await api.component(project, 'Builder', 'CreatePackageDialog.xml')
    await nextTick()
    setTimeout(() => setCreateInput('n3', ''), 320)
  } catch (e) {
    createComp.value = null
    status.value = e instanceof Error ? e.message : String(e)
  }
}

async function openCreateComponent(extension: string | null) {
  createKind.value = 'component'
  createExtension.value = extension
  createError.value = ''
  try {
    createComp.value = await api.component(project, 'Builder', 'CreateComDialog.xml')
    await nextTick()
    setTimeout(() => {
      setCreateInput('n3', '')
      setCreateInput('n8', '100')
      setCreateInput('n10', '100')
      setCreateInput('n13', '/')
    }, 320)
  } catch (e) {
    createComp.value = null
    status.value = e instanceof Error ? e.message : String(e)
  }
}

function createTargetPackage(): string {
  const row = libraryRows.value[selectedLibraryIndex.value]
  if (row?.resource?.package) return row.resource.package
  // 选中的是包根时用它；没有选择时落到当前文档的包，而不是第一个包
  // （否则新建组件/导入会莫名其妙写进 Basic）。
  if (row?.level === '0' && row.title) return row.title
  return pkg
}

async function submitCreate() {
  createError.value = ''
  if (createKind.value === 'package') {
    const name = String(createStage.value?.getInput?.('n3') ?? '').trim()
    if (!name) {
      createError.value = '包名不能为空'
      return
    }
    const cmd = await dispatch('createPackage', { name })
    if ((cmd.result as any)?.error) {
      createError.value = String((cmd.result as any).error)
      return
    }
    status.value = `Created package ${name}`
  } else {
    const name = String(createStage.value?.getInput?.('n3') ?? '').trim()
    if (!name) {
      createError.value = '组件名不能为空'
      return
    }
    const packageName = createTargetPackage()
    const path = String(createStage.value?.getInput?.('n13') ?? '/') || '/'
    const width = Number.parseInt(String(createStage.value?.getInput?.('n8') ?? '100'), 10) || 100
    const height = Number.parseInt(String(createStage.value?.getInput?.('n10') ?? '100'), 10) || 100
    const cmd = await dispatch('createComponent', {
      package: packageName,
      name,
      path,
      width,
      height,
      extension: createExtension.value,
    })
    if ((cmd.result as any)?.error) {
      createError.value = String((cmd.result as any).error)
      return
    }
    status.value = `Created ${packageName}/${name}${createExtension.value ? ` (${createExtension.value})` : ''}`
  }
  closeCreate()
  await refreshLibrary()
}

function onCreateHit(p: { raw: any; owner: any; comp?: any }) {
  hideTooltip()
  if (isComboOwner(p.owner)) {
    void maybeOpenCombo(p.owner, createComp.value, createStage.value)
    return
  }
  closeCombo()
  const owner = String(p.comp?.name ?? p.owner?.name ?? p.raw?.name ?? '')
  if (owner === 'n7' || owner === 'cancel') {
    closeCreate()
    return
  }
  if (owner === 'n6' || owner === 'btnCreate' || owner === 'ok') void submitCreate()
}

// ---------------------------------------------------------------------------
// P4.24 资产导入
// ---------------------------------------------------------------------------
async function openImport(kind = 'image') {
  importError.value = ''
  importData.value = null
  importDataName.value = ''
  importForm.value = {
    package: createTargetPackage(),
    kind,
    source: '',
    name: '',
    path: '/',
    exported: true,
  }
  try {
    const info = await api.info(project)
    importPackages.value = Object.keys(info.packages).sort()
  } catch {
    importPackages.value = []
  }
  importOpen.value = true
}

function closeImport() {
  importOpen.value = false
  importError.value = ''
}

function bytesToBase64(bytes: Uint8Array): string {
  let out = ''
  const chunk = 0x8000
  for (let i = 0; i < bytes.length; i += chunk) {
    out += String.fromCharCode(...bytes.subarray(i, i + chunk))
  }
  return btoa(out)
}

async function onImportFile(e: Event) {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) {
    importData.value = null
    importDataName.value = ''
    return
  }
  importData.value = bytesToBase64(new Uint8Array(await file.arrayBuffer()))
  importDataName.value = file.name
  importForm.value.name = file.name
  importForm.value.source = ''
  if (file.name.toLowerCase().endsWith('.ttf') || file.name.toLowerCase().endsWith('.otf')) {
    importForm.value.kind = 'font'
  } else if (/\.(wav|mp3|ogg)$/i.test(file.name)) {
    importForm.value.kind = 'sound'
  } else if (/\.jta$/i.test(file.name)) {
    importForm.value.kind = 'movieclip'
  }
}

async function submitImport() {
  importError.value = ''
  importBusy.value = true
  try {
    const f = importForm.value
    if (!importData.value && !f.source.trim()) {
      importError.value = '请选择文件或填写服务器上的源路径'
      return
    }
    const body: Record<string, unknown> = {
      package: f.package,
      kind: f.kind,
      path: f.path || '/',
      exported: f.exported,
    }
    if (f.name.trim()) body.name = f.name.trim()
    if (importData.value) body.data_base64 = importData.value
    else body.source = f.source.trim()
    const cmd = await dispatch('importAsset', body)
    if ((cmd.result as any)?.error) {
      importError.value = String((cmd.result as any).error)
      return
    }
    const r = cmd.result as any
    status.value = `Imported ${r?.name ?? f.name} → ${r?.file ?? ''}`
    closeImport()
    await refreshLibrary()
  } finally {
    importBusy.value = false
  }
}

// ---------------------------------------------------------------------------
// P4.25 ProjectSettingsDialog 绑定（Adaptation / Common）
// ---------------------------------------------------------------------------
// ProjectSettingsDialog 由多个嵌套面板组成，冷启动首帧可能超过 3s；原来的 12×120ms
// 会在 scene 出现前全部耗光，导致 Basic 页的项目名/类型没有预填。
function setSettingsInput(name: string, value: string, tries = 80) {
  const ok = settingsStage.value?.setInput?.(name, value)
  if (!ok && tries > 0) setTimeout(() => setSettingsInput(name, value, tries - 1), 200)
}

function setSettingsList(name: string, items: Record<string, string>[], tries = 80) {
  const ok = settingsStage.value?.setListItems?.(name, items)
  if (ok === false && tries > 0) setTimeout(() => setSettingsList(name, items, tries - 1), 200)
}

function setSettingsComboItems(name: string, items: string[], tries = 80) {
  const ok = settingsStage.value?.setComboBoxItems?.(name, items)
  if (ok === false && tries > 0) setTimeout(() => setSettingsComboItems(name, items, tries - 1), 200)
}

function setSettingsTitle(name: string, value: string, tries = 80) {
  const ok = settingsStage.value?.setComboTitle?.(name, value)
  if (ok === false && tries > 0) setTimeout(() => setSettingsTitle(name, value, tries - 1), 200)
}

function linesOf(value: unknown): string {
  if (!Array.isArray(value)) return ''
  return value.map((x) => String(x ?? '')).join('\n')
}

function arrayOfLines(text: string): string[] {
  return text
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter(Boolean)
}

let settingsCustom: Record<string, unknown> = {}
let settingsI18n: { langFiles?: { name?: string; path?: string }[] } = {}

async function prefillSettingsTab() {
  settingsError.value = ''
  if (settingsTab.value === '0') {
    try {
      const meta = await api.projectMeta(project)
      setSettingsInput('projectName', meta.name)
      setSettingsComboItems('projectType', ['Unity', 'CocosCreator', 'Egret', 'Laya', 'Other'])
      setSettingsTitle('projectType', meta.project_type)
    } catch (e) {
      settingsError.value = e instanceof Error ? e.message : String(e)
    }
  } else if (settingsTab.value === '2') {
    try {
      const r = await api.settings(project, 'Common')
      const common = (r.value ?? {}) as Record<string, unknown>
      setSettingsInput('fontSizeScheme', linesOf(common.fontSizeScheme))
      setSettingsInput('colorScheme', linesOf(common.colorScheme))
      setSettingsInput('fontScheme', linesOf(common.fontScheme))
    } catch (e) {
      settingsError.value = e instanceof Error ? e.message : String(e)
    }
  } else if (settingsTab.value === '5') {
    try {
      const r = await api.settings(project, 'CustomProperties')
      settingsCustom = (r.value ?? {}) as Record<string, unknown>
      const items = Object.entries(settingsCustom).map(([k, v]) => ({
        title: k,
        text: k,
        value: String(v ?? ''),
        target: k,
        label: String(v ?? ''),
      }))
      setSettingsList('customProps', items)
    } catch (e) {
      settingsError.value = e instanceof Error ? e.message : String(e)
    }
  } else if (settingsTab.value === '6') {
    try {
      const r = await api.settings(project, 'i18n')
      settingsI18n = (r.value ?? {}) as { langFiles?: { name?: string; path?: string }[] }
      const items = (settingsI18n.langFiles ?? []).map((f) => ({
        title: String(f.name ?? ''),
        name: String(f.name ?? ''),
        path: String(f.path ?? ''),
      }))
      setSettingsList('langs', items)
    } catch (e) {
      settingsError.value = e instanceof Error ? e.message : String(e)
    }
  } else if (settingsTab.value === '7') {
    try {
      const r = await api.branches(project)
      setSettingsList(
        'branches',
        r.branches.map((name) => ({ title: name, name, branchName: name })),
      )
    } catch (e) {
      settingsError.value = e instanceof Error ? e.message : String(e)
    }
  } else if (settingsTab.value === '4') {
    try {
      const r = await api.settings(project, 'Adaptation')
      adaptation.value = (r.value ?? {}) as Record<string, unknown>
      const a = adaptation.value
      setSettingsInput('designResolutionX', String(a.designResolutionX ?? 0))
      setSettingsInput('designResolutionY', String(a.designResolutionY ?? 0))
    } catch (e) {
      settingsError.value = e instanceof Error ? e.message : String(e)
    }
  } else if (settingsTab.value === '1') {
    try {
      const r = await api.settings(project, 'Common')
      const common = (r.value ?? {}) as Record<string, unknown>
      setSettingsInput('fontSize', String(common.fontSize ?? 12))
      setSettingsInput('fontName', String(common.font ?? ''))
    } catch (e) {
      settingsError.value = e instanceof Error ? e.message : String(e)
    }
  }
}

async function saveSettingsTab(): Promise<boolean> {
  settingsError.value = ''
  try {
    if (settingsTab.value === '0') {
      const meta = await api.projectMeta(project)
      const projectType = String(settingsStage.value?.getComboTitle?.('projectType') ?? '').trim()
      if (projectType && projectType !== meta.project_type) {
        await api.writeProjectMeta(project, projectType)
        status.value = `Project type → ${projectType}`
      } else {
        setSettingsInput('projectName', meta.name)
        status.value = 'Project name comes from the folder name'
      }
    } else if (settingsTab.value === '2') {
      const r = await api.settings(project, 'Common')
      const value = { ...(r.value as Record<string, unknown>) }
      value.fontSizeScheme = arrayOfLines(String(settingsStage.value?.getInput?.('fontSizeScheme') ?? ''))
      value.colorScheme = arrayOfLines(String(settingsStage.value?.getInput?.('colorScheme') ?? ''))
      value.fontScheme = arrayOfLines(String(settingsStage.value?.getInput?.('fontScheme') ?? ''))
      await api.writeSettings(project, 'Common', value)
      status.value = 'Quick menu schemes saved'
    } else if (settingsTab.value === '5') {
      await api.writeSettings(project, 'CustomProperties', settingsCustom)
      status.value = `Custom properties saved (${Object.keys(settingsCustom).length})`
    } else if (settingsTab.value === '6') {
      await api.writeSettings(project, 'i18n', settingsI18n)
      status.value = `i18n files saved (${settingsI18n.langFiles?.length ?? 0})`
    } else if (settingsTab.value === '4') {
      const r = await api.settings(project, 'Adaptation')
      const value = { ...(r.value as Record<string, unknown>) }
      const x = Number.parseInt(String(settingsStage.value?.getInput?.('designResolutionX') ?? ''), 10)
      const y = Number.parseInt(String(settingsStage.value?.getInput?.('designResolutionY') ?? ''), 10)
      if (Number.isFinite(x)) value.designResolutionX = x
      if (Number.isFinite(y)) value.designResolutionY = y
      await api.writeSettings(project, 'Adaptation', value)
      adaptation.value = value
      status.value = `Adaptation saved (${value.designResolutionX}×${value.designResolutionY})`
    } else if (settingsTab.value === '1') {
      const r = await api.settings(project, 'Common')
      const value = { ...(r.value as Record<string, unknown>) }
      const fontSize = Number.parseInt(String(settingsStage.value?.getInput?.('fontSize') ?? ''), 10)
      const font = String(settingsStage.value?.getInput?.('fontName') ?? '').trim()
      if (Number.isFinite(fontSize)) value.fontSize = fontSize
      if (font) value.font = font
      await api.writeSettings(project, 'Common', value)
      status.value = 'Common settings saved'
    }
    return true
  } catch (e) {
    settingsError.value = e instanceof Error ? e.message : String(e)
    return false
  }
}

async function addCustomProperty() {
  const key = window.prompt('自定义属性 Key', '')
  if (!key) return
  const value = window.prompt('自定义属性 Value', '')
  if (value === null) return
  settingsCustom[key] = value
  await api.writeSettings(project, 'CustomProperties', settingsCustom)
  await prefillSettingsTab()
  status.value = `Custom property +${key}`
}

async function removeCustomProperty() {
  const key = window.prompt('要删除的自定义属性 Key', '')
  if (!key || !(key in settingsCustom)) return
  delete settingsCustom[key]
  await api.writeSettings(project, 'CustomProperties', settingsCustom)
  await prefillSettingsTab()
  status.value = `Custom property -${key}`
}

async function addBranch() {
  const name = window.prompt('新分支名（assets_<name>）', 'dev')
  if (!name) return
  try {
    await api.editBranch({ project, action: 'create', name: name.trim() })
    await refreshBranchList()
    await prefillSettingsTab()
    status.value = `Branch +${name.trim()}`
  } catch (e) {
    settingsError.value = e instanceof Error ? e.message : String(e)
  }
}

async function removeBranch() {
  const name = window.prompt('要删除的分支名', '')
  if (!name) return
  if (!window.confirm(`删除分支 ${name} 的整个 assets_${name} 目录？`)) return
  try {
    if (activeBranch.value === name.trim()) await setActiveBranch('')
    await api.editBranch({ project, action: 'remove', name: name.trim() })
    await refreshBranchList()
    await prefillSettingsTab()
    status.value = `Branch -${name.trim()}`
  } catch (e) {
    settingsError.value = e instanceof Error ? e.message : String(e)
  }
}

async function renameBranch() {
  const name = window.prompt('要重命名的分支名', '')
  if (!name) return
  const next = window.prompt('新分支名', `${name}_new`)
  if (!next) return
  try {
    const wasActive = activeBranch.value === name.trim()
    await api.editBranch({ project, action: 'rename', name: name.trim(), new_name: next.trim() })
    if (wasActive) await setActiveBranch(next.trim())
    await refreshBranchList()
    await prefillSettingsTab()
    status.value = `Branch ${name.trim()} → ${next.trim()}`
  } catch (e) {
    settingsError.value = e instanceof Error ? e.message : String(e)
  }
}

async function addLangFile() {
  const name = window.prompt('语言名称', 'Japanese')
  if (!name) return
  const path = window.prompt('语言文件路径', `../Assets/StreamingAssets/locales/${name.toLowerCase()}/strings1.xml`)
  if (!path) return
  settingsI18n.langFiles = [...(settingsI18n.langFiles ?? []), { name, path }]
  await api.writeSettings(project, 'i18n', settingsI18n)
  await prefillSettingsTab()
  status.value = `Language +${name}`
}

async function removeLangFile() {
  const name = window.prompt('要删除的语言名称', '')
  if (!name) return
  settingsI18n.langFiles = (settingsI18n.langFiles ?? []).filter((f) => f.name !== name)
  await api.writeSettings(project, 'i18n', settingsI18n)
  await prefillSettingsTab()
  status.value = `Language -${name}`
}

function onSettingsFooterPointer(e: PointerEvent) {
  const wrap = e.currentTarget as HTMLElement | null
  const cv = wrap?.querySelector('canvas') as HTMLCanvasElement | null
  if (!cv) return
  const r = cv.getBoundingClientRect()
  if (!r.width || !r.height) return
  const x = ((e.clientX - r.left) * cv.width) / r.width
  const y = ((e.clientY - r.top) * cv.height) / r.height
  if (y < 455 || y > 495) return
  e.preventDefault()
  e.stopPropagation()
  if (x >= 150 && x < 245) {
    void saveSettingsTab().then((ok) => {
      if (ok) closeSettings()
    })
  } else if (x >= 250 && x < 350) {
    void saveSettingsTab()
  } else if (x >= 355 && x < 450) {
    closeSettings()
  }
}

async function onSettingsHit(p: { raw: any; owner: any; comp?: any }) {
  lastHit.value = p
  hideTooltip()
  if (isComboOwner(p.owner)) {
    void maybeOpenCombo(p.owner, settings.value, settingsStage.value)
    return
  }
  closeCombo()
  const raw = p.raw
  if (raw?.listSelectionController === 'c1' && Number.isFinite(Number(raw.listIndex))) {
    const page = String(raw.listSelectionPages ?? '').split(',')[Number(raw.listIndex) * 2]
    if (page) {
      settingsTab.value = page
      setTimeout(() => prefillSettingsTab(), 260)
    }
    return
  }
  const owner = String(p.owner?.name ?? p.comp?.name ?? raw?.name ?? '')
  if (owner === 'cancel') {
    closeSettings()
    return
  }
  if (owner === 'ok') {
    if (await saveSettingsTab()) closeSettings()
    return
  }
  if (owner === 'apply') await saveSettingsTab()
  else if (owner === 'addProp') void addCustomProperty()
  else if (owner === 'removeProp') void removeCustomProperty()
  else if (owner === 'addLang') void addLangFile()
  else if (owner === 'removeLang') void removeLangFile()
  else if (owner === 'addBranch') void addBranch()
  else if (owner === 'removeBranch') void removeBranch()
  else if (owner === 'editBranch') void renameBranch()
}

// ---------------------------------------------------------------------------
// P4.26 窗口管理：拖对话框 / 拖 Library 宽度
// ---------------------------------------------------------------------------
function dialogStyle(key: string) {
  const p = dialogOffsets.value[key]
  return p ? { transform: `translate(${p.x}px, ${p.y}px)` } : {}
}

function onDialogDrag(e: PointerEvent) {
  if (!dragState) return
  const { key, startX, startY, ox, oy } = dragState
  dialogOffsets.value = {
    ...dialogOffsets.value,
    [key]: { x: ox + e.clientX - startX, y: oy + e.clientY - startY },
  }
}

function endDialogDrag() {
  dragState = null
  window.removeEventListener('pointermove', onDialogDrag)
  window.removeEventListener('pointerup', endDialogDrag)
}

function beginDialogDrag(key: string, e: PointerEvent) {
  const pos = dialogOffsets.value[key] ?? { x: 0, y: 0 }
  dragState = { key, startX: e.clientX, startY: e.clientY, ox: pos.x, oy: pos.y }
  window.addEventListener('pointermove', onDialogDrag)
  window.addEventListener('pointerup', endDialogDrag)
}

function onLibraryResize(e: PointerEvent) {
  if (!resizeState) return
  libraryWidth.value = Math.max(220, Math.min(620, resizeState.startW + e.clientX - resizeState.startX))
}

function endLibraryResize() {
  resizeState = null
  window.removeEventListener('pointermove', onLibraryResize)
  window.removeEventListener('pointerup', endLibraryResize)
}

function beginLibraryResize(e: PointerEvent) {
  resizeState = { startX: e.clientX, startW: libraryWidth.value }
  window.addEventListener('pointermove', onLibraryResize)
  window.addEventListener('pointerup', endLibraryResize)
}

// ---------------------------------------------------------------------------
// P4.27 AI 命令台（与 MCP 复用 /api/commands）
// ---------------------------------------------------------------------------
function openAiConsole() {
  aiOpen.value = true
  aiError.value = ''
  aiResult.value = ''
}

function closeAiConsole() {
  aiOpen.value = false
}

async function runAiConsole() {
  aiError.value = ''
  aiResult.value = ''
  try {
    const parsed = JSON.parse(aiText.value || '{}')
    const body = Array.isArray(parsed) ? { commands: parsed } : parsed
    const r = await api.commands({
      project,
      commands: body.commands ?? [],
      dry_run: body.dry_run === true,
      expect: body.expect,
    })
    aiResult.value = JSON.stringify(r, null, 2)
    lastCommand.value = { name: 'ai.commands', payload: body, at: new Date().toISOString(), result: r }
    window.dispatchEvent(new CustomEvent('rea-shell-command', { detail: lastCommand.value }))
    if (r.written) status.value = `AI commands applied (${r.changes.length} change(s))`
  } catch (e) {
    aiError.value = e instanceof Error ? e.message : String(e)
  }
}

function onModalHit(p: { raw: any; owner: any }) {
  hideTooltip()
  // AboutDialog 的关闭按钮在 (392,310)，按钮实例名 n14；坐标兜底避免依赖内部命名。
  const raw = p.raw
  if (p.owner?.name === 'n14' || (raw && raw.x >= 380 && raw.y >= 300)) closeAbout()
}

function onKey(e: KeyboardEvent) {
  if (!ready.value) return
  const target = e.target as HTMLElement | null
  const inField = !!target && /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName)
  if (movieclipEditor.value) {
    const mod = e.ctrlKey || e.metaKey
    if (mod && e.key.toLowerCase() === 'z' && !e.shiftKey) {
      e.preventDefault()
      movieclipUndo()
      return
    }
    if (mod && (e.key.toLowerCase() === 'y' || (e.key.toLowerCase() === 'z' && e.shiftKey))) {
      e.preventDefault()
      movieclipRedo()
      return
    }
    if (mod && e.key.toLowerCase() === 's') {
      e.preventDefault()
      void movieclipSave()
      return
    }
    if (e.key === 'Escape') {
      e.preventDefault()
      closeMovieclipEditor()
      return
    }
    if (!inField && e.key === ' ') {
      e.preventDefault()
      toggleMovieclipEditPlay()
      return
    }
    if (!inField && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
      e.preventDefault()
      stepMovieclipEdit(e.key === 'ArrowLeft' ? -1 : 1)
      return
    }
  }
  if (e.key === 'Escape' && !inField && doc.value && docSelectedIds.value.length) {
    e.preventDefault()
    selectDocIds([])
    return
  }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f' && showLibrary) {
    e.preventDefault()
    libraryPanelVisible.value = true
    leftTab.value = 'library'
    filterOpen.value = true
    return
  }
  if ((e.ctrlKey || e.metaKey) && !inField && e.key.toLowerCase() === 'd' && doc.value) {
    e.preventDefault()
    void docStructClone()
    return
  }
  if ((e.ctrlKey || e.metaKey) && !inField && e.key.toLowerCase() === 'a' && doc.value) {
    e.preventDefault()
    selectDocIds(docRootOrder.value)
    return
  }
  if (!inField && doc.value && (e.key === 'Delete' || e.key === 'Backspace')) {
    e.preventDefault()
    void docStructDelete()
    return
  }
  if (!inField && doc.value && e.key.startsWith('Arrow') && docRootSelection.value.length) {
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
    void nudgeDocSelection(dx, dy)
    return
  }
  if ((e.ctrlKey || e.metaKey) && !inField && e.key.toLowerCase() === 'c' && doc.value) {
    e.preventDefault()
    void dispatch('menu.edit.copy')
    return
  }
  if ((e.ctrlKey || e.metaKey) && !inField && e.key.toLowerCase() === 'x' && doc.value) {
    e.preventDefault()
    void dispatch('menu.edit.cut')
    return
  }
  if ((e.ctrlKey || e.metaKey) && !inField && e.key.toLowerCase() === 'v' && doc.value) {
    e.preventDefault()
    void dispatch('menu.edit.paste')
    return
  }
  if ((e.ctrlKey || e.metaKey) && !inField && (e.key === '=' || e.key === '+')) {
    e.preventDefault()
    void dispatch('menu.view.zoomIn')
    return
  }
  if ((e.ctrlKey || e.metaKey) && !inField && e.key === '-') {
    e.preventDefault()
    void dispatch('menu.view.zoomOut')
    return
  }
  if ((e.ctrlKey || e.metaKey) && !inField && e.key === '0') {
    e.preventDefault()
    void dispatch('menu.view.resetZoom')
    return
  }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
    e.preventDefault()
    void dispatch('save')
  } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z' && !e.shiftKey) {
    e.preventDefault()
    void dispatch('menu.edit.undo')
  } else if (
    (e.ctrlKey || e.metaKey) &&
    (e.key.toLowerCase() === 'y' || (e.key.toLowerCase() === 'z' && e.shiftKey))
  ) {
    e.preventDefault()
    void dispatch('menu.edit.redo')
  } else if (e.key === 'F9') {
    e.preventDefault()
    void dispatch('publish')
  } else if (e.key === 'F5') {
    e.preventDefault()
    void dispatch('test')
  } else if (
    e.key === 'Escape' &&
    (filterOpen.value ||
      libraryMenu.value ||
      libraryUpdate.value ||
      packageSettings.value ||
      groupsOpen.value ||
      importOpen.value ||
      importPackageComp.value ||
      exportPackageComp.value ||
      aiOpen.value ||
      createComp.value ||
      settingsJson.value !== null ||
      publishSettingsOpen.value ||
      movieclipEditor.value ||
      movieclipPreview.value ||
      bigTextView.value ||
      doc.value ||
      settings.value ||
      canvasSettings.value ||
      scrollSettings.value ||
      listLayout.value ||
      listTree.value ||
      listItems.value ||
      prefs.value ||
      about.value ||
      newProjectComp.value ||
      openProjectOpen.value ||
      comboPopup.value ||
      recentPopup.value ||
      popup.value)
  ) {
    e.preventDefault()
    if (filterOpen.value) {
      filterOpen.value = false
    } else if (libraryMenu.value) libraryMenu.value = null
    else if (libraryUpdate.value) closeLibraryUpdate()
    else if (packageSettings.value) closePackageSettings()
    else if (groupsOpen.value) closeGroupsEditor()
    else if (libraryAction.value) libraryAction.value = null
    else if (importOpen.value) closeImport()
    else if (aiOpen.value) closeAiConsole()
    else if (createComp.value) closeCreate()
    else if (settingsJson.value !== null) closeSettingsJson()
    else if (publishSettingsOpen.value) closePublishSettings()
    else if (movieclipEditor.value) closeMovieclipEditor()
    else if (movieclipPreview.value) closeMovieclip()
    else if (bigTextView.value) closeBigText()
    else if (doc.value) closeDoc()
    else if (settings.value) closeSettings()
    else if (canvasSettings.value) closeCanvasSettings()
    else if (scrollSettings.value) closeScrollSettings()
    else if (listItems.value) closeListItems()
    else if (listTree.value) closeListTree()
    else if (listLayout.value) closeListLayout()
    else if (prefs.value) closePrefs()
    else if (about.value) closeAbout()
    else if (newProjectComp.value) closeNewProject()
    else if (openProjectOpen.value) closeOpenProject()
    else if (importPackageComp.value) closeImportPackage()
    else if (exportPackageComp.value) closeExportPackage()
    else if (comboPopup.value) closeCombo()
    else if (recentPopup.value) closeRecentPopup()
    else closePopup()
  }
}

onMounted(async () => {
  window.addEventListener('pointermove', onDocTabPointerMove)
  window.addEventListener('pointerup', onDocTabPointerUp)
  await loadPreviewData()
  await loadLibraryPrefs()
  await initBranch()
  await load()
  await loadRecentProjects()
  void loadEditorPanels()
  void refreshDocAddResources()
  if (showLibrary) {
    try {
      library.value = await api.component(project, 'Builder', 'LibraryView.xml')
      const treeItems = await buildLibraryItems()
      await nextTick()
      setTimeout(() => {
        libraryStage.value?.setListItems?.('treeView', treeItems)
        syncLibraryGroupCombo()
      }, 400)
    } catch {
      library.value = null
    }
  }
  await nextTick()
  setTimeout(() => {
    // 只有官方 MainView（含 MenuBar）才注入 File/Edit/View/Help；把任意组件当主画布
    // 打开时（如 PopupMenu/ProjectSettings 页）不能覆盖 PreviewData 的 list。
    const isMainView =
      comp.value?.component === 'MainView.xml' ||
      (comp.value?.elements ?? []).some((e) =>
        String(e.attrs.fileName ?? '').includes('MenuBar'),
      )
    if (isMainView) {
      mainStage.value?.setListItems?.('list', MENU_LABELS.map((title) => ({ title })))
      setTimeout(buildMenuSpots, 300)
    }
  }, 300)
  window.addEventListener('keydown', onKey)
  ;(window as any).__reaRuntime = {
    setListItems: runtimeSetListItems,
    setComboBoxItems: runtimeSetComboBoxItems,
    setComboTitle: runtimeSetComboTitle,
    clear: runtimeClear,
  }
  ;(window as any).__reaShell = {
    project,
    package: pkg,
    component,
    get ready() {
      return ready.value
    },
    get lastCommand() {
      return lastCommand.value
    },
    get lastHit() {
      return lastHit.value
    },
    get lastMenu() {
      return lastMenu.value
    },
    get popup() {
      return popup.value
    },
    get about() {
      return about.value
    },
    get prefs() {
      return prefs.value
    },
    get settings() {
      return settings.value
    },
    get canvasSettings() {
      return canvasSettings.value
    },
    get scrollSettings() {
      return scrollSettings.value
        ? {
            target: scrollSettingsTarget.value ? { ...scrollSettingsTarget.value } : null,
            vt: String(scrollSettingsStage.value?.getInput?.('vtScrollBar') ?? ''),
            hz: String(scrollSettingsStage.value?.getInput?.('hzScrollBar') ?? ''),
            error: scrollSettingsError.value,
          }
        : null
    },
    get listLayout() {
      return listLayout.value
        ? {
            target: listLayoutTarget.value ? { ...listLayoutTarget.value } : null,
            draft: { ...listLayoutDraft.value },
            ready: !!listLayoutStage.value,
            error: listLayoutError.value,
          }
        : null
    },
    get listTree() {
      return listTree.value
        ? {
            target: listTreeTarget.value ? { ...listTreeTarget.value } : null,
            draft: { ...listTreeDraft.value },
            ready: !!listTreeStage.value,
            indent: String(listTreeStage.value?.getInput?.('indent') ?? ''),
            clickToExpand: String(listTreeStage.value?.getComboTitle?.('clickToExpand') ?? ''),
            error: listTreeError.value,
          }
        : null
    },
    get listItems() {
      const st = listItems.value
      return st
        ? {
            ...st,
            rows: st.rows.map((r) => ({ ...r })),
            baseline: st.baseline.map(({ attrs: _attrs, ...r }) => ({ ...r })),
            ready: !!listItemsView.value,
            clearTitle: String(listItemsStage.value?.getComboTitle?.('clearOnPublish') ?? ''),
          }
        : null
    },
    get docBusy() {
      return docBusy.value
    },
    get doc() {
      return doc.value
    },
    get selectedDocIds() {
      return [...docSelectedIds.value]
    },
    get graphEdit() {
      const e = graphEdit.value
      if (!e) return null
      return {
        ...e,
        type: graphType.value,
        points: graphRawPoints.value.slice(),
        distances: graphRawDistances.value.slice(),
        sides: graphSides.value,
        info: docStage.value?.polygonInfo?.() ?? null,
      }
    },
    get graphMenu() {
      return graphMenuHit.value ? { ...graphMenuHit.value } : null
    },
    get docMenu() {
      return docMenu.value ? { ...docMenu.value } : null
    },
    get selectedLibraryIndex() {
      return selectedLibraryIndex.value
    },
    get librarySelectedRow() {
      return librarySelectedRow.value
    },
    get libraryPackages() {
      return [...libraryPackages.value]
    },
    get libraryPrefs() {
      return libraryPrefs.value
    },
    get favoritesRows() {
      return favoritesRows.value
    },
    get favoriteSelectedIndex() {
      return favoriteSelectedIndex.value
    },
    get clipboardText() {
      return clipboardText.value
    },
    get libraryMenu() {
      return libraryMenu.value
    },
    get libraryUpdate() {
      return libraryUpdate.value
    },
    get packageSettings() {
      return packageSettings.value
    },
    get groupsOpen() {
      return groupsOpen.value
    },
    get settingsJson() {
      return settingsJson.value
    },
    get settingsTab() {
      return settingsTab.value
    },
    get zoom() {
      return viewZoom.value
    },
    get clipboard() {
      return docClipboard.value
    },
    get combo() {
      return comboPopup.value
    },
    get previewData() {
      return previewData.value
    },
    applyPreviewData() {
      applyPreviewData(mainStage.value, comp.value)
      return !!comp.value
    },
    get floating() {
      return floatingTab.value ? { ...floatingTab.value.floating } : null
    },
    get activeDocIndex() {
      return activeDoc.value
    },
    get floatingEditable() {
      return floatingIndex.value >= 0 && activeDoc.value === floatingIndex.value
    },
    setListItems: runtimeSetListItems,
    setComboBoxItems: runtimeSetComboBoxItems,
    setComboTitle: runtimeSetComboTitle,
    clearRuntimeData: runtimeClear,
    get newProject() {
      return newProjectComp.value
    },
    get openProject() {
      return openProjectOpen.value
    },
    get create() {
      return createComp.value
    },
    get createKind() {
      return createKind.value
    },
    get importOpen() {
      return importOpen.value
    },
    get recentProjects() {
      return recentProjects.value.map((x) => ({ ...x }))
    },
    get recentPopup() {
      return recentPopup.value ? recentPopup.value.items.map((x) => ({ ...x })) : null
    },
    get importPackage() {
      return importPackageComp.value
        ? {
            kind: importPackageKind.value,
            mode: importPackageMode.value,
            archive: importBundleName.value,
            preview: importPreview.value,
            error: importPackageError.value,
            busy: importPackageBusy.value,
            targetPackages: [...importTargetPackages.value],
          }
        : null
    },
    get exportPackage() {
      return exportPackageComp.value
        ? {
            packages: [...exportPackages.value],
            selected: exportSelected.value,
            out: exportOut.value,
            error: exportPackageError.value,
          }
        : null
    },
    get aiOpen() {
      return aiOpen.value
    },
    get tooltip() {
      return tooltipVisible.value ? tooltipText.value : null
    },
    get status() {
      return status.value
    },
    get docUndoCount() {
      return docUndoCount.value
    },
    docUndo,
    docRedo,
    get docRedoCount() {
      return docRedoCount.value
    },
    windowClose: (kind: 'close' | 'quit' = 'close', dryRun = true) =>
      requestWindowClose(kind, dryRun),
    setImportTarget: (name: string, location?: string) => {
      importNewPackageName.value = name
      applyImportInputs(name, location)
      return true
    },
    importTargetValue: () => String(importPackageStage.value?.getInput?.('targetPackage') ?? ''),
    get libraryWidth() {
      return libraryWidth.value
    },
    get dialogOffsets() {
      return dialogOffsets.value
    },
    get workspace() {
      return {
        showGrid: showGrid.value,
        snapToGrid: snapToGrid.value,
        gridSize: gridSize.value,
        gridColor: gridColor.value,
        leftPanel: libraryPanelVisible.value,
        leftPanelOpen: leftPanelOpen.value,
        inspector: inspectorVisible.value,
        timeline: timelineVisible.value,
        leftTab: leftTab.value,
        libraryWidth: libraryWidth.value,
      }
    },
    get movieclipEditor() {
      return movieclipEditorSummary()
    },
    openMovieclipEditor,
    closeMovieclipEditor,
    movieclipSelectFrame: selectMovieclipFrame,
    movieclipStep: stepMovieclipEdit,
    movieclipTogglePlay: toggleMovieclipEditPlay,
    movieclipAddFrame,
    movieclipDeleteFrame,
    movieclipMoveFrame,
    movieclipMoveFrameTo,
    movieclipSetFrameField,
    movieclipSetMeta,
    movieclipUndo,
    movieclipRedo,
    movieclipSave,
    movieclipUndoSave,
    movieclipRestoreSaved,
    movieclipAddFrameFromBase64,
    movieclipReplaceFrameFromBase64,
    movieclipTextureUrl,
    movieclipEditorSummary,
    get bigText() {
      return bigTextView.value
        ? {
            targetId: bigTextTarget.value?.id ?? '',
            targetName: bigTextTarget.value?.name ?? '',
            initial: bigTextInitial.value,
            value: bigTextValue(),
            error: bigTextError.value,
            rendered: bigTextRendered.value,
          }
        : null
    },
    setBigText,
    bigTextValue,
    bigTextControlRect,
    canvasSettingsControlRect,
    openScrollSettings,
    applyScrollSettings,
    closeScrollSettings,
    scrollSettingsValue: (name: string) =>
      String(scrollSettingsStage.value?.getInput?.(name) ?? ''),
    scrollSettingsControlRect,
    openListLayout,
    openListTree,
    openListItems,
    closeListLayout,
    closeListTree,
    closeListItems,
    setListLayoutField,
    applyListTreeIndent,
    applyListTreeClickToExpand,
    listItemsPick,
    listItemsAdd,
    listItemsInsert,
    listItemsRemove,
    listItemsMove,
    listItemsToggleClear,
    listItemsSet: (index: number, field: string, value: string) => {
      const st = listItems.value
      const row = st?.rows[index]
      if (!st || !row) return false
      if (!['url', 'title', 'icon', 'name', 'level'].includes(field)) return false
      ;(row as any)[field] = value
      st.dirty = true
      return true
    },
    applyListItems: (closeAfter = true) => applyListItems(closeAfter),
    listLayoutControlRect: (name: string) => stageControlRect(listLayoutStage.value, name),
    listTreeControlRect: (name: string) => stageControlRect(listTreeStage.value, name),
    listItemsControlRect: (name: string) => stageControlRect(listItemsStage.value, name),
    applyBigText,
    cancelBigText: closeBigText,
    openBigText,
    graphEnter: (id?: string) => enterGraphEdit(id),
    graphExit: exitGraphEdit,
    graphSelectVertex: selectGraphVertex,
    graphAddVertex: (hit?: typeof graphMenuHit.value) => graphAddVertex(hit),
    graphDeleteVertex: (index?: number) => graphDeleteVertex(index),
    graphResetDistances,
    graphToggleLock,
    graphToggleEdit,
    graphVertexClient: (index: number) => {
      const list = (docStage.value?.polygonVerticesClient?.() ?? []) as { x: number; y: number }[]
      return list[index] ?? null
    },
    graphInfo: () => docStage.value?.polygonInfo?.() ?? null,
    toggleGrid: () => dispatch('menu.view.toggleGrid'),
    toggleSnapToGrid: () => dispatch('menu.view.toggleSnapToGrid'),
    resetLayout: () => dispatch('menu.view.resetLayout'),
    hits,
    dispatch,
    openDocument: (pkgName: string, name: string) => openDoc({ package: pkgName, name }),
    get docInfo() {
      return {
        open: !!doc.value,
        package: doc.value?.package ?? '',
        component: doc.value?.component ?? '',
        file: doc.value?.file ?? '',
        size: doc.value?.size ?? '',
        rootAttrs: { ...(doc.value?.root_attrs ?? {}) },
        selected: [...docSelectedIds.value],
        elements: (doc.value?.elements ?? []).map((e) => ({
          id: e.id,
          name: e.name,
          kind: e.kind,
          depth: e.depth,
        })),
        busy: docBusy.value,
        notice: docNotice.value,
        error: docError.value,
      }
    },
    openCreatePackage,
    openCreateComponent,
    openImport,
    openSettingsJson,
    openAiConsole,
    runAiConsole,
    syncOfficialPanels,
    selectDocIds,
    docStructGroup,
    docStructUngroup,
    docAlign,
    docSameSize,
    docArrangeApply,
    docExchangePosition,
    docSelectReversed,
    docShowInLibrary,
    refreshLibrary,
    refreshFavorites,
    ensureFavoritesView,
    locateCurrentDocument,
    openLibraryMenuAt,
    libraryMenuAction,
    libraryClipboard,
    get libraryClipboardItems() {
      return libraryClipboard.value.map((x) => ({ ...x }))
    },
    pasteAllInto,
    deleteLibraryFolder,
    duplicateLibraryFolder,
    openComponentProps,
    saveComponentProps,
    componentPropsDraft,
    get componentPropsDraftValues() {
      return { ...componentPropsDraft.value }
    },
    setComponentPropDraft(key: string, value: string) {
      componentPropsDraft.value = { ...componentPropsDraft.value, [key]: String(value ?? '') }
      return { ...componentPropsDraft.value }
    },
    // 图片编辑（九宫格 / 平铺）
    get imageEditor() {
      const e = imageEditor.value
      return e
        ? {
            open: e.open,
            package: e.package,
            id: e.id,
            name: e.name,
            width: e.width,
            height: e.height,
            busy: e.busy,
            error: e.error,
          }
        : null
    },
    get imageEditorDraftValues() {
      return { ...imageEditorDraft.value }
    },
    get imageEditorGridView() {
      const g = imageEditorGrid.value
      return g ? [...g] : null
    },
    get branchPackage() {
      const st = branchPackage.value
      return st
        ? {
            ...st,
            branches: [...st.branches],
            existing: st.existing.map((x) => ({ ...x })),
            newName: branchPackageNewName.value,
          }
        : null
    },
    get branchState() {
      return {
        branch: activeBranch.value,
        branches: [...branchList.value],
        busy: branchBusy.value,
        managerOpen: branchManagerOpen.value,
      }
    },
    setActiveBranch,
    openBranchManager,
    closeBranchManager,
    createBranchFromManager,
    copyRowToBranch,
    copySelectedToBranch,
    openBranchPackage,
    closeBranchPackage,
    createBranchPackage,
    setBranchPackageBranch(name: string) {
      if (!branchPackage.value) return false
      branchPackage.value.branch = name
      return true
    },
    setBranchPackageNewName(name: string) {
      branchPackageNewName.value = name
      return true
    },
    get fontEditor() {
      const e = fontEditor.value
      return e
        ? {
            ...e,
            glyphs: e.glyphs.map((g) => ({ ...g })),
            preview: fontEditorPreviewUrl.value,
          }
        : null
    },
    openFontEditor,
    openFontEditorFor,
    applyFontEditor,
    closeFontEditor,
    fontEditorPick,
    setFontGlyphField,
    setFontEditorField,
    fontEditorAddGlyph,
    fontEditorAddFromPicker,
    fontEditorDeleteGlyph,
    fontEditorToggleFlag,
    get fontEditorImageName() {
      const e = fontEditor.value
      return e && e.selected >= 0 ? fontGlyphImageName(e.glyphs[e.selected]) : ''
    },
    openImageEditor,
    openImageEditorFor,
    openImageEditorForSelected,
    setImageEditorField,
    setImageEditorMode,
    applyImageEditor,
    clearImageEditorScale9,
    closeImageEditor,
    imageEditorLineDown,
    IMAGE_EDITOR_BOX,
    COMPONENT_PROP_FIELDS,
    get quickProps() {
      return {
        root: { ...quickRoot.value },
        element: { ...quickEl.value },
        notice: quickNotice.value,
        canApplyRoot: !!doc.value && !docBusy.value,
        canApplyElement: !!docSelected.value && !docBusy.value,
      }
    },
    setQuickRootField(field: 'w' | 'h', value: string) {
      quickRoot.value = { ...quickRoot.value, [field]: String(value) }
      return { ...quickRoot.value }
    },
    setQuickElementField(field: string, value: string) {
      quickEl.value = { ...quickEl.value, [field]: String(value) }
      return { ...quickEl.value }
    },
    toggleQuickFlag(field: 'visible' | 'touchable' | 'grayded', on: boolean) {
      quickFlag(field, on)
      return quickEl.value[field]
    },
    applyQuickRoot,
    applyQuickEl,
    resetQuickDraft,
    quickPickElement,
    get quickElementChoices() {
      return quickElementChoices.value.map((c) => ({ ...c }))
    },
    openLibraryRowDefault,
    openFolderRename,
    openFolderCreate,
    startUpdateResource,
    toggleFavorite,
    openPackageSettings,
    openGroupsEditor,
    applyLibraryGroup,
    removePackage,
    revealLibrarySelection: (dryRun = false) => revealLibraryRow(librarySelectedRow.value, dryRun),
    docConvertToComponent,
    docConvertToBitmap,
    pasteDocClipboard,
    get arrange() {
      return arrangeComp.value ? { mode: arrangeMode.value } : null
    },
    get replace() {
      return replaceOpen.value
        ? { value: replaceValue.value, choices: replaceChoices().map((r) => docResKey(r)) }
        : null
    },
    get panels() {
      return {
        docFrame: !!docFrame.value,
        basicProps: !!basicProps.value,
        hierarchy: !!hierarchyComp.value,
        timeline: !!timelineComp.value,
        docFrameReady: !!docFrameStage.value,
        timelineReady: !!timelineStage.value,
        typeKey: typePanelKey.value,
        typeReady: !!typePanel.value,
        bigTextReady: !!bigTextView.value,
        canvasReady: !!canvasSettings.value,
      }
    },
    get typePanelKey() {
      return typePanelKey.value
    },
    get typePanelComp() {
      return typePanel.value?.component ?? ''
    },
    get typePanelSize() {
      return typePanel.value?.size ?? ''
    },
    get typePanelCacheKeys() {
      return [...typePanelCache.keys()]
    },
    typePanelValue: (name: string) => String(typePanelStage.value?.getInput?.(name) ?? ''),
    get typePanelSceneCount() {
      return (typePanelStage.value?.getScene?.() ?? []).length
    },
    typePanelScene: () =>
      ((typePanelStage.value?.getScene?.() ?? []) as any[]).map((e) => ({
        name: e.name,
        kind: e.kind,
        depth: e.depth,
        x: e.x,
        y: e.y,
        w: e.w,
        h: e.h,
        source: e.source,
        text: e.text,
      })),
    get typePanelColors() {
      return typeColorBoxes.value.map((c) => ({ ...c }))
    },
    typePanelControlRect: (name: string) => stageControlRect(typePanelStage.value, name),
    commands: [
      'validate',
      'info',
      'open',
      'save',
      'saveAll',
      'publish',
      'test',
      'commands',
      'createPackage',
      'createComponent',
      'importAsset',
      'newPackage',
      'newComponent',
      'newLabel',
      'newButton',
      'newComboBox',
      'newProgressBar',
      'newSlider',
      'newFont',
      'newMovieClip',
      'canvas',
      'import',
      'publishSettings',
      'branch',
      'lang',
      'settingsJson',
      'aiConsole',
      'toolbar.newPackage',
      'toolbar.newComponent',
      'toolbar.import',
      'toolbar.save',
      'toolbar.saveAll',
      'toolbar.publish',
      'toolbar.test',
      'menu.file.openRecent',
      'menu.file.revertFile',
      'menu.file.closeWindow',
      'menu.file.quit',
      'menu.file.importPackage',
      'menu.file.exportPackage',
      'menu.file.importStandard',
      'menu.file',
      'menu.edit',
      'menu.view',
      'menu.help',
      ...Object.values(MENU_ITEMS).flat().map((it) => it.command),
    ],
  }
})

onBeforeUnmount(() => {
  testWindow?.close()
  testWindow = null
  if (movieclipTimer) window.clearTimeout(movieclipTimer)
  window.removeEventListener('pointermove', onDocTabPointerMove)
  window.removeEventListener('pointerup', onDocTabPointerUp)
  window.removeEventListener('pointermove', onFloatingDrag)
  window.removeEventListener('pointerup', endFloatingDrag)
  window.removeEventListener('keydown', onKey)
  delete (window as any).__reaShell
  delete (window as any).__reaRuntime
})
</script>

<template>
  <div ref="shellEl" class="shell">
    <div class="shell-stage">
      <Stage
        ref="mainStage"
        v-if="comp"
        :comp="comp"
        :project="project"
        :branch="activeBranch"
        :pkg="comp.package ?? pkg"
        :selected-ids="[]"
        @select="onSelect"
        @hit="onHit"
        @hover="onHover"
      />
    </div>
    <div
      v-if="showLibrary && (library || favoritesComp || searchComp || consoleComp)"
      v-show="leftPanelOpen"
      class="shell-library"
      :style="libraryStyle"
      @pointerdown.capture="onLibraryPointerDown"
      @contextmenu.prevent="libraryMenuOpen"
    >
      <div class="shell-library-resize" @pointerdown.stop.prevent="beginLibraryResize" />
      <div class="shell-left-tabs">
        <button :class="{ active: leftTab === 'library' }" @click="switchLeftTab('library')">Library</button>
        <button :class="{ active: leftTab === 'favorites' }" @click="switchLeftTab('favorites')">Favorites</button>
        <button :class="{ active: leftTab === 'search' }" @click="switchLeftTab('search')">Search</button>
        <button :class="{ active: leftTab === 'console' }" @click="switchLeftTab('console')">Console</button>
      </div>
      <div class="shell-left-content">
        <div v-show="leftTab === 'library'" class="shell-left-pane">
          <Stage
            v-if="library"
            ref="libraryStage"
            :comp="library"
            :project="project"
            :branch="activeBranch"
            pkg="Builder"
            :selected-ids="[]"
            :transparent="true"
            :list-scroll="true"
            :tree-selected="selectedLibraryIndex"
            @hit="onLibraryHit"
            @hover="onHover"
          />
        </div>
        <div v-show="leftTab === 'favorites'" class="shell-left-pane">
          <Stage
            v-if="favoritesComp"
            ref="favoritesStage"
            :comp="favoritesComp"
            :project="project"
            :branch="activeBranch"
            pkg="Builder"
            :selected-ids="[]"
            :transparent="true"
            :list-scroll="true"
            :tree-selected="favoriteSelectedIndex"
            @hit="onFavoritesHit"
            @hover="onHover"
          />
        </div>
        <div v-show="leftTab === 'search'" class="shell-left-pane">
          <Stage
            v-if="searchComp"
            ref="searchStage"
            :comp="searchComp"
            :project="project"
            :branch="activeBranch"
            pkg="Builder"
            :selected-ids="[]"
            :transparent="true"
            :list-scroll="true"
            @hit="onSearchHit"
            @hover="onHover"
          />
        </div>
        <div v-show="leftTab === 'console'" class="shell-left-pane">
          <Stage
            v-if="consoleComp"
            ref="consoleStage"
            :comp="consoleComp"
            :project="project"
            :branch="activeBranch"
            pkg="Builder"
            :selected-ids="[]"
            :transparent="true"
            :list-scroll="true"
            @hit="onConsoleHit"
            @hover="onHover"
          />
        </div>
      </div>
      <div v-if="leftTab === 'library'" class="shell-library-actions">
        <button :disabled="!librarySelectedResource || librarySelectedResource.branchOwned" @click="openLibraryAction('rename')">重命名</button>
        <button :disabled="!librarySelectedResource || librarySelectedResource.branchOwned" @click="openLibraryAction('move')">移动</button>
        <button :disabled="!librarySelectedResource || librarySelectedResource.branchOwned" @click="openLibraryAction('copy')">复制</button>
        <button :disabled="!librarySelectedResource || librarySelectedResource.branchOwned || libraryActionBusy" @click="deleteLibraryResource">删除</button>
        <button :disabled="!librarySelectedRow" @click="openFolderCreate(librarySelectedRow)">新建文件夹</button>
        <button
          v-if="activeBranch"
          :disabled="!librarySelectedResource || librarySelectedResource.branchOwned || branchBusy"
          @click="copySelectedToBranch"
        >Copy to Branch</button>
        <button :disabled="!doc" @click="locateCurrentDocument">定位文档</button>
      </div>
      <div v-if="leftTab === 'favorites'" class="shell-library-actions">
        <button :disabled="!favoriteSelectedResource" @click="removeFavoriteSelection">移除收藏</button>
        <button :disabled="!favoriteSelectedResource" @click="activateLibraryRow(favoritesRows[favoriteSelectedIndex])">打开</button>
      </div>
    </div>
    <div v-if="doc" class="shell-doc" :style="docStyle">
          <div class="shell-doc-body">
            <div class="shell-doc-main">
              <div v-if="docFrame" class="shell-doc-frame-wrap">
                <div class="shell-doc-frame" :style="{ transform: `scale(${docFrameScale})` }">
                  <Stage
                    ref="docFrameStage"
                    :comp="docFrame"
                    :project="project"
                    :branch="activeBranch"
                    pkg="Builder"
                    :selected-ids="[]"
                    :transparent="true"
                    :tree-selected="activeDoc"
                    @hit="onDocFrameHit"
                  />
                  <div v-if="controllerPanelView" class="shell-controller-panel">
                    <Stage
                      ref="controllerPanelStage"
                      :comp="controllerPanelView"
                      :project="project"
                      :branch="activeBranch"
                      pkg="Builder"
                      :selected-ids="[]"
                      :transparent="true"
                      :list-scroll="true"
                      :tree-selected="controllerPanelSelectedIndex"
                      @hit="onControllerPanelHit"
                    />
                  </div>
                  <div
                    v-if="!activeDocTab?.floating"
                    class="shell-doc-canvas"
                    @contextmenu.prevent="docMenuOpen"
                  >
                    <Stage
                      ref="docStage"
                      :comp="doc"
                      :project="project"
                      :branch="activeBranch"
                      :pkg="doc.package"
                      :zoom="viewZoom"
                      :pages="docPages"
                      :selected-ids="docSelectedIds"
                      :transparent="true"
                      :show-grid="showGrid"
                      :snap-to-grid="snapToGrid"
                      :grid-size="gridSize"
                      :grid-color="gridColor"
                      :polygon-edit="graphEdit"
                      @select="onDocSelect"
                      @marquee="onDocMarquee"
                      @move="onDocMove"
                      @resize="onDocResize"
                      @resize-many="onDocResizeMany"
                      @polygon-enter="onDocPolygonEnter"
                      @polygon-exit="onDocPolygonExit"
                      @polygon-vertex="onDocPolygonVertex"
                      @polygon-points="onDocPolygonPoints"
                      @polygon-distances="onDocPolygonDistances"
                      @enter="onDocEnter"
                    />
                    <div v-if="graphEdit && vertexBar" class="shell-vertex-bar">
                      <Stage
                        :comp="vertexBar"
                        :project="project"
                        :branch="activeBranch"
                        pkg="Builder"
                        :selected-ids="[]"
                        :transparent="true"
                      />
                    </div>
                  </div>
                  <div v-else class="shell-doc-canvas shell-doc-float-placeholder">
                    当前文档在浮动窗中编辑；拖动页签外或点「停靠」可回到这里。
                  </div>
                </div>
              </div>
              <div
                v-else-if="!activeDocTab?.floating"
                class="shell-doc-canvas shell-doc-canvas-fallback"
                @contextmenu.prevent="docMenuOpen"
              >
                <Stage
                  ref="docStage"
                  :comp="doc"
                  :project="project"
                  :branch="activeBranch"
                  :pkg="doc.package"
                  :zoom="viewZoom"
                  :pages="docPages"
                  :selected-ids="docSelectedIds"
                  :transparent="true"
                  :show-grid="showGrid"
                  :snap-to-grid="snapToGrid"
                  :grid-size="gridSize"
                  :grid-color="gridColor"
                      :polygon-edit="graphEdit"
                  @select="onDocSelect"
                  @marquee="onDocMarquee"
                  @move="onDocMove"
                  @resize="onDocResize"
                  @resize-many="onDocResizeMany"
                      @polygon-enter="onDocPolygonEnter"
                      @polygon-exit="onDocPolygonExit"
                      @polygon-vertex="onDocPolygonVertex"
                      @polygon-points="onDocPolygonPoints"
                      @polygon-distances="onDocPolygonDistances"
                  @enter="onDocEnter"
                />
                <div v-if="graphEdit && vertexBar" class="shell-vertex-bar">
                  <Stage
                    :comp="vertexBar"
                    :project="project"
                    :branch="activeBranch"
                    pkg="Builder"
                    :selected-ids="[]"
                    :transparent="true"
                  />
                </div>
              </div>
              <div
                v-if="timelineComp && !activeDocTab?.floating"
                v-show="timelineVisible"
                class="shell-timeline-wrap"
              >
                <div class="shell-timeline-frame" :style="{ transform: `scale(${docFrameScale})` }">
                  <Stage
                    ref="timelineStage"
                    :comp="timelineComp"
                    :project="project"
                    :branch="activeBranch"
                    pkg="Builder"
                    :selected-ids="[]"
                    :transparent="true"
                    :list-scroll="true"
                    @hit="onTimelineHit"
                  />
                </div>
              </div>
            </div>
            <aside v-show="inspectorVisible" class="shell-inspector" @scroll="refreshTypeColorBoxes(); refreshTypeControllerBoxes()">
              <div class="shell-inspector-title">
                属性 · {{ docSelected?.name || '未选择' }}
                <span v-if="docSelectedIds.length > 1">· 已选 {{ docSelectedIds.length }}</span>
                <span v-if="docDirty.length" class="dirty">· {{ docDirty.length }} 项待保存</span>
                <button class="shell-doc-close" title="关闭当前文档" @click="closeDoc()">×</button>
              </div>
              <div class="shell-structbar">
                <select v-model="docNewKind" :disabled="docBusy">
                  <option value="text">文本</option>
                  <option value="graph">图形</option>
                  <option value="image">图片</option>
                  <option value="component">组件</option>
                </select>
                <select
                  v-if="docNewKind === 'image' || docNewKind === 'component'"
                  v-model="docNewRes"
                  :disabled="docBusy || !docAddChoices.length"
                  class="res"
                >
                  <option v-for="r in docAddChoices" :key="docResKey(r)" :value="docResKey(r)">
                    {{ docResLabel(r) }}
                  </option>
                </select>
                <button
                  :disabled="docBusy || docAdding || ((docNewKind === 'image' || docNewKind === 'component') && !docAddChoices.length)"
                  @click="docStructAdd"
                >新增</button>
                <button :disabled="!docCanStruct" @click="docStructDelete">删除</button>
                <button :disabled="!docCanStruct" @click="docStructClone">克隆</button>
                <button :disabled="!docCanStruct" @click="docStructMove(-1)">上移</button>
                <button :disabled="!docCanStruct" @click="docStructMove(1)">下移</button>
                <button :disabled="!docSelectedChild || docBusy" @click="docSelected && enterDocChild(docSelected)">进入</button>
                <button :disabled="!docCanGroup" @click="docStructGroup">成组</button>
                <button :disabled="!docCanUngroup" @click="docStructUngroup">解组</button>
              </div>
              <div v-if="doc" class="shell-quick">
                <div class="shell-quick-title">
                  组件
                  <span class="muted">{{ doc.package }} / {{ doc.component }}</span>
                </div>
                <div class="shell-quick-grid">
                  <label>宽 <input v-model="quickRoot.w" :disabled="docBusy" @keydown.enter="applyQuickRoot" /></label>
                  <label>高 <input v-model="quickRoot.h" :disabled="docBusy" @keydown.enter="applyQuickRoot" /></label>
                </div>
                <div class="shell-quick-actions">
                  <button :disabled="docBusy" @click="applyQuickRoot">应用尺寸</button>
                  <button :disabled="docBusy" @click="openComponentProps()">组件属性…</button>
                </div>
                <template v-if="docSelected">
                  <div class="shell-quick-title">
                    元件
                    <span class="muted">{{ docSelected.kind }} · {{ docSelected.id }}</span>
                  </div>
                  <select
                    class="shell-quick-pick"
                    :value="docSelected.id"
                    :disabled="docBusy"
                    @change="quickPickElement(($event.target as HTMLSelectElement).value)"
                  >
                    <option v-for="c in quickElementChoices" :key="c.id" :value="c.id">{{ c.label }}</option>
                  </select>
                  <div class="shell-quick-grid">
                    <label>名称 <input v-model="quickEl.name" :disabled="docBusy" /></label>
                    <label>X <input v-model="quickEl.x" :disabled="docBusy" @keydown.enter="applyQuickEl" /></label>
                    <label>Y <input v-model="quickEl.y" :disabled="docBusy" @keydown.enter="applyQuickEl" /></label>
                    <label>宽 <input v-model="quickEl.w" :disabled="docBusy" @keydown.enter="applyQuickEl" /></label>
                    <label>高 <input v-model="quickEl.h" :disabled="docBusy" @keydown.enter="applyQuickEl" /></label>
                    <label>旋转 <input v-model="quickEl.rotation" :disabled="docBusy" @keydown.enter="applyQuickEl" /></label>
                    <label>透明度% <input v-model="quickEl.alpha" :disabled="docBusy" @keydown.enter="applyQuickEl" /></label>
                    <label>缩放X <input v-model="quickEl.scaleX" :disabled="docBusy" @keydown.enter="applyQuickEl" /></label>
                    <label>缩放Y <input v-model="quickEl.scaleY" :disabled="docBusy" @keydown.enter="applyQuickEl" /></label>
                  </div>
                  <div class="shell-quick-flags">
                    <label>
                      <input
                        type="checkbox"
                        :checked="quickEl.visible !== 'false'"
                        :disabled="docBusy"
                        @change="quickFlag('visible', ($event.target as HTMLInputElement).checked)"
                      />
                      可见
                    </label>
                    <label>
                      <input
                        type="checkbox"
                        :checked="quickEl.touchable !== 'false'"
                        :disabled="docBusy"
                        @change="quickFlag('touchable', ($event.target as HTMLInputElement).checked)"
                      />
                      可触摸
                    </label>
                    <label>
                      <input
                        type="checkbox"
                        :checked="quickEl.grayded === 'true'"
                        :disabled="docBusy"
                        @change="quickFlag('grayded', ($event.target as HTMLInputElement).checked)"
                      />
                      变灰
                    </label>
                  </div>
                  <div class="shell-quick-actions">
                    <button :disabled="docBusy" @click="applyQuickEl">应用（可撤销）</button>
                    <button :disabled="docBusy" @click="resetQuickDraft()">还原</button>
                  </div>
                </template>
                <div v-else class="shell-inspector-empty">
                  在舞台上点一个元件（或点层级面板里的一项）就能编辑它的属性
                </div>
                <div v-if="!docSelected && quickElementChoices.length" class="shell-quick-pickrow">
                  <select
                    class="shell-quick-pick"
                    :disabled="docBusy"
                    @change="quickPickElement(($event.target as HTMLSelectElement).value)"
                  >
                    <option value="">选择一个元件…</option>
                    <option v-for="c in quickElementChoices" :key="c.id" :value="c.id">{{ c.label }}</option>
                  </select>
                </div>
                <div v-if="quickNotice" class="shell-quick-notice">{{ quickNotice }}</div>
              </div>
              <div v-if="basicProps" class="shell-official-panel shell-basic-props">
                <Stage
                  ref="basicPropsStage"
                  :comp="basicProps"
                  :project="project"
                  :branch="activeBranch"
                  pkg="Builder"
                  :selected-ids="[]"
                  :transparent="true"
                />
              </div>
              <div v-if="basicProps" class="shell-official-actions">
                <button :disabled="docBusy" @click="saveBasicProps">应用基本属性</button>
                <button @click="prefillBasicProps">还原</button>
              </div>
              <div v-if="typePanel" class="shell-official-panel shell-type-panel">
                <Stage
                  ref="typePanelStage"
                  :comp="typePanel"
                  :project="project"
                  :branch="activeBranch"
                  pkg="Builder"
                  :selected-ids="[]"
                  :transparent="true"
                  :pages="typePanelPages"
                  @hit="onTypePanelHit"
                  @rendered="onTypePanelRendered"
                  @edit-text="onTypePanelEditText"
                />
              </div>
              <div v-if="typePanel" class="shell-official-actions">
                <button :disabled="docBusy" @click="saveTypePanel">应用类型属性</button>
                <button @click="prefillTypePanel()">还原</button>
                <button :disabled="docBusy || !doc" @click="openComponentProps()">
                  组件属性…
                </button>
                <button
                  v-if="docSelected && docSelected.kind === 'image'"
                  :disabled="docBusy"
                  @click="openImageEditorForSelected()"
                >
                  图片编辑…
                </button>
              </div>
              <details class="shell-more">
                <summary>更多属性</summary>
                <div v-if="docSelected" class="shell-attrs">
                  <label v-for="[k, v] in docSelectedAttrs" :key="k" class="shell-attr">
                    <span>{{ k }}</span>
                    <input v-model="docDraft[k]" :placeholder="v" :disabled="docBusy" />
                  </label>
                  <div class="shell-savebar">
                    <button :disabled="!docDirty.length || docBusy" @click="saveDocProps">
                      保存属性{{ docDirty.length ? ` (${docDirty.length})` : '' }}
                    </button>
                    <button :disabled="!docDirty.length" @click="revertDocDraft">还原</button>
                  </div>
                </div>
                <div v-else class="shell-inspector-empty">选一个元件，或从 Library 拖资源进来</div>
              </details>
              <div class="shell-inspector-section">层级</div>
              <div v-if="hierarchyComp" class="shell-official-panel shell-hierarchy-official">
                <Stage
                  ref="hierarchyStage"
                  :comp="hierarchyComp"
                  :project="project"
                  :branch="activeBranch"
                  pkg="Builder"
                  :selected-ids="[]"
                  :transparent="true"
                  :list-scroll="true"
                  :tree-selected="hierarchySelectedIndex"
                  @hit="onHierarchyHit"
                />
              </div>
              <div v-else class="shell-hierarchy">
                <div
                  v-for="e in hierarchyElements"
                  :key="e.id + ':' + e.depth"
                  class="shell-hier-row"
                  :class="{ active: docSelectedIds.includes(e.id) }"
                  :style="{ paddingLeft: `${8 + Math.max(0, e.depth - 1) * 12}px` }"
                  @click="onDocSelect({ id: e.id, additive: $event.shiftKey })"
                  @dblclick="e.kind === 'component' && e.depth === 1 && enterDocChild(e)"
                >
                  <span class="kind">{{ e.kind }}</span>
                  <span class="name">{{ e.name }}</span>
                </div>
              </div>
              <div class="shell-inspector-section">关系/齿轮</div>
              <div class="shell-node-editor">
                <div v-for="(n, ni) in docNodeChildren" :key="n.kind + ':' + n.index" class="shell-node-block">
                  <div class="shell-node-head">
                    <span>{{ n.kind }}</span>
                    <button @click="removeDocNode(ni)">×</button>
                  </div>
                  <label v-for="[k, v] in Object.entries(n.attrs)" :key="k" class="shell-node-attr">
                    <span>{{ k }}</span>
                    <input v-model="docNodeDraft[ni][k]" :placeholder="v" />
                  </label>
                  <div class="shell-node-actions">
                    <button @click="saveDocNode(ni)">保存 {{ n.kind }}</button>
                  </div>
                </div>
                <div class="shell-node-actions">
                  <select v-model="docNewNodeKind">
                    <option value="relation">relation</option>
                    <option value="gearDisplay">gearDisplay</option>
                    <option value="gearXY">gearXY</option>
                    <option value="gearSize">gearSize</option>
                    <option value="gearColor">gearColor</option>
                    <option value="gearLook">gearLook</option>
                    <option value="gearText">gearText</option>
                    <option value="gearIcon">gearIcon</option>
                  </select>
                  <button :disabled="!docSelected" @click="addDocNode">添加</button>
                </div>
              </div>
              <template v-if="doc.controllers.length">
                <div class="shell-inspector-section">控制器</div>
                <div v-for="c in doc.controllers" :key="c.name" class="shell-controller">
                  <span class="name">{{ c.name }}</span>
                  <div class="shell-pages">
                    <button
                      v-for="p in docPageOptions(c)"
                      :key="p.id"
                      class="shell-page-btn"
                      :class="{ on: docCurrentPage(c) === p.id }"
                      @click="setDocPage(c, p.id)"
                    >{{ p.name }}</button>
                  </div>
                  <div class="shell-controller-actions">
                    <button @click="renameDocController(c)">改名</button>
                    <button @click="editDocControllerPages(c)">页</button>
                    <button @click="removeDocController(c)">删除</button>
                  </div>
                </div>
              </template>
              <div class="shell-node-actions">
                <button :disabled="!doc || docBusy" @click="addDocController">+ 控制器</button>
              </div>
              <div class="shell-inspector-section">关键帧时间轴</div>
              <div class="shell-keyframe-editor">
                <div class="shell-timeline-toolbar">
                  <select v-model.number="timelineIndex" :disabled="!docTransitions.length">
                    <option v-for="(t, ti) in docTransitions" :key="ti" :value="ti">
                      {{ t.name || 'transition' }}
                    </option>
                  </select>
                  <button :disabled="!currentTransition" @click="addTimelineKeyframe">+帧</button>
                  <button :disabled="timelineKeyIndex < 0" @click="removeTimelineKeyframe">删帧</button>
                  <button :disabled="!currentTransition" @click="playTimeline">播放</button>
                  <button @click="stopTimeline">停止</button>
                  <button :disabled="!docTransitionsDirty" @click="saveDocTransitions">保存</button>
                </div>
                <div
                  v-if="currentTransition"
                  class="shell-timeline-ruler"
                  @pointerdown="startTimelineScrub"
                >
                  <div
                    v-for="tick in timelineTicks"
                    :key="tick.frame"
                    class="shell-timeline-tick"
                    :style="{ left: tick.left + '%' }"
                  >{{ tick.frame }}</div>
                  <div class="shell-playhead" :style="{ left: playheadPct + '%' }"></div>
                </div>
                <div v-if="currentTransition" class="shell-timeline-track">
                  <div
                    v-for="(it, ti) in currentTransition.items"
                    :key="ti"
                    class="shell-keyframe"
                    :class="{ active: timelineKeyIndex === ti }"
                    :style="keyframeStyle(it)"
                    @pointerdown.stop="startKeyframeDrag($event, 'move', ti)"
                  >
                    <span>{{ it.type || '?' }}</span>
                    <div
                      class="shell-keyframe-resize"
                      @pointerdown.stop="startKeyframeDrag($event, 'resize', ti)"
                    ></div>
                  </div>
                  <div class="shell-playhead" :style="{ left: playheadPct + '%' }"></div>
                </div>
                <div v-if="currentTransition" class="shell-timeline-meta">
                  frame {{ timelinePlayhead }} / {{ timelineFrames }} · fps {{ timelineFps }}
                </div>
                <div v-else class="shell-inspector-empty">没有过渡；在下方添加</div>
              </div>
              <div class="shell-inspector-section">动效编辑</div>
              <div class="shell-transition-editor">
                <div v-for="(t, ti) in docTransitions" :key="ti" class="shell-transition-block">
                  <div class="shell-transition-head">
                    <input v-model="t.name" placeholder="name" />
                    <label><input v-model="t.autoPlay" type="checkbox" /> auto</label>
                    <button @click="docTransitions.splice(ti, 1)">×</button>
                  </div>
                  <div v-for="(it, ii) in t.items" :key="ii" class="shell-transition-item">
                    <input v-model="it.time" placeholder="time" title="time" />
                    <input v-model="it.type" placeholder="type" title="type" />
                    <input v-model="it.target" placeholder="target" title="target" />
                    <input v-model="it.value" placeholder="value" title="value" />
                    <input v-model="it.duration" placeholder="duration" title="duration" />
                    <button @click="t.items.splice(ii, 1)">×</button>
                  </div>
                  <div class="shell-transition-actions">
                    <button @click="t.items.push({ time: '0', type: 'XY', target: '', value: '' })">+ 项</button>
                    <button @click="docStage?.playTransition?.(t)">播放</button>
                  </div>
                </div>
                <div class="shell-transition-actions">
                  <button @click="docTransitions.push({ name: `transition${docTransitions.length + 1}`, items: [] })">
                    + 过渡
                  </button>
                  <button :disabled="docBusy" @click="saveDocTransitions">保存动效</button>
                  <button @click="revertDocTransitions">还原</button>
                  <button @click="docStage?.stopTransition?.()">停止</button>
                </div>
              </div>
              <div v-if="docNotice" class="shell-inspector-notice">{{ docNotice }}</div>
              <div v-if="docError" class="shell-inspector-error">{{ docError }}</div>
            </aside>
          </div>
        </div>
    <div
      v-if="floatingTab && floatingIndex >= 0"
      class="shell-floating-doc"
      :style="{
        left: (floatingTab.floating?.x ?? 0) + 'px',
        top: (floatingTab.floating?.y ?? 0) + 'px',
        width: (floatingTab.floating?.w ?? 480) + 'px',
        height: (floatingTab.floating?.h ?? 360) + 'px',
      }"
    >
      <div class="shell-floating-head" @pointerdown.stop.prevent="beginFloatingDrag">
        <span>{{ floatingTab.name }} · 浮动</span>
        <span class="shell-floating-actions">
          <button @click.stop="dockFloating">停靠</button>
          <button @click.stop="closeFloating">×</button>
        </span>
      </div>
      <div
        class="shell-floating-body"
        @pointerdown.capture="focusFloating"
        @contextmenu.prevent="docMenuOpen"
      >
        <Stage
          v-if="activeDoc === floatingIndex"
          ref="docStage"
          :comp="floatingTab.comp"
          :project="project"
          :branch="activeBranch"
          :pkg="floatingTab.comp.package"
          :zoom="viewZoom"
          :pages="docPages"
          :selected-ids="docSelectedIds"
          :transparent="true"
          :show-grid="showGrid"
          :snap-to-grid="snapToGrid"
          :grid-size="gridSize"
          :grid-color="gridColor"
                      :polygon-edit="graphEdit"
          @select="onDocSelect"
          @marquee="onDocMarquee"
          @move="onDocMove"
          @resize="onDocResize"
          @resize-many="onDocResizeMany"
                      @polygon-enter="onDocPolygonEnter"
                      @polygon-exit="onDocPolygonExit"
                      @polygon-vertex="onDocPolygonVertex"
                      @polygon-points="onDocPolygonPoints"
                      @polygon-distances="onDocPolygonDistances"
          @enter="onDocEnter"
        />
        <div v-if="graphEdit && vertexBar" class="shell-vertex-bar">
          <Stage
            :comp="vertexBar"
            :project="project"
            :branch="activeBranch"
            pkg="Builder"
            :selected-ids="[]"
            :transparent="true"
          />
        </div>
        <Stage
          v-else
          :comp="floatingTab.comp"
          :project="project"
          :branch="activeBranch"
          :pkg="floatingTab.comp.package"
          :selected-ids="[]"
          :transparent="true"
        />
      </div>
    </div>
    <div
      v-if="popup && popupComp"
      class="shell-popup"
      :style="{ left: popup.x + 'px', top: popup.y + 'px' }"
    >
      <Stage
        ref="popupStage"
        :comp="popupComp"
        :project="project"
        :branch="activeBranch"
        pkg="Basic"
        :selected-ids="[]"
        :transparent="true"
        :list-scroll="true"
        @hit="onPopupHit"
      />
    </div>
    <div
      v-if="recentPopup && recentPopupComp"
      class="shell-popup shell-recent-popup"
      :style="{ left: recentPopup.x + 'px', top: recentPopup.y + 'px' }"
    >
      <Stage
        ref="recentPopupStage"
        :comp="recentPopupComp"
        :project="project"
        :branch="activeBranch"
        pkg="Basic"
        :selected-ids="[]"
        :transparent="true"
        :list-scroll="true"
        @hit="onRecentPopupHit"
      />
    </div>
    <div
      v-if="comboPopup && comboPopupComp"
      class="shell-popup shell-combo-popup"
      :style="{ left: comboPopupPos.x + 'px', top: comboPopupPos.y + 'px' }"
    >
      <Stage
        ref="comboPopupStage"
        :comp="comboPopupComp"
        :project="project"
        :branch="activeBranch"
        pkg="Basic"
        :selected-ids="[]"
        :transparent="true"
        :list-scroll="true"
        @hit="onComboPopupHit"
      />
    </div>
    <div v-if="libraryAction" class="shell-modal" @pointerdown.self="libraryAction = null">
      <div class="shell-resource-action" @pointerdown.stop>
        <div class="shell-json-head">
          <span>
            {{ libraryAction.mode === 'rename' ? '重命名资源' : libraryAction.mode === 'renameFolder' ? '重命名文件夹' : libraryAction.mode === 'move' ? '移动资源' : libraryAction.mode === 'folder' ? '新建文件夹' : '复制资源' }}
            · {{ libraryAction.row.resource?.name ?? libraryAction.row.packageName ?? libraryAction.row.folder?.path ?? libraryAction.row.title }}
          </span>
          <button class="shell-doc-close" @click="libraryAction = null">×</button>
        </div>
        <div class="shell-resource-action-body">
          <label>
            {{ libraryAction.mode === 'move' ? '包内路径' : libraryAction.mode === 'folder' || libraryAction.mode === 'renameFolder' ? '文件夹名' : '资源名' }}
            <input
              v-model="libraryAction.value"
              :placeholder="libraryAction.mode === 'move' ? '/Folder/' : libraryAction.mode === 'folder' ? 'NewFolder' : 'name'"
              @keydown.enter="submitLibraryAction"
            />
          </label>
          <div class="shell-resource-action-actions">
            <span class="shell-json-error">{{ libraryActionError }}</span>
            <button :disabled="libraryActionBusy" @click="submitLibraryAction">确定</button>
          </div>
        </div>
      </div>
    </div>
    <div v-if="libraryMenu" class="shell-context-overlay" @pointerdown.self="libraryMenu = null">
      <div
        class="shell-context-menu"
        :style="{ left: `${libraryMenu.x}px`, top: `${libraryMenu.y}px` }"
        @pointerdown.stop
      >
        <template v-if="libraryMenuRow()?.resource">
          <button
            v-if="['component', 'movieclip'].includes(libraryMenuRow()?.resource?.kind ?? '')"
            @click="libraryMenuAction('open')"
          >
            Open
          </button>
          <button
            v-if="libraryMenuRow()?.resource?.kind === 'movieclip'"
            @click="libraryMenuAction('editMovieClip')"
          >
            Edit MovieClip...
          </button>
          <button
            v-if="libraryMenuRow()?.resource?.kind === 'font'"
            @click="libraryMenuAction('editFont')"
          >
            Edit Font...
          </button>
          <button
            v-if="libraryMenuRow()?.resource?.kind === 'image'"
            @click="libraryMenuAction('imageEditor')"
          >
            Image Editor...
          </button>
          <button
            v-if="activeBranch && !libraryMenuRow()?.resource?.branchOwned"
            @click="libraryMenuAction('copyToBranch')"
          >
            Copy to Branch
          </button>
          <button
            :disabled="libraryMenuRow()?.resource?.branchOwned"
            @click="libraryMenuAction('rename')"
          >Rename</button>
          <button
            :disabled="libraryMenuRow()?.resource?.branchOwned"
            @click="libraryMenuAction('move')"
          >Move To...</button>
          <button
            :disabled="libraryMenuRow()?.resource?.branchOwned"
            @click="libraryMenuAction('copy')"
          >Duplicate</button>
          <button @click="libraryMenuAction('copyForPaste')">Copy</button>
          <button
            :disabled="!libraryClipboard.length"
            @click="libraryMenuAction('pasteAll')"
          >
            Paste All
          </button>
          <button
            :disabled="libraryMenuRow()?.resource?.branchOwned"
            @click="libraryMenuAction('delete')"
          >Delete</button>
          <div class="shell-context-sep" />
          <button @click="libraryMenuAction('openDefault')">Open with Default</button>
          <button
            v-if="libraryMenuRow()?.resource?.kind === 'component'"
            @click="libraryMenuAction('componentProps')"
          >
            Component Properties...
          </button>
          <button @click="libraryMenuAction('copyUrl')">Copy URL</button>
          <button @click="libraryMenuAction('copyName')">Copy Name</button>
          <button @click="libraryMenuAction('toggleExported')">
            {{ libraryMenuRow()?.resource?.exported ? 'Set Not Exported' : 'Set Exported' }}
          </button>
          <button @click="libraryMenuAction('update')">Update Resource...</button>
          <button @click="libraryMenuAction('reveal')">Reveal in Explorer</button>
          <div class="shell-context-sep" />
          <button @click="libraryMenuAction('toggleFavorite')">
            {{ isFavorite(libraryMenuRow()?.resource) ? 'Remove From Favorites' : 'Add To Favorites' }}
          </button>
        </template>
        <template v-else-if="libraryMenuRow()?.folder">
          <button @click="libraryMenuAction('newFolder')">Create Folder...</button>
          <button
            :disabled="!libraryClipboard.length"
            @click="libraryMenuAction('pasteAll')"
          >
            Paste All
          </button>
          <button @click="libraryMenuAction('renameFolder')">Rename Folder...</button>
          <button @click="libraryMenuAction('duplicateFolder')">Duplicate Folder</button>
          <button @click="libraryMenuAction('deleteFolder')">Delete Folder...</button>
          <div class="shell-context-sep" />
          <button @click="libraryMenuAction('copyName')">Copy Name</button>
          <button @click="libraryMenuAction('reveal')">Reveal in Explorer</button>
        </template>
        <template v-else-if="libraryMenuRow()?.packageName">
          <button @click="libraryMenuAction('newFolder')">Create Folder...</button>
          <button
            :disabled="!libraryClipboard.length"
            @click="libraryMenuAction('pasteAll')"
          >
            Paste All
          </button>
          <button @click="libraryMenuAction('branchPackage')">Create Branch...</button>
          <button @click="libraryMenuAction('packageSettings')">Package Settings...</button>
          <button @click="libraryMenuAction('removePackage')">Remove Package...</button>
          <div class="shell-context-sep" />
          <button @click="libraryMenuAction('copyName')">Copy Name</button>
          <button @click="libraryMenuAction('reveal')">Reveal in Explorer</button>
        </template>
        <div class="shell-context-sep" />
        <button @click="libraryMenuAction('locate')">Locate Current Document</button>
        <button @click="libraryMenuAction('editGroups')">Edit Groups...</button>
      </div>
    </div>
    <div v-if="libraryUpdate" class="shell-modal" @pointerdown.self="closeLibraryUpdate">
      <div class="shell-resource-action" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Update Resource · {{ libraryUpdate.row.resource?.name }}</span>
          <button class="shell-doc-close" @click="closeLibraryUpdate">×</button>
        </div>
        <div class="shell-resource-action-body">
          <label>
            服务器源路径
            <input v-model="libraryUpdate.source" placeholder="D:/art/new.png" />
          </label>
          <div class="shell-update-file">
            <button @click="updateFileInput?.click()">选择文件...</button>
            <span>{{ libraryUpdate.fileName || '未选择' }}</span>
            <input
              ref="updateFileInput"
              class="shell-hidden-file"
              type="file"
              @change="onUpdateFilePicked"
            />
          </div>
          <div class="shell-resource-action-actions">
            <span class="shell-json-error">{{ libraryUpdate.error }}</span>
            <button :disabled="libraryUpdate.busy" @click="submitLibraryUpdate">Update</button>
          </div>
        </div>
      </div>
    </div>
    <div v-if="packageSettings" class="shell-modal" @pointerdown.self="closePackageSettings">
      <div class="shell-package-settings" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Package Settings · {{ packageSettings.package }}</span>
          <button class="shell-doc-close" @click="closePackageSettings">×</button>
        </div>
        <div class="shell-package-meta">
          <div>ID <code>{{ packageSettings.id }}</code></div>
          <div>目录 <code>{{ packageSettings.dir }}</code></div>
          <div>资源 {{ packageSettings.resources }} · 导出 {{ packageSettings.exported }}</div>
        </div>
        <div class="shell-package-body">
          <label>
            JPEG 质量（package.xml jpegQuality）
            <input
              v-model="packageSettings.jpegQuality"
              type="number"
              min="0"
              max="100"
              placeholder="留空 = 继承全局"
            />
          </label>
          <label>
            Compress PNG（package.xml compressPNG）
            <select v-model="packageSettings.compressPng">
              <option value="inherit">继承全局</option>
              <option value="true">true</option>
              <option value="false">false</option>
            </select>
          </label>
          <p class="shell-package-hint">
            这两个属性写回 package.xml 根节点；发布器目前仍使用全局 Publish.json 的图集/压缩参数。
          </p>
        </div>
        <div class="shell-json-actions">
          <span class="shell-json-error">{{ packageSettings.error }}</span>
          <button :disabled="packageSettings.busy" @click="savePackageSettings">保存</button>
        </div>
      </div>
    </div>
    <div v-if="groupsOpen" class="shell-modal" @pointerdown.self="closeGroupsEditor">
      <div class="shell-groups" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Edit Groups</span>
          <button class="shell-doc-close" @click="closeGroupsEditor">×</button>
        </div>
        <div class="shell-groups-body">
          <aside class="shell-groups-list">
            <button
              v-for="(g, i) in groupsDraft"
              :key="g.name"
              :class="{ active: groupsActive === i }"
              @click="groupsActive = i"
            >
              {{ g.name }} ({{ g.packages.length }})
            </button>
            <div class="shell-groups-new">
              <input v-model="groupsNewName" placeholder="New Group" @keydown.enter="addGroupDraft" />
              <button @click="addGroupDraft">+</button>
            </div>
            <button :disabled="!groupsDraft.length" @click="removeGroupDraft">删除当前分组</button>
          </aside>
          <section class="shell-groups-packages">
            <div v-if="groupsDraft[groupsActive]">
              <label v-for="p in libraryPackages" :key="p">
                <input
                  type="checkbox"
                  :checked="groupsDraft[groupsActive].packages.includes(p)"
                  @change="toggleGroupDraftPackage(p)"
                />
                {{ p }}
              </label>
            </div>
            <div v-else class="shell-groups-empty">还没有分组</div>
          </section>
        </div>
        <div class="shell-json-actions">
          <span class="shell-json-error">{{ groupsError }}</span>
          <button @click="saveGroupsEditor">保存</button>
        </div>
      </div>
    </div>
    <div v-if="branchManagerOpen" class="shell-modal" @pointerdown.self="closeBranchManager">
      <div class="shell-branchmanager" @pointerdown.stop>
        <div class="shell-json-head">
          <span>分支（Branch）</span>
          <button class="shell-doc-close" @click="closeBranchManager">×</button>
        </div>
        <div class="shell-branchmanager-body">
          <button
            class="shell-branch-choice"
            :class="{ active: !activeBranch }"
            :disabled="branchBusy"
            @click="setActiveBranch('')"
          >
            主干（main）
          </button>
          <button
            v-for="name in branchList"
            :key="name"
            class="shell-branch-choice"
            :class="{ active: activeBranch === name }"
            :disabled="branchBusy"
            @click="setActiveBranch(name)"
          >
            {{ name }}
            <span v-if="activeBranch === name" class="shell-branch-current">当前</span>
          </button>
          <p v-if="branchManagerError" class="shell-branchpackage-error">{{ branchManagerError }}</p>
          <p class="shell-branchpackage-hint">
            分支只放与主干有差别的内容。资源库右键包 → <code>Create Branch...</code>
            建分支包；资源右键 <code>Copy to Branch</code> 后，在分支里打开/保存只写
            <code>assets_&lt;branch&gt;</code>，主干字节不动。
          </p>
        </div>
        <div class="shell-json-actions">
          <button :disabled="branchBusy" @click="createBranchFromManager">新建分支</button>
          <button @click="closeBranchManager">关闭</button>
        </div>
      </div>
    </div>
    <div v-if="branchPackage" class="shell-modal" @pointerdown.self="closeBranchPackage">
      <div class="shell-branchpackage" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Create Branch · {{ branchPackage.packageName }}</span>
          <button class="shell-doc-close" @click="closeBranchPackage">×</button>
        </div>
        <div class="shell-branchpackage-body">
          <p class="shell-branchpackage-hint">
            官方分支只放与主干有差别的内容；这里创建的是空的
            <code>package_branch.xml</code>，不复制主干资源。
          </p>
          <label>
            分支
            <select v-model="branchPackage.branch">
              <option value="">（选择分支）</option>
              <option
                v-for="name in branchPackage.branches"
                :key="name"
                :value="name"
                :disabled="branchPackageExisting(name)"
              >
                {{ name }}{{ branchPackageExisting(name) ? '（已存在）' : '' }}
              </option>
            </select>
          </label>
          <label>
            或新建分支名
            <input
              v-model="branchPackageNewName"
              placeholder="dev（留空则用上面的分支）"
              spellcheck="false"
            />
          </label>
          <div v-if="branchPackage.existing.length" class="shell-branchpackage-list">
            <div class="shell-branchpackage-title">已有分支副本</div>
            <div v-for="b in branchPackage.existing" :key="b.branch" class="shell-branchpackage-row">
              <span>{{ b.branch }}</span>
              <span>{{ b.resources }} 个资源</span>
              <span class="shell-branchpackage-file">{{ b.file }}</span>
            </div>
          </div>
          <p v-if="branchPackage.error" class="shell-branchpackage-error">{{ branchPackage.error }}</p>
          <p v-if="branchPackage.notice" class="shell-branchpackage-notice">{{ branchPackage.notice }}</p>
        </div>
        <div class="shell-json-actions">
          <button @click="closeBranchPackage">取消</button>
          <button :disabled="branchPackage.busy" @click="createBranchPackage">创建</button>
        </div>
      </div>
    </div>
    <div v-if="fontEditor" class="shell-modal" @pointerdown.self="closeFontEditor">
      <div class="shell-dialog shell-fonteditor" :style="dialogStyle('fontEditor')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('fontEditor', $event)" />
        <Stage
          v-if="fontEditorView"
          ref="fontEditorStage"
          :comp="fontEditorView"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onFontEditorHit"
          @rendered="onFontEditorRendered"
        />
        <div class="shell-fonteditor-rows">
          <div
            v-for="(g, i) in fontEditor.glyphs"
            :key="g.uid"
            class="shell-fonteditor-row"
            :class="{ sel: fontEditor.selected === i }"
            @pointerdown="fontEditorPick(i)"
          >
            <span class="fe-res" :title="g.img">{{ fontGlyphImageName(g) }}</span>
            <input
              class="fe-char"
              :value="g.ch"
              maxlength="2"
              spellcheck="false"
              @input="onFontGlyphField(i, 'ch', $event)"
            />
            <input
              class="fe-xoffset"
              :value="g.xoffset"
              spellcheck="false"
              @input="onFontGlyphField(i, 'xoffset', $event)"
            />
            <input
              class="fe-yoffset"
              :value="g.yoffset"
              spellcheck="false"
              @input="onFontGlyphField(i, 'yoffset', $event)"
            />
            <input
              class="fe-xadvance"
              :value="g.xadvance"
              spellcheck="false"
              @input="onFontGlyphField(i, 'xadvance', $event)"
            />
          </div>
          <div v-if="!fontEditor.glyphs.length" class="shell-fonteditor-empty">
            从资源库把图片拖进来添加字符
          </div>
        </div>
        <div class="shell-fonteditor-add">
          <select v-model="fontEditorAddImage">
            <option value="">选择图片资源…</option>
            <option v-for="(name, id) in fontEditor.imageNames" :key="id" :value="id">
              {{ name }}
            </option>
          </select>
          <button :disabled="!fontEditorAddImage" @click="fontEditorAddFromPicker">
            添加字符
          </button>
        </div>
        <img
          v-if="fontEditorPreviewUrl"
          class="shell-fonteditor-preview"
          :src="fontEditorPreviewUrl"
          alt=""
        />
        <div v-if="fontEditor.error" class="shell-modal-error">{{ fontEditor.error }}</div>
      </div>
    </div>
    <div v-if="imageEditor" class="shell-modal" @pointerdown.self="closeImageEditor">
      <div class="shell-image-editor" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Image Editor · {{ imageEditor.name }}</span>
          <button class="shell-doc-close" @click="closeImageEditor">×</button>
        </div>
        <div class="shell-image-editor-body">
          <div class="shell-image-editor-stage">
            <div
              class="shell-image-editor-box"
              :style="{ width: `${imageEditorView?.w ?? 0}px`, height: `${imageEditorView?.h ?? 0}px` }"
            >
              <img :src="imageEditor.url" alt="" @load="onImageEditorLoaded" />
              <template v-if="imageEditorDraft.mode === '9grid' && imageEditorView">
                <div
                  class="shell-img-margin"
                  :style="{ left: '0px', top: '0px', width: `${imageEditorView.w}px`, height: `${imageEditorView.top}px` }"
                />
                <div
                  class="shell-img-margin"
                  :style="{ left: '0px', top: `${imageEditorView.bottom}px`, width: `${imageEditorView.w}px`, height: `${Math.max(0, imageEditorView.h - imageEditorView.bottom)}px` }"
                />
                <div
                  class="shell-img-margin"
                  :style="{ left: '0px', top: `${imageEditorView.top}px`, width: `${imageEditorView.left}px`, height: `${Math.max(0, imageEditorView.bottom - imageEditorView.top)}px` }"
                />
                <div
                  class="shell-img-margin"
                  :style="{ left: `${imageEditorView.right}px`, top: `${imageEditorView.top}px`, width: `${Math.max(0, imageEditorView.w - imageEditorView.right)}px`, height: `${Math.max(0, imageEditorView.bottom - imageEditorView.top)}px` }"
                />
                <div
                  class="shell-img-rect"
                  :style="{ left: `${imageEditorView.left}px`, top: `${imageEditorView.top}px`, width: `${Math.max(0, imageEditorView.right - imageEditorView.left)}px`, height: `${Math.max(0, imageEditorView.bottom - imageEditorView.top)}px` }"
                />
                <div
                  class="shell-img-line v"
                  :style="{ left: `${imageEditorView.left}px` }"
                  @pointerdown="imageEditorLineDown('x', $event)"
                />
                <div
                  class="shell-img-line v"
                  :style="{ left: `${imageEditorView.right}px` }"
                  @pointerdown="imageEditorLineDown('w', $event)"
                />
                <div
                  class="shell-img-line h"
                  :style="{ top: `${imageEditorView.top}px` }"
                  @pointerdown="imageEditorLineDown('y', $event)"
                />
                <div
                  class="shell-img-line h"
                  :style="{ top: `${imageEditorView.bottom}px` }"
                  @pointerdown="imageEditorLineDown('h', $event)"
                />
              </template>
            </div>
            <p class="shell-image-editor-hint">
              {{ imageEditor.width || '?' }} × {{ imageEditor.height || '?' }} 像素 ·
              {{ imageEditorDraft.mode === '9grid' ? '拖虚线调整九宫格' : '切到“九宫格”后可拖线' }}
            </p>
          </div>
          <div class="shell-image-editor-side">
            <label class="shell-image-editor-row">
              <span>缩放方式</span>
              <select
                :value="imageEditorDraft.mode"
                :disabled="imageEditor.busy"
                @change="setImageEditorMode(($event.target as HTMLSelectElement).value)"
              >
                <option value="normal">正常</option>
                <option value="9grid">九宫格</option>
                <option value="tile">平铺</option>
              </select>
            </label>
            <div class="shell-quick-grid">
              <label>X <input v-model="imageEditorDraft.x" :disabled="imageEditorDraft.mode !== '9grid'" /></label>
              <label>Y <input v-model="imageEditorDraft.y" :disabled="imageEditorDraft.mode !== '9grid'" /></label>
              <label>宽 <input v-model="imageEditorDraft.w" :disabled="imageEditorDraft.mode !== '9grid'" /></label>
              <label>高 <input v-model="imageEditorDraft.h" :disabled="imageEditorDraft.mode !== '9grid'" /></label>
            </div>
            <div v-if="imageEditorDraft.mode === '9grid'" class="shell-image-editor-stretch">
              <div class="shell-image-editor-stretch-label">拉伸预览</div>
              <div
                v-if="imageEditorPreviewStyle"
                class="shell-image-editor-preview"
                :style="imageEditorPreviewStyle"
              />
              <div v-else class="shell-image-editor-hint">填好 X/Y/宽/高 就能看到拉伸效果</div>
            </div>
            <div v-else-if="imageEditorDraft.mode === 'tile'" class="shell-image-editor-hint">
              平铺：发布时把这张图当瓦片重复铺满元件。
            </div>
            <div class="shell-image-editor-hint">
              写的是 package.xml 里图片资源的 scale / scale9grid，对所有引用它的元件生效。
            </div>
          </div>
        </div>
        <div class="shell-json-actions">
          <span class="shell-json-error">{{ imageEditor.error }}</span>
          <button :disabled="imageEditor.busy" @click="clearImageEditorScale9">清除九宫格</button>
          <button :disabled="imageEditor.busy" @click="closeImageEditor">取消</button>
          <button class="shell-json-save" :disabled="imageEditor.busy" @click="applyImageEditor">
            {{ imageEditor.busy ? '保存中…' : '确定' }}
          </button>
        </div>
      </div>
    </div>
    <div v-if="componentPropsOpen" class="shell-modal" @pointerdown.self="closeComponentProps">
      <div class="shell-component-props" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Component Properties</span>
          <button class="shell-doc-close" @click="closeComponentProps">×</button>
        </div>
        <div class="shell-component-props-body">
          <p class="shell-component-props-hint">
            这些是组件定义根上的属性（对所有实例生效）。
          </p>
          <label v-for="f in COMPONENT_PROP_FIELDS" :key="f.key" class="shell-component-prop">
            <span>{{ f.label }}</span>
            <select
              v-if="f.kind === 'child'"
              v-model="componentPropsDraft[f.key]"
              :disabled="componentPropsBusy"
            >
              <option value="">（无）</option>
              <option v-for="c in componentChildChoices" :key="c.id" :value="c.id">
                {{ c.label }}
              </option>
            </select>
            <input
              v-else-if="f.kind === 'bool'"
              type="checkbox"
              :checked="componentPropsDraft[f.key] === 'true'"
              :disabled="componentPropsBusy"
              @change="setComponentPropBool(f.key, $event)"
            />
            <input
              v-else
              v-model="componentPropsDraft[f.key]"
              :disabled="componentPropsBusy"
              placeholder="（空）"
            />
          </label>
        </div>
        <div class="shell-json-actions">
          <span class="shell-json-error">{{ componentPropsError }}</span>
          <button :disabled="componentPropsBusy" @click="closeComponentProps">取消</button>
          <button
            class="shell-json-save"
            :disabled="componentPropsBusy"
            @click="saveComponentProps"
          >
            确定
          </button>
        </div>
      </div>
    </div>
    <div v-if="filterOpen" class="shell-modal" @pointerdown.self="filterOpen = false">
      <div class="shell-filter">
        <div class="shell-json-head">
          <span>Filter Library</span>
          <button class="shell-doc-close" @click="filterOpen = false">×</button>
        </div>
        <input
          v-model="filterText"
          class="shell-filter-input"
          placeholder="resource name..."
          @keydown.enter="applyLibraryFilter"
        />
        <div class="shell-filter-actions">
          <button @click="clearLibraryFilter">Clear</button>
          <button class="shell-json-save" @click="applyLibraryFilter">Apply</button>
        </div>
      </div>
    </div>
    <div v-if="publishSettingsOpen" class="shell-modal" @pointerdown.self="closePublishSettings">
      <div class="shell-publish-settings" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Publish Settings</span>
          <button class="shell-doc-close" @click="closePublishSettings">×</button>
        </div>
        <div class="shell-publish-body">
          <label>输出目录 <input v-model="publishForm.path" /></label>
          <label>扩展名 <input v-model="publishForm.fileExtension" /></label>
          <div class="shell-publish-row">
            <label><input v-model="publishForm.binaryFormat" type="checkbox" /> binaryFormat</label>
            <label><input v-model="publishForm.compressDesc" type="checkbox" /> compressDesc</label>
            <label><input v-model="publishForm.compressPNG" type="checkbox" /> compressPNG</label>
          </div>
          <div class="shell-publish-row">
            <label>JPEG 质量 <input v-model.number="publishForm.jpegQuality" type="number" min="0" max="100" /></label>
            <label>高清倍数 <input v-model.number="publishForm.includeHighResolution" type="number" min="0" /></label>
            <label>分支处理
              <select v-model.number="publishForm.branchProcessing">
                <option :value="0">不处理</option>
                <option :value="1">合并分支</option>
              </select>
            </label>
          </div>
          <fieldset>
            <legend>图集</legend>
            <div class="shell-publish-row">
              <label>最大尺寸 <input v-model.number="publishForm.atlasSetting.maxSize" type="number" min="64" /></label>
              <label>尺寸选项
                <select v-model="publishForm.atlasSetting.sizeOption">
                  <option value="pot">POT</option>
                  <option value="any">任意</option>
                </select>
              </label>
              <label><input v-model="publishForm.atlasSetting.paging" type="checkbox" /> 分页</label>
            </div>
            <div class="shell-publish-row">
              <label><input v-model="publishForm.atlasSetting.forceSquare" type="checkbox" /> 强制正方形</label>
              <label><input v-model="publishForm.atlasSetting.allowRotation" type="checkbox" /> 允许旋转</label>
              <label><input v-model="publishForm.atlasSetting.trimImage" type="checkbox" /> 裁剪空白</label>
            </div>
          </fieldset>
        </div>
        <div class="shell-publish-actions">
          <span class="shell-json-error">{{ publishSettingsError }}</span>
          <button :disabled="publishSettingsBusy" @click="savePublishSettings">保存</button>
        </div>
      </div>
    </div>
    <div v-if="settingsJson !== null" class="shell-modal" @pointerdown.self="closeSettingsJson">
      <div class="shell-json">
        <div class="shell-json-head">
          <span>Settings JSON · {{ settingsJsonName }}</span>
          <button class="shell-doc-close" @click="closeSettingsJson">×</button>
        </div>
        <textarea v-model="settingsJson" spellcheck="false"></textarea>
        <div class="shell-json-actions">
          <span class="shell-json-error">{{ settingsJsonError }}</span>
          <button class="shell-json-save" @click="saveSettingsJson">Save</button>
        </div>
      </div>
    </div>
    <div v-if="settings" class="shell-modal" @pointerdown.self="closeSettings">
      <div
        class="shell-dialog shell-settings"
        :style="dialogStyle('settings')"
        @pointerdown.capture="onSettingsFooterPointer"
      >
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('settings', $event)" />
        <Stage
          ref="settingsStage"
          :comp="settings"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          :pages="settingsPages"
          @hit="onSettingsHit"
        />
        <div v-if="settingsError" class="shell-modal-error">{{ settingsError }}</div>
      </div>
    </div>
    <div v-if="canvasSettings" class="shell-modal" @pointerdown.self="closeCanvasSettings">
      <div class="shell-dialog shell-canvas" :style="dialogStyle('canvas')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('canvas', $event)" />
        <Stage
          ref="canvasSettingsStage"
          :comp="canvasSettings"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onCanvasSettingsHit"
          @rendered="onCanvasSettingsRendered"
          @input-commit="onCanvasInputCommit"
        />
      </div>
    </div>
    <div v-if="scrollSettings" class="shell-modal" @pointerdown.self="closeScrollSettings">
      <div class="shell-dialog shell-scrollsettings" :style="dialogStyle('scrollSettings')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('scrollSettings', $event)" />
        <Stage
          ref="scrollSettingsStage"
          :comp="scrollSettings"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onScrollSettingsHit"
          @rendered="onScrollSettingsRendered"
        />
        <div v-if="scrollSettingsError" class="shell-modal-error">{{ scrollSettingsError }}</div>
      </div>
    </div>
    <div v-if="listLayout" class="shell-modal" @pointerdown.self="closeListLayout">
      <div class="shell-dialog shell-listlayout" :style="dialogStyle('listLayout')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('listLayout', $event)" />
        <Stage
          ref="listLayoutStage"
          :comp="listLayout"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onListLayoutHit"
          @rendered="onListLayoutRendered"
        />
        <div v-if="listLayoutError" class="shell-modal-error">{{ listLayoutError }}</div>
      </div>
    </div>
    <div v-if="listTree" class="shell-modal" @pointerdown.self="closeListTree">
      <div class="shell-dialog shell-listtree" :style="dialogStyle('listTree')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('listTree', $event)" />
        <Stage
          ref="listTreeStage"
          :comp="listTree"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onListTreeHit"
          @input-commit="onListTreeInputCommit"
          @rendered="onListTreeRendered"
        />
        <div v-if="listTreeError" class="shell-modal-error">{{ listTreeError }}</div>
      </div>
    </div>
    <div v-if="listItems" class="shell-modal" @pointerdown.self="closeListItems">
      <div class="shell-dialog shell-listitems" :style="dialogStyle('listItems')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('listItems', $event)" />
        <Stage
          v-if="listItemsView"
          ref="listItemsStage"
          :comp="listItemsView"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onListItemsHit"
          @rendered="onListItemsRendered"
        />
        <div v-if="listItemsView" class="shell-listitems-rows">
          <div
            v-for="(row, i) in listItems.rows"
            :key="row.uid"
            class="shell-listitems-row"
            :class="{ sel: listItems.selected === i }"
            @pointerdown="listItemsPick(i)"
          >
            <span class="shell-listitems-index">{{ i + 1 }}</span>
            <input
              class="fi-url"
              :value="row.url"
              spellcheck="false"
              @input="onListItemField(i, 'url', $event)"
            />
            <input
              class="fi-title"
              :value="row.title"
              spellcheck="false"
              @input="onListItemField(i, 'title', $event)"
            />
            <input
              class="fi-icon"
              :value="row.icon"
              spellcheck="false"
              @input="onListItemField(i, 'icon', $event)"
            />
            <input
              class="fi-name"
              :value="row.name"
              spellcheck="false"
              @input="onListItemField(i, 'name', $event)"
            />
            <input
              class="fi-level"
              :value="row.level"
              spellcheck="false"
              @input="onListItemField(i, 'level', $event)"
            />
          </div>
          <div v-if="!listItems.rows.length" class="shell-listitems-empty">没有列表项，点上方 + 添加</div>
        </div>
        <div v-if="listItems.error" class="shell-modal-error">{{ listItems.error }}</div>
      </div>
    </div>
    <div v-if="bigTextView" class="shell-modal" @pointerdown.self="closeBigText">
      <div class="shell-dialog shell-bigtext" :style="dialogStyle('bigtext')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('bigtext', $event)" />
        <Stage
          ref="bigTextStage"
          :comp="bigTextView"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onBigTextHit"
          @rendered="onBigTextRendered"
        />
        <div v-if="bigTextError" class="shell-modal-error">{{ bigTextError }}</div>
      </div>
    </div>
    <div v-if="arrangeComp" class="shell-modal" @pointerdown.self="closeArrange">
      <div class="shell-dialog shell-arrange" :style="dialogStyle('arrange')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('arrange', $event)" />
        <button class="shell-arrange-close" title="关闭" @click.stop="closeArrange">×</button>
        <Stage
          ref="arrangeStage"
          :comp="arrangeComp"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          :pages="arrangePages"
          @hit="onArrangeHit"
        />
        <div v-if="arrangeError" class="shell-modal-error">{{ arrangeError }}</div>
      </div>
    </div>
    <div v-if="replaceOpen" class="shell-modal" @pointerdown.self="closeReplaceElement">
      <div class="shell-replace" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Replace Element</span>
          <button class="shell-doc-close" @click="closeReplaceElement">×</button>
        </div>
        <label>
          资源
          <select v-model="replaceValue">
            <option v-for="r in replaceChoices()" :key="docResKey(r)" :value="docResKey(r)">
              {{ docResLabel(r) }}
            </option>
          </select>
        </label>
        <div class="shell-json-actions">
          <span class="shell-json-error">{{ replaceError }}</span>
          <button class="shell-json-save" :disabled="!replaceValue" @click="submitReplaceElement">
            Replace
          </button>
        </div>
      </div>
    </div>
    <div v-if="docMenu" class="shell-context-overlay" @pointerdown.self="docMenu = null">
      <div
        class="shell-context-menu"
        :style="{ left: `${docMenu.x}px`, top: `${docMenu.y}px` }"
        @pointerdown.stop
      >
        <template v-if="graphEdit">
          <button
            :disabled="graphType !== 'polygon' || graphMenuHit?.kind !== 'edge'"
            @click="docMenuAddVertex"
          >
            Add Vertex
          </button>
          <button
            :disabled="
              graphType !== 'polygon' ||
              graphMenuHit?.kind !== 'vertex' ||
              graphRawPoints.length <= 6
            "
            @click="docMenuDeleteVertex"
          >
            Delete Vertex
          </button>
          <button @click="docMenuExitPolygon">Exit Polygon Editing</button>
          <div class="shell-context-sep" />
        </template>
        <button :disabled="docRootSelection.length !== 2" @click="docMenuRun('menu.edit.exchange')">
          Exchange Position
        </button>
        <button :disabled="docRootSelection.length !== 1" @click="docMenuRun('menu.edit.replace')">
          Replace Element...
        </button>
        <button @click="docMenuRun('menu.edit.convertComponent')">Convert To Component...</button>
        <button @click="docMenuRun('menu.edit.convertBitmap')">Convert To Bitmap...</button>
        <button @click="docMenuRun('menu.edit.showInLibrary')">Show In Library</button>
      </div>
    </div>
    <div v-if="prefs" class="shell-modal" @pointerdown.self="closePrefs">
      <div class="shell-dialog shell-prefs" :style="dialogStyle('prefs')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('prefs', $event)" />
        <Stage
          :comp="prefs"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
        />
      </div>
    </div>
    <div v-if="about" class="shell-modal" @pointerdown.self="closeAbout">
      <div class="shell-dialog" :style="dialogStyle('about')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('about', $event)" />
        <Stage
          :comp="about"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onModalHit"
        />
      </div>
    </div>
    <div v-if="createComp" class="shell-modal" @pointerdown.self="closeCreate">
      <div class="shell-dialog shell-create" :style="dialogStyle('create')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('create', $event)" />
        <Stage
          ref="createStage"
          :comp="createComp"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onCreateHit"
        />
        <div v-if="createExtension" class="shell-create-note">Extension: {{ createExtension }}</div>
        <div v-if="createError" class="shell-modal-error">{{ createError }}</div>
      </div>
    </div>
    <div v-if="newProjectComp" class="shell-modal" @pointerdown.self="closeNewProject">
      <div class="shell-dialog shell-new-project" :style="dialogStyle('newProject')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('newProject', $event)" />
        <Stage
          ref="newProjectStage"
          :comp="newProjectComp"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onNewProjectHit"
        />
        <div v-if="newProjectError" class="shell-modal-error">{{ newProjectError }}</div>
      </div>
    </div>
    <div v-if="openProjectOpen" class="shell-modal" @pointerdown.self="closeOpenProject">
      <div class="shell-resource-action shell-open-project" @pointerdown.stop>
        <div class="shell-json-head">
          <span>打开工程</span>
          <button class="shell-doc-close" @click="closeOpenProject">×</button>
        </div>
        <div class="shell-resource-action-body">
          <label>
            工程路径
            <input
              v-model="openProjectPath"
              placeholder="D:/ai-work/fgui-agent/FairyGUI-Editor/ui"
              @keydown.enter="submitOpenProject"
            />
          </label>
          <div v-if="openProjectError" class="shell-modal-error">{{ openProjectError }}</div>
          <div class="shell-json-actions">
            <button :disabled="openProjectBusy" @click="submitOpenProject">打开</button>
            <button @click="closeOpenProject">取消</button>
          </div>
        </div>
      </div>
    </div>
    <div v-if="importOpen" class="shell-modal" @pointerdown.self="closeImport">
      <div class="shell-import" @pointerdown.stop>
        <div class="shell-json-head">
          <span>Import Resource</span>
          <button class="shell-doc-close" @click="closeImport">×</button>
        </div>
        <div class="shell-import-body">
          <label>Package
            <select v-model="importForm.package">
              <option v-for="p in importPackages" :key="p" :value="p">{{ p }}</option>
              <option v-if="!importPackages.includes(importForm.package)" :value="importForm.package">
                {{ importForm.package }}
              </option>
            </select>
          </label>
          <label>Kind
            <select v-model="importForm.kind">
              <option value="image">image</option>
              <option value="font">font</option>
              <option value="sound">sound</option>
              <option value="movieclip">movieclip</option>
              <option value="misc">misc</option>
            </select>
          </label>
          <label>File
            <input type="file" @change="onImportFile" />
          </label>
          <div v-if="importDataName" class="shell-import-file">{{ importDataName }}</div>
          <label>Source path
            <input v-model="importForm.source" :disabled="!!importData" placeholder="D:/art/icon.png" />
          </label>
          <label>Target name
            <input v-model="importForm.name" placeholder="icon.png" />
          </label>
          <label>Package path
            <input v-model="importForm.path" placeholder="/" />
          </label>
          <label class="shell-import-check">
            <input v-model="importForm.exported" type="checkbox" /> exported
          </label>
          <div class="shell-import-actions">
            <span class="shell-json-error">{{ importError }}</span>
            <button class="shell-json-save" :disabled="importBusy" @click="submitImport">
              {{ importBusy ? 'Importing…' : 'Import' }}
            </button>
          </div>
        </div>
      </div>
    </div>
    <div v-if="importPackageComp" class="shell-modal" @pointerdown.self="closeImportPackage">
      <div class="shell-dialog shell-package-dialog" :style="dialogStyle('importPackage')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('importPackage', $event)" />
        <Stage
          ref="importPackageStage"
          :comp="importPackageComp"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          :pages="{ c1: importPackageMode === 0 ? '0' : '1' }"
          @hit="onImportPackageHit"
        />
        <div class="shell-package-foot">
          <div class="shell-package-row">
            <button @click="chooseImportBundle">选择 .fairypackage…</button>
            <span class="shell-package-file">{{ importBundleName || '未选择资源包' }}</span>
          </div>
          <div class="shell-package-row">
            <input
              v-model="importBundleSource"
              class="shell-package-source"
              placeholder="服务器路径（可选）"
              @keydown.enter="loadImportBundleFromSource"
            />
            <button class="shell-package-load" @click="loadImportBundleFromSource">读取</button>
          </div>
          <div v-if="importPackageMode === 1" class="shell-package-row">
            <label>
              目标包
              <select
                v-model="importTargetPackage"
                @change="importPackageStage?.setInput?.('targetLocation', importTargetPackage + '/')"
              >
                <option v-for="p in importTargetPackages" :key="p" :value="p">{{ p }}</option>
              </select>
            </label>
          </div>
          <div v-if="importPreview" class="shell-package-note">
            {{ importPreview.resources.length }} 个资源 · {{ importPreview.files }} 个文件 ·
            {{ importPreview.bytes }} B
          </div>
          <div v-if="importPackageKind === 'standard'" class="shell-package-note">
            标准资源包：选择官方 `.fairypackage`；rea 不分发内置 BlueSkin 等皮肤。
          </div>
          <div v-if="importPackageError" class="shell-package-error">{{ importPackageError }}</div>
        </div>
        <input
          ref="importBundleInput"
          class="shell-hidden-file"
          type="file"
          accept=".fairypackage,.zip,application/zip"
          @change="onImportBundlePicked"
        />
      </div>
    </div>
    <div v-if="exportPackageComp" class="shell-modal" @pointerdown.self="closeExportPackage">
      <div class="shell-dialog shell-package-dialog" :style="dialogStyle('exportPackage')">
        <div class="shell-drag" @pointerdown.stop.prevent="beginDialogDrag('exportPackage', $event)" />
        <Stage
          ref="exportPackageStage"
          :comp="exportPackageComp"
          :project="project"
          :branch="activeBranch"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          :tree-selected="exportSelected"
          @hit="onExportPackageHit"
        />
        <div class="shell-package-foot">
          <label class="shell-package-path">
            保存到
            <input v-model="exportOut" placeholder="out/Package.fairypackage" />
          </label>
          <div class="shell-package-note">导出整个包（package.xml + 资源文件，ZIP/.fairypackage）。</div>
          <div v-if="exportPackageError" class="shell-package-error">{{ exportPackageError }}</div>
        </div>
      </div>
    </div>
    <div v-if="aiOpen" class="shell-modal" @pointerdown.self="closeAiConsole">
      <div class="shell-ai" @pointerdown.stop>
        <div class="shell-json-head">
          <span>AI Console · /api/commands（与 MCP 同一命令层）</span>
          <button class="shell-doc-close" @click="closeAiConsole">×</button>
        </div>
        <textarea v-model="aiText" spellcheck="false"></textarea>
        <div class="shell-json-actions">
          <span class="shell-json-error">{{ aiError }}</span>
          <button class="shell-json-save" @click="runAiConsole">Run</button>
        </div>
        <pre v-if="aiResult" class="shell-ai-result">{{ aiResult }}</pre>
      </div>
    </div>
    <div v-if="movieclipPreview" class="shell-modal" @pointerdown.self="closeMovieclip">
      <div class="shell-movieclip" @pointerdown.stop>
        <div class="shell-json-head">
          <span>MovieClip · {{ movieclipPreview.name }}</span>
          <button class="shell-doc-close" @click="closeMovieclip">×</button>
        </div>
        <div class="shell-movieclip-body">
          <img
            :src="movieclipPreview.frames[movieclipPreview.index]?.png"
            :alt="movieclipPreview.name"
          />
          <div class="shell-movieclip-meta">
            frame {{ movieclipPreview.index + 1 }} / {{ movieclipPreview.frames.length }}
            · delay {{ movieclipPreview.frames[movieclipPreview.index]?.delay ?? 0 }}ms
          </div>
          <div class="shell-movieclip-controls">
            <button @click="stepMovieclip(-1)">◀</button>
            <button @click="toggleMovieclip">{{ movieclipPreview.playing ? '暂停' : '播放' }}</button>
            <button @click="stepMovieclip(1)">▶</button>
            <input
              type="range"
              min="0"
              :max="movieclipPreview.frames.length - 1"
              :value="movieclipPreview.index"
              @input="seekMovieclip"
            />
            <select :value="movieclipPreview.speed" @change="setMovieclipSpeed">
              <option :value="0.5">0.5×</option>
              <option :value="1">1×</option>
              <option :value="2">2×</option>
              <option :value="4">4×</option>
            </select>
            <label><input type="checkbox" :checked="movieclipPreview.loop" @change="toggleMovieclipLoop" /> loop</label>
            <button class="shell-movieclip-edit" title="编辑 .jta 帧" @click="editMovieclipPreview">
              编辑帧...
            </button>
          </div>
        </div>
      </div>
    </div>
    <div v-if="movieclipEditor" class="shell-modal" @pointerdown.self="closeMovieclipEditor()">
      <div class="shell-movieclip-editor" @pointerdown.stop>
        <div class="shell-json-head">
          <span>
            MovieClip 帧编辑 · {{ movieclipEditor.name }}
            <em v-if="movieclipEditor.dirty" class="shell-mc-dirty">未保存</em>
          </span>
          <button class="shell-doc-close" @click="closeMovieclipEditor()">×</button>
        </div>
        <div class="shell-mc-editor-body">
          <section class="shell-mc-left">
            <div class="shell-mc-stage-box">
              <div class="shell-mc-stage" :style="movieclipStageStyle()">
                <img
                  v-if="movieclipEditor.doc.frames[movieclipEditor.index]"
                  :src="
                    movieclipTextureUrl(
                      movieclipEditor.doc.frames[movieclipEditor.index].texture,
                    )
                  "
                  :style="
                    movieclipFrameStyle(movieclipEditor.doc.frames[movieclipEditor.index])
                  "
                  alt=""
                  draggable="false"
                />
                <div v-else class="shell-mc-empty">没有帧</div>
              </div>
            </div>
            <div class="shell-mc-playbar">
              <button @click="stepMovieclipEdit(-1)">◀</button>
              <button @click="toggleMovieclipEditPlay">
                {{ movieclipEditor.playing ? '暂停' : '播放' }}
              </button>
              <button @click="stepMovieclipEdit(1)">▶</button>
              <span>
                第 {{ movieclipEditor.index + 1 }} /
                {{ movieclipEditor.doc.frames.length }} 帧
              </span>
              <span>边界 {{ movieclipBoundWidth() }} × {{ movieclipBoundHeight() }}</span>
            </div>
            <div class="shell-mc-frames">
              <div
                v-for="(frame, i) in movieclipEditor.doc.frames"
                :key="i"
                class="shell-mc-frame"
                :class="{ active: i === movieclipEditor.index }"
                draggable="true"
                @click="selectMovieclipFrame(i)"
                @dragstart="onMovieclipFrameDragStart(i, $event)"
                @dragover="onMovieclipFrameDragOver"
                @drop="onMovieclipFrameDrop(i, $event)"
              >
                <img :src="movieclipTextureUrl(frame.texture)" alt="" draggable="false" />
                <span>{{ i + 1 }}</span>
                <small>delay {{ frame.delay }}</small>
              </div>
              <div v-if="!movieclipEditor.doc.frames.length" class="shell-mc-empty">
                没有帧
              </div>
            </div>
            <div class="shell-mc-actions">
              <button @click="pickMovieclipEditFiles('add')">添加图片帧...</button>
              <button @click="movieclipAddFrame()">复制当前帧</button>
              <button @click="pickMovieclipEditFiles('replace')">替换图片...</button>
              <button @click="movieclipDeleteFrame()">删除帧</button>
              <button @click="movieclipMoveFrame(-1)">← 前移</button>
              <button @click="movieclipMoveFrame(1)">后移 →</button>
            </div>
            <input
              ref="movieclipEditFileInput"
              class="shell-hidden-file"
              type="file"
              accept="image/png,image/jpeg"
              @change="onMovieclipEditFilesPicked"
            />
          </section>
          <aside class="shell-mc-right">
            <label>
              帧频
              <select
                :value="movieclipEditor.doc.fps"
                @change="onMovieclipMetaInput('fps', $event)"
              >
                <option :value="24">24</option>
                <option :value="30">30</option>
                <option :value="60">60</option>
              </select>
            </label>
            <label>
              播放间隔
              <input
                type="number"
                min="1"
                max="255"
                :value="movieclipEditor.doc.speed"
                @change="onMovieclipMetaInput('speed', $event)"
              />
            </label>
            <label>
              循环延迟
              <input
                type="number"
                min="0"
                max="255"
                :value="movieclipEditor.doc.repeatDelay"
                @change="onMovieclipMetaInput('repeatDelay', $event)"
              />
            </label>
            <label class="shell-mc-check">
              摆动播放
              <input
                type="checkbox"
                :checked="movieclipEditor.doc.swing"
                @change="onMovieclipMetaInput('swing', $event)"
              />
            </label>
            <label>
              边界宽
              <input
                type="number"
                min="0"
                max="65535"
                :value="movieclipEditor.doc.width"
                @change="onMovieclipMetaInput('width', $event)"
              />
            </label>
            <label>
              边界高
              <input
                type="number"
                min="0"
                max="65535"
                :value="movieclipEditor.doc.height"
                @change="onMovieclipMetaInput('height', $event)"
              />
            </label>
            <hr />
            <div class="shell-mc-current-title">
              当前帧 {{ movieclipEditor.index + 1 }} · 纹理
              {{ movieclipEditor.doc.frames[movieclipEditor.index]?.texture ?? -1 }}
            </div>
            <label v-if="movieclipEditor.doc.frames[movieclipEditor.index]">
              本帧延迟
              <input
                type="number"
                min="0"
                max="32767"
                :value="movieclipEditor.doc.frames[movieclipEditor.index].delay"
                @change="onMovieclipFrameInput('delay', $event)"
              />
            </label>
            <label v-if="movieclipEditor.doc.frames[movieclipEditor.index]">
              左上 X
              <input
                type="number"
                min="-32768"
                max="32767"
                :value="movieclipEditor.doc.frames[movieclipEditor.index].x"
                @change="onMovieclipFrameInput('x', $event)"
              />
            </label>
            <label v-if="movieclipEditor.doc.frames[movieclipEditor.index]">
              左上 Y
              <input
                type="number"
                min="-32768"
                max="32767"
                :value="movieclipEditor.doc.frames[movieclipEditor.index].y"
                @change="onMovieclipFrameInput('y', $event)"
              />
            </label>
            <label v-if="movieclipEditor.doc.frames[movieclipEditor.index]">
              宽
              <input
                type="number"
                min="0"
                max="32767"
                :value="movieclipEditor.doc.frames[movieclipEditor.index].width"
                @change="onMovieclipFrameInput('width', $event)"
              />
            </label>
            <label v-if="movieclipEditor.doc.frames[movieclipEditor.index]">
              高
              <input
                type="number"
                min="0"
                max="32767"
                :value="movieclipEditor.doc.frames[movieclipEditor.index].height"
                @change="onMovieclipFrameInput('height', $event)"
              />
            </label>
            <div class="shell-mc-meta">
              {{ movieclipEditor.doc.frames.length }} 帧 ·
              {{ movieclipEditor.doc.textures.length }} 纹理 · .jta v{{ movieclipEditor.version }}
            </div>
            <div class="shell-mc-meta">{{ movieclipEditor.file }}</div>
            <p v-if="movieclipEditor.error" class="shell-modal-error">
              {{ movieclipEditor.error }}
            </p>
            <p v-if="movieclipEditor.notice" class="shell-mc-notice">
              {{ movieclipEditor.notice }}
            </p>
            <div class="shell-mc-footer">
              <button :disabled="!movieclipEditor.undo.length" @click="movieclipUndo()">
                撤销
              </button>
              <button :disabled="!movieclipEditor.redo.length" @click="movieclipRedo()">
                重做
              </button>
              <button @click="movieclipRestoreSaved()">还原到上次保存</button>
              <button
                :disabled="!movieclipEditor.saveUndo.length || movieclipEditBusy"
                @click="movieclipUndoSave()"
              >
                撤销保存
              </button>
              <button class="primary" :disabled="movieclipEditBusy" @click="movieclipSave()">
                保存
              </button>
              <button @click="closeMovieclipEditor()">关闭</button>
            </div>
          </aside>
        </div>
      </div>
    </div>
    <div
      v-if="dragDrop?.active"
      class="shell-drag-ghost"
      :style="{ left: dragDrop.x + 12 + 'px', top: dragDrop.y + 12 + 'px' }"
    >
      {{ dragDrop.row.title }}
    </div>
    <div v-if="tooltipVisible && tooltipView" class="shell-tooltip" :style="tooltipStyle">
      <Stage
        :comp="tooltipView"
        :project="project"
        :branch="activeBranch"
        pkg="Basic"
        :selected-ids="[]"
        :transparent="true"
      />
    </div>
              <input
                v-for="c in typeColorBoxes"
                :key="c.control"
                class="shell-type-color"
                type="color"
                :data-attr="c.attr"
                :value="c.value"
                :style="{
                  left: `${c.left}px`,
                  top: `${c.top}px`,
                  width: `${c.width}px`,
                  height: `${c.height}px`,
                }"
                @input="onTypeColorInput(c, $event)"
              />
              <select
                v-for="c in typeControllerBoxes"
                :key="c.control"
                class="shell-type-controller"
                :data-control="c.control"
                :value="c.value"
                :style="{
                  left: `${c.left}px`,
                  top: `${c.top}px`,
                  width: `${c.width}px`,
                  height: `${c.height}px`,
                }"
                @change="onTypeControllerChange(c, $event)"
              >
                <option value="">（无）</option>
                <option v-for="o in c.options" :key="o" :value="o">{{ o }}</option>
              </select>
    <div v-if="ready" class="shell-branchbar">
      <span class="shell-branch-title">Branch</span>
      <select
        :value="activeBranch"
        :disabled="branchBusy"
        title="切换主干 / 分支"
        @change="setActiveBranch(($event.target as HTMLSelectElement).value)"
      >
        <option value="">main（主干）</option>
        <option v-for="name in branchList" :key="name" :value="name">{{ name }}</option>
      </select>
      <span v-if="activeBranch" class="shell-branch-active">分支编辑中</span>
      <button :disabled="branchBusy" @click="openBranchManager">Manage...</button>
      <button
        v-if="activeBranch && librarySelectedResource && !librarySelectedResource.branchOwned"
        :disabled="branchBusy"
        @click="copySelectedToBranch"
      >Copy to Branch</button>
    </div>
    <div v-if="status" class="shell-status">{{ status }}</div>
    <div v-if="error" class="shell-error">{{ error }}</div>
  </div>
</template>

<style scoped>
.shell {
  position: relative;
  width: 1200px;
  height: 800px;
  margin: 0 auto;
  background: #383838;
  overflow: hidden;
}
:deep(.shell-stage .preview) {
  padding: 0;
  background: #383838 !important;
  border: 0;
  min-height: 0;
  text-align: left;
  overflow: visible;
}
:deep(.shell-stage .canvas-box) {
  display: block;
}
:deep(.shell-stage .preview-meta),
:deep(.shell-stage .pixi-note) {
  display: none;
}
.shell-library {
  position: absolute;
  left: 4px;
  top: 54px;
  bottom: 4px;
  width: 300px;
  z-index: 10;
  background: #2b2b2b;
  border: 1px solid #111;
  overflow: hidden;
}
.shell-left-tabs {
  position: absolute;
  left: 0;
  right: 0;
  top: 0;
  height: 22px;
  display: flex;
  gap: 2px;
  padding: 1px 3px;
  background: #2b2b2b;
  border-bottom: 1px solid #111;
  z-index: 4;
}
.shell-left-tabs button {
  flex: 1;
  background: #1e1e1e;
  color: #aaa;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
}
.shell-left-tabs button.active {
  background: #3d5070;
  color: #fff;
  border-color: #6f8fbf;
}
.shell-left-content {
  position: absolute;
  left: 0;
  right: 0;
  top: 22px;
  bottom: 0;
  overflow: hidden;
}
.shell-left-pane {
  position: absolute;
  inset: 0;
}
.shell-library-actions {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 26px;
  display: flex;
  align-items: center;
  gap: 3px;
  padding: 0 4px;
  background: #2b2b2b;
  border-top: 1px solid #111;
}
.shell-library-actions button {
  background: #1e1e1e;
  color: #bdbdbd;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
  padding: 1px 6px;
}
.shell-resource-action {
  width: 360px;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-resource-action-body {
  padding: 8px;
}
.shell-resource-action-body label {
  display: flex;
  align-items: center;
  gap: 8px;
}
.shell-resource-action-body input {
  flex: 1;
  min-width: 0;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 3px 5px;
  font: 12px Arial, sans-serif;
}
.shell-resource-action-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-top: 8px;
}
.shell-resource-action-actions button {
  background: #3d5070;
  color: #fff;
  border: 1px solid #6f8fbf;
  padding: 2px 12px;
}
.shell-hidden-file {
  display: none;
}
.shell-update-file {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 8px 0;
  color: #aaa;
}
.shell-update-file button {
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 2px 8px;
  font: 11px Arial, sans-serif;
}
.shell-package-settings {
  width: 480px;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-package-meta {
  padding: 8px 10px;
  display: grid;
  gap: 4px;
  color: #aaa;
  border-bottom: 1px solid #111;
}
.shell-package-meta code {
  color: #d8d8d8;
  font: 11px Consolas, monospace;
}
.shell-package-body {
  padding: 10px;
  display: grid;
  gap: 10px;
}
.shell-package-body label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}
.shell-package-body input,
.shell-package-body select {
  width: 180px;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 3px 5px;
  font: 12px Arial, sans-serif;
}
.shell-package-hint {
  margin: 0;
  color: #9a8a6a;
  font: 11px Arial, sans-serif;
  line-height: 1.5;
}
.shell-groups {
  width: 700px;
  height: 480px;
  display: flex;
  flex-direction: column;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-groups-body {
  flex: 1;
  min-height: 0;
  display: flex;
  gap: 8px;
  padding: 8px;
}
.shell-groups-list {
  width: 210px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  overflow: auto;
}
.shell-groups-list > button {
  text-align: left;
  background: #1e1e1e;
  color: #bdbdbd;
  border: 1px solid #111;
  padding: 4px 6px;
  font: 12px Arial, sans-serif;
}
.shell-groups-list > button.active {
  background: #3d5070;
  color: #fff;
  border-color: #6f8fbf;
}
.shell-groups-new {
  display: flex;
  gap: 4px;
}
.shell-groups-new input {
  flex: 1;
  min-width: 0;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 3px 5px;
  font: 12px Arial, sans-serif;
}
.shell-groups-new button {
  width: 26px;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
}
.shell-groups-packages {
  flex: 1;
  min-width: 0;
  overflow: auto;
  padding: 6px 8px;
  border: 1px solid #111;
  background: #232323;
}
.shell-groups-packages label {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 3px 2px;
}
.shell-groups-empty {
  color: #777;
  padding: 8px;
}
.shell-context-sep {
  height: 1px;
  margin: 2px 4px;
  background: #111;
}
.shell-library-resize {
  position: absolute;
  top: 0;
  right: -1px;
  width: 5px;
  height: 100%;
  cursor: ew-resize;
  z-index: 12;
  background: transparent;
}
.shell-library-resize:hover {
  background: #4583cc55;
}
:deep(.shell-library .preview) {
  padding: 0;
  background: transparent !important;
  border: 0;
  min-height: 0;
  max-height: none;
  text-align: left;
  overflow: visible;
}
:deep(.shell-library .preview-meta),
:deep(.shell-library .pixi-note) {
  display: none;
}
.shell-doc {
  position: absolute;
  left: 306px;
  top: 54px;
  right: 4px;
  bottom: 4px;
  z-index: 15;
  background: #383838;
  border: 1px solid #111;
  overflow: hidden;
}
.shell-doc-body {
  display: flex;
  height: 100%;
  min-height: 0;
}
.shell-doc-main {
  position: relative;
  flex: 1;
  min-width: 0;
  overflow: hidden;
}
.shell-doc-frame-wrap {
  position: relative;
  width: 639px;
  height: 613px;
  overflow: hidden;
}
.shell-doc-frame {
  position: absolute;
  left: 0;
  top: 0;
  width: 710px;
  height: 681px;
  transform-origin: top left;
}
.shell-doc-frame .shell-doc-canvas {
  position: absolute;
  left: 37px;
  top: 61px;
  width: 672px;
  height: 619px;
  overflow: auto;
  background: #666;
}
.shell-vertex-bar {
  position: absolute;
  left: 8px;
  top: 8px;
  z-index: 4;
  width: 240px;
  height: 32px;
  overflow: hidden;
  pointer-events: none;
}
.shell-vertex-bar :deep(.preview-meta),
.shell-vertex-bar :deep(.pixi-note) {
  display: none;
}
.shell-controller-panel {
  position: absolute;
  left: 37px;
  top: 28px;
  width: 672px;
  height: 32px;
  overflow: hidden;
  background: #383838;
  z-index: 2;
}
.shell-controller-panel :deep(.preview) {
  padding: 0;
  background: transparent !important;
  border: 0;
  min-height: 0;
  text-align: left;
  overflow: visible;
}
.shell-controller-panel :deep(.preview-meta),
.shell-controller-panel :deep(.pixi-note) {
  display: none;
}
.shell-doc-canvas-fallback {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: auto;
}
.shell-timeline-wrap {
  position: relative;
  width: 585px;
  height: 93px;
  margin-top: 4px;
  overflow: hidden;
}
.shell-timeline-frame {
  width: 650px;
  height: 103px;
  transform-origin: top left;
}
.shell-doc-frame :deep(.preview),
.shell-timeline-frame :deep(.preview),
.shell-official-panel :deep(.preview) {
  padding: 0;
  background: transparent !important;
  border: 0;
  min-height: 0;
  max-height: none;
  text-align: left;
  overflow: visible;
}
.shell-doc-frame :deep(.preview-meta),
.shell-doc-frame :deep(.pixi-note),
.shell-timeline-frame :deep(.preview-meta),
.shell-timeline-frame :deep(.pixi-note),
.shell-official-panel :deep(.preview-meta),
.shell-official-panel :deep(.pixi-note) {
  display: none;
}
.shell-official-panel {
  background: #383838;
  overflow: hidden;
}
.shell-basic-props {
  width: 270px;
  height: 261px;
}
.shell-type-panel {
  width: 270px;
}
.shell-type-color {
  position: absolute;
  z-index: 15;
  padding: 0;
  border: 1px solid #666;
  background: transparent;
  cursor: pointer;
  opacity: 0.9;
}
.shell-type-color::-webkit-color-swatch-wrapper {
  padding: 0;
}
.shell-type-color::-webkit-color-swatch {
  border: 0;
}
.shell-hierarchy-official {
  width: 270px;
  height: 193px;
}
.shell-hierarchy-official :deep(.preview) {
  transform: scale(0.964);
  transform-origin: top left;
}
.shell-official-actions {
  display: flex;
  gap: 4px;
  padding: 3px 6px;
  background: #333;
  border-bottom: 1px solid #111;
}
.shell-official-actions button {
  background: #3d5070;
  color: #fff;
  border: 1px solid #6f8fbf;
  padding: 2px 8px;
  font: 11px Arial, sans-serif;
}
.shell-more {
  border-bottom: 1px solid #111;
}
.shell-more > summary {
  padding: 4px 8px;
  background: #333;
  color: #aaa;
  cursor: pointer;
}
.shell-inspector-title .shell-doc-close {
  float: right;
  color: #bbb;
}
.shell-doc-head {
  height: 24px;
  display: flex;
  align-items: stretch;
  justify-content: space-between;
  padding: 0 4px;
  background: #2b2b2b;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-doc-tabs {
  display: flex;
  gap: 2px;
  overflow: hidden;
}
.shell-doc-tab {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0 6px;
  border: 1px solid #111;
  border-bottom: 0;
  background: #333;
  cursor: pointer;
  white-space: nowrap;
}
.shell-doc-tab.active {
  background: #383838;
  color: #fff;
}
.shell-doc-tab-close {
  border: 0;
  background: transparent;
  color: #bbb;
  cursor: pointer;
  font-size: 14px;
  line-height: 1;
}
.shell-doc-close {
  border: 0;
  background: transparent;
  color: #d8d8d8;
  cursor: pointer;
  font-size: 16px;
}
.shell-inspector {
  width: 270px;
  flex: 0 0 270px;
  overflow: auto;
  background: #2b2b2b;
  border-left: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-inspector-title {
  padding: 6px 8px;
  background: #333;
  color: #fff;
  border-bottom: 1px solid #111;
}
.shell-inspector-title span {
  color: #d19036;
  margin-left: 4px;
}
.shell-structbar {
  display: flex;
  flex-wrap: wrap;
  gap: 3px;
  padding: 5px;
  border-bottom: 1px solid #111;
}
.shell-structbar select,
.shell-structbar button {
  height: 22px;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
}
.shell-structbar .res {
  min-width: 90px;
  max-width: 140px;
}
.shell-attrs {
  padding: 4px 6px;
  border-bottom: 1px solid #111;
}
.shell-quick {
  padding: 5px 6px;
  border-bottom: 1px solid #111;
  background: #232323;
}
.shell-quick-title {
  display: flex;
  align-items: baseline;
  gap: 6px;
  margin: 3px 0 4px;
  font: bold 11px Arial, sans-serif;
  color: #cfe0f5;
}
.shell-quick-title .muted {
  font-weight: normal;
  color: #8a8a8a;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.shell-quick-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 3px 6px;
}
.shell-quick-grid label {
  display: flex;
  align-items: center;
  gap: 4px;
  font: 11px Arial, sans-serif;
  color: #9ad;
}
.shell-quick-grid input {
  flex: 1;
  min-width: 0;
  height: 20px;
  background: #1b1b1b;
  color: #e6e6e6;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
  padding: 0 4px;
}
.shell-quick-grid input:focus {
  border-color: #4583cc;
  outline: none;
}
.shell-quick-flags {
  display: flex;
  gap: 10px;
  margin: 5px 0 0;
  font: 11px Arial, sans-serif;
  color: #c8c8c8;
}
.shell-quick-flags label {
  display: flex;
  align-items: center;
  gap: 3px;
}
.shell-quick-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 5px;
}
.shell-quick-actions button {
  height: 22px;
  padding: 0 8px;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
  cursor: pointer;
}
.shell-quick-actions button:hover:not(:disabled) {
  background: #2c2c2c;
}
.shell-quick-actions button:disabled {
  opacity: 0.45;
  cursor: default;
}
.shell-quick-notice {
  margin-top: 4px;
  font: 11px Arial, sans-serif;
  color: #e0b46a;
}
.shell-quick-pickrow {
  margin-top: 5px;
}
.shell-quick-pick {
  width: 100%;
  height: 22px;
  margin-bottom: 4px;
  background: #1b1b1b;
  color: #dce6f2;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
}
.shell-attr {
  display: flex;
  align-items: center;
  gap: 5px;
  margin: 2px 0;
}
.shell-attr span {
  width: 78px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: #9ad;
}
.shell-attr input {
  flex: 1;
  min-width: 0;
  height: 19px;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 1px 4px;
  font: 11px Consolas, monospace;
}
.shell-savebar {
  display: flex;
  gap: 4px;
  padding: 4px 0 2px;
}
.shell-savebar button {
  background: #3d5070;
  color: #fff;
  border: 1px solid #6f8fbf;
  padding: 2px 8px;
}
.shell-inspector-empty {
  padding: 6px 8px;
  color: #888;
}
.shell-inspector-section {
  padding: 5px 8px;
  background: #333;
  border-top: 1px solid #111;
  border-bottom: 1px solid #111;
  color: #aaa;
  font-weight: bold;
}
.shell-hierarchy {
  max-height: 220px;
  overflow: auto;
  padding: 3px 0;
}
.shell-hier-row {
  display: flex;
  gap: 5px;
  padding: 1px 6px;
  cursor: pointer;
  white-space: nowrap;
}
.shell-hier-row:hover {
  background: #3a3a3a;
}
.shell-hier-row.active {
  background: #3d5070;
  color: #fff;
}
.shell-hier-row .kind {
  width: 58px;
  color: #8a8a8a;
  overflow: hidden;
}
.shell-hier-row .name {
  overflow: hidden;
  text-overflow: ellipsis;
}
.shell-node-editor {
  padding: 4px 6px;
}
.shell-node-block {
  border: 1px solid #3a3a3a;
  background: #262626;
  margin: 3px 0;
  padding: 3px;
}
.shell-node-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  color: #9ad;
  margin-bottom: 2px;
}
.shell-node-head button {
  background: #333;
  color: #d8d8d8;
  border: 1px solid #111;
}
.shell-node-attr {
  display: flex;
  align-items: center;
  gap: 4px;
  margin: 1px 0;
}
.shell-node-attr span {
  width: 72px;
  color: #8a8a8a;
  overflow: hidden;
  text-overflow: ellipsis;
}
.shell-node-attr input {
  flex: 1;
  min-width: 0;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 10px Consolas, monospace;
}
.shell-node-actions {
  display: flex;
  gap: 3px;
  margin-top: 3px;
}
.shell-node-actions select,
.shell-node-actions button {
  background: #1e1e1e;
  color: #bdbdbd;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
}
.shell-controller {
  padding: 3px 6px;
}
.shell-controller > .name {
  display: block;
  color: #9ad;
  margin-bottom: 2px;
}
.shell-controller-actions {
  display: flex;
  gap: 3px;
  margin-top: 2px;
}
.shell-controller-actions button {
  background: #1e1e1e;
  color: #bdbdbd;
  border: 1px solid #111;
  font: 10px Arial, sans-serif;
  padding: 0 4px;
}
.shell-pages,
.shell-transitions {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
}
.shell-keyframe-editor {
  padding: 4px 6px;
  border-bottom: 1px solid #111;
}
.shell-timeline-toolbar {
  display: flex;
  flex-wrap: wrap;
  gap: 3px;
  margin-bottom: 3px;
}
.shell-timeline-toolbar select,
.shell-timeline-toolbar button {
  background: #1e1e1e;
  color: #bdbdbd;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
  max-width: 110px;
}
.shell-timeline-ruler {
  position: relative;
  height: 20px;
  background: #1e1e1e;
  border: 1px solid #111;
  cursor: ew-resize;
  overflow: hidden;
}
.shell-timeline-tick {
  position: absolute;
  top: 0;
  bottom: 0;
  padding-left: 2px;
  border-left: 1px solid #333;
  color: #888;
  font: 9px Consolas, monospace;
  pointer-events: none;
}
.shell-timeline-track {
  position: relative;
  height: 34px;
  background: #222;
  border: 1px solid #111;
  margin-top: 2px;
  overflow: hidden;
}
.shell-keyframe {
  position: absolute;
  top: 4px;
  height: 24px;
  box-sizing: border-box;
  background: #3d5070;
  border: 1px solid #6f8fbf;
  color: #fff;
  font: 10px Arial, sans-serif;
  padding: 2px 5px;
  white-space: nowrap;
  overflow: hidden;
  cursor: ew-resize;
}
.shell-keyframe.active {
  background: #d19036;
  border-color: #ffe0a0;
}
.shell-keyframe-resize {
  position: absolute;
  right: 0;
  top: 0;
  width: 6px;
  height: 100%;
  cursor: ew-resize;
  background: #6f8fbf;
}
.shell-playhead {
  position: absolute;
  top: 0;
  bottom: 0;
  width: 1px;
  background: #ff5555;
  pointer-events: none;
  z-index: 3;
}
.shell-timeline-meta {
  color: #888;
  font: 10px Consolas, monospace;
  margin-top: 2px;
}
.shell-transition-editor {
  padding: 4px 6px;
}
.shell-transition-block {
  border: 1px solid #3a3a3a;
  margin: 3px 0;
  padding: 3px;
  background: #262626;
}
.shell-transition-head {
  display: flex;
  gap: 4px;
  align-items: center;
  margin-bottom: 3px;
}
.shell-transition-head input[type='text'],
.shell-transition-head input:not([type]) {
  flex: 1;
  min-width: 0;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 11px Consolas, monospace;
}
.shell-transition-item {
  display: grid;
  grid-template-columns: 34px 38px 1fr 1fr 46px 18px;
  gap: 2px;
  margin: 2px 0;
}
.shell-transition-item input {
  min-width: 0;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 10px Consolas, monospace;
}
.shell-transition-item button,
.shell-transition-head button {
  background: #333;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
}
.shell-transition-actions {
  display: flex;
  gap: 3px;
  margin-top: 3px;
}
.shell-transition-actions button {
  background: #1e1e1e;
  color: #bdbdbd;
  border: 1px solid #111;
  padding: 1px 6px;
  font: 11px Arial, sans-serif;
}
.shell-page-btn {
  background: #1e1e1e;
  color: #bdbdbd;
  border: 1px solid #111;
  padding: 1px 6px;
  font: 11px Arial, sans-serif;
}
.shell-page-btn.on {
  background: #3d5070;
  color: #fff;
  border-color: #6f8fbf;
}
.shell-inspector-notice {
  padding: 5px 8px;
  color: #9ad;
}
.shell-inspector-error {
  padding: 5px 8px;
  color: #f88;
}
:deep(.shell-doc .preview) {
  padding: 8px;
  background: #383838 !important;
  border: 0;
  min-height: 0;
  max-height: none;
  text-align: left;
  overflow: visible;
}
:deep(.shell-doc .preview-meta),
:deep(.shell-doc .pixi-note) {
  display: none;
}
.shell-popup {
  position: absolute;
  z-index: 20;
  width: 200px;
  height: 60px;
}
.shell-combo-popup {
  width: 158px;
  height: 58px;
}
.shell-recent-popup {
  z-index: 21;
}
.shell-doc-float-placeholder {
  display: flex;
  align-items: center;
  justify-content: center;
  box-sizing: border-box;
  padding: 24px;
  color: #8a8a8a;
  background: #242424;
  border: 1px dashed #3a3a3a;
  font: 12px Arial, sans-serif;
}
.shell-floating-doc {
  position: absolute;
  z-index: 25;
  display: flex;
  flex-direction: column;
  background: #2b2b2b;
  border: 1px solid #111;
  box-shadow: 0 8px 28px rgba(0, 0, 0, 0.55);
  overflow: hidden;
}
.shell-floating-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 24px;
  padding: 0 6px;
  background: #1f1f1f;
  color: #bdbdbd;
  font: 11px Arial, sans-serif;
  cursor: move;
}
.shell-floating-actions {
  display: flex;
  gap: 3px;
}
.shell-floating-actions button {
  background: #2f2f2f;
  color: #bdbdbd;
  border: 1px solid #111;
  font: 10px Arial, sans-serif;
  padding: 0 5px;
}
.shell-floating-body {
  position: relative;
  flex: 1;
  min-height: 0;
  overflow: auto;
}
:deep(.shell-floating-doc .preview) {
  padding: 0;
  background: transparent !important;
  border: 0;
  min-height: 0;
}
:deep(.shell-floating-doc .preview-meta),
:deep(.shell-floating-doc .pixi-note) {
  display: none;
}
.shell-import {
  width: 380px;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-import-body {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 8px;
}
.shell-import-body label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.shell-import-body input:not([type='checkbox']),
.shell-import-body select {
  flex: 1;
  min-width: 0;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 3px 5px;
  font: 12px Arial, sans-serif;
}
.shell-import-check {
  justify-content: flex-start !important;
}
.shell-import-file {
  color: #9ad;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.shell-import-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.shell-ai {
  width: 620px;
  max-height: 600px;
  display: flex;
  flex-direction: column;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-ai textarea {
  height: 150px;
  margin: 4px;
  box-sizing: border-box;
  resize: vertical;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 12px Consolas, monospace;
  padding: 6px;
}
.shell-ai-result {
  max-height: 320px;
  overflow: auto;
  margin: 0 4px 4px;
  padding: 6px;
  background: #1e1e1e;
  color: #bdbdbd;
  font: 11px Consolas, monospace;
  white-space: pre-wrap;
}
.shell-movieclip {
  width: 420px;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-movieclip-body {
  padding: 8px;
}
.shell-movieclip-body img {
  display: block;
  max-width: 400px;
  max-height: 360px;
  margin: 0 auto;
  background: #202020;
  image-rendering: pixelated;
}
.shell-movieclip-meta {
  text-align: center;
  color: #9ad;
  margin: 4px 0;
}
.shell-movieclip-controls {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-wrap: wrap;
}
.shell-movieclip-controls button,
.shell-movieclip-controls select {
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
}
.shell-movieclip-controls input[type='range'] {
  flex: 1;
  min-width: 100px;
}
.shell-movieclip-edit {
  background: #3d5070 !important;
  color: #fff !important;
  border-color: #6f8fbf !important;
}
.shell-movieclip-editor {
  width: 980px;
  max-width: calc(100vw - 40px);
  max-height: calc(100vh - 40px);
  display: flex;
  flex-direction: column;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-mc-editor-body {
  min-height: 0;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 280px;
  gap: 10px;
  padding: 10px;
  overflow: auto;
}
.shell-mc-left {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.shell-mc-stage-box {
  height: 430px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #1e1e1e;
  border: 1px solid #111;
  overflow: hidden;
}
.shell-mc-stage {
  position: relative;
  flex: 0 0 auto;
  background-color: #202020;
  background-image:
    linear-gradient(45deg, #2a2a2a 25%, transparent 25%),
    linear-gradient(-45deg, #2a2a2a 25%, transparent 25%),
    linear-gradient(45deg, transparent 75%, #2a2a2a 75%),
    linear-gradient(-45deg, transparent 75%, #2a2a2a 75%);
  background-size: 16px 16px;
  background-position: 0 0, 0 8px, 8px -8px, -8px 0;
  box-shadow: 0 0 0 1px #444 inset;
}
.shell-mc-stage img {
  position: absolute;
  image-rendering: pixelated;
  pointer-events: none;
}
.shell-mc-empty {
  padding: 12px;
  color: #888;
  text-align: center;
}
.shell-mc-playbar {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
  color: #9ad;
}
.shell-mc-playbar button,
.shell-mc-actions button,
.shell-mc-footer button,
.shell-mc-right input,
.shell-mc-right select {
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
  padding: 2px 6px;
}
.shell-mc-frames {
  display: flex;
  gap: 6px;
  overflow-x: auto;
  padding: 6px;
  min-height: 92px;
  background: #202020;
  border: 1px solid #111;
}
.shell-mc-frame {
  flex: 0 0 72px;
  height: 78px;
  display: grid;
  grid-template-rows: 1fr auto;
  justify-items: center;
  gap: 2px;
  padding: 3px;
  border: 1px solid #333;
  background: #262626;
  cursor: pointer;
  user-select: none;
}
.shell-mc-frame.active {
  border-color: #6f8fbf;
  background: #31405a;
}
.shell-mc-frame img {
  max-width: 64px;
  max-height: 48px;
  image-rendering: pixelated;
}
.shell-mc-frame span {
  font: 10px Consolas, monospace;
  color: #9ad;
}
.shell-mc-frame small {
  font: 9px Arial, sans-serif;
  color: #999;
}
.shell-mc-actions {
  display: flex;
  gap: 5px;
  flex-wrap: wrap;
}
.shell-mc-right {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}
.shell-mc-right label {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.shell-mc-right label input[type='number'],
.shell-mc-right label select {
  width: 110px;
}
.shell-mc-right hr {
  border: 0;
  border-top: 1px solid #111;
  width: 100%;
  margin: 4px 0;
}
.shell-mc-check input {
  width: auto;
}
.shell-mc-current-title {
  color: #9ad;
}
.shell-mc-meta {
  color: #888;
  font: 10px Consolas, monospace;
  overflow-wrap: anywhere;
}
.shell-mc-notice {
  margin: 0;
  color: #9c9;
  font: 11px Arial, sans-serif;
}
.shell-mc-dirty {
  margin-left: 6px;
  padding: 1px 5px;
  background: #7a4a20;
  color: #ffd9a8;
  font: 10px Arial, sans-serif;
  font-style: normal;
}
.shell-mc-footer {
  display: flex;
  gap: 5px;
  flex-wrap: wrap;
  margin-top: auto;
  padding-top: 8px;
  border-top: 1px solid #111;
}
.shell-mc-footer .primary {
  background: #3d5070;
  border-color: #6f8fbf;
  color: #fff;
}
.shell-mc-footer button:disabled {
  opacity: 0.45;
}
.shell-drag-ghost {
  position: absolute;
  z-index: 55;
  padding: 3px 8px;
  background: #3d5070;
  border: 1px solid #6f8fbf;
  color: #fff;
  font: 12px Arial, sans-serif;
  pointer-events: none;
  white-space: nowrap;
}
.shell-tooltip {
  position: absolute;
  z-index: 60;
  pointer-events: none;
}
.shell-tooltip :deep(.preview) {
  padding: 0;
  background: transparent !important;
  border: 0;
  min-height: 0;
  text-align: left;
  overflow: visible;
}
.shell-tooltip :deep(.preview-meta),
.shell-tooltip :deep(.pixi-note) {
  display: none;
}
.shell-status {
  position: absolute;
  left: 4px;
  bottom: 2px;
  z-index: 40;
  color: #9ad;
  font: 11px Arial, sans-serif;
  pointer-events: none;
}
.shell-branchbar {
  position: absolute;
  right: 6px;
  bottom: 2px;
  z-index: 45;
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 2px 6px;
  background: rgba(34, 34, 34, 0.92);
  border: 1px solid #111;
  border-radius: 3px;
  color: #d8d8d8;
  font: 11px Arial, sans-serif;
}
.shell-branchbar select {
  height: 20px;
  background: #3a3a3a;
  color: #e8e8e8;
  border: 1px solid #555;
  font: 11px Arial, sans-serif;
}
.shell-branchbar button {
  height: 20px;
  padding: 0 6px;
  background: #3a3a3a;
  color: #e8e8e8;
  border: 1px solid #555;
  border-radius: 2px;
  font: 11px Arial, sans-serif;
  cursor: pointer;
}
.shell-branchbar button:disabled {
  opacity: 0.45;
  cursor: default;
}
.shell-branch-title {
  color: #9ad;
  letter-spacing: 0.4px;
}
.shell-branch-active {
  color: #f0b24a;
  font-weight: bold;
}
.shell-branchmanager {
  width: 420px;
  max-height: 620px;
  display: flex;
  flex-direction: column;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-branchmanager-body {
  padding: 8px;
  overflow: auto;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.shell-branch-choice {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 5px 8px;
  background: #3a3a3a;
  color: #e8e8e8;
  border: 1px solid #555;
  text-align: left;
  cursor: pointer;
}
.shell-branch-choice.active {
  border-color: #f0b24a;
  color: #f0d29a;
}
.shell-branch-current {
  color: #f0b24a;
  font-size: 11px;
}
.shell-publish-settings {
  width: 500px;
  max-height: 720px;
  display: flex;
  flex-direction: column;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-publish-body {
  padding: 8px;
  overflow: auto;
}
.shell-publish-body > label,
.shell-publish-row > label {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 3px 0;
}
.shell-publish-body input:not([type='checkbox']),
.shell-publish-body select {
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 2px 4px;
  font: 12px Arial, sans-serif;
  min-width: 0;
}
.shell-publish-body > label input {
  flex: 1;
}
.shell-publish-row {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
}
.shell-publish-row input[type='number'] {
  width: 64px;
}
.shell-publish-body fieldset {
  border: 1px solid #3a3a3a;
  margin: 6px 0;
  padding: 4px 8px;
}
.shell-publish-body legend {
  color: #9ad;
}
.shell-publish-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 6px 8px;
  border-top: 1px solid #111;
}
.shell-publish-actions button {
  background: #3d5070;
  color: #fff;
  border: 1px solid #6f8fbf;
  padding: 2px 12px;
}
.shell-json {
  width: 560px;
  height: 380px;
  display: flex;
  flex-direction: column;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
}
.shell-json-head {
  height: 24px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 6px;
  background: #383838;
}
.shell-json textarea {
  flex: 1;
  margin: 4px;
  box-sizing: border-box;
  resize: none;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 12px Consolas, monospace;
  padding: 6px;
}
.shell-json-actions {
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 6px;
}
.shell-json-save {
  padding: 2px 12px;
}
.shell-json-error {
  color: #ff8888;
}
.shell-modal {
  position: absolute;
  inset: 0;
  z-index: 30;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, 0.45);
}
.shell-dialog {
  position: relative;
  width: 494px;
  height: 351px;
}
.shell-drag {
  position: absolute;
  left: 0;
  right: 0;
  top: 0;
  height: 24px;
  z-index: 5;
  cursor: move;
}
.shell-create {
  width: 350px;
  height: 200px;
}
.shell-component-props {
  width: 430px;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #ddd;
  font-size: 12px;
}
.shell-component-props-body {
  padding: 8px 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.shell-component-props-hint {
  margin: 0 0 2px;
  color: #999;
}
.shell-component-prop {
  display: grid;
  grid-template-columns: 210px 1fr;
  align-items: center;
  gap: 8px;
}
.shell-component-prop select,
.shell-component-prop input[type='text'],
.shell-component-prop input:not([type]) {
  background: #1e1e1e;
  color: #ddd;
  border: 1px solid #111;
  height: 22px;
  box-sizing: border-box;
}
.shell-image-editor {
  width: 640px;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #ddd;
  font-size: 12px;
}
.shell-image-editor-body {
  display: grid;
  grid-template-columns: 320px 1fr;
  gap: 12px;
  padding: 10px;
}
.shell-image-editor-stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
}
.shell-image-editor-box {
  position: relative;
  background:
    repeating-conic-gradient(#242424 0% 25%, #2e2e2e 0% 50%) 50% / 12px 12px;
  border: 1px solid #111;
  overflow: hidden;
}
.shell-image-editor-box img {
  display: block;
  width: 100%;
  height: 100%;
  pointer-events: none;
  image-rendering: pixelated;
}
.shell-img-margin {
  position: absolute;
  background: rgba(80, 120, 190, 0.28);
  pointer-events: none;
}
.shell-img-rect {
  position: absolute;
  border: 1px dashed #7fb2ff;
  pointer-events: none;
  box-sizing: border-box;
}
.shell-img-line {
  position: absolute;
  background: #ffd166;
}
.shell-img-line.v {
  top: 0;
  bottom: 0;
  width: 7px;
  margin-left: -3px;
  cursor: ew-resize;
}
.shell-img-line.h {
  left: 0;
  right: 0;
  height: 7px;
  margin-top: -3px;
  cursor: ns-resize;
}
.shell-image-editor-side {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.shell-image-editor-row {
  display: grid;
  grid-template-columns: 70px 1fr;
  align-items: center;
  gap: 6px;
}
.shell-image-editor-row select {
  background: #1e1e1e;
  color: #ddd;
  border: 1px solid #111;
  height: 22px;
  box-sizing: border-box;
}
.shell-image-editor-side .shell-quick-grid {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}
.shell-image-editor-stretch {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.shell-image-editor-stretch-label {
  color: #999;
}
.shell-image-editor-preview {
  box-sizing: border-box;
  background:
    repeating-conic-gradient(#242424 0% 25%, #2e2e2e 0% 50%) 50% / 10px 10px;
  image-rendering: pixelated;
}
.shell-image-editor-hint {
  margin: 0;
  color: #999;
  line-height: 1.4;
}
.shell-package-dialog {
  width: 432px;
  height: auto;
  background: #2b2b2b;
  border: 1px solid #111;
}
.shell-package-foot {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 6px 8px;
  border-top: 1px solid #111;
  color: #bdbdbd;
  font: 11px Arial, sans-serif;
}
.shell-package-row {
  display: flex;
  align-items: center;
  gap: 6px;
}
.shell-package-row label {
  display: flex;
  align-items: center;
  gap: 4px;
}
.shell-package-row select,
.shell-package-path input {
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 2px 4px;
  font: 11px Arial, sans-serif;
}
.shell-package-file,
.shell-package-note {
  color: #8f8f8f;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.shell-package-path {
  display: flex;
  align-items: center;
  gap: 6px;
}
.shell-package-path input,
.shell-package-source {
  flex: 1;
  min-width: 0;
}
.shell-package-source {
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 2px 4px;
  font: 11px Arial, sans-serif;
}
.shell-package-error {
  color: #ff8a8a;
  white-space: normal;
}
.shell-new-project {
  width: 500px;
  height: 300px;
}
.shell-open-project {
  width: 460px;
}
.shell-canvas {
  width: 342px;
  height: 203px;
}
.shell-scrollsettings {
  width: 319px;
  height: 135px;
}
.shell-type-controller {
  position: absolute;
  z-index: 16;
  padding: 0 4px;
  border: 1px solid #666;
  background: #2b2b2b;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
  box-sizing: border-box;
}
.shell-bigtext {
  width: 871px;
  height: 453px;
}
.shell-arrange {
  width: 165px;
  height: 133px;
}
.shell-arrange-close {
  position: absolute;
  right: -10px;
  top: -12px;
  z-index: 8;
  width: 20px;
  height: 20px;
  padding: 0;
  background: #2b2b2b;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 14px Arial, sans-serif;
  cursor: pointer;
}
.shell-replace {
  width: 460px;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #d8d8d8;
  font: 12px Arial, sans-serif;
  padding: 4px;
  box-sizing: border-box;
}
.shell-replace label {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 10px 6px;
}
.shell-replace select {
  flex: 1;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 12px Arial, sans-serif;
  padding: 3px;
}
.shell-context-overlay {
  position: absolute;
  inset: 0;
  z-index: 80;
}
.shell-context-menu {
  position: absolute;
  min-width: 210px;
  display: flex;
  flex-direction: column;
  padding: 2px;
  background: #2b2b2b;
  border: 1px solid #111;
  box-shadow: 2px 2px 0 rgba(0, 0, 0, 0.45);
  font: 12px Arial, sans-serif;
}
.shell-context-menu button {
  padding: 5px 10px;
  background: transparent;
  color: #d8d8d8;
  border: 0;
  text-align: left;
  font: 12px Arial, sans-serif;
  cursor: pointer;
}
.shell-context-menu button:hover:not(:disabled) {
  background: #3d5070;
  color: #fff;
}
.shell-context-menu button:disabled {
  color: #777;
  cursor: default;
}
.shell-create-note {
  position: absolute;
  left: 8px;
  bottom: 4px;
  color: #d19036;
  font: 11px Arial, sans-serif;
}
.shell-listlayout {
  width: 293px;
  height: 103px;
}
.shell-listtree {
  width: 293px;
  height: 83px;
}
.shell-listitems {
  width: 688px;
  height: 500px;
}
.shell-listitems-rows {
  position: absolute;
  left: 12px;
  top: 79px;
  width: 663px;
  height: 372px;
  overflow-y: auto;
  overflow-x: hidden;
  background: #2b2b2b;
  z-index: 4;
}
.shell-listitems-row {
  position: relative;
  width: 650px;
  height: 21px;
  background: #2b2b2b;
}
.shell-listitems-row:nth-child(even) {
  background: #303030;
}
.shell-listitems-row.sel {
  background: #3d5070;
}
.shell-listitems-row input {
  position: absolute;
  top: 1px;
  height: 18px;
  box-sizing: border-box;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 0 3px;
  font: 11px Arial, sans-serif;
}
.shell-listitems-row input:focus {
  outline: 1px solid #6f8fbf;
}
.shell-listitems-row .fi-url {
  left: 28px;
  width: 160px;
}
.shell-listitems-row .fi-title {
  left: 195px;
  width: 124px;
}
.shell-listitems-row .fi-icon {
  left: 326px;
  width: 169px;
}
.shell-listitems-row .fi-name {
  left: 501px;
  width: 99px;
}
.shell-listitems-row .fi-level {
  left: 607px;
  width: 38px;
}
.shell-listitems-index {
  position: absolute;
  left: 0;
  top: 2px;
  width: 26px;
  text-align: center;
  color: #bdbdbd;
  font: 11px Arial, sans-serif;
}
.shell-listitems-empty {
  padding: 12px;
  color: #888;
  font: 12px Arial, sans-serif;
}

.shell-branchpackage {
  width: 430px;
  background: #2b2b2b;
  border: 1px solid #111;
  color: #ddd;
  font: 12px Arial, sans-serif;
}
.shell-branchpackage-body {
  padding: 10px 12px;
}
.shell-branchpackage-body label {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 8px 0;
}
.shell-branchpackage-body select,
.shell-branchpackage-body input {
  flex: 1;
  min-width: 0;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 2px 4px;
  font: 12px Arial, sans-serif;
}
.shell-branchpackage-hint {
  margin: 0 0 6px;
  color: #999;
  line-height: 1.5;
}
.shell-branchpackage-list {
  margin-top: 8px;
  border-top: 1px solid #3a3a3a;
  padding-top: 6px;
}
.shell-branchpackage-title {
  color: #bdbdbd;
  margin-bottom: 4px;
}
.shell-branchpackage-row {
  display: flex;
  gap: 10px;
  padding: 2px 0;
  color: #ccc;
}
.shell-branchpackage-file {
  color: #888;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.shell-branchpackage-error {
  margin: 6px 0 0;
  color: #e08a8a;
}
.shell-branchpackage-notice {
  margin: 6px 0 0;
  color: #8fc08f;
}
.shell-fonteditor {
  width: 650px;
  height: 522px;
}
.shell-fonteditor-rows {
  position: absolute;
  left: 10px;
  top: 50px;
  width: 450px;
  height: 350px;
  overflow-y: auto;
  overflow-x: hidden;
  background: #2b2b2b;
  z-index: 4;
}
.shell-fonteditor-row {
  position: relative;
  width: 430px;
  height: 21px;
  background: #2b2b2b;
}
.shell-fonteditor-row:nth-child(even) {
  background: #303030;
}
.shell-fonteditor-row.sel {
  background: #3d5070;
}
.shell-fonteditor-row input {
  position: absolute;
  top: 1px;
  height: 18px;
  box-sizing: border-box;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  padding: 0 3px;
  font: 11px Arial, sans-serif;
}
.shell-fonteditor-row input:focus {
  outline: 1px solid #6f8fbf;
}
.shell-fonteditor-row .fe-res {
  position: absolute;
  left: 1px;
  top: 3px;
  width: 180px;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  color: #bdbdbd;
  font: 11px Arial, sans-serif;
}
.shell-fonteditor-row .fe-char {
  left: 184px;
  width: 60px;
  text-align: center;
}
.shell-fonteditor-row .fe-xoffset {
  left: 245px;
  width: 60px;
}
.shell-fonteditor-row .fe-yoffset {
  left: 307px;
  width: 60px;
}
.shell-fonteditor-row .fe-xadvance {
  left: 370px;
  width: 60px;
}
.shell-fonteditor-preview {
  position: absolute;
  left: 470px;
  top: 53px;
  width: 166px;
  height: 343px;
  object-fit: contain;
  image-rendering: pixelated;
  pointer-events: none;
  z-index: 3;
}
.shell-fonteditor-add {
  position: absolute;
  left: 10px;
  top: 482px;
  width: 158px;
  height: 25px;
  display: flex;
  gap: 4px;
  z-index: 5;
}
.shell-fonteditor-add select {
  flex: 1;
  min-width: 0;
  background: #1e1e1e;
  color: #d8d8d8;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
}
.shell-fonteditor-add button {
  padding: 0 6px;
  background: #3a3a3a;
  color: #ddd;
  border: 1px solid #111;
  font: 11px Arial, sans-serif;
}
.shell-fonteditor-add button:disabled {
  opacity: 0.5;
}
.shell-fonteditor-empty {
  padding: 12px;
  color: #888;
  font: 12px Arial, sans-serif;
}
.shell-modal-error {
  position: absolute;
  left: 8px;
  right: 8px;
  bottom: 4px;
  color: #ff8888;
  font: 11px Arial, sans-serif;
  pointer-events: none;
}
.shell-prefs {
  width: 587px;
  height: 465px;
}
.shell-settings {
  width: 600px;
  height: 500px;
}
:deep(.shell-dialog .preview) {
  padding: 0;
  background: transparent !important;
  border: 0;
  min-height: 0;
  text-align: left;
  overflow: visible;
}
:deep(.shell-dialog .canvas-box) {
  display: block;
}
:deep(.shell-dialog .preview-meta),
:deep(.shell-dialog .pixi-note) {
  display: none;
}
:deep(.shell-popup .preview) {
  padding: 0;
  background: transparent !important;
  border: 0;
  min-height: 0;
  text-align: left;
  overflow: visible;
}
:deep(.shell-popup .canvas-box) {
  display: block;
}
:deep(.shell-popup .preview-meta),
:deep(.shell-popup .pixi-note) {
  display: none;
}
.shell-error {
  padding: 12px;
  color: #f88;
  font: 12px/1.5 ui-monospace, monospace;
}
</style>
