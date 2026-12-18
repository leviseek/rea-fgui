"""Probe hit testing in the editor process using a disposable overlap fixture."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import tempfile

from gpui_parity_probe import ROOT, PLUGIN

PANEL = '''<component size="200,120"><displayList>
<graph id="base" name="base" xy="10,10" size="70,60" type="rect" fillColor="#ffffff"/>
<graph id="cover" name="cover" xy="40,20" size="70,60" type="rect" fillColor="#ff0000"/>
<graph id="other" name="other" xy="150,70" size="20,20" type="rect" fillColor="#ffffff"/>
</displayList></component>'''


GROUP_PANEL = '''<component size="200,120"><displayList>
<graph id="one" name="one" xy="10,15" size="40,40" type="rect" fillColor="#ffffff" group="pair"/>
<graph id="two" name="two" xy="65,15" size="40,40" type="rect" fillColor="#ff0000" group="pair"/>
<group id="pair" name="pair" xy="10,15" size="95,40"/>
<graph id="other" name="other" xy="125,75" size="20,20" type="rect" fillColor="#ffffff"/>
<graph id="third" name="third" xy="165,75" size="20,20" type="rect" fillColor="#ffffff"/>
</displayList></component>'''


def verify_group_clicks(rows):
    """Validate the actual hits and selections before comparing to GPUI."""
    cases = [
        ('left', 30, 35, 'other', 0, 'pair', 'pair'),
        ('right', 85, 35, 'other', 1, 'pair', 'pair'),
        ('selected', 85, 35, 'pair', 1, 'pair', 'pair'),
        ('multi', 85, 35, 'pair,other', 1, 'pair', 'pair,other'),
        ('reverse', 30, 35, 'other,pair', 1, 'pair', 'other,pair'),
        ('outside', 30, 35, 'other,third', 1, 'pair', 'pair'),
        ('sibling', 135, 85, 'pair,other', 1, 'other', 'pair,other'),
        ('blank', 175, 25, 'pair,other', 1, '-', '-'),
    ]
    expected = ['version\t6.1.4']
    for step, x, y, before, button, target, final in cases:
        down = before if button else target
        expected.append('\t'.join(('group', step, str(x), str(y), before, str(button),
                                   target, down, final, str(bool(button)).lower(), 'false')))
    if rows != expected + ['PASS']:
        raise ValueError('review group hit, prior selection, final selection or popup')


def verify_clicks(rows):
    """Check down and final selections separately; every case starts on other."""
    cases = [
        ('lower', 20, 30, False, 0, 'base'),
        ('upper', 55, 35, False, 0, 'cover'),
        ('locked', 55, 35, True, 0, 'base'),
        ('only', 95, 35, True, 0, '-'),
        ('right', 55, 35, True, 1, 'base'),
        ('right-only', 95, 35, True, 1, '-'),
        ('restored', 55, 35, False, 0, 'cover'),
    ]
    expected = ['version\t6.1.4']
    for step, x, y, locked, button, target in cases:
        down = 'other' if button or target == '-' else target
        expected.append('\t'.join(('click', step, str(x), str(y), str(locked).lower(),
                                   str(button), target, down, target, str(bool(button)).lower(), 'false')))
    expected.append('PASS')
    if rows != expected:
        raise ValueError('review click targets, selections, popup or dirty state')


def verify_menus(rows):
    """Enabled bits: cut, copy, paste, delete, select all, clear selection."""
    if len(rows) != 11 or rows[0] != 'version\t6.1.4' or rows[-1] != 'PASS':
        raise ValueError('incomplete canvas menu capture')
    # An earlier editor process may already have left compatible clipboard data.
    initial = rows[1].split('\t')[-1][2:3]
    if initial not in ('0', '1'):
        raise ValueError('missing initial paste state')
    expected = [
        f'menu\tblank\tother\t-\t00{initial}010',
        f'menu\tsingle\tother\tbase\t11{initial}111',
        f'menu\tmulti\tbase,other\tbase,other\t11{initial}111',
        f'menu\tlocked-only\tother\t-\t00{initial}010',
        f'menu\tmixed\tbase,cover\tbase,cover\t11{initial}111',
        f'menu\tthrough\tother\tbase\t11{initial}111',
        'menu\tcopied\tbase\tbase\t111111',
        'menu\tcopied-empty\tother\t-\t001010',
        'menu\tcopied-mixed\tbase,cover\tbase,cover\t111111',
    ]
    if rows[1:-1] != expected:
        raise ValueError('review canvas menu availability and selected objects')


def verify_mixed_edits(rows):
    """Compare object IDs, locks, sizes, dirty state and available undo history."""
    original = 'base:false:70,60;cover:true:70,60;other:false:20,20'
    pasted = original + ';new:false:70,60;new:false:70,60'
    expected = ['version\t6.1.4']
    for step, items, changed in [
        ('before-copy', original, False), ('copy', original, False),
        ('paste', pasted, True), ('undo-paste', original, False),
        ('before-cut', original, False), ('cut', 'other:false:20,20', True),
        ('undo-cut', original, False), ('before-delete', original, False),
        ('delete', 'other:false:20,20', True), ('undo-delete', original, False),
    ]:
        dirty = str(changed).lower()
        expected.append('\t'.join((step, items, dirty, dirty)))
    if rows != expected + ['PASS']:
        raise ValueError('review mixed selection edits and undo history')


def verify_mixed_layout(rows):
    """Check coordinates, locks, layer order and undo for each operation."""
    floor, base, cover, other = ('floor:0,90:false', 'base:10,10:false',
                                 'cover:40,20:true', 'other:150,70:false')
    original = ';'.join((floor, base, cover, other))
    horizontal = ';'.join((floor, base, 'cover:10,20:true', other))
    vertical = ';'.join((floor, base, 'cover:40,10:true', other))
    up = ';'.join((floor, other, base, cover))
    down = ';'.join((base, cover, floor, other))
    changed = {
        'move': ';'.join((floor, 'base:17,13:false', 'cover:47,23:true', other)),
        'left': horizontal, 'center': horizontal, 'right': horizontal,
        'top': vertical, 'middle': vertical, 'bottom': vertical,
        'moveTop': up, 'moveUp': up, 'moveBottom': down, 'moveDown': down,
    }
    expected = ['version\t6.1.4']
    for action, result in changed.items():
        expected.extend([f'before-{action}\t{original}\tfalse\tfalse',
                         f'{action}\t{result}\ttrue\ttrue',
                         f'after-{action}\t{original}\tfalse\tfalse'])
    if rows != expected + ['PASS']:
        raise ValueError('review mixed layout and undo')
    return list(changed)


PLAIN_PANEL = '''<component size="200,120"><displayList>
<graph id="floor" name="floor" xy="0,100" size="10,10" type="rect"/>
<graph id="low" name="low" xy="18,100" size="10,10" type="rect"/>
<graph id="base" name="base" xy="10,10" size="42,32" type="rect" fillColor="#ffffff"/>
<graph id="gap" name="gap" xy="34,100" size="10,10" type="rect"/>
<graph id="cover" name="cover" xy="80,54" size="20,14" type="rect" fillColor="#ff0000"/>
<graph id="high" name="high" xy="50,100" size="10,10" type="rect"/>
<graph id="other" name="other" xy="150,70" size="20,20" type="rect"/>
</displayList></component>'''


def verify_plain_layout(rows, reverse=False):
    """Replay against fixed coordinates and ID orders, not generated object IDs."""
    import xml.etree.ElementTree as ET
    nodes = ET.fromstring(PLAIN_PANEL).find('displayList')
    original = {obj.get('id'): obj.get('xy') for obj in nodes}
    order = list(original)
    positions = (['80,10', '69,10', '58,10', '10,54', '10,45', '10,36'] if reverse else
                 ['10,54', '21,54', '32,54', '80,10', '80,19', '80,28'])
    actions = {'move': {'base': '17,13', 'cover': '87,57'}}
    for name, xy in zip(('left','center','right','top','middle','bottom'), positions):
        actions[name] = {'base' if reverse else 'cover': xy}
    orders = {
        'moveTop': 'floor low gap high other base cover',
        'moveUp': 'floor low gap base high cover other',
        'moveBottom': 'base cover floor low gap high other',
        'moveDown': 'floor base low cover gap high other',
    }
    baseline = ';'.join(f'{key}:{original[key]}:false' for key in order)
    expected = ['version\t6.1.4']
    for action in [*actions, *orders]:
        ids = orders[action].split() if action in orders else order
        coords = {**original, **actions.get(action, {})}
        result = ';'.join(f'{key}:{coords[key]}:false' for key in ids)
        expected.extend([f'before-{action}\t{baseline}\tfalse\tfalse',
                         f'{action}\t{result}\ttrue\ttrue',
                         f'after-{action}\t{baseline}\tfalse\tfalse'])
    if rows != expected + ['PASS']:
        raise ValueError('review unlocked selection layout and undo')


TRIPLE_PANEL = '''<component size="200,120"><displayList>
<graph id="floor" name="floor" xy="0,100" size="10,10" type="rect"/>
<graph id="low" name="low" xy="18,100" size="10,10" type="rect"/>
<graph id="base" name="base" xy="10,10" size="43,33" type="rect" fillColor="#ffffff"/>
<graph id="gap" name="gap" xy="34,100" size="10,10" type="rect"/>
<graph id="cover" name="cover" xy="80,54" size="20,14" type="rect" fillColor="#ff0000"/>
<graph id="high" name="high" xy="50,100" size="10,10" type="rect"/>
<graph id="other" name="other" xy="114,66" size="66,46" type="rect"/>
</displayList></component>'''


def verify_triple_layout(rows):
    """Validate three selected IDs, command effects and clean undo/no-op baselines."""
    import xml.etree.ElementTree as ET
    original = {n.get('id'): n.get('xy') for n in ET.fromstring(TRIPLE_PANEL).find('displayList')}
    positions = {
        'base-left': {'cover': '10,54', 'other': '10,66'},
        'base-center': {'cover': '21,54', 'other': '-1,66'},
        'base-right': {'cover': '33,54', 'other': '-13,66'},
        'base-top': {'cover': '80,10', 'other': '114,10'},
        'base-middle': {'cover': '80,19', 'other': '114,3'},
        'base-bottom': {'cover': '80,29', 'other': '114,-3'},
        'cover-center': {'base': '68,10', 'other': '57,66'},
        'cover-middle': {'base': '10,44', 'other': '114,38'},
    }
    selections = {'other': 'other base floor', 'high': 'high base other', 'floor': 'floor base gap'}
    orders = {
        'other-moveTop': 'low gap cover high floor base other',
        'other-moveUp': None,
        'other-moveBottom': 'floor base other low gap cover high',
        'other-moveDown': None,
        'high-moveUp': None,
        'high-moveDown': 'floor base low gap high other cover',
        'floor-moveUp': 'low floor cover base gap high other',
        'floor-moveDown': None,
    }
    baseline = ';'.join(f'{key}:{xy}:false' for key, xy in original.items())
    expected = ['version\t6.1.4']
    native = []
    for label in [*positions, *orders]:
        expected.append(f'before-{label}\t{baseline}\tfalse\tfalse')
        if label in orders:
            ids = selections[label.split('-')[0]].split()
            expected.append('\t'.join(['menu', label, 'false', '3', *ids]))
        changed = label in positions or orders[label] is not None
        flag = str(changed).lower()
        coords = {**original, **positions.get(label, {})}
        order = orders[label].split() if orders.get(label) else original
        state = ';'.join(f'{key}:{coords[key]}:false' for key in order)
        expected.extend([f'{label}\t{state}\t{flag}\t{flag}', f'after-{label}\t{baseline}\tfalse\tfalse'])
        native.append('\t'.join(['triple', label, state, 'undo-redo' if changed else 'boundary']))
    if rows != expected + ['PASS']:
        raise ValueError('review three-object alignment, layer boundaries and history')
    return native


SPACING_PANEL = '''<component size="200,120"><displayList>
<graph id="a" name="a" xy="9,6" size="23,16" type="rect"/>
<graph id="b" name="b" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="85,28" size="35,21" type="rect"/>
<graph id="d" name="d" xy="47,63" size="12,12" type="rect"/>
</displayList></component>'''


BOUNDS_PANEL = (SPACING_PANEL.replace('name="a"', 'name="a" restrictSize="20,28,14,18"')
                .replace('name="b"', 'name="b" restrictSize="25,0,0,20"'))


def verify_bounds(rows):
    """Check complete ordered snapshots, including unchanged objects and clean undo."""
    baseline = ['9,6', '152,94', '85,28', '47,63']
    sizes = [(23,16), (27,19), (35,21), (12,12)]
    menu = ('cut,copy,paste,delete,,selectAll,unselectAll,,moveTop,moveUp,moveDown,'
            'moveBottom,exchangePos,,replace,createCom,convertToBitmap,,showInLib')
    expected = ['version\t6.1.4']
    native = []

    def state(xy, wh):
        return ';'.join(f'{key}:{pos}:{w},{h}' for key, pos, (w,h) in zip('abcd', xy, wh))

    def case(label, order, result, restored, swap=False):
        clean = state(baseline, sizes) + '\tfalse\tfalse\t'
        expected.append(f'before-{label}\t{clean}{order}')
        if swap:
            expected.append(f'menu\t{order}\tfalse\t{menu}')
        flag = 'false' if len(order) == 1 else 'true'
        expected.extend([f'{label}\t{result}\t{flag}\t{flag}\t{order}',
                         f'after-{label}\t{clean}{restored}'])
        history = 'disabled' if len(order) == 1 else 'undo-redo'
        native.append(f'bounds\t{label}\t{result}\t{history}')

    for key, widths, heights in [
        ('cadb', (28,28,35,28), (18,18,21,18)),
        ('dbac', (12,12,12,12), (12,12,12,12)),
        ('cdba', (28,35,35,35), (18,20,21,21)),
        ('dacb', (12,12,12,12), (12,12,12,12)),
        ('cb', (23,35,35,12), (16,20,21,12)),
        ('da', (12,27,35,12), (12,19,21,12)),
        ('repeat-cadb', (28,28,35,28), (18,18,21,18)),
    ]:
        order = key.split('-')[-1]
        restored = order[0] + order[:0:-1]
        case(key+'-width', order, state(baseline, zip(widths, (16,19,21,12))), restored)
        case(key+'-height', order, state(baseline, zip((23,27,35,12), heights)), restored)
    for order in ('ac','ca','cad','dac','acd','cadb','dbac','a'):
        ids = sorted(order)
        source = dict(zip(ids, reversed(ids)))
        xy = [baseline['abcd'.index(source.get(k, k))] for k in 'abcd']
        case(order+'-exchange', order, state(xy, sizes), ''.join(ids), True)
    if rows != expected + ['PASS']:
        raise ValueError('review exchange menu, size bounds, geometry, selection and undo')
    return native


HISTORY_PANEL = '''<component size="320,180"><displayList>
<graph id="a" name="a" xy="9,6" size="23,16" type="rect"/>
<graph id="b" name="b" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="85,28" size="35,21" type="rect"/>
<graph id="x" name="x" group="g" xy="200,10" size="20,16" type="rect"/>
<graph id="y" name="y" group="g" xy="230,40" size="14,19" type="rect"/>
<graph id="z" name="z" group="g" xy="260,70" size="12,10" type="rect"/>
<group id="g" name="g" xy="200,10" size="72,70"/>
</displayList></component>'''


NESTED_PANEL = '''<component size="320,180"><displayList>
<graph id="a" name="a" group="i" xy="40,20" size="30,24" type="rect"/>
<graph id="b" name="b" group="i" xy="80,50" size="16,15" type="rect"/>
<graph id="c" name="c" group="i" xy="110,80" size="10,12" type="rect"/>
<group id="i" name="inner" group="o" xy="40,20" size="80,72"/>
<graph id="p" name="p" group="o" xy="10,10" size="12,12" type="rect"/>
<group id="o" name="outer" xy="10,10" size="110,82"/>
<graph id="x" name="x" group="s" xy="180,20" size="28,30" type="rect"/>
<graph id="y" name="y" group="s" xy="220,60" size="20,14" type="rect"/>
<group id="s" name="sibling" xy="180,20" size="60,54"/>
<graph id="r" name="r" xy="260,120" size="30,20" type="rect"/>
</displayList></component>'''
NESTED_STEPS = ('open-o open-i pick-abc width wait undo redo height wait close wait pick-p undo redo '
                'close wait open-s pick-xy height wait undo undo undo redo redo redo close pick-r undo undo '
                'undo redo redo redo open-o open-i pick-b undo undo redo redo close close undo undo undo').split()


SAVE_STEPS = 'open-o open-i pick-abc width height'.split()


SAVEPOINTS = {
    1: 'width save undo redo',
    2: 'width height save undo undo redo redo',
    3: 'width save height undo redo save',
    4: 'width height save undo save redo undo',
    5: 'width save height save undo undo redo redo',
    6: 'width save pick-b undo pick-a redo',
    7: 'width height save undo pick-cb height save reopen',
    8: 'width height save close close pick-r undo redo',
    9: 'width save close close open-s pick-xy height save undo undo redo redo',
    10: 'width height save undo save reopen open-o open-i pick-abc height save reopen',
}


CLOSE_POINTS = {'1': (1,7), '2': (2,10), '4': (4,10), '5': (5,11), '6': (6,9),
                '8': (8,11), '9': (9,15), 'clean': (3,5), 'dirty': (3,6)}


def close_write_result(rows, key, choice, before, panel):
    import hashlib
    case, stop = CLOSE_POINTS[key]
    baseline = (ROOT/'docs/parity/evidence/savepoints-official.tsv').read_text(encoding='utf-8')
    prefix = baseline.split(f'case\t{case}\n', 1)[1].splitlines()[:stop+1]
    button, title = ('btnYes','是') if choice == 'yes' else ('btnNo','否')
    old, stamp = before
    new = panel.read_bytes()
    delta = panel.stat().st_mtime_ns - stamp
    same = str(old == new).lower()
    if rows != prefix + [f'prompt\t是否保存以下各项的修改？\tImagePropsPanel\t{button}\t{title}',
                         f'choice\t{key}\t{button}\t{same}\tclosed', 'PASS']:
        raise ValueError('review pre-close state, prompt, closure or bytes')
    row = '\t'.join(('write',key,choice,'closed',same,str(delta),
                     hashlib.sha256(old).hexdigest(),hashlib.sha256(new).hexdigest()))
    verify_choice_row(row,key,choice)
    return row


def verify_choice_row(row, key, choice):
    import re
    event, point, answer, state, same, elapsed, before, after = row.split('\t')
    changed = key == 'dirty' and choice == 'yes'
    if ((event,point,answer,state) != ('write',key,choice,'closed') or
            not all(re.fullmatch('[0-9a-f]{64}', h) for h in (before,after)) or
            same != str(not changed).lower() or (before != after) != changed or
            (int(elapsed) <= 0 if choice == 'yes' else int(elapsed) != 0)):
        raise ValueError(f'review close answer, hash or modification time: {key} {choice}')
    return before


BATCH_ACTIONS = ('closeOthers','closeRight','saveAll')


def verify_batch_action(row, key, action):
    save_all = action == 'saveAll'
    states = 'clean,clean,clean' if save_all else 'closed,closed,clean'
    prefix = f'batch\t{key}\t{action}\tlist\t'
    listed = '-' if save_all else 'ImagePropsPanel,TextPropsPanel'
    if row != prefix + f'{listed}\t{states}\tsame:new,changed:new,same:same':
        raise ValueError(f'review mixed tab list, scope and disk: {key} {action}')
    native_list = '-' if save_all else 'TextPropsPanel'
    return prefix + f'{native_list}\t{states}\tsame:same,changed:new,same:same'


def verify_batch_point(row, key, choice):
    save = choice == 'yes'
    state = 'closed,closed,closed' if save else 'dirty,dirty,clean'
    disk = 'same:new,changed:new,same:same' if save else 'same:same,same:same,same:same'
    prefix = f'batch\t{key}\t{choice}\tlist\t'
    if row != prefix + f'ImagePropsPanel,TextPropsPanel\t{state}\t{disk}':
        raise ValueError('review batch save list, remaining tabs and disk: '+key)
    native_state = state if save else 'clean,dirty,clean'
    native_disk = 'same:same,changed:new,same:same' if save else disk
    return prefix + f'TextPropsPanel\t{native_state}\t{native_disk}'


def verify_close_choices(rows):
    pairs = iter(rows)
    for key in CLOSE_POINTS:
        if key == 'clean':
            continue
        starts = [verify_choice_row(next(pairs, ''),key,choice) for choice in ('yes','no')]
        if starts[0] != starts[1]:
            raise ValueError('different starting XML: '+key)
    if next(pairs, None) is not None:
        raise ValueError('unexpected close answer samples')


def verify_close_point(rows, key):
    """Require the exact prior checkpoint, prompt text, cancellation and unchanged bytes."""
    case, stop = CLOSE_POINTS[key]
    baseline = (ROOT/'docs/parity/evidence/savepoints-official.tsv').read_text(encoding='utf-8')
    prefix = baseline.split(f'case\t{case}\n', 1)[1].splitlines()[:stop+1]
    expected = list(prefix)
    if key != 'clean':
        expected.append('prompt\t是否保存以下各项的修改？\tImagePropsPanel\t取消\ttrue')
    flag = str(key != 'clean').lower()
    expected.extend([f'closed-check\t{key}\t{flag}\t{flag}\t{flag}\ttrue', 'PASS'])
    if rows != expected:
        raise ValueError('review checkpoint, prompt and tab after close: '+key)
    native = str(key == 'dirty').lower()
    return f'close-point\t{key}\t{native}\t{native}\t{native}\ttrue'


def savepoint_steps(case):
    return ['open-o','open-i','pick-abc'] + SAVEPOINTS[case].split()


def verify_savepoint(rows, case):
    """Validate the recorded disk at each step, before the isolated exit flush."""
    import xml.etree.ElementTree as ET
    steps = savepoint_steps(case)
    if len(rows) != len(steps)+2 or rows[0] != 'version\t6.1.4' or rows[-1] != 'PASS':
        raise ValueError(f'incomplete savepoint {case}')
    disk = ';'.join(f'{e.get("id")}:{e.get("xy")}:{e.get("size")}'
                    for e in ET.fromstring(NESTED_PANEL).find('displayList'))
    native = []
    depth = redo = 0
    for i, action in enumerate(steps, 1):
        label, pair, dirty, undo_flag, redo_flag, ids, group = rows[i].split('\t')
        memory, actual_disk = pair.split('|')
        if action in ('width','height'):
            depth, redo = depth+1, 0
        elif action == 'undo':
            depth, redo = depth-1, redo+1
        elif action == 'redo':
            depth, redo = depth+1, redo-1
        elif action == 'save':
            disk = memory
        elif action == 'reopen':
            depth = redo = 0
            if memory != disk or (ids, group) != ('-', '-'):
                raise ValueError(f'reopen mismatch {case}: {label}')
        if (label != f'{i}-{action}' or disk != actual_disk or min(depth,redo)<0 or
                (undo_flag,redo_flag) != (str(depth>0).lower(),str(redo>0).lower())):
            raise ValueError(f'history or disk mismatch {case}: {label}')
        # Only open auto groups have a deferred rectangle in the official editor.
        rects = {}
        for item in memory.split(';'):
            key, xy, wh = item.split(':')
            rects[key] = tuple(map(int,(xy+','+wh).split(',')))
        for key, members in [('i','abc'), ('o','ip'), ('s','xy')]:
            x,y,w,h = zip(*(rects[k] for k in members))
            live = (min(x),min(y),max(a+b for a,b in zip(x,w))-min(x),
                    max(a+b for a,b in zip(y,h))-min(y))
            if live != rects[key] and (action == 'save' or key not in {'i':'io','o':'o','s':'s','-':''}[group]):
                raise ValueError(f'unexpected bounds {case}: {label}')
            rects[key] = live
        current = ';'.join(f'{k}:{x},{y}:{w},{h}' for k,(x,y,w,h) in rects.items())
        changed = str(current != disk).lower()
        # These official returns to a saved state still report isModified.
        retained = (case,i) in {(1,7),(2,10),(4,10),(5,11),(6,9),(8,11),(9,15)}
        if (dirty,changed) != (('true','false') if retained else (changed,changed)):
            raise ValueError(f'review dirty flag {case}: {label}')
        native.append('\t'.join(('savepoint',str(case),label,current+'|'+disk,changed,undo_flag,redo_flag,ids,group)))
    return native


def verify_nested_save(rows, mode, panel=None):
    """Check the saved model, raw XML, and a newly opened document separately."""
    import xml.etree.ElementTree as ET
    closes = ('inner','outer','closed').index(mode)
    steps = SAVE_STEPS + ['close']*closes + ['save']
    if (rows[0] != 'version\t6.1.4' or rows[-1] != 'PASS' or
            [s.split('\t')[0] for s in rows[1:-3]] != [f'{i}-{s}' for i,s in enumerate(steps,1)]):
        raise ValueError('incomplete nested save')
    def geometry(root):
        return ';'.join(f'{n.get("id")}:{n.get("xy")}:{n.get("size")}' for n in root.find('displayList'))
    root = ET.fromstring(NESTED_PANEL)
    for node in root.find('displayList'):
        size = {'b':'30,24','c':'30,24','i':'100,84','o':'130,94'}.get(node.get('id'))
        if size:
            node.set('size', size)
    final = geometry(root)
    scope = ('abc\ti','i\to','o\t-')[closes]
    expected = [f'{6+closes}-save\t{final}\tfalse\ttrue\tfalse\t{scope}',
                f'disk\t{final}', f'{7+closes}-reopen\t{final}\tfalse\tfalse\tfalse\t-\t-']
    if (not rows[-5].endswith('\ttrue\ttrue\tfalse\t'+scope) or rows[-4:-1] != expected or
            (panel is not None and geometry(ET.parse(panel).getroot()) != final)):
        raise ValueError('review nested save, disk geometry and reopened state: '+mode)
    return [f'nested-save\t{mode}\t{line}' for line in expected]


def verify_nested(rows):
    """An open group keeps its entry bounds; a closed group follows its children."""
    if len(rows) != len(NESTED_STEPS)+2 or rows[0] != 'version\t6.1.4' or rows[-1] != 'PASS':
        raise ValueError('incomplete nested probe')
    import xml.etree.ElementTree as ET
    native, stack, frozen = [], [], {}
    previous = {node.get('id'): tuple(map(int, (node.get('xy')+','+node.get('size')).split(',')))
                for node in ET.fromstring(NESTED_PANEL).find('displayList')}
    for i, action in enumerate(NESTED_STEPS, 1):
        label, geometry, dirty, undo, redo, ids, group = rows[i].split('\t')
        if action.startswith('open-'):
            key = action[-1]
            stack.append(key)
            frozen[key] = previous[key]
        elif action == 'close':
            del frozen[stack.pop()]
        if label != f'{i}-{action}' or group != (stack[-1] if stack else '-'):
            raise ValueError('review nested scope '+label)
        if action == 'wait' and rows[i].split('\t')[1:] != rows[i-1].split('\t')[1:]:
            raise ValueError('state changed during wait '+label)
        rects = {}
        for item in geometry.split(';'):
            key, xy, size = item.split(':')
            rects[key] = tuple(map(int, (xy+','+size).split(',')))
        previous = rects.copy()
        for key, members in [('i','abc'), ('o','ip'), ('s','xy')]:
            x, y, w, h = zip(*(rects[k] for k in members))
            live = (min(x), min(y), max(a+b for a,b in zip(x,w))-min(x),
                    max(a+b for a,b in zip(y,h))-min(y))
            if rects[key] != frozen.get(key, live):
                raise ValueError('review nested bounds '+label+' '+key)
            rects[key] = live
        live_geometry = ';'.join(f'{k}:{x},{y}:{w},{h}' for k,(x,y,w,h) in rects.items())
        native.append('\t'.join(('nested',label,live_geometry,dirty,undo,redo,ids,group)))
    return native


def verify_history(rows):
    """Check ordered selection, history flags and geometry at every operation."""
    steps = ('pick-cab width pick-b undo pick-a redo pick-bc height open pick-xyz width '
             'pick-y undo redo close pick-c undo undo undo redo redo redo undo undo undo').split()
    for pick in ('a','b','c','ab','bc','g'):
        steps.extend(('pick-cab','width','pick-'+pick,'undo'))
    if len(rows) != len(steps)+2 or rows[0] != 'version\t6.1.4' or rows[-1] != 'PASS':
        raise ValueError('incomplete history probe')
    native = []
    depth = redo = 0
    for i, action in enumerate(steps, 1):
        label, geometry, dirty, can_undo, can_redo, ids, group = rows[i].split('\t')
        if action in ('width','height'):
            depth, redo = depth+1, 0
        elif action == 'undo':
            depth, redo = depth-1, redo+1
        elif action == 'redo':
            depth, redo = depth+1, redo-1
        flags = tuple(str(n>0).lower() for n in (depth, depth, redo))
        if (label != f'{i}-{action}' or (dirty, can_undo, can_redo) != flags or
                group != ('g' if 9 <= i <= 14 else '-') or
                (action.startswith('pick-') and ids != action[5:])):
            raise ValueError('review history step '+label)
        # Native auto bounds are live; the official group updates at close.
        row = rows[i]
        if i in (11,12,14):
            if not geometry.endswith('g:200,10:72,70'):
                raise ValueError('review open group bounds')
            row = row.replace('g:200,10:72,70','g:200,10:80,70')
        native.append('sequence\t'+row)
    return native


def verify_follow_up(rows):
    """Check the exact sequence before comparing the snapshots with native replay."""
    if rows[0] != 'version\t6.1.4' or rows[-1] != 'PASS':
        raise ValueError('incomplete follow-up probe')
    snapshots = [row for row in rows[1:-1] if not row.startswith('menu\t')]
    labels = ['cadb-width','cadb-height','cdba-width','cdba-height',
              'ca-exchange','dac-exchange','cadb-exchange','dbac-exchange']
    phases = ('before-', '', 'after-', 'redo-', 'undo2-', 'next-', 'end-')
    if [s.split('\t')[0] for s in snapshots] != [p+k for k in labels for p in phases]:
        raise ValueError('unexpected follow-up sequence')
    for i, label in enumerate(labels):
        order, action = label.split('-')
        exchange = action == 'exchange'
        undo = ''.join(sorted(order)) if exchange else order[0] + order[:0:-1]
        redo = undo[::-1] if exchange else order
        expected = [order, order, undo, redo, undo, undo, undo[0] + undo[:0:-1]]
        case = [s.split('\t') for s in snapshots[i*7:i*7+7]]
        for j, (_, geometry, dirty, history, selection) in enumerate(case):
            flag = 'true' if j % 2 else 'false'
            if (dirty, history, selection) != (flag, flag, expected[j]):
                raise ValueError(f'review history or order: {label} {phases[j]}')
            if j != 5 and geometry != case[j % 2][1]:
                raise ValueError(f'review restored geometry: {label} {phases[j]}')
    return ['follow\t'+row for row in snapshots]


def verify_spacing(rows):
    """Check both selection orders, the dialog before confirmation, final geometry and undo."""
    baseline = 'a:9,6:23,16;b:152,94:27,19;c:85,28:35,21;d:47,63:12,12'
    states = {
        'cadb-width': 'a:9,6:35,16;b:152,94:35,19;c:85,28:35,21;d:47,63:35,12',
        'cadb-height': 'a:9,6:23,21;b:152,94:27,21;c:85,28:35,21;d:47,63:12,21',
        'cadb-columns': 'a:9,6:23,16;b:124,94:27,19;c:74,28:35,21;d:47,63:12,12',
        'cadb-rows': 'a:9,6:23,16;b:152,73:27,19;c:85,28:35,21;d:47,55:12,12',
        'dbac-width': 'a:9,6:12,16;b:152,94:12,19;c:85,28:12,21;d:47,63:12,12',
        'dbac-height': 'a:9,6:23,12;b:152,94:27,12;c:85,28:35,12;d:47,63:12,12',
        'dbac-columns': 'a:9,6:23,16;b:100,94:27,19;c:58,28:35,21;d:39,63:12,12',
        'dbac-rows': 'a:9,6:23,16;b:152,76:27,19;c:85,29:35,21;d:47,57:12,12',
    }
    expected = ['version\t6.1.4']
    for label, state in states.items():
        expected.append(f'before-{label}\t{baseline}\tfalse\tfalse')
        order, action = label.split('-')
        if action in ('columns', 'rows'):
            initial = 15 if action == 'columns' else 6
            value = 7 if order == 'dbac' else initial
            expected.append(f'dialog\t{label}\t{initial}\t{value}\tfalse\tfalse')
        expected.extend([f'{label}\t{state}\ttrue\ttrue', f'after-{label}\t{baseline}\tfalse\tfalse'])
    if rows != expected + ['PASS']:
        raise ValueError('review spacing dialog, same-size geometry and undo')
    return [f'spacing\t{label}\t{state}\tundo-redo' for label, state in states.items()]


TABLE_PANEL = '''<component size="200,120"><displayList>
<graph id="a" name="a" xy="9,6" size="23,16" type="rect"/>
<graph id="b" name="b" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="85,28" size="35,21" type="rect"/>
<graph id="d" name="d" xy="47,63" size="12,12" type="rect"/>
<graph id="e" name="e" xy="125,12" size="16,26" type="rect"/>
</displayList></component>'''
TABLE_TOUCHING = '''<component size="200,120"><displayList>
<graph id="a" name="a" xy="90,6" size="23,16" type="rect"/>
<graph id="b" name="b" xy="152,94" size="27,19" type="rect"/>
<graph id="c" name="c" xy="40,32" size="35,21" type="rect"/>
<graph id="d" name="d" xy="8,53" size="12,12" type="rect"/>
<graph id="e" name="e" xy="123,15" size="16,26" type="rect"/>
</displayList></component>'''


def verify_table(rows, touching=False):
    """Validate dialog defaults, requested settings, every rectangle and undo."""
    import xml.etree.ElementTree as ET
    panel = TABLE_TOUCHING if touching else TABLE_PANEL
    nodes = ET.fromstring(panel).find('displayList')
    baseline = ';'.join(f'{n.get("id")}:{n.get("xy")}:{n.get("size")}' for n in nodes)
    orders = ('cadbe', 'cadb') if touching else ('cadbe', 'ebdac')
    expected = ['version\t6.1.4']
    native = []
    for order in orders:
        if not touching:
            defaults = (3, 15, 14)
            positions = ['9,6 36,46 47,6 9,46 97,6', '9,6 28,36 39,6 9,36 81,6',
                         '9,6 9,61 28,36 9,36 39,6', '9,6 9,97 9,56 9,81 9,26']
        elif order == 'cadbe':
            defaults = (4, 20, 29)
            positions = ['95,6 8,61 40,6 8,6 138,6', '50,6 27,36 8,6 8,36 80,6',
                         '8,6 8,61 27,36 8,36 38,6', '8,6 8,97 8,56 8,81 8,26']
        else:
            defaults = (1, 20, 10)
            positions = ['8,6 8,85 8,32 8,63 123,15', '69,6 8,31 27,6 8,6 123,15',
                         '50,6 27,31 8,6 8,31 123,15', '8,6 8,67 8,26 8,51 123,15']
        for name, columns, coords in zip(('default', 'custom', 'pair', 'single'), (0, 3, 2, 1), positions):
            label = f'{order}-{name}'
            initial = ','.join(map(str, defaults))
            cols, x, y = (columns, 7, 4) if columns else defaults
            state = ';'.join(f'{n.get("id")}:{xy}:{n.get("size")}' for n, xy in zip(nodes, coords.split()))
            expected.extend([f'before-{label}\t{baseline}\tfalse\tfalse',
                             f'dialog\t{label}\t{initial}\t{cols}\t{x}\t{y}\tfalse\tfalse',
                             f'{label}\t{state}\ttrue\ttrue', f'after-{label}\t{baseline}\tfalse\tfalse'])
            native.append(f'table\t{label}\t{initial}\t{state}\tundo-redo')
    if rows != expected + ['PASS']:
        raise ValueError('review table defaults, packing and undo')
    return native


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ui', type=Path, default=Path('D:/ai-work/fgui-agent/FairyGUI-Editor/ui'))
    parser.add_argument('--exe', type=Path, default=Path('C:/dev/FairyGUI-Editor/FairyGUI-Editor.exe'))
    parser.add_argument('--choice', choices=('yes','no'), help='answer a --close-point prompt and compare file bytes and mtime')
    parser.add_argument('--batch-close', choices=('yes','cancel'), help='close all with a changed and a clean tab')
    parser.add_argument('--batch-action', choices=BATCH_ACTIONS, help='mixed savepoint tabs; confirm save')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--table', choices=('regular', 'touching'), help='table dialog and row packing')
    mode.add_argument('--close-point', choices=CLOSE_POINTS, help='request tab close at a saved history checkpoint')
    mode.add_argument('--savepoint', type=int, choices=SAVEPOINTS, help='history across saves, one isolated case')
    mode.add_argument('--nested-save', choices=('inner','outer','closed'), help='save at different group depths and reopen')
    mode.add_argument('--nested', action='store_true', help='nested group bounds and cross-group history')
    mode.add_argument('--history', action='store_true', help='reselection, multiple undo and group scope')
    mode.add_argument('--follow-up', action='store_true', help='equalize immediately after undo/redo')
    mode.add_argument('--bounds', action='store_true', help='exchange and restricted dimensions')
    mode.add_argument('--spacing', action='store_true', help='same size and row/column spacing dialog')
    mode.add_argument('--triple', action='store_true', help='three-way alignment and layer boundaries')
    mode.add_argument('--layout', choices=('forward','reverse'), help='unlocked non-adjacent layers')
    mode.add_argument('--mixed-layout', action='store_true', help='move, align and reorder with a locked layer')
    mode.add_argument('--menus', action='store_true', help='compare canvas menu command states')
    mode.add_argument('--mixed-edits', action='store_true', help='exercise edit menu on a locked and an unlocked graph')
    mode.add_argument('--groups', action='store_true', help='test closed groups and prior selections')
    mode.add_argument('--clicks', action='store_true',
                        help='dispatch mouse events to Stage.HitTest targets and read selections')
    args = parser.parse_args()
    if args.batch_action:
        if args.batch_close:
            parser.error('--batch-action already confirms save')
        args.batch_close = 'yes'
    if args.batch_close and (args.choice or not args.close_point or not args.close_point.isdigit()):
        parser.error('--batch-close requires a numbered --close-point without --choice')
    if args.choice and args.close_point in (None, 'clean'):
        parser.error('--choice requires a close point with a prompt')
    if args.close_point:
        args.savepoint, stop = CLOSE_POINTS[args.close_point]
    project, = args.ui.glob('*.fairy')
    (ROOT / 'out').mkdir(exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix='parity-overlap-', dir=ROOT / 'out'))
    print(work, flush=True)
    for folder in ('assets', 'settings'):
        shutil.copytree(args.ui / folder, work / folder)
    fairy = work / project.name
    shutil.copyfile(project, fairy)
    panel = work / 'assets/Builder/inspectors/ImagePropsPanel.xml'
    xml = PLAIN_PANEL if args.layout else GROUP_PANEL if args.groups else PANEL
    if args.table:
        xml = TABLE_TOUCHING if args.table == 'touching' else TABLE_PANEL
    elif args.nested or args.nested_save or args.savepoint:
        xml = NESTED_PANEL
    elif args.history:
        xml = HISTORY_PANEL
    elif args.bounds or args.follow_up:
        xml = BOUNDS_PANEL
    elif args.spacing:
        xml = SPACING_PANEL
    elif args.triple:
        xml = TRIPLE_PANEL
    if args.mixed_layout:
        xml = PANEL.replace('<displayList>', '<displayList>\n<graph id="floor" name="floor" xy="0,90" size="10,10" type="rect"/>')
    fixture = xml.encode('utf-8')
    panel.write_bytes(fixture)
    dest = work / 'plugins/overlap'
    dest.mkdir(parents=True)
    shutil.copyfile(ROOT / 'tools/editor-gear-oracle/package.json', dest / 'package.json')
    output = work / 'overlap.tsv'
    code = 'local OUTPUT=' + json.dumps(output.as_posix(), ensure_ascii=False) + '\n'
    code += PLUGIN.split('local function probe()')[0]
    probe = 'parity_overlap_clicks.lua' if args.clicks or args.groups or args.menus else 'parity_overlap.lua'
    if args.table:
        probe = 'parity_table.lua'
        code += 'local TOUCHING=' + str(args.table == 'touching').lower() + '\n'
    elif args.spacing or args.bounds or args.follow_up or args.history or args.nested or args.nested_save or args.savepoint:
        probe = 'parity_spacing.lua'
        code += 'local HISTORY=' + str(bool(args.history or args.nested or args.nested_save or args.savepoint)).lower() + '\n'
        if args.nested or args.nested_save or args.savepoint:
            steps = NESTED_STEPS
            if args.savepoint:
                steps = savepoint_steps(args.savepoint)
                if args.close_point:
                    steps = steps[:stop]
                    if args.batch_close:
                        code += 'local BATCH_ACTION=' + json.dumps(args.batch_action or 'closeAll') + '\n'
                        code += 'local BATCH_BUTTON="' + ('btnYes' if args.batch_close=='yes' else 'btnCancel') + '"\n'
                    if args.choice:
                        code += 'local CLOSE_CHOICE="' + ('btnYes' if args.choice == 'yes' else 'btnNo') + '"\n'
                    code += 'local CLOSE_POINT=' + json.dumps(args.close_point) + '\n'
                code += 'local SAVE_PANEL=' + json.dumps(panel.as_posix()) + '\nlocal SAVEPOINT=true\n'
            elif args.nested_save:
                closes = ('inner','outer','closed').index(args.nested_save)
                steps = SAVE_STEPS + ['close']*closes + ['save','reopen']
                code += 'local SAVE_PANEL=' + json.dumps(panel.as_posix()) + '\n'
            code += 'local NESTED={' + ','.join(map(json.dumps, steps)) + '}\n'
        code += 'local BOUNDS=' + str(args.bounds or args.follow_up).lower() + '\n'
        code += 'local FOLLOW_UP=' + str(args.follow_up).lower() + '\n'
    elif args.mixed_edits:
        probe = 'parity_mixed_edits.lua'
    elif args.mixed_layout or args.layout or args.triple:
        probe = 'parity_mixed_layout.lua'
    if probe in ('parity_mixed_layout.lua', 'parity_overlap_clicks.lua', 'parity_spacing.lua', 'parity_table.lua'):
        code += (ROOT / 'scripts/parity_mouse_event.lua').read_text(encoding='utf-8') + '\n'
    code += 'local TRIPLE=' + str(args.triple).lower() + '\n'
    code += 'local PLAIN=' + str(bool(args.layout or args.triple)).lower() + '\n'
    code += 'local REVERSE=' + str(args.layout == 'reverse').lower() + '\n'
    code += 'local GROUPS=' + str(args.groups).lower() + '\n'
    code += 'local MENUS=' + str(args.menus).lower() + '\n'
    code += (ROOT / 'scripts' / probe).read_text(encoding='utf-8')
    (dest / 'main.lua').write_text(code, encoding='utf-8')
    proc = subprocess.Popen([args.exe, fairy, '-logFile', work / 'editor.log'])
    if args.choice or args.batch_close:
        import time
        deadline = time.monotonic() + 20
        while not (work/'ready').exists():
            if proc.poll() is not None or time.monotonic() > deadline:
                raise RuntimeError('no close prompt, inspect isolated editor.log')
            time.sleep(0.05)
        before = panel.read_bytes(), panel.stat().st_mtime_ns
        if args.batch_close:
            paths = [panel, panel.with_name('TextPropsPanel.xml'), panel.with_name('GraphPropsPanel.xml')]
            initial = [(p.read_bytes(),p.stat().st_mtime_ns) for p in paths]
        (work/'go').write_text('go', encoding='ascii')
    if proc.wait(timeout=40 if args.triple or args.bounds or args.follow_up or args.nested else 26):
        raise RuntimeError('editor failed')
    rows = output.read_text(encoding='utf-8-sig').splitlines()
    print('\n'.join(rows[-20:]))
    if args.batch_close:
        case, stop = CLOSE_POINTS[args.close_point]
        base = (ROOT/'docs/parity/evidence/savepoints-official.tsv').read_text(encoding='utf-8')
        prefix = base.split(f'case\t{case}\n',1)[1].splitlines()[:stop+1]
        if rows[:stop+1]!=prefix or rows[-1]!='PASS':
            raise ValueError('review batch checkpoint')
        changes = []
        for p,(old,stamp) in zip(paths,initial):
            changes.append(('changed' if old!=p.read_bytes() else 'same') + ':' +
                           ('new' if stamp!=p.stat().st_mtime_ns else 'same'))
        row = '\t'.join(['batch',args.close_point,args.batch_action or args.batch_close,rows[-2],','.join(changes)])
        if args.batch_action:
            verify_batch_action(row,args.close_point,args.batch_action)
            if b'batch-edited' not in paths[1].read_bytes():
                raise ValueError('missing edited text')
        else:
            verify_batch_point(row,args.close_point,args.batch_close)
        print(row)
        return
    if args.choice:
        print(close_write_result(rows, args.close_point, args.choice, before, panel))
        return
    if args.close_point:
        verify_close_point(rows, args.close_point)
        return
    if args.savepoint:
        verify_savepoint(rows, args.savepoint)
        return
    if args.nested_save:
        verify_nested_save(rows, args.nested_save, panel)
        return
    if panel.read_bytes() != fixture:
        raise ValueError('fixture changed')
    if args.table:
        verify_table(rows, args.table == 'touching')
        return
    if args.nested:
        verify_nested(rows)
        return
    if args.history:
        verify_history(rows)
        return
    if args.follow_up:
        verify_follow_up(rows)
        return
    if args.bounds:
        verify_bounds(rows)
        return
    if args.spacing:
        verify_spacing(rows)
        return
    if args.triple:
        verify_triple_layout(rows)
        return
    if args.layout:
        verify_plain_layout(rows, args.layout == 'reverse')
        return
    if args.mixed_layout:
        verify_mixed_layout(rows)
        return
    if args.mixed_edits:
        verify_mixed_edits(rows)
        return
    if args.menus:
        verify_menus(rows)
        return
    if args.groups:
        verify_group_clicks(rows)
        return
    if args.clicks:
        verify_clicks(rows)
        return
    expected = [
        'version\t6.1.4',
        'hit\tlower\t20\t30\tfalse\tbase',
        'hit\tupper\t55\t35\tfalse\tcover',
        'hit\tlocked\t55\t35\ttrue\tbase',
        'hit\tonly\t95\t35\ttrue\t-',
        'hit\trestored\t55\t35\tfalse\tcover',
        'PASS',
    ]
    if rows != expected:
        raise ValueError('review overlap hit order, lock state')


if __name__ == '__main__':
    main()
