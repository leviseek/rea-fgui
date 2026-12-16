local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.6):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',tostring(err)) CS.UnityEngine.Application.Quit() end
    end)
end
local function treeRow(tree,label)
    for i=0,tree.numChildren-1 do
        local row=tree:GetChildAt(i)
        if row.text==label then return row end
    end
    error(label)
end
local function inspect(o,depth)
    if not o.visible or depth>4 then return end
    log('view',depth,o.name,tostring(o):match('^[^:]+'),o.width,o.height,o.text)
    for i=0,(o.numChildren or 0)-1 do inspect(o:GetChildAt(i),depth+1) end
end
later(function()
    local pkg=assert(App.project:GetPackageByName('Basic'))
    pkg:EnsureOpen()
    App.libView:Highlight(assert(pkg:GetItem('au3n3t')),true)
    later(function()
        local root=App.groot
        local tree=assert(App.libView:GetChildAt(0):GetChild('treeView'))
        local selected=App.libView:GetSelectedResource():GetURL()
        local count=root.numChildren
        log('version',CS.UnityEngine.Application.version,selected)
        local function sample(index)
            local label=({'hue_arrow','color_table'})[index]
            if not label then log('PASS') CS.UnityEngine.Application.Quit() return end
            local row=treeRow(tree,label)
            local nodes={row}
            for i=0,row.numChildren-1 do
                local child=row:GetChildAt(i)
                if child.visible and (child.name=='icon' or child.name=='title' or not child.onRollOver.isEmpty) then table.insert(nodes,child) end
            end
            log('before',label,count,row.selected)
            for i,node in ipairs(nodes) do
                log('enter',label,i,node.name,node.tooltips,node.onRollOver.isEmpty,node.onRollOut.isEmpty)
                node.onRollOver:Call()
            end
            later(function()
                log('over',label,root.numChildren,row.selected)
                for i=count,root.numChildren-1 do inspect(root:GetChildAt(i),0) end
                for i=#nodes,1,-1 do nodes[i].onRollOut:Call() end
                later(function()
                    local current=App.libView:GetSelectedResource():GetURL()
                    log('out',label,root.numChildren,current)
                    assert(selected==current and root.numChildren==count)
                    sample(index+1)
                end)
            end)
        end
        sample(1)
    end)
end)
