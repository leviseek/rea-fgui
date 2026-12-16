"""Compare a --rename capture against the initial full publish and on-disk registries."""
from pathlib import Path
import hashlib
import json
import re
import sys
import xml.etree.ElementTree as ET

root = Path(sys.argv[1])
result = {}
for side, project, before, after in [
        ('official', root, root/'full', root/'official'),
        ('native', root/'native', root/'native/samples/full', root/'native/samples/renamed')]:
    package = ET.parse(project/'assets/Basic/package.xml').getroot()
    item = package.find("resources/component[@name='XYRenamed.xml']")
    url = 'ui://' + package.attrib['id'] + item.attrib['id']
    assert url == 'ui://nk9ejx23wqe79a'
    assert package.find("resources/component[@name='XYInput.xml']") is None
    for directory, name in [(before, 'XYInput'), (after, 'XYRenamed')]:
        code = directory/'code/Basic'
        source = (code/f'UI_{name}.cs').read_text(encoding='utf-8-sig')
        assert f'public const string URL = "{url}";' in source
        assert f'CreateObject("Basic", "{name}")' in source
        assert f'partial class UI_{name} : GLabel' in source
        binder = (code/'BasicBinder.cs').read_text(encoding='utf-8-sig')
        bound = re.findall(r'SetPackageItemExtension\((\w+)\.URL, typeof\(\1\)\);', binder)
        assert len(set(bound)) == 39 and sorted(bound) == sorted(p.stem for p in code.glob('UI_*.cs'))
    assert 'XYInput' not in binder and not (code/'UI_XYInput.cs').exists()
    result[side] = dict(url=url, old_in_current=False, registrations=len(bound),
                        sha256=hashlib.sha256((after/'Basic_fui.bytes').read_bytes()).hexdigest())
assert result['official'] == result['native']
result['native_previous_build_retained'] = (root/'native/samples/full/code/Basic/UI_XYInput.cs').exists()
assert result['native_previous_build_retained']
print(json.dumps(result, indent=2))
