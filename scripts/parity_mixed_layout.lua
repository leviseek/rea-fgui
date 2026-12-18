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
        local cover=root:GetChildById('cover')
        local function findToolbar(o,depth)
            if o.name=='alignToolbar' then return o end
            if depth<10 then
                for j=0,(o.numChildren or 0)-1 do
                    local bar=findToolbar(o:GetChildAt(j),depth+1)
                    if bar then return bar end
                end
            end
        end
        local bar=assert(findToolbar(App.groot,0))
        local buttons={left='n33',center='n34',right='n35',top='n36',middle='n37',bottom='n38'}
        local function snapshot(step)
            local items={}
            for j=0,root.numChildren-1 do
                local o=root:GetChildAt(j)
                items[#items+1]=string.format('%s:%g,%g:%s',o.id,o.x,o.y,tostring(o.locked))
            end
            log(step,table.concat(items,';'),doc.isModified,doc.history:CanUndo())
        end
        local actions={'move','left','center','right','top','middle','bottom','moveTop','moveUp','moveBottom','moveDown'}
        local function advance(i)
            local action=actions[i]
            if not action then log('PASS') CS.UnityEngine.Application.Quit() return end
            doc:UnselectAll()
            local base=assert(root:GetChildById('base'))
            local upper=assert(root:GetChildById('cover'))
            upper.locked=not PLAIN
            local first,second=base,upper
            if REVERSE then first,second=upper,base end
            doc:SelectObject(first,false,false)
            doc:SelectObject(second,false,false)
            local sel=doc:GetSelection()
            assert(sel.Count==2 and sel[0].id==first.id and sel[1].id==second.id and upper.locked==(not PLAIN))
            assert(not doc.isModified and not doc.history:CanUndo(),'unclean baseline')
            snapshot('before-'..action)
            local function settle(retries)
                later(function()
                    if not doc.history:CanUndo() and retries>0 then settle(retries-1) return end
                    snapshot(action)
                    assert(doc.history:CanUndo() and doc.history:Undo(),action..' undo missing')
                    later(function() snapshot('after-'..action) advance(i+1) end)
                end)
            end
            later(function()
                if action=='move' then
                    doc:MoveSelection(7,3)
                    settle(5)
                    return
                end
                if buttons[action] then
                    local btn=assert(bar:GetChild(buttons[action]))
                    assert(btn.visible and not btn.grayed,action)
                    btn.displayObject:BubbleEvent('onClick',mouseEvent(btn:LocalToGlobal(CS.UnityEngine.Vector2(10,10)),0))
                    settle(5)
                    return
                end
                local pos=root.displayObject:LocalToGlobal(CS.UnityEngine.Vector2(20,30))
                local hit=assert(CS.FairyGUI.Stage.inst:HitTest(pos,true))
                local ev=mouseEvent(pos,1)
                assert(not ev.ctrl and not ev.shift and not ev.alt)
                hit:BubbleEvent('onTouchBegin',ev)
                hit:BubbleEvent('onTouchEnd',ev)
                hit:BubbleEvent('onRightClick',ev)
                later(function()
                    local list=assert(App.groot:GetChildAt(App.groot.numChildren-1):GetChild('list'))
                    local item=assert(list:GetChild(action),action)
                    assert(not item.grayed and doc:GetSelection().Count==2)
                    item.displayObject:BubbleEvent('onClick',mouseEvent(item:LocalToGlobal(CS.UnityEngine.Vector2(8,8)),0))
                    settle(5)
                end)
            end)
        end
        advance(1)
    end)
end)
