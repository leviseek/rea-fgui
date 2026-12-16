"""Run the Windows GPUI save probe in fresh copies; inspect snapshots outside Rust."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
UI = Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui')


def capture(mode):
    root = Path(tempfile.mkdtemp(dir=ROOT/'out', prefix='save-'+mode+'-'))
    print(root, flush=True)
    for part in ('assets', 'settings'):
        shutil.copytree(UI/part, root/part)
    project, = UI.glob('*.fairy')
    shutil.copyfile(project, root/project.name)
    (root/'save-mode').write_text(mode)
    result = subprocess.run(['cargo','test','--offline','--locked','--manifest-path',
                             'apps/gpui-viewer/Cargo.toml','parity_save_probe','--','--ignored','--nocapture'],
                            cwd=ROOT, env=dict(os.environ, REA_PARITY_SAVE=str(root)),
                            stdout=subprocess.PIPE, encoding='utf-8', check=True)
    records = {}
    for line in result.stdout.splitlines():
        if not line.startswith('SAVE '):
            continue
        _, step, child, dirty, text, xy = line.split()
        path = root/f'{step}-{child}.xml'
        row = ET.parse(path).find(f"displayList/text[@id='{child}']")
        record = (dirty, text, xy, row.attrib['text'], row.attrib['xy'])
        records[step, child] = record
        print(mode, step, child, *record, sep='\t')
    for child in ('n17', 'n71'):
        if mode == 'delayed':
            assert records['delayed', child] == records['before', child]
        for step in ('after', 'cancel', 'merge', 'delayed'):
            if step == 'after' or (step, child) in records:
                assert (root/f'{step}-{child}.xml').read_bytes() == (root/f'before-{child}.xml').read_bytes()
        assert records['after', child] == records['before', child]
        assert records['after', child][:2] == ('true', 'local-'+child)
        assert records['reopen', child][0] == 'false'
        assert records['reopen', child][1:3] == records['retry', child][3:]
        assert (root/f'reopen-{child}.xml').read_bytes() == (root/f'retry-{child}.xml').read_bytes()
    xy = '14,6' if mode == 'split' else '4,6'
    assert records['undo', 'n71'] == ('true', 'remote' if mode in ('same','all','delayed') else '颜色', xy, 'local-n71', xy)
    assert records['retry', 'n71'] == records['redo', 'n71'] == records['reopen', 'n71'] == ('false', 'local-n71', xy, 'local-n71', xy)
    assert records['reopen','n17'][1] == ('local-n17' if mode in ('all','locked') else '字体')


if __name__ == '__main__':
    (ROOT/'out').mkdir(exist_ok=True)
    for scenario in ('same', 'split', 'all', 'locked', 'delayed'):
        capture(scenario)
