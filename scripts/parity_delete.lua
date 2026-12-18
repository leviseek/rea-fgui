-- Only runs on a new isolated UI copy. Require the exact selected resource and dialog.
local root,lib=App.groot,App.libView
local function later(t,fn)
    CS.FairyGUI.GTween.DelayedCall(t):OnComplete(function()
        local ok,e=pcall(fn)
        if not ok then log('error',e) CS.UnityEngine.Application.Quit() end
    end)
end
later(1.6,function()
    log('start',CS.UnityEngine.Application.version,MODE,ROLE,CS.System.Diagnostics.Process.GetCurrentProcess().Id)
    local pkg=assert(App.project:GetPackageByName('Basic'))
    pkg:EnsureOpen()
    lib:Highlight(assert(pkg:GetItem('p06b7x')),true)
    later(0.75,function()
        local url=lib:GetSelectedResource():GetURL()
        assert(url=='ui://nk9ejx23p06b7x' and lib:GetSelectedResources(false).Count==1)
        local menu=lib.contextMenu
        local item=assert(menu.list:GetChild('delete'))
        log('command',url,item.title,item.grayed)
        assert(not item.grayed)
        menu:Invoke('delete')
        later(0.65,function()
            local panel=root:GetChildAt(root.numChildren-1):GetChildAt(0)
            local message=assert(panel:GetChild('n2')).text
            assert(message:find('ColorInputWithPreset',1,true))
            local button=assert(panel:GetChild(MODE=='delete-yes' and 'n1' or 'n3'))
            assert(button.title==(MODE=='delete-yes' and '是' or '否'))
            log('prompt',message,button.title)
            button.onClick:Call()
            later(1.2,function()
                log('after',pkg:GetItem('p06b7x')~=nil,root.numChildren)
                if root.numChildren>1 then
                    local p=root:GetChildAt(root.numChildren-1):GetChildAt(0)
                    for i=0,p.numChildren-1 do local o=p:GetChildAt(i) if o.text then log('dialog',o.name,o.text) end end
                end
                log('PASS')
                CS.UnityEngine.Application.Quit()
            end)
        end)
    end)
end)
