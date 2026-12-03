use eframe::egui;
use std::process::Command;
use std::path::PathBuf;
use serde::{Serialize, Deserialize};

// ============ Armor-Launcher v1.0.0 ============
// Made in Rust - Fast & Secure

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
