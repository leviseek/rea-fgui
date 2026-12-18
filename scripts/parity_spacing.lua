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
        local buttons={width='n39',height='n40',columns='n96',rows='n41'}
        local function snapshot(step)
            local items={}
            for j=0,root.numChildren-1 do
                local o=root:GetChildAt(j)
                items[#items+1]=string.format('%s:%g,%g:%g,%g',o.id,o.x,o.y,o.width,o.height)
            end
            if BOUNDS then
                local ids={}
                local sel=doc:GetSelection()
                for j=0,sel.Count-1 do ids[#ids+1]=sel[j].id end
                log(step,table.concat(items,';'),doc.isModified,doc.history:CanUndo(),table.concat(ids))
            else
                log(step,table.concat(items,';'),doc.isModified,doc.history:CanUndo())
            end
        end
        local actions={'width','height','columns','rows'}
        local orders={'cadb','dbac'}
        if BOUNDS then
            actions={'width','height'}
            orders={'cadb','dbac','cdba','dacb','cb','da','cadb'}
        end
        local swaps={'ac','ca','cad','dac','acd','cadb','dbac','a'}
        local function advance(i)
            local order=orders[math.floor((i-1)/#actions)+1]
            local action=actions[(i-1)%#actions+1]
            if not order and BOUNDS then
                order=swaps[i-#orders*#actions]
                action='exchange'
            end
            if not order then log('PASS') CS.UnityEngine.Application.Quit() return end
            local label=order..'-'..action
            if BOUNDS and (i==13 or i==14) then label='repeat-'..label end
            doc:UnselectAll()
            for id in order:gmatch('.') do doc:SelectObject(assert(root:GetChildById(id)),false,false) end
            local sel=doc:GetSelection()
            assert(sel.Count==#order and not doc.isModified and not doc.history:CanUndo(),label)
            for j=1,#order do assert(sel[j-1].id==order:sub(j,j),label) end
            snapshot('before-'..label)
            local function settle(retries)
                later(function()
                    if not doc.history:CanUndo() and retries>0 then settle(retries-1) return end
                    snapshot(label)
                    if doc.history:CanUndo() then assert(doc.history:Undo(),label)
                    else assert(action=='exchange' and #order~=2,label) end
                    later(function() snapshot('after-'..label) advance(i+1) end)
                end)
            end
            later(function()
                if action=='exchange' then
                    sel[0].displayObject:BubbleEvent('onRightClick')
                    later(function()
                        local popup=App.groot:GetChildAt(App.groot.numChildren-1)
                        local list=assert(popup:GetChild('list'))
                        local names={}
                        for j=0,list.numChildren-1 do
                            local item=list:GetChildAt(j)
                            if item.visible then names[#names+1]=item.name end
                        end
                        local cmd=assert(list:GetChild('exchangePos'))
                        log('menu',order,cmd.grayed,table.concat(names,','))
                        if not cmd.grayed then App.docFactory.contextMenu:Invoke('exchangePos') end
                        App.groot:HidePopup()
                        settle(3)
                    end)
                    return
                end
                local btn=assert(bar:GetChild(buttons[action]))
                assert(btn.visible and not btn.grayed,label)
                btn.displayObject:BubbleEvent('onClick',mouseEvent(btn:LocalToGlobal(CS.UnityEngine.Vector2(10,10)),0))
                if action=='width' or action=='height' then settle(5) return end
                later(function()
                    local box=App.groot:GetChildAt(App.groot.numChildren-1)
                    assert(box.resourceURL=='ui://2pshu6oiau3n5i',label)
                    local input=assert(box:GetChild(action=='rows' and 'lineSpacing' or 'columnSpacing'))
                    local initial=input.text
                    if order=='dbac' then
                        input.text='7'
                    end
                    log('dialog',label,initial,input.text,doc.isModified,doc.history:CanUndo())
                    local ok=assert(box:GetChild('ok'))
                    ok.displayObject:BubbleEvent('onClick',mouseEvent(ok:LocalToGlobal(CS.UnityEngine.Vector2(10,10)),0))
                    settle(5)
                end)
            end)
        end
        advance(1)
    end)
end)
