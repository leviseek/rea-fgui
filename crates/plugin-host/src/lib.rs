//! Per-plugin Lua state for desktop menu extensions and the CLI smoke test.
use mlua::{Error, Function, HookTriggers, Lua, RegistryKey, StdLib, Table, Value};
use std::{cell::RefCell, rc::Rc};

pub use mlua;
/// The host borrows the workspace only during Lua execution, never between clicks.
pub trait EditorApi {
    fn dispatch(&mut self, lua: &Lua, op: String, args: mlua::MultiValue) -> mlua::Result<Value>;
}

pub const SOURCE_LIMIT: usize = 1024 * 1024;
#[derive(Clone, Debug)]
pub struct Item {
    pub menu: String,
    pub text: String,
    pub id: String,
}
#[derive(Default)]
struct State {
    items: Vec<(Item, RegistryKey)>,
    log: Vec<String>,
}
pub struct Plugin {
    lua: Lua,
    state: Rc<RefCell<State>>,
    active: bool,
    bind: Option<Function>,
}
fn submenu(lua: &Lua, state: Rc<RefCell<State>>, menu: String) -> mlua::Result<Table> {
    if !matches!(
        menu.as_str(),
        "file" | "edit" | "assets" | "resource" | "tool" | "view" | "help"
    ) {
        return Err(Error::runtime("不支持的子菜单"));
    }
    let table = lua.create_table()?;
    let group = menu.clone();
    let items = state.clone();
    table.set(
        "AddItem",
        lua.create_function(
            move |lua, (_, text, id, handler): (Table, String, String, Function)| {
                if [&text, &id].iter().any(|v| {
                    v.trim().is_empty() || v.len() > 256 || v.chars().any(char::is_control)
                }) {
                    return Err(Error::runtime("无效的菜单名称或 ID"));
                }
                let mut s = items.borrow_mut();
                if s.items.len() >= 32
                    || s.items
                        .iter()
                        .any(|(it, _)| it.id == id && it.menu == group)
                {
                    return Err(Error::runtime("菜单过多或 ID 重复"));
                }
                s.items.push((
                    Item {
                        menu: group.clone(),
                        id,
                        text,
                    },
                    lua.create_registry_value(handler)?,
                ));
                Ok(())
            },
        )?,
    )?;
    table.set(
        "RemoveItem",
        lua.create_function(move |lua, (_, id): (Table, String)| {
            let mut s = state.borrow_mut();
            if let Some(index) = s
                .items
                .iter()
                .position(|(it, _)| it.menu == menu && it.id == id)
            {
                let (_, key) = s.items.remove(index);
                lua.remove_registry_value(key)?;
            }
            Ok(())
        })?,
    )?;
    table.set(
        "AddSeperator",
        lua.create_function(|_, (_, _id): (Table, String)| Ok(()))?,
    )?;
    Ok(table)
}
impl Plugin {
    pub fn load(source: &str) -> mlua::Result<Self> {
        Self::load_with(source, None)
    }
    pub fn load_with(source: &str, editor: Option<&mut dyn EditorApi>) -> mlua::Result<Self> {
        if source.starts_with(char::from(27)) {
            return Err(Error::runtime("只接受 Lua 文本"));
        }
        if source.len() > SOURCE_LIMIT {
            return Err(Error::runtime("Lua 脚本超过 1 MiB"));
        }
        let lua = Lua::new_with(
            StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8,
            Default::default(),
        )?;
        lua.set_memory_limit(8 * 1024 * 1024)?;
        let state = Rc::new(RefCell::new(State::default()));
        let env = lua.create_table()?;
        for name in [
            "assert", "error", "ipairs", "next", "pairs", "select", "tonumber", "tostring", "type",
            "math", "string", "table", "utf8", "_VERSION",
        ] {
            env.set(name, lua.globals().get::<Value>(name)?)?;
        }
        let info = state.clone();
        let print = lua.create_function(move |_, args: mlua::MultiValue| {
            let mut s = info.borrow_mut();
            if s.log.len() < 64 {
                let mut line = String::new();
                for arg in args {
                    if !line.is_empty() {
                        line.push(' ');
                    }
                    let val = match arg {
                        Value::String(x) => x.to_string_lossy(),
                        Value::Boolean(x) => x.to_string(),
                        Value::Number(x) => x.to_string(),
                        Value::Integer(x) => x.to_string(),
                        other => other.type_name().to_string(),
                    };
                    line.extend(val.chars().take(512));
                    if line.len() >= 1024 {
                        break;
                    }
                }
                s.log.push(line);
            }
            Ok(())
        })?;
        env.set("fprint", print.clone())?;
        env.set("print", print)?;
        let app = lua.create_table()?;
        let menus = lua.create_table()?;
        let info = state.clone();
        menus.set(
            "GetSubMenu",
            lua.create_function(move |lua, (_, name): (Table, String)| {
                submenu(lua, info.clone(), name)
            })?,
        )?;
        app.set("menu", menus)?;
        let bind = if editor.is_some() {
            Some(
                lua.load(include_str!("editor.lua"))
                    .set_environment(env.clone())
                    .call::<Function>((
                        app.clone(),
                        lua.globals().get::<Function>("setmetatable")?,
                    ))?,
            )
        } else {
            None
        };
        env.set("App", app)?;
        env.set("_G", env.clone())?;
        lua.set_globals(env)?;
        let mut plugin = Self {
            lua,
            state,
            active: false,
            bind,
        };
        plugin.with_editor(editor, |lua| {
            lua.load(source.trim_start_matches('\u{feff}'))
                .set_mode(mlua::chunk::ChunkMode::Text)
                .set_name("plugin")
                .exec()
        })?;
        plugin.active = true;
        Ok(plugin)
    }
    fn with_editor(
        &self,
        editor: Option<&mut dyn EditorApi>,
        call: impl FnOnce(&Lua) -> mlua::Result<()>,
    ) -> mlua::Result<()> {
        let Some(bind) = &self.bind else {
            return self.run(call);
        };
        let editor = editor.ok_or_else(|| Error::runtime("缺少编辑器上下文"))?;
        self.lua.scope(|scope| {
            let dispatch =
                scope.create_function_mut(move |lua, (op, args): (String, mlua::MultiValue)| {
                    editor.dispatch(lua, op, args)
                })?;
            bind.call::<()>(dispatch)?;
            self.run(call)
        })
    }
    fn run(&self, call: impl FnOnce(&Lua) -> mlua::Result<()>) -> mlua::Result<()> {
        self.lua.set_hook(
            HookTriggers::new().every_nth_instruction(500_000),
            |_, _| Err(Error::runtime("插件超出指令预算")),
        )?;
        let result = call(&self.lua);
        self.lua.remove_hook();
        result
    }
    pub fn items(&self) -> Vec<Item> {
        self.state
            .borrow()
            .items
            .iter()
            .map(|(i, _)| i.clone())
            .collect()
    }
    pub fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.state.borrow_mut().log)
    }
    pub fn click(&mut self, menu: &str, id: &str) -> mlua::Result<()> {
        self.click_with(menu, id, None)
    }
    pub fn click_with(
        &mut self,
        menu: &str,
        id: &str,
        editor: Option<&mut dyn EditorApi>,
    ) -> mlua::Result<()> {
        self.with_editor(editor, |lua| {
            // Do not retain a RefCell borrow across callbacks: they may remove themselves.
            let (f, item) = {
                let state = self.state.borrow();
                let (it, key) = state
                    .items
                    .iter()
                    .find(|(it, _)| it.menu == menu && it.id == id)
                    .ok_or_else(|| Error::runtime("菜单项已失效"))?;
                // Official assets callbacks receive the command ID. Preserve legacy table callbacks.
                let arg = if menu == "assets" {
                    mlua::Value::String(lua.create_string(id)?)
                } else {
                    let item = lua.create_table()?;
                    item.set("id", id)?;
                    item.set("text", it.text.clone())?;
                    mlua::Value::Table(item)
                };
                (lua.registry_value::<Function>(key)?, arg)
            };
            f.call::<()>(item)
        })
    }
    pub fn unload(&mut self) -> mlua::Result<()> {
        if !std::mem::take(&mut self.active) {
            return Ok(());
        }
        let result = self.run(|lua| {
            if let Some(f) = lua.globals().get::<Option<Function>>("onDestroy")? {
                f.call::<()>(())?;
            }
            Ok(())
        });
        self.state.borrow_mut().items.clear();
        result
    }
}
impl Drop for Plugin {
    fn drop(&mut self) {
        let _ = self.unload();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_assets_menu_lifecycle() {
        let mut plugin = Plugin::load(include_str!("parity_assets.lua")).unwrap();
        assert_eq!(plugin.items()[0].menu, "assets");
        plugin.click("assets", "rea_parity_asset").unwrap();
        plugin.unload().unwrap();
        assert!(plugin.items().is_empty());
        let log = plugin.take_log();
        println!("{}", log.join("\n"));
        assert_eq!(
            log,
            [
                "asset-added",
                "asset-click:string:rea_parity_asset",
                "asset-removed"
            ]
        );
    }

    #[test]
    fn lifecycle_is_stateful_and_menu_is_scoped() {
        let mut plugin = Plugin::load(
            r#"
            local menu=App.menu:GetSubMenu('tool')
            local count=0
            menu:AddItem('Greet','hello',function(item)
                count=count+1
                fprint(item.id..':'..count)
            end)
            function onDestroy() menu:RemoveItem('hello'); fprint('bye') end
        "#,
        )
        .unwrap();
        assert!(plugin.click("file", "hello").is_err());
        plugin.click("tool", "hello").unwrap();
        plugin.click("tool", "hello").unwrap();
        plugin.unload().unwrap();
        assert_eq!(plugin.take_log(), ["hello:1", "hello:2", "bye"]);
        assert!(plugin.items().is_empty());
        assert!(plugin.click("tool", "hello").is_err());
        plugin.unload().unwrap();
        assert!(plugin.take_log().is_empty());
    }

    #[test]
    fn bounded_text_only_runtime_and_cleanup_on_error() {
        assert!(Plugin::load("while true do end").is_err());
        assert!(Plugin::load("local s=string.rep('x',32*1024*1024)").is_err());
        assert!(Plugin::load(
            "App.menu:GetSubMenu('tool'):AddItem('A','a',function() end);error('broken')"
        )
        .is_err());
        let mut plugin=Plugin::load(r#"
            assert(not io and not os and not require and not load and not loadfile and not dofile and not debug)
            local menu=App.menu:GetSubMenu('tool')
            menu:AddItem('Self remove','a',function() menu:RemoveItem('a') end)
            menu:AddItem('Loop','b',function() while true do end end)
            function onDestroy() error('failed destroy') end
        "#).unwrap();
        plugin.click("tool", "a").unwrap();
        assert_eq!(plugin.items().len(), 1);
        assert!(plugin.click("tool", "b").is_err());
        assert!(plugin.unload().is_err());
        assert!(plugin.items().is_empty());
    }
}
