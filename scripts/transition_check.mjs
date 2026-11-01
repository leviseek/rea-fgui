#!/usr/bin/env node
/**
 * 过渡预览的纯计算验收：ease 曲线 / repeat·yoyo 进度 / 颜色插值。
 * 只测 apps/viewer/src/render/transition.ts 的数学，不启动浏览器。
 *
 *   node scripts/transition_check.mjs
 */
import assert from 'node:assert/strict'
import {
  easeFn,
  itemProgress,
  itemSpan,
  mixColor,
  rgb,
  secondsToFrames,
  transitionFps,
  transitionFrame,
} from '../apps/viewer/src/render/transition.ts'

const linear = (p) => p
const item = (over) => ({
  time: 0,
  duration: 10,
  repeat: 0,
  yoyo: false,
  ease: linear,
  ...over,
})

// ease：大小写不敏感、QuadOut 中点 0.75、未知名称回退 Linear
assert.equal(easeFn('Linear')(0.3), 0.3)
assert.equal(easeFn('quadout')(0.5), 0.75)
assert.equal(easeFn('QuadIn')(0.5), 0.25)
assert.equal(easeFn('nope')(0.42), 0.42)
assert.equal(easeFn(undefined)(0.42), 0.42)
for (const name of ['SineInOut', 'CubicOut', 'ExpoInOut', 'BackOut', 'BounceOut', 'ElasticOut']) {
  const f = easeFn(name)
  assert.ok(Math.abs(f(0)) < 1e-12, `${name} f(0) ≠ 0`)
  assert.ok(Math.abs(f(1) - 1) < 1e-12, `${name} f(1) ≠ 1`)
}

// 单项进度：未开始 = null；repeat=0 到位后停在 1
assert.equal(itemProgress(item({}), -1), null)
assert.equal(itemProgress(item({}), 0), 0)
assert.equal(itemProgress(item({}), 5), 0.5)
assert.equal(itemProgress(item({}), 10), 1)
assert.equal(itemProgress(item({}), 99), 1)

// repeat=1：第 2 轮继续走；yoyo 第 2 轮反向
assert.equal(itemProgress(item({ repeat: 1 }), 15), 0.5)
assert.equal(itemProgress(item({ repeat: 1 }), 20), 1)
assert.equal(itemProgress(item({ repeat: 1, yoyo: true }), 15), 0.5)
assert.equal(itemProgress(item({ repeat: 1, yoyo: true }), 20), 0)
assert.equal(itemSpan(item({ repeat: 1 })), 20)

// 过渡级 repeat：每轮回绕，播完整轮后停在末帧；无限轮一直回绕
assert.equal(transitionFrame(15, 10, 30), 5)
// 定格到末尾：total 必须是有限的 end（不能传 Infinity，否则 12 % 12 = 0，y=21 会被打回 -34）
assert.equal(transitionFrame(12, 12, 12), 12)
assert.equal(transitionFrame(6, 12, 12), 6)
assert.equal(transitionFrame(30, 10, 30), 10)
assert.equal(transitionFrame(35, 10, 30), 10)
assert.equal(transitionFrame(15, 10, Infinity), 5)
assert.equal(transitionFrame(123, Infinity, Infinity), 123)

// repeat=-1：无限，进度按周期回绕
assert.equal(itemSpan(item({ repeat: -1 })), Infinity)
assert.equal(itemProgress(item({ repeat: -1 }), 35), 0.5)
assert.equal(itemProgress(item({ repeat: -1, yoyo: true }), 35), 0.5)
assert.equal(itemProgress(item({ repeat: -1, yoyo: true }), 45), 0.5)
assert.ok(Math.abs(itemProgress(item({ repeat: -1, yoyo: true }), 55.5) - 0.45) < 1e-9)

// 起始偏移 + ease 作用在进度上
assert.equal(itemProgress(item({ time: 10 }), 5), null)
assert.equal(itemProgress(item({ time: 10 }), 15), 0.5)
assert.equal(itemProgress(item({ duration: 10, ease: easeFn('QuadOut') }), 5), 0.75)

// 颜色
assert.deepEqual(rgb('#ff8000'), [255, 128, 0])
assert.equal(rgb('#fff'), null)
assert.equal(mixColor('#000000', '#ffffff', 0.5), '#808080')
assert.equal(mixColor('#ff0000', '#0000ff', 1), '#0000ff')
assert.equal(mixColor(undefined, '#123456', 0.3), null)

// 过渡帧率：XML 的帧按 fps 折算（官方发布缺省 24，旧预览错误地按 60fps 播）
assert.equal(transitionFps(undefined), 24)
assert.equal(transitionFps(0), 24)
assert.equal(transitionFps(-1), 24)
assert.equal(transitionFps(30), 30)
assert.equal(secondsToFrames(0, 24), 0)
assert.equal(secondsToFrames(0.25, 24), 6)
assert.equal(secondsToFrames(0.5, 30), 15)
assert.equal(secondsToFrames(1, undefined), 24)

console.log('PASS: transition math（ease/repeat/yoyo/color/fps）')