//! Run a menu plugin with the same Lua API as the GPUI editor.
use plugin_host::Plugin;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("usage: plugin-host <main.lua> [item-id-to-click]")?;
    let id = args.next().unwrap_or_else(|| "test".to_owned());
    let mut plugin = Plugin::load(&std::fs::read_to_string(path)?)?;
    let items = plugin.items();
    println!("[host] registered {} menu item(s)", items.len());
    for item in &items {
        println!("[host]   - {}: {}", item.id, item.text);
    }
    let item = items
        .iter()
        .find(|item| item.id == id)
        .ok_or_else(|| format!("no item with id '{id}'"))?;
    plugin.click(&item.menu, &id)?;
    for line in plugin.take_log() {
        println!("[console] {line}");
    }
    println!("[host] click '{id}' ok");
    plugin.unload()?;
    for line in plugin.take_log() {
        println!("[console] {line}");
    }
    println!("[host] items after destroy: {}", plugin.items().len());
    Ok(())
}
