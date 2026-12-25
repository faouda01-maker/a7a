mod plugin;
mod manager;

use manager::PluginManager;
use plugin::Plugin;

fn main() {
    println!("====================");
    println!("      ZCord v0.1.0");
    println!("====================");

    let mut manager = PluginManager::new();

    let plugin = Plugin::new(
        String::from("Example Plugin"),
        String::from("1.0.0"),
        String::from("Our first ZCord plugin"),
    );

    manager.add_plugin(plugin);

    manager.enable_plugin("Example Plugin");

    println!("Plugins loaded: {}", manager.count());

    match manager.save_to_file("plugins.json") {
        Ok(()) => println!("Plugins saved successfully!"),
        Err(error) => println!("Save error: {}", error),
    }

    match PluginManager::load_from_file("plugins.json") {
        Ok(loaded) => {
            println!("Plugins restored: {}", loaded.count());
        }
        Err(error) => println!("Load error: {}", error),
    }
}
