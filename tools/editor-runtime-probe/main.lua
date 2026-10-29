-- REA 运行时 TestView 探针：定位「设计视图软件 9grid ↔ 运行时硬件 9grid」差异的物理来源。
--
-- 背景（2026-10-29）：干净 oracle 只剩 Basic/WindowFrame 1.265%。逐像素取证发现运行时
-- 9grid 的**几何与采样和设计视图完全一致**（源图坐标 = 目标坐标 + (27,108)，右/下外圈
-- alpha 66/40 逐字节对上），差异只在组件设计矩形**内**的最后 2px：那里的半透明软阴影
-- （黑，alpha 139/100）被合成到一块 **不透明 153(0x99) 灰**上（RT = 153×(1−a)，alpha=255），
-- 而矩形外同样那些像素保持半透明。也就是说画面里存在一块**恰好等于组件设计尺寸**的灰底，
-- 且它不是所有组件都有（Button 设计矩形内有 85 个透明像素，没被灰底填掉）。
-- 前一轮只探针过**设计态**对象（FairyEditor.FComponent），没探针过运行时树，所以没找到它。
--
-- 本插件做三件事（一次编辑器进程，一个组件）：
--   1. dump 所有相机（clearFlags / backgroundColor / cullingMask / pixelRect）；
--   2. dump 运行时显示树：GObject 树 + DisplayObject 树（含 graphics.color / texture /
--      meshFactory 类型 / shader / blendMode / clipRect / opaque / mask）+ 祖先链；
--      再兜一层 Unity Renderer（非 FairyGUI 的 quad 也能抓到）；
--   3. 渲染一次并**在进程内采样**右/下边缘像素（GetPixel），把读数和树一起落日志。
--
-- 输入：C:/Temp/fgui-runtime-target.txt（单行 `Pkg/Comp.xml`，与 runtime-oracle 同一份）
-- 输出：C:/Temp/fgui-runtime-probe.log
-- 只用编辑器进程内 API，无 OS 级输入合成。

local LOG = "C:/Temp/fgui-runtime-probe.log"
local TARGET = "C:/Temp/fgui-runtime-target.txt"

local CENTER_BIAS = 6.5
local OPEN_DELAY_MS = 1200
local ACTIVATE_DELAY_MS = 800
local START_DELAY_MS = 1800

local function w(s)
    pcall(function() CS.System.IO.File.AppendAllText(LOG, tostring(s) .. "\n") end)
end

local function try(f)
    local ok, v = pcall(f)
    if ok then return v end
    return nil
end

local function s_try(f, dflt)
    local v = try(f)
    if v == nil then return dflt or "?" end
    return tostring(v)
end

local function num(v)
    local n = tonumber(v)
    if n == nil then return 0 end
    return n
end

local function type_name(o)
    return s_try(function() return o:GetType().FullName end, "?")
end

local function cnt(o)
    local n = try(function() return o.numChildren end)
    if type(n) == "number" then return math.floor(n) end
    return 0
end

local function color_str(c)
    if c == nil then return "nil" end
    local r = num(try(function() return c.r end))
    local g = num(try(function() return c.g end))
    local b = num(try(function() return c.b end))
    local a = num(try(function() return c.a end))
    return string.format("rgba(%.3f,%.3f,%.3f,%.3f)=%d,%d,%d,a%d",
        r, g, b, a,
        math.floor(r * 255 + 0.5), math.floor(g * 255 + 0.5), math.floor(b * 255 + 0.5),
        math.floor(a * 255 + 0.5))
end

local function rect_str(r)
    if r == nil then return "nil" end
    return string.format("(%.1f,%.1f,%.1f,%.1f)",
        num(try(function() return r.x end)), num(try(function() return r.y end)),
        num(try(function() return r.width end)), num(try(function() return r.height end)))
end

-- ---------------------------------------------------------------- 相机
local function dump_cameras()
    w("-- cameras --")
    local cams = CS.UnityEngine.Camera.allCameras
    for i = 0, cams.Length - 1 do
        local c = cams[i]
        local bg = try(function() return c.backgroundColor end)
        w(string.format("cam[%d] name=%s enabled=%s clearFlags=%s bg=%s cullingMask=0x%x depth=%s pixelRect=%s targetTexture=%s",
            i, s_try(function() return c.name end), s_try(function() return c.enabled end),
            s_try(function() return c.clearFlags end), color_str(bg),
            num(try(function() return c.cullingMask end)),
            s_try(function() return c.depth end),
            rect_str(try(function() return c.pixelRect end)),
            s_try(function() return c.targetTexture end, "nil")))
    end
end

local function test_camera()
    local cams = CS.UnityEngine.Camera.allCameras
    for i = 0, cams.Length - 1 do
        if tostring(cams[i].name) == "Test Camera" then return cams[i] end
    end
    return nil
end

-- ---------------------------------------------------------------- GObject 树
local function dump_gobject(o, depth, maxDepth)
    if o == nil or depth > maxDepth then return end
    local extra = {}
    extra[#extra + 1] = "vis=" .. s_try(function() return o.visible end)
    extra[#extra + 1] = "alpha=" .. s_try(function() return o.alpha end)
    extra[#extra + 1] = "grayed=" .. s_try(function() return o.grayed end)
    local op = try(function() return o.opaque end)
    if op ~= nil then extra[#extra + 1] = "opaque=" .. tostring(op) end
    local fill = try(function() return o.fillColor end)
    if fill ~= nil then extra[#extra + 1] = "fill=" .. color_str(fill) end
    local line = try(function() return o.lineColor end)
    if line ~= nil then
        extra[#extra + 1] = "line=" .. color_str(line) .. "/" .. s_try(function() return o.lineSize end)
    end
    local gtype = try(function() return o.type end)
    if gtype ~= nil then extra[#extra + 1] = "gtype=" .. tostring(gtype) end
    local col = try(function() return o.color end)
    if col ~= nil then extra[#extra + 1] = "color=" .. color_str(col) end
    w(string.format("%sG%d %s name=%s xy=%.1f,%.1f size=%.1fx%.1f %s",
        string.rep("  ", depth), depth, type_name(o), s_try(function() return o.name end),
        num(try(function() return o.x end)), num(try(function() return o.y end)),
        num(try(function() return o.width end)), num(try(function() return o.height end)),
        table.concat(extra, " ")))
    local n = cnt(o)
    for i = 0, n - 1 do
        dump_gobject(try(function() return o:GetChildAt(i) end), depth + 1, maxDepth)
    end
end

-- ---------------------------------------------------------------- DisplayObject 树
local function dump_display(o, depth, maxDepth)
    if o == nil or depth > maxDepth then return end
    local extra = {}
    extra[#extra + 1] = "vis=" .. s_try(function() return o.visible end)
    extra[#extra + 1] = "alpha=" .. s_try(function() return o.alpha end)
    extra[#extra + 1] = "grayed=" .. s_try(function() return o.grayed end)
    extra[#extra + 1] = "layer=" .. s_try(function() return o.layer end)
    local gowner = try(function() return o.gOwner end)
    if gowner ~= nil then extra[#extra + 1] = "gOwner=" .. s_try(function() return gowner.name end) end

    local g = try(function() return o.graphics end)
    if g ~= nil then
        extra[#extra + 1] = "gColor=" .. color_str(try(function() return g.color end))
        extra[#extra + 1] = "shader=" .. s_try(function() return g.shader end, "nil")
        extra[#extra + 1] = "blend=" .. s_try(function() return g.blendMode end, "nil")
        extra[#extra + 1] = "gEnabled=" .. s_try(function() return g.enabled end)
        extra[#extra + 1] = "contentRect=" .. rect_str(try(function() return g.contentRect end))
        local mf = try(function() return g.meshFactory end)
        extra[#extra + 1] = "mesh=" .. (mf == nil and "nil" or type_name(mf))
        local tex = try(function() return g.texture end)
        if tex ~= nil then
            local nt = try(function() return tex.nativeTexture end)
            extra[#extra + 1] = string.format("tex=%s(%sx%s)",
                s_try(function() return tex.name end, s_try(function() return nt and nt.name end, "?")),
                s_try(function() return tex.width end), s_try(function() return tex.height end))
            local uv = try(function() return tex.uvRect end)
            if uv ~= nil then extra[#extra + 1] = "uv=" .. rect_str(uv) end
        else
            extra[#extra + 1] = "tex=nil"
        end
        local mat = try(function() return g.material end)
        if mat ~= nil then
            extra[#extra + 1] = "mat=" .. s_try(function() return mat.name end)
            extra[#extra + 1] = "matColor=" .. color_str(try(function() return mat.color end))
        end
    end

    -- Container 专有
    local op = try(function() return o.opaque end)
    if op ~= nil then extra[#extra + 1] = "opaque=" .. tostring(op) end
    local cr = try(function() return o.clipRect end)
    if cr ~= nil then extra[#extra + 1] = "clipRect=" .. rect_str(cr) end
    local cs = try(function() return o.clipSoftness end)
    if cs ~= nil then
        extra[#extra + 1] = string.format("clipSoft=%s,%s",
            s_try(function() return cs.x end, "0"), s_try(function() return cs.y end, "0"))
    end
    local mask = try(function() return o.mask end)
    if mask ~= nil then extra[#extra + 1] = "mask=" .. s_try(function() return mask.name end) end
    local rm = try(function() return o.renderMode end)
    if rm ~= nil then extra[#extra + 1] = "renderMode=" .. tostring(rm) end
    local pm = try(function() return o.paintingMode end)
    if pm ~= nil then extra[#extra + 1] = "painting=" .. tostring(pm) end

    w(string.format("%sD%d %s name=%s xy=%.1f,%.1f size=%.1fx%.1f %s",
        string.rep("  ", depth), depth, type_name(o), s_try(function() return o.name end),
        num(try(function() return o.x end)), num(try(function() return o.y end)),
        num(try(function() return o.width end)), num(try(function() return o.height end)),
        table.concat(extra, " ")))

    local n = cnt(o)
    for i = 0, n - 1 do
        dump_display(try(function() return o:GetChildAt(i) end), depth + 1, maxDepth)
    end
end

local function dump_ancestors(d)
    w("-- display ancestors (self → stage) --")
    local cur = d
    local guard = 0
    while cur ~= nil and guard < 30 do
        guard = guard + 1
        local extra = {}
        extra[#extra + 1] = "vis=" .. s_try(function() return cur.visible end)
        extra[#extra + 1] = "alpha=" .. s_try(function() return cur.alpha end)
        local op = try(function() return cur.opaque end)
        if op ~= nil then extra[#extra + 1] = "opaque=" .. tostring(op) end
        local cr = try(function() return cur.clipRect end)
        if cr ~= nil then extra[#extra + 1] = "clipRect=" .. rect_str(cr) end
        local mask = try(function() return cur.mask end)
        if mask ~= nil then extra[#extra + 1] = "mask=" .. s_try(function() return mask.name end) end
        local g = try(function() return cur.graphics end)
        if g ~= nil then
            extra[#extra + 1] = "gColor=" .. color_str(try(function() return g.color end))
            extra[#extra + 1] = "tex=" .. s_try(function() return g.texture ~= nil end, "nil")
        end
        w(string.format("  up%d %s name=%s xy=%.1f,%.1f size=%.1fx%.1f %s",
            guard, type_name(cur), s_try(function() return cur.name end),
            num(try(function() return cur.x end)), num(try(function() return cur.y end)),
            num(try(function() return cur.width end)), num(try(function() return cur.height end)),
            table.concat(extra, " ")))
        cur = try(function() return cur.parent end)
    end
end

-- ---------------------------------------------------------------- Unity Renderer 兜底
local function dump_renderers_near(cx, cy, hw, hh)
    w("-- unity renderers near content --")
    local ok, arr = pcall(function()
        return CS.UnityEngine.Object.FindObjectsOfType(typeof(CS.UnityEngine.Renderer))
    end)
    if not ok or arr == nil then w("  FindObjectsOfType fail: " .. tostring(arr)); return end
    w(string.format("  total renderers=%d", arr.Length))
    for i = 0, arr.Length - 1 do
        local r = arr[i]
        local b = try(function() return r.bounds end)
        local minx = num(try(function() return b.min.x end))
        local miny = num(try(function() return b.min.y end))
        local maxx = num(try(function() return b.max.x end))
        local maxy = num(try(function() return b.max.y end))
        local mat = try(function() return r.sharedMaterial end)
        local mc = try(function() return mat and mat.color end)
        w(string.format("  r[%d] %s go=%s layer=%s enabled=%s bounds=(%.1f,%.1f)-(%.1f,%.1f) mat=%s color=%s",
            i, type_name(r),
            s_try(function() return r.gameObject.name end),
            s_try(function() return r.gameObject.layer end),
            s_try(function() return r.enabled end),
            minx, miny, maxx, maxy,
            s_try(function() return mat and mat.name end, "nil"), color_str(mc)))
    end
end

-- ---------------------------------------------------------------- 找 item / doc
local function low(s) return tostring(s or ""):gsub("%.xml$", ""):lower() end

local function find_item_ci(root, want, out)
    if root == nil or out[1] ~= nil then return end
    if try(function() return root.type end) == "component" then
        if low(try(function() return root.name end)) == low(want)
            or low(try(function() return root.fileName end)) == low(want) then
            out[1] = root
            return
        end
    end
    local count = num(try(function() return root.children.Count end))
    for i = 0, count - 1 do
        find_item_ci(try(function() return root.children[i] end), want, out)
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
    for _, name in ipairs({ compName, compName:gsub("%.xml$", "") }) do
        local it = try(function() return pkg:FindItemByName(name) end)
        if it ~= nil and try(function() return it.type end) == "component" then return it end
    end
    local out = {}
    pcall(function() find_item_ci(pkg.rootItem, compName, out) end)
    if out[1] ~= nil then return out[1] end
    w("MISS component " .. tostring(compName))
    return nil
end

local function find_named(root, name, depth)
    if root == nil or depth > 8 then return nil end
    if s_try(function() return root.name end) == name then return root end
    for i = 0, cnt(root) - 1 do
        local hit = find_named(try(function() return root:GetChildAt(i) end), name, depth + 1)
        if hit ~= nil then return hit end
    end
    return nil
end

local function read_target()
    local text = try(function() return CS.System.IO.File.ReadAllText(TARGET) end)
    if text == nil then w("MISS target file"); return nil end
    local pkg, comp = tostring(text):match("^%s*([^/]+)/([^%s]+)")
    if not pkg then w("BAD target: " .. tostring(text)); return nil end
    return { pkg = pkg, comp = comp }
end

-- ---------------------------------------------------------------- 渲染 + 采样
local function round(x) return math.floor(x + 0.5) end

local function capture_and_sample(cam, tag, cropX, cropY, ww, hh)
    local sw, sh = CS.UnityEngine.Screen.width, CS.UnityEngine.Screen.height
    local rt = CS.UnityEngine.RenderTexture(sw, sh, 24)
    local old = cam.targetTexture
    local ok, err = pcall(function()
        pcall(function() cam.clearFlags = CS.UnityEngine.CameraClearFlags.SolidColor end)
        pcall(function() cam.backgroundColor = CS.UnityEngine.Color(0, 0, 0, 0) end)
        cam.targetTexture = rt
        cam:Render()
        CS.UnityEngine.RenderTexture.active = rt
        local tex = CS.UnityEngine.Texture2D(sw, sh, CS.UnityEngine.TextureFormat.RGBA32, false)
        tex:ReadPixels(CS.UnityEngine.Rect(0, 0, sw, sh), 0, 0)
        tex:Apply()
        -- 采样点：右边缘内 2px / 外 2px，下边缘内 2px / 外 2px，中心，左上外
        local pts = {
            { "right-2", cropX + ww - 2, cropY + round(hh / 2) },
            { "right-1", cropX + ww - 1, cropY + round(hh / 2) },
            { "right+1", cropX + ww, cropY + round(hh / 2) },
            { "right+2", cropX + ww + 1, cropY + round(hh / 2) },
            { "bottom-2", cropX + round(ww / 2), cropY + hh - 2 },
            { "bottom-1", cropX + round(ww / 2), cropY + hh - 1 },
            { "bottom+1", cropX + round(ww / 2), cropY + hh },
            { "bottom+2", cropX + round(ww / 2), cropY + hh + 1 },
            { "center", cropX + round(ww / 2), cropY + round(hh / 2) },
            { "outside-tl", cropX - 2, cropY - 2 },
        }
        -- GetPixel 的 y 是纹理坐标（左下原点）；采样点按画面左上原点算，这里翻一次。
        -- 2026-10-30 实测：不翻时 right-2 读到 (0,0,0,0)、outside-tl 反而读到 alpha=100，翻后两处都对上。
        for _, p in ipairs(pts) do
            local ty = sh - 1 - p[3]
            local c = try(function() return tex:GetPixel(p[2], ty) end)
            w(string.format("SAMPLE[%s] %s screen=(%d,%d) texel=(%d,%d) -> %s",
                tag, p[1], p[2], p[3], p[2], ty, color_str(c)))
        end
        pcall(function() CS.UnityEngine.Object.Destroy(tex) end)
    end)
    if not ok then w("CAPTURE_FAIL[" .. tag .. "] " .. tostring(err)) end
    pcall(function() cam.targetTexture = old end)
    pcall(function() CS.UnityEngine.RenderTexture.active = nil end)
    pcall(function() rt:Release(); CS.UnityEngine.Object.Destroy(rt) end)
end

-- ---------------------------------------------------------------- 主流程
local function run()
    local item = read_target()
    if item == nil then
        pcall(function() CS.UnityEngine.Application.Quit() end)
        return
    end
    w("=== runtime probe: " .. item.pkg .. "/" .. item.comp)
    local pi = find_item(item.pkg, item.comp)
    if pi == nil then
        pcall(function() CS.UnityEngine.Application.Quit() end)
        return
    end
    local url = "ui://" .. pi.owner.id .. pi.id
    local doc = try(function() return App.docView:OpenDocument(url, true) end)
    CS.FairyGUI.GTween.DelayedCall(OPEN_DELAY_MS / 1000):OnComplete(function()
        pcall(function() App.docView.activeDoc = doc end)
        pcall(function() App.activeDoc = doc end)
        CS.FairyGUI.GTween.DelayedCall(ACTIVATE_DELAY_MS / 1000):OnComplete(function()
            local okStart, err = pcall(function() App.testView:Start() end)
            w("Start ok=" .. tostring(okStart) .. " err=" .. tostring(err))
            CS.FairyGUI.GTween.DelayedCall(START_DELAY_MS / 1000):OnComplete(function()
                local okRun, errRun = pcall(function()
                    local tv = App.testView
                    local dc = find_named(tv, "docContainer", 0)
                    local content = try(function() return doc.content end)
                    local cw = num(try(function() return content.width end))
                    local ch = num(try(function() return content.height end))
                    local obj = nil
                    if dc ~= nil then
                        for i = 0, cnt(dc) - 1 do
                            local child = try(function() return dc:GetChildAt(i) end)
                            if child ~= nil then
                                w(string.format("dc child[%d] %s name=%s size=%.1fx%.1f", i, type_name(child),
                                    s_try(function() return child.name end),
                                    num(try(function() return child.width end)),
                                    num(try(function() return child.height end))))
                                if obj == nil and cw > 0 and ch > 0
                                    and math.abs(num(try(function() return child.width end)) - cw) <= 1
                                    and math.abs(num(try(function() return child.height end)) - ch) <= 1 then
                                    obj = child
                                end
                            end
                        end
                    end
                    w(string.format("obj=%s size=%.1fx%.1f content=%.1fx%.1f",
                        type_name(obj), num(try(function() return obj.width end)),
                        num(try(function() return obj.height end)), cw, ch))

                    dump_cameras()

                    w("-- TestView GObject tree (depth<=4) --")
                    dump_gobject(tv, 0, 4)

                    w("-- docContainer GObject tree --")
                    dump_gobject(dc, 0, 6)

                    local od = try(function() return obj.displayObject end)
                    w("-- runtime object DisplayObject tree --")
                    dump_display(od, 0, 6)

                    dump_ancestors(od)

                    local cam = test_camera()
                    if cam == nil then
                        w("MISS Test Camera")
                    else
                        local sw, sh = CS.UnityEngine.Screen.width, CS.UnityEngine.Screen.height
                        local vp = cam.pixelRect
                        local top = sh - (vp.y + vp.height)
                        local cx = vp.x + vp.width / 2 - CENTER_BIAS
                        local cy = top + vp.height / 2 - CENTER_BIAS
                        local ww = math.max(1, round(num(try(function() return obj.width end))))
                        local hh = math.max(1, round(num(try(function() return obj.height end))))
                        local cropX = round(cx - ww / 2)
                        local cropY = round(cy - hh / 2)
                        w(string.format("crop=%d,%d %dx%d camRect=%s screen=%dx%d",
                            cropX, cropY, ww, hh, rect_str(vp), sw, sh))
                        dump_renderers_near(cx, cy, ww, hh)
                        capture_and_sample(cam, "baseline", cropX, cropY, ww, hh)
                    end
                end)
                if not okRun then w("PROBE_FAIL " .. tostring(errRun)) end
                w("=== done")
                pcall(function() CS.UnityEngine.Application.Quit() end)
            end)
        end)
    end)
end

pcall(function() CS.System.IO.File.Delete(LOG) end)
w("=== runtime probe loaded ===")
CS.FairyGUI.GTween.DelayedCall(1.0):OnComplete(function()
    local ok, err = pcall(run)
    if not ok then
        w("RUN_FAIL " .. tostring(err))
        pcall(function() CS.UnityEngine.Application.Quit() end)
    end
end)
