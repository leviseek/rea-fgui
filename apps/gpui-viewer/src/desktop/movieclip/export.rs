use super::*;
use fgui_model::MovieclipState;
use fgui_render::MovieClip;
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};

/// Only publish a complete sequence. Keep the staging directory on the same volume.
pub(super) fn write_sequence(dest: &Path, state: MovieclipState) -> Result<(), String> {
    let parent = dest.parent().ok_or("无效的导出目录")?;
    let available = || match dest.try_exists() {
        Ok(false) => Ok(()),
        Ok(true) => Err(format!("{} 已存在，请选择其他位置", dest.display())),
        Err(e) => Err(e.to_string()),
    };
    available()?;
    let mut clip = MovieClip::from_state(state)?;
    let staging = tempfile::Builder::new()
        .prefix(".movieclip-")
        .tempdir_in(parent)
        .map_err(|e| e.to_string())?;
    for i in 0..clip.frame_count() {
        let name = format!("frame_{:05}.png", i + 1);
        let pixels = clip.pixels(i).map_err(|e| format!("{name}: {e}"))?;
        let file =
            fs::File::create_new(staging.path().join(&name)).map_err(|e| format!("{name}: {e}"))?;
        let mut out = BufWriter::new(file);
        pixels
            .write_to(&mut out, image::ImageFormat::Png)
            .map_err(|e| format!("{name}: {e}"))?;
        out.flush().map_err(|e| format!("{name}: {e}"))?;
    }
    available()?;
    fs::rename(staging.path(), dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let _ = staging.keep();
    Ok(())
}

impl Player {
    pub(in crate::desktop) fn begin_export(&mut self) -> bool {
        if self.busy || self.fields.is_some() || self.confirm.is_some() {
            return false;
        }
        self.pause(Instant::now());
        self.busy = true;
        self.notice = "正在选择目录并导出 PNG 序列…".into();
        true
    }
    pub(in crate::desktop) fn finish_export(&mut self, result: Result<Option<String>, String>) {
        self.busy = false;
        self.notice = match result {
            Ok(msg) => msg.unwrap_or_default(),
            Err(e) => format!("导出失败：{e}"),
        };
    }
}
impl Editor {
    pub(super) fn export_movie(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.movie.as_mut() else { return };
        if !p.begin_export() {
            return;
        }
        let mut folder = p.path.file_stem().unwrap_or_default().to_owned();
        folder.push("_frames");
        cx.notify();
        let paths = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("导出到此目录".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = match paths.await {
                Ok(Ok(Some(paths))) if !paths.is_empty() => {
                    let dest = paths[0].join(folder);
                    let Ok(Some(state)) = this.update(cx, |this, _| {
                        this.movie
                            .as_ref()
                            .filter(|p| p.busy)
                            .map(|p| p.draft.clip.state().clone())
                    }) else {
                        return;
                    };
                    cx.background_executor()
                        .spawn(async move {
                            let n = state.frames.len();
                            write_sequence(&dest, state)?;
                            Ok(Some(format!("已导出 {n} 帧：{}", dest.display())))
                        })
                        .await
                }
                Ok(Ok(_)) => Ok(None),
                Ok(Err(e)) => Err(e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(p) = this.movie.as_mut().filter(|p| p.busy) {
                    p.finish_export(result);
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
