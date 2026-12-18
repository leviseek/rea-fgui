"""Run FairyGUI document prompts and two real editor processes against disposable projects."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from xml.etree import ElementTree as ET

from gpui_parity_probe import PLUGIN, ROOT

MODES = ('same', 'split', 'btnCancel', 'btnNo', 'btnYes', 'revert')


def capture(ui, exe, out, mode):
    work = out / mode
    project, = ui.glob('*.fairy')
    for folder in ('assets', 'settings'):
        shutil.copytree(ui / folder, work / folder)
    fairy = work / project.name
    shutil.copyfile(project, fairy)
    plugin = work / 'plugins/parity'
    plugin.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', plugin / 'package.json')
    header = (f'local MODE="{mode}"\nlocal ROLE=CS.System.Environment.GetEnvironmentVariable("REA_DOC_ROLE")\n'
              f'local OUTPUT={json.dumps(work.as_posix(), ensure_ascii=False)}.."/"..ROLE..".tsv"\n')
    body = Path(__file__).with_name('parity_documents.lua').read_text(encoding='utf-8')
    (plugin / 'main.lua').write_text(header + PLUGIN.split('local function probe()')[0] + body, encoding='utf-8')
    roles = ('A', 'B') if mode in ('same', 'split') else ('local',)
    processes = {role: subprocess.Popen([exe, fairy, '-logFile', work / (role + '.log')],
                                        env=dict(os.environ, REA_DOC_ROLE=role)) for role in roles}
    rows = []
    for role, proc in processes.items():
        if proc.wait(timeout=38):
            raise RuntimeError(f'{mode}/{role}: editor failed')
        trace = (work / (role + '.tsv')).read_text(encoding='utf-8-sig').splitlines()
        if trace[0] != f'start\t6.1.4\t{mode}\t{role}\t{proc.pid}' or trace[-1] != 'PASS':
            raise RuntimeError(f'{mode}/{role}: see {work}')
        rows.extend(f'{mode}\t{role}\t{line}' for line in trace)
    item = ET.parse(work / 'assets/Builder/inspectors/ImagePropsPanel.xml').find('.//text[@id="n71"]')
    rows.append(f"{mode}\tdisk\tfinal\t{item.get('text')}\t{item.get('xy')}")
    return rows


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--ui', type=Path, default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    p.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    p.add_argument('modes', nargs='*')
    args = p.parse_args()
    modes = args.modes or MODES
    if not set(modes) <= set(MODES) or len(set(modes)) != len(modes):
        p.error('choose distinct modes from ' + ', '.join(MODES))
    (ROOT / 'out').mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix='parity-documents-', dir=ROOT / 'out'))
    print(out, flush=True)
    with (out / 'documents.tsv').open('x', encoding='utf-8', newline='') as report:
        for mode in modes:
            rows = capture(args.ui, args.exe, out, mode)
            report.write('\n'.join(rows) + '\n')
            report.flush()
            print(rows[-1], flush=True)
