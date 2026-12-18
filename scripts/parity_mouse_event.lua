-- InputEvent exposes public getters but not setters in the Lua bindings.
-- Copy through a typed array so XLua does not box Single coordinates as Double.
local function mouseEvent(pos,button)
    local ev=CS.FairyGUI.InputEvent()
    -- Instance | Public | NonPublic; setters are internal in 6.1.4.
    local flags=CS.System.Reflection.BindingFlags
    local props=ev:GetType():GetProperties(flags.__CastFrom(52))
    local values={x=pos.x,y=pos.y,button=button,clickCount=1}
    for i=0,props.Length-1 do
        local p=props[i]
        if values[p.Name]~=nil then
            local typed=CS.System.Array.CreateInstance(p.PropertyType,1)
            typed[0]=values[p.Name]
            local args=CS.System.Array.CreateInstance(typeof(CS.System.Object),1)
            CS.System.Array.Copy(typed,0,args,0,1)
            local setter=assert(p:GetSetMethod(true),p.Name)
            setter:Invoke(ev,flags.__CastFrom(0),nil,args,nil)
        end
    end
    assert(ev.x==pos.x and ev.y==pos.y and ev.button==button and ev.clickCount==1,'wrong event values')
    return ev
end
