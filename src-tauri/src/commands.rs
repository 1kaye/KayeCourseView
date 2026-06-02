use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, Runtime};
use crate::models::{Config, Course, Section, Video, FileEntry};

fn get_config_path<R: Runtime>(app: &AppHandle<R>) -> PathBuf {
    let config_dir = app.path().app_config_dir().expect("failed to get app config dir");
    if !config_dir.exists() {
        fs::create_dir_all(&config_dir).expect("failed to create config directory");
    }
    config_dir.join("config.json")
}

#[tauri::command]
pub async fn get_config<R: Runtime>(app: AppHandle<R>) -> Result<Config, String> {
    let path = get_config_path(&app);
    if !path.exists() {
        return Ok(Config::default());
    }
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_config<R: Runtime>(app: AppHandle<R>, config: Config) -> Result<(), String> {
    let path = get_config_path(&app);
    let content = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(path, content).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_directory(path: String) -> Result<Vec<FileEntry>, String> {
    let dir_path = PathBuf::from(&path);
    
    // If empty path, list logical drives on Windows or root on Unix
    if path.is_empty() {
        #[cfg(windows)]
        {
            let mut drives = Vec::new();
            for drive in b'A'..=b'Z' {
                let drive_str = format!("{}:\\", drive as char);
                if Path::new(&drive_str).exists() {
                    drives.push(FileEntry {
                        name: format!("{}:", drive as char),
                        path: drive_str,
                        is_dir: true,
                    });
                }
            }
            return Ok(drives);
        }
        #[cfg(not(windows))]
        {
            dir_path = PathBuf::from("/");
        }
    }

    if !dir_path.is_dir() {
        return Err("Not a directory".to_string());
    }

    let mut entries = Vec::new();
    let read_dir = fs::read_dir(dir_path).map_err(|e| e.to_string())?;

    for entry in read_dir.flatten() {
        let p = entry.path();
        let is_dir = p.is_dir();
        if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
            // Only show directories or video files
            if is_dir || is_video_file(&p) {
                entries.push(FileEntry {
                    name: name.to_string(),
                    path: p.to_string_lossy().to_string(),
                    is_dir,
                });
            }
        }
    }

    entries.sort_by(|a, b| {
        if a.is_dir != b.is_dir {
            b.is_dir.cmp(&a.is_dir) // Directories first
        } else {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        }
    });

    Ok(entries)
}

#[tauri::command]
pub async fn scan_library(path: String) -> Result<Vec<Course>, String> {
    let root = Path::new(&path);
    if !root.is_dir() {
        return Err("Path is not a directory".to_string());
    }

    let mut valid_courses = Vec::new();

    // Treat the path itself as the course
    if let Some(name) = root.file_name().and_then(|n| n.to_str()) {
        valid_courses.push(Course {
            name: name.to_string(),
            path: root.to_string_lossy().to_string(),
        });
    }

    Ok(valid_courses)
}

#[tauri::command]
pub async fn scan_course_content(course_path: String) -> Result<Vec<Section>, String> {
    let root = Path::new(&course_path);
    if !root.is_dir() {
        return Err("Course path is not a directory".to_string());
    }

    let mut sections = Vec::new();
    let entries = fs::read_dir(root).map_err(|e| e.to_string())?;
    
    let mut section_paths = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            section_paths.push(path);
        }
    }

    section_paths.sort();

    for path in section_paths {
        let mut section_videos = Vec::new();
        let entries = fs::read_dir(&path).map_err(|e| e.to_string())?;
        for entry in entries.flatten() {
            let v_path = entry.path();
            if v_path.is_file() && is_video_file(&v_path) {
                if let Some(video) = map_video_file(&v_path) {
                    section_videos.push(video);
                }
            }
        }
        
        if !section_videos.is_empty() {
            section_videos.sort_by(|a, b| a.name.cmp(&b.name));
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                sections.push(Section {
                    name: name.to_string(),
                    videos: section_videos,
                });
            }
        }
    }

    Ok(sections)
}

fn is_video_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("mp4") || ext.eq_ignore_ascii_case("mkv") || ext.eq_ignore_ascii_case("webm"))
        .unwrap_or(false)
}

fn map_video_file(path: &Path) -> Option<Video> {
    let name = path.file_stem()?.to_str()?.to_string();
    let video_path = path.to_string_lossy().to_string();
    
    let parent = path.parent()?;
    let mut subtitle_path = None;

    if let Ok(entries) = fs::read_dir(parent) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                    if ext.eq_ignore_ascii_case("srt") {
                        if let Some(s_name) = p.file_name().and_then(|n| n.to_str()) {
                            if s_name.starts_with(&name) {
                                subtitle_path = Some(p.to_string_lossy().to_string());
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    Some(Video {
        name,
        path: video_path,
        subtitle_path,
    })
}

#[tauri::command]
pub async fn get_vtt_subtitles(path: String) -> Result<String, String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    
    // Simple SRT to VTT conversion
    let mut vtt = String::from("WEBVTT\n\n");
    let converted = content.replace(',', "."); // SRT uses comma for decimals, VTT uses dot
    vtt.push_str(&converted);
    
    Ok(vtt)
}
