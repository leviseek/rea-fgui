"""Read-only public Lua API observations from a new isolated copy of the editor UI project."""
from pathlib import Path
import argparse, shutil, subprocess, tempfile
ROOT=Path(__file__).resolve().parents[1]
PLUGIN=r"""
local function log(...)
    local fields={...}
    for i=1,select('#',...) do fields[i]=tostring(fields[i]):gsub('[\r\n\t]',' ') end
    CS.System.IO.File.AppendAllText(OUTPUT,table.concat(fields,'\t')..'\n')
end
local function probe()
    log('version',CS.UnityEngine.Application.version)
    local keys=App.hotkeyManager.functions
    for i=0,keys.Count-1 do
        local f=keys[i]
        log('hotkey',f.id,f.hotkey or '',f.desc or '',f.isCustomized)
    end
    for _,name in ipairs({'file','edit','resource','view','tool','help','window','project','assets','tools'}) do
        local ok,m=pcall(function() return App.menu:GetSubMenu(name) end)
        log('menu',name,ok and (m~=nil and 'present' or 'nil') or 'error')
    end
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    local pi=assert(pkg:FindItemByName('TextPropsPanel') or pkg:FindItemByName('TextPropsPanel.xml'))
    local url=pi:GetURL()
    log('item',pi.id,pi.name,pi.fileName,url,pi.type)
    local doc=App.docView:OpenDocument(url,true)
    doc=assert(doc or App.docView:FindDocument(url))
    local root=doc.content
    log('doc',doc.docURL,doc.isModified,root.numChildren,root.width,root.height,doc:GetSelection().Count)
    for i=0,root.numChildren-1 do
        local obj=root:GetChildAt(i)
        log('child',i,obj.id,obj.name,obj.x,obj.y,obj.width,obj.height)
    end
    for i=0,root.controllers.Count-1 do
        local c=root.controllers[i]
        log('controller',i,c.name,c.selectedIndex,c.selectedPage,c:GetPages().Count)
    end
    CS.FairyGUI.GTween.DelayedCall(0.8):OnComplete(function()
        local ok,err=pcall(function()
            local target=assert(root:GetChild('fontSize'))
            doc:SelectObject(target,false,false)
            local selection=doc:GetSelection()
            log('select',target.id,selection.Count,selection.Count>0 and selection[0].id or 'none',doc.isModified)
            assert(selection.Count==1 and selection[0].id==target.id)
        end)
        if not ok then log('selection-error',tostring(err):match('^[^,]+')) end
        log('PASS')
        CS.UnityEngine.Application.Quit()
    end)
end
CS.FairyGUI.GTween.DelayedCall(1.5):OnComplete(function()
    local ok,err=pcall(probe)
    if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
end)
"""

def main():
    p=argparse.ArgumentParser()
    p.add_argument('--ui',type=Path,default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    p.add_argument('--exe',type=Path,default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    mode=p.add_mutually_exclusive_group()
    mode.add_argument('--pointer',action='store_true')
    mode.add_argument('--reveal',action='store_true')
    mode.add_argument('--library',action='store_true')
    mode.add_argument('--hover',action='store_true')
    mode.add_argument('--stage-hover',action='store_true')
    mode.add_argument('--handles',action='store_true')
    mode.add_argument('--context',action='store_true')
    mode.add_argument('--exchange',action='store_true')
    mode.add_argument('--create-component',action='store_true')
    mode.add_argument('--confirm-component',action='store_true')
    mode.add_argument('--extract-inherited',action='store_true')
    mode.add_argument('--extract-group',nargs='?',const='plain',choices=['plain','nested','horizontal','vertical'])
    mode.add_argument('--extract-transform',choices=['rotate','scale'])
    mode.add_argument('--extract-relation',choices=['internal','incoming','outgoing','layout'])
    mode.add_argument('--replace',action='store_true')
    mode.add_argument('--replace-button',action='store_true')
    mode.add_argument('--replace-bindings',action='store_true')
    mode.add_argument('--resize-inherited',action='store_true')
    mode.add_argument('--move',action='store_true')
    mode.add_argument('--verify-move',action='store_true')
    mode.add_argument('--assets-menu',action='store_true')
    mode.add_argument('--save',choices=['same','split','all','locked','delayed'])
    args=p.parse_args()
    project,=args.ui.glob('*.fairy')
    out=ROOT/'out'
    out.mkdir(exist_ok=True)
    copy=Path(tempfile.mkdtemp(prefix='parity-probe-',dir=out))
    print(copy,flush=True)
    for folder in ('assets','settings'):
        shutil.copytree(args.ui/folder,copy/folder)
    shutil.copyfile(project,copy/project.name)
    plugin=copy/'plugins/parity'
    plugin.mkdir(parents=True)
    shutil.copyfile(ROOT/'tools/editor-gear-oracle/package.json',plugin/'package.json')
    report=copy/'probe.tsv'
    path=report.as_posix().replace("'","\\'")
    script=PLUGIN
    if args.resize_inherited:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_resize_inherited.lua').read_text(encoding='utf-8')
    if args.replace_bindings:
        panel=copy/'assets/Builder/inspectors/ImagePropsPanel.xml'
        raw=panel.read_text(encoding='utf-8')
        for before,after in [('<component id="n74"','<component id="n74" controller="button,1"'),('<Button title="上下"/>','<Button title="上下" icon="ui://nk9ejx23au3n3t"/>')]:
            if raw.count(before)!=1:raise ValueError('unexpected button fixture')
            raw=raw.replace(before,after)
        panel.write_text(raw,encoding='utf-8')
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_button.lua').read_text(encoding='utf-8')
    if args.replace_button:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_button.lua').read_text(encoding='utf-8')
    if args.replace:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_replace.lua').read_text(encoding='utf-8')
    if args.extract_group:
        panel=copy/'assets/Builder/inspectors/ImagePropsPanel.xml'
        raw=panel.read_text(encoding='utf-8')
        inner='innerGroup' if args.extract_group=='nested' else 'ctxgroup'
        for ident in ('n73','n74'):
            raw=raw.replace('<component id="'+ident+'"','<component id="'+ident+'" group="'+inner+'"',1)
        groups=''
        if args.extract_group=='nested':
            groups+='  <group id="innerGroup" name="inner" xy="87,57" size="105,19" group="ctxgroup"/>\n'
        attrs=''
        bounds='105,19'
        if args.extract_group=='horizontal':
            attrs=' advanced="true" layout="hz" colGap="11"'
        if args.extract_group=='vertical':
            attrs=' advanced="true" layout="vt" lineGap="5"'
            bounds='47,43'
            raw=raw.replace('xy="145,57"','xy="87,81"',1).replace('sidePair="left-right"','sidePair="top-bottom"',1)
        groups+='  <group id="ctxgroup" name="checks" xy="87,57" size="'+bounds+'"'+attrs+'/>\n'
        panel.write_text(raw.replace('</displayList>',groups+'  </displayList>'),encoding='utf-8')
    if args.extract_transform:
        panel=copy/'assets/Builder/inspectors/ImagePropsPanel.xml'
        raw=panel.read_text(encoding='utf-8')
        transform={'rotate':'rotation="30"','scale':'scale="1.5,2"'}[args.extract_transform]
        panel.write_text(raw.replace('<component id="n76"','<component id="n76" '+transform,1),encoding='utf-8')
    if args.create_component or args.confirm_component or args.extract_inherited or args.extract_relation or args.extract_group or args.extract_transform:
        flag='false' if args.create_component else 'true'
        first,second={'layout':('n73','n74'),'internal':('n73','n74'),'incoming':('n71','n73'),'outgoing':('n71','n74')}.get(args.extract_relation,('n71','n72' if args.extract_inherited else 'n76'))
        if args.extract_relation=='layout':
            panel=copy/'assets/Builder/inspectors/ImagePropsPanel.xml'
            raw=panel.read_text(encoding='utf-8')
            before='<component id="n73" name="flipHZ" src="dp4f7u" fileName="Button/EmCheckbox_as.xml" pkg="nk9ejx23" xy="87,57" size="47,19">\n      <Button title="左右"/>\n    </component>'
            after='<component id="n73" name="flipHZ" src="au3n69" fileName="Input/NumericInput.xml" pkg="nk9ejx23" xy="87,57" size="47,19"/>'
            if raw.count(before)!=1:raise ValueError('unexpected layout sample')
            panel.write_text(raw.replace(before,after),encoding='utf-8')
        layout='true' if args.extract_relation=='layout' else 'false'
        if args.extract_group:first,second='ctxgroup','n74'
        script=PLUGIN.split('local function probe()')[0]+f'local CREATE_CONFIRMED={flag}\nlocal VERIFY_LAYOUT={layout}\nlocal FIRST_ID="{first}"\nlocal SECOND_ID="{second}"\n'+(ROOT/'scripts/parity_create_component.lua').read_text(encoding='utf-8')
    if args.exchange:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_exchange.lua').read_text(encoding='utf-8')
    if args.context:
        # Add overlapping and grouped controls only to this disposable copy.
        panel=copy/'assets/Builder/inspectors/ImagePropsPanel.xml'
        original=panel.read_text(encoding='utf-8')
        assert original.count('</displayList>')==1 and 'ctxlock' not in original
        fixture='''    <graph id="ctxback" name="ctxback" xy="6,188" size="60,24" type="rect" fillColor="#008899"/>
    <graph id="ctxlock" name="ctxlock" xy="6,188" size="30,24" type="rect" fillColor="#bb8800" locked="true"/>
    <graph id="ctxsolo" name="ctxsolo" xy="75,188" size="30,24" type="rect" fillColor="#bb8800" locked="true"/>
    <graph id="ctxone" name="ctxone" xy="122,188" size="28,24" type="rect" fillColor="#009988" group="ctxgroup"/>
    <graph id="ctxtwo" name="ctxtwo" xy="164,188" size="28,24" type="rect" fillColor="#009988" group="ctxgroup"/>
    <group id="ctxgroup" name="ctxgroup" xy="122,188" size="70,24"/>
'''
        panel.write_text(original.replace('size="270,187"','size="270,224"',1).replace('</displayList>',fixture+'</displayList>'),encoding='utf-8')
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_context.lua').read_text(encoding='utf-8')
    if args.handles:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_handles.lua').read_text(encoding='utf-8')
    if args.stage_hover:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_stage_hover.lua').read_text(encoding='utf-8')
    if args.hover:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_hover.lua').read_text(encoding='utf-8')
    if args.library:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_library.lua').read_text(encoding='utf-8')
    if args.reveal:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_reveal.lua').read_text(encoding='utf-8')
    if args.pointer:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_pointer.lua').read_text(encoding='utf-8')
    if args.verify_move:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_verify_move.lua').read_text(encoding='utf-8')
    if args.move:
        script=PLUGIN.split('local function probe()')[0]+(ROOT/'scripts/parity_move.lua').read_text(encoding='utf-8')
    if args.save:
        script=PLUGIN.split('local function probe()')[0]+f"local mode='{args.save}'\n"+(ROOT/'scripts/parity_save.lua').read_text(encoding='utf-8')
    if args.assets_menu:
        sample=(ROOT/'crates/plugin-host/src/parity_assets.lua').read_text(encoding='utf-8')
        script=PLUGIN.split('local function probe()')[0]+"""
CS.FairyGUI.GTween.DelayedCall(1.5):OnComplete(function()
    log('version',CS.UnityEngine.Application.version)
    local ok,err=pcall(function()
        local fprint=log
        local onDestroy
"""+sample+"""
        m:Invoke('rea_parity_asset')
        onDestroy()
    end)
    if ok then log('PASS') else log('error',err) end
    CS.UnityEngine.Application.Quit()
end)
"""
    (plugin/'main.lua').write_text(f"local OUTPUT='{path}'\n"+script,encoding='utf-8')
    proc=subprocess.Popen([str(args.exe),str(copy/project.name),'-logFile',str(copy/'editor.log')])
    if proc.wait(timeout=40)!=0 or not report.exists():raise SystemExit('see isolated editor.log')
    body=report.read_text(encoding='utf-8-sig')
    print(body)
    if body.splitlines()[-1:]!=['PASS']:raise SystemExit('probe did not finish')

if __name__=='__main__':main()
