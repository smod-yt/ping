use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ContextApp {
    #[serde(default)]
    pub exe: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub path: String,
}

#[derive(Serialize, Clone, Debug)]
pub(crate) struct AppCandidate {
    pub exe: String,
    pub name: String,
    pub path: String,
    pub detail: String,
}

#[derive(Default, Clone, Debug)]
pub(crate) struct ForegroundContext {
    pub allowed: bool,
    pub window_title: String,
    pub process_name: String,
    pub selected_text: Option<String>,
}

fn basename(value: &str) -> String {
    let trimmed = value.trim().trim_matches('"');
    trimmed
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(trimmed)
        .trim()
        .to_string()
}

pub(crate) fn exe_key(value: &str) -> String {
    basename(value).to_lowercase()
}

pub(crate) fn app_matches(app: &ContextApp, exe: &str) -> bool {
    !app.exe.is_empty() && app.exe.eq_ignore_ascii_case(&exe_key(exe))
}

pub(crate) fn is_desktop_window(exe: &str, class: &str) -> bool {
    exe_key(exe) == "explorer.exe" && matches!(class, "Progman" | "WorkerW")
}

pub(crate) fn context_allowed(
    level: u8,
    exe: &str,
    whitelist: &[ContextApp],
    blacklist: &[ContextApp],
) -> bool {
    let key = exe_key(exe);
    if level == 0 || key.is_empty() {
        return false;
    }
    if blacklist.iter().any(|app| app_matches(app, &key)) {
        return false;
    }
    match level {
        1 => true,
        2 => whitelist.iter().any(|app| app_matches(app, &key)),
        _ => false,
    }
}

pub(crate) fn normalize_entry(
    exe: &str,
    name: &str,
    path: &str,
) -> Result<ContextApp, &'static str> {
    let path = path.trim();
    if path.chars().count() > 1024 {
        return Err("error.context_app_path");
    }
    if exe.trim().is_empty() {
        if path.is_empty() || !Path::new(path).is_file() {
            return Err("error.context_app_path");
        }
    } else if exe.contains(['/', '\\']) {
        return Err("error.context_app_exe");
    }
    let key = if !exe.trim().is_empty() {
        exe_key(exe)
    } else {
        exe_key(path)
    };
    if key.is_empty()
        || key.chars().count() > 260
        || key.contains(['/', '\\', '\0'])
        || key.chars().any(|c| c.is_control())
    {
        return Err("error.context_app_exe");
    }
    let name = name.trim();
    let name: String = if name.is_empty() {
        friendly_name_for_path(path).unwrap_or_else(|| display_stem(&key))
    } else {
        name.chars().take(120).collect()
    };
    Ok(ContextApp {
        exe: key,
        name,
        path: path.to_string(),
    })
}

fn display_stem(exe: &str) -> String {
    let base = basename(exe);
    base.rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(&base)
        .to_string()
}

/// Human-readable application name from Windows version info (FileDescription/ProductName).
pub(crate) fn friendly_name_for_path(path: &str) -> Option<String> {
    #[cfg(windows)]
    {
        let path = path.trim();
        if path.is_empty() {
            return None;
        }
        for key in ["FileDescription", "ProductName"] {
            if let Some(value) = win::version_string(path, key) {
                let trimmed: String = value.trim().chars().take(120).collect();
                if !trimmed.is_empty() {
                    return Some(trimmed);
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}

pub(crate) fn capture_foreground(
    level: u8,
    whitelist: &[ContextApp],
    blacklist: &[ContextApp],
    capture_selection: bool,
    capture_window: bool,
) -> ForegroundContext {
    if level == 0 {
        return ForegroundContext::default();
    }
    #[cfg(windows)]
    {
        win::capture_foreground(
            level,
            whitelist,
            blacklist,
            capture_selection,
            capture_window,
        )
    }
    #[cfg(not(windows))]
    {
        let _ = (whitelist, blacklist, capture_selection, capture_window);
        ForegroundContext::default()
    }
}

pub(crate) fn resolve_entries(entries: Vec<ContextApp>) -> Vec<ContextApp> {
    entries
        .into_iter()
        .map(|mut app| {
            let name_missing = app.name.trim().is_empty();
            let name_is_exe = app.name.trim().eq_ignore_ascii_case(&app.exe);
            if !app.path.is_empty() && (name_missing || name_is_exe) {
                if let Some(friendly) = friendly_name_for_path(&app.path) {
                    app.name = friendly;
                    return app;
                }
            }
            if name_missing {
                app.name = display_stem(&app.exe);
            }
            app
        })
        .collect()
}

pub(crate) fn pick_executable(title: &str, filter_exe: &str, filter_all: &str) -> Option<String> {
    #[cfg(windows)]
    {
        win::pick_executable(title, filter_exe, filter_all)
    }
    #[cfg(not(windows))]
    {
        let _ = (title, filter_exe, filter_all);
        None
    }
}

pub(crate) fn list_windows() -> Vec<AppCandidate> {
    #[cfg(windows)]
    {
        win::list_windows()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

pub(crate) fn list_apps() -> Vec<AppCandidate> {
    #[cfg(windows)]
    {
        win::list_apps()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Lowercase executable file name of a process, used to hide blacklisted windows in screenshots.
pub(crate) fn process_exe(pid: u32) -> Option<String> {
    #[cfg(windows)]
    {
        win::process_path(pid).map(|path| exe_key(&path)).filter(|s| !s.is_empty())
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        None
    }
}

#[cfg(windows)]
mod win {
    use super::{AppCandidate, ContextApp, ForegroundContext};
    use std::{
        collections::{HashMap, HashSet},
        ffi::c_void,
        mem::{size_of, zeroed},
        ptr::null_mut,
        thread::sleep,
        time::Duration,
    };

    type Hwnd = *mut c_void;
    type Handle = *mut c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        d1: u32,
        d2: u16,
        d3: u16,
        d4: [u8; 8],
    }

    const GUID_UIAUTOMATION: Guid = Guid {
        d1: 0x30cbe57d,
        d2: 0xd9d0,
        d3: 0x452a,
        d4: [0xab, 0x13, 0x7a, 0xc5, 0xac, 0x48, 0x25, 0xee],
    };
    const GUID_CLSID_CUIAUTOMATION: Guid = Guid {
        d1: 0xff48dba4,
        d2: 0x60ef,
        d3: 0x4201,
        d4: [0xaa, 0x87, 0x54, 0x10, 0x3e, 0xef, 0x59, 0x4e],
    };
    const GUID_UIAUTOMATION_TEXT_PATTERN: Guid = Guid {
        d1: 0x32eba289,
        d2: 0x3583,
        d3: 0x42c9,
        d4: [0x9c, 0x59, 0x3b, 0x6d, 0x9a, 0x1e, 0x9b, 0x6a],
    };
    const UIA_TEXT_PATTERN_ID: i32 = 10014;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> Hwnd;
        fn GetWindowTextW(hwnd: Hwnd, buf: *mut u16, max: i32) -> i32;
        fn GetClassNameW(hwnd: Hwnd, buf: *mut u16, max: i32) -> i32;
        fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
        fn EnumWindows(
            cb: Option<unsafe extern "system" fn(Hwnd, *mut c_void) -> i32>,
            lparam: *mut c_void,
        ) -> i32;
        fn IsWindowVisible(hwnd: Hwnd) -> i32;
        fn IsIconic(hwnd: Hwnd) -> i32;
        fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize);
        fn OpenClipboard(hwnd: Hwnd) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn GetClipboardData(format: u32) -> Handle;
        fn SetClipboardData(format: u32, data: Handle) -> Handle;
        fn IsClipboardFormatAvailable(format: u32) -> i32;
        fn GetClipboardSequenceNumber() -> u32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        fn CloseHandle(handle: Handle) -> i32;
        fn QueryFullProcessImageNameW(
            process: Handle,
            flags: u32,
            buf: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
        fn GlobalLock(mem: Handle) -> *mut c_void;
        fn GlobalUnlock(mem: Handle) -> i32;
        fn GlobalFree(mem: Handle) -> Handle;
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
        fn Process32FirstW(snapshot: Handle, entry: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snapshot: Handle, entry: *mut ProcessEntry32W) -> i32;
    }
    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
        fn CoUninitialize();
        fn CoCreateInstance(
            clsid: *const Guid,
            outer: *mut c_void,
            clsctx: u32,
            iid: *const Guid,
            out: *mut *mut c_void,
        ) -> i32;
    }
    #[link(name = "oleaut32")]
    extern "system" {
        fn SysFreeString(bstr: *mut u16);
    }
    #[link(name = "version")]
    extern "system" {
        fn GetFileVersionInfoSizeW(file: *const u16, handle: *mut u32) -> u32;
        fn GetFileVersionInfoW(
            file: *const u16,
            handle: u32,
            len: u32,
            data: *mut c_void,
        ) -> i32;
        fn VerQueryValueW(
            data: *const c_void,
            sub: *const u16,
            out: *mut *mut c_void,
            len: *mut u32,
        ) -> i32;
    }
    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
    }

    #[repr(C)]
    struct OpenFileNameW {
        l_struct_size: u32,
        hwnd_owner: Hwnd,
        h_instance: Handle,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *mut u16,
        n_max_cust_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *mut u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        l_cust_data: isize,
        lpfn_hook: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> usize>,
        lp_template_name: *const u16,
        pv_reserved: *mut c_void,
        dw_reserved: u32,
        flags_ex: u32,
    }

    fn wide_null(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub(super) fn version_string(path: &str, key: &str) -> Option<String> {
        let file = wide_null(path);
        unsafe {
            let mut handle = 0u32;
            let size = GetFileVersionInfoSizeW(file.as_ptr(), &mut handle);
            if size == 0 {
                return None;
            }
            let mut data = vec![0u8; size as usize];
            if GetFileVersionInfoW(file.as_ptr(), handle, size, data.as_mut_ptr() as *mut c_void) == 0
            {
                return None;
            }
            let trans_key = wide_null("\\VarFileInfo\\Translation");
            let mut ptr: *mut c_void = null_mut();
            let mut len = 0u32;
            if VerQueryValueW(
                data.as_ptr() as *const c_void,
                trans_key.as_ptr(),
                &mut ptr,
                &mut len,
            ) == 0
                || ptr.is_null()
                || len < 4
            {
                return None;
            }
            let words = ptr as *const u16;
            let lang = *words;
            let codepage = *words.add(1);
            let sub = wide_null(&format!(
                "\\StringFileInfo\\{:04x}{:04x}\\{}",
                lang, codepage, key
            ));
            let mut value_ptr: *mut c_void = null_mut();
            let mut value_len = 0u32;
            if VerQueryValueW(
                data.as_ptr() as *const c_void,
                sub.as_ptr(),
                &mut value_ptr,
                &mut value_len,
            ) == 0
                || value_ptr.is_null()
                || value_len == 0
            {
                return None;
            }
            let char_len = (value_len as usize) / 2;
            let slice = std::slice::from_raw_parts(value_ptr as *const u16, char_len);
            let text = String::from_utf16_lossy(slice)
                .trim_matches('\0')
                .trim()
                .to_string();
            if text.is_empty() {
                None
            } else {
                Some(text)
            }
        }
    }

    pub(super) fn pick_executable(title: &str, filter_exe: &str, filter_all: &str) -> Option<String> {
        let mut file = vec![0u16; 32768];
        let filter: Vec<u16> = format!("{filter_exe}\0*.exe\0{filter_all}\0*.*\0\0")
            .encode_utf16()
            .collect();
        let title_w = wide_null(title);
        let mut ofn = OpenFileNameW {
            l_struct_size: size_of::<OpenFileNameW>() as u32,
            hwnd_owner: null_mut(),
            h_instance: null_mut(),
            lpstr_filter: filter.as_ptr(),
            lpstr_custom_filter: null_mut(),
            n_max_cust_filter: 0,
            n_filter_index: 1,
            lpstr_file: file.as_mut_ptr(),
            n_max_file: file.len() as u32,
            lpstr_file_title: null_mut(),
            n_max_file_title: 0,
            lpstr_initial_dir: std::ptr::null(),
            lpstr_title: title_w.as_ptr(),
            flags: 0x0008_180C,
            n_file_offset: 0,
            n_file_extension: 0,
            lpstr_def_ext: std::ptr::null(),
            l_cust_data: 0,
            lpfn_hook: None,
            lp_template_name: std::ptr::null(),
            pv_reserved: null_mut(),
            dw_reserved: 0,
            flags_ex: 0,
        };
        let ok = unsafe { GetOpenFileNameW(&mut ofn) };
        if ok == 0 {
            None
        } else {
            let path = wide_to_string(&file);
            if path.trim().is_empty() {
                None
            } else {
                Some(path)
            }
        }
    }

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const CF_UNICODETEXT: u32 = 13;
    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const VK_CONTROL: u8 = 0x11;
    const VK_C: u8 = 0x43;
    const GMEM_MOVEABLE: u32 = 0x0002;
    const TH32CS_SNAPPROCESS: u32 = 0x00000002;
    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const MAX_SELECTED_TEXT_CHARS: usize = 20_000;

    fn wide_to_string(buf: &[u16]) -> String {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    }

    fn window_title(hwnd: Hwnd) -> String {
        let mut buf = [0u16; 1024];
        let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if len <= 0 {
            return String::new();
        }
        let end = (len as usize).min(buf.len());
        String::from_utf16_lossy(&buf[..end]).trim().to_string()
    }

    fn window_class(hwnd: Hwnd) -> String {
        let mut buf = [0u16; 128];
        let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if len <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..(len as usize).min(buf.len())])
    }

    pub(super) fn process_path(pid: u32) -> Option<String> {
        if pid == 0 {
            return None;
        }
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
            CloseHandle(handle);
            if ok == 0 || len == 0 {
                return None;
            }
            Some(String::from_utf16_lossy(&buf[..(len as usize).min(buf.len())]))
        }
    }

    fn foreground_pid(hwnd: Hwnd) -> u32 {
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        pid
    }

    pub(super) fn capture_foreground(
        level: u8,
        whitelist: &[ContextApp],
        blacklist: &[ContextApp],
        capture_selection: bool,
        capture_window: bool,
    ) -> ForegroundContext {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return ForegroundContext::default();
            }
            let pid = foreground_pid(hwnd);
            if pid == 0 || pid == GetCurrentProcessId() {
                return ForegroundContext::default();
            }
            let Some(path) = process_path(pid) else {
                return ForegroundContext::default();
            };
            let exe = super::exe_key(&path);
            if !super::context_allowed(level, &exe, whitelist, blacklist) {
                return ForegroundContext::default();
            }
            let class = window_class(hwnd);
            if super::is_desktop_window(&exe, &class) {
                // Desktop has no meaningful window context, but screenshot/other parts may still apply.
                return ForegroundContext {
                    allowed: true,
                    ..Default::default()
                };
            }
            let title = if capture_window {
                window_title(hwnd)
            } else {
                String::new()
            };
            let selected = if capture_selection {
                match selected_text_uia() {
                    UiaSelection::Text(text) => Some(text),
                    UiaSelection::Empty => None,
                    UiaSelection::Unsupported => selected_text_clipboard(&class),
                }
            } else {
                None
            };
            ForegroundContext {
                allowed: true,
                window_title: title,
                process_name: if capture_window {
                    super::basename(&path)
                } else {
                    String::new()
                },
                selected_text: selected,
            }
        }
    }

    enum UiaSelection {
        Text(String),
        Empty,
        Unsupported,
    }

    unsafe fn com_release(ptr: *mut c_void) {
        if ptr.is_null() {
            return;
        }
        let vtbl = *(ptr as *const *const usize);
        let release: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
        release(ptr);
    }

    unsafe fn call_get_focused(uia: *mut c_void, out: *mut *mut c_void) -> i32 {
        let vtbl = *(uia as *const *const usize);
        let func: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
            std::mem::transmute(*vtbl.add(8));
        func(uia, out)
    }

    unsafe fn call_get_pattern_as(
        elem: *mut c_void,
        pattern_id: i32,
        iid: *const Guid,
        out: *mut *mut c_void,
    ) -> i32 {
        let vtbl = *(elem as *const *const usize);
        let func: extern "system" fn(*mut c_void, i32, *const Guid, *mut *mut c_void) -> i32 =
            std::mem::transmute(*vtbl.add(14));
        func(elem, pattern_id, iid, out)
    }

    unsafe fn call_get_selection(pattern: *mut c_void, out: *mut *mut c_void) -> i32 {
        let vtbl = *(pattern as *const *const usize);
        let func: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
            std::mem::transmute(*vtbl.add(5));
        func(pattern, out)
    }

    unsafe fn call_array_length(array: *mut c_void) -> i32 {
        let vtbl = *(array as *const *const usize);
        let func: extern "system" fn(*mut c_void, *mut i32) -> i32 = std::mem::transmute(*vtbl.add(3));
        let mut len = 0i32;
        if func(array, &mut len) < 0 {
            0
        } else {
            len.max(0)
        }
    }

    unsafe fn call_array_get(array: *mut c_void, index: i32, out: *mut *mut c_void) -> i32 {
        let vtbl = *(array as *const *const usize);
        let func: extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*vtbl.add(4));
        func(array, index, out)
    }

    unsafe fn call_range_text(range: *mut c_void, out: *mut *mut u16) -> i32 {
        let vtbl = *(range as *const *const usize);
        let func: extern "system" fn(*mut c_void, i32, *mut *mut u16) -> i32 =
            std::mem::transmute(*vtbl.add(12));
        func(range, -1, out)
    }

    unsafe fn bstr_to_string(bstr: *mut u16) -> String {
        if bstr.is_null() {
            return String::new();
        }
        let byte_len = *((bstr as *const u8).sub(4) as *const u32) as usize;
        let len = (byte_len / 2).min(4_000_000);
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(bstr, len));
        SysFreeString(bstr);
        text
    }

    fn clamp_selected_text(text: String) -> Option<String> {
        let trimmed = text.trim_matches(|c: char| c == '\0' || c.is_whitespace());
        if trimmed.is_empty() {
            return None;
        }
        let mut out: String = trimmed.chars().take(MAX_SELECTED_TEXT_CHARS).collect();
        if trimmed.chars().count() > MAX_SELECTED_TEXT_CHARS {
            out.push('…');
        }
        Some(out)
    }

    // Reads the selected text through UI Automation without touching the user's clipboard.
    unsafe fn selected_text_uia() -> UiaSelection {
        let init = CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED);
        let should_uninit = init == 0 || init == 1;
        let result = (|| {
            let mut uia: *mut c_void = null_mut();
            if CoCreateInstance(
                &GUID_CLSID_CUIAUTOMATION,
                null_mut(),
                1,
                &GUID_UIAUTOMATION,
                &mut uia,
            ) < 0
                || uia.is_null()
            {
                return UiaSelection::Unsupported;
            }
            let mut elem: *mut c_void = null_mut();
            if call_get_focused(uia, &mut elem) < 0 || elem.is_null() {
                com_release(uia);
                return UiaSelection::Unsupported;
            }
            let mut pattern: *mut c_void = null_mut();
            let pattern_hr = call_get_pattern_as(
                elem,
                UIA_TEXT_PATTERN_ID,
                &GUID_UIAUTOMATION_TEXT_PATTERN,
                &mut pattern,
            );
            com_release(elem);
            if pattern_hr < 0 || pattern.is_null() {
                com_release(uia);
                return UiaSelection::Unsupported;
            }
            let mut array: *mut c_void = null_mut();
            let sel_hr = call_get_selection(pattern, &mut array);
            com_release(pattern);
            com_release(uia);
            if sel_hr < 0 || array.is_null() {
                return UiaSelection::Empty;
            }
            let count = call_array_length(array).min(16);
            let mut parts: Vec<String> = Vec::new();
            for i in 0..count {
                let mut range: *mut c_void = null_mut();
                if call_array_get(array, i, &mut range) < 0 || range.is_null() {
                    continue;
                }
                let mut bstr: *mut u16 = null_mut();
                if call_range_text(range, &mut bstr) >= 0 && !bstr.is_null() {
                    let text = bstr_to_string(bstr);
                    if !text.is_empty() {
                        parts.push(text);
                    }
                }
                com_release(range);
            }
            com_release(array);
            let joined = parts.join("\n");
            match clamp_selected_text(joined) {
                Some(text) => UiaSelection::Text(text),
                None => UiaSelection::Empty,
            }
        })();
        if should_uninit {
            CoUninitialize();
        }
        result
    }

    unsafe fn read_clipboard_text() -> Option<String> {
        for _ in 0..5 {
            if OpenClipboard(null_mut()) == 0 {
                sleep(Duration::from_millis(8));
                continue;
            }
            let mut out = None;
            if IsClipboardFormatAvailable(CF_UNICODETEXT) != 0 {
                let handle = GetClipboardData(CF_UNICODETEXT);
                if !handle.is_null() {
                    let ptr = GlobalLock(handle) as *const u16;
                    if !ptr.is_null() {
                        let mut len = 0usize;
                        while len < 4_000_000 && *ptr.add(len) != 0 {
                            len += 1;
                        }
                        out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len)));
                        GlobalUnlock(handle);
                    }
                }
            }
            CloseClipboard();
            return out;
        }
        None
    }

    unsafe fn write_clipboard_text(text: &str) -> bool {
        for _ in 0..5 {
            if OpenClipboard(null_mut()) == 0 {
                sleep(Duration::from_millis(8));
                continue;
            }
            EmptyClipboard();
            let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = wide.len() * 2;
            let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if mem.is_null() {
                CloseClipboard();
                return false;
            }
            let ptr = GlobalLock(mem) as *mut u16;
            if ptr.is_null() {
                GlobalFree(mem);
                CloseClipboard();
                return false;
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
            GlobalUnlock(mem);
            let ok = !SetClipboardData(CF_UNICODETEXT, mem).is_null();
            if !ok {
                GlobalFree(mem);
            }
            CloseClipboard();
            return ok;
        }
        false
    }

    // Fallback for apps that do not expose UI Automation text: copy the selection and restore prior text.
    unsafe fn selected_text_clipboard(class: &str) -> Option<String> {
        if class == "ConsoleWindowClass" || class == "CASCADIA_HOSTING_WINDOW_CLASS" {
            return None;
        }
        let old_text = read_clipboard_text();
        let before = GetClipboardSequenceNumber();
        keybd_event(VK_CONTROL, 0, 0, 0);
        keybd_event(VK_C, 0, 0, 0);
        keybd_event(VK_C, 0, KEYEVENTF_KEYUP, 0);
        keybd_event(VK_CONTROL, 0, KEYEVENTF_KEYUP, 0);
        let mut changed = false;
        for _ in 0..12 {
            sleep(Duration::from_millis(10));
            if GetClipboardSequenceNumber() != before {
                changed = true;
                break;
            }
        }
        if !changed {
            return None;
        }
        sleep(Duration::from_millis(15));
        let copied = read_clipboard_text();
        if let Some(old) = old_text {
            write_clipboard_text(&old);
        }
        copied.and_then(clamp_selected_text)
    }

    unsafe extern "system" fn collect_hwnd(hwnd: Hwnd, lparam: *mut c_void) -> i32 {
        let list = &mut *(lparam as *mut Vec<Hwnd>);
        list.push(hwnd);
        1
    }

    pub(super) fn list_windows() -> Vec<AppCandidate> {
        let mut handles: Vec<Hwnd> = Vec::new();
        unsafe {
            EnumWindows(
                Some(collect_hwnd),
                &mut handles as *mut _ as *mut c_void,
            );
        }
        let own = unsafe { GetCurrentProcessId() };
        let mut paths: HashMap<u32, Option<String>> = HashMap::new();
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for hwnd in handles {
            let visible = unsafe { IsWindowVisible(hwnd) != 0 && IsIconic(hwnd) == 0 };
            if !visible {
                continue;
            }
            let pid = foreground_pid(hwnd);
            if pid == 0 || pid == own {
                continue;
            }
            let title = window_title(hwnd);
            if title.is_empty() {
                continue;
            }
            let path = paths
                .entry(pid)
                .or_insert_with(|| process_path(pid))
                .clone();
            let Some(path) = path else {
                continue;
            };
            let exe = super::exe_key(&path);
            if exe.is_empty() || !seen.insert(format!("{exe}\u{1}{title}")) {
                continue;
            }
            let name = super::friendly_name_for_path(&path).unwrap_or_else(|| super::display_stem(&exe));
            out.push(AppCandidate {
                exe: exe.clone(),
                name,
                path,
                detail: title,
            });
            if out.len() >= 200 {
                break;
            }
        }
        out
    }

    fn running_processes() -> Vec<AppCandidate> {
        let mut out = Vec::new();
        let own = unsafe { GetCurrentProcessId() };
        let mut seen = HashSet::new();
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot.is_null() || snapshot == (-1isize) as Handle {
                return out;
            }
            let mut entry: ProcessEntry32W = zeroed();
            entry.dw_size = size_of::<ProcessEntry32W>() as u32;
            if Process32FirstW(snapshot, &mut entry) != 0 {
                loop {
                    let pid = entry.th32_process_id;
                    let exe_name = wide_to_string(&entry.sz_exe_file);
                    if pid != own && !exe_name.is_empty() && exe_name.to_lowercase().ends_with(".exe") {
                        let key = exe_name.to_lowercase();
                        if seen.insert(key.clone()) {
                            let path = process_path(pid).unwrap_or_default();
                            let name = super::friendly_name_for_path(&path).unwrap_or_else(|| {
                                exe_name
                                    .strip_suffix(".exe")
                                    .or_else(|| exe_name.strip_suffix(".EXE"))
                                    .unwrap_or(&exe_name)
                                    .to_string()
                            });
                            out.push(AppCandidate {
                                exe: key,
                                name,
                                path,
                                detail: exe_name,
                            });
                        }
                    }
                    if Process32NextW(snapshot, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snapshot);
        }
        out
    }

    fn start_menu_apps() -> Vec<AppCandidate> {
        #[cfg(windows)]
        use std::os::windows::process::CommandExt;
        let script = "$ErrorActionPreference='SilentlyContinue';$sh=New-Object -ComObject WScript.Shell;$dirs=@([Environment]::GetFolderPath('StartMenu'),[Environment]::GetFolderPath('CommonStartMenu'));foreach($d in $dirs){Get-ChildItem -LiteralPath $d -Recurse -Filter *.lnk -ErrorAction SilentlyContinue|ForEach-Object{try{$sc=$sh.CreateShortcut($_.FullName);$tp=$sc.TargetPath;if($tp -and $tp.ToLower().EndsWith('.exe') -and (Test-Path -LiteralPath $tp -PathType Leaf)){Write-Output ($_.BaseName+[char]9+$tp)}}catch{}}}";
        let mut cmd = std::process::Command::new("powershell.exe");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]);
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000);
        let Ok(output) = cmd.output() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            let mut parts = line.splitn(2, '\t');
            let Some(name) = parts.next().map(str::trim).filter(|s| !s.is_empty()) else {
                continue;
            };
            let Some(path) = parts.next().map(str::trim).filter(|s| !s.is_empty()) else {
                continue;
            };
            let exe = super::exe_key(path);
            if exe.is_empty() || !seen.insert(exe.clone()) {
                continue;
            }
            let display = super::friendly_name_for_path(path).unwrap_or_else(|| name.to_string());
            out.push(AppCandidate {
                exe,
                name: display.chars().take(120).collect(),
                path: path.to_string(),
                detail: path.to_string(),
            });
            if out.len() >= 300 {
                break;
            }
        }
        out
    }

    pub(super) fn list_apps() -> Vec<AppCandidate> {
        let mut by_exe: HashMap<String, AppCandidate> = HashMap::new();
        for app in start_menu_apps() {
            by_exe.insert(app.exe.clone(), app);
        }
        for app in running_processes() {
            by_exe.entry(app.exe.clone()).or_insert(app);
        }
        let mut out: Vec<AppCandidate> = by_exe.into_values().collect();
        out.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.exe.cmp(&b.exe))
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(exe: &str) -> ContextApp {
        ContextApp {
            exe: exe.to_string(),
            name: exe.to_string(),
            path: String::new(),
        }
    }

    #[test]
    fn exe_key_uses_basename_case_insensitively() {
        assert_eq!(exe_key(r"C:\Program Files\App\Chrome.EXE"), "chrome.exe");
        assert_eq!(exe_key("notepad.exe"), "notepad.exe");
        assert_eq!(exe_key("  "), "");
    }

    #[test]
    fn context_levels_respect_lists_and_blacklist_priority() {
        let white = vec![app("code.exe"), app("notepad.exe")];
        let black = vec![app("code.exe"), app("game.exe")];
        assert!(!context_allowed(0, "notepad.exe", &white, &black));
        assert!(context_allowed(1, "notepad.exe", &white, &black));
        assert!(context_allowed(1, "chrome.exe", &white, &black));
        assert!(!context_allowed(1, "game.exe", &white, &black));
        assert!(!context_allowed(2, "code.exe", &white, &black));
        assert!(context_allowed(2, "notepad.exe", &white, &black));
        assert!(!context_allowed(2, "chrome.exe", &white, &black));
    }

    #[test]
    fn desktop_window_is_detected_by_explorer_class() {
        assert!(is_desktop_window("explorer.exe", "Progman"));
        assert!(is_desktop_window("EXPLORER.EXE", "WorkerW"));
        assert!(!is_desktop_window("explorer.exe", "CabinetWClass"));
        assert!(!is_desktop_window("notepad.exe", "Progman"));
        assert!(!is_desktop_window("", "Progman"));
    }

    #[test]
    fn normalize_entry_requires_basename_and_existing_manual_path() {
        let entry = normalize_entry("CHROME.EXE", "Google Chrome", "").unwrap();
        assert_eq!(entry.exe, "chrome.exe");
        assert_eq!(entry.name, "Google Chrome");
        assert!(normalize_entry("", "Bad", "").is_err());
        assert!(normalize_entry("", "Bad", r"C:\definitely\missing\ping-test.exe").is_err());
        assert!(normalize_entry("bad/name.exe", "", "").is_err());
    }
}
