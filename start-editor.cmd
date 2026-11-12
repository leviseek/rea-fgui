@echo off
setlocal
cd /d "%~dp0"
rem 双击启动编辑器（窗口会一直开着，关掉即停止服务）。
rem 参数：start-editor.cmd [端口] [工程目录]
if "%~2"=="" (
  node scripts\start-editor.mjs --port %~1
) else (
  node scripts\start-editor.mjs --port %~1 --project "%~2"
)
echo.
pause
