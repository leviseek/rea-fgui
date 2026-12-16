App.menu:GetSubMenu('tool'):AddItem('生成三行状态标签','batchLabels',function()
    local doc=assert(App.docView.activeDoc,'请先打开一个组件')
    local root=doc.content
    assert(not root:GetController('rowState'),'已存在 rowState 控制器')
    local c=doc:AddController('rowState')
    c:RenamePage(0,'普通')
    c:AddPage('选中')
    local template=doc:InsertObject('text',{x=8,y=8})
    template:SetProperty('text','标签')
    doc:SelectObject(template)
    doc:CopySelection()
    local rows={}
    for i=1,3 do
        local label=doc:Paste()
        label:SetProperty('name','rowLabel'..i)
        label:SetProperty('text','第'..i..'行')
        label:SetXY(8,8+(i-1)*26)
        rows[i]=label
    end
    doc:RemoveObject(template)
    for i,label in ipairs(rows) do
        doc:SelectObject(label)
        doc:BindGear('gearText','rowState')
        doc:SetGearValue('gearText','已选 '..i)
    end
    doc:SwitchPage('rowState',0)
    fprint('已生成 3 个状态标签')
end)
