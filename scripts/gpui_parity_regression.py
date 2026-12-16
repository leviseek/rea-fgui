"""Compare a fresh GPUI sweep to a frozen 6.1.4 recording by object ID.

This tool never updates the reference or the generated audit. Run --self-check
against the initial native recording, or pass a new native sweep TSV to compare.
"""
import argparse
from collections import Counter
import json
import math
from pathlib import Path

EVIDENCE = Path(__file__).resolve().parents[1] / 'docs/parity/evidence'
CASES = EVIDENCE / 'size-baseline.jsonl'


def read_sweep(path, official=False):
    lines = path.read_text(encoding='utf-8-sig').splitlines()
    if official and (not lines or lines[0] != 'version\t6.1.4'):
        raise ValueError('expected FairyGUI 6.1.4')
    counts, children, order = {}, {}, {}
    for num, line in enumerate(lines, 1):
        fields = line.split('\t')
        tag = fields[0]
        if tag == 'version' and num == 1 and fields == ['version', '6.1.4']:
            continue
        if fields == ['PASS'] and num == len(lines):
            continue
        if tag == 'doc' and len(fields) == 7:
            url = fields[1]
            if url in counts or not url.startswith('ui://') or int(fields[2]) < 0:
                raise ValueError(f'{path}:{num}: invalid or duplicate document')
            counts[url] = int(fields[2])
            order[url] = []
        elif tag == 'child' and len(fields) == 8:
            url, idx, node = fields[1:4]
            key = url, node
            if url not in counts or int(idx) != len(order[url]) or not node or key in children:
                raise ValueError(f'{path}:{num}: orphan, duplicate or nonsequential child')
            size = tuple(None if v == 'nil' else float(v) for v in fields[6:8])
            if any(not math.isfinite(v) for v in size if v is not None):
                raise ValueError(f'{path}:{num}: nonfinite dimension')
            children[key] = size
            order[url].append(node)
        else:
            raise ValueError(f'{path}:{num}: invalid sweep row')
    if not counts or any(len(order[url]) != count for url, count in counts.items()):
        raise ValueError(f'{path}: truncated sweep')
    return children, order


def baseline():
    official, order = read_sweep(EVIDENCE / 'sweep-official.tsv', official=True)
    if (len(order), len(official)) != (288, 2687):
        raise ValueError('the reference component set changed')
    frozen = {}
    for line in CASES.read_text(encoding='utf-8').splitlines():
        row = json.loads(line)
        key = row['url'], row['node']
        for i, name in enumerate(('width', 'height')):
            if name not in row:
                continue
            case, expected, original = row[name]
            axis = key, i
            if (axis in frozen or not case.startswith('SIZE-') or not case.endswith('-'+name.upper())
                    or official[key][i] != expected or expected == original):
                raise ValueError(f'inconsistent fixed sample: {key} {name}')
            frozen[axis] = case, original
    if (len(frozen), len({k for k, _ in frozen}), len({v[0] for v in frozen.values()})) != (725, 404, 12):
        raise ValueError('fixed size cases are incomplete')
    return official, order, frozen


def evaluate(reference, current):
    official, order, frozen = reference
    native, new_order = current
    if order.keys() != new_order.keys() or official.keys() != native.keys():
        raise ValueError('different component or object IDs; comparisons require the same fixture')
    counts = Counter()
    cases = {}
    details = []
    for key, expected in official.items():
        for i, name in enumerate(('width', 'height')):
            value = native[key][i]
            old = frozen.get((key, i))
            if old:
                case, before = old
                state = 'resolved' if value == expected[i] else 'unchanged' if value == before else 'still_different'
                cases.setdefault(case, Counter())[state] += 1
            elif value != expected[i]:
                case, state, before = None, 'new_difference', expected[i]
            else:
                continue
            counts[state] += 1
            if state != 'unchanged':
                details.append(dict(url=key[0], node=key[1], axis=name, case=case, state=state,
                                    expected=expected[i], previous=before, current=value))
    return dict(documents=len(order), children=len(official), tracked_axes=len(frozen),
                reordered=[k for k in order if order[k] != new_order[k]],
                counts=dict(counts), cases=cases, changes=details)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument('--self-check', action='store_true', help='verify the original recording')
    source.add_argument('--native', type=Path, help='fresh GPUI sweep, not the generated difference table')
    args = parser.parse_args()
    ref = baseline()
    result = evaluate(ref, read_sweep(args.native or EVIDENCE / 'sweep-native.tsv'))
    print(json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True))
    if args.self_check:
        if result['counts'] != {'unchanged': 725} or result['reordered']:
            raise SystemExit('the initial recording no longer reproduces the baseline')
    elif result['counts'].get('new_difference') or result['reordered']:
        raise SystemExit(1)
    elif result['counts'].get('resolved', 0) != len(ref[2]):
        raise SystemExit(2)


if __name__ == '__main__':
    main()
