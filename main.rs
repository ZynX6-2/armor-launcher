use eframe::egui;
use std::process::Command;
use std::path::PathBuf;
use serde::{Serialize, Deserialize};

// ============ Armor-Launcher v1.0.0 ============

#[derive(Serialize, Deserialize, Clone)]
struct Config {
    username: String,
    version: String,
    ram_mb: u32,
    java_path: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            username: "ArmorPlayer".to_string(),
            version: "1.21.140".to_string(),
            ram_mb: 2048,
            java_path: "java".to_string(),
        }
    }
}

struct ArmorLauncher {
    config: Config,
    status: String,
    versions: Vec<String>,
    log: String,
}

impl Default for ArmorLauncher {
    fn default() -> Self {
        Self {
            config: Config::default(),
            status: "جاهز - Ready".to_string(),
            versions: vec![
                "1.21.140".to_string(),
                "1.21.0".to_string(),
                "1.20.1".to_string(),
                "1.19.2".to_string(),
            ],
            log: String::new(),
        }
    }
}

impl ArmorLauncher {
    fn get_minecraft_dir(&self) -> PathBuf {
        dirs::home_dir()
            .unwrap_or(PathBuf::from("."))
            .join(".armor-launcher")
            .join("minecraft")
    }

    fn launch_game(&mut self) {
        if self.config.username.is_empty() {
            self.status = "دخل سميتك أولاً!".to_string();
            return;
        }
        self.status = format!("كنشعل Minecraft {}..."
