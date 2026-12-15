use super::*;
use std::{io::Cursor, path::PathBuf};

#[derive(Clone)]
pub(super) struct Batch {
    pub replace: bool,
    pub images: Vec<(Arc<Vec<u8>>, i32, i32)>,
}

// Compare digit runs by magnitude, even for numbers too large to parse as u64.
fn natural(mut a: &[u8], mut b: &[u8]) -> std::cmp::Ordering {
    while let (Some(&x), Some(&y)) = (a.first(), b.first()) {
        if x.is_ascii_digit() && y.is_ascii_digit() {
            let digits = |v: &[u8]| v.iter().take_while(|c| c.is_ascii_digit()).count();
            let (m, n) = (digits(a), digits(b));
            let (l, r) = (&a[..m], &b[..n]);
            let start = |v: &[u8]| v.iter().position(|&c| c != b'0').unwrap_or(v.len());
            let (l, r) = (&l[start(l)..], &r[start(r)..]);
            let cmp = l.len().cmp(&r.len()).then_with(|| l.cmp(r));
            if !cmp.is_eq() {
                return cmp;
            }
            a = &a[m..];
            b = &b[n..];
        } else {
            let cmp = x.to_ascii_lowercase().cmp(&y.to_ascii_lowercase());
            if !cmp.is_eq() {
                return cmp;
            }
            a = &a[1..];
            b = &b[1..];
        }
    }
    a.len().cmp(&b.len())
}
pub(super) fn read_image(
    path: &std::path::Path,
    remaining: &mut u64,
) -> Result<(Vec<u8>, image::DynamicImage), String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let meta = std::fs::metadata(&path).map_err(|e| format!("{name}: {e}"))?;
    if !meta.is_file() || meta.len() > *remaining {
        return Err(format!("{name}：请选择普通图片文件，单批不超过 128 MiB"));
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
    *remaining = remaining
        .checked_sub(bytes.len() as u64)
        .ok_or("单批图片超过 128 MiB")?;
    let format = match image::guess_format(&bytes) {
        Ok(f @ (image::ImageFormat::Png | image::ImageFormat::Jpeg)) => f,
        _ => return Err(format!("{name}：只支持 PNG 或 JPEG")),
    };
    let reader = || image::ImageReader::with_format(Cursor::new(&bytes), format);
    let (w, h) = reader()
        .into_dimensions()
        .map_err(|e| format!("{name}: {e}"))?;
    if w == 0 || h == 0 || w.max(h) > 8192 || w * h > 16_777_216 {
        return Err(format!("{name}：图片尺寸无效或过大 ({w} × {h})"));
    }
    let mut decoder = reader();
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(128 << 20);
    decoder.limits(limits);
    let decoded = decoder.decode().map_err(|e| format!("{name}: {e}"))?;
    Ok((bytes, decoded))
}
impl Batch {
    pub fn read(mut paths: Vec<PathBuf>, replace: bool) -> Result<Self, String> {
        if paths.is_empty() || paths.len() > 32767 || (replace && paths.len() != 1) {
            return Err("替换限一张，导入限 1 到 32767 张".into());
        }
        paths.sort_by(|a, b| {
            natural(
                a.file_name().unwrap_or_default().as_encoded_bytes(),
                b.file_name().unwrap_or_default().as_encoded_bytes(),
            )
            .then_with(|| a.cmp(b))
        });
        let mut images = Vec::with_capacity(paths.len());
        let mut remaining = 128u64 << 20;
        for path in paths {
            let (bytes, decoded) = read_image(&path, &mut remaining)?;
            let (w, h) = (decoded.width(), decoded.height());
            images.push((Arc::new(bytes), w as i32, h as i32));
        }
        Ok(Self { replace, images })
    }
}
impl Editor {
    pub(super) fn pick_images(&mut self, replace: bool, cx: &mut Context<Self>) {
        let Some(p) = self.movie.as_mut() else {
            return;
        };
        if p.busy || p.draft.readonly.is_some() {
            return;
        }
        p.pause(Instant::now());
        p.busy = true;
        p.notice.clear();
        cx.notify();
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: !replace,
            prompt: Some(
                if replace {
                    "替换当前帧"
                } else {
                    "导入图片序列"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let result = match paths.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => Some(
                    cx.background_executor()
                        .spawn(async move { Batch::read(paths, replace) })
                        .await,
                ),
                Ok(Ok(_)) => None,
                Ok(Err(e)) => Some(Err(e.to_string())),
                Err(e) => Some(Err(e.to_string())),
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(p) = this.movie.as_mut().filter(|p| p.busy) {
                    p.busy = false;
                    match result {
                        Some(Ok(batch)) => p.change(Change::Images(batch)),
                        Some(Err(e)) => p.notice = e,
                        None => {}
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
