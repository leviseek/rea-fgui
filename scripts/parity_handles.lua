local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.85):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
    end)
end
later(function()
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    local doc=assert(App.docView:OpenDocument(assert(pkg:FindItemByName('ImagePropsPanel')):GetURL(),true))
    later(function()
        local color=assert(doc.content:GetChildById('n71'))
        log('version',CS.UnityEngine.Application.version,doc.docURL,color.id)
        local seen={}
        local function sample(phase)
            log(phase,doc:GetSelection().Count,doc.isModified,color.x,color.y,color.width,color.height)
            local function visit(o,depth)
                if depth>20 or not o.visible then return end
                if o.width>0 and o.width<=22 and o.height>0 and o.height<=22 then
                    local key=table.concat({o.parent.name,o.name,o.x,o.y,o.width,o.height},'|')
                    if phase=='before' then seen[key]=true
                    elseif not seen[key] then log('added',o.parent.name,o.name,o.x,o.y,o.width,o.height,o.touchable) end
                end
                for i=0,(o.numChildren or 0)-1 do visit(o:GetChildAt(i),depth+1) end
            end
            visit(App.docView,0)
        end
        sample('before')
        doc:SelectObject(color,false,false)
        later(function()
            sample('selected')
            assert(doc:GetSelection().Count==1 and not doc.isModified)
            log('PASS')
            CS.UnityEngine.Application.Quit()
        end)
    end)
end)
