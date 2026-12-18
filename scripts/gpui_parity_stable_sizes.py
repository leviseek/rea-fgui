"""Resample only the historical explicit-size differences in a disposable official project."""
import argparse
from collections import defaultdict, Counter
import json
import math
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

from gpui_parity_probe import ROOT, PLUGIN

LUA = r'''
local function later(seconds, fn)
    CS.FairyGUI.GTween.DelayedCall(seconds):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
    end)
end
local function probe(i)
    if i>#cases then log('PASS') CS.UnityEngine.Application.Quit() return end
    local url,ids=cases[i][1],cases[i][2]
    local doc=assert(App.docView:OpenDocument(url,true))
    local function sample(step)
        assert(doc.docURL==url and not doc.isModified,url)
        for _,id in ipairs(ids) do
            local child=assert(doc.content:GetChildById(id),id)
            log(step,url,id,child.width,child.height)
        end
    end
    sample('open')
    later(0.1,function()
        sample('first')
        later(0.2,function()
            sample('last')
            App.docView:CloseDocument(doc)
            probe(i+1)
        end)
    end)
end
later(1.5,function()
    log('version',CS.UnityEngine.Application.version)
    for _,pkg in ipairs({'Basic','Builder'}) do App.project:GetPackageByName(pkg):EnsureOpen() end
    probe(1)
end)
'''


def verify_samples(lines, expected):
    """Require a complete, finite, ordered three-phase record for each URL and child ID."""
    if not lines or lines[0] != 'version\t6.1.4' or lines[-1] != 'PASS':
        raise ValueError('invalid editor version or incomplete sample')
    phases = ('open', 'first', 'last')
    values = {}
    for line in lines[1:-1]:
        step, url, node, width, height = line.split('\t')
        key = (url, node)
        samples = values.setdefault(key, [])
        size = [float(width), float(height)]
        if (key not in expected or len(samples) >= len(phases) or step != phases[len(samples)]
                or not all(math.isfinite(v) for v in size)):
            raise ValueError('unexpected size sample: ' + line)
        samples.append(size)
    if set(values) != set(expected) or any(len(v) != 3 for v in values.values()):
        raise ValueError('missing size samples')
    return values


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ui', type=Path, default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    parser.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    parser.add_argument('--content-probe', action='store_true', help='vary text in four isolated documents')
    args = parser.parse_args()
    data = ROOT / 'docs/parity/data/explicit-size.jsonl'
    cases = defaultdict(list)
    expected = {}
    for line in data.read_text(encoding='utf-8').splitlines():
        row = json.loads(line)
        cases[row['url']].append(row['node'])
        expected[row['url'], row['node']] = row
    (ROOT / 'out').mkdir(exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='parity-stable-', dir=ROOT / 'out'))
    print(work, flush=True)
    project, = args.ui.glob('*.fairy')
    for folder in ('assets', 'settings'):
        shutil.copytree(args.ui / folder, work / folder)
    fairy = work / project.name
    shutil.copyfile(project, fairy)
    if args.content_probe:
        # Only vary text/title attributes in the disposable copy, never geometry.
        mapping = {row['source']: row['url'] for row in expected.values()}
        cases.clear()
        targets = [('Builder/dialogs/DownloadDialog.xml', 'n9', None),
                   ('Builder/dialogs/MultiImageEditDialog.xml', 'n39', 'Button'),
                   ('Builder/RecentItem.xml', 'n0_et85', None),
                   ('Builder/inspectors/RelationLabel.xml', 'n12_gj1q', 'Button')]
        for source, node, child in targets:
            path = work / 'assets' / source
            tree = ET.parse(path)
            obj = tree.find(f'./displayList/*[@id="{node}"]')
            if child:
                obj = obj.find(child)
            attr = 'title' if child else 'text'
            if attr not in obj.attrib:
                raise ValueError((source, node, attr))
            obj.set(attr, 'A')
            tree.write(path, encoding='utf-8')
            cases[mapping[source]].append(node)
        cases[mapping['Builder/inspectors/RelationLabel.xml']].extend(['n14_gj1q', 'n15_erjf'])
    plugin = work / 'plugins/sizes'
    plugin.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', plugin / 'package.json')
    output = work / 'stable.tsv'
    header = 'local OUTPUT=' + json.dumps(output.as_posix(), ensure_ascii=False) + '\n'
    header += 'local cases={' + ','.join('{' + json.dumps(url) + ',{' + ','.join(map(json.dumps, ids)) + '}}'
                                          for url, ids in cases.items()) + '}\n'
    (plugin / 'main.lua').write_text(header + PLUGIN.split('local function probe()')[0] + LUA, encoding='utf-8')
    proc = subprocess.Popen([args.exe, fairy, '-logFile', work / 'editor.log'])
    if proc.wait(timeout=45):
        raise RuntimeError('official editor failed')
    lines = output.read_text(encoding='utf-8-sig').splitlines()
    values = verify_samples(lines, {(url, node) for url, ids in cases.items() for node in ids})
    if args.content_probe:
        for (url, node), samples in values.items():
            print(url, node, samples[-1])
    else:
        summary = Counter()
        for key, row in expected.items():
            start, early, last = values[key]
            summary[row['kind'], start == row['official'], early == last, start == last, last == row['native']] += 1
        print('kind / same as archived / two delays agree / unchanged after open / equals XML', summary)
    output.write_text('\n'.join(lines)+'\n', encoding='utf-8', newline='\n')


if __name__ == '__main__':
    main()
