"""Collect Unity Basic publishing observations in a fresh, disposable UI project."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
LUA = r"""
local function log(s)
    CS.System.IO.File.AppendAllText(base..'/trace.txt',tostring(s)..'\n')
end
local function run()
    log(CS.UnityEngine.Application.version)
    local pkg=assert(App.project:GetPackageByName(packageName))
    pkg:EnsureOpen()
    if reopen then
        local item=assert(pkg:FindItemByName('ImagePropsPanel'))
        local doc=assert(App.docView:OpenDocument(item:GetURL(),true))
        local child=assert(doc.content:GetChild('n71'))
        assert(child.text=='local-n71' and not doc.isModified)
        CS.System.IO.File.AppendAllText(base..'/reopen.tsv',item:GetURL()..'\t'..child.id..'\t'..child.text..'\n')
        App.docView:CloseDocument(doc)
    end
    if rename then
        local item=assert(pkg:FindItemByName('XYInput'))
        log(item:GetURL())
        pkg:RenameItem(item,'XYRenamed')
        pkg:Save()
        log(item:GetURL())
    end
    local h=CS.FairyEditor.PublishHandler(pkg, App.project.activeBranch)
    h.exportPath=base..'/official'
    h.exportCodePath=base..'/official/code'
    h.genCode=true
    h.publishDescOnly=desc
    log('genCode='..tostring(h.genCode)..' desc='..tostring(h.publishDescOnly))
    local task=h:Run()
    local function poll()
        if task.IsCompleted then
            log('success='..tostring(h.isSuccess and not task.IsFaulted and not task.IsCanceled))
            CS.UnityEngine.Application.Quit()
        else
            CS.FairyGUI.GTween.DelayedCall(0.2):OnComplete(poll)
        end
    end
    poll()
end
CS.FairyGUI.GTween.DelayedCall(1.5):OnComplete(function()
    local ok,err=pcall(run)
    if not ok then log(err) CS.UnityEngine.Application.Quit() end
end)
"""


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--ui', type=Path, default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    p.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    modes = p.add_mutually_exclusive_group()
    modes.add_argument('--rename', action='store_true')
    modes.add_argument('--builder', action='store_true')
    p.add_argument('--by-name', action='store_true')
    p.add_argument('--saved-native', type=Path, help='paired GPUI delayed-save copy; --ui must be its official counterpart')
    args = p.parse_args()
    if args.saved_native and (not args.builder or not (args.ui/'probe.tsv').is_file()
                              or (args.saved_native/'save-mode').read_text() != 'delayed'):
        p.error('expected --builder and both delayed-save copies')
    project, = args.ui.glob('*.fairy')
    out = ROOT/'out'
    out.mkdir(exist_ok=True)
    base = Path(tempfile.mkdtemp(prefix='parity-publish-', dir=out))
    print(base, flush=True)
    for folder in ('assets', 'settings'):
        shutil.copytree(args.ui/folder, base/folder)
    shutil.copyfile(project, base/project.name)
    settings = base/'settings/Publish.json'
    config = json.loads(settings.read_text(encoding='utf-8-sig'))
    config['path'] = 'official'
    config['codeGeneration'].update(allowGenCode=True, codePath='official/code',
                                    classNamePrefix='UI_', memberNamePrefix='m_', packageName='Parity',
                                    getMemberByName=args.by_name)
    settings.write_text(json.dumps(config), encoding='utf-8')
    native = base/'native'
    for folder in ('assets', 'settings'):
        source = args.saved_native if args.saved_native and folder == 'assets' else base
        shutil.copytree(source/folder, native/folder)
    shutil.copyfile(base/project.name, native/project.name)
    plugin = base/'plugins/parity'
    plugin.mkdir(parents=True)
    shutil.copyfile(ROOT/'tools/editor-gear-oracle/package.json', plugin/'package.json')
    (base/'official/code').mkdir(parents=True)
    package = 'Builder' if args.builder else 'Basic'
    if args.builder:
        (native/'builder-mode').touch()
    for desc in ('false', 'true'):
        header = f'local base={json.dumps(base.as_posix())}\nlocal desc={desc}\nlocal packageName="{package}"\n'
        if args.saved_native:
            header += 'local reopen=true\n'
        (plugin/'main.lua').write_text(header + LUA, encoding='utf-8')
        subprocess.run([args.exe, base/project.name, '-logFile', base/f'{desc}.log'], check=True, timeout=45)
        trace = (base/'trace.txt').read_text(encoding='utf-8-sig').splitlines()
        print(trace, flush=True)
        if trace[-3:] != ['6.1.4', f'genCode=true desc={desc}', 'success=true']:
            raise SystemExit('check trace and editor log')
        if desc == 'false':
            shutil.copytree(base/'official', base/'full', copy_function=shutil.copy2)
    if args.rename:
        header = f'local base={json.dumps(base.as_posix())}\nlocal desc=false\nlocal rename=true\nlocal packageName="Basic"\n'
        (plugin/'main.lua').write_text(header + LUA, encoding='utf-8')
        subprocess.run([args.exe, base/project.name, '-logFile', base/'rename.log'], check=True, timeout=45)
        trace = (base/'trace.txt').read_text(encoding='utf-8-sig').splitlines()
        print(trace[-5:], flush=True)
        if trace[-5:] != ['6.1.4', 'ui://nk9ejx23wqe79a', 'ui://nk9ejx23wqe79a', 'genCode=true desc=false', 'success=true']:
            raise SystemExit('check rename trace')
        (native/'rename-mode').touch()
    subprocess.run(['cargo', 'test', '--offline', '--locked', '--manifest-path',
                    'apps/gpui-viewer/Cargo.toml', 'parity_basic_publish_probe', '--', '--ignored'],
                   env=dict(os.environ, REA_PARITY_PUBLISH=str(native)), cwd=ROOT, check=True)
    if not (native/'samples/complete').is_file():
        raise SystemExit('native capture missing')


if __name__ == '__main__':
    main()
