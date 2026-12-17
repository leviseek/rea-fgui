"""Index FairyGUI editor evidence without changing either project or installation."""
import argparse
from collections import Counter,defaultdict
import hashlib
import json
from pathlib import Path
import re
import xml.etree.ElementTree as ET

ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'docs/parity'
DATA=OUT/'data'
NATIVE=ROOT/'apps/gpui-viewer/src'
UNKNOWN='UNKNOWN'

def ident(prefix,*keys):
    key=json.dumps(keys,ensure_ascii=False).encode()
    return prefix+'-'+hashlib.sha256(key).hexdigest()[:14]

def read(path):
    return path.read_text(encoding='utf-8-sig')

def jsonl(rows):
    return ''.join(json.dumps(r,ensure_ascii=False,separators=(',',':'))+'\n' for r in rows)

def scan(editor,locales):
    tables=defaultdict(list)
    def record(table,identity,**fields):
        tables[table].append(dict(id=ident(table.upper(),*identity),**fields))
    assets=editor/'ui/assets'
    ui={}
    for manifest in sorted(assets.glob('*/package.xml')):
        package=ET.parse(manifest).getroot()
        for e in package.findall('resources/component'):
            path=manifest.parent/e.get('path','').strip('/')/e.get('name')
            ui[package.get('id')+e.get('id')]=(path,package.get('id'))
    attrs=defaultdict(Counter)
    example={}
    for uid,(path,pkg) in sorted(ui.items()):
        rel=path.relative_to(assets).as_posix()
        obj=ET.parse(path).getroot()
        record('windows',[uid],source=rel,uid=uid,size=obj.get('size'),extension=obj.get('extention'),controls=len(obj.findall('displayList/*')))
        for e in obj.iter():
            for k,v in e.attrib.items():
                pair=e.tag,k
                attrs[pair][v]+=1
                example.setdefault(pair,rel)
        for e in obj.findall('displayList/*'):
            target=ui.get(e.get('pkg',pkg)+e.get('src',''))
            kind=target[0].stem if target else e.tag
            name=e.get('name','')
            eid=e.get('id')
            record('nodes',[uid,eid],uid=uid,node=eid,tag=e.tag,source=rel,kind=kind,xy=e.get('xy'),size=e.get('size'),name=name,auto_size=e.get('autoSize'),source_size=e.get('sourceSize'),relations=any(c.tag=='relation' for c in e),gears=[g.tag for g in e if g.tag.startswith('gear')])
            desc=e.find('Button')
            title=e.get('text') or (desc.get('title') if desc is not None else '')
            props=dict(source=rel,node=eid,name=name,kind=kind,title=title or '',tip=e.get('tooltips',''),visible=e.get('visible','true'),gear=[g.attrib for g in e if g.tag in ('gearDisplay','gearDisplay2')],options=[x.get('title') for x in e.findall('ComboBox/item')],status=UNKNOWN)
            if '/inspectors/' in rel or 'PropsPanel' in rel:
                record('properties',[uid,eid],**props)
            elif rel.startswith('Builder/'):
                record('controls',[uid,eid],**props)
    for key,values in sorted(attrs.items()):
        record('xml',key,tag=key[0],attribute=key[1],source=example[key],uses=sum(values.values()),distinct=len(values),samples=list(values)[:5] if key[1] not in ('text','tooltips','title','name','id') else [])
    languages={}
    for lang in ('en','zh-CN'):
        file=locales/lang/'strings2.xml'
        section=''
        strings={}
        for event,e in ET.iterparse(file,events=('comment','end')):
            if event=='comment': section=e.text.strip()
            elif e.tag=='string': strings[e.get('name')]=(section,''.join(e.itertext()))
        languages[lang]=strings
    for k in sorted(set().union(*languages.values())):
        section,en=languages['en'].get(k,('',''))
        _,zh=languages['zh-CN'].get(k,('',''))
        record('strings',[k],key=k,section=section,en=en,zh=zh)
    for file in sorted((editor/'plugin/LuaAPI').glob('*.lua')):
        if not file.stem.startswith('CS_FairyEditor_'): continue
        owner=file.stem.replace('_','.')
        seen=Counter()
        annotations=[]
        record('api-types',[owner],owner=owner,source=file.name)
        for n,line in enumerate(read(file).splitlines(),1):
            m=re.match(r'---@field\s+(?:(?:public|protected|private)\s+)?(\S+)\s*(.*)|function\s+([^ (]+)\s*(\(.*?\))|---@overload\s+(.+)',line)
            if not m:
                if line.startswith(('---@param','---@return')): annotations.append(line[4:])
                elif line.strip() and not line.startswith('---'):annotations=[]
                continue
            field,ty,method,args,over=m.groups()
            kind='field' if field else 'method' if method else 'overload'
            name=field or (re.split(r'[.:]',method)[-1] if method else 'overload')
            signature=over or (name+' '+ty if field else method+args)
            seen[signature]+=1
            record('plugin-api',[owner,signature,seen[signature]],owner=owner,member=name,kind=kind,signature=signature,annotations=annotations,source=file.name,line=n,status=UNKNOWN)
            if not over:annotations=[]
    # The old grid is an index of evidence, never a list of passed assertions.
    for n,line in enumerate(read(ROOT/'docs/gpui-editor-parity.md').splitlines(),1):
        if re.match(r'^\| [A-Z]\d\d[a-z]? ',line):
            key,title,entry,state,*details=[s.strip() for s in line.strip('|').split('|')]
            tables['legacy'].append(dict(id=key,title=title,entry=entry,previous=state,source='docs/gpui-editor-parity.md',line=n,notes=' | '.join(details)))
    source=read(NATIVE/'desktop/official.rs')
    for m in re.finditer(r'\(\s*"(文件|编辑|资源|工具|视图|帮助)",\s*&\[([^\]]*)\]',source,re.S):
        for title in re.findall(r'"([^"]+)"',m[2]):
            record('native-menu',[m[1],title],menu=m[1],title=title,source='desktop/official.rs',line=source.count('\n',0,m.start())+1)
    for file in sorted(NATIVE.rglob('*.rs')):
        if 'tests' in file.stem: continue
        method=''
        rel=file.relative_to(NATIVE).as_posix()
        occurrences=Counter()
        for n,line in enumerate(read(file).splitlines(),1):
            fn=re.search(r'\bfn (\w+)',line)
            if fn:method=fn[1]
            if re.search(r'(?:keystroke|\.key\b|KeyBinding::new|modifiers\.(?:control|shift|alt|platform))',line) and '"' in line:
                occurrences[method,line.strip()]+=1
                record('shortcut-sites',[rel,method,line.strip(),occurrences[method,line.strip()]],source=rel,line=n,symbol=method,expression=line.strip())
    return tables

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--editor',type=Path,default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor'))
    parser.add_argument('--locales',type=Path,default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor_Data/StreamingAssets/Locales'))
    parser.add_argument('--check',action='store_true')
    args=parser.parse_args()
    from gpui_parity_report import report
    tables=scan(args.editor,args.locales)
    report(tables,args.check,args.editor/'ui/assets')
    DATA.mkdir(parents=True,exist_ok=True)
    for name,rows in tables.items():
        ids=Counter(r['id'] for r in rows)
        if len(ids)!=len(rows):raise ValueError((name,ids.most_common(3)))
        print(name,len(rows))
        body=jsonl(rows)
        file=DATA/(name+'.jsonl')
        if args.check:
            if read(file)!=body:raise ValueError(f'stale {file}')
        else:file.write_text(body,encoding='utf-8',newline='\n')

if __name__=='__main__':main()
