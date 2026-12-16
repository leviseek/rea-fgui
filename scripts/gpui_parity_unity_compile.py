"""Compile the unmodified FairyGUI Unity SDK and published C# against a Unity 2018.4 Player. No game code is run."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--sdk', type=Path, required=True, help='FairyGUI package containing Scripts/')
    p.add_argument('--managed', type=Path, required=True, help='Unity 2018.4 Win64 Data/Managed')
    p.add_argument('projects', type=Path, nargs='+', help='isolated gpui_parity_publish.py captures')
    args = p.parse_args()
    out = Path(tempfile.mkdtemp(prefix='unity-compile-', dir=Path(__file__).resolve().parents[1]/'out'))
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
        compile_set(label, sources)
    (out/'compile.json').write_text(json.dumps(report, indent=2)+'\n')


if __name__ == '__main__':
    main()
