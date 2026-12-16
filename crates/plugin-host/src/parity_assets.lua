local m=assert(App.menu:GetSubMenu('assets'))
m:AddItem('Parity asset','rea_parity_asset',function(item) fprint('asset-click:'..type(item)..':'..tostring(item)) end)
fprint('asset-added')
function onDestroy()
    m:RemoveItem('rea_parity_asset')
    fprint('asset-removed')
end
