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
        local triples={
            {'left','base','other','cover'},
            {'center','base','other','cover'},
            {'right','base','other','cover'},
            {'top','base','other','cover'},
            {'middle','base','other','cover'},
            {'bottom','base','other','cover'},
            {'center','cover','other','base'},
            {'middle','cover','other','base'},
            {'moveTop','other','base','floor'},
            {'moveUp','other','base','floor'},
            {'moveBottom','other','base','floor'},
            {'moveDown','other','base','floor'},
            {'moveUp','high','base','other'},
            {'moveDown','high','base','other'},
            {'moveUp','floor','base','gap'},
            {'moveDown','floor','base','gap'}
        }
        local function advance(i)
            local action, label, ids
            if TRIPLE then
                local case=triples[i]
                if case then
                    action=case[1]
                    label=case[2]..'-'..action
                    ids={case[2],case[3],case[4]}
                end
            else
                action=actions[i]
                label=action
                ids=REVERSE and {'cover','base'} or {'base','cover'}
            end
            if not action then log('PASS') CS.UnityEngine.Application.Quit() return end
            doc:UnselectAll()
            local upper=assert(root:GetChildById('cover'))
            upper.locked=not PLAIN
            for _,id in ipairs(ids) do doc:SelectObject(assert(root:GetChildById(id)),false,false) end
            local function checkSelection()
                local sel=doc:GetSelection()
                assert(sel.Count==#ids and upper.locked==(not PLAIN),label)
                for j,id in ipairs(ids) do assert(sel[j-1].id==id,label) end
            end
            checkSelection()
            assert(not doc.isModified and not doc.history:CanUndo(),'unclean baseline')
            snapshot('before-'..label)
            local function settle(retries)
                later(function()
                    if not doc.history:CanUndo() and retries>0 then settle(retries-1) return end
                    snapshot(label)
                    if doc.history:CanUndo() then
                        assert(doc.history:Undo(),label..' undo failed')
                    else
                        assert(TRIPLE and not doc.isModified,label..' undo missing')
                    end
                    later(function() snapshot('after-'..label) advance(i+1) end)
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
                    assert(not item.grayed and doc:GetSelection().Count==#ids)
                    if TRIPLE then
                        checkSelection()
                        log('menu',label,item.grayed,#ids,table.unpack(ids))
                    end
                    item.displayObject:BubbleEvent('onClick',mouseEvent(item:LocalToGlobal(CS.UnityEngine.Vector2(8,8)),0))
                    settle(5)
                end)
            end)
        end
        advance(1)
    end)
end)
