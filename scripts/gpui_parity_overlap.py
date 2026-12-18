"""Probe hit testing in the editor process using a disposable overlap fixture."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import tempfile

from gpui_parity_probe import ROOT, PLUGIN

PANEL = '''<component size="200,120"><displayList>
<graph id="base" name="base" xy="10,10" size="70,60" type="rect" fillColor="#ffffff"/>
<graph id="cover" name="cover" xy="40,20" size="70,60" type="rect" fillColor="#ff0000"/>
<graph id="other" name="other" xy="150,70" size="20,20" type="rect" fillColor="#ffffff"/>
</displayList></component>'''


def verify_clicks(rows):
    """Check down and final selections separately; every case starts on other."""
    cases = [
        ('lower', 20, 30, False, 0, 'base'),
        ('upper', 55, 35, False, 0, 'cover'),
        ('locked', 55, 35, True, 0, 'base'),
        ('only', 95, 35, True, 0, '-'),
        ('right', 55, 35, True, 1, 'base'),
        ('right-only', 95, 35, True, 1, '-'),
        ('restored', 55, 35, False, 0, 'cover'),
    ]
    expected = ['version\t6.1.4']
    for step, x, y, locked, button, target in cases:
        down = 'other' if button or target == '-' else target
        expected.append('\t'.join(('click', step, str(x), str(y), str(locked).lower(),
                                   str(button), target, down, target, str(bool(button)).lower(), 'false')))
    expected.append('PASS')
    if rows != expected:
        raise ValueError('review click targets, selections, popup or dirty state')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ui', type=Path, default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    parser.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    parser.add_argument('--clicks', action='store_true',
                        help='dispatch mouse events to Stage.HitTest targets and read selections')
    args = parser.parse_args()
    project, = args.ui.glob('*.fairy')
    (ROOT / 'out').mkdir(exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='parity-overlap-', dir=ROOT / 'out'))
    print(work, flush=True)
    for folder in ('assets', 'settings'):
        shutil.copytree(args.ui / folder, work / folder)
    fairy = work / project.name
    shutil.copyfile(project, fairy)
    panel = work / 'assets/Builder/inspectors/ImagePropsPanel.xml'
    fixture = PANEL.encode('utf-8')
    panel.write_bytes(fixture)
    dest = work / 'plugins/overlap'
    dest.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', dest / 'package.json')
    output = work / 'overlap.tsv'
    code = 'local OUTPUT=' + json.dumps(output.as_posix(), ensure_ascii=False) + '\n'
    code += PLUGIN.split('local function probe()')[0]
    probe = 'parity_overlap_clicks.lua' if args.clicks else 'parity_overlap.lua'
    code += (ROOT / 'scripts' / probe).read_text(encoding='utf-8')
    (dest / 'main.lua').write_text(code, encoding='utf-8')
    proc = subprocess.Popen([args.exe, fairy, '-logFile', work / 'editor.log'])
    if proc.wait(timeout=26):
        raise RuntimeError('editor failed')
    rows = output.read_text(encoding='utf-8-sig').splitlines()
    print('\n'.join(rows[-20:]))
    if panel.read_bytes() != fixture:
        raise ValueError('fixture changed')
    if args.clicks:
        verify_clicks(rows)
        return
    expected = [
        'version\t6.1.4',
        'hit\tlower\t20\t30\tfalse\tbase',
        'hit\tupper\t55\t35\tfalse\tcover',
        'hit\tlocked\t55\t35\ttrue\tbase',
        'hit\tonly\t95\t35\ttrue\t-',
        'hit\trestored\t55\t35\tfalse\tcover',
        'PASS',
    ]
    if rows != expected:
        raise ValueError('review overlap hit order, lock state')


if __name__ == '__main__':
    main()
