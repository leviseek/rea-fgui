local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.22):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
    end)
end
later(function()
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    local firstTab
    if BATCH_ACTION=='closeRight' then
        firstTab=assert(App.docView:OpenDocument(assert(pkg:FindItemByName('GraphPropsPanel')):GetURL(),true))
    end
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
        local function diskState()
            local xml=CS.System.IO.File.ReadAllText(SAVE_PANEL)
            local disk={}
            for j=0,root.numChildren-1 do
                local id=root:GetChildAt(j).id
                local node=assert(xml:match('<%w+ [^>]-id="'..id..'"[^>]*'))
                disk[#disk+1]=id..':'..assert(node:match('xy="(.-)"'))..':'..assert(node:match('size="(.-)"'))
            end
            return table.concat(disk,';')
        end
        local function snapshot(step)
            local items={}
            for j=0,root.numChildren-1 do
                local o=root:GetChildAt(j)
                items[#items+1]=string.format('%s:%g,%g:%g,%g',o.id,o.x,o.y,o.width,o.height)
            end
            if BOUNDS or HISTORY then
                local ids={}
                local sel=doc:GetSelection()
                for j=0,sel.Count-1 do ids[#ids+1]=sel[j].id end
                if HISTORY then
                    local record=table.concat(items,';')
                    if SAVEPOINT then record=record..'|'..diskState() end
                    log(step,record,doc.isModified,doc.history:CanUndo(),doc.history:CanRedo(),
                        #ids>0 and table.concat(ids) or '-',doc.openedGroup and doc.openedGroup.id or '-')
                    return
                end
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
        if FOLLOW_UP then
            orders={'cadb','cdba'}
            swaps={'ca','dac','cadb','dbac'}
        end
        local function clickSize(action)
            local btn=assert(bar:GetChild(buttons[action]))
            assert(btn.visible and not btn.grayed,action)
            btn.displayObject:BubbleEvent('onClick',mouseEvent(btn:LocalToGlobal(CS.UnityEngine.Vector2(10,10)),0))
        end
        if HISTORY then
            local steps={
                'pick-cab','width','pick-b','undo','pick-a','redo',
                'pick-bc','height','open','pick-xyz','width','pick-y','undo','redo',
                'close','pick-c','undo','undo','undo','redo','redo','redo',
                'undo','undo','undo',
            }
            for _,pick in ipairs({'a','b','c','ab','bc','g'}) do
                for _,step in ipairs({'pick-cab','width','pick-'..pick,'undo'}) do
                    steps[#steps+1]=step
                end
            end
            if NESTED then steps=NESTED end
            local function batchClose()
                local view=App.docView
                local function open(name)
                    return assert(view:OpenDocument(assert(pkg:FindItemByName(name)):GetURL(),true))
                end
                local edited=open('TextPropsPanel')
                local clean=firstTab or open('GraphPropsPanel')
                local urls={doc.docURL,edited.docURL,clean.docURL}
                local function find(o,name,depth)
                    if o.name==name then return o end
                    if depth==0 then return end
                    for j=0,(o.numChildren or 0)-1 do
                        local child=find(o:GetChildAt(j),name,depth-1)
                        if child then return child end
                    end
                end
                later(function()
                    for j=0,edited.content.numChildren-1 do
                        local obj=edited.content:GetChildAt(j)
                        if obj:GetType().Name=='FTextField' and obj.text~='' then
                            obj:SetProperty('text','batch-edited')
                            edited:SetModified(true)
                            break
                        end
                    end
                    assert(doc.isModified and edited.isModified and not clean.isModified)
                    local function answer(names,click)
                        local dir=OUTPUT:match('^(.*/)')
                        local file=CS.System.IO.File
                        file.WriteAllText(dir..'ready','ready')
                        local function proceed(n)
                            if not file.Exists(dir..'go') then
                                assert(n>0)
                                later(function() proceed(n-1) end)
                                return
                            end
                            click()
                            later(function() later(function()
                                local states={}
                                for j,url in ipairs(urls) do
                                    local tab=view:FindDocument(url)
                                    states[j]=tab and (tab.isModified and 'dirty' or 'clean') or 'closed'
                                end
                                log('list',names,table.concat(states,','))
                                if BATCH_BUTTON=='btnCancel' then
                                    doc:SetModified(false)
                                    edited:SetModified(false)
                                end
                                log('PASS')
                                CS.UnityEngine.Application.Quit()
                            end) end)
                        end
                        proceed(40)
                    end
                    if BATCH_ACTION=='saveAll' then
                        local menu=App.menu:GetSubMenu('file')
                        assert(not menu.list:GetChild('saveAll').grayed)
                        answer('-',function() menu:Invoke('saveAll') end)
                        return
                    end
                    assert(find(view,urls[3],8)).displayObject:BubbleEvent('onRightClick')
                    later(function()
                        local menu=App.groot:GetChildAt(App.groot.numChildren-1)
                        local command=assert(find(menu,BATCH_ACTION,4))
                        assert(not command.grayed)
                        command.parent.onClickItem:Call(command)
                        later(function()
                            local panel=App.groot:GetChildAt(App.groot.numChildren-1):GetChildAt(0)
                            local list=assert(panel:GetChild('list'))
                            local names={}
                            for j=0,list.numChildren-1 do names[#names+1]=list:GetChildAt(j).text end
                            local button=assert(panel:GetChild(BATCH_BUTTON))
                            assert(button.visible and not button.grayed)
                            answer(table.concat(names,','),function() button.onClick:Call() end)
                        end)
                    end)
                end)
            end
            local function queryClose()
                local view=App.docView
                local url=doc.docURL
                local function readBytes()
                    local f=assert(io.open(SAVE_PANEL,'rb'))
                    local bytes=f:read('*a')
                    f:close()
                    return bytes
                end
                local before=readBytes()
                local function unchanged() return before==readBytes() end
                local dirty=doc.isModified
                view:QueryToCloseDocument(doc)
                later(function()
                    local active=view:FindDocument(url)
                    local function finish()
                        local tab=view:FindDocument(url)
                        log('closed-check',CLOSE_POINT,dirty,active~=nil,tab~=nil,unchanged())
                        if tab then tab:SetModified(false) end
                        log('PASS')
                        CS.UnityEngine.Application.Quit()
                    end
                    if not active then finish() return end
                    local top=App.groot:GetChildAt(App.groot.numChildren-1)
                    local panel=assert(top:GetChildAt(0))
                    if CLOSE_CHOICE then
                        local button=assert(panel:GetChild(CLOSE_CHOICE))
                        assert(button.visible and not button.grayed and dirty and unchanged())
                        log('prompt',panel:GetChild('n6').text,panel:GetChild('list'):GetChildAt(0).text,button.name,button.title)
                        local dir=OUTPUT:match('^(.*/)')
                        local file=CS.System.IO.File
                        file.WriteAllText(dir..'ready','ready')
                        local function choose(tries)
                            if not file.Exists(dir..'go') then
                                assert(tries>0,'missing pre-click snapshot')
                                later(function() choose(tries-1) end)
                                return
                            end
                            assert(unchanged())
                            button.onClick:Call()
                            later(function()
                                later(function()
                                    assert(top.parent~=App.groot and not view:FindDocument(url),'tab still open')
                                    log('choice',CLOSE_POINT,CLOSE_CHOICE,unchanged(),'closed')
                                    log('PASS')
                                    CS.UnityEngine.Application.Quit()
                                end)
                            end)
                        end
                        choose(40)
                        return
                    end
                    local cancel=assert(panel:GetChild('btnCancel'))
                    assert(cancel.visible and not cancel.grayed and panel:GetChild('btnYes').visible and panel:GetChild('btnNo').visible)
                    log('prompt',panel:GetChild('n6').text,panel:GetChild('list'):GetChildAt(0).text,cancel.title,unchanged())
                    cancel.onClick:Call()
                    later(function()
                        assert(top.parent~=App.groot and view:FindDocument(url)==doc and doc.isModified==dirty)
                        finish()
                    end)
                end)
            end
            local function run(i)
                local action=steps[i]
                if not action then
                    if BATCH_BUTTON then batchClose() return end
                    if CLOSE_POINT then queryClose() return end
                    -- Flush the isolated copy only after the last recorded checkpoint.
                    if SAVEPOINT and doc.isModified then doc:Save() end
                    log('PASS')
                    CS.UnityEngine.Application.Quit()
                    return
                end
                local order=action:match('^pick%-(.+)$')
                if order then
                    doc:UnselectAll()
                    for id in order:gmatch('.') do doc:SelectObject(assert(root:GetChildById(id)),false,false) end
                elseif action=='open' or action:match('^open%-') then
                    doc:OpenGroup(assert(root:GetChildById(action:match('^open%-(.+)$') or 'g')))
                elseif action=='wait' then
                    CS.FairyGUI.GTween.DelayedCall(1):OnComplete(function()
                        later(function() snapshot(i..'-wait') run(i+1) end)
                    end)
                    return
                elseif action=='save' then
                    assert(SAVE_PANEL and doc.isModified)
                    doc:Save()
                elseif action=='reopen' then
                    assert(SAVE_PANEL and not doc.isModified)
                    local view=App.docView
                    local url=doc.docURL
                    view:CloseDocument(doc)
                    later(function()
                        assert(not view:FindDocument(url),'document still open')
                        doc=assert(view:OpenDocument(url,true))
                        root=doc.content
                        later(function() snapshot(i..'-reopen') run(i+1) end)
                    end)
                    return
                elseif action=='close' then doc:CloseGroup(1)
                elseif action=='undo' then assert(doc.history:Undo(),i)
                elseif action=='redo' then assert(doc.history:Redo(),i)
                else clickSize(action) end
                local function nextStep()
                    if action=='close' and not NESTED then assert(not doc.openedGroup,'group still open') end
                    snapshot(i..'-'..action)
                    if action=='save' and not SAVEPOINT then log('disk',diskState()) end
                    run(i+1)
                end
                if buttons[action] then later(function() later(nextStep) end) else later(nextStep) end
            end
            run(1)
            return
        end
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
                    later(function()
                        snapshot('after-'..label)
                        if not FOLLOW_UP then advance(i+1) return end
                        assert(doc.history:Redo(),label)
                        later(function()
                            snapshot('redo-'..label)
                            assert(doc.history:Undo(),label)
                            later(function()
                                snapshot('undo2-'..label)
                                clickSize(action=='width' and 'height' or 'width')
                                local function finish(tries)
                                    later(function()
                                        if not doc.history:CanUndo() and tries>0 then finish(tries-1) return end
                                        snapshot('next-'..label)
                                        assert(doc.history:Undo(),label)
                                        later(function() snapshot('end-'..label) advance(i+1) end)
                                    end)
                                end
                                finish(5)
                            end)
                        end)
                    end)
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
                clickSize(action)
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
