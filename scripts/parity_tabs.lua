-- Run inside the disposable project created by gpui_parity_documents.py.
local root,view=App.groot,App.docView
local command,choice=MODE:match('^(%a+)%-(%a+)$')
local names={'TextPropsPanel','GraphPropsPanel','LoaderPropsPanel','ImagePropsPanel','LabelPropsPanel'}
local urls,ids={},{}
local function quit()
    for _,url in ipairs(urls) do
        local doc=view:FindDocument(url)
        if doc then doc:SetModified(false) end
    end
    CS.UnityEngine.Application.Quit()
end
local function later(delay,fn)
    CS.FairyGUI.GTween.DelayedCall(delay):OnComplete(function()
        local ok,e=pcall(fn)
        if not ok then log('error',e) quit() end
    end)
end
local function find(o,name,depth)
    if o.name==name then return o end
    if depth==0 then return end
    for i=0,(o.numChildren or 0)-1 do
        local hit=find(o:GetChildAt(i),name,depth-1)
        if hit then return hit end
    end
end
local function snapshot(stage)
    local tags={}
    for i,url in ipairs(urls) do
        local doc=view:FindDocument(url)
        local status='closed'
        if doc then
            status=doc.isModified and 'dirty' or 'clean'
            if ids[i] then assert(doc.content:GetChildById(ids[i]).text=='edit-'..i) end
        end
        tags[i]=status
    end
    log(stage,table.concat(tags,','),view.activeDoc and view.activeDoc.displayTitle or '-')
end
local function answer()
    local panel=root:GetChildAt(root.numChildren-1):GetChildAt(0)
    local list=assert(panel:GetChild('list'),'no prompt '..root.numChildren)
    local labels={}
    for i=0,list.numChildren-1 do labels[i+1]=list:GetChildAt(i).text end
    log('prompt',panel:GetChild('n6').text,table.concat(labels,','))
    snapshot('pending')
    local button=assert(panel:GetChild(choice))
    assert(button.visible and not button.grayed)
    button.onClick:Call()
    later(0.65,function()
        snapshot('after')
        assert(root.numChildren==1,'extra prompt')
        log('PASS')
        quit()
    end)
end
local function menu()
    local popup=root:GetChildAt(root.numChildren-1)
    local item=assert(find(popup,command,4),'missing command')
    log('command',command,item.title,item.grayed)
    assert(not item.grayed)
    item.parent.onClickItem:Call(item)
    if MODE=='close-clean' then
        later(0.65,function()
            assert(root.numChildren==1,'unexpected prompt')
            snapshot('after')
            log('PASS')
            quit()
        end)
    else
        later(0.65,answer)
    end
end
later(1.6,function()
    log('start',CS.UnityEngine.Application.version,MODE,ROLE,CS.System.Diagnostics.Process.GetCurrentProcess().Id)
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    for i,name in ipairs(names) do
        local url=assert(pkg:FindItemByName(name)):GetURL()
        urls[i]=url
        assert(view:OpenDocument(url,true) or view:FindDocument(url))
    end
    later(0.7,function()
        for i=1,4 do
            local doc=assert(view:FindDocument(urls[i]))
            for j=0,doc.content.numChildren-1 do
                local obj=doc.content:GetChildAt(j)
                if obj.text and obj.text~='' and obj:GetType().Name=='FTextField' then
                    ids[i]=obj.id
                    log('edit',i,names[i],obj.id,obj.text)
                    obj:SetProperty('text','edit-'..i)
                    doc:SetModified(true)
                    break
                end
            end
            assert(ids[i],'no text '..names[i])
        end
        if MODE=='save' or MODE=='saveAll' then
            view.activeDoc=assert(view:FindDocument(urls[2]))
            later(0.4,function()
                snapshot('before')
                local menu=App.menu:GetSubMenu('file')
                local item=assert(menu.list:GetChild(MODE))
                log('command',item.name,item.title,item.grayed)
                assert(not item.grayed)
                menu:Invoke(MODE)
                later(0.65,function()
                    snapshot('after')
                    assert(root.numChildren==1,'unexpected prompt')
                    log('PASS')
                    quit()
                end)
            end)
            return
        end
        if command=='close' and choice~='clean' then view.activeDoc=assert(view:FindDocument(urls[4])) end
        later(0.35,function()
            snapshot('before')
            assert(find(view,urls[2],8)).displayObject:BubbleEvent('onRightClick')
            later(0.4,menu)
        end)
    end)
end)
