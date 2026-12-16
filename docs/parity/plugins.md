# 插件 API 已审条目及同名线索（按类型，不把扩展当官方重载）

官方类型 | 成员 | 状态 | GPUI 说明或定位 | 声明
--- | --- | --- | --- | ---
CS.FairyEditor.App | isMacOS | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:2
CS.FairyEditor.App | language | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:3
CS.FairyEditor.App | batchMode | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:4
CS.FairyEditor.App | batchModeAction | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:5
CS.FairyEditor.App | preferences | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:6
CS.FairyEditor.App | localStore | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:7
CS.FairyEditor.App | hotkeyManager | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:8
CS.FairyEditor.App | externalImagePool | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:9
CS.FairyEditor.App | groot | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:10
CS.FairyEditor.App | workspaceSettings | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:12
CS.FairyEditor.App | mainView | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:13
CS.FairyEditor.App | libView | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:15
CS.FairyEditor.App | inspectorView | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:16
CS.FairyEditor.App | testView | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:17
CS.FairyEditor.App | timelineView | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:18
CS.FairyEditor.App | consoleView | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:19
CS.FairyEditor.App | viewManager | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:21
CS.FairyEditor.App | dragManager | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:22
CS.FairyEditor.App | pluginManager | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:23
CS.FairyEditor.App | docFactory | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:24
CS.FairyEditor.App | activeDoc | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:25
CS.FairyEditor.App | preferenceFolder | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:26
CS.FairyEditor.App | isActive | MISSING | 受限宿主 App 表未注入该字段；公开声明不保证所有上下文非空 | CS_FairyEditor_App.lua:27
CS.FairyEditor.FComponent | AddChild | MISSING | OBJ-ADD | CS_FairyEditor_FComponent.lua:61
CS.FairyEditor.FComponent | AddChildAt | MISSING | OBJ-INSERT | CS_FairyEditor_FComponent.lua:65
CS.FairyEditor.FComponent | RemoveChild | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:69
CS.FairyEditor.FComponent | RemoveChildAt | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:73
CS.FairyEditor.FComponent | RemoveChildren | MISSING | OBJ-DELETE | CS_FairyEditor_FComponent.lua:77
CS.FairyEditor.FComponent | GetChildAt | UNKNOWN | crates/plugin-host/src/editor.lua:64 | CS_FairyEditor_FComponent.lua:80
CS.FairyEditor.FComponent | GetChild | UNKNOWN | crates/plugin-host/src/editor.lua:90 | CS_FairyEditor_FComponent.lua:83
CS.FairyEditor.FComponent | GetChildByPath | MISSING | OBJ-PATH | CS_FairyEditor_FComponent.lua:86
CS.FairyEditor.FComponent | GetChildById | UNKNOWN | crates/plugin-host/src/editor.lua:96 | CS_FairyEditor_FComponent.lua:89
CS.FairyEditor.FComponent | GetChildIndex | UNKNOWN | crates/plugin-host/src/editor.lua:97 | CS_FairyEditor_FComponent.lua:92
CS.FairyEditor.FComponent | SetChildIndex | UNKNOWN | crates/plugin-host/src/editor.lua:186 | CS_FairyEditor_FComponent.lua:95
CS.FairyEditor.FComponent | SwapChildren | UNKNOWN | crates/plugin-host/src/editor.lua:200 | CS_FairyEditor_FComponent.lua:98
CS.FairyEditor.FComponent | SwapChildrenAt | UNKNOWN | crates/plugin-host/src/editor.lua:204 | CS_FairyEditor_FComponent.lua:101
CS.FairyEditor.FComponent | AddController | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:104
CS.FairyEditor.FComponent | GetController | UNKNOWN | crates/plugin-host/src/editor.lua:163 | CS_FairyEditor_FComponent.lua:107
CS.FairyEditor.FComponent | RemoveController | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:109
CS.FairyEditor.FComponent | UpdateChildrenVisible | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:110
CS.FairyEditor.FComponent | UpdateDisplayList | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:112
CS.FairyEditor.FComponent | GetSnappingPosition | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:116
CS.FairyEditor.FComponent | EnsureBoundsCorrect | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:117
CS.FairyEditor.FComponent | SetBoundsChangedFlag | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:118
CS.FairyEditor.FComponent | GetBounds | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:120
CS.FairyEditor.FComponent | SetBounds | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:125
CS.FairyEditor.FComponent | ApplyController | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:127
CS.FairyEditor.FComponent | ApplyAllControllers | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:128
CS.FairyEditor.FComponent | AdjustRadioGroupDepth | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:131
CS.FairyEditor.FComponent | HandleSizeChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:132
CS.FairyEditor.FComponent | HandleControllerChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:134
CS.FairyEditor.FComponent | HandleGrayedChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:135
CS.FairyEditor.FComponent | GetProp | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:138
CS.FairyEditor.FComponent | SetProp | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:141
CS.FairyEditor.FComponent | GetCustomProperty | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:145
CS.FairyEditor.FComponent | ApplyCustomProperty | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:147
CS.FairyEditor.FComponent | UpdateOverflow | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:148
CS.FairyEditor.FComponent | Write_editMode | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:150
CS.FairyEditor.FComponent | Read_afterAdd | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:153
CS.FairyEditor.FComponent | Write | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:155
CS.FairyEditor.FComponent | ValidateChildren | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:158
CS.FairyEditor.FComponent | CreateChild | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:161
CS.FairyEditor.FComponent | GetChildrenInfo | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:163
CS.FairyEditor.FComponent | GetNextId | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:165
CS.FairyEditor.FComponent | IsIdInUse | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:168
CS.FairyEditor.FComponent | ContainsComponent | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:171
CS.FairyEditor.FComponent | NotifyChildReplaced | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FComponent.lua:174
CS.FairyEditor.FController | SetSelectedIndex | UNKNOWN | crates/plugin-host/src/editor.lua:124 | CS_FairyEditor_FController.lua:24
CS.FairyEditor.FController | GetPages | UNKNOWN | crates/plugin-host/src/editor.lua:123 | CS_FairyEditor_FController.lua:26
CS.FairyEditor.FController | GetPageIds | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:29
CS.FairyEditor.FController | GetPageNames | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:32
CS.FairyEditor.FController | HasPageId | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:35
CS.FairyEditor.FController | HasPageName | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:38
CS.FairyEditor.FController | GetNameById | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:42
CS.FairyEditor.FController | GetNamesByIds | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:46
CS.FairyEditor.FController | AddPage | UNKNOWN | crates/plugin-host/src/editor.lua:129 | CS_FairyEditor_FController.lua:49
CS.FairyEditor.FController | AddPageAt | MISSING | CTL-ADD | CS_FairyEditor_FController.lua:53
CS.FairyEditor.FController | RemovePageAt | UNKNOWN | crates/plugin-host/src/editor.lua:134 | CS_FairyEditor_FController.lua:55
CS.FairyEditor.FController | SetPages | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:57
CS.FairyEditor.FController | SwapPage | MISSING | CTL-SWAP | CS_FairyEditor_FController.lua:60
CS.FairyEditor.FController | GetActions | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:62
CS.FairyEditor.FController | AddAction | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:65
CS.FairyEditor.FController | RemoveAction | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:67
CS.FairyEditor.FController | SwapAction | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:70
CS.FairyEditor.FController | RunActions | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:71
CS.FairyEditor.FController | Read | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:73
CS.FairyEditor.FController | Write | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:75
CS.FairyEditor.FController | Reset | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FController.lua:76
CS.FairyEditor.FObject | SetXY | UNKNOWN | crates/plugin-host/src/editor.lua:81 | CS_FairyEditor_FObject.lua:98
CS.FairyEditor.FObject | SetTopLeft | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:101
CS.FairyEditor.FObject | SetSize | DIFFERENT | crates/plugin-host/src/editor.lua:75 | CS_FairyEditor_FObject.lua:106
CS.FairyEditor.FObject | SetScale | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:109
CS.FairyEditor.FObject | SetSkew | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:112
CS.FairyEditor.FObject | SetPivot | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:116
CS.FairyEditor.FObject | InGroup | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:119
CS.FairyEditor.FObject | GetGear | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:123
CS.FairyEditor.FObject | UpdateGear | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:125
CS.FairyEditor.FObject | UpdateGearFromRelations | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:129
CS.FairyEditor.FObject | SupportGear | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:132
CS.FairyEditor.FObject | ValidateGears | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:133
CS.FairyEditor.FObject | HasGears | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:135
CS.FairyEditor.FObject | CheckGearController | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:139
CS.FairyEditor.FObject | CheckGearsController | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:142
CS.FairyEditor.FObject | AddDisplayLock | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:144
CS.FairyEditor.FObject | ReleaseDisplayLock | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:146
CS.FairyEditor.FObject | CheckGearDisplay | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:147
CS.FairyEditor.FObject | RemoveFromParent | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:148
CS.FairyEditor.FObject | LocalToGlobal | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:151
CS.FairyEditor.FObject | GlobalToLocal | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:154
CS.FairyEditor.FObject | HandleXYChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:158
CS.FairyEditor.FObject | HandleSizeChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:159
CS.FairyEditor.FObject | HandleGrayedChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:160
CS.FairyEditor.FObject | HandleAlphaChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:161
CS.FairyEditor.FObject | HandleVisibleChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:162
CS.FairyEditor.FObject | HandleControllerChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:164
CS.FairyEditor.FObject | GetProperty | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:167
CS.FairyEditor.FObject | SetProperty | PARTIAL | crates/plugin-host/src/editor.lua:69 | CS_FairyEditor_FObject.lua:170
CS.FairyEditor.FObject | GetProp | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:173
CS.FairyEditor.FObject | SetProp | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:176
CS.FairyEditor.FObject | IsObsolete | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:178
CS.FairyEditor.FObject | Validate | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:181
CS.FairyEditor.FObject | ToString | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:183
CS.FairyEditor.FObject | GetDetailString | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:185
CS.FairyEditor.FObject | Create | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:186
CS.FairyEditor.FObject | Dispose | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:187
CS.FairyEditor.FObject | Recreate | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:188
CS.FairyEditor.FObject | Read_beforeAdd | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:191
CS.FairyEditor.FObject | Read_afterAdd | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:194
CS.FairyEditor.FObject | Write | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:196
CS.FairyEditor.FObject | ReadGears | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:198
CS.FairyEditor.FObject | WriteGears | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:201
CS.FairyEditor.FObject | TakeSnapshot | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:203
CS.FairyEditor.FObject | ReadSnapshot | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FObject.lua:205
CS.FairyEditor.FPackage | GetBranchRootItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:22
CS.FairyEditor.FPackage | ToString | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:24
CS.FairyEditor.FPackage | BeginBatch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:25
CS.FairyEditor.FPackage | EndBatch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:26
CS.FairyEditor.FPackage | Open | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:27
CS.FairyEditor.FPackage | Save | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:28
CS.FairyEditor.FPackage | SetChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:29
CS.FairyEditor.FPackage | Touch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:30
CS.FairyEditor.FPackage | Dispose | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:31
CS.FairyEditor.FPackage | EnsureOpen | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:32
CS.FairyEditor.FPackage | FreeUnusedResources | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:34
CS.FairyEditor.FPackage | GetNextId | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:36
CS.FairyEditor.FPackage | GetSequenceName | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:39
CS.FairyEditor.FPackage | GetUniqueName | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:43
CS.FairyEditor.FPackage | GetItemListing | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:50
CS.FairyEditor.FPackage | GetFavoriteItems | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:53
CS.FairyEditor.FPackage | GetItem | UNKNOWN | crates/plugin-host/src/editor.lua:29 | CS_FairyEditor_FPackage.lua:56
CS.FairyEditor.FPackage | FindItemByName | UNKNOWN | crates/plugin-host/src/editor.lua:30 | CS_FairyEditor_FPackage.lua:59
CS.FairyEditor.FPackage | GetItemByPath | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:62
CS.FairyEditor.FPackage | GetItemByName | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:66
CS.FairyEditor.FPackage | GetItemByFileName | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:70
CS.FairyEditor.FPackage | GetItemPath | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:74
CS.FairyEditor.FPackage | AddItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:76
CS.FairyEditor.FPackage | RenameItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:79
CS.FairyEditor.FPackage | MoveItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:82
CS.FairyEditor.FPackage | DeleteItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:85
CS.FairyEditor.FPackage | DuplicateItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:89
CS.FairyEditor.FPackage | EnsurePathExists | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:93
CS.FairyEditor.FPackage | GetBranchPath | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:96
CS.FairyEditor.FPackage | CreateBranch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:98
CS.FairyEditor.FPackage | CreateFolder | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:103
CS.FairyEditor.FPackage | CreatePath | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:106
CS.FairyEditor.FPackage | CreateComponentItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:115
CS.FairyEditor.FPackage | CreateFontItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:120
CS.FairyEditor.FPackage | CreateMovieClipItem | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:125
CS.FairyEditor.FPackage | ImportResource | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:130
CS.FairyEditor.FPackage | UpdateResource | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackage.lua:134
CS.FairyEditor.FPackageItem | MatchName | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:39
CS.FairyEditor.FPackageItem | onChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:42
CS.FairyEditor.FPackageItem | onAlternativeAdded | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:45
CS.FairyEditor.FPackageItem | GetURL | UNKNOWN | crates/plugin-host/src/editor.lua:18 | CS_FairyEditor_FPackageItem.lua:47
CS.FairyEditor.FPackageItem | GetIcon | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:52
CS.FairyEditor.FPackageItem | CopySettings | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:54
CS.FairyEditor.FPackageItem | SetFile | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:58
CS.FairyEditor.FPackageItem | SetChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:59
CS.FairyEditor.FPackageItem | Touch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:60
CS.FairyEditor.FPackageItem | SetUptoDate | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:61
CS.FairyEditor.FPackageItem | FileExists | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:63
CS.FairyEditor.FPackageItem | GetAsset | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:65
CS.FairyEditor.FPackageItem | ReadAssetSettings | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:67
CS.FairyEditor.FPackageItem | OpenWithDefaultApplication | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:68
CS.FairyEditor.FPackageItem | GetBranch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:71
CS.FairyEditor.FPackageItem | GetTrunk | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:73
CS.FairyEditor.FPackageItem | GetHighResolution | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:76
CS.FairyEditor.FPackageItem | GetStdResolution | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:78
CS.FairyEditor.FPackageItem | GetAtlasIndex | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:80
CS.FairyEditor.FPackageItem | SetVar | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:83
CS.FairyEditor.FPackageItem | ToString | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:85
CS.FairyEditor.FPackageItem | AddRef | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:86
CS.FairyEditor.FPackageItem | ReleaseRef | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:87
CS.FairyEditor.FPackageItem | UnloadAsset | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:89
CS.FairyEditor.FPackageItem | Dispose | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:90
CS.FairyEditor.FPackageItem | Serialize | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FPackageItem.lua:93
CS.FairyEditor.FProject | SetChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:35
CS.FairyEditor.FProject | Open | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:42
CS.FairyEditor.FProject | ScanBranches | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:44
CS.FairyEditor.FProject | Dispose | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:45
CS.FairyEditor.FProject | GetSettings | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:48
CS.FairyEditor.FProject | LoadAllSettings | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:49
CS.FairyEditor.FProject | GetDefaultFont | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:51
CS.FairyEditor.FProject | Rename | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:53
CS.FairyEditor.FProject | GetPackage | UNKNOWN | crates/plugin-host/src/editor.lua:35 | CS_FairyEditor_FProject.lua:56
CS.FairyEditor.FProject | GetPackageByName | UNKNOWN | crates/plugin-host/src/editor.lua:36 | CS_FairyEditor_FProject.lua:59
CS.FairyEditor.FProject | CreatePackage | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:62
CS.FairyEditor.FProject | AddPackage | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:65
CS.FairyEditor.FProject | DeletePackage | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:67
CS.FairyEditor.FProject | Save | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:68
CS.FairyEditor.FProject | GetItemByURL | UNKNOWN | crates/plugin-host/src/editor.lua:41 | CS_FairyEditor_FProject.lua:71
CS.FairyEditor.FProject | GetItem | UNKNOWN | crates/plugin-host/src/editor.lua:37 | CS_FairyEditor_FProject.lua:75
CS.FairyEditor.FProject | FindItemByFile | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:78
CS.FairyEditor.FProject | GetItemNameByURL | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:81
CS.FairyEditor.FProject | CreateBranch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:83
CS.FairyEditor.FProject | RenameBranch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:86
CS.FairyEditor.FProject | RemoveBranch | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:88
CS.FairyEditor.FProject | RegisterComExtension | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:92
CS.FairyEditor.FProject | GetComExtension | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:95
CS.FairyEditor.FProject | GetComExtensionNames | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:97
CS.FairyEditor.FProject | ClearComExtensions | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_FProject.lua:98
CS.FairyEditor.View.Document | Open | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:26
CS.FairyEditor.View.Document | DiscardChanges | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:27
CS.FairyEditor.View.Document | OnEnable | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:28
CS.FairyEditor.View.Document | OnDisable | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:29
CS.FairyEditor.View.Document | OnDestroy | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:30
CS.FairyEditor.View.Document | OnValidate | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:31
CS.FairyEditor.View.Document | SetMeta | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:34
CS.FairyEditor.View.Document | OnUpdate | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:35
CS.FairyEditor.View.Document | GetInspectingTargetCount | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:38
CS.FairyEditor.View.Document | SetModified | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:40
CS.FairyEditor.View.Document | Serialize | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:42
CS.FairyEditor.View.Document | Save | MISSING | DOC-SAVE | CS_FairyEditor_View_Document.lua:43
CS.FairyEditor.View.Document | OnViewSizeChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:44
CS.FairyEditor.View.Document | OnViewScaleChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:45
CS.FairyEditor.View.Document | OnViewBackgroundChanged | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:46
CS.FairyEditor.View.Document | SelectObject | UNKNOWN | crates/plugin-host/src/editor.lua:105 | CS_FairyEditor_View_Document.lua:50
CS.FairyEditor.View.Document | SelectAll | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:51
CS.FairyEditor.View.Document | GetSelection | UNKNOWN | crates/plugin-host/src/editor.lua:104 | CS_FairyEditor_View_Document.lua:53
CS.FairyEditor.View.Document | UnselectObject | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:55
CS.FairyEditor.View.Document | UnselectAll | MISSING | DOC-UNSELECT | CS_FairyEditor_View_Document.lua:56
CS.FairyEditor.View.Document | SetSelection | MISSING | DOC-MULTI | CS_FairyEditor_View_Document.lua:59
CS.FairyEditor.View.Document | CopySelection | PARTIAL | crates/plugin-host/src/editor.lua:257 | CS_FairyEditor_View_Document.lua:60
CS.FairyEditor.View.Document | DeleteSelection | UNKNOWN | crates/plugin-host/src/editor.lua:238 | CS_FairyEditor_View_Document.lua:61
CS.FairyEditor.View.Document | DeleteGroupContent | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:63
CS.FairyEditor.View.Document | MoveSelection | MISSING | DOC-MOVE | CS_FairyEditor_View_Document.lua:66
CS.FairyEditor.View.Document | GlobalToCanvas | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:69
CS.FairyEditor.View.Document | GetCenterPos | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:71
CS.FairyEditor.View.Document | Paste | DIFFERENT | crates/plugin-host/src/editor.lua:258 | CS_FairyEditor_View_Document.lua:74
CS.FairyEditor.View.Document | ReplaceSelection | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:76
CS.FairyEditor.View.Document | OpenChild | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:78
CS.FairyEditor.View.Document | StartInlineEdit | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:80
CS.FairyEditor.View.Document | ShowContextMenu | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:81
CS.FairyEditor.View.Document | UpdateEditMenu | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:83
CS.FairyEditor.View.Document | InsertObject | UNKNOWN | crates/plugin-host/src/editor.lua:171 | CS_FairyEditor_View_Document.lua:88
CS.FairyEditor.View.Document | RemoveObject | PARTIAL | crates/plugin-host/src/editor.lua:256 | CS_FairyEditor_View_Document.lua:90
CS.FairyEditor.View.Document | AdjustDepth | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:92
CS.FairyEditor.View.Document | CreateGroup | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:93
CS.FairyEditor.View.Document | DestroyGroup | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:94
CS.FairyEditor.View.Document | OpenGroup | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:96
CS.FairyEditor.View.Document | CloseGroup | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:98
CS.FairyEditor.View.Document | NotifyGroupRemoved | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:100
CS.FairyEditor.View.Document | HandleHotkey | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:102
CS.FairyEditor.View.Document | PickObject | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:107
CS.FairyEditor.View.Document | CancelPickObject | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:108
CS.FairyEditor.View.Document | EnterTimelineMode | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:110
CS.FairyEditor.View.Document | ExitTimelineMode | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:111
CS.FairyEditor.View.Document | RefreshTransition | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:112
CS.FairyEditor.View.Document | RefreshInspectors | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:114
CS.FairyEditor.View.Document | GetOutlineLocks | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:117
CS.FairyEditor.View.Document | SetTransitionProperty | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:121
CS.FairyEditor.View.Document | SetKeyFrameProperty | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:125
CS.FairyEditor.View.Document | SetKeyFrameValue | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:128
CS.FairyEditor.View.Document | SetKeyFramePathPos | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:133
CS.FairyEditor.View.Document | SetKeyFrameControlPointPos | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:139
CS.FairyEditor.View.Document | SetKeyFrameControlPointSmooth | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:143
CS.FairyEditor.View.Document | SetKeyFrame | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:147
CS.FairyEditor.View.Document | AddKeyFrames | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:150
CS.FairyEditor.View.Document | CreateKeyFrame | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:154
CS.FairyEditor.View.Document | AddKeyFrame | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:156
CS.FairyEditor.View.Document | RemoveKeyFrame | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:158
CS.FairyEditor.View.Document | RemoveKeyFrames | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:161
CS.FairyEditor.View.Document | UpdateTransition | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:163
CS.FairyEditor.View.Document | AddTransition | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:166
CS.FairyEditor.View.Document | RemoveTransition | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:168
CS.FairyEditor.View.Document | DuplicateTransition | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:172
CS.FairyEditor.View.Document | UpdateTransitions | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:174
CS.FairyEditor.View.Document | AddController | DIFFERENT | crates/plugin-host/src/editor.lua:164 | CS_FairyEditor_View_Document.lua:176
CS.FairyEditor.View.Document | UpdateController | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_Document.lua:179
CS.FairyEditor.View.Document | RemoveController | UNKNOWN | crates/plugin-host/src/editor.lua:169 | CS_FairyEditor_View_Document.lua:181
CS.FairyEditor.View.Document | SwitchPage | PARTIAL | crates/plugin-host/src/editor.lua:170 | CS_FairyEditor_View_Document.lua:185
CS.FairyEditor.View.DocumentView | AddFactory | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:11
CS.FairyEditor.View.DocumentView | RemoveFactory | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:13
CS.FairyEditor.View.DocumentView | FindDocument | UNKNOWN | crates/plugin-host/src/editor.lua:279 | CS_FairyEditor_View_DocumentView.lua:16
CS.FairyEditor.View.DocumentView | CloseDocuments | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:18
CS.FairyEditor.View.DocumentView | OpenDocument | PARTIAL | crates/plugin-host/src/editor.lua:280 | CS_FairyEditor_View_DocumentView.lua:22
CS.FairyEditor.View.DocumentView | SaveDocument | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:24
CS.FairyEditor.View.DocumentView | SaveAllDocuments | MISSING | DOC-SAVEALL | CS_FairyEditor_View_DocumentView.lua:25
CS.FairyEditor.View.DocumentView | CloseDocument | MISSING | DOC-CLOSE | CS_FairyEditor_View_DocumentView.lua:27
CS.FairyEditor.View.DocumentView | CloseAllDocuments | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:28
CS.FairyEditor.View.DocumentView | QueryToCloseDocument | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:30
CS.FairyEditor.View.DocumentView | QueryToCloseOtherDocuments | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:31
CS.FairyEditor.View.DocumentView | QueryToCloseAllDocuments | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:32
CS.FairyEditor.View.DocumentView | QueryToSaveAllDocuments | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:34
CS.FairyEditor.View.DocumentView | HasUnsavedDocuments | UNKNOWN | crates/plugin-host/src/editor.lua:281 | CS_FairyEditor_View_DocumentView.lua:36
CS.FairyEditor.View.DocumentView | UpdateTab | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:38
CS.FairyEditor.View.DocumentView | HandleHotkey | MISSING | 对应 Lua 表未注册该实例方法；不代表同等原生功能缺失 | CS_FairyEditor_View_DocumentView.lua:40
