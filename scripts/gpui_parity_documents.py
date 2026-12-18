"""Run FairyGUI document prompts and two real editor processes against disposable projects."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
from xml.etree import ElementTree as ET

from gpui_parity_probe import PLUGIN, ROOT

MODES = ('same', 'split', 'btnCancel', 'btnNo', 'btnYes', 'revert', 'undo')


TAB_MODES = tuple(f'{cmd}-{button}' for cmd in ('closeOthers', 'closeRight', 'closeAll')
                  for button in ('btnCancel', 'btnNo', 'btnYes'))


MENU_MODES = ('close-clean', 'close-btnCancel', 'close-btnNo', 'close-btnYes', 'save', 'saveAll', 'delete-no', 'delete-yes')


FAULT_MODES = tuple(f'{action}-{fault}' for action in ('saveAll', 'closeAll')
                    for fault in ('external', 'split', 'readonly', 'locked'))


def verify_faults(official, native):
    dirty = 'dirty:edit-1,dirty:edit-2,dirty:edit-3'
    clean = dirty.replace('dirty', 'clean')
    closed = 'closed,closed,closed'
    saved = 'edit-1@4,6,edit-2@4,6,edit-3@4,6'
    expected, gpui = [], []
    for mode in FAULT_MODES:
        action, fault = mode.split('-')
        close = action == 'closeAll'
        conflict = fault in ('external', 'split')
        start = 'base,remote,base' if conflict else 'base,base,base'
        disk = saved if conflict else 'edit-1@4,6,base,edit-3@4,6'
        tabs = closed if close else clean if conflict else 'clean:edit-1,dirty:edit-2,clean:edit-3'
        trace = [f'before\t{dirty}\t{3 if close else 1}', f'after\t{tabs}\t{1 if conflict else 3}']
        if not conflict:
            trace.append('button\tn1\t确定')
        if not close and not conflict:
            trace.append(f'retry\t{clean}\t1')
        else:
            trace.append(f'settled\t{tabs}\t1')
        if close:
            reopened = 'edit-2' if conflict else 'base-2'
            trace.append(f'reopened\tclosed,clean:{reopened},closed\t1')
        trace.append(f'disk\t{start}\t{disk}\t{disk if close else saved}')
        expected.extend(mode+'\t'+line for line in trace)
        reason = 'conflict' if conflict else 'replace'
        gpui.append(f'fault\t{mode}\t{reason}\tunchanged\t{dirty}\tretry:3')
    if official != expected or native != gpui:
        raise ValueError('review batch save failure evidence: disk, drafts, reopen or retry')


def capture_fault(exe, fairy, mode):
    import _winapi
    work = fairy.parent
    paths = [work / 'assets/Builder/inspectors' / (name + 'PropsPanel.xml')
             for name in ('Text', 'Graph', 'Image')]
    for i, path in enumerate(paths, 1):
        path.write_bytes((f'<component size="200,120"><displayList><text id="n17" name="label" '
                          f'xy="4,6" size="40,20" text="base-{i}"/></displayList></component>').encode())
    base = [path.read_bytes() for path in paths]
    target = paths[1]
    fault = mode.split('-')[1]
    remote = base[1].replace(b'base-2', b'remote') if fault == 'external' else base[1].replace(b'4,6', b'14,6')
    log = work / 'local.tsv'
    proc = subprocess.Popen([exe, fairy, '-logFile', work / 'local.log'], env=dict(os.environ, REA_DOC_ROLE='local'))

    def wait(flag):
        deadline = time.monotonic() + 18
        while not (work / flag).exists():
            if proc.poll() is not None or time.monotonic() > deadline:
                raise RuntimeError(f'{mode}: missing {flag}, see {work}')
            time.sleep(.05)

    def disk():
        values = []
        for i, path in enumerate(paths, 1):
            data = path.read_bytes()
            obj = ET.fromstring(data).find('.//text[@id="n17"]')
            if data == base[i-1]:
                values.append('base')
            elif i == 2 and data == remote:
                values.append('remote')
            else:
                values.append(obj.get('text') + '@' + obj.get('xy'))
        return ','.join(values)

    handle = None
    try:
        wait('ready')
        if fault in ('external', 'split'):
            target.write_bytes(remote)
        elif fault == 'readonly':
            target.chmod(0o444)
        else:
            handle = _winapi.CreateFile(str(target), 0x80000000, 1, 0, 3, 0, 0)
        before = disk()
        (work / 'go').touch()
        wait('sampled')
        after = disk()
        if handle is not None:
            _winapi.CloseHandle(handle)
            handle = None
        if fault == 'readonly':
            target.chmod(0o666)
        (work / 'resume').touch()
        if proc.wait(timeout=12):
            raise RuntimeError(f'{mode}: editor failed')
        trace = log.read_text(encoding='utf-8-sig').splitlines()
        if trace[0] != f'start\t6.1.4\t{mode}\tlocal\t{proc.pid}' or trace[-1] != 'PASS':
            raise RuntimeError(f'{mode}: review {log}')
        return [mode+'\t'+line for line in trace[1:-1]] + [f'{mode}\tdisk\t{before}\t{after}\t{disk()}']
    finally:
        if handle is not None:
            _winapi.CloseHandle(handle)
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=5)
        if fault == 'readonly':
            target.chmod(0o666)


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
    script = 'parity_tabs.lua' if mode in TAB_MODES + MENU_MODES else 'parity_documents.lua'
    if mode in FAULT_MODES:
        script = 'parity_save_faults.lua'
    if mode.startswith('delete-'):
        script = 'parity_delete.lua'
        resource = work / 'assets/Basic/ColorPicker/ColorInputWithPreset.xml'
        package = work / 'assets/Basic/package.xml'
        user = work / 'assets/Builder/inspectors/ImagePropsPanel.xml'
        def inventory():
            return {p.relative_to(work): p.read_bytes() for p in (work / 'assets').rglob('*') if p.is_file()}
        before = inventory()
        if not resource.is_file() or not ET.parse(user).findall('.//*[@src="p06b7x"][@pkg="nk9ejx23"]'):
            raise ValueError('wrong cross-package sample')
    body = Path(__file__).with_name(script).read_text(encoding='utf-8')
    (plugin / 'main.lua').write_text(header + PLUGIN.split('local function probe()')[0] + body, encoding='utf-8')
    if mode in FAULT_MODES:
        return capture_fault(exe, fairy, mode)
    roles = ('A', 'B') if mode in ('same', 'split', 'undo') else ('local',)
    processes = {role: subprocess.Popen([exe, fairy, '-logFile', work / (role + '.log')],
                                        env=dict(os.environ, REA_DOC_ROLE=role)) for role in roles}
    rows = []
    if mode == 'undo':
        if len({proc.pid for proc in processes.values()}) != 2:
            raise RuntimeError('expected two distinct editor processes')
    for role, proc in processes.items():
        if proc.wait(timeout=38):
            raise RuntimeError(f'{mode}/{role}: editor failed')
        trace = (work / (role + '.tsv')).read_text(encoding='utf-8-sig').splitlines()
        if trace[0] != f'start\t6.1.4\t{mode}\t{role}\t{proc.pid}' or trace[-1] != 'PASS':
            raise RuntimeError(f'{mode}/{role}: see {work}')
        rows.extend(f'{mode}\t{role}\t{line}' for line in trace)
    if mode.startswith('delete-'):
        after = inventory()
        changed = sorted(str(p.as_posix()) for p in before.keys() | after.keys() if before.get(p) != after.get(p))
        registered = bool(ET.parse(package).findall('.//*[@id="p06b7x"]'))
        referenced = bool(ET.parse(user).findall('.//*[@src="p06b7x"][@pkg="nk9ejx23"]'))
        rows.append(f"{mode}\tdisk\tfinal\t{resource.is_file()}\t{registered}\t{referenced}\t{','.join(changed) or '-'}")
        return rows
    if mode in TAB_MODES + MENU_MODES:
        results = []
        for line in trace:
            if not line.startswith('edit\t'):
                continue
            _, index, name, obj, original = line.split('\t')
            xml = ET.parse(work / 'assets/Builder/inspectors' / (name + '.xml'))
            value = xml.find(f'.//text[@id="{obj}"]').get('text')
            if value not in (original, 'edit-' + index):
                raise ValueError((mode, name, value))
            results.append('saved' if value != original else 'original')
        if len(results) != 4:
            raise ValueError('incomplete tab sample')
        rows.append(f"{mode}\tdisk\tfinal\t{','.join(results)}")
        return rows
    item = ET.parse(work / 'assets/Builder/inspectors/ImagePropsPanel.xml').find('.//text[@id="n71"]')
    if mode == 'undo' and item.get('xy') != '24,6':
        raise ValueError('review disk position after undo: ' + str(item.get('xy')))
    rows.append(f"{mode}\tdisk\tfinal\t{item.get('text')}\t{item.get('xy')}")
    return rows


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--ui', type=Path, default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    p.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    group = p.add_mutually_exclusive_group()
    group.add_argument('--tabs', action='store_true', help='run the nine tab context menu cases')
    group.add_argument('--menus', action='store_true', help='single close and file menu saves')
    group.add_argument('--faults', action='store_true', help='Windows: batch save and close with a failing second file')
    p.add_argument('modes', nargs='*')
    args = p.parse_args()
    available = FAULT_MODES if args.faults else MENU_MODES if args.menus else TAB_MODES if args.tabs else MODES
    modes = args.modes or available
    if not set(modes) <= set(available) or len(set(modes)) != len(modes):
        p.error('choose distinct modes from ' + ', '.join(available))
    (ROOT / 'out').mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix='parity-documents-', dir=ROOT / 'out'))
    print(out, flush=True)
    with (out / 'documents.tsv').open('x', encoding='utf-8', newline='') as report:
        for mode in modes:
            rows = capture(args.ui, args.exe, out, mode)
            report.write('\n'.join(rows) + '\n')
            report.flush()
            print(rows[-1], flush=True)
