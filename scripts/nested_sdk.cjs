// Headless FairyGUI-cocoscreator 1.2.2 timing probe, limited to these graph-only fixtures.
// Usage: node scripts/nested_sdk.cjs <trusted SDK source directory> [package directory]
const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const ts = require('../apps/viewer/node_modules/typescript');
const [source, packageDir] = process.argv.slice(2);
const fixtures = path.resolve(__dirname, '../crates/fgui-render/tests/fixtures/motion');
const read = file => JSON.parse(fs.readFileSync(file, 'utf8'));
assert(source, 'Pass the source/ directory of a trusted FairyGUI-cocoscreator checkout');
const manifest = read(path.join(source, 'package.json'));
assert.equal(manifest.name, 'fairygui-cc');
assert.equal(manifest.version, '1.2.2');

// Keep SDK package decoding, Transition and tween execution intact. Supply only
// engine plumbing and position targets; no Cocos scene, textures or rasterizer.
let tick;
const cc = {
  Node: class {}, Color: class {}, Vec2: class {}, Vec3: class {}, macro: {},
  game: { addPersistRootNode() {} },
  director: { getScheduler: () => ({ schedule(fn) { tick = fn } }) },
};
const modules = new Map();
const files = ['UIPackage', 'PackageItem', 'Transition', 'FieldTypes',
  'utils/ByteBuffer', 'utils/Pool', 'utils/ToolSet', 'utils/PathUtils',
  ...['TweenManager', 'GTween', 'GTweener', 'TweenValue', 'EaseType', 'EaseManager',
    'GPath', 'GPathPoint'].map(id => 'tween/' + id)];
function sdk(id) {
  if (id === 'cc') return cc;
  const name = path.basename(id);
  if (modules.has(name)) return modules.get(name);
  const file = files.find(f => path.basename(f) === name);
  if (!file) return {}; // unused UI classes and asset loaders
  const exports = {};
  modules.set(name, exports);
  const code = ts.transpileModule(fs.readFileSync(path.join(source, 'src', file + '.ts'), 'utf8'), {
    compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.CommonJS },
  }).outputText;
  new Function('exports', 'require', code)(exports, sdk);
  return exports;
}
const { UIPackage, Decls } = sdk('UIPackage');
Decls.UIObjectFactory = { resolveExtension() {} };
const { Transition } = sdk('Transition');
const { ByteBuffer } = sdk('ByteBuffer');

// Read only the graph/instance headers needed by the SDK's Transition.setup.
function component(pkg, name) {
  const buf = pkg.getItemByName(name).rawData;
  const kids = [], clips = [];
  assert(buf.seek(0, 2));
  const count = buf.readShort();
  for (let i = 0; i < count; i++) {
    const len = buf.readShort(), start = buf.position;
    assert(buf.seek(start, 0));
    buf.readByte();
    const src = buf.readS();
    assert.equal(buf.readS(), null); // same package
    const id = buf.readS(), label = buf.readS(), x = buf.readInt(), y = buf.readInt();
    const child = src ? component(pkg, pkg.getItemById(src).name) : {};
    kids.push(Object.assign(child, { id, name: label, x, y,
      setPosition(x, y) { this.x = x; this.y = y },
    }));
    buf.position = start + len;
  }
  const owner = { x: 0, y: 0, kids, clips,
    getChildAt: i => kids[i], getChildById: id => kids.find(k => k.id === id),
    getTransition: key => clips.find(t => t.name === key),
  };
  for (const child of kids) child.parent = owner;
  assert(buf.seek(0, 5));
  const size = buf.readShort();
  for (let i = 0; i < size; i++) {
    const len = buf.readShort(), end = buf.position + len;
    const trans = new Transition(owner);
    trans.setup(buf);
    clips.push(trans);
    buf.position = end;
  }
  return owner;
}

function play(name, trace) {
  const bytes = fs.readFileSync(path.join(packageDir || path.join(fixtures, 'published'), name + '_fui.bytes'));
  const pkg = new UIPackage();
  pkg.loadPackage(new ByteBuffer(Uint8Array.from(bytes).buffer), name);
  const parent = component(pkg, 'Parent');
  const [a, b, c, d] = parent.kids;
  const t = parent.getTransition('probe');
  const samples = read(path.join(fixtures, trace + '.json'));
  let time = 0;
  t.play();
  const rows = samples.map(([at]) => {
    while (time < at) {
      const next = Math.min(time + 1 / 6000, at);
      tick(next - time);
      time = next;
    }
    return [at, [a.kids[0].x, b.kids[0].x, c.x, d.x].map(x => +x.toFixed(4))];
  });
  const items = t._items.map(i => [i.time, i.targetId, i.value.transName, i.value.playTimes, i.tweenConfig?.duration]);
  const child = a.getTransition('move')._totalDuration;
  t.stop(false, false);
  tick(0);
  return { name, items, child, rows };
}
const report = {};
const expectedEdges = read(path.join(fixtures, 'sdk-edges.json'));
for (const [name, trace] of Object.entries({ Mixed: 'nested', Control: 'control', Finite: 'finite',
  Early: 'nested', Late: 'nested', Once: 'nested' })) {
  const result = play(name, trace);
  report[name] = result;
  if (!packageDir) {
    assert(Math.abs(result.child - 4 / 24) < 1e-6);
    assert(Math.abs(result.items[0][0] - 2 / 24) < 1e-6);
    assert(Math.abs(result.items.at(-1)[4] - 20 / 24) < 1e-6);
    if (name !== 'Finite') {
      assert.equal(result.items[2][3], 0);
      const stop = ['Early', 'Once'].includes(name) ? 4 : 7;
      assert(Math.abs(result.items[2][0] - stop / 24) < 1e-6);
    }
    const edges = result.rows.map(([, xy]) => Math.trunc(xy[1]));
    if (name === 'Early') assert.deepEqual(edges.slice(4, 10), [9, 17, 9, 17, 9, 17]);
    if (name === 'Once') assert(edges.slice(4).every(x => x === 24));
    if (name === 'Late') assert.deepEqual(edges.slice(7, 12), [17, 25, 33, 9, 17]);
    if (['Mixed','Control','Finite'].includes(name)) {
      assert.deepEqual(result.rows.map(([at, xy]) => [at, xy.map(Math.trunc)]), expectedEdges[name]);
      const reference = read(path.join(fixtures, trace + '.json'));
      for (const [i, [, xy]] of result.rows.entries()) {
        xy.forEach((x, j) => assert(Math.abs(Math.trunc(x) - reference[i][1][j]) <= 1,
          name + ' frame ' + i + ' row ' + j));
      }
    }
  }
}
console.log(JSON.stringify(report, null, 2));
