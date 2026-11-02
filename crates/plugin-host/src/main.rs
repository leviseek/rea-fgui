//! 最小 FGUI 编辑器插件宿主（P0 验证用）。
//!
//! 目标：**不修改插件源码**跑通官方 `plugin/HelloWorld/main.lua`。
//! 宿主只实现该插件用到的 API：`App.menu:GetSubMenu()`、`Menu:AddItem/RemoveItem`、
//! `fprint`，以及插件卸载钩子 `onDestroy`。

use mlua::{Function, Lua, RegistryKey, Table, Value};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct MenuState {
    items: Vec<MenuItem>,
}

struct MenuItem {
    id: String,
    text: String,
    handler: RegistryKey,
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: plugin-host <main.lua> [item-id-to-click]");
        std::process::exit(2);
    });
    let click_id = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "test".to_string());
    let source = std::fs::read_to_string(&path).expect("read plugin");

    let lua = Lua::new();
    let state: Rc<RefCell<MenuState>> = Rc::new(RefCell::new(MenuState::default()));

    // ---- fprint ----
    let fprint = lua
        .create_function(|_, msg: Value| {
            let text = match msg {
                Value::String(s) => s.to_str()?.to_string(),
                other => format!("{other:?}"),
            };
            println!("[console] {text}");
            Ok(())
        })
        .expect("fprint");
    lua.globals().set("fprint", fprint).expect("set fprint");

    // ---- Menu ----
    let make_menu = {
        let state = state.clone();
        move |lua: &Lua, _name: String| -> mlua::Result<Table> {
            let menu = lua.create_table()?;
            let st = state.clone();
            menu.set(
                "AddItem",
                lua.create_function(
                    move |lua, (_this, text, id, handler): (Value, String, String, Function)| {
                        let key = lua.create_registry_value(handler)?;
                        st.borrow_mut().items.push(MenuItem {
                            id,
                            text,
                            handler: key,
                        });
                        Ok(())
                    },
                )?,
            )?;
            let st = state.clone();
            menu.set(
                "RemoveItem",
                lua.create_function(move |_, (_this, id): (Value, String)| {
                    st.borrow_mut().items.retain(|i| i.id != id);
                    Ok(())
                })?,
            )?;
            let st = state.clone();
            menu.set(
                "AddSeperator",
                lua.create_function(move |_, (_this, _id): (Value, String)| {
                    let _ = &st;
                    Ok(())
                })?,
            )?;
            Ok(menu)
        }
    };

    // ---- App ----
    let app = lua.create_table().expect("app table");
    let menu_api = lua.create_table().expect("menu api");
    {
        let make_menu = make_menu.clone();
        menu_api
            .set(
                "GetSubMenu",
                lua.create_function(move |lua, (_this, name): (Value, String)| {
                    make_menu(lua, name)
                })
                .expect("GetSubMenu"),
            )
            .expect("set GetSubMenu");
    }
    app.set("menu", menu_api).expect("set app.menu");
    lua.globals().set("App", app).expect("set App");

    // ---- load plugin ----
    lua.load(&source)
        .set_name(path.as_str())
        .exec()
        .expect("plugin load");

    {
        let s = state.borrow();
        println!("[host] registered {} menu item(s)", s.items.len());
        for i in &s.items {
            let text = i.text.clone();
            let id = i.id.clone();
            println!("[host]   - {id}: {text}");
        }
    }

    // ---- simulate click ----
    let key = {
        let s = state.borrow();
        s.items.iter().position(|i| i.id == click_id).map(|pos| {
            lua.registry_value::<Function>(&s.items[pos].handler)
                .expect("registry fn")
        })
    };
    match key {
        Some(f) => {
            let menu_item = lua.create_table().expect("menu item");
            f.call::<Value>(menu_item).expect("plugin callback");
            println!("[host] click '{click_id}' ok");
        }
        None => {
            eprintln!("[host] no item with id '{click_id}'");
            std::process::exit(1);
        }
    }

    // ---- unload hook ----
    if let Ok(Value::Function(on_destroy)) = lua.globals().get::<Value>("onDestroy") {
        on_destroy.call::<Value>(()).expect("onDestroy");
        println!("[host] onDestroy ok");
    }
    let left = state.borrow().items.len();
    println!("[host] items after destroy: {left}");
    if left != 0 {
        eprintln!("[host] FAIL: menu items not cleaned up");
        std::process::exit(1);
    }
}
