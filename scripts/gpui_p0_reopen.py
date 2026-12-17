"""GPUI P0: create an isolated fixture, save through Workspace, verify in FairyGUI."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PLUGIN = r"""
local function log(s)
    CS.System.IO.File.AppendAllText(OUTPUT, tostring(s).."\n")
end
local function check_resources(root)
    assert(root.numChildren == 2, 'expected button and list')
    local button = assert(root:GetChild('sourceButton'), 'button missing')
    local icon = assert(button:GetChild('icon'), 'icon loader missing')
    log(table.concat({'button', tostring(button.resourceURL), tostring(button.icon), tostring(icon.url)}, '	'))
    assert(button.resourceURL == 'ui://nk9ejx23au3n4b', 'button source')
    assert(button.icon == 'ui://nk9ejx23gcza19' and icon.url == button.icon, 'icon binding')
    local list = assert(root:GetChild('choices'), 'list missing')
    log(table.concat({'list', tostring(list.defaultItem), tostring(list.selectionMode),
        tostring(list.autoResizeItem), list.numChildren}, '	'))
    assert(list.defaultItem == 'ui://nk9ejx23au3n6q', 'template binding')
    assert(list.selectionMode == 'multiple' and not list.autoResizeItem, 'list options')
    assert(list.numChildren == 1, 'one item expected')
    local row = list:GetChildAt(0)
    log(table.concat({'item', tostring(row.resourceURL), tostring(row.text)}, '	'))
    assert(row.resourceURL == list.defaultItem and row.text == 'Sample', 'template instance')
end
local function check()
    log('version='..CS.UnityEngine.Application.version)
    local pkg
    local packages = App.project.allPackages
    for i=0,packages.Count-1 do
        if packages[i].name == 'Builder' then pkg = packages[i] end
    end
    pkg:EnsureOpen()
    local item = pkg:FindItemByName('RefreshButton') or pkg:FindItemByName('RefreshButton.xml')
    assert(item.id == 'so5uixicsd' and (RESOURCES or item.exported), 'wrong resource or export flag')
    local url = 'ui://'..pkg.id..item.id
    App.docView:OpenDocument(url, true)
    CS.FairyGUI.GTween.DelayedCall(0.6):OnComplete(function()
        local ok,err = pcall(function()
            local doc = App.docView:FindDocument(url)
            if RESOURCES then
                check_resources(doc.content)
                App.docView:CloseDocument(doc)
                return
            end
            assert(doc.content.numChildren == 7, 'incomplete component')
            for page=0,1 do
                doc:SwitchPage('mode',page)
                local expected = {n1=page==0 and {50,30} or {110,70}, n2={14,14,30},
                    n3={47,24,0,'n4'}, n4={47,24,0,'n6'}, n5={75,23,0,'n6'},
                    n6={47,23}, n7={8,60}}
                for i=0,6 do
                    local o = doc.content:GetChildAt(i)
                    local e = assert(expected[o.id],o.id)
                    expected[o.id] = nil
                    log(table.concat({page,o.id,o.x,o.y,o.rotation,tostring(o.groupId),tostring(o.resourceURL)},'\t'))
                    assert(math.abs(o.x-e[1]) < 0.001 and math.abs(o.y-e[2]) < 0.001, o.id)
                    assert(o.rotation == (e[3] or 0) and o.groupId == e[4], o.id)
                    if o.id=='n7' then assert(o.resourceURL=='ui://nk9ejx23gcza19') end
                end
            end
            App.docView:CloseDocument(doc)
        end)
        log(ok and 'PASS' or err)
        CS.UnityEngine.Application.Quit()
    end)
end
CS.FairyGUI.GTween.DelayedCall(0.8):OnComplete(function()
    local ok,err = pcall(check)
    if not ok then log(err) CS.UnityEngine.Application.Quit() end
end)
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('project', type=Path, help='Canonical FairyGUI-Editor/ui directory')
    parser.add_argument('--editor', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    parser.add_argument('--resources', action='store_true', help='Check button icon and list template bindings')
    args = parser.parse_args()
    src = args.project.resolve()
    project, = src.glob('*.fairy')
    editor = args.editor.resolve(strict=True)
    out = ROOT / 'out'
    out.mkdir(exist_ok=True)
    copy = Path(tempfile.mkdtemp(prefix='gpui-p0-', dir=out))
    print(copy, flush=True)
    for folder in ('assets', 'settings'):
        shutil.copytree(src / folder, copy / folder)
    shutil.copyfile(project, copy / project.name)
    (copy / 'assets/Builder/basic/RefreshButton.xml').rename(copy / 'original.xml')
    prepare = 'p0_prepare_resources' if args.resources else 'p0_prepare_official_reopen'
    subprocess.run(['cargo', 'test', '--locked', '--offline', '--manifest-path',
                    'apps/gpui-viewer/Cargo.toml', prepare, '--', '--ignored'],
                   cwd=ROOT, env=dict(os.environ, REA_P0_COPY=str(copy)), check=True)
    plug = copy / 'plugins/p0'
    plug.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', plug / 'package.json')
    report = copy / 'official.tsv'
    path = report.as_posix().replace("'", "\\'")
    header = f"local OUTPUT = '{path}'\nlocal RESOURCES = {str(args.resources).lower()}\n"
    (plug / 'main.lua').write_text(header + PLUGIN, encoding='utf-8')
    proc = subprocess.Popen([str(editor), str(copy / project.name), '-logFile', str(copy / 'editor.log')])
    if proc.wait(timeout=45) != 0 or not report.exists():
        raise SystemExit(f'Official reopen failed; see {copy / "editor.log"}')
    result = report.read_text(encoding='utf-8-sig')
    print(result)
    if result.splitlines()[-1:] != ['PASS']:
        raise SystemExit('Official values differ')


if __name__ == '__main__':
    main()
