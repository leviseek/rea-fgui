"""Compile the unmodified FairyGUI Unity SDK and published C# against a Unity 2018.4 Player. No game code is run."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--bindings', action='store_true', help='execute trusted generated BindAll methods on .NET 8')
    p.add_argument('--sdk', type=Path, required=True, help='FairyGUI package containing Scripts/')
    p.add_argument('--managed', type=Path, required=True, help='Unity 2018.4 Win64 Data/Managed')
    p.add_argument('projects', type=Path, nargs='+', help='isolated gpui_parity_publish.py captures')
    args = p.parse_args()
    parent = Path(__file__).resolve().parents[1] / 'out'
    parent.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix='unity-compile-', dir=parent))
    print(out, flush=True)
    version, path = subprocess.check_output(['dotnet', '--list-sdks'], text=True).splitlines()[-1].split(' [')
    compiler = Path(path.rstrip(']'))/version/'Roslyn/bincore/csc.dll'
    refs = [args.managed/(name+'.dll') for name in ('mscorlib', 'System', 'System.Core', 'System.Xml', 'netstandard')]
    refs.extend(sorted(args.managed.glob('UnityEngine*.dll')))
    defines = ['UNITY_STANDALONE', 'UNITY_STANDALONE_WIN', 'UNITY_2018_4']
    defines.extend(f'UNITY_{year}_{minor}_OR_NEWER' for year, count in ((2017, 4), (2018, 4)) for minor in range(1, count+1))
    report = dict(dotnet=version, sdk=json.loads((args.sdk/'package.json').read_bytes())['version'],
                  core_sha256=hashlib.sha256((args.managed/'UnityEngine.CoreModule.dll').read_bytes()).hexdigest())

    def compile_set(name, sources):
        if not sources:
            raise ValueError(f'empty {name}')
        target = out/(name+'.dll')
        rsp = out/(name+'.rsp')
        lines = ['-define:'+','.join(defines), f'-out:"{target}"']
        lines.extend(f'-r:"{ref.resolve(strict=True)}"' for ref in refs)
        lines.extend(f'"{src.resolve()}"' for src in sources)
        rsp.write_text('\n'.join(lines), encoding='utf-8-sig')
        subprocess.run(['dotnet', compiler, '-noconfig', '-nostdlib', '-nologo', '-target:library', '@'+str(rsp)], check=True)
        report[name] = len(sources)
        print(name, len(sources), flush=True)
        return target

    refs.append(compile_set('FairyGUI', sorted((args.sdk/'Scripts').rglob('*.cs'))))
    for label, base in [('official-full', 'full'), ('official-desc', 'official'),
                        ('native-full', 'native/samples/full'), ('native-desc', 'native/samples/desc')]:
        sources = []
        for project in args.projects:
            files = sorted((project/base/'code').rglob('*.cs'))
            if not files:
                raise ValueError(f'missing {project/base}')
            sources.extend(files)
        assembly = compile_set(label, sources)
        if args.bindings and any(src.name == 'BasicBinder.cs' for src in sources) and any(
                src.name == 'BuilderBinder.cs' for src in sources):
            refs.append(assembly)
            compile_set('probe-' + label, [Path(__file__).with_name('unity') / 'ParityRuntimeProbe.cs'])
            refs.pop()
            del report['probe-' + label]
    (out/'compile.json').write_text(json.dumps(report, indent=2)+'\n')
    if args.bindings:
        # One process per artifact: a previous BindAll must not supply missing registrations.
        helper = out / 'RegistrationProbe.dll'
        rsp = out / 'registration.rsp'
        lines = [f'-r:"{ref.resolve(strict=True)}"' for ref in refs]
        lines.append(f'"{Path(__file__).with_name("unity") / "RegistrationProbe.cs"}"')
        rsp.write_text('\n'.join(lines), encoding='utf-8-sig')
        subprocess.run(['dotnet', compiler, '-noconfig', '-nostdlib', '-nologo', '-target:exe',
                        '-out:' + str(helper), '@' + str(rsp)], check=True)
        for dll in args.managed.glob('UnityEngine*.dll'):
            shutil.copyfile(dll, out / dll.name)
        (out / 'RegistrationProbe.runtimeconfig.json').write_text(json.dumps({'runtimeOptions': {
            'tfm': 'net8.0', 'framework': {'name': 'Microsoft.NETCore.App', 'version': '8.0.0'}}}))
        bindings = {}
        for label in ('official-full', 'official-desc', 'native-full', 'native-desc'):
            result = subprocess.check_output(['dotnet', helper, out / (label + '.dll')], text=True, timeout=30)
            inventory = sorted(result.splitlines())
            binders = [line[7:] for line in inventory if line.startswith('binder ')]
            classes = [line for line in inventory if line.startswith('class ')]
            if not binders or len(classes) + len(binders) != report[label]:
                raise ValueError('unexpected factory inventory: ' + label)
            bindings[label] = dict(binders=binders, registrations=len(classes),
                                   sha256=hashlib.sha256('\n'.join(inventory).encode()).hexdigest())
        if any(item != bindings['official-full'] for item in bindings.values()):
            raise ValueError('registration mismatch')
        (out / 'bindings.json').write_text(json.dumps(bindings, indent=2) + '\n')
        print('BindAll:', bindings['official-full'])


if __name__ == '__main__':
    main()
