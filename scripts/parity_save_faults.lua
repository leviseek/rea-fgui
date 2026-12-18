-- Three edited tabs in a disposable project. Python controls the second file.
local root,view,file=App.groot,App.docView,CS.System.IO.File
local dir=OUTPUT:match('^(.*/)')
local urls={}
local function later(fn)
    CS.FairyGUI.GTween.DelayedCall(0.35):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) CS.UnityEngine.Application.Quit() end
    end)
end
local function wait(name,fn,n)
    if file.Exists(dir..name) then fn() return end
    assert(n>0,name)
    later(function() wait(name,fn,n-1) end)
end
local function state(step)
    local tabs={}
    for i,url in ipairs(urls) do
        local d=view:FindDocument(url)
        tabs[i]=d and ((d.isModified and 'dirty:' or 'clean:')..d.content:GetChildById('n17').text) or 'closed'
    end
    log(step,table.concat(tabs,','),root.numChildren)
end
local function save()
    App.menu:GetSubMenu('file'):Invoke('saveAll')
end
local function run(fn)
    file.WriteAllText(dir..'ready','1')
    wait('go',function()
        state('before')
        local ok,err=pcall(fn)
        if not ok then log('error-kind',tostring(err):match('[%w]+Exception') or 'invoke') end
        later(function() later(function()
            state('after')
            file.WriteAllText(dir..'sampled','1')
            wait('resume',function()
                if root.numChildren>1 then
                    local panel=root:GetChildAt(root.numChildren-1):GetChildAt(0)
                    for i=0,panel.numChildren-1 do
                        local child=panel:GetChildAt(i)
                        if child.visible and child:GetType().Name=='GButton' then
                            log('button',child.name,child.title)
                            if child.name=='btnOK' or child.name=='btnOk' or child.title=='确定' or child.title=='OK' then
                                child.onClick:Call()
                                break
                            end
                        end
                    end
                end
                later(function()
                    if root.numChildren==1 and (MODE:match('readonly') or MODE:match('locked')) and view:FindDocument(urls[2]) then
                        save()
                        later(function() state('retry') log('PASS') CS.UnityEngine.Application.Quit() end)
                    else
                        state('settled')
                        if MODE:match('^closeAll') and not view:FindDocument(urls[2]) then
                            assert(view:OpenDocument(urls[2],true))
                            later(function() state('reopened') log('PASS') CS.UnityEngine.Application.Quit() end)
                        else
                            log('PASS')
                            CS.UnityEngine.Application.Quit()
                        end
                    end
                end)
            end,30)
        end) end)
    end,30)
end
local function find(o,name,depth)
    if o.name==name then return o end
    if depth==0 then return end
    for i=0,(o.numChildren or 0)-1 do
        local found=find(o:GetChildAt(i),name,depth-1)
        if found then return found end
    end
end
later(function()
    log('start',CS.UnityEngine.Application.version,MODE,ROLE,CS.System.Diagnostics.Process.GetCurrentProcess().Id)
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    for i,name in ipairs({'Text','Graph','Image'}) do
        urls[i]=assert(pkg:FindItemByName(name..'PropsPanel')):GetURL()
        assert(view:OpenDocument(urls[i],true))
    end
    later(function()
        for i,url in ipairs(urls) do
            local d=assert(view:FindDocument(url))
            d.content:GetChildById('n17'):SetProperty('text','edit-'..i)
            d:SetModified(true)
        end
        if MODE:match('^saveAll') then run(save) return end
        assert(find(view,urls[3],8)).displayObject:BubbleEvent('onRightClick')
        later(function()
            local command=assert(find(root:GetChildAt(root.numChildren-1),'closeAll',4))
            command.parent.onClickItem:Call(command)
            later(function()
                local panel=root:GetChildAt(root.numChildren-1):GetChildAt(0)
                assert(panel:GetChild('list').numChildren==3)
                run(function() panel:GetChild('btnYes').onClick:Call() end)
            end)
        end)
    end)
end)
