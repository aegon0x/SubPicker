// Native Windows bits: message boxes, file / folder dialogs (owned by the active SubPicker window)
use crate::services::wide;
use raw_window_handle::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
use std::num::NonZeroIsize;
use std::path::PathBuf;

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, flags: u32) -> i32;
    fn GetActiveWindow() -> isize;
    fn GetWindow(hwnd: isize, cmd: u32) -> isize;
    fn GetWindowTextW(hwnd: isize, buf: *mut u16, n: i32) -> i32;
    fn GetClassNameW(hwnd: isize, buf: *mut u16, n: i32) -> i32;
    fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
    fn EnumThreadWindows(thread: u32, cb: extern "system" fn(isize, isize) -> i32, param: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
}

#[repr(C)]
#[allow(non_snake_case)]
struct ShFileOpStructW {
    hwnd: isize,
    wFunc: u32,
    pFrom: *const u16,
    pTo: *const u16,
    fFlags: u16,
    fAnyOperationsAborted: i32,
    hNameMappings: *mut std::ffi::c_void,
    lpszProgressTitle: *const u16,
}

#[link(name = "shell32")]
extern "system" {
    fn SHFileOperationW(op: *mut ShFileOpStructW) -> i32;
}

/// Move files to the Recycle Bin. Windows asks first if a file can only be deleted for good (e.g. on a network drive).
pub fn recycle(paths: &[String]) {
    let mut from: Vec<u16> = vec![];
    for p in paths { from.extend(crate::services::short_arg(p).encode_utf16()); from.push(0); }
    from.push(0);
    // FO_DELETE; FOF_SILENT | FOF_NOCONFIRMATION | FOF_ALLOWUNDO | FOF_NOERRORUI | FOF_WANTNUKEWARNING
    let mut op = ShFileOpStructW { hwnd: active(), wFunc: 3, pFrom: from.as_ptr(), pTo: std::ptr::null(), fFlags: 0x4 | 0x10 | 0x40 | 0x400 | 0x4000,
        fAnyOperationsAborted: 0, hNameMappings: std::ptr::null_mut(), lpszProgressTitle: std::ptr::null() };
    unsafe { SHFileOperationW(&mut op); }
}

extern "system" fn collect_window(hwnd: isize, param: isize) -> i32 {
    unsafe { (*(param as *mut Vec<isize>)).push(hwnd); }
    1
}

/// Make the dialog with this title an owned window of the other one: it stays in front of it and is minimized and
/// restored together with it, so it can't get lost while it blocks the main window.
pub fn own_window(title: &str, owner: &str) {
    let mut all: Vec<isize> = vec![];
    unsafe { EnumThreadWindows(GetCurrentThreadId(), collect_window, &mut all as *mut Vec<isize> as isize); }
    let text = |h: isize, class: bool| {
        let mut b = [0u16; 256];
        let n = unsafe { if class { GetClassNameW(h, b.as_mut_ptr(), 256) } else { GetWindowTextW(h, b.as_mut_ptr(), 256) } };
        String::from_utf16_lossy(&b[..n.max(0) as usize])
    };
    let find = |t: &str| all.iter().copied().find(|&h| text(h, false) == t && text(h, true) != "#32770");      // not a message box
    let (Some(main), Some(dlg)) = (find(owner), find(title)) else { return };
    // GW_OWNER = 4, GWLP_HWNDPARENT = -8
    unsafe { if GetWindow(dlg, 4) != main { SetWindowLongPtrW(dlg, -8, main); } }
}

#[repr(C)]
#[allow(non_snake_case)]
struct OpenFileNameW {
    lStructSize: u32,
    hwndOwner: isize,
    hInstance: isize,
    lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16,
    nMaxCustFilter: u32,
    nFilterIndex: u32,
    lpstrFile: *mut u16,
    nMaxFile: u32,
    lpstrFileTitle: *mut u16,
    nMaxFileTitle: u32,
    lpstrInitialDir: *const u16,
    lpstrTitle: *const u16,
    Flags: u32,
    nFileOffset: u16,
    nFileExtension: u16,
    lpstrDefExt: *const u16,
    lCustData: isize,
    lpfnHook: *const std::ffi::c_void,
    lpTemplateName: *const u16,
    pvReserved: *mut std::ffi::c_void,
    dwReserved: u32,
    FlagsEx: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
}

pub fn active() -> isize { unsafe { GetActiveWindow() } }

fn mb(text: &str, flags: u32) -> i32 {
    let t = wide(text);
    let c = wide("SubPicker");
    unsafe { MessageBoxW(active(), t.as_ptr(), c.as_ptr(), flags) }
}
pub fn info(text: &str) { mb(text, 0x40); }
pub fn warn(text: &str) { mb(text, 0x30); }
pub fn error(text: &str) { mb(text, 0x10); }
pub fn yes_no(text: &str) -> bool { mb(text, 0x04 | 0x20) == 6 }

/// The active window as an owner for rfd dialogs
struct Owner(isize);
impl HasWindowHandle for Owner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let h = Win32WindowHandle::new(NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?);
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(h)) })
    }
}
impl HasDisplayHandle for Owner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> { Ok(DisplayHandle::windows()) }
}

fn dialog(title: &str, start: &str) -> rfd::FileDialog {
    let mut d = rfd::FileDialog::new().set_title(title);
    let h = active();
    if h != 0 { d = d.set_parent(&Owner(h)); }
    if !start.is_empty() {
        let p = std::path::Path::new(start);
        if p.is_dir() { d = d.set_directory(p); }
        else if let Some(parent) = p.parent() { if parent.is_dir() { d = d.set_directory(parent); } }
    }
    d
}

fn s(p: PathBuf) -> String { crate::services::long_name(&p.to_string_lossy()) }

pub fn folder(title: &str, start: &str) -> Option<String> { dialog(title, start).pick_folder().map(s) }

/// filters: [(name, [ext without dot])]; an empty ext list = all files
pub fn file(title: &str, filters: &[(&str, &[&str])], start: &str) -> Option<String> {
    let mut d = dialog(title, start);
    for (n, e) in filters { d = d.add_filter(*n, if e.is_empty() { &["*"][..] } else { e }); }
    d.pick_file().map(s)
}
pub fn files(title: &str, filters: &[(&str, &[&str])], start: &str) -> Vec<String> {
    let mut d = dialog(title, start);
    for (n, e) in filters { d = d.add_filter(*n, if e.is_empty() { &["*"][..] } else { e }); }
    d.pick_files().unwrap_or_default().into_iter().map(s).collect()
}
pub fn save(title: &str, filters: &[(&str, &[&str])], start_dir: &str, name: &str) -> Option<String> {
    let mut d = dialog(title, start_dir).set_file_name(name);
    for (n, e) in filters { d = d.add_filter(*n, e); }
    d.save_file().map(s)
}

/// One window for both: pick an .mks file, or go into a folder and press Open with
/// "Select this folder" in the name box (the classic open dialog without the must-exist check).
pub fn open_folder_or_file(title: &str, start: &str) -> Option<String> {
    let filter: Vec<u16> = "Folder or MKS file\0*.mks\0All files\0*.*\0\0".encode_utf16().collect();
    let mut buf = vec![0u16; 32768];
    let init: Vec<u16> = "Select this folder".encode_utf16().collect();
    buf[..init.len()].copy_from_slice(&init);
    let t = wide(title);
    let dir = wide(start);
    let mut ofn = OpenFileNameW {
        lStructSize: std::mem::size_of::<OpenFileNameW>() as u32,
        hwndOwner: active(),
        hInstance: 0,
        lpstrFilter: filter.as_ptr(),
        lpstrCustomFilter: std::ptr::null_mut(),
        nMaxCustFilter: 0,
        nFilterIndex: 1,
        lpstrFile: buf.as_mut_ptr(),
        nMaxFile: buf.len() as u32,
        lpstrFileTitle: std::ptr::null_mut(),
        nMaxFileTitle: 0,
        lpstrInitialDir: if start.is_empty() { std::ptr::null() } else { dir.as_ptr() },
        lpstrTitle: t.as_ptr(),
        // OFN_EXPLORER | OFN_NOVALIDATE | OFN_HIDEREADONLY | OFN_NOCHANGEDIR | OFN_ENABLESIZING
        Flags: 0x0008_0000 | 0x0000_0100 | 0x0000_0004 | 0x0000_0008 | 0x0080_0000,
        nFileOffset: 0,
        nFileExtension: 0,
        lpstrDefExt: std::ptr::null(),
        lCustData: 0,
        lpfnHook: std::ptr::null(),
        lpTemplateName: std::ptr::null(),
        pvReserved: std::ptr::null_mut(),
        dwReserved: 0,
        FlagsEx: 0,
    };
    if unsafe { GetOpenFileNameW(&mut ofn) } == 0 { return None; }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(crate::services::long_name(&String::from_utf16_lossy(&buf[..n])))
}
