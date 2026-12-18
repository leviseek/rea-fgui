local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.22):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
    end)
end
later(function()
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    local doc=assert(App.docView:OpenDocument(assert(pkg:FindItemByName('ImagePropsPanel')):GetURL(),true))
    local root=doc.content
    later(function()
        log('version',CS.UnityEngine.Application.version)
        local stage=CS.FairyGUI.Stage.inst
        local cover=root:GetChildById('cover')
        local edit=assert(App.menu:GetSubMenu('edit'))
        local function snapshot(step)
            local items={}
            for j=0,root.numChildren-1 do
                local o=root:GetChildAt(j)
                local id=o.id
                if id~='base' and id~='cover' and id~='other' then id='new' end
                items[#items+1]=id..':'..tostring(o.locked)..':'..string.format('%g,%g',o.width,o.height)
            end
            log(step,table.concat(items,';'),doc.isModified,doc.history:CanUndo())
        end
        local steps={'copy','paste','undo-paste','cut','undo-cut','delete','undo-delete'}
        local function advance(i)
            local key=steps[i]
            if not key then log('PASS') CS.UnityEngine.Application.Quit() return end
            local undo=key:sub(1,5)=='undo-'
            if undo then
                assert(doc.history:CanUndo() and doc.history:Undo(),key)
            else
                if key~='paste' then
                    doc:UnselectAll()
                    local lower=assert(root:GetChildById('base'))
                    local upper=assert(root:GetChildById('cover'))
                    upper.locked=true
                    doc:SelectObject(lower,false,false)
                    doc:SelectObject(upper,false,false)
                    local sel=doc:GetSelection()
                    assert(sel.Count==2 and sel[0].id=='base' and sel[1].id=='cover' and upper.locked)
                    assert(not doc.isModified and not doc.history:CanUndo(),'unclean baseline')
                    snapshot('before-'..key)
                end
                doc:UpdateEditMenu(edit)
                edit:Invoke(key)
            end
            local function settle(remaining)
                later(function()
                    if not undo and key~='copy' and not doc.history:CanUndo() and remaining>0 then
                        settle(remaining-1)
                        return
                    end
                    snapshot(key)
                    advance(i+1)
                end)
            end
            settle(12)
        end
        advance(1)
    end)
end)
