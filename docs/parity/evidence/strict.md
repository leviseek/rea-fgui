# 混合帧率严格回归

基线 cbe4883 + 每周面板工作区。执行：

    cargo test --locked --offline -p fgui-render --test nested_testview mixed_fps_strict_parity -- --ignored --nocapture

退出 101，mixed_fps_strict_parity 断言：

    left:  [[22, 20, 22, 22], [22, 20, 22, 22]]
    right: [[22, 22, 22, 22], [22, 22, 22, 22]]

[测试和参考数据入口](../../../crates/fgui-render/tests/nested_testview.rs)。本轮重跑的是仓库中既有官方 TestView 采样，非重新录制。两组第二子实例各差 2 帧。常规测试 4 过、1 忽略；不要用 SDK 通过或常规测试结果冲销这条。原因未定，待对应父子时钟。
