<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { api, type Command, type Comp, type Elem, type Info, type Issue, type Res } from './api'
import Stage from './Stage.vue'

const STORAGE_KEY = 'fgui.project'

const params = new URLSearchParams(location.search)
const pageState = ref<Record<string, string>>(parsePageQuery(params.get('page') ?? ''))
const project = ref(params.get('project') ?? localStorage.getItem(STORAGE_KEY) ?? 'C:/Temp/fgui-p1')
const info = ref<Info | null>(null)
const currentPkg = ref('')
const resources = ref<Res[]>([])
const filter = ref('')
const comp = ref<Comp | null>(null)
const selected = ref<Elem | null>(null)
const issues = ref<Issue[]>([])
const error = ref('')
const notice = ref('')
const busy = ref(false)
const saving = ref(false)

const draft = ref<Record<string, string>>({})
// P2 命令栈：每项是一批「可以撤销上一步」的命令；重做栈由撤销的返回值填。
const undoStack = ref<Command[][]>([])
const redoStack = ref<Command[][]>([])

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
  try {
    localStorage.setItem(STORAGE_KEY, project.value)
    info.value = await api.info(project.value)
    const first = params.get('package') ?? Object.keys(info.value.packages)[0] ?? ''
    // 指定了 component 时不要再先打开包内第一个组件：两次异步 render 会叠画
    if (first) await pickPackage(first, !params.get('component'))
    const want = params.get('component')
    if (want) await openComponent(want)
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
  selected.value = null
  const r = await api.resources(project.value, name, 'component')
  resources.value = r.resources
  if (openFirst && r.resources.length) await openComponent(r.resources[0].name)
}

async function openComponent(name: string) {
  error.value = ''
  notice.value = ''
  try {
    comp.value = await api.component(project.value, currentPkg.value, name)
    prunePages()
    selected.value = comp.value.elements[0] ?? null
  } catch (e) {
    error.value = String(e instanceof Error ? e.message : e)
  }
}

// 统一走 /api/commands：返回逆命令，直接进撤销栈。成功时刷新组件并保留选中。
async function applyCommands(cmds: Command[], label: string) {
  busy.value = true
  error.value = ''
  notice.value = ''
  try {
    const rep = await api.commands({ project: project.value, commands: cmds })
    if (rep.rolled_back) {
      error.value = '写入被回滚：校验发现新错误'
      return null
    }
    if (!rep.written) {
      error.value = '未写入'
      return null
    }
    const keep = selected.value?.id
    if (comp.value) {
      comp.value = await api.component(project.value, currentPkg.value, comp.value.component)
      selected.value = (keep && comp.value.elements.find((e) => e.id === keep)) || comp.value.elements[0] || null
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
      package: currentPkg.value,
      component: comp.value.component,
      element: selected.value.id || selected.value.name,
      attrs,
    },
  ]
  const rep = await applyCommands(cmds, `已写入 ${Object.keys(attrs).length} 个属性`)
  if (rep) {
    undoStack.value.push(rep.inverse)
    redoStack.value = []
  }
  saving.value = false
}

async function undo() {
  if (busy.value) return
  const cmds = undoStack.value.pop()
  if (!cmds) return
  const rep = await applyCommands(cmds, '已撤销')
  if (rep) redoStack.value.push(rep.inverse)
  else undoStack.value.push(cmds)
}

async function redo() {
  if (busy.value) return
  const cmds = redoStack.value.pop()
  if (!cmds) return
  const rep = await applyCommands(cmds, '已重做')
  if (rep) undoStack.value.push(rep.inverse)
  else redoStack.value.push(cmds)
}

function onCanvasSelect(id: string) {
  const el = comp.value?.elements.find((e) => e.id === id)
  if (el) selected.value = el
}

async function onCanvasMove(p: { id: string; x: number; y: number }) {
  if (!comp.value || busy.value) return
  const el = comp.value.elements.find((e) => e.id === p.id)
  if (!el) return
  const cmds: Command[] = [
    {
      type: 'set',
      package: currentPkg.value,
      component: comp.value.component,
      element: p.id,
      attrs: { xy: `${p.x},${p.y}` },
    },
  ]
  const rep = await applyCommands(cmds, `已移动 → ${p.x},${p.y}`)
  if (rep) {
    undoStack.value.push(rep.inverse)
    redoStack.value = []
  }
}

function onKey(e: KeyboardEvent) {
  if (!(e.ctrlKey || e.metaKey)) return
  const t = e.target as HTMLElement | null
  if (t && /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)) return
  const k = e.key.toLowerCase()
  if (k === 'z') {
    e.preventDefault()
    if (e.shiftKey) redo()
    else undo()
  } else if (k === 'y') {
    e.preventDefault()
    redo()
  }
}

function revert() {
  if (selected.value) draft.value = { ...selected.value.attrs }
}

onMounted(() => {
  window.addEventListener('keydown', onKey)
  open()
})
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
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
        </template>
      </div>

      <div class="col">
        <div class="section-title">预览</div>
        <Stage
          :comp="comp"
          :project="project"
          :pkg="currentPkg"
          :pages="pageState"
          :selected-id="selected?.id"
          @select="onCanvasSelect"
          @move="onCanvasMove"
        />
        <div class="section-title">
          {{ comp ? `${currentPkg} / ${comp.component}` : '元素' }}
          <span v-if="comp" style="color: var(--dim); text-transform: none; letter-spacing: 0">
            · {{ comp.elements.length }} 个
          </span>
        </div>
        <div v-if="error" class="empty" style="color: var(--red)">{{ error }}</div>
        <div v-else-if="!comp" class="empty">左侧选一个组件</div>
        <div class="elems">
          <div
            v-for="e in comp?.elements ?? []"
            :key="e.id + e.depth"
            class="elem"
            :class="{ active: selected === e }"
            :style="{ paddingLeft: `${10 + (e.depth - 1) * 14}px` }"
            @click="selected = e"
          >
            <span class="kind">{{ e.kind }}</span>
            <span class="name">{{ e.name }}</span>
            <span class="id">{{ e.id }}</span>
          </div>
        </div>
      </div>

      <div class="col">
        <div class="section-title">
          属性 · {{ selected?.name ?? '' }}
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
  </div>
</template>
