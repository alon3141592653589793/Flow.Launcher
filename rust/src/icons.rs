//! Windows shell icons for results, so rows look like Flow Launcher's.

use slint::Image;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

thread_local! {
    static CACHE: RefCell<HashMap<String, Image>> = RefCell::new(HashMap::new());
}

/// The shell icon for a file or shortcut, 32x32, cached per path.
pub fn for_path(path: &Path) -> Image {
    let key = path.to_string_lossy().to_lowercase();
    if let Some(cached) = CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return cached;
    }
    let image = extract(path).unwrap_or_default();
    CACHE.with(|cache| {
        cache.borrow_mut().insert(key, image.clone());
    });
    image
}

#[cfg(windows)]
fn extract(path: &Path) -> Option<Image> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Graphics::Gdi::{DeleteObject, GetDC, GetDIBits, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER};
    use windows_sys::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON};
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    const SIZE: i32 = 32;

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut file_info: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let found = unsafe {
        SHGetFileInfoW(
            wide.as_ptr(),
            0,
            &mut file_info,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON,
        )
    };
    if found == 0 || file_info.hIcon.is_null() {
        return None;
    }

    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    let lines = unsafe {
        let mut icon_info: ICONINFO = std::mem::zeroed();
        if GetIconInfo(file_info.hIcon, &mut icon_info) == 0 {
            0
        } else {
            let mut bitmap: BITMAPINFO = std::mem::zeroed();
            bitmap.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bitmap.bmiHeader.biWidth = SIZE;
            bitmap.bmiHeader.biHeight = -SIZE;
            bitmap.bmiHeader.biPlanes = 1;
            bitmap.bmiHeader.biBitCount = 32;
            bitmap.bmiHeader.biCompression = 0;

            let dc = GetDC(std::ptr::null_mut());
            let drawn = GetDIBits(
                dc,
                icon_info.hbmColor,
                0,
                SIZE as u32,
                pixels.as_mut_ptr() as *mut _,
                &mut bitmap,
                0,
            );
            ReleaseDC(std::ptr::null_mut(), dc);
            DeleteObject(icon_info.hbmColor as _);
            DeleteObject(icon_info.hbmMask as _);
            drawn
        }
    };
    unsafe {
        DestroyIcon(file_info.hIcon);
    }
    if lines == 0 {
        return None;
    }

    // Windows hands back BGRA; icons without an alpha channel use black as the mask.
    let mut opaque = false;
    for index in (3..pixels.len()).step_by(4) {
        if pixels[index] != 0 {
            opaque = true;
            break;
        }
    }
    for index in (0..pixels.len()).step_by(4) {
        let blue = pixels[index];
        let green = pixels[index + 1];
        let red = pixels[index + 2];
        let alpha = pixels[index + 3];
        pixels[index] = red;
        pixels[index + 1] = green;
        pixels[index + 2] = blue;
        pixels[index + 3] = if opaque {
            alpha
        } else if red == 0 && green == 0 && blue == 0 {
            0
        } else {
            255
        };
    }

    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(SIZE as u32, SIZE as u32);
    buffer.make_mut_bytes().copy_from_slice(&pixels);
    Some(Image::from_rgba8(buffer))
}

#[cfg(not(windows))]
fn extract(_path: &Path) -> Option<Image> {
    None
}
