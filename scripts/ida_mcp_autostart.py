"""让 IDA 一打开就起 MCP 服务（ida-pro-mcp 的插件默认只加载、不启动）。

背景：`mcp-plugin.py` 装进 IDA 后日志只写一句
`[MCP] Plugin loaded, use Edit -> Plugins -> MCP (Ctrl+Alt+M) to start the server`，
也就是说**服务要人点一下或按热键**才起；无人值守的取证链路（REA 的 ida provider、
脚本化批量分析）等不了那一下。这个脚本把「点一下」变成启动即生效：

    ida64.exe -A -S"<repo>/scripts/ida_mcp_autostart.py" <target>

它只做一件事：把插件文件当模块执行一遍，然后调它的 `PLUGIN_ENTRY().run(0)`
——`run()` 里就是 `self.server.start()`（监听 127.0.0.1:13337 的守护线程）。
"""

import importlib.util
import os

PLUGIN_PATHS = [
    os.path.expandvars(r"%APPDATA%\Hex-Rays\IDA Pro\plugins\mcp-plugin.py"),
    r"C:\dev\ida-pro-mcp\mcp-plugin.py",
]


def main():
    path = next((p for p in PLUGIN_PATHS if os.path.exists(p)), None)
    if path is None:
        print("[mcp-autostart] 找不到 mcp-plugin.py，检查 ida-pro-mcp 是否装好")
        return
    try:
        spec = importlib.util.spec_from_file_location("ida_mcp_plugin_autostart", path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        plugin = module.PLUGIN_ENTRY()
        plugin.init()          # 插件在这里才创建 server 对象
        plugin.run(0)          # run() = self.server.start()
        print(f"[mcp-autostart] server started from {path}")
    except Exception as e:  # noqa: BLE001 —— IDA 里抛异常只会在 Output 留一行，别吞
        print(f"[mcp-autostart] failed: {type(e).__name__}: {e}")


main()