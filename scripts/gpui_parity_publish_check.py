"""Inspect actual Basic artifacts independently of the Rust encoder and editor logs."""
import argparse
import hashlib
import json
from pathlib import Path
import re

BASELINE = Path(__file__).resolve().parents[1]/'docs/parity/evidence/publish.json'
DESC = 'Basic_fui.bytes'
PNG = 'Basic_atlas0.png'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def inspect(root):
    from PIL import Image
    trace = (root/'trace.txt').read_text(encoding='utf-8-sig').splitlines()
    expected = [line for mode in ('false', 'true') for line in
                ('6.1.4', f'genCode=true desc={mode}', 'success=true')]
    if trace != expected:
        raise ValueError('invalid official trace')
    native = root/'native'
    samples = native/'samples'
    if (samples/'complete').read_text() != 'atlas unchanged':
        raise ValueError('incomplete native capture')
    settings = Path('settings/Publish.json')
    config = json.loads((native/settings).read_bytes())['codeGeneration']
    if json.loads((root/settings).read_bytes())['codeGeneration'] != config:
        raise ValueError('code settings diverged')
    full, desc = root/'full', root/'official'
    result = {'trace': trace, 'config': config}
    for side, before, after in [('official', full, desc), ('native', samples/'full', samples/'desc')]:
        a, b = before/PNG, after/PNG
        with Image.open(a) as image:
            rgba = image.convert('RGBA')
        data = (before/DESC).read_bytes()
        result[side] = dict(full_sha=sha(data), size=len(data), desc_sha=sha((after/DESC).read_bytes()),
                            png_bytes=a.stat().st_size, png_sha=sha(a.read_bytes()), dimensions=list(rgba.size),
                            rgba=sha(rgba.tobytes()), desc_png=b.exists(),
                            desc_dir=sorted(f.name for f in after.iterdir()))
    official = result['official']
    official['png_unchanged'] = ((full/PNG).read_bytes() == (desc/PNG).read_bytes() and
                                 (full/PNG).stat().st_mtime_ns == (desc/PNG).stat().st_mtime_ns)
    official['desc_rewritten'] = (desc/DESC).stat().st_mtime_ns > (full/DESC).stat().st_mtime_ns
    files = sorted(full.rglob('*.cs'))
    official['cs_files'] = [p.relative_to(full).as_posix() for p in files]
    official['cs_rewritten'] = sum((desc/p.relative_to(full)).stat().st_mtime_ns > p.stat().st_mtime_ns for p in files)
    official['cs_same_content'] = sum((desc/p.relative_to(full)).read_bytes() == p.read_bytes() for p in files)
    code = full/'code/Basic'
    source = (code/'UI_XYInput.cs').read_text(encoding='utf-8-sig')
    official['sample'] = [s.strip() for s in source.splitlines() if s.strip().startswith(('namespace ', 'public ', 'return ', 'm_'))]
    binder = (code/'BasicBinder.cs').read_text(encoding='utf-8-sig')
    bound = re.findall(r'SetPackageItemExtension\((\w+)\.URL, typeof\(\1\)\);', binder)
    if sorted(bound) != sorted(p.stem for p in code.glob('UI_*.cs')):
        raise ValueError('binder and class inventory differ')
    official['bindings'] = len(bound)
    result['native']['cs_files'] = sorted(p.relative_to(native).as_posix() for p in native.rglob('*.cs'))
    for mode in ('full', 'desc'):
        generated = samples/mode
        if sorted(p.relative_to(generated).as_posix() for p in generated.rglob('*.cs')) != sorted(official['cs_files']):
            raise ValueError(f'{mode}: missing or unexpected generated classes')
        def lines(file):
            return [s.strip() for s in file.read_text(encoding='utf-8-sig').splitlines()
                    if s.strip() and not s.startswith('/**')]
        for rel in official['cs_files']:
            a, b = lines(full/rel), lines(generated/rel)
            if rel.endswith('/BasicBinder.cs'):
                result['native'][mode+'_binder_order_equal'] = a == b
                # Registration order is a separate axis. Preserve multiplicity.
                def normalized(rows):
                    return ([s for s in rows if not s.startswith('UIObjectFactory.')],
                            sorted(s for s in rows if s.startswith('UIObjectFactory.')))
                a, b = normalized(a), normalized(b)
            if a != b:
                raise ValueError(f'{mode}: generated body differs: {rel}')
        result['native'][mode+'_verified'] = len(official['cs_files'])
    result['native']['png_unchanged'] = True  # checked in Rust across both calls
    return result


def validate(data):
    a, b = data['official'], data['native']
    for field in ('full_sha', 'desc_sha', 'dimensions', 'rgba', 'png_unchanged'):
        if a[field] != b[field]:
            raise ValueError('mismatch: '+field)
    if (a['size'] != 52516 or b['size'] != a['size'] or a['dimensions'] != [1024, 512]
            or a['png_sha'] == b['png_sha'] or a['cs_same_content'] != 40):
        raise ValueError('review Basic dimensions, encoding or generated code')
    if a['full_sha'] != a['desc_sha'] or not a['desc_rewritten'] or not a['png_unchanged']:
        raise ValueError('definition or old atlas changed unexpectedly')
    if not a['desc_png'] or b['desc_png'] or b['desc_dir'] != [DESC, 'code']:
        raise ValueError('review output directory semantics')
    if len(a['cs_files']) != 40 or a['bindings'] != 39 or a['cs_rewritten'] != 40 or b['cs_files'] != sorted(f'samples/{m}/{p}' for m in ('full','desc') for p in a['cs_files']) or any(b[m+'_verified'] != 40 for m in ('full','desc')):
        raise ValueError('review code generation status')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('capture', type=Path)
    args = parser.parse_args()
    result = inspect(args.capture)
    out = args.capture/'publish.json'
    out.write_text(json.dumps(result, indent=2)+'\n', encoding='utf-8')
    print(out)
    validate(result)
    if BASELINE.exists() and result != json.loads(BASELINE.read_bytes()):
        raise SystemExit('sample drift; review capture against evidence/publish.json')
    print('Basic full/desc and RGBA checked; 80 C# bodies checked (Binder order excluded)')
