local probeURL
local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.45):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then
            log('error',err)
            -- Save only this probe's synthetic document if an assertion failed.
            pcall(function()
                local d=App.docView.activeDoc
                if d and d.isModified and d.docURL==probeURL then d:Save() end
            end)
            CS.UnityEngine.Application.Quit()
        end
    end)
end
local function find(panel,depth)
    if depth>10 then return end
    local ok,count=pcall(function() return panel.numChildren end)
    if not ok or not count then return end
    if panel:GetChild('name') and panel:GetChild('x') and panel:GetChild('width') then return panel:GetChild('name') end
    for i=0,count-1 do
        local child=panel:GetChildAt(i)
        local target=find(child,depth+1)
        if target then return target end
    end
end
later(function()
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    local doc=assert(App.docView:OpenDocument(assert(pkg:FindItemByName('ImagePropsPanel')):GetURL(),true))
    probeURL=doc.docURL
    local root=doc.content
    local function snapshot(step)
        local sel=doc:GetSelection()
        local ids={}
        for i=0,sel.Count-1 do ids[#ids+1]=sel[i].id end
        log(step,table.concat(ids,','),root:GetChildAt(0).name,root:GetChildAt(1).name,root:GetChildAt(2).name,doc.isModified)
    end
    log('version',CS.UnityEngine.Application.version)
    local function submit(order,pattern,step,done)
        doc:UnselectAll()
        for _,id in ipairs(order) do doc:SelectObject(assert(root:GetChildById(id)),false,false) end
        later(function()
            snapshot('before'..step)
            local combo=assert(find(App.inspectorView,0),'missing name control')
            assert(combo.visible and combo:GetType().Name=='GComboBox')
            combo:GetChild('title').text=pattern
            combo:DispatchEvent('onChanged')
            later(function()
                snapshot('after'..step)
                assert(doc.isModified)
                done()
            end)
        end)
    end
    later(function()
        submit({'n3','n1','n2'},'a#',1,function()
            doc.history:Undo()
            later(function()
                snapshot('undo')
                submit({'n2','n1','n3'},'item_#',2,function()
                    doc:Save()
                    later(function()
                        snapshot('saved')
                        log('PASS')
                        CS.UnityEngine.Application.Quit()
                    end)
                end)
            end)
        end)
    end)
end)
