-- Load the native output with the official editor, without resaving it.
local function verify()
    local dst=assert(App.project:GetPackageByName('Builder'))
    dst:EnsureOpen()
    local src=assert(App.project:GetPackageByName('Basic'))
    src:EnsureOpen()
    local old='ui://nk9ejx23p06b7x'
    local moved=assert(dst:GetItem('p06b7x'))
    log('version',CS.UnityEngine.Application.version)
    log('old',old,App.project:GetItemByURL(old)~=nil)
    log('new',moved:GetURL(),moved.name)
    local count=0
    for _,name in ipairs({'ButtonPropsPanel','ComPropsPanel','FrameValuePropsPanel','GraphPropsPanel',
        'ImagePropsPanel','LabelPropsPanel','Loader3DPropsPanel','LoaderPropsPanel','MovieClipPropsPanel',
        'TextEffectProPropsPanel','TextEffectPropsPanel','TextPropsPanel'}) do
        local panel=assert(dst:FindItemByName(name))
        local doc=assert(App.docView:OpenDocument(panel:GetURL(),true))
        for i=0,doc.content.numChildren-1 do
            local obj=doc.content:GetChildAt(i)
            if obj.resourceURL==moved:GetURL() then
                log('ref',name,obj.id,obj.resourceURL)
                count=count+1
            end
        end
        assert(not doc.isModified)
        App.docView:CloseDocument(doc)
    end
    assert(count==15,'wrong count: '..count)
    log('PASS')
end
CS.FairyGUI.GTween.DelayedCall(1.5):OnComplete(function()
    local ok,err=pcall(verify)
    if not ok then log('error',err) end
    CS.UnityEngine.Application.Quit()
end)
