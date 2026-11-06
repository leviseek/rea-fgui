#!/usr/bin/env node
/**
 * P4.29 剩余项验收：ComboBox 下拉 / ScrollBar 拖动 / Tab 焦点 / 缩放 /
 * Cut-Copy-Paste / 控制器新建 / DocumentView 页签拖动 / ProjectSettings 其余页签。
 *
 *   node scripts/shell_remaining_smoke.mjs
 *
 * 使用临时工程副本，不触碰正式工程。
 */
import { spawnSync } from 'node:child_process'
import { cpSync, rmSync } from 'node:fs'
import { resolve } from 'node:path'

const base = process.env.REA_BASE || 'http://127.0.0.1:7879'
const src = process.env.REA_UI || 'D:/ai-work/fgui-agent/FairyGUI-Editor/ui'
const project = 'C:/Temp/rea-shell-remaining'
const capture = resolve('scripts/capture_stage.mjs')
const url = `${base}/?shell=official&library=1&project=${encodeURIComponent(project)}&package=Builder&component=MainView.xml`

rmSync(project, { recursive: true, force: true })
cpSync(src, project, { recursive: true })

const expr = `(async()=>{
  const s=window.__reaShell
  if(!s) return JSON.stringify({shell:false})
  const sleep=(ms)=>new Promise(r=>setTimeout(r,ms))
  const lib=document.querySelector('.shell-library canvas')
  for(let i=0;i<120&&(!window.__reaLibraryRows||!lib.__scene);i++) await sleep(100)
  const rows=window.__reaLibraryRows||[]
  const lr=lib.getBoundingClientRect()
  const clickRow=(idx)=>{
    const x=lr.left+70,y=lr.top+28+22*idx
    lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:x,clientY:y,bubbles:true}))
    lib.dispatchEvent(new PointerEvent('pointerup',{clientX:x,clientY:y,bubbles:true}))
  }
  const open=async(pkg,name)=>{
    const idx=rows.findIndex(r=>r.resource&&r.resource.package===pkg&&r.resource.name===name)
    clickRow(idx);await sleep(150);clickRow(idx);await sleep(1400)
  }

  // 1) ScrollBar 拇指拖动：LibraryView 纵向滚动条。
  const bars=lib.__scrollBars||[]
  const vbar=bars.find(b=>b.axis==='v')
  let scrollDrag=false
  if(vbar){
    const before=(lib.__listScroll?.()??[]).map(x=>x[1]).reduce((a,b)=>a+b,0)
    const sx=lr.width/lib.width,sy=lr.height/lib.height
    const gx=lr.left+vbar.gripX*sx+vbar.gripW*sx/2
    const gy=lr.top+vbar.gripY*sy+vbar.gripH*sy/2
    lib.dispatchEvent(new PointerEvent('pointerdown',{clientX:gx,clientY:gy,bubbles:true,pointerId:1}))
    lib.dispatchEvent(new PointerEvent('pointermove',{clientX:gx,clientY:gy+120,bubbles:true,pointerId:1}))
    lib.dispatchEvent(new PointerEvent('pointerup',{clientX:gx,clientY:gy+120,bubbles:true,pointerId:1}))
    await sleep(700)
    const after=(lib.__listScroll?.()??[]).map(x=>x[1]).reduce((a,b)=>a+b,0)
    scrollDrag=after>before
    // 把 Library 滚回顶部，后续按行号点击才准。
    lib.dispatchEvent(new WheelEvent('wheel',{deltaY:-100000,bubbles:true,cancelable:true,clientX:lr.left+70,clientY:lr.top+120}))
    await sleep(500)
  }

  // 2) ProjectSettings：ComboBox 下拉 / Quick / Custom / i18n。
  await s.dispatch('menu.file.projectSettings')
  // 对话框由多个嵌套面板组成，冷启动首帧可能超过 1.6s；等 scene 真正就绪再点。
  for(let i=0;i<80;i++){
    const c=document.querySelector('.shell-settings canvas')
    if(c&&(c.__scene||[]).length>20) break
    await sleep(200)
  }
  const sc=document.querySelector('.shell-settings canvas')
  if(!sc) return JSON.stringify({settings:false,scrollDrag})
  const sr=sc.getBoundingClientRect()
  const sclick=(x,y)=>{
    sc.dispatchEvent(new PointerEvent('pointerdown',{clientX:sr.left+x,clientY:sr.top+y,bubbles:true}))
    sc.dispatchEvent(new PointerEvent('pointerup',{clientX:sr.left+x,clientY:sr.top+y,bubbles:true}))
  }
  const stab=async(i)=>{
    const it=(sc.__scene||[]).find(x=>x.listIndex===i)
    if(it){sclick(it.x+4,it.y+4);await sleep(1000)}
  }
  for(let i=0;i<80;i++){
    const st=(sc.__scene||[]).find(x=>x.kind==='component'&&x.name==='projectType')
    const nm=(sc.__scene||[]).find(x=>x.kind==='component'&&x.name==='projectName')
    if(st&&(st.comboItems||[]).includes('CocosCreator')&&nm) break
    await sleep(200)
  }
  const basicType=(sc.__scene||[]).find(x=>x.kind==='component'&&x.name==='projectType')
  const basicName=(sc.__scene||[]).find(x=>x.kind==='component'&&x.name==='projectName')
  const basic = !!basicType && (basicType.comboItems||[]).includes('CocosCreator') && !!basicName

  // 适配页 ComboBox（scaleMode）打开并选第二项。
  await stab(3)
  for(let i=0;i<60;i++){if((sc.__scene||[]).some(x=>x.kind==='component'&&x.name==='scaleMode')) break;await sleep(200)}
  const mode=(sc.__scene||[]).find(x=>x.kind==='component'&&x.name==='scaleMode')
  let comboPopup=false, comboChosen=false
  if(mode){
    sclick(mode.x+5,mode.y+5)
    await sleep(1400)
    const pc=document.querySelector('.shell-combo-popup canvas')
    comboPopup=!!pc
    if(pc){
      const its=(pc.__scene||[]).filter(x=>String(x.component||'').includes('ComboBoxItem'))
      const it=its[1]
      if(it){
        const pr=pc.getBoundingClientRect()
        pc.dispatchEvent(new PointerEvent('pointerdown',{clientX:pr.left+it.x+3,clientY:pr.top+it.y+3,bubbles:true}))
        pc.dispatchEvent(new PointerEvent('pointerup',{clientX:pr.left+it.x+3,clientY:pr.top+it.y+3,bubbles:true}))
        await sleep(500)
        comboChosen=(sc.__scene||[]).some(x=>x.kind==='text'&&x.text==='不缩放')
      }
    }
  }

  // 快捷菜单：改文字大小方案 → Apply。
  await stab(2)
  for(let i=0;i<60;i++){if((sc.__scene||[]).some(x=>x.kind==='text'&&String(x.text||'').includes('自定义字体大小'))) break;await sleep(200)}
  const ta=(sc.__scene||[]).find(x=>x.kind==='text'&&String(x.text||'').includes('自定义字体大小'))
  let quickSaved=false
  if(ta){
    sclick(ta.x+8,ta.y+8)
    await sleep(350)
    const inp=document.querySelector('.shell-settings .stage-input')
    if(inp){
      inp.value='自定义字体大小 40'
      inp.dispatchEvent(new Event('input',{bubbles:true}))
      await sleep(250)
      sclick(272,472)
      await sleep(900)
      const common=await (await fetch('/api/settings?project='+encodeURIComponent(${JSON.stringify(project)})+'&name=Common')).json()
      quickSaved=Array.isArray(common.value.fontSizeScheme)&&common.value.fontSizeScheme[0]==='自定义字体大小 40'
    }
  }

  // 自定义属性：prompt 注入 Key/Value → 列表显示。
  await stab(6)
  for(let i=0;i<60;i++){if((sc.__scene||[]).some(x=>x.name==='addProp')) break;await sleep(200)}
  let n=0
  window.prompt=(q,d)=>{ n++; return n===1?'ProbeKey':'ProbeValue' }
  const addProp=(sc.__scene||[]).find(x=>x.name==='addProp')
  let customSaved=false
  if(addProp){
    sclick(addProp.x+5,addProp.y+5)
    await sleep(900)
    const cp=await (await fetch('/api/settings?project='+encodeURIComponent(${JSON.stringify(project)})+'&name=CustomProperties')).json()
    customSaved=cp.value&&cp.value.ProbeKey==='ProbeValue'
      &&(sc.__scene||[]).some(x=>x.kind==='text'&&x.text==='ProbeKey')
      &&(sc.__scene||[]).some(x=>x.kind==='text'&&x.text==='ProbeValue')
  }

  // 多国语言：新增一条。
  await stab(5)
  for(let i=0;i<60;i++){if((sc.__scene||[]).some(x=>x.name==='addLang')) break;await sleep(200)}
  n=0
  window.prompt=(q,d)=>{ n++; return n===1?'Japanese':'../locales/ja/strings1.xml' }
  const addLang=(sc.__scene||[]).find(x=>x.name==='addLang')
  let langSaved=false
  if(addLang){
    sclick(addLang.x+5,addLang.y+5)
    await sleep(900)
    const i18n=await (await fetch('/api/settings?project='+encodeURIComponent(${JSON.stringify(project)})+'&name=i18n')).json()
    langSaved=Array.isArray(i18n.value.langFiles)&&i18n.value.langFiles.some(f=>f.name==='Japanese')
  }

  // 项目分支：新建空分支 → 列表出现 → 删除。
  await stab(4)
  for(let i=0;i<60;i++){if((sc.__scene||[]).some(x=>x.name==='addBranch')) break;await sleep(200)}
  let branchCrud=false
  const beforeBranches=(await (await fetch('/api/branches?project='+encodeURIComponent(${JSON.stringify(project)}))).json()).branches
  window.prompt=()=> 'smokeBranch'
  window.confirm=()=> true
  const addBranch=(sc.__scene||[]).find(x=>x.name==='addBranch')
  if(addBranch){
    sclick(addBranch.x+5,addBranch.y+5)
    await sleep(900)
    const added=(await (await fetch('/api/branches?project='+encodeURIComponent(${JSON.stringify(project)}))).json()).branches
      .includes('smokeBranch')
    const removeBranch=(sc.__scene||[]).find(x=>x.name==='removeBranch')
    if(removeBranch){sclick(removeBranch.x+5,removeBranch.y+5);await sleep(900)}
    const after=(await (await fetch('/api/branches?project='+encodeURIComponent(${JSON.stringify(project)}))).json()).branches
    branchCrud=beforeBranches.length===0&&added&&!after.includes('smokeBranch')
  }

  // 关闭设置（底部取消）。
  sclick(400,472)
  await sleep(600)
  const settingsClosed=!document.querySelector('.shell-settings')

  // 3) 文档：复制/粘贴/剪切 + 控制器 + 缩放 + 页签拖动。
  await open('Basic','Button.xml')
  const hc=document.querySelector('.shell-hierarchy-official canvas')
  const title=(hc?.__scene||[]).find(x=>x.kind==='text'&&x.text==='title')
  if(title){
    const hr=hc.getBoundingClientRect()
    hc.dispatchEvent(new PointerEvent('pointerdown',{clientX:hr.left+title.x+4,clientY:hr.top+title.y+4,bubbles:true}))
    hc.dispatchEvent(new PointerEvent('pointerup',{clientX:hr.left+title.x+4,clientY:hr.top+title.y+4,bubbles:true}))
    await sleep(400)
  }
  const count=async()=> (await (await fetch('/api/component?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic&component=Button.xml')).json()).elements.filter(e=>e.depth===1).length
  const before=await count()
  await s.dispatch('menu.edit.copy')
  await s.dispatch('menu.edit.paste')
  await sleep(1000)
  const afterPaste=await count()
  await s.dispatch('menu.edit.cut')
  await sleep(1000)
  const afterCut=await count()
  const clipboardWorked=afterPaste===before+1&&afterCut===before

  window.prompt=()=> 'probeC'
  window.confirm=()=> true
  const addCtl=[...document.querySelectorAll('.shell-node-actions button')].find(b=>b.textContent.includes('+ 控制器'))
  let controllerAdded=false
  if(addCtl){
    addCtl.click()
    await sleep(1200)
    const comp=await (await fetch('/api/component?project='+encodeURIComponent(${JSON.stringify(project)})+'&package=Basic&component=Button.xml')).json()
    controllerAdded=(comp.controllers||[]).some(c=>c.name==='probeC')
  }

  const docCanvas=document.querySelector('.shell-doc-canvas canvas')
  const w0=docCanvas?.style.width
  await s.dispatch('menu.view.zoomIn')
  await sleep(500)
  const w1=docCanvas?.style.width
  const zoomed=s.zoom>1&&w0!==w1
  await s.dispatch('menu.view.resetZoom')

  await open('Basic','Checkbox.xml')
  await sleep(800)

  // 菜单对齐：Select All / Unselect All / Arrange Bottom 走真实命令。
  const roots=(s.doc?.elements||[]).filter(e=>e.depth===1&&e.id)
  await s.dispatch('menu.edit.selectAll')
  const paritySelectAll=s.selectedDocIds.length===roots.length&&roots.length>0
  await s.dispatch('menu.edit.unselectAll')
  const parityUnselect=s.selectedDocIds.length===0
  let parityArrange=false
  if(roots[0]){s.selectDocIds([roots[0].id]);await s.dispatch('menu.edit.arrangeBottom');parityArrange=s.lastCommand?.result?.arranged==='bottom'}
  s.selectDocIds([])

  const fc=document.querySelector('.shell-doc-frame canvas')
  const tabs=()=> (fc?.__scene||[]).filter(x=>String(x.component||'').includes('FileTabButton')&&x.name==='title')
  const dockedTabs=()=>{
    const c=document.querySelector('.shell-doc-frame canvas')
    return (c?.__scene||[]).filter(x=>String(x.component||'').includes('FileTabButton')&&x.name==='title')
  }
  let tabOrderBefore=tabs().map(x=>x.text)
  let tabOrderAfter=tabOrderBefore
  if(tabs().length>=2){
    const t=tabs()
    const fr=fc.getBoundingClientRect()
    const cx=(i)=>fr.left+t[i].x+6
    const cy=(i)=>fr.top+t[i].y+6
    fc.dispatchEvent(new PointerEvent('pointerdown',{clientX:cx(0),clientY:cy(0),bubbles:true}))
    window.dispatchEvent(new PointerEvent('pointermove',{clientX:cx(1),clientY:cy(1),bubbles:true}))
    window.dispatchEvent(new PointerEvent('pointerup',{clientX:cx(1),clientY:cy(1),bubbles:true}))
    await sleep(1000)
    tabOrderAfter=tabs().map(x=>x.text)
  }
  const tabReordered=tabOrderAfter.join('|')!==tabOrderBefore.join('|')

  // 浮动/停靠：把第一个页签拖出 DocumentView，再点「停靠」。
  let floatingDock=false
  if(tabs().length>=2){
    const t=tabs()
    const fr=fc.getBoundingClientRect()
    fc.dispatchEvent(new PointerEvent('pointerdown',{clientX:fr.left+t[0].x+6,clientY:fr.top+t[0].y+6,bubbles:true}))
    window.dispatchEvent(new PointerEvent('pointermove',{clientX:1100,clientY:640,bubbles:true}))
    window.dispatchEvent(new PointerEvent('pointerup',{clientX:1100,clientY:640,bubbles:true}))
    await sleep(900)
    const floated=!!document.querySelector('.shell-floating-doc')
    const floatEditable=!!s.floatingEditable && !!document.querySelector('.shell-floating-doc .preview canvas')
    const tabsFloat=dockedTabs().map(x=>x.text)
    document.querySelector('.shell-floating-actions button')?.dispatchEvent(new MouseEvent('click',{bubbles:true}))
    await sleep(1200)
    const afterDock=!!document.querySelector('.shell-floating-doc')
    const afterTabs=dockedTabs().length
    floatingDock=floated&&floatEditable&&tabsFloat.length===1&&afterTabs===2&&!afterDock
  }

  // Open Project 模态（只验开关；真正打开会导航，见单独手工/API 验证）。
  await s.dispatch('menu.file.openProject')
  await sleep(400)
  const openProjectModal=!!document.querySelector('.shell-open-project')
    && document.querySelector('.shell-open-project input')?.value?.includes('rea-shell-remaining')
  document.querySelector('.shell-open-project .shell-doc-close')?.dispatchEvent(new MouseEvent('click',{bubbles:true}))

  return JSON.stringify({
    scrollDrag, basic, comboPopup, comboChosen,
    quickSaved, customSaved, langSaved, branchCrud, settingsClosed,
    clipboardWorked, controllerAdded, zoomed,
    paritySelectAll, parityUnselect, parityArrange,
    tabOrderBefore, tabOrderAfter, tabReordered, floatingDock, openProjectModal,
  })
})()`

const cap = spawnSync(
  process.execPath,
  [capture, '--selector', '.shell-stage canvas', '--out', 'C:/Temp/shell-remaining.png', '--wait', '9000', '--eval', expr, '--url', url],
  { encoding: 'utf8', timeout: 240000 },
)
if (cap.status !== 0) {
  rmSync(project, { recursive: true, force: true })
  throw new Error(cap.stderr || cap.stdout)
}
const line = (cap.stdout || '').split(/\r?\n/).find((l) => l.startsWith('EVAL '))
if (!line) {
  rmSync(project, { recursive: true, force: true })
  throw new Error('没有 EVAL 结果')
}
const raw = JSON.parse(line.slice(5))
const got = typeof raw === 'string' ? JSON.parse(raw) : raw
const required = [
  'scrollDrag',
  'basic',
  'comboPopup',
  'comboChosen',
  'quickSaved',
  'customSaved',
  'langSaved',
  'branchCrud',
  'settingsClosed',
  'clipboardWorked',
  'controllerAdded',
  'zoomed',
  'tabReordered',
  'paritySelectAll',
  'parityUnselect',
  'parityArrange',
  'floatingDock',
  'openProjectModal',
]
const failed = required.filter((k) => !got[k])
rmSync(project, { recursive: true, force: true })
if (failed.length) throw new Error(`P4.29 验收失败：${failed.join(', ')} / ${JSON.stringify(got)}`)
console.log(JSON.stringify({ ok: true, ...got }))