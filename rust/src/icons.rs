//! Windows shell icons for results, so rows look like Flow Launcher's.
//!
//! The Win32 calls are declared here directly: the windows-sys crate reshuffles these
//! items between versions, and a fixed set of externs keeps the build stable.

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
mod win {
    pub type Handle = *mut core::ffi::c_void;

    #[repr(C)]
    pub struct ShFileInfoW {
        pub h_icon: Handle,
        pub i_icon: i32,
        pub dw_attributes: u32,
        pub sz_display_name: [u16; 260],
        pub sz_type_name: [u16; 80],
    }

    #[repr(C)]
    pub struct IconInfo {
        pub f_icon: i32,
        pub x_hotspot: u32,
        pub y_hotspot: u32,
        pub hbm_mask: Handle,
        pub hbm_color: Handle,
    }

    #[repr(C)]
    pub struct BitmapInfoHeader {
        pub bi_size: u32,
        pub bi_width: i32,
        pub bi_height: i32,
        pub bi_planes: u16,
        pub bi_bit_count: u16,
        pub bi_compression: u32,
        pub bi_size_image: u32,
        pub bi_x_pels_per_meter: i32,
        pub bi_y_pels_per_meter: i32,
        pub bi_clr_used: u32,
        pub bi_clr_important: u32,
    }

    #[repr(C)]
    pub struct BitmapInfo {
        pub bmi_header: BitmapInfoHeader,
        pub bmi_colors: [u32; 1],
    }

    pub const SHGFI_ICON: u32 = 0x0000_0100;
    pub const SHGFI_SMALLICON: u32 = 0x0000_0001;

    #[link(name = "shell32")]
    extern "system" {
        pub fn SHGetFileInfoW(
            psz_path: *const u16,
            dw_file_attributes: u32,
            psfi: *mut ShFileInfoW,
            cb_file_info: u32,
            u_flags: u32,
        ) -> usize;
    }

    #[link(name = "user32")]
    extern "system" {
        pub fn GetDC(hwnd: Handle) -> Handle;
        pub fn ReleaseDC(hwnd: Handle, hdc: Handle) -> i32;
        pub fn DestroyIcon(hicon: Handle) -> i32;
        pub fn GetIconInfo(hicon: Handle, piconinfo: *mut IconInfo) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        pub fn GetDIBits(
            hdc: Handle,
            hbm: Handle,
            start: u32,
            clines: u32,
            lpvbits: *mut core::ffi::c_void,
            lpbmi: *mut BitmapInfo,
            usage: u32,
        ) -> i32;
        pub fn DeleteObject(ho: Handle) -> i32;
    }
}

#[cfg(windows)]
fn extract(path: &Path) -> Option<Image> {
    use std::os::windows::ffi::OsStrExt;
    use win::*;

    const SIZE: i32 = 32;

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut file_info: ShFileInfoW = unsafe { std::mem::zeroed() };
    let found = unsafe {
        SHGetFileInfoW(
            wide.as_ptr(),
            0,
            &mut file_info,
            std::mem::size_of::<ShFileInfoW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON,
        )
    };
    if found == 0 || file_info.h_icon.is_null() {
        return None;
    }

    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    let lines = unsafe {
        let mut icon_info: IconInfo = std::mem::zeroed();
        if GetIconInfo(file_info.h_icon, &mut icon_info) == 0 {
            0
        } else {
            let mut bitmap: BitmapInfo = std::mem::zeroed();
            bitmap.bmi_header.bi_size = std::mem::size_of::<BitmapInfoHeader>() as u32;
            bitmap.bmi_header.bi_width = SIZE;
            bitmap.bmi_header.bi_height = -SIZE;
            bitmap.bmi_header.bi_planes = 1;
            bitmap.bmi_header.bi_bit_count = 32;
            bitmap.bmi_header.bi_compression = 0;

            let dc = GetDC(std::ptr::null_mut());
            let drawn = GetDIBits(
                dc,
                icon_info.hbm_color,
                0,
                SIZE as u32,
                pixels.as_mut_ptr() as *mut core::ffi::c_void,
                &mut bitmap,
                0,
            );
            ReleaseDC(std::ptr::null_mut(), dc);
            DeleteObject(icon_info.hbm_color);
            DeleteObject(icon_info.hbm_mask);
            drawn
        }
    };
    unsafe {
        DestroyIcon(file_info.h_icon);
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
