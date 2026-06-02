use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use tauri::{LogicalSize, Window, WindowEvent};

fn get_size_state() -> &'static Mutex<HashMap<String, (f64, f64)>> {
    static STATE: OnceLock<Mutex<HashMap<String, (f64, f64)>>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn handle_window_aspect_ratio(window: &Window, event: &WindowEvent) {
    const ASPECT_RATIO: f64 = 16.0 / 9.0;
    const MIN_WIDTH: f64 = 640.0;
    const MIN_HEIGHT: f64 = 360.0;

    let label = window.label();
    if label == "main" || label == "kayecourseview" {

        if window.is_maximized().unwrap_or(false) || window.is_minimized().unwrap_or(false) {
            return;
        }

        if let WindowEvent::Resized(physical_size) = event {
            if let Ok(scale_factor) = window.scale_factor() {
                let logical_size = physical_size.to_logical::<f64>(scale_factor);
                
                let mut target_width = logical_size.width;
                let mut target_height = logical_size.height;

                if target_width < 1.0 || target_height < 1.0 {
                    return;
                }

                let mut state = get_size_state().lock().unwrap();
                let (prev_w, prev_h) = state.get(label).copied().unwrap_or((target_width, target_height));

                let delta_w = (target_width - prev_w).abs();
                let delta_h = (target_height - prev_h).abs();

                if delta_w > delta_h {
                    target_height = target_width / ASPECT_RATIO;
                } else if delta_h > delta_w {
                    target_width = target_height * ASPECT_RATIO;
                } else {
                    target_height = target_width / ASPECT_RATIO;
                }

                if target_width < MIN_WIDTH {
                    target_width = MIN_WIDTH;
                    target_height = target_width / ASPECT_RATIO;
                }
                
                if target_height < MIN_HEIGHT {
                    target_height = MIN_HEIGHT;
                    target_width = target_height * ASPECT_RATIO;
                }

                if (logical_size.width - target_width).abs() > 1.5 || (logical_size.height - target_height).abs() > 1.5 {
                    let _ = window.set_size(LogicalSize::new(target_width, target_height));
                    state.insert(label.to_string(), (target_width, target_height));
                } else {
                    state.insert(label.to_string(), (logical_size.width, logical_size.height));
                }
            }
        }
    }
}
