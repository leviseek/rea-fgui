export interface PackageInfo {
  id: string
  resources: number
  kinds: Record<string, number>
}

export interface Info {
  root: string
  /** 当前活跃分支；空/缺省 = 主干 */
  branch?: string | null
  branches?: string[]
  packages: Record<string, PackageInfo>
  validation: { errors: number; total: number }
}

export interface Res {
  package: string
  id: string
  name: string
  kind: string
  path: string
  exported: boolean
  file: string | null
  exists: boolean
  width?: number | null
  height?: number | null
  /** 缩放方式：`9grid` / `tile` / null */
  scale?: string | null
  /** 九宫格切片 x,y,w,h（源图像素） */
  scale9?: number[] | null
  require?: string[]
  atlasNames?: string | null
  anchor?: string | null
  /** 该资源在活跃分支下有副本（视图已用分支文件覆盖） */
  branchOwned?: boolean
  /** 分支包里的资源 id（branchOwned 时） */
  branchId?: string | null
}

export interface Elem {
  id: string
  name: string
  kind: string
  depth: number
  gear_hidden?: boolean
  nine?: { scale?: string | null; grid?: number[] | null; resW?: number; resH?: number }
  attrs: Record<string, string>
}

export interface ControllerInfo {
  name: string
  pages?: string
  selected?: string
}

export interface MovieclipFrame {
  index: number
  delay: number
  png: string
}

/** `.jta` 帧编辑用的帧（texture 是 textures 数组下标，-1 为空帧）。 */
export interface MovieclipEditFrame {
  delay: number
  x: number
  y: number
  width: number
  height: number
  texture: number
}

export interface MovieclipTexture {
  mime: string
  data: string
}

export interface MovieclipState {
  package: string
  id: string
  name: string
  file: string
  hash: string
  version: number
  fps: number
  fpsRaw: number
  speed: number
  repeatDelay: number
  swing: boolean
  width: number
  height: number
  frames: MovieclipEditFrame[]
  textures: MovieclipTexture[]
}

export interface MovieclipSaveReport {
  package: string
  id: string
  file: string
  written: boolean
  bytes: number
  hash: string
  frameCount: number
  textureCount: number
  width: number
  height: number
}

export interface TransitionInfo {
  name: string
  options?: string
  /** XML 的 time/duration 是帧，fps 决定折算成秒；官方发布缺省 24。 */
  fps?: number
  autoPlay?: boolean
  autoPlayRepeat?: number
  /** 播放次数（官方 play(times) 语义）：1 = 播一次，-1 = 无限。 */
  autoPlayTimes?: number
  items: Record<string, string>[]
}

export interface Comp {
  package: string
  component: string
  file: string
  size: string
  controllers: ControllerInfo[]
  transitions?: TransitionInfo[]
  /** 根级 relation（`<relation target sidePair/>`），由 Rust 下发 */
  relations?: Record<string, string>[]
  elements: Elem[]
  // 组件根属性（bgColor/bgColorEnabled/extention 等）。编辑器设计态会给启用了
  // bgColor 的组件画底色（如 ControllerEdit_ActionItem 的 #3f3f3f）。
  root_attrs?: Record<string, string>
}

export interface PackageBundleResource {
  kind: string
  name: string
  path: string
  size: number
  file: string | null
}

export interface PackageBundleInfo {
  package_id: string
  resources: PackageBundleResource[]
  files: number
  bytes: number
  missing: string[]
}

export interface PackageExportReport {
  package: string
  id: string
  out: string
  bytes: number
  files: number
}

export interface PackageImportReport {
  package: string
  id: string
  dir: string
  mode: string
  resources: number
  files: number
  dry_run: boolean
}

export interface Issue {
  level: string
  kind: string
  package: string
  component: string
  element: string
  message: string
}

export interface ApplyReport {
  dry_run: boolean
  changed_files: number
  changes: { kind: string; element: string; attr: string; from: string | null; to: string | null }[]
  issues: Issue[]
  written: boolean
  rolled_back: boolean
}

export interface StructReport {
  dry_run: boolean
  changed_files: number
  changes: { kind: string; element: string; attr: string; from: string | null; to: string | null }[]
  issues: Issue[]
  written: boolean
  rolled_back: boolean
  created_ids: string[]
}

export type Command =
  | { type: 'set'; package: string; component: string; element: string; attrs?: Record<string, string>; remove?: string[] }
  | { type: 'struct'; [key: string]: unknown }
  | {
      type: 'list_item'
      op: 'insert' | 'remove' | 'move' | 'set' | 'restore'
      package: string
      component: string
      element: string
      index?: number
      to?: number
      attrs?: Record<string, string>
      remove?: string[]
      raw?: string
      collapse_if_empty?: boolean
    }

export interface CommandReport {
  dry_run: boolean
  applied: number
  changed_files: number
  written: boolean
  rolled_back: boolean
  changes: { kind: string; element: string; attr: string; from: string | null; to: string | null }[]
  issues: Issue[]
  inverse: Command[]
  created_ids?: string[]
  files?: Record<string, string>
  journal_id?: string
}

export interface Validation {
  errors: number
  total: number
  issues: Issue[]
}

const qs = (params: Record<string, string | undefined>) => {
  const s = new URLSearchParams()
  for (const [k, v] of Object.entries(params)) if (v !== undefined) s.set(k, v)
  return s.toString()
}

const TOKEN_KEY = 'fgui.token'
const urlToken = new URLSearchParams(location.search).get('token')
if (urlToken) localStorage.setItem(TOKEN_KEY, urlToken)

export function authToken(): string {
  return localStorage.getItem(TOKEN_KEY) ?? ''
}

function authHeaders(extra: Record<string, string> = {}): Record<string, string> {
  const token = authToken()
  return token ? { ...extra, 'x-rea-token': token } : extra
}

export function assetUrl(params: {
  project: string
  package: string
  id: string
  /** 活跃分支；只用于 URL 级缓存隔离，后端按进程内活跃分支返回资源。 */
  branch?: string
}): string {
  const base = `/api/asset?${qs(params)}`
  const token = authToken()
  return token ? `${base}&token=${encodeURIComponent(token)}` : base
}

export function movieclipUrl(params: {
  project: string
  package: string
  id: string
}): string {
  const base = `/api/movieclip?${qs(params)}`
  const token = authToken()
  return token ? `${base}&token=${encodeURIComponent(token)}` : base
}

async function get<T>(path: string, params: Record<string, string | undefined>): Promise<T> {
  const res = await fetch(`/api/${path}?${qs(params)}`, { headers: authHeaders() })
  const body = await res.json()
  if (!res.ok) throw new Error(body.error ?? res.statusText)
  return body as T
}

export const api = {
  info: (project: string) => get<Info>('info', { project }),
  resources: (project: string, packageName?: string, kind?: string) =>
    get<{ count: number; resources: Res[]; folders?: { package: string; path: string }[] }>(
      'resources',
      { project, package: packageName, kind },
    ),
  movieclips: (project: string, packageName: string) =>
    get<{ count: number; resources: Res[] }>('resources', {
      project,
      package: packageName,
      kind: 'movieclip',
    }),
  movieclipMeta: (project: string, packageName: string, id: string) =>
    get<{ count: number; frames: MovieclipFrame[] }>('movieclip', {
      project,
      package: packageName,
      id,
    }),
  movieclipState: (project: string, packageName: string, id: string) =>
    get<MovieclipState>('movieclip/state', { project, package: packageName, id }),
  saveMovieclip: async (body: {
    project: string
    package: string
    id: string
    expect?: string
    dry_run?: boolean
    doc: {
      fps: number
      fps_raw?: number
      speed: number
      repeat_delay: number
      swing: boolean
      width: number
      height: number
      frames: MovieclipEditFrame[]
      textures: string[]
    }
  }): Promise<MovieclipSaveReport> => {
    const res = await fetch('/api/movieclip/save', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as MovieclipSaveReport
  },
  fontState: (
    project: string,
    packageName: string,
    id: string,
  ): Promise<{
    package: string
    id: string
    name: string
    file: string
    hash: string
    format: 'uibuilder' | 'bmfont'
    face: string
    size: number
    lineHeight: number
    defaultAdvance: number
    resizable: boolean
    colored: boolean
    atlas: string | null
    atlasImage: string | null
    glyphs: {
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
    }[]
  }> => get('font/state', { project, package: packageName, id }),
  saveFont: async (body: {
    project: string
    package: string
    id: string
    expect?: string
    dry_run?: boolean
    size: number
    lineHeight: number
    defaultAdvance: number
    resizable: boolean
    colored: boolean
    glyphs: {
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
    }[]
  }) => {
    const res = await fetch('/api/font/save', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as {
      package: string
      id: string
      file: string
      written: boolean
      bytes: number
      hash: string
      format: string
      glyphCount: number
    }
  },
  component: (project: string, packageName: string, component: string) =>
    get<Comp>('component', { project, package: packageName, component }),
  validate: (project: string) => get<Validation>('validate', { project }),
  settings: (project: string, name: string) =>
    get<{ name: string; value: unknown; path: string }>('settings', { project, name }),
  writeSettings: async (project: string, name: string, value: unknown) => {
    const res = await fetch('/api/settings', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify({ project, name, value }),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { written: boolean; name: string; bytes: number; path: string }
  },
  undo: async (project: string): Promise<{ undone: boolean; report: unknown }> => {
    const res = await fetch('/api/undo', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify({ project }),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  publish: async (body: {
    project: string
    package: string
    out?: string
  }): Promise<{ out: string; package: string; bytes: number; from_scratch: boolean }> => {
    const res = await fetch('/api/publish', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  struct: async (body: {
    project: string
    ops: {
      op: 'add' | 'remove' | 'move' | 'clone'
      package: string
      component: string
      element?: string
      index?: number
      kind?: string
      name?: string
      attrs?: Record<string, string>
      new_id?: string
    }[]
    dry_run?: boolean
  }): Promise<StructReport> => {
    const res = await fetch('/api/struct', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as StructReport
  },
  createPackage: async (body: {
    project: string
    name: string
  }): Promise<{ id: string; name: string; dir: string; file: string }> => {
    const res = await fetch('/api/create-package', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  createComponent: async (body: {
    project: string
    package: string
    name: string
    path?: string
    width?: number
    height?: number
    extension?: string | null
  }): Promise<{
    id: string
    package: string
    name: string
    path: string
    file: string
    size: string
  }> => {
    const res = await fetch('/api/create-component', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  importAsset: async (body: {
    project: string
    package: string
    kind: string
    source?: string
    data_base64?: string
    name?: string
    path?: string
    exported?: boolean
    attrs?: Record<string, string>
  }): Promise<{
    id: string
    name: string
    path: string
    file: string
    kind: string
  }> => {
    const res = await fetch('/api/import', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  renameResource: async (body: { project: string; package: string; id: string; name: string }) => {
    const res = await fetch('/api/resource/rename', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { id: string; name: string; path: string; file: string | null }
  },
  moveResource: async (body: { project: string; package: string; id: string; path: string }) => {
    const res = await fetch('/api/resource/move', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { id: string; name: string; path: string; file: string | null }
  },
  deleteResource: async (body: { project: string; package: string; id: string }) => {
    const res = await fetch('/api/resource/delete', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { id: string; name: string; path: string; file: string | null }
  },
  copyResource: async (body: {
    project: string
    package: string
    id: string
    name?: string
  }) => {
    const res = await fetch('/api/resource/copy', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { id: string; name: string; path: string; file: string | null }
  },
  createFolder: async (body: {
    project: string
    package: string
    path?: string
    name: string
  }) => {
    const res = await fetch('/api/resource/folder', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { package: string; name: string; path: string; file: string }
  },
  setResourceExported: async (body: {
    project: string
    package: string
    id: string
    exported: boolean
  }) => {
    const res = await fetch('/api/resource/exported', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { id: string; name: string; path: string; file: string | null }
  },
  setResourceScale9: async (body: {
    project: string
    package: string
    id: string
    /** `normal` / `9grid` / `tile` */
    mode: 'normal' | '9grid' | 'tile'
    /** `x,y,w,h`（mode=9grid 时必填） */
    scale9grid?: string
  }) => {
    const res = await fetch('/api/resource/scale9', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as {
      id: string
      name: string
      path: string
      file: string | null
      mode: string
      scale9: number[] | null
      width: number | null
      height: number | null
    }
  },
  replaceResource: async (body: {
    project: string
    package: string
    id: string
    source?: string
    data_base64?: string
    name?: string
  }) => {
    const res = await fetch('/api/resource/replace', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { id: string; name: string; path: string; file: string | null }
  },
  renameFolder: async (body: { project: string; package: string; path: string; name: string }) => {
    const res = await fetch('/api/resource/folder/rename', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { package: string; name: string; path: string; file: string }
  },
  duplicateFolder: async (body: { project: string; package: string; path: string }) => {
    const res = await fetch('/api/resource/folder/duplicate', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as {
      package: string
      path: string
      name: string
      new_path: string
      file: string
      resources: { id: string; name: string; path: string; file: string | null }[]
    }
  },
  deleteFolder: async (body: {
    project: string
    package: string
    path: string
    dryRun?: boolean
    force?: boolean
  }) => {
    const res = await fetch('/api/resource/folder/delete', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify({
        project: body.project,
        package: body.package,
        path: body.path,
        dry_run: body.dryRun ?? false,
        force: body.force ?? false,
      }),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as {
      package: string
      path: string
      name: string
      resources: { id: string; name: string; path: string; file: string | null }[]
      references: string[]
      dry_run: boolean
      removed: boolean
    }
  },
  pasteResources: async (body: {
    project: string
    package: string
    path?: string
    items: { package: string; id: string }[]
  }) => {
    const res = await fetch('/api/resource/paste', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as {
      package: string
      path: string
      items: { id: string; name: string; path: string; file: string | null }[]
    }
  },
  openExternal: async (body: {
    project: string
    package: string
    id?: string
    path?: string
    dryRun?: boolean
  }) => {
    const res = await fetch('/api/open', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify({
        project: body.project,
        package: body.package,
        id: body.id,
        path: body.path,
        dry_run: body.dryRun ?? false,
      }),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as {
      path: string
      is_dir: boolean
      kind: string
      dry_run: boolean
      spawned: boolean
    }
  },
  packageInfo: (project: string, packageName: string) =>
    get<{
      package: string
      id: string
      dir: string
      resources: number
      exported: number
      jpeg_quality: number | null
      compress_png: boolean | null
    }>('package', { project, package: packageName }),
  writePackageSettings: async (body: {
    project: string
    package: string
    jpeg_quality: number | null
    compress_png: boolean | null
  }) => {
    const res = await fetch('/api/package/settings', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as {
      package: string
      id: string
      dir: string
      resources: number
      exported: number
      jpeg_quality: number | null
      compress_png: boolean | null
    }
  },
  removePackage: async (body: {
    project: string
    package: string
    dry_run?: boolean
  }) => {
    const res = await fetch('/api/package/remove', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as {
      package: string
      dir: string
      removed: boolean
      references: string[]
      branch_dirs: string[]
    }
  },
  reveal: async (body: {
    project: string
    package: string
    id?: string
    path?: string
    dry_run?: boolean
  }) => {
    const res = await fetch('/api/reveal', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { path: string; exists: boolean; dry_run: boolean; spawned: boolean }
  },
  editNode: async (body: {
    project: string
    package: string
    component: string
    parent: string
    kind: string
    index?: number
    action: 'add' | 'set' | 'remove'
    attrs?: Record<string, string>
  }): Promise<{ written: boolean }> => {
    const res = await fetch('/api/node', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  saveTransitions: async (body: {
    project: string
    package: string
    component: string
    transitions: TransitionInfo[]
  }): Promise<{ written: boolean; count: number }> => {
    const res = await fetch('/api/transitions', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  commands: async (body: {
    project: string
    commands: Command[]
    dry_run?: boolean
    expect?: Record<string, string>
  }): Promise<CommandReport> => {
    const res = await fetch('/api/commands', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as CommandReport
  },
  set: async (body: {
    project: string
    package: string
    component: string
    element: string
    attrs: Record<string, string>
    dry_run?: boolean
  }): Promise<ApplyReport> => {
    const res = await fetch('/api/set', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as ApplyReport
  },
  editController: async (body: {
    project: string
    package: string
    component: string
    action: 'add' | 'remove' | 'rename' | 'set'
    name: string
    new_name?: string
    pages?: string
    selected?: string
  }): Promise<{ name: string; pages: string; selected: string }> => {
    const res = await fetch('/api/controller', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  createProject: async (body: {
    dir: string
    name: string
    project_type?: string
  }): Promise<{
    root: string
    name: string
    project_type: string
    package: string
    component: string
  }> => {
    const res = await fetch('/api/create-project', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  branchActive: (project: string) =>
    get<{ branch: string; branches: string[] }>('branch/active', { project }),
  setActiveBranch: async (project: string, branch: string) => {
    const res = await fetch('/api/branch/active', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify({ project, branch }),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { branch: string; branches: string[] }
  },
  copyResourceToBranch: async (body: {
    project: string
    branch: string
    package: string
    id: string
    dry_run?: boolean
  }): Promise<{
    branch: string
    package: string
    source_id: string
    id: string
    name: string
    path: string
    file: string
    package_file: string
    created_package: boolean
    copied_file: boolean
  }> => {
    const res = await fetch('/api/branch/resource', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  branches: (project: string) => get<{ branches: string[] }>('branches', { project }),
  editBranch: async (body: {
    project: string
    action: 'create' | 'remove' | 'rename'
    name: string
    new_name?: string
  }): Promise<{ branch: string; dir: string }> => {
    const res = await fetch('/api/branches', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  branchPackages: (project: string, packageName: string) =>
    get<{
      package: string
      count: number
      branches: { branch: string; package: string; dir: string; file: string; resources: number }[]
    }>('branch/package', { project, package: packageName }),
  createPackageBranch: async (body: {
    project: string
    branch: string
    package: string
    dry_run?: boolean
  }): Promise<{
    branch: string
    package: string
    dir: string
    file: string
    created: boolean
    resources: number
  }> => {
    const res = await fetch('/api/branch/package', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data
  },
  exportPackage: async (body: {
    project: string
    package: string
    out?: string
  }): Promise<PackageExportReport> => {
    const res = await fetch('/api/package/export', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as PackageExportReport
  },
  inspectPackage: async (body: {
    project: string
    source?: string
    data_base64?: string
  }): Promise<PackageBundleInfo> => {
    const res = await fetch('/api/package/import', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify({ ...body, dry_run: true }),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as PackageBundleInfo
  },
  importPackage: async (body: {
    project: string
    source?: string
    data_base64?: string
    mode: 'new' | 'existing'
    package?: string
    path?: string
  }): Promise<PackageImportReport> => {
    const res = await fetch('/api/package/import', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as PackageImportReport
  },
  projectMeta: (project: string) =>
    get<{
      root: string
      name: string
      project_type: string
      id: string
      version: string
    }>('project', { project }),
  writeProjectMeta: async (project: string, projectType: string) => {
    const res = await fetch('/api/project', {
      method: 'POST',
      headers: authHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify({ project, type: projectType }),
    })
    const data = await res.json()
    if (!res.ok) throw new Error(data.error ?? res.statusText)
    return data as { root: string; name: string; project_type: string; id: string; version: string }
  },
}
