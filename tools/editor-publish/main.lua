-- 官方编辑器发布：对指定包跑 PublishHandler，只写 desc（不含资源/代码），供字节对照。
-- 目标包从 C:/Temp/rea-publish-targets.txt 读取（一行一个包名，默认 Basic）。
local LOG = "C:/Temp/fgui-publish.log"
local OUT = "C:/Temp/rea-official-publish"
local TARGETS = "C:/Temp/rea-publish-targets.txt"

local function w(s)
    pcall(function()
        CS.System.IO.File.AppendAllText(LOG, tostring(s) .. "\n")
    end)
end

local function ensure_dir(dir)
    pcall(function()
        CS.System.IO.Directory.CreateDirectory(dir)
    end)
end

local function read_targets()
    local ok, text = pcall(function()
        return CS.System.IO.File.ReadAllText(TARGETS)
    end)
    if not ok or text == nil or tostring(text):match("^%s*$") then return { "Basic" } end
    local list = {}
    for line in tostring(text):gmatch("[^\r\n]+") do
        local name = line:match("^%s*(.-)%s*$")
        if name ~= "" then table.insert(list, name) end
    end
    return list
end

local function find_pkg(name)
    local pkgs = App.project.allPackages
    for i = 0, pkgs.Count - 1 do
        local p = pkgs[i]
        if p.name == name or p.id == name then return p end
    end
    return nil
end

local function list_files()
    pcall(function()
        local files = CS.System.IO.Directory.GetFiles(OUT)
        for i = 0, files.Length - 1 do
            w("FILE " .. tostring(files[i]))
        end
    end)
end

local function quit_soon()
    CS.FairyGUI.GTween.DelayedCall(1.0):OnComplete(function()
        pcall(function()
            CS.UnityEngine.Application.Quit()
        end)
    end)
end

local function run_one(names, idx)
    local name = names[idx]
    if name == nil then
        w("=== all done ===")
        list_files()
        quit_soon()
        return
    end
    local pkg = find_pkg(name)
    if pkg == nil then
        w("MISS " .. name)
        return run_one(names, idx + 1)
    end
    local ok, handlerOrErr = pcall(function()
        return CS.FairyEditor.PublishHandler(pkg, App.project.activeBranch)
    end)
    if not ok then
        w("CTOR_FAIL " .. name .. " : " .. tostring(handlerOrErr))
        return run_one(names, idx + 1)
    end
    local h = handlerOrErr
    pcall(function()
        h.exportPath = OUT
        h.genCode = false
        h.publishDescOnly = false
    end)
    local done = false
    local function finish(tag)
        if done then return end
        done = true
        w(tag .. " " .. name .. " success=" .. tostring(h.isSuccess or "?"))
        run_one(names, idx + 1)
    end
    pcall(function()
        h:add_onComplete(function()
            finish("DONE")
        end)
    end)
    w("RUN " .. name .. " branch=" .. tostring(App.project.activeBranch))
    local okRun, err = pcall(function()
        h:Run()
    end)
    if not okRun then
        w("RUN_FAIL " .. name .. " : " .. tostring(err))
        finish("RUN_FAIL")
    else
        -- 兜底：10 秒没回调就继续/退出
        CS.FairyGUI.GTween.DelayedCall(10):OnComplete(function()
            if not done then
                w("TIMEOUT " .. name)
                finish("TIMEOUT")
            end
        end)
    end
end

ensure_dir(OUT)
local names = read_targets()
w("=== publish plugin loaded: " .. table.concat(names, ",") .. " ===")
CS.FairyGUI.GTween.DelayedCall(0.8):OnComplete(function()
    local ok, err = pcall(function()
        run_one(names, 1)
    end)
    if not ok then
        w("FATAL " .. tostring(err))
        quit_soon()
    end
end)