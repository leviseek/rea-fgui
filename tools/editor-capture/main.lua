-- REA 官方渲染抓图（进程内 API，无 OS 输入合成）
-- 流程：插件加载 → 延迟一帧 → 逐个把组件挂到 GRoot（移出可视区）→ 等几帧 → CaptureCamera 截图 → 退出
local LOG = "C:/Temp/fgui-capture.log"
local OUT = "C:/Temp/fgui-official/"
local TARGETS = {
    { pkg = "Basic", comp = "Button" },
    { pkg = "Basic", comp = "Checkbox" },
    { pkg = "Basic", comp = "WindowFrame" },
    { pkg = "Basic", comp = "ProgressBar" },
    { pkg = "Basic", comp = "ComboBox" },
    { pkg = "Builder", comp = "MainView" },
}

local function w(s)
    pcall(function()
        CS.System.IO.File.AppendAllText(LOG, tostring(s) .. "\n")
    end)
end

local function ensure_dir()
    pcall(function()
        if not CS.System.IO.Directory.Exists(OUT) then
            CS.System.IO.Directory.CreateDirectory(OUT)
        end
    end)
end

local function shoot(item, obj)
    local width = math.max(1, math.floor(obj.width))
    local height = math.max(1, math.floor(obj.height))
    local tex = CS.FairyGUI.CaptureCamera.CreateRenderTexture(width, height, false)
    CS.FairyGUI.CaptureCamera.Capture(obj.displayObject, tex, height, CS.UnityEngine.Vector2(0, 0))

    local prev = CS.UnityEngine.RenderTexture.active
    CS.UnityEngine.RenderTexture.active = tex
    local t2d = CS.UnityEngine.Texture2D(width, height, CS.UnityEngine.TextureFormat.RGBA32, false)
    t2d:ReadPixels(CS.UnityEngine.Rect(0, 0, width, height), 0, 0)
    t2d:Apply()
    CS.UnityEngine.RenderTexture.active = prev

    local bytes = CS.UnityEngine.ImageConversion.EncodeToPNG(t2d)
    local path = OUT .. item.pkg .. "__" .. item.comp .. ".png"
    CS.System.IO.File.WriteAllBytes(path, bytes)

    local px = "-"
    pcall(function()
        local c = t2d:GetPixel(math.floor(width / 2), math.floor(height / 2))
        px = string.format("%.2f,%.2f,%.2f,%.2f", c.r, c.g, c.b, c.a)
    end)
    w(string.format("OK %s/%s %dx%d px=%s", item.pkg, item.comp, width, height, px))

    pcall(function()
        CS.UnityEngine.Object.Destroy(t2d)
        CS.UnityEngine.RenderTexture.ReleaseTemporary(tex)
    end)
end

local queue = TARGETS
local idx = 1

local function quit()
    w("=== done ===")
    pcall(function()
        CS.UnityEngine.Application.Quit()
    end)
end

local step

local function capture_current()
    local item = queue[idx]
    local obj = CS.FairyGUI.UIPackage.CreateObject(item.pkg, item.comp)
    if obj == nil then
        w("MISS " .. item.pkg .. "/" .. item.comp)
        idx = idx + 1
        return step()
    end
    local okAdd, err = pcall(function()
        CS.FairyGUI.CaptureCamera.CheckMain()
        App.groot:AddChild(obj)
        obj:SetXY(-10000, -10000)
    end)
    if not okAdd then
        w("ADD_FAIL " .. tostring(err))
    end
    -- 等几帧，让显示列表与纹理就绪
    CS.FairyGUI.GTween.DelayedCall(0.4):OnComplete(function()
        local ok, err = pcall(shoot, item, obj)
        if not ok then
            w("SHOOT_FAIL " .. item.pkg .. "/" .. item.comp .. " : " .. tostring(err))
        end
        pcall(function()
            App.groot:RemoveChild(obj)
            obj:Dispose()
        end)
        idx = idx + 1
        step()
    end)
end

step = function()
    if idx > #queue then
        return quit()
    end
    local ok, err = pcall(capture_current)
    if not ok then
        w("STEP_FAIL : " .. tostring(err))
        idx = idx + 1
        step()
    end
end

ensure_dir()
w("=== plugin loaded, start in 0.5s ===")
CS.FairyGUI.GTween.DelayedCall(0.5):OnComplete(function()
    w("=== capture start ===")
    step()
end)
