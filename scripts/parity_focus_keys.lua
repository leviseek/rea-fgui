-- Diagnostic only: event modifiers and the engine's live modifier state can differ.
local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.4):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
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
    local root=doc.content
    local stage=CS.FairyGUI.Stage.inst
    local function report(step)
        local ids={}
        local sel=doc:GetSelection()
        for i=0,sel.Count-1 do ids[#ids+1]=sel[i].id end
        log(step,sel.Count,sel.Count==0 and '-' or table.concat(ids,','),doc.isModified)
    end
    local function press(target,shift)
        local ev=CS.FairyGUI.InputEvent()
        local t=ev:GetType()
        local flags=CS.System.Reflection.BindingFlags.__CastFrom(36)
        local function put(name,value)
            local field=assert(t:GetField('<'..name..'>k__BackingField',flags),name)
            field:SetValue(ev,value)
        end
        put('keyCode',CS.UnityEngine.KeyCode.A)
        put('modifiers',CS.UnityEngine.EventModifiers.__CastFrom(shift and 3 or 2))
        assert(stage.focus==target)
        log('key',ev.keyCode,ev.modifiers,ev.ctrl,ev.shift)
        if not ev.ctrl or ev.shift~=shift then
            log('unavailable','live-modifiers')
            return
        end
        target:BubbleEvent('onKeyDown',ev)
    end
    later(function()
        log('version',CS.UnityEngine.Application.version)
        doc:UnselectAll()
        doc:SelectObject(root:GetChildAt(0),false,false)
        later(function()
            local target=App.docView.displayObject
            stage.focus=target
            report('document')
            press(target,false)
            press(target,true)
            local combo=assert(find(App.inspectorView,0))
            local edit=assert(combo:GetChild('title'):GetChild('title'))
            edit:RequestFocus()
            later(function()
                local input=edit.inputTextField
                assert(stage.focus==input and input.text=='first')
                input:SetSelection(1,0)
                report('input')
                log('range',input.selectionBeginIndex,input.selectionEndIndex)
                press(input,false)
                press(input,true)
                log('END')
                CS.UnityEngine.Application.Quit()
            end)
        end)
    end)
end)
