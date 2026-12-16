"""Resolve instance sizes against the same source project used by the sweep."""
from collections import Counter
import re
import struct
import xml.etree.ElementTree as ET


def parse_size(raw):
    if not raw:
        return None
    w, h = raw.split(',')
    return float(w), float(h)


def svg_dimensions(path):
    root = ET.parse(path).getroot()
    def pixels(name):
        raw = root.get(name, '').strip()
        if re.fullmatch(r'(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:px)?', raw):
            return float(raw.removesuffix('px'))
        return None
    width, height = pixels('width'), pixels('height')
    size = None if width is None or height is None else (width, height)
    return size, root.get('viewBox')


def original_size(path, kind):
    if not path.is_file():
        return None
    if kind == 'component':
        return parse_size(ET.parse(path).getroot().get('size'))
    if kind == 'image' and path.suffix.lower() == '.png':
        with path.open('rb') as stream:
            header = stream.read(24)
        if len(header) == 24 and header[:8] == b'\x89PNG\r\n\x1a\n' and header[12:16] == b'IHDR':
            return struct.unpack('>II', header[16:24])
    return None


def catalogue(assets):
    resources = {}
    for manifest in sorted(assets.glob('*/package.xml')):
        package = ET.parse(manifest).getroot()
        for entry in package.findall('resources/*'):
            if not entry.get('id') or not entry.get('name'):
                continue
            key = package.get('id'), entry.get('id')
            path = (manifest.parent / entry.get('path', '').strip('/') / entry.get('name')).resolve()
            path.relative_to(assets)
            if key in resources:
                raise ValueError(('duplicate resource', key))
            registered = None
            if entry.tag == 'image' and path.suffix.lower() == '.svg':
                registered = parse_size(entry.get('width')+','+entry.get('height')) if entry.get('width') and entry.get('height') else None
            resources[key] = path, entry.tag, registered
    return resources


def size(row):
    return tuple(None if v == 'nil' else float(v) for v in row[6:8])


def fmt(values):
    return '×'.join('nil' if v is None else format(v, 'g') for v in values) if values else '未解析'


def dimensions(assets, tables, official, native, table):
    assets = assets.resolve()
    resources = catalogue(assets)
    cache = {}
    inherited, explicit = [], []
    for window in tables['windows']:
        uid, source = window['uid'], window['source']
        url = 'ui://' + uid
        owner = uid[:8]
        path, kind, _ = resources[owner, uid[8:]]
        if kind != 'component' or path != (assets / source).resolve():
            raise ValueError(('component registration changed', uid, source))
        def children(stream):
            rows = stream[url][1]
            mapping = {r[3]: size(r) for r in rows}
            if len(mapping) != len(rows):
                raise ValueError(('duplicate child', url))
            return mapping
        left, right = children(official), children(native)
        for node in ET.parse(path).getroot().findall('displayList/*'):
            nid = node.get('id')
            a, b = left.pop(nid), right.pop(nid)
            raw = parse_size(node.get('size'))
            record = dict(source=source, url=url, node=nid, kind=node.tag, official=a, native=b,
                          auto_size=node.get('autoSize'), group=node.get('group'),
                          cues=[c.tag for c in node if c.tag in ('gearSize', 'gearXY', 'relation')])
            if raw is not None:
                if a != b:
                    comparison = '原生等于 XML' if b == raw else '官方等于 XML' if a == raw else '两端均不同于 XML'
                    explicit.append(dict(record, id='EXPLICIT-'+uid+'-'+nid, xml_size=raw, comparison=comparison))
                continue
            if node.tag not in ('component', 'image'):
                continue
            key = node.get('pkg') or owner, node.get('src')
            target, tag, registered = resources.get(key, (None, None, None))
            if target and tag == node.tag and target not in cache:
                if tag == 'image' and target.suffix.lower() == '.svg':
                    cache[target] = svg_dimensions(target)
                else:
                    cache[target] = original_size(target, tag), None
            original, view_box = cache.get(target, (None, None)) if tag == node.tag else (None, None)
            comparison = '源尺寸未解析' if original is None else '官方等于源尺寸' if original == a else '官方与源尺寸不同'
            inherited.append(dict(record, id='INHERIT-'+uid+'-'+nid, package=key[0], resource=key[1],
                                  cross_package=key[0]!=owner, target=target.relative_to(assets).as_posix() if target else '',
                                  source_size=original, package_size=registered, view_box=view_box, comparison=comparison))
        if left or right:
            raise ValueError(('unmapped samples', url))
    rows = inherited + explicit
    actual = {(r['url'], r['node']) for r in rows if r['official'] != r['native']}
    def measured(values):
        return tuple(None if v == 'nil' else float(v) for v in values[2:])

    expected = {(r['url'], r['node']) for r in tables['geometry']
                if measured(r['official']) != measured(r['native'])}
    if actual != expected:
        raise ValueError(('review unclassified size differences', sorted(actual ^ expected)[:5]))
    tables['inherited-size'] = inherited
    tables['explicit-size'] = explicit
    missing = [r for r in inherited if None in r['native']]
    equal = sum(r['source_size'] == r['official'] for r in missing)
    unresolved = sum(r['source_size'] is None for r in missing)
    distinct = len({(r['package'], r['resource']) for r in missing})
    cross = sum(r['cross_package'] for r in missing)
    same = sum(r['native'] == r['xml_size'] for r in explicit)
    linked = lambda r: ', '.join(r['cues']) or '—'
    summary = (f'省略 size 的组件和图片共 {len(inherited)} 个，原生至少一维为 nil 的有 {len(missing)} 个。'
               f'在这批 nil 样本中，官方读值等于源尺寸 {equal} 个，不等 {len(missing)-equal-unresolved} 个，未解析 {unresolved} 个；'
               f'跨包 {cross} 个，去重后涉及 {distinct} 个源资源。另有 {len(explicit)} 个显式 size 读值不同，其中原生与 XML 相等 {same} 个。')
    report = '# 尺寸回读与源文件对照\n\n' + summary + '\n\n'
    report += ('按父组件 URL 和子项 ID 对照 [官方](evidence/sweep-official.tsv) 与 [原生](evidence/sweep-native.tsv) 同步记录。'
               '省略 size 时按 pkg（默认当前包）和 src 查询 package.xml，读取源组件根 size、PNG IHDR 或 SVG 根宽高。'
               '直接子元素的 relation、gearSize、gearXY 只作复验线索。没有执行布局、裁剪或控制器求值，数值相同不能证明具体取值算法。\n\n')
    counts = Counter((r['kind'], r['comparison']) for r in rows)
    report += table(['类别','比较结果','实例数'], [(k,label,n) for (k,label),n in sorted(counts.items())])
    svg = [r for r in inherited if r['target'].lower().endswith('.svg')]
    agree = sum(r['package_size'] == r['official'] for r in svg)
    report += f'\n{len(svg)} 个 SVG 实例中，{agree} 个官方值等于 package.xml 的 width/height。此处只比较登记值与同步回读值。\n'
    groups = Counter((r['target'], r['view_box'], fmt(r['source_size']), fmt(r['package_size']), fmt(r['official'])) for r in svg)
    report += '\n## SVG 实例\n\n只将无单位或 px 的 width、height 当作 SVG 声明尺寸，viewBox 只记录坐标范围。\n\n'
    report += table(['源文件','viewBox','声明尺寸','package.xml width/height','官方回读','引用数'],
                    [(*key, n) for key, n in sorted(groups.items())])
    report += '\n## 显式尺寸且读值不同\n\n[数据](data/explicit-size.jsonl)。autoSize 未写时保留为缺省。\n\n'
    report += table(['组件','子项','类型','XML','官方','原生','autoSize','直接线索'],
                    [(r['source'],r['node'],r['kind'],fmt(r['xml_size']),fmt(r['official']),fmt(r['native']),r['auto_size'] or '缺省',linked(r)) for r in explicit])
    report += '\n## 省略尺寸的组件和图片\n\n[数据](data/inherited-size.jsonl)。优先列出官方与源尺寸不一致或未解析的引用。\n\n'
    report += table(['组件','子项','源资源','文件尺寸','官方','原生','直接线索'],
                    [(r['source'],r['node'],r['target'] or str(r['resource']),fmt(r['source_size']),fmt(r['official']),fmt(r['native']),linked(r))
                     for r in sorted(inherited, key=lambda r: (r['comparison']=='官方等于源尺寸',r['source'],r['node']))])
    return report
