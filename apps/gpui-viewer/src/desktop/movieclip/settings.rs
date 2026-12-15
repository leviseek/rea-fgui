use super::*;
use fgui_model::resourceedit::MovieSettings;

pub(super) struct Settings {
    snapshot: MovieSettings,
    atlas: Entity<TextInput>,
}

impl Editor {
    pub(in crate::desktop) fn movie_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = self
            .movie
            .as_mut()
            .filter(|p| p.rail_enabled() && p.draft.readonly.is_none())
        else {
            return;
        };
        p.pause(Instant::now());
        match self
            .ws
            .project
            .movie_settings(&p.draft.package, &p.draft.id)
        {
            Ok(snapshot) => {
                let atlas = cx.new(|cx| {
                    let mut input = TextInput::new("留空使用默认图集", cx);
                    input.set(snapshot.atlas.clone(), cx);
                    input
                });
                window.focus(&atlas.focus_handle(cx));
                p.settings = Some(Settings { snapshot, atlas });
                p.notice.clear();
            }
            Err(e) => p.notice = e.to_string(),
        }
        cx.notify();
    }
    pub(in crate::desktop) fn save_movie_settings(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.movie.as_mut() else { return };
        let Some(s) = p.settings.as_mut() else { return };
        s.snapshot.atlas = s.atlas.read(cx).content.trim().into();
        match self.ws.project.save_movie_settings(&s.snapshot) {
            Ok(()) => {
                p.settings = None;
                p.notice = "资源设置已保存，重新发布后生效".into();
            }
            Err(e) => p.notice = e.to_string(),
        }
        cx.notify();
    }
}
impl Player {
    pub(in crate::desktop) fn toggle_smoothing(&mut self) {
        if let Some(s) = &mut self.settings {
            s.snapshot.smoothing = !s.snapshot.smoothing;
        }
    }
    pub(in crate::desktop) fn set_atlas(&self, name: &str, cx: &mut Context<Editor>) {
        if let Some(s) = &self.settings {
            s.atlas.update(cx, |f, cx| f.set(name.into(), cx));
        }
    }
    pub(super) fn settings_tools(&self, mut tools: Div, cx: &mut Context<Editor>) -> Div {
        let s = self.settings.as_ref().unwrap();
        tools = tools
            .child(
                button(if s.snapshot.smoothing {
                    "平滑采样：开"
                } else {
                    "平滑采样：关"
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.movie.as_mut().unwrap().toggle_smoothing();
                    cx.notify();
                })),
            )
            .child("图集名")
            .child(div().w(px(185.)).child(s.atlas.clone()));
        for (label, name) in [("默认图集", ""), ("每张纹理独立", "alone_npot")] {
            tools = tools.child(button(label).on_click(cx.listener(move |this, _, _, cx| {
                this.movie.as_ref().unwrap().set_atlas(name, cx);
                cx.notify();
            })));
        }
        tools
            .child(
                button("保存资源设置")
                    .bg(rgb(0x226452))
                    .on_click(cx.listener(|this, _, _, cx| this.save_movie_settings(cx))),
            )
            .child(button("取消").on_click(cx.listener(|this, _, _, cx| {
                let p = this.movie.as_mut().unwrap();
                p.settings = None;
                p.notice.clear();
                cx.notify();
            })))
    }
}
