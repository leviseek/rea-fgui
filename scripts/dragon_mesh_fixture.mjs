#!/usr/bin/env node
/**
 * 给 DragonBones oracle 工程注入 5.5 mesh / FFD fixture（可选，外部素材不入库）。
 *
 * 素材来自 Cocos Creator 示例工程：
 *   D:/projects/cocos creator/example/assets/resources/dragonBones-cloth/weapon_1004_show
 * 其中 skeleton 的第 4 个 display 是 mesh（前 3 个是 image），脚本把它设为默认 displayIndex，
 * 并给另存的一份 skeleton 加一条 FFD 关键帧，用来分别验收 mesh / 5.5 时间轴 / FFD。
 *
 *   node scripts/dragon_mesh_fixture.mjs --project C:/Temp/rea-dragon
 *
 * 幂等；不修改源素材。生成的 MeshProbe*.xml 在 Loader 包里。
 */
import { existsSync, readFileSync, writeFileSync, mkdirSync, copyFileSync } from 'node:fs'
import { resolve } from 'node:path'

const args = process.argv.slice(2)
const opt = (n, d) => {
  const i = args.indexOf(`--${n}`)
  return i >= 0 ? args[i + 1] : d
}
const project = resolve(opt('project', 'C:/Temp/rea-dragon'))
const source = resolve(opt('source', 'D:/projects/cocos creator/example/assets/resources/dragonBones-cloth/weapon_1004_show'))
const pkg = resolve(project, 'assets/Loader')
const dst = resolve(pkg, 'images/weapon')
for (const f of ['weapon_1004_show_ske.json', 'weapon_1004_show_tex.json', 'weapon_1004_show_tex.png']) {
  if (!existsSync(resolve(source, f))) {
    console.error(`缺少素材 ${resolve(source, f)}（用 --source 指定 weapon_1004_show 目录）`)
    process.exit(2)
  }
  if (!existsSync(pkg)) {
    console.error(`找不到 ${pkg}/package.xml（需要 FairyGUI-Experiments 副本）`)
    process.exit(2)
  }
}
mkdirSync(dst, { recursive: true })
for (const f of ['weapon_1004_show_tex.json', 'weapon_1004_show_tex.png']) {
  copyFileSync(resolve(source, f), resolve(dst, f))
}

const plain = JSON.parse(readFileSync(resolve(source, 'weapon_1004_show_ske.json'), 'utf8'))
for (const arm of plain.armature ?? []) {
  // 第 4 个 display 才是 mesh；没有就保持默认。
  for (const slot of arm.slot ?? []) {
    if ((slot.displayIndex ?? 0) === 0) slot.displayIndex = 3
  }
  for (const anim of arm.animation ?? []) {
    for (const slot of anim.slot ?? []) {
      if (slot.displayFrame?.[0] && slot.displayFrame[0].value === undefined) slot.displayFrame[0].value = 3
    }
  }
}
const mesh = JSON.parse(JSON.stringify(plain))
const arm = mesh.armature?.[0]
const anim = arm?.animation?.[0]
const meshSlot = arm?.skin?.[0]?.slot?.find((s) => s.display?.some((d) => d.type === 'mesh'))
const meshDisplay = meshSlot?.display?.find((d) => d.type === 'mesh')
if (anim && meshSlot && meshDisplay?.vertices?.length) {
  const n = meshDisplay.vertices.length
  const vertices = new Array(n).fill(0)
  // 给第 2 个顶点一个可见偏移，用来确认 FFD 被应用（官方同帧对照）。
  if (n >= 4) vertices[2] = 6
  anim.ffd = [{
    name: meshDisplay.name,
    slot: meshSlot.name,
    frame: [{ duration: 10, tweenEasing: 0, vertices }],
  }]
}
writeFileSync(resolve(dst, 'weapon_plain_ske.json'), JSON.stringify(plain, null, 1))
writeFileSync(resolve(dst, 'weapon_1004_show_ske.json'), JSON.stringify(mesh, null, 1))

const xmlPath = resolve(pkg, 'package.xml')
let xml = readFileSync(xmlPath, 'utf8')
// 资源框必须取 **mesh display 的真实顶点包围盒**，不能用 armature.aabb：
// 这套素材的 aabb 属于 display 0（image），display 3 的 mesh 坐标范围不同。
const vs = meshDisplay?.vertices ?? []
const vx = vs.filter((_, i) => i % 2 === 0)
const vy = vs.filter((_, i) => i % 2 === 1)
const minX = Math.min(...vx)
const minY = Math.min(...vy)
const bw = Math.max(1, Math.ceil(Math.max(...vx) - minX))
const bh = Math.max(1, Math.ceil(Math.max(...vy) - minY))
// DragonBones 原点在 loader 内的偏移 = 内容包围盒左上角的负值。
const ax = Math.ceil(-minX)
const ay = Math.ceil(-minY)
const resources = [
  ['mesh0001', 'weapon_1004_show_ske.json', 'dragonbones', ` width="${bw}" height="${bh}" require="mesh0002,mesh0003" atlasNames="" anchor="${ax},${ay}"`],
  ['mesh0002', 'weapon_1004_show_tex.json', 'misc', ''],
  ['mesh0003', 'weapon_1004_show_tex.png', 'image', ''],
  ['mesh0004', 'weapon_plain_ske.json', 'dragonbones', ` width="${bw}" height="${bh}" require="mesh0002,mesh0003" atlasNames="" anchor="${ax},${ay}"`],
]
for (const [id, name, tag, extra] of resources) {
  if (!xml.includes(`id="${id}"`)) {
    const at = xml.lastIndexOf('</resources>')
    xml = xml.slice(0, at) + `    <${tag} id="${id}" name="${name}" path="/images/weapon/"${extra}/>\n` + xml.slice(at)
  } else if (tag === 'dragonbones') {
    xml = xml.replace(new RegExp(`(<${tag} id="${id}"[^>]*?) width="[^"]*" height="[^"]*"`), `$1 width="${bw}" height="${bh}"`)
    xml = xml.replace(new RegExp(`(<${tag} id="${id}"[^>]*?) anchor="[^"]*"`), `$1 anchor="${ax},${ay}"`)
  }
}
const probes = {
  'MeshProbe.xml': ['meshprb0', ''],
  'MeshProbeAnim0.xml': ['meshprb1', ' animation="newAnimation" playing="false" frame="0"'],
  'MeshProbeFfd0.xml': ['meshprb2', ' animation="newAnimation" playing="false" frame="0"'],
}
for (const [name, [id, extra]] of Object.entries(probes)) {
  if (!xml.includes(`name="${name}"`)) {
    const at = xml.lastIndexOf('</resources>')
    xml = xml.slice(0, at) + `    <component id="${id}" name="${name}" path="/"/>\n` + xml.slice(at)
  }
  const url = name === 'MeshProbe.xml' ? 'mesh0001' : name === 'MeshProbeAnim0.xml' ? 'mesh0004' : 'mesh0001'
  writeFileSync(resolve(pkg, name), `<?xml version="1.0" encoding="utf-8"?>
<component size="600,300">
  <displayList>
    <loader3D id="n1" name="mesh" xy="0,0" size="600,300" align="center" vAlign="middle" url="ui://hzobybbt${url}" autoSize="false"${extra}/>
  </displayList>
</component>
`)
}
writeFileSync(xmlPath, xml)
console.log(`DragonBones mesh fixture 就绪：${pkg}/MeshProbe*.xml`)
