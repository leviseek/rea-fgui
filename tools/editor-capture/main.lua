-- REA 官方渲染抓图：打开文档 → 截 document content（含动态字体文字）→ 退出
-- 只用编辑器进程内 API（无 OS 输入合成）。
local LOG = "C:/Temp/fgui-capture.log"
local METRICS = "C:/Temp/fgui-text-metrics.log"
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

-- 官方文本框度量：textWidth/textHeight 以及（若暴露）逐行 LineInfo
local function m(s)
    pcall(function()
        CS.System.IO.File.AppendAllText(METRICS, tostring(s) .. "\n")
    end)
end

local function measure_text(item, child)
    if child == nil or child.objectType ~= "text" then return end
    local ok, err = pcall(function()
        local d = child.displayObject
        local obj = d and d.content
        m(string.format(
            "TEXT %s/%s name=%s xy=%.2f,%.2f size=%.2f,%.2f fontSize=%s align=%s vAlign=%s text=%s",
            item.pkg, item.comp, tostring(child.name), child.x, child.y, child.width, child.height,
            tostring(child.fontSize), tostring(child.align), tostring(child.verticalAlign),
            tostring(child.text)))
        if obj == nil then
            m("  content=nil")
            return
        end
        local cls = "?"
        pcall(function() cls = obj:GetType().FullName end)
        m(string.format("  content=%s textW=%s textH=%s vAlign=%s",
            tostring(cls), tostring(obj.textWidth), tostring(obj.textHeight),
            tostring(obj.verticalAlign)))
        -- 如果 content 直接是 FairyGUI.TextField，就有 lines；GTextField 没有
        pcall(function()
            local lines = obj.lines
            if lines == nil then return end
            m(string.format("  lines=%d", lines.Count))
            for i = 0, lines.Count - 1 do
                local ln = lines[i]
                m(string.format("    line[%d] y=%.3f h=%.3f baseline=%.3f w=%.3f chars=%s",
                    i, ln.y, ln.height, ln.baseline, ln.width, tostring(ln.charCount)))
            end
        end)
    end)
    if not ok then m("MEASURE_FAIL " .. item.pkg .. "/" .. item.comp .. " : " .. tostring(err)) end
end

local function measure(item, doc)
    local c = doc and doc.content
    if c == nil then return end
    local ok, err = pcall(function()
        m(string.format("DOC %s/%s children=%s", item.pkg, item.comp, tostring(c.numChildren)))
        for i = 0, c.numChildren - 1 do
            local child = c:GetChildAt(i)
            m(string.format("  child[%d] type=%s name=%s", i,
                tostring(child and child.objectType), tostring(child and child.name)))
            measure_text(item, child)
        end
    end)
    if not ok then m("MEASURE_DOC_FAIL " .. item.pkg .. "/" .. item.comp .. " : " .. tostring(err)) end
end

-- 可选：从 C:/Temp/rea-capture-targets.txt 读取 "包/组件" 列表
local function load_targets()
    local path = "C:/Temp/rea-capture-targets.txt"
    local ok, text = pcall(function()
        return CS.System.IO.File.ReadAllText(path)
    end)
    if not ok or text == nil then return TARGETS end
    local list = {}
    local EOL = string.char(13) .. string.char(10)
    for line in tostring(text):gmatch("[^" .. EOL .. "]+") do
        local pkg, comp = line:match("^%s*([^/]+)/(.+)$")
        if pkg and comp then
            table.insert(list, { pkg = pkg, comp = comp })
        end
    end
    if #list > 0 then
        w("targets file: " .. #list .. " 项")
        return list
    end
    return TARGETS
end

local function ensure_dir()
    pcall(function()
        if not CS.System.IO.Directory.Exists(OUT) then
            CS.System.IO.Directory.CreateDirectory(OUT)
        end
    end)
end

local function find_item(pkgName, compName)
    local pkgs = App.project.allPackages
    local pkg
    for i = 0, pkgs.Count - 1 do
        if pkgs[i].name == pkgName then pkg = pkgs[i] end
    end
    if not pkg then return nil end
    local want1, want2 = compName .. ".xml", compName
    for i = 0, pkg.items.Count - 1 do
        local it = pkg.items[i]
        if it.type == "component" and (it.name == want1 or it.name == want2) then
            w("  item " .. tostring(it.name) .. " id=" .. tostring(it.id) .. " type=" .. tostring(it.type))
            return it
        end
    end
    return nil
end

local function shoot(item, doc)
    local c = doc.content
    if c == nil then
        w("MISS content " .. item.pkg .. "/" .. item.comp)
        return
    end
    local width = math.max(1, math.floor(c.width))
    local height = math.max(1, math.floor(c.height))
    local tex = CS.FairyGUI.CaptureCamera.CreateRenderTexture(width, height, false)
    CS.FairyGUI.CaptureCamera.Capture(c.displayObject, tex, height, CS.UnityEngine.Vector2(0, 0))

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
        local col = t2d:GetPixel(math.floor(width / 2), math.floor(height / 2))
        px = string.format("%.2f,%.2f,%.2f,%.2f", col.r, col.g, col.b, col.a)
    end)
    w(string.format("OK %s/%s %dx%d px=%s", item.pkg, item.comp, width, height, px))

    pcall(function()
        CS.UnityEngine.Object.Destroy(t2d)
        CS.UnityEngine.RenderTexture.ReleaseTemporary(tex)
    end)
end

local queue = load_targets()
local idx = 1
local step

step = function()
    local item = queue[idx]
    if item == nil then
        w("=== done ===")
        pcall(function()
            CS.UnityEngine.Application.Quit()
        end)
        return
    end
    local pi = find_item(item.pkg, item.comp)
    if pi == nil then
        w("MISS item " .. item.pkg .. "/" .. item.comp)
        idx = idx + 1
        return step()
    end
    local url = "ui://" .. pi.owner.id .. pi.id
    local okOpen, openErr = pcall(function()
        App.docView:OpenDocument(url, true)
    end)
    if not okOpen then
        w("OPEN_THROW " .. item.pkg .. "/" .. item.comp .. " : " .. tostring(openErr))
    end
    -- 等文档内容完成构建（含动态字体）
    CS.FairyGUI.GTween.DelayedCall(0.5):OnComplete(function()
        local doc = App.docView:FindDocument(url)

        if doc == nil then
            w("OPEN_FAIL " .. item.pkg .. "/" .. item.comp .. " url=" .. tostring(url))
            idx = idx + 1
            return step()
        end
        measure(item, doc)
        local ok, err = pcall(shoot, item, doc)
        if not ok then
            w("SHOOT_FAIL " .. item.pkg .. "/" .. item.comp .. " : " .. tostring(err))
        end
        pcall(function()
            App.docView:CloseDocument(doc)
        end)
        idx = idx + 1
        step()
    end)
end

ensure_dir()
w("=== plugin loaded, start in 0.6s ===")
CS.FairyGUI.GTween.DelayedCall(0.6):OnComplete(function()
    w("=== capture start ===")
    step()
end)
