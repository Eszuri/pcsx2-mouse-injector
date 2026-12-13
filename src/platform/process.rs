use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::ProcessStatus::GetModuleFileNameExA;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, GetExitCodeProcess, OpenProcess, PROCESS_QUERY_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

pub struct Pcsx2Info {
    pub pid: u32,
    pub name: String,
}

pub fn is_pcsx2_exe_name(name: &str) -> bool {
    let clean = name
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '.' && c != '-' && c != '_')
        .to_lowercase();
    let is_not_injector = !clean.contains("injector");
    let is_pcsx2 = clean == "pcsx2.exe"
        || clean == "pcsx2-qt.exe"
        || clean == "pcsx2-wx.exe"
        || clean == "pcsx2x64.exe"
        || clean == "pcsx2-avx2.exe"
        || clean == "pcsx2-sse4.exe"
        || (clean.contains("pcsx2") && clean.contains(".exe"));
    is_not_injector && is_pcsx2
}

pub fn get_process_name(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid);
        let handle = if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid)
        } else {
            handle
        };

        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            return None;
        }

        let mut buf = [0u8; 512];
        let len = GetModuleFileNameExA(handle, null_mut(), buf.as_mut_ptr(), buf.len() as u32);
        CloseHandle(handle);

        if len == 0 {
            return None;
        }
        let path_str = String::from_utf8_lossy(&buf[..len as usize]);
        let name = std::path::Path::new(path_str.as_ref())
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let clean = name
            .trim_matches(|c: char| !c.is_alphanumeric() && c != '.' && c != '-' && c != '_')
            .to_string();
        if clean.is_empty() { None } else { Some(clean) }
    }
}

pub fn find_pcsx2_process() -> Option<Pcsx2Info> {
    let my_pid = unsafe { GetCurrentProcessId() };

    unsafe {
        let fg = GetForegroundWindow();
        if !fg.is_null() {
            let mut fg_pid = 0u32;
            GetWindowThreadProcessId(fg, &mut fg_pid);
            if fg_pid != 0
                && fg_pid != my_pid
                && let Some(name) = get_process_name(fg_pid)
                && is_pcsx2_exe_name(&name)
            {
                return Some(Pcsx2Info { pid: fg_pid, name });
            }
        }

        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }

        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entry) == 0 {
            CloseHandle(snapshot);
            return None;
        }

        let mut candidates: Vec<(u32, String)> = Vec::new();

        loop {
            if entry.th32ProcessID != my_pid {
                let null_pos = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe_name = String::from_utf16_lossy(&entry.szExeFile[..null_pos]);
                let clean_name = exe_name.trim().to_string();

                if is_pcsx2_exe_name(&clean_name) {
                    candidates.push((entry.th32ProcessID, clean_name));
                }
            }

            if Process32NextW(snapshot, &mut entry) == 0 {
                break;
            }
        }
        CloseHandle(snapshot);

        candidates.sort_by(|a, b| {
            let a_is_qt = a.1.to_lowercase().contains("-qt");
            let b_is_qt = b.1.to_lowercase().contains("-qt");
            b_is_qt.cmp(&a_is_qt).then_with(|| b.0.cmp(&a.0))
        });

        for (pid, name) in candidates {
            if is_process_alive(pid) {
                return Some(Pcsx2Info { pid, name });
            }
        }
    }

    None
}

pub fn is_process_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut exit_code = 0u32;
        let alive = GetExitCodeProcess(handle, &mut exit_code) != 0 && exit_code == 259;
        CloseHandle(handle);
        alive
    }
}

pub fn is_pid_focused(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return false;
        }
        let mut fg_pid = 0u32;
        GetWindowThreadProcessId(fg, &mut fg_pid);
        fg_pid == pid
    }
}