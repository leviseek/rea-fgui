"""Compare editor opening pages with XML selected IDs on an isolated UI project."""
import argparse
from collections import Counter
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

from gpui_parity_probe import ROOT, PLUGIN

LUA = r'''
local function run()
    log('version',CS.UnityEngine.Application.version)
    for _,url in ipairs(urls) do
        local doc=assert(App.docView:OpenDocument(url,true))
        local root=doc.content
        for i=0,root.controllers.Count-1 do
            local c=root.controllers[i]
            log('page',url,i,c.name,c.selectedIndex)
        end
        if url=='ui://2pshu6oitvg7u72' then
            local obj=assert(root:GetChildById('n30'))
            log('label',url,obj.id,obj.text,obj.width,obj.height)
        end
        assert(not doc.isModified,url)
        App.docView:CloseDocument(doc)
    end
    log('PASS')
end
CS.FairyGUI.GTween.DelayedCall(1.5):OnComplete(function()
    local ok,err=pcall(run)
    if not ok then log('error',err) end
    CS.UnityEngine.Application.Quit()
end)
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ui', type=Path, default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    parser.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    args = parser.parse_args()
    (ROOT / 'out').mkdir(exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='parity-pages-', dir=ROOT / 'out'))
    print(work, flush=True)
    for name in ('assets', 'settings'):
        shutil.copytree(args.ui / name, work / name)
    project, = args.ui.glob('*.fairy')
    shutil.copyfile(project, work / project.name)
    sources = {}
    for manifest in sorted((work / 'assets').glob('*/package.xml')):
        pkg = ET.parse(manifest).getroot()
        for item in pkg.findall('resources/component'):
            path = manifest.parent / item.get('path', '/').strip('/') / item.get('name')
            controllers = ET.parse(path).findall('controller')
            if controllers:
                sources['ui://' + pkg.get('id') + item.get('id')] = controllers
    output = work / 'pages.tsv'
    plugin = work / 'plugins/pages'
    plugin.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', plugin / 'package.json')
    header = 'local OUTPUT=' + json.dumps(output.as_posix(), ensure_ascii=False) + '\n'
    header += 'local urls={' + ','.join(map(json.dumps, sources)) + '}\n'
    (plugin / 'main.lua').write_text(header + PLUGIN.split('local function probe()')[0] + LUA, encoding='utf-8')
    proc = subprocess.Popen([args.exe, work / project.name, '-logFile', work / 'editor.log'])
    if proc.wait(timeout=35):
        raise RuntimeError('editor failed')
    rows = output.read_text(encoding='utf-8-sig').splitlines()
    if rows[0] != 'version\t6.1.4' or rows[-1] != 'PASS':
        raise ValueError(rows[-1])
    trace = [rows[0]]
    seen = set()
    counts = Counter()
    for line in rows[1:-1]:
        if line.startswith('label\t'):
            trace.append(line)
            continue
        tag, url, index, name, selected = line.split('\t')
        controller = sources[url][int(index)]
        if tag != 'page' or controller.get('name') != name or (url,index) in seen:
            raise ValueError(line)
        seen.add((url,index))
        ids = controller.get('pages','').split(',')[::2]
        declared = controller.get('selected','-')
        actual = ids[int(selected)] if 0 <= int(selected) < len(ids) else '-'
        trace.append('\t'.join((line, ids[0], declared, actual)))
        counts[declared == ids[0], actual == ids[0], actual == declared] += 1
    if len(seen) != sum(map(len, sources.values())):
        raise ValueError('incomplete controller set')
    print(len(sources), len(seen), counts)
    (work / 'verified.tsv').write_text('\n'.join(trace + ['PASS']) + '\n', encoding='utf-8', newline='\n')


if __name__ == '__main__':
    main()
