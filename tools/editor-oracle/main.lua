-- 官方 FairyGUI Editor 进程内 MaxRects oracle
-- 输入：C:/Temp/maxrects-oracle-input.txt，每行 "index width height"（width/height 为
--       **已含 padding 的内部尺寸**，例如 trimmed + 2）
-- 输出：C:/Temp/maxrects-oracle.log，PLACE/FREE 逐行
--
-- 用法：把本目录复制到目标工程 <project>/plugins/editor-oracle，打开工程；
--       插件在 0.8s 后运行，结束调用 Application.Quit()。
local OUT = "C:/Temp/maxrects-oracle.log"
local INPUT = "C:/Temp/maxrects-oracle-input.txt"

local function w(s)
    pcall(function() CS.System.IO.File.AppendAllText(OUT, tostring(s) .. "\n") end)
end

local function read_rows()
    local text = CS.System.IO.File.ReadAllText(INPUT)
    local rows = {}
    for line in tostring(text):gmatch("[^\r\n]+") do
        local a, b, c = line:match("^%s*(%d+)%s+(%d+)%s+(%d+)%s*$")
        if a then rows[#rows + 1] = { index = tonumber(a), w = tonumber(b), h = tonumber(c) } end
    end
    return rows
end

local function free_to_string(list)
    local parts = {}
    for i = 0, list.Count - 1 do
        local r = list[i]
        parts[#parts + 1] = string.format("%s,%s,%s,%s", r.x, r.y, r.width, r.height)
    end
    return table.concat(parts, ";")
end

local function run()
    w("=== oracle start ===")
    local ok, err = pcall(function()
        local rows = read_rows()
        w("rows=" .. #rows)
        local nt = CS.System.Type.GetType("FairyEditor.BinPack.NodeRect")
        local lt = CS.System.Type.GetType("System.Collections.Generic.List`1[FairyEditor.BinPack.NodeRect]")
        local list = CS.System.Activator.CreateInstance(lt)
        for _, row in ipairs(rows) do
            local r = CS.System.Activator.CreateInstance(nt)
            r.x = 0; r.y = 0; r.width = row.w; r.height = row.h; r.rotated = false
            r.index = row.index; r.subIndex = 0; r.score1 = 0; r.score2 = 0
            r.duplicatePadding = false; r.rotationForbiden = false
            list:Add(r)
        end
        local mt = CS.System.Type.GetType("FairyEditor.BinPack.MaxRects")
        local mr = CS.System.Activator.CreateInstance(mt)
        mr:Init(1024, 512, true) -- Basic 页 1024x512 的内部 bin
        local ff = mr:GetType():GetField("freeRectangles", 36) -- NonPublic | Instance
        for i = 0, list.Count - 1 do
            local r = list[i]
            local placed = mr:Insert(r, 2) -- method 2 = BestAreaFit
            if placed == nil then w("PLACE " .. i .. " NULL"); break end
            w(string.format("PLACE %d %d %d %d %d %s", i, placed.x, placed.y,
                placed.width, placed.height, tostring(placed.rotated)))
            local free = ff:GetValue(mr)
            w("FREE " .. i .. " " .. free_to_string(free))
        end
    end)
    if not ok then w("FAIL " .. tostring(err)) end
    w("=== oracle done ===")
    pcall(function() CS.UnityEngine.Application.Quit() end)
end

CS.FairyGUI.GTween.DelayedCall(0.8):OnComplete(run)
