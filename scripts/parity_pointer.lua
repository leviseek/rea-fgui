local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.85):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
    end)
end
local target,button,tab
local function walk(o,depth)
    if depth>7 then return end
    if o.tooltips and not o.onRollOver.isEmpty then
        log('hint',o.name,o.tooltips)
        if o.name=='text' then button=o end
    end
    if o.name=='ui://2pshu6oiau3n2s' then tab=o end
    if depth==3 and o.name=='' and not o.onRightClick.isEmpty then target=o end
    for i=0,(o.numChildren or 0)-1 do walk(o:GetChildAt(i),depth+1) end
end
local function inspect(o,depth)
    if depth>6 then return end
    log('popup',depth,o.name,o.text,o.grayed)
    for i=0,(o.numChildren or 0)-1 do inspect(o:GetChildAt(i),depth+1) end
end
later(function()
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    local pi=assert(pkg:FindItemByName('TextPropsPanel'))
    local doc=assert(App.docView:OpenDocument(pi:GetURL(),true))
    later(function()
        log('version',CS.UnityEngine.Application.version)
        walk(App.docView,0)
        local root=App.groot
        local n=root.numChildren
        button.onRollOver:Call()
        later(function()
            log('over',n,root.numChildren)
            if root.numChildren>n then inspect(root:GetChildAt(root.numChildren-1),0) end
            button.onRollOut:Call()
            doc:SelectObject(assert(doc.content:GetChild('fontSize')),false,false)
            log('selection',doc:GetSelection().Count)
            target.displayObject:BubbleEvent('onRightClick')
            later(function()
                log('right',root.numChildren,root.hasAnyPopup)
                if root.numChildren>n then inspect(root:GetChildAt(root.numChildren-1),0) end
                root:HidePopup()
                later(function()
                    assert(tab).displayObject:BubbleEvent('onRightClick')
                    later(function()
                        log('tab',root.numChildren,root.hasAnyPopup)
                        if root.numChildren>n then inspect(root:GetChildAt(root.numChildren-1),0) end
                        log('PASS')
                        CS.UnityEngine.Application.Quit()
                    end)
                end)
            end)
        end)
    end)
end)
