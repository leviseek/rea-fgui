export interface PackageInfo {
  id: string
  resources: number
  kinds: Record<string, number>
}

export interface Info {
  root: string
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
}

export interface Elem {
  id: string
  name: string
  kind: string
  depth: number
  attrs: Record<string, string>
}

export interface Comp {
  package: string
  component: string
  file: string
  controllers: Record<string, string>[]
  elements: Elem[]
}

export interface Issue {
  level: string
  kind: string
  package: string
  component: string
  element: string
  message: string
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

async function get<T>(path: string, params: Record<string, string | undefined>): Promise<T> {
  const res = await fetch(`/api/${path}?${qs(params)}`)
  const body = await res.json()
  if (!res.ok) throw new Error(body.error ?? res.statusText)
  return body as T
}

export const api = {
  info: (project: string) => get<Info>('info', { project }),
  resources: (project: string, packageName?: string, kind?: string) =>
    get<{ count: number; resources: Res[] }>('resources', { project, package: packageName, kind }),
  component: (project: string, packageName: string, component: string) =>
    get<Comp>('component', { project, package: packageName, component }),
  validate: (project: string) => get<Validation>('validate', { project }),
}
