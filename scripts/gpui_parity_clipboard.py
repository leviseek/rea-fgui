"""Capture Document selection and paste with an isolated FairyGUI 6.1.4 UI copy."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

from gpui_parity_probe import ROOT, PLUGIN

PANEL = '''<component size="200,120"><displayList>
<graph id="n1" name="first" xy="10,10" size="20,20" type="rect" fillColor="#ffffff"/>
<graph id="n2" name="second" xy="50,30" size="40,20" type="rect" fillColor="#ffffff"/>
<graph id="n3" name="locked" xy="120,10" size="20,20" type="rect" locked="true"/>
<graph id="n4" name="hidden" xy="150,10" size="20,20" type="rect" visible="false"/>
</displayList></component>'''

GROUPS = '''<graph id="n5" name="memberA" xy="15,80" size="10,10" type="rect" group="n7"/>
<graph id="n6" name="memberB" xy="45,80" size="10,10" type="rect" group="n7"/>
<group id="n7" name="pair" xy="15,80" size="40,10"/>'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('ui', type=Path)
    parser.add_argument('--menus', action='store_true', help='exercise the edit menu with a closed group')
    parser.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    args = parser.parse_args()
    project, = args.ui.glob('*.fairy')
    (ROOT / 'out').mkdir(exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='parity-clipboard-', dir=ROOT / 'out'))
    print(work, flush=True)
    for folder in ('assets', 'settings'):
        shutil.copytree(args.ui / folder, work / folder)
    fairy = work / project.name
    shutil.copyfile(project, fairy)
    panel = work / 'assets/Builder/inspectors/ImagePropsPanel.xml'
    xml = PANEL.replace('</displayList>', GROUPS + '</displayList>') if args.menus else PANEL
    panel.write_text(xml, encoding='utf-8')
    plugin = work / 'plugins/parity'
    plugin.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', plugin / 'package.json')
    output = work / 'clipboard.tsv'
    header = 'local OUTPUT=' + json.dumps(output.as_posix(), ensure_ascii=False) + '\n'
    header += 'local MENUS=' + str(args.menus).lower() + '\n'
    body = Path(__file__).with_name('parity_clipboard.lua').read_text(encoding='utf-8')
    (plugin / 'main.lua').write_text(header + PLUGIN.split('local function probe()')[0] + body, encoding='utf-8')
    proc = subprocess.Popen([args.exe, fairy, '-logFile', work / 'editor.log'])
    if proc.wait(timeout=38):
        raise RuntimeError('isolated editor failed')
    trace = output.read_text(encoding='utf-8-sig').splitlines()
    print('\n'.join(trace))
    if not trace[0].startswith('version\t6.1.4\t') or trace[-1] != 'PASS':
        raise ValueError('incomplete official capture')
    rows = ET.parse(panel).findall('./displayList/*')
    final = 'disk\t' + str(len(rows)) + '\t' + ';'.join(row.get('xy') for row in rows)
    print(final)
    output.write_text('\n'.join(trace + [final]) + '\n', encoding='utf-8', newline='\n')


if __name__ == '__main__':
    main()
