-- 官方设计态分页语义 oracle：切页后读 FObject.internalVisible / grayed / color。
-- 不抓像素 —— 设计视图的渲染不会随 SwitchPage 重建显示列表（见 docs/pages.md），
-- 但 FObject 模型里的 internalVisible 会正确翻转，这是官方语义。
local OUT = "C:/Temp/fgui-gear-oracle.tsv"
local TARGETS = "C:/Temp/rea-gear-targets.txt"

local function w(s)
    pcall(function() CS.System.IO.File.AppendAllText(OUT, tostring(s) .. "\n") end)
end

local function load_targets()
    local ok, text = pcall(function() return CS.System.IO.File.ReadAllText(TARGETS) end)
    if not ok or text == nil then return {} end
    local list = {}
    local EOL = string.char(13) .. string.char(10)
    for line in tostring(text):gmatch("[^" .. EOL .. "]+") do
        local pkg, rest = line:match("^%s*([^/]+)/(.+)$")
        if pkg and rest then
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
            table.insert(list, { pkg = pkg, comp = comp, pages = pages, spec = spec or "" })
        end
    end
    return list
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
    if not pkg then return nil end
    pcall(function() pkg:EnsureOpen() end)
    local base = compName:gsub("%.xml$", "")
    local candidates = { compName, base, compName .. ".xml" }
    for _, name in ipairs(candidates) do
        local ok, it = pcall(function() return pkg:FindItemByName(name) end)
        if ok and it ~= nil and it.type == "component" then return it end
    end
    local out = {}
    pcall(function() find_item_ci(pkg.rootItem, compName, out) end)
    return out[1]
end

local function color_hex(c)
    if c == nil then return "" end
    local ok, r, g, b, a = pcall(function() return c.r, c.g, c.b, c.a end)
    if not ok then return "" end
    local function h(v) return string.format("%02x", math.max(0, math.min(255, math.floor(v * 255 + 0.5)))) end
    return "#" .. h(r) .. h(g) .. h(b) .. h(a)
end

local function walk(obj, depth, out)
    if obj == nil or depth > 3 then return end
    local cls = ""
    pcall(function() cls = obj:GetType().FullName end)
    local iv, iv2, vis, grayed, alpha, col = nil, nil, nil, nil, nil, nil
    pcall(function() iv = obj.internalVisible end)
    pcall(function() iv2 = obj.internalVisible2 end)
    pcall(function() vis = obj.visible end)
    pcall(function() grayed = obj.grayed end)
    pcall(function() alpha = obj.alpha end)
    pcall(function() col = obj.color end)
    local id, name = "", ""
    pcall(function() id = tostring(obj.id or "") end)
    pcall(function() name = tostring(obj.name or "") end)
    local x, y, w, h = 0, 0, 0, 0
    pcall(function() x, y, w, h = obj.x, obj.y, obj.width, obj.height end)
    out[#out + 1] = table.concat({
        tostring(depth), id, name, cls,
        tostring(iv), tostring(iv2), tostring(vis), tostring(grayed), tostring(alpha),
        color_hex(col), string.format("%.2f", x), string.format("%.2f", y),
        string.format("%.2f", w), string.format("%.2f", h),
    }, "\t")
    local n = 0
    pcall(function() n = obj.numChildren end)
    if type(n) ~= "number" then n = 0 end
    for i = 0, n - 1 do
        local ch = nil
        pcall(function() ch = obj:GetChildAt(i) end)
        walk(ch, depth + 1, out)
    end
end

local queue = load_targets()
local idx = 1
local step

step = function()
    local item = queue[idx]
    if item == nil then
        pcall(function() CS.UnityEngine.Application.Quit() end)
        return
    end
    local pi = find_item(item.pkg, item.comp)
    if pi == nil then
        w("MISS\t" .. item.pkg .. "\t" .. item.comp .. "\t" .. item.spec)
        idx = idx + 1
        return step()
    end
    local url = "ui://" .. pi.owner.id .. pi.id
    pcall(function() App.docView:OpenDocument(url, true) end)
    CS.FairyGUI.GTween.DelayedCall(0.5):OnComplete(function()
        local doc = App.docView:FindDocument(url)
        if doc == nil then
            w("OPEN_FAIL\t" .. item.pkg .. "\t" .. item.comp .. "\t" .. item.spec)
            idx = idx + 1
            return step()
        end
        local saved = {}
        for name, val in pairs(item.pages) do
            local i = tonumber(val)
            if i ~= nil then
                pcall(function() saved[name] = doc:SwitchPage(name, i) end)
            end
        end
        local rows = {}
        walk(doc.content, 0, rows)
        for _, r in ipairs(rows) do
            w("ROW\t" .. item.pkg .. "\t" .. item.comp .. "\t" .. item.spec .. "\t" .. r)
        end
        for name, i in pairs(saved) do
            pcall(function() doc:SwitchPage(name, i) end)
        end
        pcall(function() App.docView:CloseDocument(doc) end)
        idx = idx + 1
        step()
    end)
end

CS.FairyGUI.GTween.DelayedCall(0.6):OnComplete(function()
    w("=== start")
    step()
end)
