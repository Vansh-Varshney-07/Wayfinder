use std::path::PathBuf;

#[cfg(windows)]
pub fn animations_enabled() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };

    let mut enabled = 0_i32;
    // This action writes one Win32 BOOL into the supplied buffer.
    let success = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast(),
            0,
        )
    };
    success != 0 && enabled != 0
}

#[cfg(not(windows))]
pub fn animations_enabled() -> bool {
    true
}

#[cfg(windows)]
pub fn local_time() -> (&'static str, String) {
    use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};

    let mut local = SYSTEMTIME::default();
    // GetLocalTime writes a complete SYSTEMTIME into the supplied buffer.
    unsafe { GetLocalTime(&mut local) };
    let days = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let greeting = match local.wHour {
        0..=11 => "Good morning",
        12..=16 => "Good afternoon",
        _ => "Good evening",
    };
    let stamp = format!(
        "{}, {} {} {}  ·  {:02}:{:02}",
        days[usize::from(local.wDayOfWeek)],
        local.wDay,
        months[usize::from(local.wMonth - 1)],
        local.wYear,
        local.wHour,
        local.wMinute,
    );
    (greeting, stamp)
}

#[cfg(not(windows))]
pub fn local_time() -> (&'static str, String) {
    ("Welcome", String::new())
}

#[cfg(windows)]
pub fn choose_attachment(frame: &eframe::Frame) -> Option<PathBuf> {
    choose_file(frame, "All files\0*.*\0\0")
}

#[cfg(windows)]
#[allow(
    dead_code,
    reason = "Retained for the legacy desktop checkpoint and its tests"
)]
pub fn choose_meeting_text(frame: &eframe::Frame) -> Option<PathBuf> {
    choose_file(frame, "Text files\0*.txt\0\0")
}

#[cfg(windows)]
pub fn choose_library(frame: &eframe::Frame) -> Option<PathBuf> {
    choose_file(frame, "Text and Markdown\0*.txt;*.md;*.markdown\0\0")
}

#[cfg(windows)]
pub fn save_library(frame: &eframe::Frame, suggested: &str) -> Option<PathBuf> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    let RawWindowHandle::Win32(owner) = frame.window_handle().ok()?.as_raw() else {
        return None;
    };
    let safe = suggested.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
    let mut name = vec![0_u16; 32_768];
    for (slot, value) in name
        .iter_mut()
        .zip(safe.chars().take(200).collect::<String>().encode_utf16())
    {
        *slot = value;
    }
    let filter: Vec<_> = "Text and Markdown\0*.txt;*.md\0\0".encode_utf16().collect();
    let mut options = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner.hwnd.get() as _,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: name.as_mut_ptr(),
        nMaxFile: name.len() as u32,
        Flags: OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    if unsafe { GetSaveFileNameW(&mut options) } == 0 {
        return None;
    }
    let end = name.iter().position(|unit| *unit == 0)?;
    Some(PathBuf::from(OsString::from_wide(&name[..end])))
}

#[cfg(not(windows))]
pub fn choose_library(_frame: &eframe::Frame) -> Option<PathBuf> {
    None
}
#[cfg(not(windows))]
pub fn save_library(_frame: &eframe::Frame, _suggested: &str) -> Option<PathBuf> {
    None
}

#[cfg(windows)]
fn choose_file(frame: &eframe::Frame, selection_filter: &str) -> Option<PathBuf> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    let RawWindowHandle::Win32(owner) = frame.window_handle().ok()?.as_raw() else {
        return None;
    };
    let mut name = vec![0_u16; 32_768];
    let filter: Vec<_> = selection_filter.encode_utf16().collect();
    let mut options = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner.hwnd.get() as _,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: name.as_mut_ptr(),
        nMaxFile: name.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    // The dialog borrows the filter and path buffer only for this synchronous call.
    if unsafe { GetOpenFileNameW(&mut options) } == 0 {
        return None;
    }
    let end = name.iter().position(|unit| *unit == 0)?;
    Some(PathBuf::from(OsString::from_wide(&name[..end])))
}

#[cfg(not(windows))]
pub fn choose_attachment(_frame: &eframe::Frame) -> Option<PathBuf> {
    None
}

#[cfg(not(windows))]
pub fn choose_meeting_text(_frame: &eframe::Frame) -> Option<PathBuf> {
    None
}
