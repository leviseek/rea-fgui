//! 组件构造序列化（rawData）写入器 —— 从 0 生成 `*_fui.bytes` 的 component 子缓冲。
//!
//! 格式参考官方在线编辑器的 `openfairygui-backend-browser.js`（`encodeComponent` 一族，
//! 只读参考，见 `docs/publish-write.md` §6.1）：
//! - 8 个 block（0 头 / 1 控制器 / 2 显示列表 / 3 关系 / 4 高级属性 / 5 过渡 / 6 扩展 / 7 滚动面板）；
//! - 块偏移 u32 相对本 buffer 起点；字符串走包的字符串表（`writeS`）。
//!
//! 本文件先落地 block 框架 + 头 + 空显示列表（用 `Builder/ViewGrid_content` 的
//! 73 字节官方 rawData 做逐字节回归），后续按 §6.1 逐块补齐。

use std::collections::HashMap;

pub const NULL_STRING_INDEX: u16 = 0xfffe;
pub const EMPTY_STRING_INDEX: u16 = 0xfffd;
pub const BLOCK_COUNT: u8 = 8;

/// 大端写入缓冲 + 字符串表（与官方 `WriteBuffer` 同语义：可回填块偏移）。
#[derive(Default, Clone)]
pub struct WriteBuffer {
    buf: Vec<u8>,
    pos: usize,
    strings: Vec<String>,
    map: HashMap<String, u16>,
    /// from-xml 建表模式：text/tooltip/customData/list title 按官方 no-cache 语义追加。
    /// 借用官方表的回归测试保持 false（用表里的已有序号）。
    pub strict_order: bool,
}

impl WriteBuffer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn pos(&self) -> usize {
        self.pos
    }
    /// 移动写指针（不截断；与官方 `buf.pos = ...` 一致，用于回填块偏移）。
    pub fn set_pos(&mut self, p: usize) {
        self.pos = p;
    }
    pub fn into_vec(self) -> Vec<u8> {
        self.buf
    }
    pub fn strings(&self) -> &[String] {
        &self.strings
    }
    fn put(&mut self, bytes: &[u8]) {
        let end = self.pos + bytes.len();
        if self.buf.len() < end {
            self.buf.resize(end, 0);
        }
        self.buf[self.pos..end].copy_from_slice(bytes);
        self.pos = end;
    }
    pub fn write_u8(&mut self, v: u8) {
        self.put(&[v]);
    }
    pub fn write_bool(&mut self, v: bool) {
        self.put(&[if v { 1 } else { 0 }]);
    }
    pub fn write_u16(&mut self, v: u16) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_i16(&mut self, v: i16) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_u32(&mut self, v: u32) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_i32(&mut self, v: i32) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_f32(&mut self, v: f32) {
        self.put(&v.to_be_bytes());
    }
    pub fn write_bytes(&mut self, b: &[u8]) {
        self.put(b);
    }
    /// 注册字符串并返回下标（null → 0xfffe，空串 → 0xfffd）。
    pub fn add_string(&mut self, s: Option<&str>) -> u16 {
        match s {
            None => NULL_STRING_INDEX,
            Some("") => EMPTY_STRING_INDEX,
            Some(v) => {
                if let Some(&i) = self.map.get(v) {
                    return i;
                }
                let i = self.strings.len() as u16;
                self.strings.push(v.to_string());
                self.map.insert(v.to_string(), i);
                i
            }
        }
    }
    /// 用外部（官方）字符串表预填：测试里借用官方包的字符串表，验证 rawData 结构；
    /// 生产路径后续由包级编码器按官方写入顺序建表。
    pub fn preload_strings(&mut self, strings: &[String]) {
        for (i, s) in strings.iter().enumerate() {
            if s.is_empty() {
                continue;
            }
            self.map.entry(s.clone()).or_insert(i as u16);
        }
        self.strings = strings.to_vec();
    }
    /// 测试用：覆盖某个字符串的字典下标（官方字典对重复串可能指向后一次出现）。
    pub fn set_string_index(&mut self, s: &str, index: u16) {
        self.map.insert(s.to_string(), index);
    }
    /// 官方 `writeS`：写字符串表下标。
    pub fn write_s(&mut self, s: Option<&str>) {
        self.write_s_idx(s);
    }

    /// 写 S 字段并返回下标；容器层需要把它记入 `Package::s_indices`。
    pub fn write_s_idx(&mut self, s: Option<&str>) -> u16 {
        let i = self.add_string(s);
        self.write_u16(i);
        i
    }
    /// 官方 `writeSEx`：`no_cache` 时强制新增表项，`empty_as_null` 时空串也记 null。
    pub fn write_sex(&mut self, s: Option<&str>, no_cache: bool, empty_as_null: bool) {
        match s {
            None => self.write_u16(NULL_STRING_INDEX),
            Some("") if empty_as_null => self.write_u16(NULL_STRING_INDEX),
            Some(v) => {
                if no_cache {
                    let i = self.strings.len() as u16;
                    self.strings.push(v.to_string());
                    self.write_u16(i);
                } else {
                    let i = self.add_string(Some(v));
                    self.write_u16(i);
                }
            }
        }
    }
}

/// 组件的头/空块骨架（第一片：无显示列表、无控制器/关系/过渡/扩展）。
#[derive(Debug, Clone, Default)]
pub struct ComponentDef {
    pub width: i32,
    pub height: i32,
    pub min_width: i32,
    pub max_width: i32,
    pub min_height: i32,
    pub max_height: i32,
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub pivot_as_anchor: bool,
    /// 上,下,左,右
    pub margin: Option<[i32; 4]>,
    /// 0 visible / 1 hidden / 2 scroll
    pub overflow: u8,
    pub clip_soft_x: i32,
    pub clip_soft_y: i32,
    pub custom_data: Option<String>,
    pub opaque: bool,
    /// 格式版本（包 version；>=5 才写 addedToStage/removedFromStage 音效）
    pub version: i32,
    /// 显示列表（block2）
    pub children: Vec<ChildDef>,
    /// 控制器（block1）
    pub controllers: Vec<ControllerDef>,
    /// 组件扩展（block6；None = 不写）
    pub extension: Option<ExtensionDef>,
    /// 组件级关系（block3，target 是子节点 id）
    pub relations: Vec<RelationDef>,
    /// 组件级滚动面板（block7，overflow==2 时写）
    pub scroll: ScrollPaneDef,
    /// 过渡（block5）
    pub transitions: Vec<TransitionDef>,
    /// 像素命中：掩码图片 id + 子图片在组件内的偏移（官方 `hitTest` 属性）
    pub hit_test: Option<HitTestDef>,
}

#[derive(Debug, Clone, Default)]
pub struct HitTestDef {
    pub image: String,
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Default)]
pub struct TransitionDef {
    pub name: String,
    pub options: i32,
    pub auto_play: bool,
    pub auto_play_times: i32,
    pub auto_play_delay: f32,
    pub fps: i32,
    pub items: Vec<TransitionItemDef>,
}

#[derive(Debug, Clone, Default)]
pub struct TransitionItemDef {
    pub action_type: u8,
    pub time: i32,
    pub target: Option<String>,
    pub label: Option<String>,
    pub tween: bool,
    pub duration: i32,
    pub ease: u8,
    pub repeat: i32,
    pub yoyo: bool,
    pub end_label: Option<String>,
    pub path: Vec<fgui_model::motion_path::PathKnot>,
    pub start_value: Option<String>,
    pub end_value: Option<String>,
}

/// 控制器（官方 `_writeControllers`）
#[derive(Debug, Clone, Default)]
pub struct ControllerDef {
    pub name: String,
    pub auto_radio_group_depth: bool,
    pub pages: Vec<(String, String)>,
    pub actions: Vec<ActionDef>,
}

/// 控制器动作（官方 `_writeControllers` 的 action switch）
#[derive(Debug, Clone, Default)]
pub struct ActionDef {
    pub action_type: u8,
    pub from_page: Vec<String>,
    pub to_page: Vec<String>,
    pub transition_name: Option<String>,
    pub play_times: i32,
    pub delay: f32,
    pub stop_on_exit: bool,
    pub object_id: Option<String>,
    pub controller_name: Option<String>,
    pub target_page: Option<String>,
}

/// 组件扩展块（block6，官方 `_writeExtensionDef`）
#[derive(Debug, Clone)]
pub enum ExtensionDef {
    Button {
        mode: u8,
        sound: Option<String>,
        volume: f32,
        down_effect: u8,
        down_effect_value: f32,
    },
    Label,
    ComboBox {
        dropdown: Option<String>,
    },
    ProgressBar {
        title_type: u8,
        reverse: bool,
    },
    Slider {
        title_type: u8,
        reverse: bool,
        whole_numbers: bool,
        change_on_click: bool,
    },
    ScrollBar {
        fixed_grip_size: bool,
    },
}

/// 一条关系（子节点/组件级共用）：target 为空 = 父容器，type 见官方 `RELATION_TYPE_MAP`
#[derive(Debug, Clone, Default)]
pub struct RelationDef {
    pub target: Option<String>,
    pub rtype: u8,
    pub use_percent: bool,
}

/// 显示列表子节点（本轮：普通字段 + 图片/文本/图形专有字段的默认值）
#[derive(Debug, Clone)]
pub struct ChildDef {
    pub obj_type: u8,
    pub src: Option<String>,
    pub pkg_id: Option<String>,
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub min_width: i32,
    pub max_width: i32,
    pub min_height: i32,
    pub max_height: i32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub skew_x: f32,
    pub skew_y: f32,
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub pivot_as_anchor: bool,
    pub alpha: f32,
    pub rotation: f32,
    pub visible: bool,
    pub touchable: bool,
    pub grayed: bool,
    pub blend_mode: u8,
    pub filter: Option<[f32; 4]>,
    pub custom_data: Option<String>,
    pub tooltips: Option<String>,
    /// -1 = 无组
    pub group_index: i16,
    pub gears: Vec<GearDef>,
    pub relations: Vec<RelationDef>,
    /// 子块 4（GComponent/GList/... 专有）是否写出；本轮为空
    pub block4: bool,
    /// 列表类（overflow=2 时的滚动面板 / items）——本轮不写
    pub is_list_like: bool,
    pub is_tree: bool,
    /// 子节点专有字段（本轮实现 image 的 3 字节）
    pub kind: ChildKind,
    /// GComponent 子节点上的扩展实例数据（<Button title=.../> 等）
    pub ext_instance: Option<ExtensionInstanceDef>,
    /// GList/GTree 专有设置（block5 设置 + block7 滚动 + block8 items）
    pub list: Option<ListDef>,
    /// 子组件实例的控制器覆盖（controller="name,page,..."）
    pub page_controller: Option<String>,
    pub controller_overrides: Vec<(String, String)>,
    /// 子组件资源文件名（用于解析实例 controller 在子组件里的索引）
    pub file_name: Option<String>,
    /// GTextInput 的 block4（prompt/restrict/maxLength/keyboardType/password）
    pub text_input: Option<TextInputDef>,
}

#[derive(Debug, Clone, Default)]
pub struct ComboBoxItemDef {
    pub title: Option<String>,
    pub value: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TextInputDef {
    pub prompt: Option<String>,
    pub restrict: Option<String>,
    pub max_length: i32,
    pub keyboard_type: i32,
    pub password: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ListDef {
    pub layout: u8,
    pub selection_mode: u8,
    pub align: u8,
    pub valign: u8,
    pub line_gap: i16,
    pub column_gap: i16,
    pub line_count: i16,
    pub column_count: i16,
    pub auto_resize_item: bool,
    pub children_render_order: u8,
    pub apex_index: i16,
    pub margin: Option<[i32; 4]>,
    pub overflow: u8,
    pub clip_softness: Option<[i32; 2]>,
    pub scroll_item_to_view_on_click: bool,
    pub fold_invisible_items: bool,
    pub default_item: Option<String>,
    pub items: Vec<ListItemDef>,
    pub selection_controller: Option<String>,
    pub indent: i32,
    pub click_to_expand: u8,
    pub scroll: ScrollPaneDef,
}

#[derive(Debug, Clone, Default)]
pub struct ListItemDef {
    pub url: Option<String>,
    pub title: Option<String>,
    pub selected_title: Option<String>,
    pub icon: Option<String>,
    pub selected_icon: Option<String>,
    pub name: Option<String>,
    pub controllers: String,
    pub level: u8,
}

#[derive(Debug, Clone, Default)]
pub struct ScrollPaneDef {
    pub scroll_type: u8,
    pub scroll_bar_display: u8,
    pub scroll_bar_flags: i32,
    pub margin: Option<[i32; 4]>,
    pub vt_scroll_bar_res: Option<String>,
    pub hz_scroll_bar_res: Option<String>,
    pub header_res: Option<String>,
    pub footer_res: Option<String>,
}

/// 嵌套组件实例上的扩展属性（官方 `_writeExtensionInstanceData`）
#[derive(Debug, Clone)]
pub enum ExtensionInstanceDef {
    Label {
        title: Option<String>,
        icon: Option<String>,
        title_color: Option<String>,
        title_font_size: i32,
        prompt: Option<String>,
        restrict: Option<String>,
        max_length: i32,
        keyboard_type: i32,
        password: bool,
        sound: Option<String>,
        sound_volume: f32,
    },
    ComboBox {
        title: Option<String>,
        icon: Option<String>,
        title_color: Option<String>,
        visible_item_count: i32,
        popup_direction: u8,
        selection_controller: Option<String>,
        sound: Option<String>,
        sound_volume: f32,
        items: Vec<ComboBoxItemDef>,
    },
    ProgressBar {
        value: i32,
        max: i32,
        min: i32,
        sound: Option<String>,
        sound_volume: f32,
    },
    Slider {
        value: i32,
        max: i32,
        min: i32,
    },
    Button {
        title: Option<String>,
        selected_title: Option<String>,
        icon: Option<String>,
        selected_icon: Option<String>,
        title_color: Option<String>,
        title_font_size: i32,
        controller: Option<String>,
        page: Option<String>,
        sound: Option<String>,
        sound_volume: f32,
        checked: bool,
    },
}

#[derive(Debug, Clone, Default)]
pub enum ChildKind {
    #[default]
    None,
    Image {
        has_color: bool,
        color: [u8; 4],
        flip: u8,
        fill_method: u8,
        fill_origin: u8,
        fill_clockwise: bool,
        fill_amount: f32,
    },
    Text {
        font: Option<String>,
        font_size: i16,
        color: [u8; 4],
        align: u8,
        valign: u8,
        leading: i16,
        letter_spacing: i16,
        ubb: bool,
        auto_size: u8,
        underline: bool,
        italic: bool,
        bold: bool,
        single_line: bool,
        stroke: Option<([u8; 4], f32)>,
        shadow: Option<([u8; 4], f32, f32)>,
        strikethrough: bool,
        face_dilate: f32,
        outline_softness: f32,
        underlay_softness: f32,
        vars: bool,
        text: Option<String>,
    },
    Graph {
        graph_type: u8,
        line_size: i32,
        line_color: [u8; 4],
        fill_color: [u8; 4],
        corner: Option<[f32; 4]>,
        points: Vec<f32>,
        sides: i16,
        start_angle: f32,
        distances: Vec<f32>,
    },
    Group {
        layout: u8,
        line_gap: i32,
        column_gap: i32,
        exclude_invisibles: bool,
        auto_size_disabled: bool,
        main_grid_index: i16,
    },
    Loader {
        url: Option<String>,
        align: u8,
        valign: u8,
        fill: u8,
        shrink_only: bool,
        auto_size: bool,
        playing: bool,
        frame: i32,
        color: Option<[u8; 4]>,
        fill_method: u8,
        fill_origin: u8,
        fill_clockwise: bool,
        fill_amount: f32,
        use_resize: bool,
    },
}

/// 齿轮（官方 `_writeGear`）：pages 逗号分隔、values 竖线分隔、同一个默认值
#[derive(Debug, Clone, Default)]
pub struct GearDef {
    pub gear_type: u8,
    pub controller: Option<String>,
    pub pages: String,
    pub values: String,
    pub default_value: String,
    pub tween: bool,
    pub ease_type: u8,
    pub tween_duration: f32,
    pub tween_delay: f32,
    pub positions_in_percent: bool,
    pub condition: u8,
}

impl Default for ChildDef {
    fn default() -> Self {
        ChildDef {
            obj_type: 0,
            src: None,
            pkg_id: None,
            id: String::new(),
            name: String::new(),
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            min_width: 0,
            max_width: 0,
            min_height: 0,
            max_height: 0,
            scale_x: 1.0,
            scale_y: 1.0,
            skew_x: 0.0,
            skew_y: 0.0,
            pivot_x: 0.0,
            pivot_y: 0.0,
            pivot_as_anchor: false,
            alpha: 1.0,
            rotation: 0.0,
            visible: true,
            touchable: true,
            grayed: false,
            blend_mode: 0,
            filter: None,
            custom_data: None,
            tooltips: None,
            group_index: -1,
            gears: Vec::new(),
            relations: Vec::new(),
            block4: false,
            is_list_like: false,
            is_tree: false,
            kind: ChildKind::None,
            ext_instance: None,
            list: None,
            page_controller: None,
            controller_overrides: Vec::new(),
            file_name: None,
            text_input: None,
        }
    }
}

/// 组件 rawData（块 0–5 + 空扩展/滚动面板）；字符串表由 `buf` 携带。
pub fn encode_component(def: &ComponentDef, strings: &mut WriteBuffer) -> Vec<u8> {
    // 组件缓冲从 0 开始写，但字符串表跨组件累计（官方包级编码器语义）。
    let mut buf = strings.clone();
    buf.buf.clear();
    buf.pos = 0;
    let index_table_pos = buf.pos();
    buf.write_u8(BLOCK_COUNT);
    buf.write_u8(0);
    let offsets_pos = buf.pos();
    for _ in 0..BLOCK_COUNT {
        buf.write_u32(0);
    }

    let block0 = buf.pos() - index_table_pos;
    write_header(&mut buf, def);
    let block1 = buf.pos() - index_table_pos;
    write_controllers(&mut buf, def);
    let block2 = buf.pos() - index_table_pos;
    write_display_list(&mut buf, def);
    let block3 = buf.pos() - index_table_pos;
    write_relations(&mut buf, &def.relations, &def.children);
    let block4 = buf.pos() - index_table_pos;
    write_advanced(&mut buf, def);
    let block5 = buf.pos() - index_table_pos;
    write_transitions(&mut buf, def);
    // block6 扩展定义、block7 滚动面板：本片为空
    let block6_start = buf.pos();
    write_extension(&mut buf, def);
    // 官方：有扩展类型时即使 Label 这类零字节扩展也把偏移指到当前位置（end）；无扩展才为 0
    let block6 = if def.extension.is_some() {
        block6_start as u32
    } else {
        0
    };
    let block7 = if def.overflow == 2 {
        let start = buf.pos();
        write_scroll_pane_def(&mut buf, &def.scroll);
        start as u32
    } else {
        0
    };

    let saved = buf.pos();
    buf.set_pos(offsets_pos);
    for off in [
        block0 as u32,
        block1 as u32,
        block2 as u32,
        block3 as u32,
        block4 as u32,
        block5 as u32,
        block6,
        block7,
    ] {
        buf.write_u32(off);
    }
    buf.set_pos(saved);
    strings.strings = buf.strings.clone();
    strings.map = buf.map.clone();
    buf.into_vec()
}

/// 带外部字符串表（官方包）的测试/对照入口。
pub fn encode_component_pre(def: &ComponentDef, preload: &[String]) -> Vec<u8> {
    let mut strings = WriteBuffer::new();
    strings.preload_strings(preload);
    encode_component(def, &mut strings)
}

fn write_display_list(buf: &mut WriteBuffer, def: &ComponentDef) {
    buf.write_i16(def.children.len() as i16);
    for child in &def.children {
        write_child(buf, child, def);
    }
}

fn write_child(buf: &mut WriteBuffer, child: &ChildDef, def: &ComponentDef) {
    let blocks: u8 = if child.is_list_like {
        if child.is_tree {
            10
        } else {
            9
        }
    } else {
        7
    };
    let child_start = buf.pos();
    buf.write_i16(0);
    let index_pos = buf.pos();
    buf.write_u8(blocks);
    buf.write_u8(1);
    let offsets_pos = buf.pos();
    for _ in 0..blocks {
        buf.write_u16(0);
    }
    let mut cb: Vec<u16> = Vec::new();
    cb.push((buf.pos() - index_pos) as u16); // cb0
    buf.write_u8(child.obj_type);
    buf.write_s(child.src.as_deref());
    buf.write_s(child.pkg_id.as_deref());
    buf.write_s(Some(child.id.as_str()));
    buf.write_s(Some(child.name.as_str()));
    buf.write_i32(child.x);
    buf.write_i32(child.y);
    let has_size = child.width > 0 || child.height > 0;
    buf.write_bool(has_size);
    if has_size {
        buf.write_i32(child.width);
        buf.write_i32(child.height);
    }
    let has_restrict = child.min_width != 0
        || child.max_width != 0
        || child.min_height != 0
        || child.max_height != 0;
    buf.write_bool(has_restrict);
    if has_restrict {
        for v in [
            child.min_width,
            child.max_width,
            child.min_height,
            child.max_height,
        ] {
            buf.write_i32(v);
        }
    }
    let has_scale = child.scale_x != 1.0 || child.scale_y != 1.0;
    buf.write_bool(has_scale);
    if has_scale {
        buf.write_f32(child.scale_x);
        buf.write_f32(child.scale_y);
    }
    let has_skew = child.skew_x != 0.0 || child.skew_y != 0.0;
    buf.write_bool(has_skew);
    if has_skew {
        buf.write_f32(child.skew_x);
        buf.write_f32(child.skew_y);
    }
    let has_pivot = child.pivot_x != 0.0 || child.pivot_y != 0.0;
    buf.write_bool(has_pivot);
    if has_pivot {
        buf.write_f32(child.pivot_x);
        buf.write_f32(child.pivot_y);
        buf.write_bool(child.pivot_as_anchor);
    }
    buf.write_f32(child.alpha);
    buf.write_f32(child.rotation);
    buf.write_bool(child.visible);
    buf.write_bool(child.touchable);
    buf.write_bool(child.grayed);
    buf.write_u8(child.blend_mode);
    buf.write_u8(if child.filter.is_some() { 1 } else { 0 });
    if let Some(f) = child.filter {
        for v in f {
            buf.write_f32(v);
        }
    }
    if buf.strict_order {
        buf.write_sex(child.custom_data.as_deref(), true, true);
    } else {
        buf.write_s(child.custom_data.as_deref());
    }
    cb.push((buf.pos() - index_pos) as u16); // cb1
    if buf.strict_order {
        buf.write_sex(child.tooltips.as_deref(), true, true);
    } else {
        buf.write_s(child.tooltips.as_deref());
    }
    buf.write_i16(child.group_index);
    cb.push((buf.pos() - index_pos) as u16); // cb2
    buf.write_i16(child.gears.len() as i16);
    for gear in &child.gears {
        let gear_start = buf.pos();
        buf.write_i16(0);
        buf.write_u8(gear.gear_type);
        write_gear(buf, gear, &def.controllers, def.version);
        let gear_end = buf.pos();
        let saved = buf.pos();
        buf.set_pos(gear_start);
        buf.write_i16((gear_end - gear_start - 2) as i16);
        buf.set_pos(saved);
    }
    cb.push((buf.pos() - index_pos) as u16); // cb3
    write_relations(buf, &child.relations, &def.children);
    // 官方 cb4 = block4 的**起点**（在写 block4 之前取），cb5 = block4 结束
    let cb4 = if child.block4 {
        (buf.pos() - index_pos) as u16
    } else {
        0
    };
    if child.block4 {
        if let Some(ti) = &child.text_input {
            write_child_block4_text_input(buf, ti);
        } else {
            write_child_block4(buf, child, def);
        }
    }
    cb.push(cb4); // cb4
    cb.push((buf.pos() - index_pos) as u16); // cb5（专有块的起点）
    if let Some(list) = &child.list {
        write_list_settings(buf, list);
    } else {
        write_child_specific(buf, child, def.version);
    }
    cb.push((buf.pos() - index_pos) as u16); // cb6（专有块结束）
    if child.is_list_like {
        let idx = child
            .list
            .as_ref()
            .and_then(|l| l.selection_controller.as_deref())
            .and_then(|n| def.controllers.iter().position(|c| c.name == n))
            .map(|i| i as i16)
            .unwrap_or(-1);
        buf.write_i16(idx);
    } else {
        write_child_after_add(buf, child, def);
    }
    if child.is_list_like {
        let list = child.list.as_ref();
        let overflow = list.map(|l| l.overflow).unwrap_or(0);
        let mut cb7 = 0u16;
        if overflow == 2 {
            cb7 = (buf.pos() - index_pos) as u16;
            write_scroll_pane(buf, list.unwrap());
        }
        cb.push(cb7);
        let cb8 = (buf.pos() - index_pos) as u16;
        if let Some(l) = list {
            write_list_items(buf, l, child.is_tree, def.version);
        }
        cb.push(cb8);
        if child.is_tree {
            let cb9 = (buf.pos() - index_pos) as u16;
            if let Some(l) = list {
                buf.write_i32(l.indent);
                buf.write_u8(l.click_to_expand);
            }
            cb.push(cb9);
        }
    }
    let end = buf.pos();
    let saved = buf.pos();
    buf.set_pos(offsets_pos);
    for off in &cb {
        buf.write_u16(*off);
    }
    buf.set_pos(saved);
    buf.set_pos(child_start);
    buf.write_i16((end - index_pos) as i16);
    buf.set_pos(end);
}

fn write_child_block4_text_input(buf: &mut WriteBuffer, ti: &TextInputDef) {
    buf.write_sex(ti.prompt.as_deref(), false, true);
    buf.write_sex(ti.restrict.as_deref(), false, true);
    buf.write_i32(ti.max_length);
    buf.write_i32(ti.keyboard_type);
    buf.write_bool(ti.password);
}

fn write_child_block4(buf: &mut WriteBuffer, child: &ChildDef, def: &ComponentDef) {
    let index = child
        .page_controller
        .as_deref()
        .and_then(|name| def.controllers.iter().position(|c| c.name == name))
        .and_then(|i| i16::try_from(i).ok())
        .unwrap_or(-1);
    buf.write_i16(index);
    buf.write_i16(child.controller_overrides.len() as i16);
    for (name, page) in &child.controller_overrides {
        buf.write_s(Some(name.as_str()));
        buf.write_s(Some(page.as_str()));
    }
    buf.write_i16(0);
}

fn write_child_specific(buf: &mut WriteBuffer, child: &ChildDef, version: i32) {
    match &child.kind {
        ChildKind::None => {}
        ChildKind::Image {
            has_color,
            color,
            flip,
            fill_method,
            fill_origin,
            fill_clockwise,
            fill_amount,
        } => {
            buf.write_bool(*has_color);
            if *has_color {
                write_color(buf, *color);
            }
            buf.write_u8(*flip);
            buf.write_u8(*fill_method);
            if *fill_method != 0 {
                buf.write_u8(*fill_origin);
                buf.write_bool(*fill_clockwise);
                buf.write_f32(*fill_amount);
            }
        }
        ChildKind::Text {
            font,
            font_size,
            color,
            align,
            valign,
            leading,
            letter_spacing,
            ubb,
            auto_size,
            underline,
            italic,
            bold,
            single_line,
            stroke,
            shadow,
            strikethrough,
            face_dilate,
            outline_softness,
            underlay_softness,
            vars,
            ..
        } => {
            buf.write_s(font.as_deref());
            buf.write_i16(*font_size);
            write_color(buf, *color);
            buf.write_u8(*align);
            buf.write_u8(*valign);
            buf.write_i16(*leading);
            buf.write_i16(*letter_spacing);
            buf.write_bool(*ubb);
            buf.write_u8(*auto_size);
            buf.write_bool(*underline);
            buf.write_bool(*italic);
            buf.write_bool(*bold);
            buf.write_bool(*single_line);
            buf.write_bool(stroke.is_some());
            if let Some((c, size)) = stroke {
                write_color(buf, *c);
                buf.write_f32(*size);
            }
            buf.write_bool(shadow.is_some());
            if let Some((c, dx, dy)) = shadow {
                write_color(buf, *c);
                buf.write_f32(*dx);
                buf.write_f32(*dy);
            }
            buf.write_bool(*vars);
            if version >= 3 {
                buf.write_bool(*strikethrough);
                buf.write_f32(*face_dilate);
                buf.write_f32(*outline_softness);
                buf.write_f32(*underlay_softness);
            }
        }
        ChildKind::Graph {
            graph_type,
            line_size,
            line_color,
            fill_color,
            corner,
            points,
            sides,
            start_angle,
            distances,
        } => {
            if *graph_type == 0 {
                buf.write_i32(*line_size);
                write_color(buf, *line_color);
                write_color(buf, *fill_color);
                buf.write_bool(false);
            } else {
                buf.write_u8(*graph_type);
                buf.write_i32(*line_size);
                write_color(buf, *line_color);
                write_color(buf, *fill_color);
                buf.write_bool(corner.is_some());
                if let Some(c) = corner {
                    for v in c {
                        buf.write_f32(*v);
                    }
                }
                if *graph_type == 3 {
                    buf.write_i16(points.len() as i16);
                    for p in points {
                        buf.write_f32(*p);
                    }
                }
                if *graph_type == 4 {
                    buf.write_i16(*sides);
                    buf.write_f32(*start_angle);
                    buf.write_i16(distances.len() as i16);
                    for d in distances {
                        buf.write_f32(*d);
                    }
                }
            }
        }
        ChildKind::Group {
            layout,
            line_gap,
            column_gap,
            exclude_invisibles,
            auto_size_disabled,
            main_grid_index,
        } => {
            buf.write_u8(*layout);
            buf.write_i32(*line_gap);
            buf.write_i32(*column_gap);
            buf.write_bool(*exclude_invisibles);
            buf.write_bool(*auto_size_disabled);
            buf.write_i16(*main_grid_index);
        }
        ChildKind::Loader {
            url,
            align,
            valign,
            fill,
            shrink_only,
            auto_size,
            playing,
            frame,
            color,
            fill_method,
            fill_origin,
            fill_clockwise,
            fill_amount,
            use_resize,
        } => {
            buf.write_s(url.as_deref());
            buf.write_u8(*align);
            buf.write_u8(*valign);
            buf.write_u8(*fill);
            buf.write_bool(*shrink_only);
            buf.write_bool(*auto_size);
            buf.write_bool(false);
            buf.write_bool(*playing);
            buf.write_i32(*frame);
            buf.write_bool(color.is_some());
            if let Some(c) = color {
                write_color(buf, *c);
            }
            buf.write_u8(*fill_method);
            if *fill_method != 0 {
                buf.write_u8(*fill_origin);
                buf.write_bool(*fill_clockwise);
                buf.write_f32(*fill_amount);
            }
            if version >= 7 {
                buf.write_bool(*use_resize);
            }
        }
    }
}

pub(crate) fn parse_color_argb(s: &str) -> [u8; 4] {
    let h = s.trim().trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
    match h.len() {
        8 => [byte(2), byte(4), byte(6), byte(0)],
        6 => [byte(0), byte(2), byte(4), 0xff],
        _ => [0xff, 0xff, 0xff, 0xff],
    }
}

fn write_relations(buf: &mut WriteBuffer, rels: &[RelationDef], siblings: &[ChildDef]) {
    // 按 target 分组、保留首次出现顺序（官方 Map 语义）
    let mut groups: Vec<(Option<String>, Vec<&RelationDef>)> = Vec::new();
    for rel in rels {
        if let Some(g) = groups.iter_mut().find(|(t, _)| t == &rel.target) {
            g.1.push(rel);
        } else {
            groups.push((rel.target.clone(), vec![rel]));
        }
    }
    buf.write_u8(groups.len() as u8);
    for (target, pairs) in groups {
        let idx = match &target {
            None => -1,
            Some(t) => siblings
                .iter()
                .position(|c| &c.id == t)
                .map(|i| i as i16)
                .unwrap_or_else(|| t.parse::<i16>().unwrap_or(-1)),
        };
        buf.write_i16(idx);
        buf.write_u8(pairs.len() as u8);
        for p in pairs {
            buf.write_u8(p.rtype);
            buf.write_bool(p.use_percent);
        }
    }
}

fn write_child_after_add(buf: &mut WriteBuffer, child: &ChildDef, def: &ComponentDef) {
    if let ChildKind::Text { text, .. } = &child.kind {
        if buf.strict_order {
            buf.write_sex(text.as_deref(), true, true);
        } else {
            buf.write_s(text.as_deref());
        }
    }
    if let Some(inst) = &child.ext_instance {
        match inst {
            ExtensionInstanceDef::ComboBox {
                title,
                icon,
                title_color,
                visible_item_count,
                popup_direction,
                selection_controller,
                sound,
                sound_volume,
                items,
            } => {
                buf.write_u8(13);
                buf.write_i16(items.len() as i16);
                for item in items {
                    let start = buf.pos();
                    buf.write_i16(0);
                    if buf.strict_order {
                        buf.write_sex(item.title.as_deref(), true, false);
                    } else {
                        buf.write_s(item.title.as_deref());
                    }
                    buf.write_sex(item.value.as_deref(), false, false);
                    buf.write_s(item.icon.as_deref());
                    let end = buf.pos();
                    let saved = buf.pos();
                    buf.set_pos(start);
                    buf.write_i16((end - start - 2) as i16);
                    buf.set_pos(saved);
                }
                if buf.strict_order {
                    buf.write_sex(title.as_deref(), true, true);
                } else {
                    buf.write_s(title.as_deref());
                }
                buf.write_s(icon.as_deref());
                buf.write_bool(title_color.is_some());
                if let Some(c) = title_color {
                    write_color(buf, parse_color(c));
                }
                buf.write_i32(*visible_item_count);
                buf.write_u8(*popup_direction);
                let sc = selection_controller
                    .as_deref()
                    .and_then(|n| {
                        if let Some(rest) = n.strip_prefix('#') {
                            rest.parse::<i16>().ok()
                        } else {
                            def.controllers
                                .iter()
                                .position(|c| c.name == n)
                                .map(|i| i as i16)
                        }
                    })
                    .unwrap_or(-1);
                buf.write_i16(sc);
                if def.version >= 5 {
                    buf.write_s(sound.as_deref());
                    buf.write_f32(*sound_volume);
                }
            }
            ExtensionInstanceDef::ProgressBar {
                value,
                max,
                min,
                sound,
                sound_volume,
            } => {
                buf.write_u8(14);
                buf.write_i32(*value);
                buf.write_i32(*max);
                buf.write_i32(*min);
                if def.version >= 5 {
                    buf.write_s(sound.as_deref());
                    buf.write_f32(*sound_volume);
                }
            }
            ExtensionInstanceDef::Slider { value, max, min } => {
                buf.write_u8(15);
                buf.write_i32(*value);
                buf.write_i32(*max);
                buf.write_i32(*min);
            }
            ExtensionInstanceDef::Button {
                title,
                selected_title,
                icon,
                selected_icon,
                title_color,
                title_font_size,
                controller,
                page,
                sound,
                sound_volume,
                checked,
            } => {
                buf.write_u8(12);
                if buf.strict_order {
                    buf.write_sex(title.as_deref(), true, true);
                    buf.write_sex(selected_title.as_deref(), true, true);
                } else {
                    buf.write_s(title.as_deref());
                    buf.write_s(selected_title.as_deref());
                }
                buf.write_s(icon.as_deref());
                buf.write_s(selected_icon.as_deref());
                buf.write_bool(title_color.is_some());
                if let Some(c) = title_color {
                    write_color(buf, parse_color(c));
                }
                buf.write_i32(*title_font_size);
                let idx = controller
                    .as_deref()
                    .and_then(|n| {
                        if let Some(rest) = n.strip_prefix('#') {
                            rest.parse::<i16>().ok()
                        } else {
                            def.controllers
                                .iter()
                                .position(|c| c.name == n)
                                .map(|i| i as i16)
                        }
                    })
                    .unwrap_or(-1);
                buf.write_i16(idx);
                buf.write_s(page.as_deref());
                buf.write_s(sound.as_deref());
                if *sound_volume != 1.0 {
                    buf.write_bool(true);
                    buf.write_f32(*sound_volume);
                } else {
                    buf.write_bool(false);
                }
                buf.write_bool(*checked);
            }
            ExtensionInstanceDef::Label {
                title,
                icon,
                title_color,
                title_font_size,
                prompt,
                restrict,
                max_length,
                keyboard_type,
                password,
                sound,
                sound_volume,
            } => {
                buf.write_u8(11);
                if buf.strict_order {
                    buf.write_sex(title.as_deref(), true, true);
                } else {
                    buf.write_s(title.as_deref());
                }
                buf.write_s(icon.as_deref());
                buf.write_bool(title_color.is_some());
                if let Some(c) = title_color {
                    write_color(buf, parse_color(c));
                }
                buf.write_i32(*title_font_size);
                // 官方 GLabel.Setup_AfterAdd：bool hasInput；true 读 13 字节输入块，
                // false 则 Skip(13) —— 说明 writer 无条件写这 13 字节。
                let has_input = prompt.is_some()
                    || restrict.is_some()
                    || *max_length != 0
                    || *keyboard_type != 0
                    || *password;
                buf.write_bool(has_input);
                if has_input {
                    if buf.strict_order {
                        buf.write_sex(prompt.as_deref(), true, true);
                        buf.write_sex(restrict.as_deref(), true, true);
                    } else {
                        buf.write_sex(prompt.as_deref(), false, true);
                        buf.write_sex(restrict.as_deref(), false, true);
                    }
                    buf.write_i32(*max_length);
                    buf.write_i32(*keyboard_type);
                    buf.write_bool(*password);
                }
                if def.version >= 5 {
                    buf.write_s(sound.as_deref());
                    buf.write_f32(*sound_volume);
                }
            }
        }
    }
}

fn write_color(buf: &mut WriteBuffer, c: [u8; 4]) {
    buf.write_bytes(&c);
}

fn write_controllers(buf: &mut WriteBuffer, def: &ComponentDef) {
    buf.write_i16(def.controllers.len() as i16);
    for ctrl in &def.controllers {
        let start = buf.pos();
        buf.write_i16(0);
        let index_pos = buf.pos();
        buf.write_u8(3);
        buf.write_u8(1);
        let offsets_pos = buf.pos();
        for _ in 0..3 {
            buf.write_u16(0);
        }
        let cb0 = (buf.pos() - index_pos) as u16;
        buf.write_s(Some(ctrl.name.as_str()));
        buf.write_bool(ctrl.auto_radio_group_depth);
        let cb1 = (buf.pos() - index_pos) as u16;
        buf.write_i16(ctrl.pages.len() as i16);
        for (id, name) in &ctrl.pages {
            buf.write_sex(Some(id.as_str()), false, false);
            buf.write_sex(Some(name.as_str()), false, false);
        }
        buf.write_u8(0); // 官方 u8 0（LinkButton 实测；疑似 selectedIndex）
        let cb2 = (buf.pos() - index_pos) as u16;
        buf.write_i16(ctrl.actions.len() as i16);
        for action in &ctrl.actions {
            let action_start = buf.pos();
            buf.write_i16(0);
            buf.write_u8(action.action_type);
            buf.write_i16(action.from_page.len() as i16);
            for p in &action.from_page {
                buf.write_s(Some(p.as_str()));
            }
            buf.write_i16(action.to_page.len() as i16);
            for p in &action.to_page {
                buf.write_s(Some(p.as_str()));
            }
            match action.action_type {
                0 => {
                    buf.write_s(action.transition_name.as_deref());
                    buf.write_i32(action.play_times);
                    buf.write_f32(action.delay);
                    buf.write_bool(action.stop_on_exit);
                }
                1 => {
                    buf.write_s(action.object_id.as_deref());
                    buf.write_s(action.controller_name.as_deref());
                    buf.write_s(action.target_page.as_deref());
                }
                _ => {}
            }
            let action_end = buf.pos();
            let saved = buf.pos();
            buf.set_pos(action_start);
            buf.write_i16((action_end - action_start - 2) as i16);
            buf.set_pos(saved);
        }
        let saved = buf.pos();
        buf.set_pos(offsets_pos);
        for off in [cb0, cb1, cb2] {
            buf.write_u16(off);
        }
        buf.set_pos(saved);
        let end = buf.pos();
        buf.set_pos(start);
        buf.write_i16((end - index_pos) as i16);
        buf.set_pos(end);
    }
}

fn write_extension(buf: &mut WriteBuffer, def: &ComponentDef) {
    match &def.extension {
        None => {}
        Some(ExtensionDef::Button {
            mode,
            sound,
            volume,
            down_effect,
            down_effect_value,
        }) => {
            buf.write_u8(*mode);
            buf.write_s(sound.as_deref());
            buf.write_f32(*volume);
            buf.write_u8(*down_effect);
            buf.write_f32(*down_effect_value);
        }
        Some(ExtensionDef::Label) => {}
        Some(ExtensionDef::ComboBox { dropdown }) => {
            buf.write_s(dropdown.as_deref());
        }
        Some(ExtensionDef::ProgressBar {
            title_type,
            reverse,
        }) => {
            buf.write_u8(*title_type);
            buf.write_bool(*reverse);
        }
        Some(ExtensionDef::Slider {
            title_type,
            reverse,
            whole_numbers,
            change_on_click,
        }) => {
            buf.write_u8(*title_type);
            buf.write_bool(*reverse);
            buf.write_bool(*whole_numbers);
            buf.write_bool(*change_on_click);
        }
        Some(ExtensionDef::ScrollBar { fixed_grip_size }) => {
            buf.write_bool(*fixed_grip_size);
        }
    }
}

fn write_gear(buf: &mut WriteBuffer, gear: &GearDef, controllers: &[ControllerDef], version: i32) {
    let ctrl_index = gear
        .controller
        .as_deref()
        .and_then(|name| controllers.iter().position(|c| c.name == name))
        .map(|i| i as i16)
        .unwrap_or(-1);
    buf.write_i16(if ctrl_index >= 0 { ctrl_index } else { 0 });
    let pages: Vec<&str> = if gear.pages.is_empty() {
        Vec::new()
    } else {
        gear.pages.split(',').collect()
    };
    let values: Vec<&str> = if gear.values.is_empty() {
        Vec::new()
    } else {
        gear.values.split('|').collect()
    };
    let page_count = pages.len();
    if gear.gear_type == 0 || gear.gear_type == 8 {
        buf.write_i16(page_count as i16);
        for p in &pages {
            buf.write_s(Some(p));
        }
    } else {
        buf.write_i16(page_count as i16);
        for (i, page) in pages.iter().enumerate() {
            let value = values.get(i).copied().unwrap_or("");
            if gear_null_page(gear.gear_type, value) {
                buf.write_s(None);
                continue;
            }
            buf.write_s(Some(page));
            write_gear_status(buf, gear.gear_type, value);
        }
        let has_default = !gear.default_value.is_empty();
        buf.write_bool(has_default);
        if has_default {
            if buf.strict_order && (gear.gear_type == 6 || gear.gear_type == 7) {
                // 官方对 gearText/gearIcon 的默认值用 no-cache（会追加重复串）
                let value = gear.default_value.as_str();
                match gear.gear_type {
                    6 | 7 => buf.write_sex(Some(value), true, true),
                    _ => write_gear_status(buf, gear.gear_type, value),
                }
            } else {
                write_gear_status(buf, gear.gear_type, &gear.default_value);
            }
        }
    }
    let has_tween = (1..=4).contains(&gear.gear_type) && gear.tween;
    buf.write_bool(has_tween);
    if has_tween {
        buf.write_u8(if gear.ease_type == 0 {
            5
        } else {
            gear.ease_type
        });
        buf.write_f32(if gear.tween_duration == 0.0 {
            0.3
        } else {
            gear.tween_duration
        });
        buf.write_f32(gear.tween_delay);
    }
    if version >= 4 && has_tween && gear.ease_type == 31 {
        // TODO: 自定义缓动路径（_writePathData），本轮未覆盖
    }
    if version >= 2 && gear.gear_type == 1 {
        buf.write_bool(gear.positions_in_percent);
        if gear.positions_in_percent {
            for (i, page) in pages.iter().enumerate() {
                let value = values.get(i).copied().unwrap_or("");
                if gear_null_page(1, value) {
                    buf.write_s(None);
                    continue;
                }
                buf.write_s(Some(page));
                write_gear_xy_ext(buf, value);
            }
            let has_default = !gear.default_value.is_empty();
            buf.write_bool(has_default);
            if has_default {
                write_gear_xy_ext(buf, &gear.default_value);
            }
        }
    }
    if gear.gear_type == 8 {
        buf.write_u8(gear.condition);
    }
    if version >= 6 && gear.gear_type == 5 {
        // TODO: 动画扩展状态（_writeGearAnimationExtStatus），本轮未覆盖
    }
}

fn gear_null_page(gear_type: u8, value: &str) -> bool {
    gear_type != 6 && gear_type != 7 && (value.is_empty() || value == "-")
}

fn write_gear_xy_ext(buf: &mut WriteBuffer, value: &str) {
    // Four-field XY stores design pixels first, then normalized coordinates.
    let mut parts = value.split(',');
    if parts.clone().count() == 4 {
        parts.next();
        parts.next();
    }
    let sx = parts
        .next()
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(0.0);
    let sy = parts
        .next()
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(0.0);
    buf.write_f32(sx);
    buf.write_f32(sy);
}

fn write_gear_status(buf: &mut WriteBuffer, gear_type: u8, value: &str) {
    let parts: Vec<&str> = value.split(',').collect();
    let num = |i: usize, d: f32| -> f32 {
        parts
            .get(i)
            .and_then(|s| s.trim().parse::<f32>().ok())
            .unwrap_or(d)
    };
    let int = |i: usize, d: i32| -> i32 {
        parts
            .get(i)
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(d)
    };
    let boolv = |i: usize, d: bool| -> bool {
        match parts.get(i).map(|s| s.trim()) {
            Some("true") => true,
            Some("1") => true,
            Some("false") => false,
            Some("0") => false,
            _ => d,
        }
    };
    match gear_type {
        1 => {
            buf.write_i32(int(0, 0));
            buf.write_i32(int(1, 0));
        }
        2 => {
            buf.write_i32(int(0, 0));
            buf.write_i32(int(1, 0));
            buf.write_f32(if parts.get(2).is_some() {
                num(2, 1.0)
            } else {
                1.0
            });
            buf.write_f32(if parts.get(3).is_some() {
                num(3, 1.0)
            } else {
                1.0
            });
        }
        3 => {
            buf.write_f32(num(0, 1.0));
            buf.write_f32(num(1, 0.0));
            buf.write_bool(boolv(2, false));
            buf.write_bool(if parts.len() < 4 {
                true
            } else {
                boolv(3, true)
            });
        }
        4 => {
            let c1 = parts.first().copied().unwrap_or("#ffffff");
            let c2 = parts.get(1).copied().unwrap_or("#000000");
            write_color(buf, parse_color(c1));
            write_color(buf, parse_color(c2));
        }
        5 => {
            buf.write_bool(parts.get(1).copied() != Some("s"));
            buf.write_i32(int(0, 0));
        }
        6 => {
            if buf.strict_order {
                buf.write_sex(Some(value), true, true);
            } else {
                buf.write_s(Some(value));
            }
        }
        7 => {
            buf.write_s(Some(value));
        }
        9 => {
            buf.write_i32(int(0, 12));
        }
        _ => {}
    }
}

fn parse_color(s: &str) -> [u8; 4] {
    let h = s.trim().trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
    match h.len() {
        6 => [byte(0), byte(2), byte(4), 0xff],
        8 => [byte(0), byte(2), byte(4), byte(6)],
        _ => [0xff, 0xff, 0xff, 0xff],
    }
}

fn write_list_settings(buf: &mut WriteBuffer, list: &ListDef) {
    buf.write_u8(list.layout);
    buf.write_u8(list.selection_mode);
    buf.write_u8(list.align);
    buf.write_u8(list.valign);
    buf.write_i16(list.line_gap);
    buf.write_i16(list.column_gap);
    buf.write_i16(list.line_count);
    buf.write_i16(list.column_count);
    buf.write_bool(list.auto_resize_item);
    buf.write_u8(list.children_render_order);
    buf.write_i16(list.apex_index);
    buf.write_bool(list.margin.is_some());
    if let Some(m) = list.margin {
        for v in m {
            buf.write_i32(v);
        }
    }
    buf.write_u8(list.overflow);
    buf.write_bool(list.clip_softness.is_some());
    if let Some(c) = list.clip_softness {
        buf.write_i32(c[0]);
        buf.write_i32(c[1]);
    }
    buf.write_bool(list.scroll_item_to_view_on_click);
    buf.write_bool(list.fold_invisible_items);
}

fn write_scroll_pane_def(buf: &mut WriteBuffer, sc: &ScrollPaneDef) {
    buf.write_u8(sc.scroll_type);
    buf.write_u8(sc.scroll_bar_display);
    buf.write_i32(sc.scroll_bar_flags);
    buf.write_bool(sc.margin.is_some());
    if let Some(m) = sc.margin {
        for v in m {
            buf.write_i32(v);
        }
    }
    buf.write_s(sc.vt_scroll_bar_res.as_deref());
    buf.write_s(sc.hz_scroll_bar_res.as_deref());
    buf.write_s(sc.header_res.as_deref());
    buf.write_s(sc.footer_res.as_deref());
}

fn write_scroll_pane(buf: &mut WriteBuffer, list: &ListDef) {
    write_scroll_pane_def(buf, &list.scroll);
}

fn write_list_items(buf: &mut WriteBuffer, list: &ListDef, is_tree: bool, version: i32) {
    buf.write_s(list.default_item.as_deref());
    buf.write_i16(list.items.len() as i16);
    for (index, item) in list.items.iter().enumerate() {
        let start = buf.pos();
        buf.write_i16(0);
        buf.write_s(item.url.as_deref());
        if is_tree {
            let is_folder = list
                .items
                .get(index + 1)
                .map(|next| next.level > item.level)
                .unwrap_or(false);
            buf.write_bool(is_folder);
            buf.write_u8(item.level);
        }
        // 官方 _writeListItems 对 title/selectedTitle 用 no-cache（会追加重复串、不进字典）
        if buf.strict_order {
            buf.write_sex(item.title.as_deref(), true, true);
            buf.write_sex(item.selected_title.as_deref(), true, true);
        } else {
            buf.write_s(item.title.as_deref());
            buf.write_s(item.selected_title.as_deref());
        }
        buf.write_s(item.icon.as_deref());
        buf.write_s(item.selected_icon.as_deref());
        buf.write_s(item.name.as_deref());
        let parts: Vec<&str> = if item.controllers.is_empty() {
            Vec::new()
        } else {
            item.controllers.split(',').collect()
        };
        let mut count = 0i16;
        for pair in parts.chunks(2) {
            if pair.first().map(|s| !s.is_empty()).unwrap_or(false) {
                count += 1;
            }
        }
        buf.write_i16(count);
        for pair in parts.chunks(2) {
            let name = pair.first().copied().unwrap_or("");
            if name.is_empty() {
                continue;
            }
            buf.write_s(Some(name));
            buf.write_s(Some(pair.get(1).copied().unwrap_or("")));
        }
        if version >= 2 {
            buf.write_i16(0);
        }
        let end = buf.pos();
        let saved = buf.pos();
        buf.set_pos(start);
        buf.write_i16((end - start - 2) as i16);
        buf.set_pos(saved);
    }
}

/// Length prefixes are signed 16-bit byte counts. Measure the complete record,
/// including values, offsets and labels; string references are always two bytes.
pub(crate) fn validate_transition_size(trans: &TransitionDef) -> Result<(), String> {
    let mut buf = WriteBuffer::new();
    write_transition(&mut buf, trans, &[]);
    if buf.pos() - 2 > i16::MAX as usize {
        return Err(format!("动效 {} 超过 32767 字节，请拆分动效", trans.name));
    }
    Ok(())
}
fn write_transitions(buf: &mut WriteBuffer, def: &ComponentDef) {
    buf.write_i16(def.transitions.len() as i16);
    for trans in &def.transitions {
        write_transition(buf, trans, &def.children);
    }
}
fn write_transition(buf: &mut WriteBuffer, trans: &TransitionDef, children: &[ChildDef]) {
    let fps = if trans.fps > 0 { trans.fps } else { 24 };
    let spf = 1.0 / fps as f32;
    let start = buf.pos();
    buf.write_i16(0);
    buf.write_s(Some(trans.name.as_str()));
    buf.write_i32(trans.options);
    buf.write_bool(trans.auto_play);
    buf.write_i32(trans.auto_play_times);
    buf.write_f32(trans.auto_play_delay);
    buf.write_i16(trans.items.len() as i16);
    for item in &trans.items {
        let item_start = buf.pos();
        buf.write_i16(0);
        let index_pos = buf.pos();
        let has_tween = item.tween;
        buf.write_u8(4);
        buf.write_u8(1);
        let offsets_pos = buf.pos();
        for _ in 0..4 {
            buf.write_u16(0);
        }
        let ib0 = (buf.pos() - index_pos) as u16;
        buf.write_u8(item.action_type);
        buf.write_f32(item.time as f32 * spf);
        let target_idx = item
            .target
            .as_deref()
            .and_then(|t| children.iter().position(|c| c.id == t))
            .map(|i| i as i16)
            .unwrap_or(-1);
        buf.write_i16(target_idx);
        buf.write_s(item.label.as_deref());
        buf.write_bool(has_tween);
        let (ib1, ib2, ib3);
        if has_tween {
            ib1 = (buf.pos() - index_pos) as u16;
            buf.write_f32(item.duration as f32 * spf);
            buf.write_u8(item.ease);
            buf.write_i32(item.repeat);
            buf.write_bool(item.yoyo);
            buf.write_s(item.end_label.as_deref());
            ib2 = (buf.pos() - index_pos) as u16;
            write_transition_value(buf, item.action_type, item.start_value.as_deref());
            ib3 = (buf.pos() - index_pos) as u16;
            write_transition_value(buf, item.action_type, item.end_value.as_deref());
            buf.write_i32(item.path.len() as i32);
            for knot in &item.path {
                buf.write_u8(knot.kind);
                for pair in [
                    Some(knot.point),
                    matches!(knot.kind, 1 | 2).then_some(knot.first),
                    (knot.kind == 2).then_some(knot.second),
                ]
                .into_iter()
                .flatten()
                {
                    for value in pair {
                        buf.write_f32(value as f32);
                    }
                }
            }
        } else {
            ib1 = 0;
            ib2 = (buf.pos() - index_pos) as u16;
            write_transition_value(buf, item.action_type, item.start_value.as_deref());
            ib3 = 0;
        }
        let saved = buf.pos();
        buf.set_pos(offsets_pos);
        for off in [ib0, ib1, ib2, ib3] {
            buf.write_u16(off);
        }
        buf.set_pos(saved);
        let end = buf.pos();
        buf.set_pos(item_start);
        buf.write_i16((end - item_start - 2) as i16);
        buf.set_pos(end);
    }
    let end = buf.pos();
    buf.set_pos(start);
    buf.write_i16((end - start - 2) as i16);
    buf.set_pos(end);
}

fn write_transition_value(buf: &mut WriteBuffer, action_type: u8, value: Option<&str>) {
    let parts: Vec<&str> = value.map(|v| v.split(',').collect()).unwrap_or_default();
    let num = |i: usize, d: f32| {
        parts
            .get(i)
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(d)
    };
    match action_type {
        0 => {
            let b1 = parts.first().map(|s| *s != "-").unwrap_or(false);
            let b2 = parts.get(1).map(|s| *s != "-").unwrap_or(false);
            buf.write_bool(b1);
            buf.write_bool(b2);
            if parts.len() > 2 {
                buf.write_f32(num(2, 0.0));
                buf.write_f32(num(3, 0.0));
                buf.write_bool(true);
            } else {
                buf.write_f32(if b1 { num(0, 0.0) } else { 0.0 });
                buf.write_f32(if b2 { num(1, 0.0) } else { 0.0 });
                buf.write_bool(false);
            }
        }
        1 | 3 | 13 => {
            let b1 = parts.first().map(|s| *s != "-").unwrap_or(false);
            let b2 = parts.get(1).map(|s| *s != "-").unwrap_or(false);
            buf.write_bool(b1);
            buf.write_bool(b2);
            buf.write_f32(if b1 { num(0, 0.0) } else { 0.0 });
            buf.write_f32(if b2 { num(1, 0.0) } else { 0.0 });
        }
        2 => {
            buf.write_f32(num(0, 1.0));
            buf.write_f32(num(1, 1.0));
        }
        4 | 5 => {
            buf.write_f32(num(0, 0.0));
        }
        6 => {
            write_color(
                buf,
                parse_color_argb(parts.first().copied().unwrap_or("#000000")),
            );
        }
        7 => {
            let frame = parts
                .first()
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0);
            let playing = parts.len() <= 1 || parts.get(1).copied() == Some("p");
            buf.write_bool(playing);
            buf.write_i32(if parts.first() == Some(&"-") {
                -1
            } else {
                frame
            });
        }
        8 => {
            buf.write_bool(parts.first().copied() == Some("true"));
        }
        9 => {
            buf.write_sex(parts.first().copied(), false, false);
            buf.write_f32(
                (parts
                    .get(1)
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(100.0))
                    / 100.0,
            );
        }
        10 => {
            buf.write_sex(parts.first().copied(), false, false);
            buf.write_i32(
                parts
                    .get(1)
                    .and_then(|s| s.parse::<i32>().ok())
                    .unwrap_or(1),
            );
        }
        11 => {
            buf.write_f32(num(0, 0.0));
            buf.write_f32(num(1, 0.3));
        }
        12 => {
            for i in 0..4 {
                buf.write_f32(num(i, 0.0));
            }
        }
        14 => {
            let s = value.filter(|s| !s.is_empty());
            if buf.strict_order {
                buf.write_sex(s, true, true);
            } else {
                buf.write_s(s);
            }
        }
        15 => {
            buf.write_sex(parts.first().copied(), false, false);
        }
        _ => {
            buf.write_f32(num(0, 0.0));
        }
    }
}

fn write_header(buf: &mut WriteBuffer, def: &ComponentDef) {
    buf.write_i32(def.width);
    buf.write_i32(def.height);
    let has_restrict =
        def.min_width > 0 || def.max_width > 0 || def.min_height > 0 || def.max_height > 0;
    buf.write_bool(has_restrict);
    if has_restrict {
        buf.write_i32(def.min_width);
        buf.write_i32(def.max_width);
        buf.write_i32(def.min_height);
        buf.write_i32(def.max_height);
    }
    let has_pivot = def.pivot_x != 0.0 || def.pivot_y != 0.0;
    buf.write_bool(has_pivot);
    if has_pivot {
        buf.write_f32(def.pivot_x);
        buf.write_f32(def.pivot_y);
        buf.write_bool(def.pivot_as_anchor);
    }
    let has_margin = def
        .margin
        .map(|m| m.iter().any(|&v| v != 0))
        .unwrap_or(false);
    buf.write_bool(has_margin);
    if has_margin {
        let m = def.margin.unwrap_or([0; 4]);
        for v in m {
            buf.write_i32(v);
        }
    }
    buf.write_u8(def.overflow);
    let has_clip = def.clip_soft_x != 0 || def.clip_soft_y != 0;
    buf.write_bool(has_clip);
    if has_clip {
        buf.write_i32(def.clip_soft_x);
        buf.write_i32(def.clip_soft_y);
    }
}

fn write_advanced(buf: &mut WriteBuffer, def: &ComponentDef) {
    buf.write_sex(def.custom_data.as_deref(), true, true);
    buf.write_bool(def.opaque);
    buf.write_i16(-1); // mask
    if let Some(h) = &def.hit_test {
        buf.write_s(Some(&h.image));
        buf.write_i32(h.x);
        buf.write_i32(h.y);
    } else {
        buf.write_s(None);
        buf.write_i32(0);
        buf.write_i32(0);
    }
    if def.version >= 5 {
        buf.write_s(None); // addedToStageSound
        buf.write_s(None); // removedFromStageSound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_xy_extension_uses_ratios_not_design_pixels() {
        let mut buf = WriteBuffer::new();
        write_gear_xy_ext(&mut buf, "110,70,0.55,0.7");
        assert_eq!(
            buf.into_vec(),
            [0.55f32.to_be_bytes(), 0.7f32.to_be_bytes()].concat()
        );
    }

    #[test]
    fn component_and_list_page_controller_in_block_four() {
        let xml = r#"<component size="100,60"><controller name="first" pages="0,one"/><controller name="page" pages="0,A,1,B"/><displayList><component id="c" src="xx" xy="0,0" pageController="page"/><list id="l" size="90,40" xy="0,0" overflow="scroll" pageController="first"/><component id="plain" src="xx" xy="0,0"/></displayList></component>"#;
        let def = crate::xmlcomponent::parse_component(xml, 7).unwrap();
        assert_eq!(def.children.len(), 3);
        for (c, index) in def.children.iter().zip([1i16, 0, -1]) {
            let mut buf = WriteBuffer::new();
            write_child_block4(&mut buf, c, &def);
            assert_eq!(
                buf.into_vec(),
                [index.to_be_bytes(), [0, 0], [0, 0]].concat()
            );
        }
        assert!(crate::xmlcomponent::parse_component(
            &xml.replace("pageController=\"page\"", "pageController=\"gone\""),
            7
        )
        .is_err());
    }
    #[test]
    fn radial_image_published_with_direction_and_fraction() {
        let xml = r#"<component size="30,10"><displayList><image id="pic" src="abc" xy="0,0" size="30,10" fillMethod="radial360" fillOrigin="3" fillClockwise="false" fillAmount="0.25"/></displayList></component>"#;
        let def = crate::xmlcomponent::parse_component(xml, 7).unwrap();
        let bytes = encode_component(&def, &mut WriteBuffer::new());
        let payload = [0, 0, 5, 3, 0, 0x3e, 0x80, 0, 0];
        assert!(bytes.windows(payload.len()).any(|b| b == payload));
    }
    #[test]
    fn image_fill_payload_survives_component_encoding() {
        let xml = r#"<component size="30,10"><displayList><image id="pic" src="abc" xy="0,0" size="30,10" flip="both" fillMethod="horizontal" fillOrigin="1" fillClockwise="false" fillAmount="0.25"/></displayList></component>"#;
        let def = crate::xmlcomponent::parse_component(xml, 7).unwrap();
        let bytes = encode_component(&def, &mut WriteBuffer::new());
        // Runtime image section: no tint, both flips, horizontal, reverse, counterclockwise, 1/4.
        let payload = [0, 3, 1, 1, 0, 0x3e, 0x80, 0, 0];
        assert!(bytes.windows(payload.len()).any(|b| b == payload));
    }
    #[test]
    fn tween_path_readback() {
        let xml = r#"<component size="100,80"><displayList/><transition name="arc"><item type="XY" time="0" tween="true" startValue="10,5" endValue="90,5" duration="8" path="2,0,0,0,80,80,80,0,2,80,0,0,0,0,0,0"/></transition></component>"#;
        let def = crate::xmlcomponent::parse_component(xml, 7).unwrap();
        let mut buf = WriteBuffer::new();
        write_transitions(&mut buf, &def);
        let bytes = buf.into_vec();
        let data = &bytes[bytes.len() - 54..];
        assert_eq!(&data[..4], &2i32.to_be_bytes());
        assert_eq!(data[4], 2);
        assert_eq!(data[29], 2);
        let coord = |pos: usize| f32::from_be_bytes(data[pos..pos + 4].try_into().unwrap());
        assert_eq!(
            [
                coord(5),
                coord(9),
                coord(13),
                coord(17),
                coord(21),
                coord(25),
                coord(30),
                coord(34)
            ],
            [0., 0., 0., 80., 80., 80., 80., 0.]
        );
        assert!(
            crate::xmlcomponent::parse_component(&xml.replace("80,80,80", "NaN,80,80"), 7).is_err()
        );
    }
    #[test]
    fn path_size_includes_record_overhead() {
        let knot = "2,0,0,0,80,80,80,0";
        let path = vec![knot; 436].join(",");
        let item = format!(
            r#"<item type="XY" time="0" tween="true" duration="5" startValue="0,0" endValue="10,10" path="{path}"/>"#
        );
        let xml = format!(
            r#"<component size="80,80"><displayList/><transition name="big">{}</transition></component>"#,
            item.repeat(3)
        );
        assert!(crate::xmlcomponent::parse_component(&xml, 7)
            .unwrap_err()
            .contains("32767"));
    }
    #[test]
    fn empty_component_matches_official_bytes() {
        // Builder/ViewGrid_content：400×400、overflow=hidden、无显示列表/控制器/关系/过渡。
        let def = ComponentDef {
            width: 400,
            height: 400,
            overflow: 1,
            opaque: true,
            version: 7,
            ..Default::default()
        };
        let mut strings = WriteBuffer::new();
        let bytes = encode_component(&def, &mut strings);
        let expected: Vec<u8> = vec![
            0x08, 0x00, // BLOCK_COUNT + 0
            0x00, 0x00, 0x00, 0x22, 0x00, 0x00, 0x00, 0x2f, // 0,1 → 34,47
            0x00, 0x00, 0x00, 0x31, 0x00, 0x00, 0x00, 0x33, // 2,3 → 49,51
            0x00, 0x00, 0x00, 0x34, 0x00, 0x00, 0x00, 0x47, // 4,5 → 52,71
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 6,7 → 0,0
            0x00, 0x00, 0x01, 0x90, 0x00, 0x00, 0x01, 0x90, // w,h = 400,400
            0x00, 0x00, 0x00, 0x01,
            0x00, // no restrict / no pivot / no margin / hidden / no clip
            0x00, 0x00, // 控制器数 0
            0x00, 0x00, // 显示列表数 0
            0x00, // 关系组数 0
            0xff, 0xfe, 0x01, 0xff, 0xff, 0xff,
            0xfe, // customData null / opaque true / mask -1 / hitTest null
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // hitTest 两个 i32 0
            0xff, 0xfe, 0xff, 0xfe, // 两个音效 null
            0x00, 0x00, // 过渡数 0
        ];
        assert_eq!(bytes.len(), 73);
        assert_eq!(bytes, expected);
    }
}

#[cfg(test)]
mod display_tests {
    use super::*;

    /// 借用官方包的字符串表，回归 `Basic/MenuSeperator`（1 个图片 + 1 条关系）的 151 字节 rawData。
    #[test]
    fn menu_seperator_display_list_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Basic");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some("MenuSeperator"))
            .expect("MenuSeperator");
        let def = ComponentDef {
            width: 100,
            height: 8,
            overflow: 0,
            opaque: true,
            version: pkg.version,
            children: vec![ChildDef {
                obj_type: 0,
                src: Some("kwng7n".into()),
                id: "n0".into(),
                name: "n0".into(),
                x: 0,
                y: 3,
                width: 100,
                height: 2,
                relations: vec![RelationDef {
                    target: None,
                    rtype: 14,
                    use_percent: false,
                }],
                kind: ChildKind::Image {
                    has_color: false,
                    color: [0; 4],
                    flip: 0,
                    fill_method: 0,
                    fill_origin: 0,
                    fill_clockwise: true,
                    fill_amount: 1.,
                },
                ..Default::default()
            }],
            ..Default::default()
        };
        let out = encode_component_pre(&def, &pkg.strings);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            panic!(
                "rawData 不一致 len ours={} official={} first_diff={:?}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                hex(&out[..n.min(160)]),
                hex(&item.raw_data[..n.min(160)])
            );
        }
    }

    fn hex(b: &[u8]) -> String {
        b.iter()
            .map(|x| format!("{x:02x}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod link_button_tests {
    use super::*;

    /// `Basic/Button/LinkButton`：1 控制器 + 1 文本子节点 + Button 扩展 + 组件级关系，232 字节。
    #[test]
    fn link_button_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Basic");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some("LinkButton"))
            .expect("LinkButton");
        let def = ComponentDef {
            width: 66,
            height: 18,
            opaque: true,
            version: pkg.version,
            controllers: vec![ControllerDef {
                name: "button".into(),
                auto_radio_group_depth: false,
                pages: vec![
                    ("0".into(), "up".into()),
                    ("1".into(), "down".into()),
                    ("2".into(), "over".into()),
                    ("3".into(), "selectedOver".into()),
                ],
                actions: Vec::new(),
            }],
            children: vec![ChildDef {
                obj_type: 6,
                id: "n0".into(),
                name: "title".into(),
                x: 6,
                y: 1,
                width: 53,
                height: 16,
                kind: ChildKind::Text {
                    font: None,
                    font_size: 12,
                    color: [0xd1, 0x90, 0x36, 0xff],
                    align: 0,
                    valign: 0,
                    leading: 3,
                    letter_spacing: 0,
                    ubb: false,
                    auto_size: 1,
                    underline: true,
                    italic: false,
                    bold: false,
                    single_line: true,
                    stroke: None,
                    shadow: None,
                    strikethrough: false,
                    face_dilate: 0.0,
                    outline_softness: 0.0,
                    underlay_softness: 0.0,
                    vars: false,
                    text: Some("链接内容".into()),
                },
                ..Default::default()
            }],
            extension: Some(ExtensionDef::Button {
                mode: 0,
                sound: None,
                volume: 1.0,
                down_effect: 0,
                down_effect_value: 0.8,
            }),
            relations: vec![RelationDef {
                target: Some("n0".into()),
                rtype: 19,
                use_percent: false,
            }],
            ..Default::default()
        };
        let out = encode_component_pre(&def, &pkg.strings);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            let hex = |b: &[u8]| {
                b.iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            panic!(
                "rawData 不一致 len ours={} official={} first_diff={:?}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                hex(&out[..n.min(240)]),
                hex(&item.raw_data[..n.min(240)])
            );
        }
    }
}

#[cfg(test)]
mod button_tests {
    use super::*;

    fn image(src: &str, id: &str, name: &str, pages: &str) -> ChildDef {
        ChildDef {
            obj_type: 0,
            src: Some(src.into()),
            id: id.into(),
            name: name.into(),
            width: 85,
            height: 25,
            gears: vec![GearDef {
                gear_type: 0,
                controller: Some("button".into()),
                pages: pages.into(),
                ..Default::default()
            }],
            relations: vec![
                RelationDef {
                    target: None,
                    rtype: 14,
                    use_percent: false,
                },
                RelationDef {
                    target: None,
                    rtype: 15,
                    use_percent: false,
                },
            ],
            kind: ChildKind::Image {
                has_color: false,
                color: [0; 4],
                flip: 0,
                fill_method: 0,
                fill_origin: 0,
                fill_clockwise: true,
                fill_amount: 1.,
            },
            ..Default::default()
        }
    }

    /// `Basic/Button`：2 控制器 + 2 图片（gearDisplay）+ 1 文本（gearColor）+ Button 扩展，473 字节。
    #[test]
    fn button_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Basic");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some("Button"))
            .expect("Button");
        let def = ComponentDef {
            width: 85,
            height: 25,
            opaque: true,
            version: pkg.version,
            controllers: vec![
                ControllerDef {
                    name: "button".into(),
                    auto_radio_group_depth: false,
                    pages: vec![
                        ("0".into(), "up".into()),
                        ("1".into(), "down".into()),
                        ("2".into(), "over".into()),
                        ("3".into(), "selectedOver".into()),
                    ],
                    actions: Vec::new(),
                },
                ControllerDef {
                    name: "grayed".into(),
                    auto_radio_group_depth: false,
                    pages: vec![("0".into(), "".into()), ("1".into(), "".into())],
                    actions: Vec::new(),
                },
            ],
            children: vec![
                image("phl68y", "n5_f37u", "n5", "0,2"),
                image("phl68z", "n6_f37u", "n6", "1,3"),
                ChildDef {
                    obj_type: 6,
                    id: "n4".into(),
                    name: "title".into(),
                    y: 1,
                    width: 85,
                    height: 23,
                    gears: vec![GearDef {
                        gear_type: 4,
                        controller: Some("grayed".into()),
                        pages: "0,1".into(),
                        values: "#bdbdbd,#000000|#878787,#000000".into(),
                        ..Default::default()
                    }],
                    relations: vec![
                        RelationDef {
                            target: None,
                            rtype: 14,
                            use_percent: false,
                        },
                        RelationDef {
                            target: None,
                            rtype: 15,
                            use_percent: false,
                        },
                    ],
                    kind: ChildKind::Text {
                        font: None,
                        font_size: 12,
                        color: [0xbd, 0xbd, 0xbd, 0xff],
                        align: 1,
                        valign: 1,
                        leading: 3,
                        letter_spacing: 0,
                        ubb: false,
                        auto_size: 0,
                        underline: false,
                        italic: false,
                        bold: false,
                        single_line: true,
                        stroke: None,
                        shadow: None,
                        strikethrough: false,
                        face_dilate: 0.0,
                        outline_softness: 0.0,
                        underlay_softness: 0.0,
                        vars: false,
                        // 官方基线里这个 Button 的文本是 null（XML 现为「确定」，发布产物较旧）
                        text: None,
                    },
                    ..Default::default()
                },
            ],
            extension: Some(ExtensionDef::Button {
                mode: 0,
                sound: None,
                volume: 1.0,
                down_effect: 0,
                down_effect_value: 0.8,
            }),
            ..Default::default()
        };
        let out = encode_component_pre(&def, &pkg.strings);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            let hex = |b: &[u8]| {
                b.iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            panic!(
                "rawData 不一致 len ours={} official={} first_diff={:?}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                hex(&out[..n.min(480)]),
                hex(&item.raw_data[..n.min(480)])
            );
        }
    }
}

#[cfg(test)]
mod component_child_tests {
    use super::*;

    /// `Builder/basic/ControllerPageInput`：Label 扩展 + 1 个嵌套 GComponent 子节点，154 字节。
    #[test]
    fn controller_page_input_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Builder_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Builder");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some("ControllerPageInput"))
            .expect("ControllerPageInput");
        let def = ComponentDef {
            width: 152,
            height: 20,
            opaque: true,
            version: pkg.version,
            extension: Some(ExtensionDef::Label),
            children: vec![ChildDef {
                obj_type: 9,
                src: Some("au3n6o".into()),
                pkg_id: Some("nk9ejx23".into()),
                id: "n64".into(),
                name: "title".into(),
                width: 152,
                height: 20,
                block4: true,
                relations: vec![RelationDef {
                    target: None,
                    rtype: 14,
                    use_percent: true,
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let out = encode_component_pre(&def, &pkg.strings);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            let hex = |b: &[u8]| {
                b.iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            panic!(
                "rawData 不一致 len ours={} official={} first_diff={:?}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                hex(&out[..n.min(160)]),
                hex(&item.raw_data[..n.min(160)])
            );
        }
    }
}

#[cfg(test)]
mod ext_instance_tests {
    use super::*;

    /// `Builder/ScrollBarPropsPanel2`：2 个 GComponent 子节点，一个带 Button 实例（title），
    /// 一个带 tooltips，根组件无扩展。239 字节。
    #[test]
    fn scroll_bar_props_panel2_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Builder_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Builder");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some("ScrollBarPropsPanel2"))
            .expect("ScrollBarPropsPanel2");
        let def = ComponentDef {
            width: 270,
            height: 66,
            opaque: true,
            version: pkg.version,
            children: vec![
                ChildDef {
                    obj_type: 9,
                    src: Some("dp4f7u".into()),
                    pkg_id: Some("nk9ejx23".into()),
                    id: "n70".into(),
                    name: "fixedGripSize".into(),
                    x: 15,
                    y: 7,
                    width: 132,
                    height: 19,
                    block4: true,
                    ext_instance: Some(ExtensionInstanceDef::Button {
                        title: Some("固定的滚动滑块大小".into()),
                        selected_title: None,
                        icon: None,
                        selected_icon: None,
                        title_color: None,
                        title_font_size: 0,
                        controller: None,
                        page: None,
                        sound: None,
                        sound_volume: 1.0,
                        checked: false,
                    }),
                    ..Default::default()
                },
                ChildDef {
                    obj_type: 9,
                    src: Some("gwcniud1".into()),
                    id: "n71_e0th".into(),
                    name: "n71".into(),
                    x: 101,
                    y: 40,
                    block4: true,
                    tooltips: Some("命名约定\rarrow1: 上/左箭头按钮。\rarrow2: 下/右箭头按钮。\rgrip: 滚动滑块。\rbar: 滚动滑块限制区域。".into()),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let out = encode_component_pre(&def, &pkg.strings);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            let hex = |b: &[u8]| {
                b.iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            panic!(
                "rawData 不一致 len ours={} official={} first_diff={:?}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                hex(&out[..n.min(240)]),
                hex(&item.raw_data[..n.min(240)])
            );
        }
    }
}

#[cfg(test)]
mod list_tests {
    use super::*;

    /// `Builder/CustomPropsPanel`：1 个 GList 子节点（lineGap=6、selectionMode=none、
    /// 3 个带 controller 的 item、defaultItem）+ 组件级 bottomext-bottom 关系。
    #[test]
    fn custom_props_panel_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Builder_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Builder");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some("CustomPropsPanel"))
            .expect("CustomPropsPanel");
        let mut items = Vec::new();
        for i in 0..3 {
            items.push(ListItemDef {
                controllers: format!("propertyId,{i}"),
                ..Default::default()
            });
        }
        let def = ComponentDef {
            width: 270,
            height: 96,
            opaque: true,
            version: pkg.version,
            children: vec![ChildDef {
                obj_type: 10,
                id: "n76".into(),
                name: "list".into(),
                y: 5,
                width: 270,
                height: 82,
                block4: true,
                is_list_like: true,
                relations: vec![RelationDef {
                    target: None,
                    rtype: 14,
                    use_percent: false,
                }],
                list: Some(ListDef {
                    layout: 0,
                    selection_mode: 3,
                    line_gap: 6,
                    auto_resize_item: true,
                    scroll_item_to_view_on_click: true,
                    default_item: Some("ui://2pshu6oimx0siu9v".into()),
                    items,
                    ..Default::default()
                }),
                ..Default::default()
            }],
            relations: vec![RelationDef {
                target: Some("n76".into()),
                rtype: 23,
                use_percent: false,
            }],
            ..Default::default()
        };
        let mut table = WriteBuffer::new();
        table.preload_strings(&pkg.strings);
        // 官方字典里重复串 "0" 指向 31（表里 7 也是 "0"，但那是 no-cache 写入没进字典）
        table.set_string_index("0", 31);
        let out = encode_component(&def, &mut table);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            let hex = |b: &[u8]| {
                b.iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            panic!(
                "rawData 不一致 len ours={} official={} first_diff={:?}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                hex(&out[..n.min(256)]),
                hex(&item.raw_data[..n.min(256)])
            );
        }
    }
}

#[cfg(test)]
mod graph_tests {
    use super::*;

    /// `Builder/GroupPathBar`：Graph（圆角矩形）+ GList（2 个图标 item）+ Text + 组件关系。
    #[test]
    fn group_path_bar_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Builder_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Builder");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some("GroupPathBar"))
            .expect("GroupPathBar");
        let def = ComponentDef {
            width: 102,
            height: 26,
            opaque: true,
            version: pkg.version,
            children: vec![
                ChildDef {
                    obj_type: 3,
                    id: "n54".into(),
                    name: "n54".into(),
                    width: 102,
                    height: 26,
                    relations: vec![RelationDef {
                        target: None,
                        rtype: 14,
                        use_percent: false,
                    }],
                    kind: ChildKind::Graph {
                        graph_type: 1,
                        line_size: 1,
                        line_color: parse_color_argb("#9e66ccff"),
                        fill_color: parse_color_argb("#9e003366"),
                        corner: Some([5.0; 4]),
                        points: Vec::new(),
                        sides: 3,
                        start_angle: 0.0,
                        distances: Vec::new(),
                    },
                    ..Default::default()
                },
                ChildDef {
                    obj_type: 10,
                    id: "n51".into(),
                    name: "list".into(),
                    x: 44,
                    width: 55,
                    height: 24,
                    block4: true,
                    is_list_like: true,
                    list: Some(ListDef {
                        layout: 1,
                        overflow: 1,
                        auto_resize_item: true,
                        scroll_item_to_view_on_click: true,
                        default_item: Some("ui://nk9ejx23dp9p97".into()),
                        items: vec![
                            ListItemDef {
                                icon: Some("ui://2pshu6oiau3n1h".into()),
                                ..Default::default()
                            },
                            ListItemDef {
                                icon: Some("ui://2pshu6oiau3n1h".into()),
                                ..Default::default()
                            },
                        ],
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                ChildDef {
                    obj_type: 6,
                    id: "n56".into(),
                    name: "n56".into(),
                    x: 5,
                    y: 4,
                    width: 41,
                    height: 18,
                    kind: ChildKind::Text {
                        font: None,
                        font_size: 12,
                        color: [0xbd, 0xbd, 0xbd, 0xff],
                        align: 0,
                        valign: 0,
                        leading: 3,
                        letter_spacing: 0,
                        ubb: false,
                        auto_size: 1,
                        underline: false,
                        italic: false,
                        bold: false,
                        single_line: false,
                        stroke: None,
                        shadow: None,
                        strikethrough: false,
                        face_dilate: 0.0,
                        outline_softness: 0.0,
                        underlay_softness: 0.0,
                        vars: false,
                        text: Some("组导航".into()),
                    },
                    ..Default::default()
                },
            ],
            relations: vec![RelationDef {
                target: Some("n51".into()),
                rtype: 19,
                use_percent: false,
            }],
            ..Default::default()
        };
        let out = encode_component_pre(&def, &pkg.strings);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            let hex = |b: &[u8]| {
                b.iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            panic!(
                "rawData 不一致 len ours={} official={} first_diff={:?}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                hex(&out[..n.min(120)]),
                hex(&item.raw_data[..n.min(120)])
            );
        }
    }
}

#[cfg(test)]
mod console_view_tests {
    use super::*;

    fn button_child(id: &str, name: &str, x: i32, y: i32, tip: &str, icon: &str) -> ChildDef {
        ChildDef {
            obj_type: 9,
            src: Some("gcza2i".into()),
            pkg_id: Some("nk9ejx23".into()),
            id: id.into(),
            name: name.into(),
            x,
            y,
            width: 22,
            height: 22,
            group_index: 4,
            tooltips: Some(tip.into()),
            block4: true,
            ext_instance: Some(ExtensionInstanceDef::Button {
                title: None,
                selected_title: None,
                icon: Some(icon.into()),
                selected_icon: None,
                title_color: None,
                title_font_size: 0,
                controller: None,
                page: None,
                sound: None,
                sound_volume: 1.0,
                checked: false,
            }),
            ..Default::default()
        }
    }

    /// `Builder/ConsoleView`：滚动列表 + graph + 2 个按钮实例（属同一 group）+ group。
    #[test]
    fn console_view_matches_official() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Builder_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Builder");
        let item = pkg
            .items
            .iter()
            .find(|it| it.name.as_deref() == Some("ConsoleView"))
            .expect("ConsoleView");
        let def = ComponentDef {
            width: 283,
            height: 580,
            opaque: true,
            version: pkg.version,
            children: vec![
                ChildDef {
                    obj_type: 10,
                    id: "n3".into(),
                    name: "list".into(),
                    y: 27,
                    width: 283,
                    height: 553,
                    block4: true,
                    is_list_like: true,
                    relations: vec![
                        RelationDef {
                            target: None,
                            rtype: 14,
                            use_percent: false,
                        },
                        RelationDef {
                            target: None,
                            rtype: 15,
                            use_percent: false,
                        },
                    ],
                    list: Some(ListDef {
                        layout: 0,
                        selection_mode: 1,
                        margin: Some([1, 1, 1, 1]),
                        overflow: 2,
                        auto_resize_item: true,
                        scroll_item_to_view_on_click: true,
                        default_item: Some("ui://2pshu6oingyqa7iufw".into()),
                        // XML 里有 3 个 <item>，但 autoClearItems=true 时官方发布为 0 条
                        items: Vec::new(),
                        scroll: ScrollPaneDef {
                            scroll_type: 1,
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                ChildDef {
                    obj_type: 3,
                    id: "n12_qilr".into(),
                    name: "n12".into(),
                    y: 26,
                    width: 283,
                    height: 1,
                    relations: vec![RelationDef {
                        target: None,
                        rtype: 14,
                        use_percent: false,
                    }],
                    kind: ChildKind::Graph {
                        graph_type: 1,
                        line_size: 1,
                        line_color: parse_color_argb("#ff292828"),
                        fill_color: parse_color_argb("#00383838"),
                        corner: None,
                        points: Vec::new(),
                        sides: 3,
                        start_angle: 0.0,
                        distances: Vec::new(),
                    },
                    ..Default::default()
                },
                button_child(
                    "n13_jrsv",
                    "btnCopy",
                    227,
                    2,
                    "复制到剪贴板",
                    "ui://2pshu6oiikoviuau",
                ),
                button_child(
                    "n5_qilr",
                    "btnClear",
                    254,
                    2,
                    "清空",
                    "ui://2pshu6oior3eixicsj",
                ),
                ChildDef {
                    obj_type: 5,
                    id: "n9_qilr".into(),
                    name: "n9".into(),
                    x: 227,
                    y: 2,
                    width: 49,
                    height: 22,
                    relations: vec![RelationDef {
                        target: None,
                        rtype: 6,
                        use_percent: false,
                    }],
                    kind: ChildKind::Group {
                        layout: 0,
                        line_gap: 0,
                        column_gap: 0,
                        exclude_invisibles: false,
                        auto_size_disabled: false,
                        main_grid_index: -1,
                    },
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let out = encode_component_pre(&def, &pkg.strings);
        if out != item.raw_data {
            let n = out.len().min(item.raw_data.len());
            let first = (0..n).find(|&i| out[i] != item.raw_data[i]);
            let hex = |b: &[u8]| {
                b.iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let body_first = (40..n).find(|&i| out[i] != item.raw_data[i]).unwrap_or(0);
            let lo = body_first.saturating_sub(16);
            let hi = (body_first + 32).min(n);
            panic!(
                "rawData 不一致 len ours={} official={} first_diff={:?} body_first={}\nours: {}\noff : {}",
                out.len(),
                item.raw_data.len(),
                first,
                body_first,
                hex(&out[lo..hi]),
                hex(&item.raw_data[lo..hi])
            );
        }
    }
}

#[cfg(test)]
mod table_order_tests {

    /// 官方字符串表的写入顺序：包 id/name → 每个资源 id/name/path(/file) → 该资源 rawData 内字符串。
    /// 这里用 Basic 的前几个资源做结构性断言（Characterization test，防止后续建表实现跑偏）。
    #[test]
    fn official_table_order_is_item_fields_then_rawdata() {
        let path = "C:/Temp/fgui-baseline2/ui_dist/Basic_fui.bytes";
        let Ok(bytes) = std::fs::read(path) else {
            eprintln!("SKIP: 找不到 {path}");
            return;
        };
        let pkg = crate::decode::decode(&bytes).expect("decode Basic");
        assert_eq!(pkg.strings.first().map(String::as_str), Some("2pshu6oi"));
        assert_eq!(pkg.strings.get(1).map(String::as_str), Some("Builder"));
        let mut prev = 1usize;
        for (n, it) in pkg.items.iter().take(4).enumerate() {
            let id = it.id.as_deref().expect("id");
            let idx = pkg.strings.iter().position(|s| s == id).unwrap();
            assert!(
                idx > prev,
                "item{n} id {id:?} 应在上一项之后（idx={idx} prev={prev}）"
            );
            assert_eq!(
                pkg.strings.get(idx + 1).map(String::as_str),
                it.name.as_deref()
            );
            assert_eq!(
                pkg.strings.get(idx + 2).map(String::as_str),
                it.path.as_deref()
            );
            // 下一项的 id 必须在本次 rawData 字符串之后（说明 rawData 字符串插在两项之间）
            if n < 3 {
                let next = &pkg.items[n + 1];
                let next_id = next.id.as_deref().unwrap();
                let next_idx = pkg.strings.iter().position(|s| s == next_id).unwrap();
                assert!(
                    next_idx > idx + 2,
                    "item{n} 的 rawData 字符串应插在下一项之前"
                );
            }
            prev = idx + 2;
        }
    }
}

/// MovieClip rawData 的输入（由 `.jta` 派生）。
#[derive(Debug, Clone, Default)]
pub struct MovieClipFrameData {
    pub interval: i32,
    pub swing: bool,
    pub repeat_delay: i32,
    pub frames: Vec<MovieClipFrame>,
}

#[derive(Debug, Clone, Default)]
pub struct MovieClipFrame {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub add_delay: i32,
    pub sprite_id: String,
}

/// 官方 `_encodeMovieClipFrames`：2 块（uint32 偏移）→ interval/swing/repeat + frames。
pub fn encode_movieclip_frames(data: &MovieClipFrameData, strings: &mut WriteBuffer) -> Vec<u8> {
    let mut buf = strings.clone();
    buf.buf.clear();
    buf.pos = 0;
    let index_table_pos = buf.pos();
    buf.write_u8(2);
    buf.write_u8(0);
    let offsets_pos = buf.pos();
    buf.write_u32(0);
    buf.write_u32(0);

    let block0 = buf.pos() - index_table_pos;
    buf.write_i32(data.interval);
    buf.write_bool(data.swing);
    buf.write_i32(data.repeat_delay);

    let block1 = buf.pos() - index_table_pos;
    buf.write_i16(data.frames.len() as i16);
    for frame in &data.frames {
        let start = buf.pos();
        buf.write_i16(0);
        buf.write_i32(frame.x);
        buf.write_i32(frame.y);
        buf.write_i32(frame.width);
        buf.write_i32(frame.height);
        buf.write_i32(frame.add_delay);
        buf.write_s(Some(&frame.sprite_id));
        let end = buf.pos();
        let saved = buf.pos();
        buf.set_pos(start);
        buf.write_i16((end - start - 2) as i16);
        buf.set_pos(saved);
    }

    let saved = buf.pos();
    buf.set_pos(offsets_pos);
    buf.write_u32(block0 as u32);
    buf.write_u32(block1 as u32);
    buf.set_pos(saved);
    strings.strings = buf.strings.clone();
    strings.map = buf.map.clone();
    buf.into_vec()
}
