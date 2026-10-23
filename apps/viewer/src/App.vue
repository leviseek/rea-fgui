<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { api, type Comp, type Elem, type Info, type Issue, type Res } from './api'

const STORAGE_KEY = 'fgui.project'

const project = ref(localStorage.getItem(STORAGE_KEY) ?? 'C:/Temp/fgui-p1')
const info = ref<Info | null>(null)
const currentPkg = ref('')
const resources = ref<Res[]>([])
const filter = ref('')
const comp = ref<Comp | null>(null)
const selected = ref<Elem | null>(null)
const issues = ref<Issue[]>([])
const error = ref('')
const busy = ref(false)

const packages = computed(() => Object.keys(info.value?.packages ?? {}))
const components = computed(() =>
  resources.value.filter((r) => r.name.toLowerCase().includes(filter.value.toLowerCase())),
)
const selectedAttrs = computed(() =>
  selected.value ? Object.entries(selected.value.attrs).sort(([a], [b]) => a.localeCompare(b)) : [],
)
const errorCount = computed(() => issues.value.filter((i) => i.level === 'error').length)

async function open() {
  busy.value = true
  error.value = ''
  try {
    localStorage.setItem(STORAGE_KEY, project.value)
    info.value = await api.info(project.value)
    const first = Object.keys(info.value.packages)[0] ?? ''
    if (first) await pickPackage(first)
    const v = await api.validate(project.value)
    issues.value = v.issues
  } catch (e) {
    error.value = String(e instanceof Error ? e.message : e)
  } finally {
    busy.value = false
  }
}

async function pickPackage(name: string) {
  currentPkg.value = name
  comp.value = null
  selected.value = null
  const r = await api.resources(project.value, name, 'component')
  resources.value = r.resources
  if (r.resources.length) await openComponent(r.resources[0].name)
}

async function openComponent(name: string) {
  error.value = ''
  try {
    comp.value = await api.component(project.value, currentPkg.value, name)
    selected.value = comp.value.elements[0] ?? null
  } catch (e) {
    error.value = String(e instanceof Error ? e.message : e)
  }
}

onMounted(open)
</script>

<template>
  <div class="layout">
    <div class="top">
      <input v-model="project" placeholder="FGUI 工程目录（含 assets/ 与 *.fairy）" @keyup.enter="open" />
      <button :disabled="busy" @click="open">{{ busy ? '打开中…' : '打开' }}</button>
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
        <div class="section-title">
          {{ comp ? `${currentPkg} / ${comp.component}` : '元素' }}
          <span v-if="comp" style="color: var(--dim); text-transform: none; letter-spacing: 0">
            · {{ comp.elements.length }} 个
          </span>
        </div>
        <div v-if="error" class="empty" style="color: var(--red)">{{ error }}</div>
        <div v-else-if="!comp" class="empty">左侧选一个组件</div>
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

      <div class="col">
        <div class="section-title">{{ selected ? `属性 · ${selected.name}` : '属性' }}</div>
        <div v-if="!selected" class="empty">选一个元素</div>
        <div v-else class="attrs">
          <div v-for="[k, v] in selectedAttrs" :key="k" class="attr">
            <span class="k">{{ k }}</span>
            <span class="v">{{ v }}</span>
          </div>
        </div>

        <template v-if="comp && comp.controllers.length">
          <div class="section-title">控制器</div>
          <div v-for="c in comp.controllers" :key="c.name" class="attr" style="padding: 4px 10px">
            <span class="k">{{ c.name }}</span>
            <span class="v">{{ c.pages }}</span>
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
