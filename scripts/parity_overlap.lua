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
    local root=doc.content
    later(function()
        log('version',CS.UnityEngine.Application.version)
        local stage=CS.FairyGUI.Stage.inst
        local cover=assert(root:GetChildById('cover'))
        local cases={
            {'lower',20,30,false}, {'upper',55,35,false},
            {'locked',55,35,true}, {'only',95,35,true},
            {'restored',55,35,false},
        }
        local function measure(i)
            local c=cases[i]
            if not c then
                log('PASS')
                CS.UnityEngine.Application.Quit()
                return
            end
            doc:UnselectAll()
            cover.locked=c[4]
            later(function()
                assert(cover.locked==c[4] and doc:GetSelection().Count==0)
                local pos=root.displayObject:LocalToGlobal(CS.UnityEngine.Vector2(c[2],c[3]))
                local node=assert(stage:HitTest(pos,true),'empty stage')
                local owner='-'
                -- The deepest display object can be a shape inside its editor container.
                while node and node~=root.displayObject do
                    for j=0,root.numChildren-1 do
                        local child=root:GetChildAt(j)
                        if child.displayObject==node then owner=child.id end
                    end
                    node=node.parent
                end
                log('hit',c[1],c[2],c[3],cover.locked,owner)
                measure(i+1)
            end)
        end
        measure(1)
    end)
end)
