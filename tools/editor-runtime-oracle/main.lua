-- REA 干净 oracle：用官方编辑器 TestView（运行时对象 + Test Camera）抓一个组件。
--
-- 与 tools/editor-capture 的区别：
--   * 不打开文档的 doc.content（设计视图），不隐藏空 graph / 设计态描边 / loader 占位；
--   * 走 TestView 的运行时对象，组件被放在 Test Camera 的运行时舞台里（默认控制器页）；
--   * 只渲染 Test Camera（layer 9），编辑器工具栏/设备条不在画面里；
--   * 每个编辑器进程只测一个组件：实测 TestView 第二次 Start/Reload 会让编辑器退出。
--
-- 输入：C:/Temp/fgui-runtime-target.txt，单行 `Pkg/Comp.xml[@trans=<name>@t=<秒>]`
--   * 不加 @：默认控制器页抓图（runtime6 等）；
--   * 加 @trans：用 TestView:PlayTransition(name) 播过渡，把引擎时间放慢 20 倍，
--     在游戏时间 t 秒抓图（一帧抖动 16ms → 0.8ms，24fps 下 ≈0.02°，可与查看器
--     `?trans=<name>&at=<秒>` 逐像素对齐）；实测 elapsed 写进 meta 的 transitionElapsed。
-- 输出：C:/Temp/fgui-runtime/full-<Pkg>__<Comp>[_<trans>_t<ms>ms].png（Test Camera 全画面，带透明 alpha）
--       C:/Temp/fgui-runtime/<slug>.json（尺寸/内容中心/相机矩形/实测过渡时刻）
-- 裁剪/对齐/与查看器对照由 scripts/runtime_oracle.py 做（PIL/numpy）。
-- 日志：C:/Temp/fgui-runtime.log

local LOG = "C:/Temp/fgui-runtime.log"
local OUT = "C:/Temp/fgui-runtime/"
local TARGET = "C:/Temp/fgui-runtime-target.txt"

-- TestView 的内容中心相对 Test Camera 视口中心向左上偏 6.5px（2560x1369 实测，
-- Button 85x25 与 ComboBox 100x20 的 bbox 中心一致）。设备/窗口尺寸变化时按视口中心推导。
local CENTER_BIAS = 6.5
local OPEN_DELAY_MS = 1200
local ACTIVATE_DELAY_MS = 800
local START_DELAY_MS = 1800

local function w(s)
    pcall(function() CS.System.IO.File.AppendAllText(LOG, tostring(s) .. "\n") end)
end

local function cnt(o)
    local ok, n = pcall(function() return o.numChildren end)
    if ok and type(n) == "number" then return math.floor(n) end
    return 0
end

local function ensure_dir()
    pcall(function()
        if not CS.System.IO.Directory.Exists(OUT) then
            CS.System.IO.Directory.CreateDirectory(OUT)
        end
    end)
end

local function low(s)
    return tostring(s or ""):gsub("%.xml$", ""):lower()
end

-- TestView 不在 App.docView 的文档树里；运行时对象在 tv -> content -> docContainer 下。
local function find_named(root, name, depth)
    if root == nil or depth > 8 then return nil end
    local n = ""
    pcall(function() n = tostring(root.name or "") end)
    if n == name then return root end
    for i = 0, cnt(root) - 1 do
        local ch = nil
        pcall(function() ch = root:GetChildAt(i) end)
        local hit = find_named(ch, name, depth + 1)
        if hit ~= nil then return hit end
    end
    return nil
end

-- FObject 树（编辑器设计对象）用 children 列表，不是 GObject 的 GetChildAt。
local function find_fobj(root, name, depth)
    if root == nil or depth > 8 then return nil end
    local n = ""
    pcall(function() n = tostring(root.name) end)
    if n == name then return root end
    local list = nil
    pcall(function() list = root.children end)
    if list ~= nil then
        local count = 0
        pcall(function() count = list.Count end)
        for i = 0, count - 1 do
            local ch = nil
            pcall(function() ch = list[i] end)
            local hit = find_fobj(ch, name, depth + 1)
            if hit ~= nil then return hit end
        end
    end
    return nil
end

local function find_item_ci(root, want, out)
    if root == nil or out[1] ~= nil then return end
    local t = ""
    pcall(function() t = tostring(root.type or "") end)
    if t == "component" then
        local n, f = "", ""
        pcall(function() n = tostring(root.name or "") end)
        pcall(function() f = tostring(root.fileName or "") end)
        if low(n) == low(want) or low(f) == low(want) then
            out[1] = root
            return
        end
    end
    local count = 0
    pcall(function() count = root.children.Count end)
    if type(count) ~= "number" then count = 0 end
    for i = 0, count - 1 do
        local ch = nil
        pcall(function() ch = root.children[i] end)
        find_item_ci(ch, want, out)
    end
end

local function find_item(pkgName, compName)
    local pkgs = App.project.allPackages
    local pkg
    for i = 0, pkgs.Count - 1 do
        if pkgs[i].name == pkgName then pkg = pkgs[i] end
    end
    if not pkg then w("MISS package " .. tostring(pkgName)); return nil end
    pcall(function() pkg:EnsureOpen() end)
    local candidates = { compName, compName:gsub("%.xml$", "") }
    for _, name in ipairs(candidates) do
        local ok, it = pcall(function() return pkg:FindItemByName(name) end)
        if ok and it ~= nil and it.type == "component" then return it end
    end
    local out = {}
    pcall(function() find_item_ci(pkg.rootItem, compName, out) end)
    if out[1] ~= nil then return out[1] end
    w("MISS component " .. tostring(compName) .. " in " .. tostring(pkgName))
    return nil
end

local function test_camera()
    local cams = CS.UnityEngine.Camera.allCameras
    for i = 0, cams.Length - 1 do
        if tostring(cams[i].name) == "Test Camera" then return cams[i] end
    end
    return nil
end

local function read_target()
    local ok, text = pcall(function() return CS.System.IO.File.ReadAllText(TARGET) end)
    if not ok or text == nil then w("MISS target file " .. TARGET); return nil end
    -- 支持 `Pkg/Comp.xml@trans=<name>@t=<秒>[@pre=<name>@preT=<秒>]`：
    -- 定格到官方过渡的某一时刻再抓图；@pre 先播另一条过渡（如 hide 前先 show），
    -- 否则 hide 的目标一开始就 visible=false，播了也看不见。不加 @ 就是默认页抓图。
    local line = tostring(text):match("^%s*([^%s]+)") or ""
    local base, spec = line:match("^([^@]+)@?(.*)$")
    local pkg, comp = base:match("^([^/]+)/(.+)$")
    if not pkg or not comp then w("BAD target: " .. tostring(text)); return nil end
    local trans, at, pre, pre_t = nil, nil, nil, nil
    local mc, frame = nil, nil
    if spec ~= nil and spec ~= "" then
        for part in spec:gmatch("[^@]+") do
            local k, v = part:match("^%s*([^=]+)=(.+)$")
            if k == "trans" then
                trans = v:match("^%s*(.-)%s*$")
            elseif k == "t" then
                at = tonumber(v)
            elseif k == "pre" then
                pre = v:match("^%s*(.-)%s*$")
            elseif k == "preT" then
                pre_t = tonumber(v)
            elseif k == "mc" then
                mc = v:match("^%s*(.-)%s*$")
            elseif k == "frame" then
                frame = tonumber(v)
            end
        end
    end
    return { pkg = pkg, comp = comp, trans = trans, t = at, pre = pre, preT = pre_t, mc = mc, frame = frame }
end

local function save_png(tex, path)
    local bytes = CS.UnityEngine.ImageConversion.EncodeToPNG(tex)
    CS.System.IO.File.WriteAllBytes(path, bytes)
end

local function round(x)
    return math.floor(x + 0.5)
end

-- TestView 给运行时对象套的 wrapper 里有一张**恰好等于内容尺寸**的不透明底色 GGraph：
-- 组件有 root bgColor 时用它，没有时用编辑器默认的 0.6 灰（#999999）。
-- 进程内取证（tools/editor-runtime-probe，2026-10-30）：
--   WindowFrame 353x142 / ProgressBar 145x14 → rgba(0.600,0.600,0.600,1) = #999999
--   StartScene 1200x800（bgColorEnabled bgColor=#383838）→ rgba(0.220,0.220,0.220,1) = #383838
-- 采集器必须用这块底色当对照背景：官方画面里组件边缘的半透明像素（WindowFrame 外框软阴影）
-- 是合成到它上面的，按 #202020 算会凭空多出 1.265% 差异。
local function backdrop_of(obj)
    if obj == nil then return nil end
    local n = 0
    pcall(function() n = obj.numChildren end)
    if type(n) ~= "number" then return nil end
    for i = 0, n - 1 do
        local ch = nil
        pcall(function() ch = obj:GetChildAt(i) end)
        if ch ~= nil then
            local tn = ""
            pcall(function() tn = ch:GetType().Name end)
            local c = nil
            if tn == "GGraph" then pcall(function() c = ch.color end) end
            if c ~= nil then
                local a = 0
                pcall(function() a = c.a end)
                if type(a) == "number" and a > 0.5 then
                    local r, g, b = 0, 0, 0
                    pcall(function() r = c.r end)
                    pcall(function() g = c.g end)
                    pcall(function() b = c.b end)
                    return string.format("#%02x%02x%02x",
                        round(r * 255), round(g * 255), round(b * 255))
                end
            end
        end
    end
    return nil
end

local function run()
    ensure_dir()
    local item = read_target()
    if item == nil then
        pcall(function() CS.UnityEngine.Application.Quit() end)
        return
    end
    w("=== target " .. item.pkg .. "/" .. item.comp)
    local pi = find_item(item.pkg, item.comp)
    if pi == nil then
        pcall(function() CS.UnityEngine.Application.Quit() end)
        return
    end
    local url = "ui://" .. pi.owner.id .. pi.id
    w("item=" .. tostring(pi.name) .. " url=" .. url)
    local doc = nil
    pcall(function() doc = App.docView:OpenDocument(url, true) end)
    CS.FairyGUI.GTween.DelayedCall(OPEN_DELAY_MS / 1000):OnComplete(function()
        if doc == nil then
            w("OPEN_FAIL")
            pcall(function() CS.UnityEngine.Application.Quit() end)
            return
        end
        pcall(function() App.docView.activeDoc = doc end)
        pcall(function() App.activeDoc = doc end)
        CS.FairyGUI.GTween.DelayedCall(ACTIVATE_DELAY_MS / 1000):OnComplete(function()
            local okStart, err = pcall(function() App.testView:Start() end)
            w("Start ok=" .. tostring(okStart) .. " err=" .. tostring(err))
            CS.FairyGUI.GTween.DelayedCall(START_DELAY_MS / 1000):OnComplete(function()
                local tv = App.testView
                local dc = find_named(tv, "docContainer", 0)
                local content = nil
                pcall(function() content = doc.content end)
                local cw = content and content.width or 0
                local ch = content and content.height or 0
                -- docContainer 里除了运行时对象，还可能有编辑器的 inspector 弹窗（270x255 等）。
                -- 按组件设计尺寸选，别拿 GetChildAt(0)（Button 85x25 时弹窗反而更大）。
                local obj = nil
                if dc ~= nil then
                    local n = cnt(dc)
                    for i = 0, n - 1 do
                        local child = dc:GetChildAt(i)
                        if child ~= nil then
                            local cwid = tonumber(child.width) or 0
                            local chei = tonumber(child.height) or 0
                            w(string.format("  dc child[%d] %s size=%.1fx%.1f", i, tostring(child), cwid, chei))
                            if obj == nil and cw > 0 and ch > 0
                                and math.abs(cwid - cw) <= 1 and math.abs(chei - ch) <= 1 then
                                obj = child
                            end
                        end
                    end
                    if obj == nil and n > 0 then obj = dc:GetChildAt(0) end
                end
                local w0 = obj and obj.width or cw
                local h0 = obj and obj.height or ch
                w(string.format("obj=%s size=%.1fx%.1f content=%.1fx%.1f",
                    tostring(obj), tonumber(w0) or -1, tonumber(h0) or -1,
                    tonumber(content and content.width) or -1, tonumber(content and content.height) or -1))
                local backdrop = backdrop_of(obj)
                w("backdrop=" .. tostring(backdrop))
                local transStart = nil
                -- 官方 TestView 只能 PlayTransition(name)、不能 seek；把引擎时间放慢 20 倍，
                -- 一帧的抖动就从 16ms 变成 0.8ms（24fps 下 ≈0.02°），再按游戏时间定格。
                local transScale = 1
                local function shoot()
                    local transElapsed = nil
                    if transStart ~= nil then
                        transElapsed = (CS.UnityEngine.Time.realtimeSinceStartup - transStart) * transScale
                    end
                    local cam = test_camera()
                    if cam == nil then
                        w("MISS Test Camera")
                        pcall(function() CS.UnityEngine.Application.Quit() end)
                        return
                    end
                    local sw, sh = CS.UnityEngine.Screen.width, CS.UnityEngine.Screen.height
                    local rt = CS.UnityEngine.RenderTexture(sw, sh, 24)
                    local old = cam.targetTexture
                    local ok, err = pcall(function()
                        -- Test Camera 的灰底是相机的 clear color（实测 SolidColor #666）；
                        -- 改成透明 clear，得到带 alpha 的运行时渲染，便于与查看器按 alpha 模型对比。
                        pcall(function() cam.clearFlags = CS.UnityEngine.CameraClearFlags.SolidColor end)
                        pcall(function() cam.backgroundColor = CS.UnityEngine.Color(0, 0, 0, 0) end)
                        cam.targetTexture = rt
                        cam:Render()
                        CS.UnityEngine.RenderTexture.active = rt

                        local full = CS.UnityEngine.Texture2D(sw, sh, CS.UnityEngine.TextureFormat.RGBA32, false)
                        full:ReadPixels(CS.UnityEngine.Rect(0, 0, sw, sh), 0, 0)
                        full:Apply()
                        local slug = item.pkg .. "__" .. item.comp:gsub("%.xml$", "")
                        -- 与 runtime_oracle.py 的 slug_of 同口径：过渡定格加 __<trans>_t<ms>ms，
                        -- 否则同一组件的不同定格会互相覆盖。
                        if item.trans ~= nil then
                            slug = slug .. "__" .. tostring(item.trans):gsub("[^%w_.-]", "_")
                            if item.t ~= nil then
                                slug = slug .. string.format("_t%04dms", math.floor(item.t * 1000 + 0.5))
                            end
                            if item.pre ~= nil then
                                slug = slug .. "__pre_" .. tostring(item.pre):gsub("[^%w_.-]", "_")
                                if item.preT ~= nil then
                                    slug = slug .. string.format("_p%04dms", math.floor(item.preT * 1000 + 0.5))
                                end
                            end
                        end
                        if item.mc ~= nil then
                            slug = slug .. "__mc_" .. tostring(item.mc):gsub("[^%w_.-]", "_")
                            if item.frame ~= nil then
                                slug = slug .. string.format("_f%d", math.floor(item.frame))
                            end
                        end
                        save_png(full, OUT .. "full-" .. slug .. ".png")

                        -- 相机视口（Unity 左下有原点）→ 画面左上为原点
                        local vp = cam.pixelRect
                        local top = sh - (vp.y + vp.height)
                        local cx = vp.x + vp.width / 2 - CENTER_BIAS
                        local cy = top + vp.height / 2 - CENTER_BIAS
                        local ww = math.max(1, round(tonumber(w0) or 0))
                        local hh = math.max(1, round(tonumber(h0) or 0))
                        local cropX = round(cx - ww / 2)
                        local cropY = round(cy - hh / 2)
                        local meta = string.format(
                            '{"package":"%s","component":"%s","width":%d,"height":%d,"center":[%.2f,%.2f],"expectedTopLeft":[%d,%d],"camRect":[%.2f,%.2f,%.2f,%.2f],"screen":[%d,%d],"bias":%.2f,"backdrop":%s,"transitionElapsed":%s}\n',
                            item.pkg, item.comp, ww, hh, cx, cy, cropX, cropY,
                            vp.x, vp.y, vp.width, vp.height, sw, sh, CENTER_BIAS,
                            backdrop and ('"' .. backdrop .. '"') or 'null',
                            transElapsed and string.format("%.4f", transElapsed) or 'null')
                        CS.System.IO.File.WriteAllText(OUT .. slug .. ".json", meta)
                        w(string.format("SNAP %s %dx%d expected=%d,%d center=%.2f,%.2f camRect=%.1f,%.1f,%.1f,%.1f",
                            slug, ww, hh, cropX, cropY, cx, cy, vp.x, vp.y, vp.width, vp.height))
                        pcall(function() CS.UnityEngine.Object.Destroy(full) end)
                    end)
                    if not ok then w("SNAP_FAIL " .. tostring(err)) end
                    pcall(function() cam.targetTexture = old end)
                    pcall(function() CS.UnityEngine.RenderTexture.active = nil end)
                    pcall(function() rt:Release(); CS.UnityEngine.Object.Destroy(rt) end)
                    w("=== done")
                    pcall(function() CS.UnityEngine.Application.Quit() end)
                end

                if item.mc ~= nil then
                    -- 真正渲染 movieclip 的是 display tree 里的 FairyEditor.AniSprite；
                    -- 设计对象 FMovieClip 的 frame 改了不会同步到它（实测 0.2s 后总是末帧）。
                    local function find_ani(o, depth)
                        if o == nil or depth > 8 then return nil end
                        local t = ""
                        pcall(function() t = tostring(o:GetType().FullName) end)
                        if t:find("AniSprite") then return o end
                        local n2 = 0
                        pcall(function() n2 = o.numChildren end)
                        for i = 0, n2 - 1 do
                            local hit = nil
                            pcall(function() hit = find_ani(o:GetChildAt(i), depth + 1) end)
                            if hit ~= nil then return hit end
                        end
                        return nil
                    end
                    local target = find_ani(obj and obj.displayObject, 0)
                    if target == nil then target = find_ani(content and content.displayObject, 0) end
                    w("MC " .. tostring(item.mc) .. " ani=" .. tostring(target))
                    if target ~= nil then
                        local okmc, errmc = pcall(function()
                            target.playing = false
                            target.frame = item.frame or 0
                        end)
                        local f = nil
                        pcall(function() f = target.frame end)
                        w(string.format("MC %s frame=%s actual=%s ok=%s %s",
                            tostring(item.mc), tostring(item.frame), tostring(f),
                            tostring(okmc), tostring(errmc)))
                        CS.FairyGUI.GTween.DelayedCall(0.2):OnComplete(shoot)
                        return
                    end
                end

                if item.trans ~= nil and obj ~= nil then
                    -- TestView 的正式入口：PlayTransition(name)。它播的是编辑器预览树
                    -- （FairyEditor.FDisplayObject），没有 GTransition.time 可直接 seek，
                    -- 只能从播放起点等 t 秒再抓。
                    transScale = 0.05
                    pcall(function() CS.UnityEngine.Time.timeScale = transScale end)
                    local function play_main()
                        local okp, errp = pcall(function() App.testView:PlayTransition(item.trans) end)
                        -- 记下起点；回调里按游戏时间（real × transScale）记录实际 elapsed，
                        -- 采集器用它定格，才能和查看器同一时刻对齐。
                        transStart = CS.UnityEngine.Time.realtimeSinceStartup
                        w(string.format("PlayTransition %s ok=%s %s scale=%.2f", tostring(item.trans), tostring(okp), tostring(errp), transScale))
                        CS.FairyGUI.GTween.DelayedCall(item.t or 0):OnComplete(function()
                            pcall(function() CS.UnityEngine.Time.timeScale = 1 end)
                            shoot()
                        end)
                    end
                    if item.pre ~= nil then
                        -- 先播前置过渡并在 preT（默认 0.7s，show 的 12 帧=0.5s 已走完）后接主过渡。
                        local okpre, errpre = pcall(function() App.testView:PlayTransition(item.pre) end)
                        w(string.format("PlayPre %s ok=%s %s preT=%.3f", tostring(item.pre), tostring(okpre), tostring(errpre), item.preT or 0.7))
                        CS.FairyGUI.GTween.DelayedCall(item.preT or 0.7):OnComplete(play_main)
                    else
                        play_main()
                    end
                    return
                end
                shoot()
            end)
        end)
    end)
end

pcall(function() CS.System.IO.File.Delete(LOG) end)
w("=== runtime oracle loaded ===")
CS.FairyGUI.GTween.DelayedCall(1.0):OnComplete(function()
    local ok, err = pcall(run)
    if not ok then
        w("RUN_FAIL " .. tostring(err))
        pcall(function() CS.UnityEngine.Application.Quit() end)
    end
end)