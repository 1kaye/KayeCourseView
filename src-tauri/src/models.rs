use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub workspace_root: Option<String>,
    pub library_folders: Vec<String>,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default = "default_font_size")]
    pub subtitle_font_size: u32,
    #[serde(default = "default_bg_opacity")]
    pub subtitle_bg_opacity: f32,
    #[serde(default)]
    pub watched_videos: Vec<String>, 
}

fn default_volume() -> f32 { 0.7 }
fn default_font_size() -> u32 { 100 }
fn default_bg_opacity() -> f32 { 0.5 }

impl Default for Config {
    fn default() -> Self {
        Self {
            workspace_root: None,
            library_folders: Vec::new(),
            volume: default_volume(),
            subtitle_font_size: default_font_size(),
            subtitle_bg_opacity: default_bg_opacity(),
            watched_videos: Vec::new(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Course {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Video {
    pub name: String,
    pub path: String,
    pub subtitle_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Section {
    pub name: String,
    pub videos: Vec<Video>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
}
