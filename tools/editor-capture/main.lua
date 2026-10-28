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
        local pkg, rest = line:match("^%s*([^/]+)/(.+)$")
        if pkg and rest then
            -- `Pkg/Comp.xml@ctrl=1,ctrl2=2`：切控制器页后再截（页 id 即 selectedIndex）
            local comp, spec = rest:match("^([^@]+)@(.+)$")
            if comp == nil then comp = rest end
            local pages = {}
            if spec ~= nil then
                for part in spec:gmatch("[^,]+") do
                    local name, val = part:match("^%s*([^=]+)=(.+)$")
                    if name ~= nil and val ~= nil then
                        pages[name:match("^%s*(.-)%s*$")] = val:match("^%s*(.-)%s*$")
                    end
                end
            end
            table.insert(list, { pkg = pkg, comp = comp, pages = pages, page_spec = spec })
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

-- 大小写不敏感兜底：编辑器 FindItemByName 区分大小写（Builder 里是 HotkeyDefinePanel，
-- 清单写的是 HotKeyDefinePanel）。遍历 rootItem.children 按 name/fileName 小写匹配。
local function find_item_ci(root, want, out)
    if root == nil or (out[1] ~= nil) then return end
    local want_base = tostring(want):gsub("%.xml$", ""):lower()
    local t = ""
    pcall(function() t = tostring(root.type or "") end)
    if t == "component" then
        local n, f = "", ""
        pcall(function() n = tostring(root.name or "") end)
        pcall(function() f = tostring(root.fileName or "") end)
        if n:gsub("%.xml$", ""):lower() == want_base or f:lower() == want_base or f:lower() == want_base .. ".xml" then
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
    if not pkg then
        w("  MISS package " .. tostring(pkgName))
        return nil
    end
    pcall(function() pkg:EnsureOpen() end)

    -- pkg.items 只是根层文件夹树；FindItemByName 会递归查找资源。
    local candidates = { compName }
    local base = compName:gsub("%.xml$", "")
    if base ~= compName then
        candidates[#candidates + 1] = base
    else
        candidates[#candidates + 1] = compName .. ".xml"
    end
    for _, name in ipairs(candidates) do
        local ok, it = pcall(function() return pkg:FindItemByName(name) end)
        if ok and it ~= nil and it.type == "component" then
            w("  item " .. tostring(it.name) .. " id=" .. tostring(it.id) .. " type=" .. tostring(it.type))
            return it
        end
    end
    local out = {}
    pcall(function() find_item_ci(pkg.rootItem, compName, out) end)
    if out[1] ~= nil then
        w("  item(ci) " .. tostring(out[1].name) .. " id=" .. tostring(out[1].id))
        return out[1]
    end
    w("  MISS component " .. tostring(compName) .. " in " .. tostring(pkgName))
    return nil
end

-- 编辑器把 type=empty 的 <graph> 画成虚线框 + "Graph" 标签，这只是设计视图占位；
-- 运行时这些 graph 不产生任何像素。抓图前临时把这些空 graph 从显示列表移除，
-- 截完再按原父节点/索引放回，保证官方参考图等价于运行时渲染。
local function type_name(o)
    local ok, t = pcall(function() return o:GetType().FullName end)
    if ok and t ~= nil then return tostring(t) end
    return ""
end

local function child_count(o)
    local ok, n = pcall(function() return o.numChildren end)
    if ok and type(n) == "number" then return math.floor(n) end
    return 0
end

local function color_alpha(c)
    if c == nil then return 0 end
    local ok, a = pcall(function() return c.a end)
    if ok and type(a) == "number" then return a end
    return 0
end

-- 调试：把显示对象树 dump 到 C:/Temp/fgui-capture-tree.log（仅 FGUI_CAPTURE_DUMP_TREE=1 时）。
local function dump_tree(o, depth, out, maxDepth)
    if o == nil then return end
    pcall(function()
        local name = "?"
        pcall(function() name = tostring(o.name) end)
        local x, y, wid, hei = 0, 0, 0, 0
        pcall(function() x, y, wid, hei = o.x, o.y, o.width, o.height end)
        local vis = "?"
        pcall(function() vis = tostring(o.visible) end)
        out[#out + 1] = string.format("%s%d %s name=%s xy=%.1f,%.1f size=%.1f,%.1f vis=%s",
            string.rep("  ", depth), depth, type_name(o), name, x, y, wid, hei, vis)
        if depth < maxDepth then
            for i = 0, child_count(o) - 1 do
                local ch = nil
                pcall(function() ch = o:GetChildAt(i) end)
                dump_tree(ch, depth + 1, out, maxDepth)
            end
        end
    end)
end

local function graph_is_blank(g)
    -- 有可见填充，或线宽>0且描边不透明，就是真实图形，必须保留。
    local fill = nil
    local line = nil
    local line_size = 0
    local gtype = ""
    pcall(function() fill = g.fillColor end)
    pcall(function() line = g.lineColor end)
    pcall(function() line_size = g.lineSize end)
    pcall(function() gtype = g.type end)
    if type(line_size) ~= "number" then line_size = 0 end
    local fa = color_alpha(fill)
    local la = color_alpha(line)
    local has_fill = fa > 0
    local has_line = la > 0 and line_size > 0
    -- type=empty 是编辑器画虚线框 + "Graph" 标签的占位对象；
    -- 即使默认 fillColor/lineColor 不透明，运行时也不应出现。
    local is_empty = (gtype == "empty" or gtype == "" or gtype == nil)
    return is_empty or (not has_fill and not has_line)
end

local function hide_blank_graphs(c, hidden, depth)
    if c == nil or depth > 12 then return end
    local n = child_count(c)
    for i = 0, n - 1 do
        local ok, ch = pcall(function() return c:GetChildAt(i) end)
        if ok and ch ~= nil then
            local t = type_name(ch)
            if t == "FairyEditor.FGraph" then
                if graph_is_blank(ch) then
                    local vis = true
                    local dvis = true
                    pcall(function() vis = ch.visible end)
                    local okd, d = pcall(function() return ch.displayObject end)
                    local parent = nil
                    local index = -1
                    if okd and d ~= nil then
                        pcall(function() dvis = d.visible end)
                        pcall(function() parent = d.parent end)
                        if parent ~= nil then
                            pcall(function() index = parent:GetChildIndex(d) end)
                            pcall(function() d:RemoveFromParent() end)
                        end
                        pcall(function() d.visible = false end)
                    end
                    pcall(function() ch.visible = false end)
                    hidden[#hidden + 1] = {
                        obj = ch, vis = vis, disp = okd and d or nil, dvis = dvis,
                        parent = parent, index = index,
                    }
                    w("  HIDE graph " .. tostring(ch.name) .. " type=" .. t
                        .. " parent=" .. tostring(parent ~= nil) .. " index=" .. tostring(index))
                end
            elseif t == "FairyEditor.FComponent" then
                hide_blank_graphs(ch, hidden, depth + 1)
            end
        end
    end
end

local function restore_graphs(hidden)
    for i = #hidden, 1, -1 do
        local h = hidden[i]
        if h.parent ~= nil and h.disp ~= nil then
            local idx = h.index
            if idx == nil or idx < 0 then
                pcall(function() h.parent:AddChild(h.disp) end)
            else
                pcall(function() h.parent:AddChildAt(h.disp, idx) end)
            end
        end
        pcall(function() h.obj.visible = h.vis end)
        if h.disp ~= nil then
            pcall(function() h.disp.visible = h.dvis end)
        end
    end
end

-- 编辑器给每个可编辑对象套一个 FDisplayObject 包装容器：第 0 个子节点是内容，
-- index>=1 的 FairyGUI.Shape 是设计态描边（虚线）。index 0 必须保留——运行时
-- graph 本身就是 Shape，无脑隐藏全部 Shape 会把 ComboBox 的真实图形也藏掉。
local function hide_deco_shapes(node, depth, hidden)
    if node == nil or depth > 12 then return end
    local n = child_count(node)

    local t = type_name(node)
    if t == "FairyEditor.FDisplayObject" and n > 0 then
        local wrap = nil
        pcall(function() wrap = node:GetChildAt(0) end)
        if wrap ~= nil then
            local wn = child_count(wrap)
            for i = wn - 1, 1, -1 do
                local ch = nil
                pcall(function() ch = wrap:GetChildAt(i) end)
                if ch ~= nil and type_name(ch) == "FairyGUI.Shape" then
                    local vis = true
                    local okv, v = pcall(function() return ch.visible end)
                    if okv then vis = v end
                    pcall(function() ch.visible = false end)
                    hidden[#hidden + 1] = { obj = ch, vis = vis }
                end
            end
        end
    end

    for i = n - 1, 0, -1 do
        local ch = nil
        pcall(function() ch = node:GetChildAt(i) end)
        if ch ~= nil then hide_deco_shapes(ch, depth + 1, hidden) end
    end
end

local function restore_deco_shapes(hidden)
    for i = #hidden, 1, -1 do
        pcall(function() hidden[i].obj.visible = hidden[i].vis end)
    end
end

-- 编辑器的 FLoader 在设计态会塞一个占位 TextField（显示 "Loader" 被裁剪后的文字），
-- 运行时没有。结构固定为 FLoader -> Container -> TextField（index 2）。
-- 只隐藏 loader 容器下一层的 TextField，避免误伤 loader 内容组件里的真实文本。
local function hide_loader_placeholders(node, depth, loaderDepth, hidden)
    if node == nil or depth > 12 then return end

    local t = type_name(node)
    if loaderDepth >= 0 and depth == loaderDepth + 2 and t == "FairyGUI.TextField" then
        local vis = true
        local okv, v = pcall(function() return node.visible end)
        if okv then vis = v end
        pcall(function() node.visible = false end)
        hidden[#hidden + 1] = { obj = node, vis = vis }
        return
    end

    local nextLoader = loaderDepth
    if loaderDepth < 0 and t == "FairyEditor.FDisplayObject" then
        local nm = ""
        pcall(function() nm = tostring(node.name) end)
        if nm == "FLoader" then nextLoader = depth end
    end

    for i = 0, child_count(node) - 1 do
        local ch = nil
        pcall(function() ch = node:GetChildAt(i) end)
        if ch ~= nil then hide_loader_placeholders(ch, depth + 1, nextLoader, hidden) end
    end
end


-- visible=false 的对象在编辑器设计视图里仍会被画出来（设计态可见、运行态不可见），
-- 但官方参考图必须等价于运行时渲染，所以抓图前把它们的显示对象从显示列表里摘掉，
-- 截完再按原父节点/索引放回。MainView 的 logItem / newVersionPrompt 就属于这类。
local function hide_hidden_objects(c, hidden, depth)
    if c == nil or depth > 12 then return end
    local n = child_count(c)
    for i = 0, n - 1 do
        local ok, ch = pcall(function() return c:GetChildAt(i) end)
        if ok and ch ~= nil then
            local vis = true
            pcall(function() vis = ch.visible end)
            local t = type_name(ch)
            if vis == false then
                local okd, d = pcall(function() return ch.displayObject end)
                local parent = nil
                local index = -1
                local dvis = true
                if okd and d ~= nil then
                    pcall(function() dvis = d.visible end)
                    pcall(function() parent = d.parent end)
                    if parent ~= nil then
                        pcall(function() index = parent:GetChildIndex(d) end)
                        pcall(function() d:RemoveFromParent() end)
                    end
                    pcall(function() d.visible = false end)
                end
                pcall(function() ch.visible = false end)
                hidden[#hidden + 1] = {
                    obj = ch, vis = vis, disp = okd and d or nil, dvis = dvis,
                    parent = parent, index = index,
                }
                w("  HIDE invisible " .. tostring(ch.name) .. " type=" .. t)
            end
            if t == "FairyEditor.FComponent" then
                hide_hidden_objects(ch, hidden, depth + 1)
            end
        end
    end
end

local function restore_hidden_objects(hidden)
    for i = #hidden, 1, -1 do
        local h = hidden[i]
        if h.parent ~= nil and h.disp ~= nil then
            local idx = h.index
            if idx == nil or idx < 0 then
                pcall(function() h.parent:AddChild(h.disp) end)
            else
                pcall(function() h.parent:AddChildAt(h.disp, idx) end)
            end
        end
        pcall(function() h.obj.visible = h.vis end)
        if h.disp ~= nil then
            pcall(function() h.disp.visible = h.dvis end)
        end
    end
end


-- 页规格 -> 文件名后缀（与 scripts/page_sweep.mjs 的 slugify 保持一致）
local function page_slug(spec)
    if spec == nil then return nil end
    local s = tostring(spec):gsub("[^%w]+", "-"):gsub("^-+", ""):gsub("-+$", "")
    if s == "" then return nil end
    return s
end

-- 切换控制器页。优先用文档 API `doc:SwitchPage(name, index)`：
-- 直接改 content 的 selectedIndex 只影响运行时，设计视图的 gearDisplay/gearColor 不刷新
-- （2026-10-28 实测：FramePropsPanel@tween=1 下半区全黑、BasicPropsPanel 少两行）。
-- SwitchPage 会走编辑器的「切页」路径，gear/关系一起重算。
local function apply_pages(doc, c, pages)
    local saved = {}
    if pages == nil or next(pages) == nil then return saved end
    for name, val in pairs(pages) do
        local idx = tonumber(val)
        if idx == nil then
            w("  BAD page " .. tostring(name) .. "=" .. tostring(val))
        else
            local ok = false
            pcall(function()
                saved[name] = doc:SwitchPage(name, idx)
                ok = true
            end)
            if not ok then
                -- 兜底：没有文档 API 时退回改控制器（只保证运行时语义）
                local ctrl = nil
                pcall(function() ctrl = c:GetController(name) end)
                if ctrl == nil then
                    w("  MISS controller " .. tostring(name))
                else
                    saved[name] = ctrl.selectedIndex
                    pcall(function() ctrl.selectedIndex = idx end)
                end
            end
            w(string.format("  page %s -> %d%s", tostring(name), idx, ok and " (doc)" or " (ctrl)"))
        end
    end
    return saved
end

local function restore_pages(doc, c, saved)
    for name, idx in pairs(saved or {}) do
        local ok = false
        pcall(function()
            doc:SwitchPage(name, idx)
            ok = true
        end)
        if not ok then
            local ctrl = nil
            pcall(function() ctrl = c:GetController(name) end)
            if ctrl ~= nil then pcall(function() ctrl.selectedIndex = idx end) end
        end
    end
end

-- 抓图时序参数（可用 C:/Temp/fgui-capture-options.txt 覆盖，方便做稳定性压力测试）
local function read_option(name, default)
    local path = "C:/Temp/fgui-capture-options.txt"
    local ok, text = pcall(function() return CS.System.IO.File.ReadAllText(path) end)
    if ok and text ~= nil then
        for line in tostring(text):gmatch("[^" .. string.char(13) .. string.char(10) .. "]+") do
            local k, v = line:match("^%s*([%w_]+)%s*=%s*(%d+)")
            if k == name then return tonumber(v) end
        end
    end
    return default
end
local OPEN_DELAY_MS = read_option("open_delay_ms", 800)
local SETTLE_MS = read_option("settle_ms", 400)
local MAX_TRIES = read_option("max_tries", 6)

-- 稳定性门：连续两次抓图逐字节一致才落盘。
-- 固定 0.5s 是竞态：重组件/慢机器上图片/文本可能还没画完，截出来是失真图。
-- 现在第一次 delay 0.5s 后抓，之后每 220ms 再抓一次，连续两次 base64 一致才算 stable。

local function shoot(item, doc, done)
    local c = doc.content
    if c == nil then
        w("MISS content " .. item.pkg .. "/" .. item.comp)
        return done()
    end
    -- 先切页再隐藏装饰：gearDisplay/gearSize 的可见性由控制器页决定，
    -- 顺序反了会把「这一页才可见」的对象当成隐藏对象处理。
    local saved_pages = apply_pages(doc, c, item.pages)
    local hidden = {}
    if os ~= nil and os.getenv ~= nil and os.getenv("FGUI_CAPTURE_DUMP_TREE") ~= nil then
        pcall(function()
            local out = {}
            dump_tree(c.displayObject, 0, out, 8)
            local f = io.open("C:/Temp/fgui-capture-tree.log", "w")
            if f ~= nil then
                f:write("DOC " .. item.pkg .. "/" .. item.comp .. "\n")
                f:write(table.concat(out, "\n"))
                f:write("\n")
                f:close()
            end
        end)
    end
    hide_blank_graphs(c, hidden, 0)
    w(string.format("  blank graphs hidden: %d", #hidden))

    local deco = {}
    hide_deco_shapes(c.displayObject, 0, deco)
    w(string.format("  deco shapes hidden: %d", #deco))

    local placeholders = {}
    hide_loader_placeholders(c.displayObject, 0, -1, placeholders)
    w(string.format("  loader placeholders hidden: %d", #placeholders))

    local invis = {}
    hide_hidden_objects(c, invis, 0)
    w(string.format("  invisible objects hidden: %d", #invis))

    local width = math.max(1, math.floor(c.width))
    local height = math.max(1, math.floor(c.height))

    local function restore()
        pcall(restore_pages, doc, c, saved_pages)
        pcall(restore_hidden_objects, invis)
        for i = #placeholders, 1, -1 do
            pcall(function() placeholders[i].obj.visible = placeholders[i].vis end)
        end
        pcall(restore_deco_shapes, deco)
        pcall(restore_graphs, hidden)
    end

    local function capture()
        local tex = CS.FairyGUI.CaptureCamera.CreateRenderTexture(width, height, false)
        CS.FairyGUI.CaptureCamera.Capture(c.displayObject, tex, height, CS.UnityEngine.Vector2(0, 0))

        local prev = CS.UnityEngine.RenderTexture.active
        CS.UnityEngine.RenderTexture.active = tex
        local t2d = CS.UnityEngine.Texture2D(width, height, CS.UnityEngine.TextureFormat.RGBA32, false)
        t2d:ReadPixels(CS.UnityEngine.Rect(0, 0, width, height), 0, 0)
        t2d:Apply()
        CS.UnityEngine.RenderTexture.active = prev

        local bytes = CS.UnityEngine.ImageConversion.EncodeToPNG(t2d)
        -- 稳定性判定：byte[] 直接过 Lua 比较不了，base64 又要整块 marshal（实测 16s/张）。
        -- 写成临时文件再用 Lua 原生 io 读回字符串，比较的是真实 PNG 字节。
        local sig = nil
        pcall(function()
            local tmp = "C:/Temp/fgui-capture-sig.png"
            CS.System.IO.File.WriteAllBytes(tmp, bytes)
            local f = io.open(tmp, "rb")
            if f ~= nil then
                sig = f:read("*a")
                f:close()
            end
        end)
        local px = "-"
        pcall(function()
            local col = t2d:GetPixel(math.floor(width / 2), math.floor(height / 2))
            px = string.format("%.2f,%.2f,%.2f,%.2f", col.r, col.g, col.b, col.a)
        end)
        pcall(function()
            CS.UnityEngine.Object.Destroy(t2d)
            -- CreateRenderTexture 建的是普通 RT（new RenderTexture），不是 GetTemporary；
            -- 用 ReleaseTemporary 只会刷 "non-temporary RenderTexture" 警告且不释放，改为先 Release 再 Destroy。
            tex:Release()
            CS.UnityEngine.Object.Destroy(tex)
        end)
        return bytes, sig, px
    end

    local prev_sig = nil
    local tries = 0

    local function finish(bytes, px, stable)
        local short = tostring(item.comp):gsub("%.xml$", "")
        local slug = page_slug(item.page_spec)
        if slug ~= nil then short = short .. "__" .. slug end
        local path = OUT .. item.pkg .. "__" .. short .. ".png"
        CS.System.IO.File.WriteAllBytes(path, bytes)
        w(string.format("OK %s/%s %dx%d px=%s tries=%d stable=%s",
            item.pkg, item.comp, width, height, tostring(px), tries,
            stable and "yes" or "no"))
        restore()
        done()
    end

    local function attempt()
        tries = tries + 1
        local ok, bytes, sig, px = pcall(capture)
        if not ok then
            w("CAPTURE_FAIL " .. item.pkg .. "/" .. item.comp .. " : " .. tostring(bytes))
            restore()
            done()
            return
        end
        if prev_sig ~= nil and sig == prev_sig then
            finish(bytes, px, true)
            return
        end
        prev_sig = sig
        if tries >= MAX_TRIES then
            finish(bytes, px, false)
            return
        end
        CS.FairyGUI.GTween.DelayedCall(SETTLE_MS / 1000):OnComplete(attempt)
    end
    attempt()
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
    -- 等文档内容完成构建（含动态字体）；OPEN_DELAY_MS 可调，配合 shoot 的稳定性门。
    CS.FairyGUI.GTween.DelayedCall(OPEN_DELAY_MS / 1000):OnComplete(function()
        local doc = App.docView:FindDocument(url)

        if doc == nil then
            w("OPEN_FAIL " .. item.pkg .. "/" .. item.comp .. " url=" .. tostring(url))
            idx = idx + 1
            return step()
        end
        measure(item, doc)
        shoot(item, doc, function()
            pcall(function()
                App.docView:CloseDocument(doc)
            end)
            idx = idx + 1
            step()
        end)
    end)
end

ensure_dir()
w("=== plugin loaded, start in 0.6s ===")
CS.FairyGUI.GTween.DelayedCall(0.6):OnComplete(function()
    w("=== capture start ===")
    step()
end)
