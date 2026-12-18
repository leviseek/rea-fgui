-- InputEvent exposes public getters but not setters in the Lua bindings.
-- Copy through a typed array so XLua does not box Single coordinates as Double.
local function mouseEvent(pos,button)
    local ev=CS.FairyGUI.InputEvent()
    -- Instance | Public | NonPublic; setters are internal in 6.1.4.
    local flags=CS.System.Reflection.BindingFlags
    local props=ev:GetType():GetProperties(flags.__CastFrom(52))
    local values={x=pos.x,y=pos.y,button=button,clickCount=1}
    for i=0,props.Length-1 do
        local p=props[i]
        if values[p.Name]~=nil then
            local typed=CS.System.Array.CreateInstance(p.PropertyType,1)
            typed[0]=values[p.Name]
            local args=CS.System.Array.CreateInstance(typeof(CS.System.Object),1)
            CS.System.Array.Copy(typed,0,args,0,1)
            local setter=assert(p:GetSetMethod(true),p.Name)
            setter:Invoke(ev,flags.__CastFrom(0),nil,args,nil)
        end
    end
    assert(ev.x==pos.x and ev.y==pos.y and ev.button==button and ev.clickCount==1,'wrong event values')
    return ev
end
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
        local cover=assert(root:GetChildById('cover'))
        local cases={
            {'lower',20,30,false,0}, {'upper',55,35,false,0},
            {'locked',55,35,true,0}, {'only',95,35,true,0},
            {'right',55,35,true,1}, {'right-only',95,35,true,1},
            {'restored',55,35,false,0},
        }
        local function selected()
            local list=doc:GetSelection()
            local ids={}
            for j=0,list.Count-1 do ids[#ids+1]=list[j].id end
            return #ids==0 and '-' or table.concat(ids,',')
        end
        local function measure(i)
            local c=cases[i]
            if not c then log('PASS') CS.UnityEngine.Application.Quit() return end
            cover.locked=c[4]
            doc:UnselectAll()
            doc:SelectObject(assert(root:GetChildById('other')),false,false)
            later(function()
                assert(cover.locked==c[4] and selected()=='other')
                local pos=root.displayObject:LocalToGlobal(CS.UnityEngine.Vector2(c[2],c[3]))
                local hit=assert(stage:HitTest(pos,true),'empty stage')
                local node,owner=hit,'-'
                while node and node~=root.displayObject do
                    for j=0,root.numChildren-1 do
                        local child=root:GetChildAt(j)
                        if child.displayObject==node then owner=child.id end
                    end
                    node=node.parent
                end
                local ev=mouseEvent(pos,c[5])
                assert(not ev.ctrl and not ev.shift and not ev.alt,'unexpected modifier')
                assert(not App.groot.hasAnyPopup,'popup still open')
                hit:BubbleEvent('onTouchBegin',ev)
                local down=selected()
                hit:BubbleEvent('onTouchEnd',ev)
                hit:BubbleEvent(c[5]==0 and 'onClick' or 'onRightClick',ev)
                later(function()
                    log('click',c[1],c[2],c[3],c[4],ev.button,owner,down,selected(),
                        App.groot.hasAnyPopup,doc.isModified)
                    App.groot:HidePopup()
                    measure(i+1)
                end)
            end)
        end
        measure(1)
    end)
end)
