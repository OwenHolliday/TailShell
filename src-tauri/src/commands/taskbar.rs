use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::Win32::Foundation::HWND;

struct EnumContext {
    pids: Vec<u32>,
}

unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: isize) -> i32 {
    let context = &mut *(lparam as *mut EnumContext);

    // 1. Must be visible
    if IsWindowVisible(hwnd) != 0 {
        let owner = GetWindow(hwnd, GW_OWNER);
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        let style = GetWindowLongW(hwnd, GWL_STYLE);

        let is_tool_window = (ex_style & WS_EX_TOOLWINDOW as i32) != 0;
        let is_app_window = (ex_style & WS_EX_APPWINDOW as i32) != 0;

        // Standard taskbar visibility logic
        let should_include = if owner == 0_isize as HWND {
            !is_tool_window || is_app_window
        } else {
            is_app_window
        };

        if should_include {
            // 2. Must have a caption/title bar style (filters out invisible helper frames)
            let has_caption = (style & WS_CAPTION as i32) != 0;

            // 3. Must actually have text in its title bar (filters out ghost explorer windows)
            let length = GetWindowTextLengthW(hwnd);
            
            if has_caption && length > 0 {
                let mut pid = 0u32;
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid != 0 {
                    // Optional: Prevent duplicate PIDs if a process has multiple windows open
                    if !context.pids.contains(&pid) {
                        context.pids.push(pid);
                    }
                }
            }
        }
    }
    1 // TRUE
}

pub fn taskbar_pids() -> Vec<u32> {
    // Initialize context on the heap with pre-allocated space to avoid reallocations
    let mut context = Box::new(EnumContext {
        pids: Vec::with_capacity(64),
    });

    unsafe {
        EnumWindows(
            Some(enum_cb), 
            (&mut *context) as *mut EnumContext as isize,
        );
    }

    context.pids
}