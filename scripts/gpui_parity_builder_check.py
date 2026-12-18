"""Independent file comparison for the two isolated Builder captures."""
import argparse
import hashlib
import json
from pathlib import Path
import re
from PIL import Image


def sha(data):
    return hashlib.sha256(data).hexdigest()


def inspect(folder):
    root = folder/'code/Builder'
    classes = {}
    bindings = []
    for file in sorted(root.glob('*.cs')):
        rows = [s.strip() for s in file.read_text(encoding='utf-8-sig').splitlines()
                if s.strip() and not s.startswith('/**')]
        if file.name == 'BuilderBinder.cs':
            bindings = [s for s in rows if s.startswith('UIObjectFactory.')]
            rows = [s for s in rows if not s.startswith('UIObjectFactory.')] + sorted(bindings)
        classes[file.stem] = rows
    names = sorted(k for k in classes if k.startswith('UI_'))
    if len(classes) != 180 or len(names) != 179 or sorted(bindings) != [
            f'UIObjectFactory.SetPackageItemExtension({k}.URL, typeof({k}));' for k in names]:
        raise ValueError(f'{folder}: incomplete Binder or class inventory')
    return classes, bindings


def check(root, by_name):
    trace = (root/'trace.txt').read_text(encoding='utf-8-sig').splitlines()
    if trace != [line for desc in ('false', 'true') for line in
                 ('6.1.4', f'genCode=true desc={desc}', 'success=true')]:
        raise ValueError('official capture incomplete')
    native = root/'native'
    settings = Path('settings/Publish.json')
    config = json.loads((native/settings).read_bytes())['codeGeneration']
    if config != json.loads((root/settings).read_bytes())['codeGeneration'] or config['getMemberByName'] != by_name:
        raise ValueError('different generation settings')
    a, b = root/'full', native/'samples/full'
    reference, order = inspect(a)
    report = dict(trace=trace, classes=len(reference)-1, bindings=len(order),
                  normalized_sha256=sha(json.dumps(reference, sort_keys=True).encode()),
                  assignments=[s for k in ['UI_ProjectSettings_adaptation', 'UI_ImagePropsPanel']
                               for s in reference[k] if re.match(r'm_(scaleMode(_2)?|color) =', s)],
                  fields_with_suffix=sum(bool(re.match(r'public \w+ m_\w+_2;', line))
                                         for rows in reference.values() for line in rows))
    for label, folder in [('official_full', a), ('official_desc', root/'official'),
                          ('native_full', b), ('native_desc', native/'samples/desc')]:
        cs, regs = inspect(folder)
        if regs != order:
            raise ValueError(f'{label}: different Binder order')
        if cs != reference:
            raise ValueError(f'{label}: different C# bodies')
        report[label] = dict(files=len(cs), binder_order_equal=regs == order,
                             definition_sha256=sha((folder/'Builder_fui.bytes').read_bytes()))
    report['atlases'] = {}
    for folder, side in [(a, 'official'), (b, 'native')]:
        for png in sorted(folder.glob('*.png')):
            with Image.open(png) as img:
                info = dict(size=list(img.size), rgba=sha(img.convert('RGBA').tobytes()), png=sha(png.read_bytes()))
            report['atlases'].setdefault(png.name, {})[side] = info
    if len(report['atlases']) != 7 or any(set(v) != {'official','native'} for v in report['atlases'].values()):
        raise ValueError('atlas inventory mismatch')
    return report


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('index', type=Path)
    parser.add_argument('name', type=Path)
    args = parser.parse_args()
    result = {'index': check(args.index, False), 'name': check(args.name, True)}
    path = args.index/'builder.json'
    path.write_text(json.dumps(result, indent=2)+'\n', encoding='utf-8')
    print(path)
    baseline = Path(__file__).resolve().parents[1]/'docs/parity/evidence/builder.json'
    if baseline.exists() and json.loads(baseline.read_bytes()) != result:
        raise SystemExit('Builder capture drift')
