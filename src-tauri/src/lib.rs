use sysinfo::{System, Pid, ProcessStatus};
use serde::Serialize;
use std::process::Command;

#[derive(Serialize)]
struct KillResult {
    success: bool,
    message: String,
}

#[derive(Serialize)]
struct ProcStatus {
    name: Option<String>,
    pid: Option<i32>,
    running: bool,
}

#[tauri::command]
fn monitor_status(names: Vec<String>, pids: Vec<i32>) -> Vec<ProcStatus> {
    let mut system = System::new_all();
    system.refresh_processes();

    let mut out: Vec<ProcStatus> = Vec::new();

    for name in names {
        let mut found = false;
        let name_lower = name.to_lowercase();
        
        // 遍历所有进程，进行模糊匹配
        let mut matched_processes = Vec::new();
        for (pid, proc) in system.processes() {
            let proc_name = proc.name().to_lowercase();
            
            // 检查进程名是否包含搜索关键词
            if proc_name.contains(&name_lower) {
                found = true;
                let running = !matches!(proc.status(), ProcessStatus::Zombie);
                matched_processes.push(ProcStatus {
                    name: Some(proc.name().to_string()),
                    pid: Some(pid.as_u32() as i32),
                    running,
                });
            }
        }
        
        // 按 PID 排序，保持顺序稳定
        matched_processes.sort_by_key(|p| p.pid);
        out.extend(matched_processes);
        
        if !found {
            out.push(ProcStatus { name: Some(name), pid: None, running: false });
        }
    }

    for pid_i in pids {
        let pid = Pid::from_u32(pid_i as u32);
        if let Some(proc) = system.process(pid) {
            let running = !matches!(proc.status(), ProcessStatus::Zombie);
            let process_name = proc.name().to_string();
            out.push(ProcStatus { 
                name: Some(process_name), 
                pid: Some(pid_i), 
                running 
            });
        } else {
            // 进程不存在
            out.push(ProcStatus { 
                name: None, 
                pid: Some(pid_i), 
                running: false 
            });
        }
    }

    out
}

#[tauri::command]
fn kill_process(pid: i32) -> KillResult {
    let pid_val = Pid::from_u32(pid as u32);
    let mut system = System::new_all();
    system.refresh_processes();
    
    if let Some(proc) = system.process(pid_val) {
        let proc_name = proc.name().to_string();
        
        #[cfg(target_os = "windows")]
        let result = Command::new("taskkill")
            .args(["/F", "/PID", &pid.to_string()])
            .output();
        
        #[cfg(not(target_os = "windows"))]
        let result = Command::new("kill")
            .args(["-9", &pid.to_string()])
            .output();
        
        match result {
            Ok(output) => {
                if output.status.success() {
                    KillResult {
                        success: true,
                        message: format!("成功终止进程 {} (PID: {})", proc_name, pid),
                    }
                } else {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    KillResult {
                        success: false,
                        message: format!("无法终止进程 {} (PID: {})，可能需要管理员权限。错误: {}", proc_name, pid, stderr),
                    }
                }
            }
            Err(e) => {
                KillResult {
                    success: false,
                    message: format!("终止进程失败: {}", e),
                }
            }
        }
    } else {
        KillResult {
            success: false,
            message: format!("进程 PID {} 不存在", pid),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![monitor_status, kill_process])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
