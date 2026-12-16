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
        local a=assert(doc.content:GetChildById(FIRST_ID))
        local b=assert(doc.content:GetChildById(SECOND_ID))
        local path=OUTPUT:match('^(.*/)')..'assets/Builder/inspectors/ImagePropsPanel.xml'
        local function sample(phase)
            local xml=CS.System.IO.File.ReadAllText(path)
            for _,obj in ipairs({a,b}) do
                local node=assert(xml:match('<%w+ [^>]-id="'..obj.id..'"[^>]*'))
                log(phase,obj.id,obj.x,obj.y,obj.width,obj.height,doc.isModified,doc:GetSelection().Count,node:match('xy="(.-)"'))
            end
        end
        log('version',CS.UnityEngine.Application.version,doc.docURL)
        doc:UnselectAll()
        doc:SelectObject(a,false,false)
        if FIRST_ID~='ctxgroup' then doc:SelectObject(b,false,false) end
        later(function()
            sample('before')
            assert(doc:GetSelection().Count==(FIRST_ID=='ctxgroup' and 1 or 2))
            b.displayObject:BubbleEvent('onRightClick')
            later(function()
                local list=assert(root:GetChildAt(root.numChildren-1):GetChild('list'))
                local cmd=assert(list:GetChild('createCom'))
                log('command',cmd.name,cmd.text,cmd.grayed,doc:GetSelection().Count)
                assert(not cmd.grayed)
                App.docFactory.contextMenu:Invoke('createCom')
                later(function()
                    local function dump(o,depth)
                        if not o or depth>7 then return end
                        local function value(fn)
                            local ok,r=pcall(fn)
                            if ok and r~=nil then return tostring(r):sub(1,80) end
                            return ''
                        end
                        local label=value(function() return o.text end)
                        local name=value(function() return o.name end)
                        if label~='' or depth<3 then log('node',depth,name,label,value(function()return o.visible end)) end
                        local count=tonumber(value(function()return o.numChildren end)) or 0
                        for j=0,math.min(count-1,45) do dump(o:GetChildAt(j),depth+1) end
                    end
                    log('dialog',root.numChildren,doc.isModified,doc:GetSelection().Count)
                    local top=root:GetChildAt(root.numChildren-1)
                    dump(top,0)
                    if CREATE_CONFIRMED then
                        local form=assert(top:GetChildAt(0))
                        local confirm=assert(form:GetChild('n6'))
                        assert(confirm.text=='创建')
                        local child=OUTPUT:match('^(.*/)')..'assets/Builder/inspectors/Component1.xml'
                        assert(not CS.System.IO.File.Exists(child))
                        local original=CS.System.IO.File.ReadAllText(path)
                        local function snapshot(phase)
                            local file=CS.System.IO.File
                            local xml=file.ReadAllText(path)
                            local instance=xml:match('<component [^>]-fileName="inspectors/Component1.xml"[^>]*') or '-'
                            log(phase,doc.isModified,doc:GetSelection().Count,xml==original,file.Exists(child),instance)
                            if FIRST_ID=='n73' or SECOND_ID=='n73' or SECOND_ID=='n74' then
                                log('parent',phase,(xml:gsub('%s+',' ')))
                            end
                            if file.Exists(child) then
                                log('child',phase,(file.ReadAllText(child):gsub('%s+',' ')))
                            end
                        end
                        confirm.onClick:Call()
                        later(function()
                            snapshot('created')
                            assert(doc.isModified)
                            doc:Save()
                            later(function()
                                snapshot('saved')
                                assert(not doc.isModified and CS.System.IO.File.Exists(child))
                                if not VERIFY_LAYOUT then
                                    log('PASS')
                                    CS.UnityEngine.Application.Quit()
                                    return
                                end
                                local item=assert(pkg:FindItemByName('Component1'))
                                local extracted=assert(App.docView:OpenDocument(item:GetURL(),true))
                                later(function()
                                    local left=assert(extracted.content:GetChildById('n73'))
                                    local right=assert(extracted.content:GetChildById('n74'))
                                    local function layout(phase)
                                        local xml=CS.System.IO.File.ReadAllText(child)
                                        local node=assert(xml:match('<component [^>]-id="n74"[^>]*'))
                                        log('layout',phase,left.x,left.width,right.x,right.width,right.x-left.x-left.width,extracted.isModified,node:match('xy="(.-)"'))
                                    end
                                    extracted:UnselectAll()
                                    extracted:SelectObject(left,false,false)
                                    layout('before')
                                    assert(left.width==47 and right.x==58)
                                    left:SetProperty('width',59)
                                    layout('immediate')
                                    extracted:SetModified(true)
                                    later(function()
                                        layout('widened')
                                        assert(left.width==59 and right.x==70,'linked resize mismatch')
                                        extracted:Save()
                                        later(function()
                                            layout('saved')
                                            log('PASS')
                                            CS.UnityEngine.Application.Quit()
                                        end)
                                    end)
                                end)
                            end)
                        end)
                        return
                    end
                    local function findCancel(o,depth)
                        if depth>7 then return end
                        local ok,label=pcall(function()return o.text end)
                        if ok and label=='取消' and o.name~='title' then return o end
                        local has,count=pcall(function()return o.numChildren end)
                        if has and count then
                            for i=0,count-1 do
                                local result=findCancel(o:GetChildAt(i),depth+1)
                                if result then return result end
                            end
                        end
                    end
                    local cancel=assert(findCancel(top,0),'no cancel button')
                    local count=root.numChildren
                    local original=CS.System.IO.File.ReadAllText(path)
                    log('cancel-target',cancel.name,cancel.text)
                    cancel.onClick:Call()
                    later(function()
                        sample('cancelled')
                        log('closed',root.numChildren,count,doc.isModified,doc:GetSelection().Count)
                        assert(root.numChildren<count and not doc.isModified and doc:GetSelection().Count==2)
                        assert(CS.System.IO.File.ReadAllText(path)==original)
                        log('PASS')
                        CS.UnityEngine.Application.Quit()
                    end)
                end)
            end)
        end)
    end)
end)
