-- Only loaded by gpui_parity_probe.py inside a disposable UI project.
local File=CS.System.IO.File
local dir=OUTPUT:match('^(.*/)' )..'assets/Builder/inspectors/'
local function open(name,id)
    local pkg=assert(App.project:GetPackageByName('Builder'))
    pkg:EnsureOpen()
    local item=assert(pkg:FindItemByName(name) or pkg:FindItemByName(name..'.xml'))
    local url=item:GetURL()
    local doc=App.docView:OpenDocument(url,true) or assert(App.docView:FindDocument(url))
    local obj=assert(doc.content:GetChild(id))
    log('open',name,url,obj.id,doc:GetSelection().Count)
    return {doc=doc,obj=obj,path=dir..name..'.xml'}
end
local function state(key,t)
    local disk=File.ReadAllText(t.path):match('<text [^>]*')
    log(key,t.obj.id,t.doc.isModified,t.obj.text,t.obj.x,disk:match('text="(.-)"'),disk:match('xy="(.-)"'))
end
local function run(a,b)
    log('stable',a.doc:GetSelection().Count,b.doc:GetSelection().Count)
    local color=assert(b.doc.content:GetChild('color'))
    log('reference',b.doc.docURL,color.id,color.resourceURL)
    for _,t in ipairs({a,b}) do
        t.obj:SetProperty('text','local-'..t.obj.id)
        t.doc:SetModified(true)
        assert(t.obj.text=='local-'..t.obj.id and t.doc.isModified)
    end
    local lock
    if mode=='locked' then
        local io=CS.System.IO
        lock=File.Open(b.path,io.FileMode.Open,io.FileAccess.Read,io.FileShare.Read)
    else
        local src=File.ReadAllText(b.path)
        local from,to='text="'..src:match('<text [^>]*text="(.-)"')..'"','text="remote"'
        if mode=='split' then from,to='xy="4,6"','xy="14,6"' end
        local changed,n=src:gsub(from,to,1)
        assert(n==1)
        File.WriteAllText(b.path,changed)
    end
    state('before',a) state('before',b)
    local function commit()
        local ok,err=pcall(function()
            if mode=='delayed' or mode=='same' or mode=='split' then b.doc:Save() else App.docView:SaveAllDocuments() end
        end)
        if lock then lock:Dispose() end
        log('call',mode,ok,err and tostring(err):match('^[^\r\n]+'))
        state('after',a) state('after',b)
        if mode=='locked' then
            App.docView:SaveAllDocuments()
            state('retry',a) state('retry',b)
        end
        -- Close only after sampling, without a save prompt for the untouched tab.
        if a.doc.isModified then a.doc:SetModified(false) end
        if b.doc.isModified then b.doc:SetModified(false) end
        log('PASS')
    end
    if mode=='delayed' then
        CS.FairyGUI.GTween.DelayedCall(3):OnComplete(function()
            local ok,err=pcall(function()
                state('delayed',a) state('delayed',b)
                commit()
            end)
            if not ok then log('error',err) end
            CS.UnityEngine.Application.Quit()
        end)
    else
        commit()
    end
end
local function later(delay,fn)
    CS.FairyGUI.GTween.DelayedCall(delay):OnComplete(function()
        local ok,err=pcall(fn)
        if not ok then log('error',err) end
        if not ok or (delay<1 and mode~='delayed') then CS.UnityEngine.Application.Quit() end
    end)
end
later(1.5,function()
    log('version',CS.UnityEngine.Application.version,mode)
    local a=open('TextPropsPanel','n17')
    local b=open('ImagePropsPanel','n71')
    later(0.8,function() run(a,b) end)
end)
