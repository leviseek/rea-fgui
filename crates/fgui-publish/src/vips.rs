//! 可选的 libvips SVG 光栅器。
//!
//! FairyGUI Editor 发布 SVG 图集时使用的正是 libvips（`vips_svgload`）；
//! 动态加载编辑器自带的 `libvips-42.dll` 可得到与官方逐像素一致的抗锯齿结果。
//! 找不到 DLL 时返回 `None`，调用方回退到 resvg。

use crate::Error;
use image::RgbaImage;
use std::ffi::{c_char, c_int, c_void, CString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

type VipsImage = c_void;

struct Api {
    _lib: libloading::Library,
    svgload_buffer:
        unsafe extern "C" fn(*const c_void, usize, *mut *mut VipsImage, ...) -> i32,
    new_from_buffer:
        unsafe extern "C" fn(*mut c_void, usize, *const c_char, ...) -> *mut VipsImage,
    image_get_width: unsafe extern "C" fn(*const VipsImage) -> i32,
    image_get_height: unsafe extern "C" fn(*const VipsImage) -> i32,
    image_write_to_file: unsafe extern "C" fn(*mut VipsImage, *const c_char, ...) -> i32,
    resize: unsafe extern "C" fn(*mut VipsImage, *mut *mut VipsImage, f64, ...) -> i32,
    object_unref: unsafe extern "C" fn(*mut c_void),
    error_buffer: unsafe extern "C" fn() -> *const c_char,
    error_clear: unsafe extern "C" fn(),
}

unsafe impl Send for Api {}
unsafe impl Sync for Api {}

static API: OnceLock<Option<Api>> = OnceLock::new();

fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for key in ["FAIRYGUI_VIPS_DLL", "VIPS_DLL", "LIBVIPS_PATH"] {
        if let Ok(v) = std::env::var(key) {
            if !v.is_empty() {
                out.push(PathBuf::from(v));
            }
        }
    }
    if let Ok(root) = std::env::var("FAIRYGUI_EDITOR") {
        out.push(
            PathBuf::from(root)
                .join("FairyGUI-Editor_Data/Plugins/x86_64/libvips-42.dll"),
        );
    }
    out.push(PathBuf::from(
        r"C:\dev\FairyGUI-Editor\FairyGUI-Editor_Data\Plugins\x86_64\libvips-42.dll",
    ));
    out.push(PathBuf::from("libvips-42.dll"));
    out.push(PathBuf::from("libvips.dll"));
    out
}

fn load() -> Option<Api> {
    for p in candidates() {
        if !p.is_file() {
            continue;
        }
        unsafe {
            let lib = match libloading::Library::new(&p) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let init: libloading::Symbol<unsafe extern "C" fn(*const c_char) -> i32> =
                match lib.get(b"vips_init\0") {
                    Ok(v) => v,
                    Err(_) => continue,
                };
            let arg = CString::new("fgui-publish").unwrap();
            if init(arg.as_ptr()) != 0 {
                continue;
            }
            let svgload_buffer = match lib.get(b"vips_svgload_buffer\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            let new_from_buffer = match lib.get(b"vips_image_new_from_buffer\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            let image_get_width = match lib.get(b"vips_image_get_width\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            let image_get_height = match lib.get(b"vips_image_get_height\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            let image_write_to_file = match lib.get(b"vips_image_write_to_file\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            let resize = match lib.get(b"vips_resize\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            let object_unref = match lib.get(b"g_object_unref\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            let error_buffer = match lib.get(b"vips_error_buffer\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            let error_clear = match lib.get(b"vips_error_clear\0") {
                Ok(v) => *v,
                Err(_) => continue,
            };
            return Some(Api {
                _lib: lib,
                svgload_buffer,
                new_from_buffer,
                image_get_width,
                image_get_height,
                image_write_to_file,
                resize,
                object_unref,
                error_buffer,
                error_clear,
            });
        }
    }
    None
}

fn api() -> Option<&'static Api> {
    if std::env::var_os("FGUI_NO_VIPS").is_some() {
        return None;
    }
    API.get_or_init(load).as_ref()
}

/// 当前进程是否能使用 libvips（用于测试选择严格阈值）。
pub fn available() -> bool {
    api().is_some()
}

unsafe fn load_at(api: &Api, data: &[u8], scale: f64) -> Option<*mut VipsImage> {
    let mut out: *mut VipsImage = std::ptr::null_mut();
    let mut buf = data.to_vec();
    let r = (api.svgload_buffer)(
        buf.as_mut_ptr() as *const c_void,
        buf.len(),
        &mut out,
        b"scale\0".as_ptr() as *const c_char,
        scale,
        std::ptr::null::<c_char>(),
    );
    if r != 0 || out.is_null() {
        let msg = (api.error_buffer)();
        if !msg.is_null() {
            let _ = std::ffi::CStr::from_ptr(msg);
        }
        (api.error_clear)();
        return None;
    }
    Some(out)
}

unsafe fn resize_to(
    api: &Api,
    image: *mut VipsImage,
    width: i32,
    height: i32,
) -> Option<*mut VipsImage> {
    let ow = (api.image_get_width)(image);
    let oh = (api.image_get_height)(image);
    if ow == width && oh == height {
        return Some(image);
    }
    if ow <= 0 || oh <= 0 {
        unref(api, image);
        return None;
    }
    let mut out: *mut VipsImage = std::ptr::null_mut();
    let r = (api.resize)(
        image,
        &mut out,
        width as f64 / ow as f64,
        b"vscale\0".as_ptr() as *const c_char,
        height as f64 / oh as f64,
        b"kernel\0".as_ptr() as *const c_char,
        0 as c_int,
        std::ptr::null::<c_char>(),
    );
    if r != 0 || out.is_null() {
        (api.error_clear)();
        unref(api, image);
        return None;
    }
    unref(api, image);
    Some(out)
}

unsafe fn write_image(
    api: &Api,
    image: *mut VipsImage,
) -> Result<Option<RgbaImage>, Error> {
    let tmp = std::env::temp_dir().join(format!(
        "fgui-svg-{}-{}.png",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let cpath = CString::new(tmp.to_string_lossy().as_bytes())
        .map_err(|e| Error::Format(format!("临时路径含 NUL：{e}")))?;
    let wr = (api.image_write_to_file)(image, cpath.as_ptr(), std::ptr::null::<c_char>());
    unref(api, image);
    if wr != 0 {
        (api.error_clear)();
        let _ = std::fs::remove_file(&tmp);
        return Ok(None);
    }
    let img = image::open(&tmp)
        .map_err(|e| Error::Format(format!("libvips 输出 PNG 失败：{e}")))?;
    let _ = std::fs::remove_file(&tmp);
    Ok(Some(img.to_rgba8()))
}

unsafe fn unref(api: &Api, image: *mut VipsImage) {
    if !image.is_null() {
        (api.object_unref)(image as *mut c_void);
    }
}

/// 用 libvips 解码内存中的 JPEG/PNG（`.jta` 帧纹理），与官方解码逐像素一致。
pub fn decode_memory(data: &[u8]) -> Result<Option<RgbaImage>, Error> {
    let Some(api) = api() else {
        return Ok(None);
    };
    unsafe {
        let mut buf = data.to_vec();
        let image = (api.new_from_buffer)(
            buf.as_mut_ptr() as *mut c_void,
            buf.len(),
            b"\0".as_ptr() as *const c_char,
            std::ptr::null::<c_char>(),
        );
        if image.is_null() {
            (api.error_clear)();
            return Ok(None);
        }
        write_image(api, image)
    }
}

/// 用 libvips 按目标尺寸渲染 SVG；不可用/尺寸不符时返回 `Ok(None)`。
pub fn render_svg(path: &Path, width: i32, height: i32) -> Result<Option<RgbaImage>, Error> {
    if width <= 0 || height <= 0 {
        return Ok(None);
    }
    let Some(api) = api() else {
        return Ok(None);
    };
    let data = std::fs::read(path)
        .map_err(|e| Error::Io(format!("读 SVG {} 失败：{e}", path.display())))?;
    unsafe {
        let base = match load_at(api, &data, 1.0) {
            Some(v) => v,
            None => return Ok(None),
        };
        let iw = (api.image_get_width)(base);
        let ih = (api.image_get_height)(base);
        unref(api, base);
        if iw <= 0 || ih <= 0 {
            return Ok(None);
        }
        // 官方 `VImage.New`：按 cover 比例加载，再用 hscale/vscale + kernel=NEAREST
        // 精调到目标尺寸（非等比只发生在这一步）。
        let scale = (width as f64 / iw as f64).max(height as f64 / ih as f64);
        let image = match load_at(api, &data, scale) {
            Some(v) => v,
            None => return Ok(None),
        };
        let image = match resize_to(api, image, width, height) {
            Some(v) => v,
            None => return Ok(None),
        };
        write_image(api, image)
    }
}
