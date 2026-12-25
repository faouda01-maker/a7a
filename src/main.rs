mod plugin;
mod manager;

use manager::PluginManager;
use plugin::Plugin;

fn main() {
    let mut manager = PluginManager::new();

    let plugin = Plugin {
        name: String::from("Example Plugin"),
        version: String::from("1.0.0"),
        enabled: true,
    };

    manager.add_plugin(plugin);

    println!("ZCord v0.1.0");
    println!("Core initialized.");
    println!("Plugins loaded: {}", manager.count());
}
