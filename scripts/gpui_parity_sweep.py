"""Batch read stock component geometry with the official editor and the GPUI Lua facade."""
import argparse
import collections
from pathlib import Path
import shutil
import subprocess
import tempfile
import os
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'out'
LUA = r"""
local function report(...)
    local row={}
    for i=1,select('#',...) do
        local v=select(i,...)
        row[i]=tostring(v):gsub('[\r\n\t]',' ')
    end
    emit(table.concat(row,'\t'))
end
local function observe(url)
    local d=assert(App.docView:OpenDocument(url,true))
    local root=d.content
    report('doc',url,root.numChildren,root.width,root.height,d:GetSelection().Count,d.isModified)
    local start=first or 0
    local last=first and math.min(first+49,root.numChildren-1) or root.numChildren-1
    for i=start,last do
        local o=root:GetChildAt(i)
        report('child',url,i,o.id,o.x,o.y,o.width,o.height)
    end
    return d
end
"""
OFFICIAL = r"""
local function run()
    local batch={}
    emit=function(s) batch[#batch+1]=s end
    emit('version\t'..CS.UnityEngine.Application.version)
    for _,url in ipairs(urls) do
        local ok,d=pcall(observe,url)
        if ok then
            if not d.isModified then App.docView:CloseDocument(d) end
        else emit('error\t'..url) end
    end
    emit('PASS')
    CS.System.IO.File.WriteAllText(output,table.concat(batch,'\n')..'\n')
end
CS.FairyGUI.GTween.DelayedCall(1.5):OnComplete(function()
    local ok,err=pcall(run)
    if not ok then CS.System.IO.File.WriteAllText(output,'error: '..tostring(err)) end
    CS.UnityEngine.Application.Quit()
end)
"""

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ui',type=Path,default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    parser.add_argument('--exe',type=Path,default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    parser.add_argument('--limit',type=int,default=288)
    args=parser.parse_args()
    project,=args.ui.glob('*.fairy')
    DEST.mkdir(exist_ok=True)
    copy=Path(tempfile.mkdtemp(prefix='parity-sweep-',dir=DEST))
    print(copy,flush=True)
    for folder in ('assets','settings'):
        shutil.copytree(args.ui/folder,copy/folder)
    shutil.copyfile(project,copy/project.name)
    mapping={}
    for pkg in sorted((copy/'assets').glob('*/package.xml')):
        manifest=ET.parse(pkg).getroot()
        for c in manifest.findall('resources/component'):
            uid=manifest.get('id')+c.get('id')
            if not uid.isalnum():raise ValueError(uid)
            mapping['ui://'+uid]=pkg.parent.name+c.get('path','/')+c.get('name')
    urls=list(mapping)[:args.limit]
    plugin=copy/'plugins/geometry'
    plugin.mkdir(parents=True)
    shutil.copyfile(ROOT/'tools/editor-gear-oracle/package.json',plugin/'package.json')
    out=copy/'official.tsv'
    code="local first=nil\nlocal output='"+out.as_posix().replace("'","\\'")+"'\nlocal urls={"+','.join(map(repr,urls))+"}\nlocal emit\n"
    code+=LUA+OFFICIAL
    (plugin/'main.lua').write_text(code,encoding='utf-8')
    # The GPUI diagnostic only executes this repository's fixed observation Lua.
    (copy/'probe.lua').write_text('local emit=fprint\n'+LUA+'\nobserve(probeUrl)\n',encoding='utf-8')
    (copy/'urls.txt').write_text('\n'.join(urls)+'\n',encoding='utf-8')
    proc=subprocess.Popen([str(args.exe),str(copy/project.name),'-logFile',str(copy/'editor.log')])
    if proc.wait(timeout=41)!=0 or not out.exists():raise SystemExit('see isolated editor.log')
    body=out.read_text(encoding='utf-8-sig')
    if body.splitlines()[-1:]!=['PASS']:raise SystemExit(body[:400])
    print('official:',len(body.splitlines()),'rows')
    subprocess.run(['cargo','test','--locked','--offline','--manifest-path','apps/gpui-viewer/Cargo.toml','parity_component_sweep','--','--ignored','--nocapture'],cwd=ROOT,env=dict(os.environ,REA_PARITY_SWEEP=str(copy)),check=True)
    for name in ('official','native'):
        rows=(copy/(name+'.tsv')).read_text(encoding='utf-8-sig').splitlines()
        print(name,collections.Counter(r.split('\t')[0] for r in rows))

if __name__=='__main__':main()
