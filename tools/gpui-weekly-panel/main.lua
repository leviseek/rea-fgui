-- Regenerate in an empty component. Values and colors are presentation data.
local metrics={
    {name='sessions',label='Sessions',value='1,284',change='+18%',color='#06745D'},
    {name='duration',label='Minutes played',value='32,610',change='+12%',color='#06745D'},
    {name='retention',label='Day 7 retention',value='41.6%',change='-2.1 pt',color='#A03D23'},
    {name='completion',label='Quests completed',value='3,097',change='+24%',color='#06745D'},
}
App.menu:GetSubMenu('tool'):AddItem('生成每周活动面板','weeklyPanel',function()
    local doc=assert(App.docView.activeDoc,'请打开组件')
    local root=doc.content
    assert(root.numChildren==0,'请使用空组件')
    local pad,gap,rowH=24,12,32
    local width=root.width-2*pad
    assert(width>=360 and root.height>=148+#metrics*(rowH+gap),'画布尺寸不足')
    local function label(name,value,x,y,w,h,style)
        local t=doc:InsertObject('text',{x=x,y=y})
        t:SetSize(w,h)
        t:SetProperties({name=name,text=value,font='Arial',vAlign='middle'})
        t:SetProperties(style)
        return t
    end
    label('period','LAST 7 DAYS',pad,pad,width,18,{fontSize=12,color='#2262A6',bold=true})
    label('heading','Player activity',pad,46,width,36,{fontSize=28,color='#152B48',bold=true})
    local columns={{},{},{}}
    for i,m in ipairs(metrics) do
        local function cell(col,suffix,value,x,w,style)
            columns[col][i]=label(m.name..suffix,value,pad+x,100,w,rowH,style)
        end
        cell(1,'Title',m.label,0,width-184,{fontSize=16,color='#344C6B'})
        cell(2,'Value',m.value,width-176,96,{fontSize=18,color='#152B48',bold=true,align='right'})
        cell(3,'Delta',m.change,width-72,72,{fontSize=14,color=m.color,align='right',bold=true})
    end
    for i,column in ipairs(columns) do
        doc:Layout(column,{x=column[1].x,y=100,columns=1,rowGap=gap})
    end
    label('caption','Change vs. previous week',pad,108+#metrics*(rowH+gap),width,20,{color='#344C6B',alpha=0.85,fontSize=14})
    local bg=doc:InsertObject('graph')
    bg:SetSize(root.width,root.height)
    bg:SetProperties({name='panelSurface',fillColor='#F4F8FC'})
    root:SetChildIndex(bg,0)
    assert(root:GetChildAt(0)==bg and root:GetChild('sessionsTitle')==columns[1][1])
    fprint('已生成活动面板',#metrics)
end)
