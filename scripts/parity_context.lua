local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.35):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
    end)
end
later(function()
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    local doc=assert(App.docView:OpenDocument(assert(pkg:FindItemByName('ImagePropsPanel')):GetURL(),true))
    later(function()
        local root=App.groot
        log('version',CS.UnityEngine.Application.version,doc.docURL)
        local cases={{'text','n71'},{'component','n72'},{'multi','n71','n72'},{'locked','ctxlock'},{'member','ctxone'},{'group','ctxgroup'},{'copied','n71'},{'lockedAfterCopy','ctxlock'}}
        local function show(k)
            if k>#cases then log('PASS') CS.UnityEngine.Application.Quit() return end
            local c=cases[k]
            local obj=assert(doc.content:GetChildById(c[2]))
            doc:UnselectAll()
            assert(doc:GetSelection().Count==0)
            if c[1]=='locked' or c[1]=='lockedAfterCopy' then
                log('xml-lock',obj.id,obj.locked)
                obj.locked=true
                assert(obj.locked)
            end
            doc:SelectObject(obj,false,false)
            if c[3] then doc:SelectObject(assert(doc.content:GetChildById(c[3])),false,false) end
            if c[1]=='copied' then
                assert(doc:GetSelection().Count==1)
                doc:CopySelection()
            end
            local ids={}
            for i=0,doc:GetSelection().Count-1 do table.insert(ids,doc:GetSelection()[i].id~='' and doc:GetSelection()[i].id or '(anonymous)') end
            log('selection',c[1],table.concat(ids,','),obj.locked,obj.group and obj.group.id or '-')
            later(function()
                obj.displayObject:BubbleEvent('onRightClick')
                later(function()
                    local list=assert(root:GetChildAt(root.numChildren-1):GetChild('list'))
                    local enabled,disabled={},{}
                    for i=0,list.numChildren-1 do
                        local cmd=list:GetChildAt(i)
                        if cmd.name~='' then table.insert(cmd.grayed and disabled or enabled,cmd.name) end
                    end
                    log('menu',c[1],doc:GetSelection().Count,table.concat(enabled,','),#disabled==0 and '-' or table.concat(disabled,','))
                    root:HidePopup()
                    later(function() show(k+1) end)
                end)
            end)
        end
        show(1)
    end)
end)
