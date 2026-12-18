-- Loaded only in a fresh copy by gpui_parity_documents.py.
local File=CS.System.IO.File
local root=App.groot
local view=App.docView
local dir=OUTPUT:match('^(.*/)')
local file=dir..'assets/Builder/inspectors/ImagePropsPanel.xml'
local url
local function finish()
    local doc=url and view:FindDocument(url)
    if doc then doc:SetModified(false) end
    CS.UnityEngine.Application.Quit()
end
local function later(delay,fn)
    CS.FairyGUI.GTween.DelayedCall(delay):OnComplete(function()
        local ok,e=pcall(fn)
        if not ok then log('error',e) finish() end
    end)
end
local function wait(name,fn,tries)
    if File.Exists(dir..name) then fn() return end
    assert(tries>0,'timeout: '..name)
    later(0.1,function() wait(name,fn,tries-1) end)
end
local function state(stage)
    local doc=view:FindDocument(url)
    local obj=doc and doc.content:GetChildById('n71')
    local disk=assert(File.ReadAllText(file):match('<text id="n71"[^>]*'))
    log(stage,doc~=nil,doc and doc.isModified,obj and obj.text,obj and obj.x,
        disk:match('text="(.-)"'),disk:match('xy="(.-)"'),root.numChildren,doc and doc.history:CanUndo())
end
local function done()
    log('PASS')
    finish()
end
local function save()
    state('before-save')
    App.menu:GetSubMenu('file'):Invoke('save')
    state('save')
    later(0.5,function()
        state('after-save')
        if ROLE=='A' then
            File.WriteAllText(dir..'saved','A')
            wait('finished',done,140)
        else
            local doc=view:FindDocument(url)
            if MODE=='undo' then
                assert(doc and doc.history:CanUndo(),'move history missing')
                assert(doc.history:Undo(),'undo failed')
                state('after-undo')
                later(0.45,function()
                    state('settled')
                    doc:SetModified(false)
                    view:CloseDocument(doc)
                    assert(view:OpenDocument(url,true) or view:FindDocument(url))
                    later(0.45,function()
                        state('reopened')
                        File.WriteAllText(dir..'finished','B')
                        done()
                    end)
                end)
                return
            end
            if doc and doc.history:CanUndo() then
                log('undo',doc.history:Undo())
                state('after-undo')
            end
            File.WriteAllText(dir..'finished','B')
            done()
        end
    end)
end
local function act(doc)
    state('dirty')
    if ROLE=='B' then
        File.WriteAllText(dir..'ready','B')
        wait('saved',function() later(3,save) end,140)
    elseif ROLE=='A' then
        wait('ready',save,140)
    elseif MODE=='revert' then
        local menu=App.menu:GetSubMenu('file')
        local item=assert(menu.list:GetChild('discardChanges'))
        log('menu',item.name,item.title,item.grayed)
        menu:Invoke(item.name)
        state('invoked')
        later(1,function() state('after-revert') done() end)
    else
        view:QueryToCloseDocument(doc)
        later(0.4,function()
            local panel=root:GetChildAt(root.numChildren-1):GetChildAt(0)
            local button=assert(panel:GetChild(MODE))
            log('prompt',panel:GetChild('n6').text,panel:GetChild('list'):GetChildAt(0).text,button.name,button.title)
            assert(button.visible and not button.grayed)
            button.onClick:Call()
            later(0.6,function() state('after-close') done() end)
        end)
    end
end
later(1.6,function()
    log('start',CS.UnityEngine.Application.version,MODE,ROLE,CS.System.Diagnostics.Process.GetCurrentProcess().Id)
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    url=assert(pkg:FindItemByName('ImagePropsPanel')):GetURL()
    local doc=view:OpenDocument(url,true) or assert(view:FindDocument(url))
    later(0.7,function()
        assert(root.numChildren==1 and view.activeDoc.docURL==url)
        state('open')
        local obj=assert(doc.content:GetChildById('n71'))
        if MODE=='undo' or (ROLE=='A' and MODE=='split') then
            doc:SelectObject(obj,false,false)
            doc:MoveSelection(ROLE=='A' and 10 or 20,0)
        else
            obj:SetProperty('text','edit-'..ROLE)
        end
        doc:SetModified(true)
        later(0.35,function() act(doc) end)
    end)
end)
