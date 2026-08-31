use std::fs;
use windows_icons::{IconSize,  get_icon_base64_by_path_with_size, get_icon_base64_by_process_id_with_size};
use crate::commands::taskbar;

#[derive(serde::Serialize)]
pub struct PathDetails
{
    name: String,
    path: String,
    icon64: Option<String>
}

#[tauri::command]
pub fn greet(name: String) -> String 
{
    format!("Hello {}!", name)
}

#[tauri::command]
pub async fn active_taskbar_icons() -> Result<Vec<PathDetails>,String>
{
    let active_pids:Vec<u32> = taskbar::taskbar_pids();
    let mut apps:Vec<PathDetails> = Vec::new();
    for pid in active_pids
    {
        let icon64_base = get_icon_base64_by_process_id_with_size(pid, IconSize::Medium).unwrap_or_default();
        let icon64 = Some(format!("data:image/png;base64,{}", icon64_base));
        apps.push(PathDetails { name: "".to_string(), path: "".to_string(), icon64 });
    }
    Ok(apps)
}

#[tauri::command]
pub async fn parse_directory(dir_path: String) -> Result<Vec<PathDetails>,String>
{
    let paths = fs::read_dir(&dir_path).map_err(|e| e.to_string())?;
    let mut apps:Vec<PathDetails> = Vec::new();

    for entry in paths.flatten() 
    {
        let sub_path = entry.path();

        let name = sub_path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let path = sub_path.to_string_lossy().into_owned();
        if name.ends_with(".lnk"){
            let name = name[..name.len()-4].to_string();
            if sub_path.is_dir() 
            {
                apps.push(PathDetails { name, path, icon64: None })
            }
            else
            {
                let icon64_base = get_icon_base64_by_path_with_size(&sub_path,IconSize::Medium,).unwrap_or_default();
                let icon64 = Some(format!("data:image/png;base64,{}", icon64_base));
                apps.push(PathDetails { name, path, icon64 })
            }
        }
    }

    Ok(apps)
}