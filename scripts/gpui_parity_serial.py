"""Submit serial names via the live inspector in an isolated FairyGUI project."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

from gpui_parity_probe import ROOT, PLUGIN

PANEL = '''<component size="200,120"><displayList>
<graph id="n1" name="first" xy="90,40" size="20,20" type="rect"/>
<graph id="n2" name="second" xy="10,80" size="20,20" type="rect"/>
<graph id="n3" name="third" xy="50,10" size="20,20" type="rect"/>
</displayList></component>'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ui', type=Path, default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    parser.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    args = parser.parse_args()
    project, = args.ui.glob('*.fairy')
    (ROOT / 'out').mkdir(exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='parity-serial-', dir=ROOT / 'out'))
    print(work, flush=True)
    for folder in ('assets', 'settings'):
        shutil.copytree(args.ui / folder, work / folder)
    fairy = work / project.name
    shutil.copyfile(project, fairy)
    panel = work / 'assets/Builder/inspectors/ImagePropsPanel.xml'
    panel.write_text(PANEL, encoding='utf-8')
    dest = work / 'plugins/serial'
    dest.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', dest / 'package.json')
    output = work / 'serial.tsv'
    code = 'local OUTPUT=' + json.dumps(output.as_posix(), ensure_ascii=False) + '\n'
    code += PLUGIN.split('local function probe()')[0]
    code += (ROOT / 'scripts/parity_serial.lua').read_text(encoding='utf-8')
    (dest / 'main.lua').write_text(code, encoding='utf-8')
    proc = subprocess.Popen([args.exe, fairy, '-logFile', work / 'editor.log'])
    if proc.wait(timeout=26):
        raise RuntimeError('editor failed')
    rows = output.read_text(encoding='utf-8-sig').splitlines()
    print('\n'.join(rows[-20:]))
    expected = [
        'version\t6.1.4',
        'before1\tn3,n1,n2\tfirst\tsecond\tthird\tfalse',
        'after1\tn3,n1,n2\ta1\ta2\ta0\ttrue',
        'undo\tn2,n1,n3\tfirst\tsecond\tthird\tfalse',
        'before2\tn2,n1,n3\tfirst\tsecond\tthird\tfalse',
        'after2\tn2,n1,n3\titem_1\titem_0\titem_2\ttrue',
        'saved\tn2,n1,n3\titem_1\titem_0\titem_2\tfalse',
        'PASS',
    ]
    if rows != expected:
        raise ValueError('review selection order or serial assignment')
    actual = [(n.get('id'), n.get('name')) for n in ET.parse(panel).find('displayList')]
    if actual != [('n1', 'item_1'), ('n2', 'item_0'), ('n3', 'item_2')]:
        raise ValueError(actual)


if __name__ == '__main__':
    main()
