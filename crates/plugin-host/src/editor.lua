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
    local children, indices={},{}
    local function valid() assert(docs[url]==doc,'document reference expired') end
    function root:GetChildAt(i)
        valid()
        if i==nil or i<0 or i>=self.numChildren then return end
        if not children[i] then
            local obj=call('child',url,i)
            function obj:SetProperty(key,value)
                valid()
                call('set',url,i,key,value)
                self[key]=value
                doc.isModified=true
            end
            function obj:SetXY(x,y)
                valid()
                call('xy',url,i,x,y)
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
    function root:GetChildIndex(obj) return indices[obj] or -1 end
    local function selection(rows,primary)
        local s={Count=rows.Count}
        for i=0,s.Count-1 do s[i]=root:GetChildAt(rows[i]) end
        doc.inspectingTargets=s
        doc.inspectingTarget=root:GetChildAt(primary) or s[0]
    end
    function doc:GetSelection() valid(); return self.inspectingTargets end
    function doc:SelectObject(obj)
        valid()
        local i=assert(indices[obj],'object belongs to another document')
        call('select',url,i)
        selection({Count=1,[0]=i},i)
    end
    docs[url]=doc
    selection(doc.rows,doc.primary)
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
