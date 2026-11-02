<script setup lang="ts">
/**
 * P4.0：官方编辑器 MainView 作为应用壳。
 *
 * 这是壳，不是完整编辑器：MainView 的 menu/toolbar 先通过命令总线接出来；
 * 业务命令的完整实现仍在 Rust / 后续 P4.1/P4.2。
 */
import { onBeforeUnmount, onMounted, ref } from 'vue'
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
  lastHit.value = hit
  hits.push(hit)
  if (hits.length > 100) hits.shift()
}

// 官方 Toolbar 在 MainView 的 y=23；按钮坐标来自 Toolbar.xml。
// 这是 P4.0 的最小点击->命令桥；正式 UI 事件在 P4.1 接。
const TOOLBAR: { x: number; y: number; w: number; h: number; name: string }[] = [
  { x: 2, y: 24, w: 28, h: 24, name: 'toolbar.newPackage' },
  { x: 263, y: 24, w: 28, h: 24, name: 'toolbar.import' },
  { x: 302, y: 24, w: 28, h: 24, name: 'toolbar.save' },
  { x: 332, y: 24, w: 28, h: 24, name: 'toolbar.saveAll' },
  { x: 368, y: 24, w: 28, h: 24, name: 'toolbar.publish' },
  { x: 469, y: 24, w: 28, h: 24, name: 'toolbar.test' },
]

let canvasEl: HTMLCanvasElement | null = null
function onCanvasPointer(e: PointerEvent) {
  if (!canvasEl || !ready.value) return
  const r = canvasEl.getBoundingClientRect()
  const x = ((e.clientX - r.left) / r.width) * 1200
  const y = ((e.clientY - r.top) / r.height) * 800
  const hit = TOOLBAR.find((it) => x >= it.x && x < it.x + it.w && y >= it.y && y < it.y + it.h)
  if (hit) void dispatch(hit.name)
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

function bindCanvas() {
  canvasEl = document.querySelector('.preview canvas') as HTMLCanvasElement | null
  canvasEl?.addEventListener('pointerdown', onCanvasPointer, true)
}

onMounted(async () => {
  await load()
  bindCanvas()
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
    ],
  }
})

onBeforeUnmount(() => {
  canvasEl?.removeEventListener('pointerdown', onCanvasPointer, true)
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
