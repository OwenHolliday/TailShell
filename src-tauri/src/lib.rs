// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
use crate::commands::tasks::{greet,parse_directory,active_taskbar_icons};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_TOOLWINDOW
};
use windows_sys::Win32::Foundation::HWND;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .invoke_handler(tauri::generate_handler![greet,parse_directory,active_taskbar_icons])
    .setup(|app| {
        let handle = app.handle();
            let monitors = handle.available_monitors().unwrap_or_default();

            for (i, monitor) in monitors.iter().enumerate() {
                let size = monitor.size();
                let position = monitor.position();

                // 1. Setup Desktop Window for this monitor
                let desktop_label = format!("desktop_{}", i);
                let desktop = if i == 0 {
                    handle.get_webview_window("desktop_0").unwrap()
                } else {
                    WebviewWindowBuilder::new(handle, &desktop_label, WebviewUrl::App("/desktop".into()))
                        .decorations(false)
                        .transparent(true)
                        .fullscreen(true)
                        .always_on_bottom(true)
                        .parent(&handle.get_webview_window("desktop_0").unwrap()).expect("Failed to parent to initial display()")
                        .resizable(false)
                        .drag_and_drop(false)
                        .build()
                        .unwrap()
                };
                
                desktop.set_position(tauri::Position::Physical(*position)).unwrap();
                desktop.set_size(tauri::Size::Physical(*size)).unwrap();
                apply_shell_window_styles(&desktop);
                desktop.show().unwrap();

                // 2. Setup Taskbar Window for this monitor (e.g., 48px height at the bottom)
                let taskbar_height = 48;
                let taskbar_label = format!("taskbar_{}", i);
                let taskbar_pos_y = position.y + size.height as i32 - taskbar_height;
                
                let taskbar = if i == 0 {
                    handle.get_webview_window("taskbar_0").unwrap()
                } else {
                    WebviewWindowBuilder::new(handle, &taskbar_label, WebviewUrl::App("/taskbar".into()))
                        .decorations(false)
                        .transparent(true)
                        .parent(&handle.get_webview_window(&desktop_label).unwrap()).expect("Failed to parent to desktop")
                        .always_on_top(true)
                        .resizable(false)
                        .drag_and_drop(false)
                        .build()
                        .unwrap()
                };

                taskbar.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(position.x - 8, taskbar_pos_y))).unwrap();
                taskbar.set_size(tauri::Size::Physical(tauri::PhysicalSize::new(size.width, taskbar_height as u32))).unwrap();
                apply_shell_window_styles(&taskbar);
                taskbar.show().unwrap();
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn apply_shell_window_styles(window: &tauri::WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        let hwnd_ptr = hwnd.0 as HWND;
        unsafe {
            // Set WS_EX_TOOLWINDOW to hide the window from the Alt+Tab menu
            let ex_style = GetWindowLongPtrW(hwnd_ptr, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd_ptr, GWL_EXSTYLE, ex_style | WS_EX_TOOLWINDOW as isize);
        }
    }
}
/*
fn refresh_shell_windows(app: &AppHandle) {
    if let Ok(monitors) = app.available_monitors() {
        let active_count = monitors.len();
        
        // 1. CLEAN UP DISCONNECTED WINDOWS (Same as before)
        let open_windows = app.webview_windows();
        for (label, window) in open_windows {
            if label.starts_with("shell_") {
                if let Some(idx_str) = label.strip_prefix("shell_") {
                    if let Ok(window_idx) = idx_str.parse::<usize>() {
                        if window_idx >= active_count {
                            let _ = window.close();
                        }
                    }
                }
            }
        }
        
        // 2. UPDATE OR SPAWN CURRENT WINDOWS
        for (index, monitor) in monitors.iter().enumerate() {
            let window_label = format!("shell_{}", index);
            
            let scale_factor = monitor.scale_factor();
            let phys_pos = monitor.position();
            let phys_size = monitor.size();
            
            let logical_x = phys_pos.x as f64 / scale_factor;
            let logical_y = phys_pos.y as f64 / scale_factor;
            let logical_width = phys_size.width as f64 / scale_factor;
            let logical_height = phys_size.height as f64 / scale_factor;
            
            if let Some(existing_window) = app.get_webview_window(&window_label) {
                let _ = existing_window.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(logical_x, logical_y)));
                let _ = existing_window.set_size(tauri::Size::Logical(tauri::LogicalSize::new(logical_width, logical_height)));
            } else {
                // Determine hiding behavior based on index
                // shell_0 stays visible in task tools; shell_1+ will be completely hidden from Alt+Tab
                let hide_from_system_taskbars = index > 0;
                
                let _window = WebviewWindowBuilder::new(app, &window_label, WebviewUrl::default())
                .title(format!("TailShell - Screen {}", index))
                .position(logical_x, logical_y)
                .inner_size(logical_width, logical_height)
                .decorations(false)
                .resizable(false)
                .fullscreen(true)
                // CRITICAL: Tells the OS to omit this window from taskbars and Alt+Tab switchers
                .skip_taskbar(hide_from_system_taskbars) 
                .build()
                .unwrap();
        }
    }
    
    let _ = app.emit("display-changed", active_count);
}
}
*/