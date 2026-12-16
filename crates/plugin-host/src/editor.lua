-- Editor objects live for one invocation. Keep the two App services stable so
-- a module may capture them at load time, then query a different tab later.
local App, setmetatable = ...
local call, packages, items, docs
local project, view = {}, {}
App.project, App.docView = project, view
local function list(n, get)
    return setmetatable({Count=n}, {__index=function(_, i)
        if type(i)=='number' and i>=0 and i<n then return get(i) end
    end})
end
local function item(url)
    if not url then return end
    if not items[url] then
        local info=call('item',url)
        if not info then return end
        info.owner=project:GetPackage(info.pkg)
        function info:GetURL() return url end
        items[url]=info
    end
    return items[url]
end
local function packageAt(i)
    if i==nil then return end
    if not packages[i] then
        local p=call('package',i)
        p.project=project
        p.items=list(p.count,function(j) return item(call('at',i,j)) end)
        function p:GetItem(id) return item(call('byId',i,id)) end
        function p:FindItemByName(name) return item(call('byName',i,name)) end
        packages[i]=p
    end
    return packages[i]
end
function project:GetPackage(id) return packageAt(call('pkgId',id)) end
function project:GetPackageByName(name) return packageAt(call('pkgName',name)) end
function project:GetItem(pkg,id)
    local p=self:GetPackage(pkg)
    if p then return p:GetItem(id) end
end
function project:GetItemByURL(url) return item(call('resolve',url)) end
setmetatable(project,{__index=function(_,key)
    if key=='allPackages' then return list(call('count'),packageAt) end
    return call('project',key)
end})
local function document(url)
    if not url then return end
    if docs[url] then return docs[url] end
    local doc=call('doc',url)
    doc.packageItem=item(url)
    local root=doc.content
    local children,indices,controllers={},{},{}
    local function valid() assert(docs[url]==doc,'document reference expired') end
    local function index(obj)
        valid()
        return assert(indices[obj],'removed object or wrong document')
    end
    function root:GetChildAt(i)
        valid()
        if i==nil or i<0 or i>=self.numChildren then return end
        if not children[i] then
            local obj=call('child',url,i)
            function obj:SetProperty(key,value)
                call('set',url,index(self),key,value)
                self[key]=value
                doc.isModified=true
            end
            function obj:SetXY(x,y)
                call('xy',url,index(self),x,y)
                self.x,self.y=x,y
                doc.isModified=true
            end
            children[i],indices[obj]=obj,i
        end
        return children[i]
    end
    function root:GetChild(name)
        for i=0,self.numChildren-1 do
            local obj=self:GetChildAt(i)
            if obj.name==name then return obj end
        end
    end
    function root:GetChildById(id) return self:GetChildAt(call('childId',url,id)) end
    function root:GetChildIndex(obj) valid(); return indices[obj] or -1 end
    local function selection(rows,primary)
        local s={Count=rows.Count}
        for i=0,s.Count-1 do s[i]=root:GetChildAt(rows[i]) end
        doc.inspectingTargets=s
        doc.inspectingTarget=root:GetChildAt(primary) or s[0]
    end
    function doc:GetSelection() valid(); return self.inspectingTargets end
    function doc:SelectObject(obj)
        local i=index(obj)
        call('select',url,i)
        selection({Count=1,[0]=i},i)
    end
    -- Rebuild the zero-based list, preserving controller handles until removal.
    local refresh
    local function control(action,name,value)
        valid()
        call('control',url,action,name,value)
        refresh(call('doc',url))
    end
    local function newController(name)
        local c={name=name}
        local function check()
            valid()
            assert(controllers[name]==c,'controller reference expired')
        end
        function c:GetPages() check(); return self.pages end
        function c:SetSelectedIndex(i)
            check()
            local page=assert(self.pages[i],'invalid page index')
            control('switch',name,page.id)
        end
        function c:AddPage(label)
            check()
            control('addPage',name,label)
            return self.pages[self.pages.Count-1]
        end
        function c:RemovePageAt(i)
            self:SetSelectedIndex(i)
            control('removePage',name)
        end
        function c:RenamePage(i,label)
            self:SetSelectedIndex(i)
            control('renamePage',name,label)
        end
        function c:SetDefaultPage(i)
            self:SetSelectedIndex(i)
            control('default',name)
        end
        return c
    end
    refresh=function(state)
        local nextControllers={}
        local list=state.content.controllers
        for i=0,list.Count-1 do
            local info=list[i]
            local c=controllers[info.name] or newController(info.name)
            c.pages,c.pageCount=info.pages,info.pages.Count
            c.selectedIndex,c.selectedPage,c.selectedPageId=info.selectedIndex,info.selectedPage,info.selectedPageId
            nextControllers[info.name],list[i]=c,c
        end
        controllers,root.controllers=nextControllers,list
        root.numChildren=state.content.numChildren
        doc.isModified=state.isModified
        selection(state.rows,state.primary)
    end
    function root:GetController(name) valid(); return controllers[name] end
    function doc:AddController(name)
        assert(type(name)=='string' and name:match('^%S') and name:match('%S$'),'expected controller name')
        control('create',name)
        return assert(controllers[name])
    end
    function doc:RemoveController(name) control('remove',name) end
    function doc:SwitchPage(name,i) assert(root:GetController(name),'unknown controller'):SetSelectedIndex(i) end
    function doc:InsertObject(kind,pos,at)
        valid()
        pos=pos or {x=0,y=0}
        if at==nil or at==-1 then at=root.numChildren end
        assert(type(at)=='number' and at%1==0 and at>=0 and at<=root.numChildren,'invalid insert index')
        call('insert',url,kind,pos.x,pos.y,at)
        for i=root.numChildren-1,at,-1 do
            local obj=children[i]
            children[i+1]=obj
            if obj then indices[obj]=i+1 end
        end
        children[at]=nil
        refresh(call('doc',url))
        return root:GetChildAt(at)
    end
    function doc:DeleteSelection()
        valid()
        local old=call('doc',url).rows
        call('delete',url)
        local removed={}
        for i=0,old.Count-1 do removed[old[i]]=true end
        local nextChildren,nextIndices={},{}
        local n=0
        for i=0,root.numChildren-1 do
            if not removed[i] then
                local obj=children[i]
                if obj then nextChildren[n],nextIndices[obj]=obj,n end
                n=n+1
            end
        end
        children,indices=nextChildren,nextIndices
        refresh(call('doc',url))
    end
    function doc:RemoveObject(obj) self:SelectObject(obj); self:DeleteSelection() end
    function doc:CopySelection() valid(); call('copy',url) end
    function doc:Paste(pos,center)
        valid()
        assert(pos==nil and not center,'use SetXY after Paste')
        call('paste',url)
        refresh(call('doc',url))
        return self.inspectingTarget
    end
    function doc:BindGear(kind,name)
        valid()
        call('gear',url,kind,name)
        refresh(call('doc',url))
    end
    function doc:SetGearValue(kind,value)
        valid()
        call('gearValue',url,kind,value)
        refresh(call('doc',url))
    end
    docs[url]=doc
    refresh(doc)
    return doc
end
function view:FindDocument(url) return document(call('find',url)) end
function view:OpenDocument(url,activate) return document(call('open',url,activate~=false)) end
function view:HasUnsavedDocuments() return call('dirty') end
setmetatable(view,{__index=function(_,key)
    if key=='activeDoc' then return document(call('active')) end
end})
return function(dispatch)
    call,packages,items,docs=dispatch,{},{},{}
end
