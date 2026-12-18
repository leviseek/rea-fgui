"""Check keyboard dispatch and focus in an isolated FairyGUI project."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import tempfile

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
    work = Path(tempfile.mkdtemp(prefix='parity-focus_keys-', dir=ROOT / 'out'))
    print(work, flush=True)
    for folder in ('assets', 'settings'):
        shutil.copytree(args.ui / folder, work / folder)
    fairy = work / project.name
    shutil.copyfile(project, fairy)
    panel = work / 'assets/Builder/inspectors/ImagePropsPanel.xml'
    panel.write_text(PANEL, encoding='utf-8')
    dest = work / 'plugins/focus_keys'
    dest.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', dest / 'package.json')
    output = work / 'focus_keys.tsv'
    code = 'local OUTPUT=' + json.dumps(output.as_posix(), ensure_ascii=False) + '\n'
    code += PLUGIN.split('local function probe()')[0]
    code += (ROOT / 'scripts/parity_focus_keys.lua').read_text(encoding='utf-8')
    (dest / 'main.lua').write_text(code, encoding='utf-8')
    proc = subprocess.Popen([args.exe, fairy, '-logFile', work / 'editor.log'])
    if proc.wait(timeout=26):
        raise RuntimeError('editor failed')
    rows = output.read_text(encoding='utf-8-sig').splitlines()
    print('\n'.join(rows[-20:]))
    if not rows or rows[0] != 'version\t6.1.4' or rows[-1] != 'END':
        raise ValueError('incomplete modifier diagnostics')
    if rows.count('unavailable\tlive-modifiers') != 4:
        raise ValueError('modifier state changed; review before classifying any shortcut')
    print('INCONCLUSIVE: live modifiers unavailable; no shortcut result')


if __name__ == '__main__':
    main()
