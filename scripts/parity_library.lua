local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.6):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',tostring(err)) CS.UnityEngine.Application.Quit() end
    end)
end
local function capture(tree,labels,index)
    local label=labels[index]
    if not label then
        if labels[1]=='hue_arrow' then log('PASS') CS.UnityEngine.Application.Quit() return end
        local pkg=assert(App.project:GetPackageByName('Basic'))
        App.libView:Highlight(assert(pkg:GetItem('au3n3t')),true)
        later(function() capture(tree,{'hue_arrow'},1) end)
        return
    end
    local row
    for i=0,tree.numChildren-1 do
        local candidate=tree:GetChildAt(i)
        if candidate.text==label then row=candidate break end
    end
    assert(row,label)
    log('before',label,row.selected)
    local view=App.libView
    local menu=label=='Basic' and view.contextMenu_Package or label=='ColorPicker' and view.contextMenu_Folder or view.contextMenu
    tree.selectedIndex=tree:GetChildIndex(row)
    -- Direct Show measures menu contents only, not event routing or validation.
    log('direct',label,'Show')
    menu:Show()
    later(function()
        local root=App.groot
        log('popup',label,row.selected,root.hasAnyPopup)
        local sel=App.libView:GetSelectedResource()
        log('selected',sel and sel.name or '-',sel and sel:GetURL() or '-')
        assert(root.hasAnyPopup)
        local list=assert(root:GetChildAt(root.numChildren-1):GetChild('list'))
        for i=0,list.numChildren-1 do
            local cmd=list:GetChildAt(i)
            log('command',label,cmd.name,cmd.text,cmd.grayed)
        end
        root:HidePopup()
        later(function() capture(tree,labels,index+1) end)
    end)
end
later(function()
    local pkg=assert(App.project:GetPackageByName('Basic'))
    pkg:EnsureOpen()
    App.libView:Highlight(assert(pkg:GetItem('p06b7x')),true)
    later(function()
        log('version',CS.UnityEngine.Application.version,App.libView:GetSelectedResource():GetURL())
        local tree=assert(App.libView:GetChildAt(0):GetChild('treeView'))
        capture(tree,{'ColorInputWithPreset','ColorInput','ColorPicker','Basic'},1)
    end)
end)
