<script setup lang="ts">
/**
 * P4.0：官方编辑器 MainView 作为应用壳。
 *
 * 这是壳，不是完整编辑器：MainView 的 menu/toolbar 先通过命令总线接出来；
 * 业务命令的完整实现仍在 Rust / 后续 P4.1/P4.2。
 */
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { api, type Command, type Comp } from './api'
import Stage from './Stage.vue'

const params = new URLSearchParams(location.search)
const project = params.get('project') ?? 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const pkg = params.get('package') ?? 'Builder'
const component = params.get('component') ?? 'MainView.xml'
const showLibrary = params.get('library') === '1'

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
type MenuItem = { title: string; command: string }
type PopupState = { menu: string; x: number; y: number; items: MenuItem[] }
const MENU_ITEMS: Record<string, MenuItem[]> = {
  File: [
    { title: 'New Project', command: 'menu.file.newProject' },
    { title: 'Open Project...', command: 'menu.file.openProject' },
    { title: 'Publish', command: 'menu.file.publish' },
    { title: 'Project Settings...', command: 'menu.file.projectSettings' },
  ],
  Edit: [
    { title: 'Undo', command: 'menu.edit.undo' },
    { title: 'Redo', command: 'menu.edit.redo' },
    { title: 'Cut', command: 'menu.edit.cut' },
    { title: 'Preferences...', command: 'menu.edit.preferences' },
  ],
  View: [
    { title: 'Zoom In', command: 'menu.view.zoomIn' },
    { title: 'Zoom Out', command: 'menu.view.zoomOut' },
    { title: 'Reset Zoom', command: 'menu.view.resetZoom' },
    { title: 'Settings JSON...', command: 'menu.view.settingsJson' },
  ],
  Help: [{ title: 'About FairyGUI Editor', command: 'menu.help.about' }],
}
const popup = ref<PopupState | null>(null)
const popupComp = ref<Comp | null>(null)
const about = ref<Comp | null>(null)
const prefs = ref<Comp | null>(null)
const settings = ref<Comp | null>(null)
const redoCommands = ref<Command[] | null>(null)
const library = ref<Comp | null>(null)
const libraryStage = ref<any>(null)
const selectedLibraryIndex = ref(-1)
const settingsJson = ref<string | null>(null)
const settingsJsonName = ref('Adaptation')
const settingsJsonError = ref('')
type LibraryRow = { title: string; level: string; resource?: { package: string; name: string; file: string } }
const libraryRows = ref<LibraryRow[]>([])
const lastLibraryHit = ref<{ index: number; at: number } | null>(null)
type DocTab = { key: string; name: string; comp: Comp }
const docs = ref<DocTab[]>([])
const activeDoc = ref(-1)
const doc = computed<Comp | null>(() => (activeDoc.value >= 0 ? docs.value[activeDoc.value]?.comp ?? null : null))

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
    } else if (name === 'publish' || name === 'toolbar.publish' || name === 'menu.file.publish') {
      result = await api.publish({
        project,
        package: 'Basic',
        out: '_rea-shell-publish/Basic.bytes',
      })
    } else if (name === 'undo' || name === 'menu.edit.undo' || name === 'toolbar.undo') {
      const r = await api.undo(project)
      const inv = (r.report as any)?.inverse
      redoCommands.value = r.undone && Array.isArray(inv) ? (inv as Command[]) : null
      result = r
    } else if (name === 'redo' || name === 'menu.edit.redo' || name === 'toolbar.redo') {
      if (!redoCommands.value?.length) result = { redone: false, reason: 'no-undo' }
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
      name === 'toolbar.save' ||
      name === 'toolbar.saveAll' ||
      name === 'menu.file.save'
    ) {
      const v = await api.validate(project)
      result = { saved: true, errors: v.errors, total: v.total, mode: 'validate' }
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

/** P4.11：真实工程 → LibraryView 的包/目录树（资源叶暂不展开）。 */
async function buildLibraryItems(): Promise<Record<string, string>[]> {
  const { resources } = await api.resources(project)
  const byPkg = new Map<string, Map<string, { name: string; file: string }[]>>()
  for (const r of resources) {
    const paths = byPkg.get(r.package) ?? new Map<string, { name: string; file: string }[]>()
    const arr = paths.get(r.path) ?? []
    arr.push({ name: r.name, file: r.file ?? '' })
    paths.set(r.path, arr)
    byPkg.set(r.package, paths)
  }
  const items: Record<string, string>[] = []
  const rows: LibraryRow[] = []
  const push = (row: LibraryRow) => {
    rows.push(row)
    items.push({ title: row.title, level: row.level })
  }
  for (const pkgName of [...byPkg.keys()].sort()) {
    push({ title: pkgName, level: '0' })
    const paths = byPkg.get(pkgName) ?? new Map<string, { name: string; file: string }[]>()
    const rootRows = paths.get('/') ?? []
    for (const r of [...rootRows].sort((a, b) => a.name.localeCompare(b.name))) {
      push({ title: r.name, level: '1', resource: { package: pkgName, name: r.name, file: r.file } })
    }
    const keys = [...paths.keys()]
      .filter((p) => p && p !== '/')
      .sort((a, b) => a.localeCompare(b))
    for (const p of keys) {
      const segs = p.split('/').filter(Boolean)
      const rowsAt = paths.get(p) ?? []
      push({ title: `${segs[segs.length - 1] ?? p} (${rowsAt.length})`, level: String(segs.length) })
      for (const r of [...rowsAt].sort((a, b) => a.name.localeCompare(b.name))) {
        push({
          title: r.name,
          level: String(segs.length + 1),
          resource: { package: pkgName, name: r.name, file: r.file },
        })
      }
    }
  }
  libraryRows.value = rows
  ;(window as any).__reaLibraryRows = rows
  return items
}

async function openDoc(r: { package: string; name: string; file: string }) {
  const key = `${r.package}/${r.name}`
  const existing = docs.value.findIndex((d) => d.key === key)
  if (existing >= 0) {
    activeDoc.value = existing
    return
  }
  try {
    const c = await api.component(project, r.package, r.name)
    docs.value.push({ key, name: r.name, comp: c })
    activeDoc.value = docs.value.length - 1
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
}

async function refreshLibrary() {
  const items = await buildLibraryItems()
  await nextTick()
  libraryStage.value?.setListItems?.('treeView', items)
}

function onLibraryHit(p: { raw: any; owner: any }) {
  const owner = String(p.owner?.name ?? (p as any).comp?.name ?? '')
  if (owner === 'btnCollapseAll') {
    libraryStage.value?.collapseAllTrees?.()
    return
  }
  if (owner === 'btnRefresh') {
    void refreshLibrary()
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
    void openDoc(row.resource)
    return
  }
  lastLibraryHit.value = { index: idx, at: now }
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
  if (popup.value && raw?.component !== 'Basic/MenuBarItem.xml') closePopup()
  if (raw?.component === 'Basic/MenuBarItem.xml') {
    if (!menuSpots.value.length) buildMenuSpots()
    const spot = menuSpots.value.find((s) => raw.x >= s.x && raw.x <= s.x + s.w)
    if (spot) {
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

async function openMenu(spot: MenuSpot) {
  if (popup.value?.menu === spot.label) {
    closePopup()
    return
  }
  const items = MENU_ITEMS[spot.label] ?? []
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
    const set = (window as any).__reaSetListItems
    if (typeof set === 'function') set('list', items.map((it) => ({ title: it.title })))
  }, 250)
}

function closePopup() {
  popup.value = null
  popupComp.value = null
}

function popupScrollOffset(): number {
  const rows = (window as any).__reaListScroll?.() as [string, number][] | undefined
  return Array.isArray(rows) && rows.length ? rows[0][1] : 0
}

function onPopupHit(p: { raw: any; owner: any }) {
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
  void dispatch(item.command)
  closePopup()
  if (item.command === 'menu.help.about') void openAbout()
  if (item.command === 'menu.edit.preferences') void openPrefs()
  if (item.command === 'menu.file.projectSettings') void openSettings()
  if (item.command === 'menu.view.settingsJson') void openSettingsJson()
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

async function openSettings() {
  try {
    settings.value = await api.component(project, 'Builder', 'ProjectSettingsDialog.xml')
  } catch {
    settings.value = null
  }
}

function closeSettings() {
  settings.value = null
}

async function openSettingsJson() {
  try {
    settingsJsonName.value = 'Adaptation'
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
  } catch (e) {
    settingsJsonError.value = e instanceof Error ? e.message : String(e)
  }
}

function onModalHit(p: { raw: any; owner: any }) {
  // AboutDialog 的关闭按钮在 (392,310)，按钮实例名 n14；坐标兜底避免依赖内部命名。
  const raw = p.raw
  if (p.owner?.name === 'n14' || (raw && raw.x >= 380 && raw.y >= 300)) closeAbout()
}

function onKey(e: KeyboardEvent) {
  if (!ready.value) return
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
  } else if (e.key === 'Escape' && (settingsJson.value !== null || doc.value || settings.value || prefs.value || about.value || popup.value)) {
    e.preventDefault()
    if (settingsJson.value !== null) closeSettingsJson()
    else if (doc.value) closeDoc()
    else if (settings.value) closeSettings()
    else if (prefs.value) closePrefs()
    else if (about.value) closeAbout()
    else closePopup()
  }
}

onMounted(async () => {
  await load()
  if (showLibrary) {
    try {
      library.value = await api.component(project, 'Builder', 'LibraryView.xml')
      const treeItems = await buildLibraryItems()
      await nextTick()
      setTimeout(() => libraryStage.value?.setListItems?.('treeView', treeItems), 400)
    } catch {
      library.value = null
    }
  }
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
    get doc() {
      return doc.value
    },
    get selectedLibraryIndex() {
      return selectedLibraryIndex.value
    },
    get settingsJson() {
      return settingsJson.value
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
      ...Object.values(MENU_ITEMS).flat().map((it) => it.command),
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
    <div class="shell-stage">
      <Stage
        v-if="comp"
        :comp="comp"
        :project="project"
        :pkg="comp.package ?? pkg"
        :selected-ids="[]"
        @select="onSelect"
        @hit="onHit"
      />
    </div>
    <div v-if="showLibrary && library" class="shell-library">
      <Stage
        ref="libraryStage"
        :comp="library"
        :project="project"
        pkg="Builder"
        :selected-ids="[]"
        :transparent="true"
        :list-scroll="true"
        :tree-selected="selectedLibraryIndex"
        @hit="onLibraryHit"
      />
    </div>
    <div v-if="doc" class="shell-doc">
      <div class="shell-doc-head">
        <div class="shell-doc-tabs">
          <div
            v-for="(d, i) in docs"
            :key="d.key"
            class="shell-doc-tab"
            :class="{ active: i === activeDoc }"
            @click="activeDoc = i"
          >
            <span>{{ d.name }}</span>
            <button class="shell-doc-tab-close" @click.stop="closeDoc(i)">×</button>
          </div>
        </div>
        <button class="shell-doc-close" @click="closeDoc()">×</button>
      </div>
      <Stage
        :comp="doc"
        :project="project"
        :pkg="doc.package"
        :selected-ids="[]"
        :transparent="true"
      />
    </div>
    <div
      v-if="popup && popupComp"
      class="shell-popup"
      :style="{ left: popup.x + 'px', top: popup.y + 'px' }"
    >
      <Stage
        :comp="popupComp"
        :project="project"
        pkg="Basic"
        :selected-ids="[]"
        :transparent="true"
        :list-scroll="true"
        @hit="onPopupHit"
      />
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
      <div class="shell-dialog shell-settings">
        <Stage
          :comp="settings"
          :project="project"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
        />
      </div>
    </div>
    <div v-if="prefs" class="shell-modal" @pointerdown.self="closePrefs">
      <div class="shell-dialog shell-prefs">
        <Stage
          :comp="prefs"
          :project="project"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
        />
      </div>
    </div>
    <div v-if="about" class="shell-modal" @pointerdown.self="closeAbout">
      <div class="shell-dialog">
        <Stage
          :comp="about"
          :project="project"
          pkg="Builder"
          :selected-ids="[]"
          :transparent="true"
          @hit="onModalHit"
        />
      </div>
    </div>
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
  left: 0;
  top: 22px;
  width: 300px;
  height: 640px;
  z-index: 10;
  background: #2b2b2b;
  border-right: 1px solid #111;
  overflow: hidden;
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
  left: 300px;
  top: 22px;
  right: 0;
  bottom: 0;
  z-index: 15;
  background: #383838;
  border-left: 1px solid #111;
  overflow: auto;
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
  width: 494px;
  height: 351px;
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
