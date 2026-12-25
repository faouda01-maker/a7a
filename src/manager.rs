use crate::plugin::Plugin;
use std::fs;

pub struct PluginManager {
    pub plugins: Vec<Plugin>,
}

impl PluginManager {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }

    pub fn add_plugin(&mut self, plugin: Plugin) {
        self.plugins.push(plugin);
    }

    pub fn remove_plugin(&mut self, name: &str) -> bool {
        let old_count = self.plugins.len();
        self.plugins.retain(|plugin| plugin.name != name);
        self.plugins.len() < old_count
    }

    pub fn enable_plugin(&mut self, name: &str) -> bool {
        if let Some(plugin) = self.plugins.iter_mut()
            .find(|plugin| plugin.name == name)
        {
            plugin.enable();
            true
        } else {
            false
        }
    }

    pub fn disable_plugin(&mut self, name: &str) -> bool {
        if let Some(plugin) = self.plugins.iter_mut()
            .find(|plugin| plugin.name == name)
        {
            plugin.disable();
            true
        } else {
            false
        }
    }

    pub fn count(&self) -> usize {
        self.plugins.len()
    }

    pub fn save_to_file(
        &self,
        path: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(&self.plugins)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn load_from_file(
        path: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let data = fs::read_to_string(path)?;
        let plugins: Vec<Plugin> = serde_json::from_str(&data)?;

        Ok(Self { plugins })
    }
}
