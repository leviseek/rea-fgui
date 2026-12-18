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
        local cover=root:GetChildById('cover')
        local cases=MENUS and {
            {'blank',175,25,false,{'other'}},
            {'single',20,30,false,{'other'}},
            {'multi',20,30,false,{'base','other'}},
            {'locked-only',95,35,true,{'other'}},
            {'mixed',20,30,true,{'base','cover'}},
            {'through',55,35,true,{'other'}},
            {'copied',20,30,true,{'base'}},
            {'copied-empty',175,25,true,{'other'}},
            {'copied-mixed',20,30,true,{'base','cover'}},
        } or GROUPS and {
            {'left',30,35,0,{'other'}},
            {'right',85,35,1,{'other'}},
            {'selected',85,35,1,{'pair'}},
            {'multi',85,35,1,{'pair','other'}},
            {'reverse',30,35,1,{'other','pair'}},
            {'outside',30,35,1,{'other','third'}},
            {'sibling',135,85,1,{'pair','other'}},
            {'blank',175,25,1,{'pair','other'}},
        } or {
            {'lower',20,30,0,false}, {'upper',55,35,0,false},
            {'locked',55,35,0,true}, {'only',95,35,0,true},
            {'right',55,35,1,true}, {'right-only',95,35,1,true},
            {'restored',55,35,0,false},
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
            local button=MENUS and 1 or c[4]
            local locked=c[5]
            if MENUS then locked=c[4] end
            if not GROUPS then cover.locked=locked end
            doc:UnselectAll()
            local initial=(GROUPS or MENUS) and c[5] or {'other'}
            for _,id in ipairs(initial) do
                doc:SelectObject(assert(root:GetChildById(id)),false,false)
            end
            if MENUS and c[1]=='copied' then doc:CopySelection() end
            later(function()
                local before=selected()
                assert(before==table.concat(initial,','))
                assert(GROUPS or cover.locked==locked)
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
                local ev=mouseEvent(pos,button)
                assert(not ev.ctrl and not ev.shift and not ev.alt,'unexpected modifier')
                assert(not App.groot.hasAnyPopup,'popup still open')
                hit:BubbleEvent('onTouchBegin',ev)
                local down=selected()
                hit:BubbleEvent('onTouchEnd',ev)
                hit:BubbleEvent(button==0 and 'onClick' or 'onRightClick',ev)
                later(function()
                    if MENUS then
                        assert(App.groot.hasAnyPopup and not doc.isModified)
                        local popup=App.groot:GetChildAt(App.groot.numChildren-1)
                        local list=assert(popup:GetChild('list'))
                        local state={}
                        for _,key in ipairs({'cut','copy','paste','delete','selectAll','unselectAll'}) do
                            local command=assert(list:GetChild(key),key)
                            state[#state+1]=command.grayed and '0' or '1'
                        end
                        log('menu',c[1],before,selected(),table.concat(state))
                    else
                        log(GROUPS and 'group' or 'click',c[1],c[2],c[3],
                            GROUPS and before or c[5],ev.button,owner,down,selected(),
                            App.groot.hasAnyPopup,doc.isModified)
                    end
                    App.groot:HidePopup()
                    measure(i+1)
                end)
            end)
        end
        measure(1)
    end)
end)
