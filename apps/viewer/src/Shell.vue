<script setup lang="ts">
/**
 * P4.0：官方编辑器 MainView 作为应用壳。
 *
 * 这是壳，不是完整编辑器：MainView 的 menu/toolbar 先通过命令总线接出来；
 * 业务命令的完整实现仍在 Rust / 后续 P4.1/P4.2。
 */
import { nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { api, type Comp } from './api'
import Stage from './Stage.vue'

const params = new URLSearchParams(location.search)
const project = params.get('project') ?? 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const pkg = params.get('package') ?? 'Builder'
const component = params.get('component') ?? 'MainView.xml'

const comp = ref<Comp | null>(null)
const error = ref('')
const ready = ref(false)
const lastHit = ref<unknown>(null)
const lastCommand = ref<unknown>(null)
const hits: unknown[] = []
// 官方 editor 的 MenuBar 是代码 AddItem；这里用 strings2 的顶层菜单名复刻。
// 菜单项点击只进命令总线；PopupMenu 的展开留给 P4.2 的 popup/window 层。
const MENU_LABELS = ['File', 'Edit', 'View', 'Help']
type MenuSpot = { x: number; y: number; w: number; h: number; label: string; command: string }
const menuSpots = ref<MenuSpot[]>([])
const lastMenu = ref<MenuSpot | null>(null)

type ShellCommand = {
  name: string
  payload?: unknown
  at: string
  result?: unknown
}

async function dispatch(name: string, payload?: unknown): Promise<ShellCommand> {
  const at = new Date().toISOString()
  let result: unknown = null
  try {
    if (name === 'validate') result = await api.validate(project)
    else if (name === 'info') result = await api.info(project)
    else if (name === 'open') {
      await load()
      result = { component: comp.value?.component ?? component }
    } else {
      // P4.0 命令总线：先保证 UI 动作可被观测/替换，具体编辑命令在 P4.1+ 接。
      result = { stub: true, command: name }
    }
  } catch (e) {
    result = { error: e instanceof Error ? e.message : String(e) }
  }
  const cmd: ShellCommand = { name, payload, at, result }
  lastCommand.value = cmd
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
  tbReload: 'reload',
  tbBranch: 'branch',
  tbLang: 'lang',
}

/** Stage 的 UI 事件：最深 depth=1 组件名（tbSave 等）→ 命令总线。 */
function onHit(p: { raw: any; owner: any }) {
  lastHit.value = p
  const raw = p.raw
  if (raw?.component === 'Basic/MenuBarItem.xml') {
    if (!menuSpots.value.length) buildMenuSpots()
    const spot = menuSpots.value.find((s) => raw.x >= s.x && raw.x <= s.x + s.w)
    if (spot) {
      lastMenu.value = spot
      void dispatch(spot.command)
      return
    }
  }
  const name = p.owner?.name ?? p.raw?.name ?? ''
  const cmd = TOOLBAR_COMMANDS[name]
  if (cmd) void dispatch(`toolbar.${cmd}`)
}

function buildMenuSpots() {
  const scene = (window as any).__reaScene as any[] | undefined
  if (!scene) return
  const titles = scene
    .filter((s) => s.component === 'Basic/MenuBarItem.xml' && s.name === 'title')
    .sort((a, b) => a.x - b.x)
  menuSpots.value = titles.slice(0, MENU_LABELS.length).map((s, i) => ({
    x: s.x,
    y: s.y,
    w: s.w,
    h: s.h,
    label: MENU_LABELS[i],
    command: `menu.${MENU_LABELS[i].toLowerCase()}`,
  }))
}

function onKey(e: KeyboardEvent) {
  if (!ready.value) return
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
    e.preventDefault()
    void dispatch('save')
  } else if (e.key === 'F9') {
    e.preventDefault()
    void dispatch('publish')
  } else if (e.key === 'F5') {
    e.preventDefault()
    void dispatch('test')
  }
}

onMounted(async () => {
  await load()
  await nextTick()
  setTimeout(() => {
    const set = (window as any).__reaSetListItems
    if (typeof set === 'function') set('list', MENU_LABELS.map((title) => ({ title })))
    setTimeout(buildMenuSpots, 300)
  }, 300)
  window.addEventListener('keydown', onKey)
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
    hits,
    dispatch,
    commands: [
      'validate',
      'info',
      'open',
      'save',
      'saveAll',
      'publish',
      'test',
      'toolbar.newPackage',
      'toolbar.import',
      'toolbar.save',
      'toolbar.saveAll',
      'toolbar.publish',
      'toolbar.test',
      'menu.file',
      'menu.edit',
      'menu.view',
      'menu.help',
    ],
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  delete (window as any).__reaShell
})
</script>

<template>
  <div class="shell">
    <Stage
      v-if="comp"
      :comp="comp"
      :project="project"
      :pkg="comp.package ?? pkg"
      :selected-ids="[]"
      @select="onSelect"
      @hit="onHit"
    />
    <div v-if="error" class="shell-error">{{ error }}</div>
  </div>
</template>

<style scoped>
.shell {
  width: 1200px;
  height: 800px;
  margin: 0 auto;
  background: #383838;
  overflow: hidden;
}
:deep(.preview) {
  padding: 0;
  background: #383838 !important;
  border: 0;
  min-height: 0;
  text-align: left;
  overflow: visible;
}
:deep(.canvas-box) {
  display: block;
}
:deep(.preview-meta),
:deep(.pixi-note) {
  display: none;
}
.shell-error {
  padding: 12px;
  color: #f88;
  font: 12px/1.5 ui-monospace, monospace;
}
</style>
