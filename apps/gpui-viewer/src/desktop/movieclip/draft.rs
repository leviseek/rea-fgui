use super::import::Batch;
use fgui_model::{MovieclipEdit, MovieclipFile, MovieclipFrame, Project};
use fgui_render::MovieClip;
use std::{collections::BTreeSet, sync::Arc};

pub(super) const LABELS: [&str; 11] = [
    "附加延迟",
    "X",
    "Y",
    "帧宽",
    "帧高",
    "帧率",
    "基础间隔",
    "循环等待",
    "画布宽",
    "画布高",
    "纹理编号",
];
#[derive(Clone)]
pub(super) enum Change {
    Apply([String; 11]),
    Images(Batch),
    Duplicate,
    DuplicateGroup(BTreeSet<usize>),
    Remove,
    Move(isize),
    Offset(i32, i32),
    Trim { all: bool, threshold: u8, pad: i32 },
    Layout(BTreeSet<usize>, super::align::Layout),
    Reorder(BTreeSet<usize>, usize),
    Delay(BTreeSet<usize>, i32),
    Swing,
    Undo,
    Redo,
}

// Snapshot the table, sharing unchanged PNG/JPEG bytes across undo steps.
#[derive(Clone, PartialEq)]
struct Sequence {
    textures: Vec<Arc<Vec<u8>>>,
    frames: Vec<MovieclipFrame>,
    fps: i32,
    raw: i32,
    speed: i32,
    repeat: i32,
    swing: bool,
    w: i32,
    h: i32,
}
pub(super) struct Draft {
    pub clip: MovieClip,
    pub readonly: Option<&'static str>,
    pub(super) package: String,
    pub(super) id: String,
    hash: String,
    current: Sequence,
    saved: Sequence,
    undo: Vec<(Sequence, usize)>,
    redo: Vec<(Sequence, usize)>,
}
impl Draft {
    pub fn new(file: MovieclipFile, readonly: Option<&'static str>) -> Result<Self, String> {
        let s = file.state;
        let readonly =
            readonly.or_else(|| (!matches!(s.version, 101 | 102)).then_some("旧版 JTA 仅支持预览"));
        let current = Sequence {
            textures: s.textures.iter().cloned().map(Arc::new).collect(),
            frames: s.frames.clone(),
            fps: s.fps,
            raw: s.fps_raw,
            speed: s.speed,
            repeat: s.repeat_delay,
            swing: s.swing,
            w: s.width,
            h: s.height,
        };
        Ok(Self {
            clip: MovieClip::from_state(s)?,
            readonly,
            package: file.package,
            id: file.id,
            hash: file.hash,
            saved: current.clone(),
            current,
            undo: vec![],
            redo: vec![],
        })
    }
    pub fn dirty(&self) -> bool {
        self.current != self.saved
    }
    pub fn values(&self, i: usize) -> [String; 11] {
        let s = &self.current;
        let f = &s.frames[i];
        [
            f.delay, f.x, f.y, f.width, f.height, s.fps, s.speed, s.repeat, s.w, s.h, f.texture,
        ]
        .map(|v| v.to_string())
    }
    pub fn change(&mut self, index: usize, change: Change) -> Result<usize, String> {
        if let Some(reason) = self.readonly {
            return Err(reason.into());
        }
        let mut next = self.current.clone();
        let mut selected = index;
        let n = next.frames.len();
        if index >= n {
            return Err("帧号越界".into());
        }
        match &change {
            Change::Apply(values) => {
                let mut data = [0; 11];
                for (j, raw) in values.iter().enumerate() {
                    let (min, max) = match j {
                        1 | 2 => (-32768, 32767),
                        5 => (1, 127),
                        6 => (1, 255),
                        7 => (0, 255),
                        8 | 9 => (1, 8192),
                        10 => (-1, self.clip.state().textures.len() as i32 - 1),
                        _ => (0, 32767),
                    };
                    data[j] = raw
                        .trim()
                        .parse::<i32>()
                        .ok()
                        .filter(|v| (min..=max).contains(v))
                        .ok_or_else(|| format!("{}须为 {min} 到 {max} 的整数", LABELS[j]))?;
                }
                let [delay, x, y, width, height, fps, speed, repeat, w, h, texture] = data;
                if width * height > 16_777_216 {
                    return Err("帧尺寸过大".into());
                }
                next.frames[index] = MovieclipFrame {
                    delay,
                    x,
                    y,
                    width,
                    height,
                    texture,
                };
                if next.fps != fps {
                    next.raw = if fps == self.saved.fps {
                        self.saved.raw
                    } else {
                        fps
                    };
                }
                next.fps = fps;
                next.speed = speed;
                next.repeat = repeat;
                next.w = w;
                next.h = h;
            }
            Change::Images(batch) => {
                if !batch.replace && n + batch.images.len() > 32767 {
                    return Err("导入后超过 32767 帧".into());
                }
                let mut added = Vec::with_capacity(batch.images.len());
                let mut lookup: std::collections::HashMap<_, _> = next
                    .textures
                    .iter()
                    .enumerate()
                    .map(|(i, t)| (t.clone(), i))
                    .collect();
                for (bytes, width, height) in &batch.images {
                    let texture = *lookup.entry(bytes.clone()).or_insert_with(|| {
                        next.textures.push(bytes.clone());
                        next.textures.len() - 1
                    });
                    if texture >= 32767 {
                        return Err("纹理数超过 32767".into());
                    }
                    let mut f = MovieclipFrame {
                        delay: 0,
                        x: 0,
                        y: 0,
                        width: *width,
                        height: *height,
                        texture: texture as i32,
                    };
                    if batch.replace {
                        let old = &next.frames[index];
                        f.delay = old.delay;
                        f.x = old.x;
                        f.y = old.y;
                    }
                    next.w = next.w.max(f.x + f.width);
                    next.h = next.h.max(f.y + f.height);
                    added.push(f);
                }
                if batch.replace {
                    next.frames[index] = added.remove(0);
                } else {
                    selected = index + 1;
                    next.frames.splice(selected..selected, added);
                }
            }
            Change::DuplicateGroup(group) => {
                if group.is_empty()
                    || !group.contains(&index)
                    || group.last().is_some_and(|i| *i >= n)
                    || n + group.len() > 32767
                {
                    return Err("复制帧选区无效或超出数量限制".into());
                }
                let at = group.last().copied().unwrap() + 1;
                let copies = group
                    .iter()
                    .map(|i| next.frames[*i].clone())
                    .collect::<Vec<_>>();
                selected = at + group.range(..index).count();
                next.frames.splice(at..at, copies);
            }
            Change::Duplicate => {
                if n >= 32767 {
                    return Err("已达帧数上限".into());
                }
                selected += 1;
                next.frames.insert(selected, next.frames[index].clone());
            }
            Change::Remove => {
                if n == 1 {
                    return Err("至少保留一帧".into());
                }
                next.frames.remove(index);
                selected = index.min(n - 2);
            }
            Change::Delay(group, delay) => {
                if !(0..=32767).contains(delay) {
                    return Err("附加延迟须为 0 到 32767 的整数".into());
                }
                if group.is_empty() {
                    return Err("请先选帧".into());
                }
                for &i in group {
                    next.frames.get_mut(i).ok_or("帧号越界")?.delay = *delay;
                }
            }
            Change::Reorder(group, target) => {
                if !group.contains(&index) || group.last().is_some_and(|&i| i >= n) || *target >= n
                {
                    return Err("无效的拖拽选区".into());
                }
                if group.contains(target) {
                    return Ok(index);
                }
                // Resolve the drop against the remaining frames, preserving both subsequences.
                let before =
                    *target - group.range(..*target).count() + usize::from(*target > index);
                selected = before + group.range(..index).count();
                let mut moved = Vec::with_capacity(group.len());
                let mut rest = Vec::with_capacity(n);
                for (i, frame) in next.frames.into_iter().enumerate() {
                    if group.contains(&i) {
                        moved.push(frame);
                    } else {
                        rest.push(frame);
                    }
                }
                rest.splice(before..before, moved);
                next.frames = rest;
            }
            Change::Trim {
                all,
                threshold,
                pad,
            } => {
                if let Some(size) = super::trim::crop(
                    &self.clip,
                    &mut next.frames,
                    &mut next.textures,
                    (!*all).then_some(index),
                    *threshold,
                    *pad,
                )? {
                    (next.w, next.h) = size;
                }
            }
            Change::Layout(group, action) => {
                action.apply(&mut next.frames, group, &mut next.w, &mut next.h)?
            }
            Change::Offset(x, y) => {
                if i16::try_from(*x).is_err() || i16::try_from(*y).is_err() {
                    return Err("偏移超出 -32768 到 32767 的范围".into());
                }
                next.frames[index].x = *x;
                next.frames[index].y = *y;
            }
            Change::Move(delta) => {
                selected = index
                    .checked_add_signed(*delta)
                    .filter(|i| *i < n)
                    .ok_or("已到序列边界")?;
                next.frames.swap(index, selected);
            }
            Change::Swing => next.swing = !next.swing,
            Change::Undo => (next, selected) = self.undo.last().ok_or("没有可撤销的修改")?.clone(),
            Change::Redo => (next, selected) = self.redo.last().ok_or("没有可重做的修改")?.clone(),
        }
        if next == self.current {
            return Ok(selected);
        }
        let state = fgui_model::MovieclipState {
            version: self.clip.state().version,
            frames: next.frames.clone(),
            fps: next.fps,
            fps_raw: next.raw,
            speed: next.speed,
            repeat_delay: next.repeat,
            swing: next.swing,
            width: next.w,
            height: next.h,
            textures: next.textures.iter().map(|t| (**t).clone()).collect(),
        };
        let clip = MovieClip::from_state(state)?;
        let prev = (std::mem::replace(&mut self.current, next), index);
        match change {
            Change::Undo => {
                self.undo.pop();
                self.redo.push(prev);
            }
            Change::Redo => {
                self.redo.pop();
                self.undo.push(prev);
            }
            _ => {
                self.redo.clear();
                if self.undo.len() >= 64 {
                    self.undo.remove(0);
                }
                self.undo.push(prev);
            }
        }
        self.clip = clip;
        Ok(selected)
    }
    pub fn save(&mut self, project: &Project) -> Result<(), String> {
        if let Some(reason) = self.readonly {
            return Err(reason.into());
        }
        if !self.dirty() {
            return Err("没有待保存的修改".into());
        }
        let s = &self.current;
        let edit = MovieclipEdit {
            fps: s.fps,
            fps_raw: s.raw,
            speed: s.speed,
            repeat_delay: s.repeat,
            swing: s.swing,
            width: s.w,
            height: s.h,
            frames: s.frames.clone(),
            textures: self.clip.state().textures.clone(),
        };
        let report = project
            .save_movieclip(&self.package, &self.id, &edit, Some(&self.hash), false)
            .map_err(|e| e.to_string())?;
        self.hash = report.hash;
        self.saved = s.clone();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture() -> (tempfile::TempDir, Project) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("assets/P");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("package.xml"),r#"<packageDescription id="abcdefgh"><resources><movieclip id="m" name="clip.jta" path="/"/></resources></packageDescription>"#).unwrap();
        let mut bytes = b"\0\x05yytou\0\0\0f".to_vec();
        bytes.extend([0, 9, 8, 7, 6, 5, 4, 3, 0, 4, 0, 3, 1, 0, 0, 0, 1]);
        bytes.extend([0i16, 1, 0, 1, 1, 0].into_iter().flat_map(i16::to_be_bytes));
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        bytes.extend([0, 1]);
        bytes.extend((png.get_ref().len() as i32).to_be_bytes());
        bytes.extend(png.into_inner());
        bytes.extend([8, 9]);
        fs::write(dir.join("clip.jta"), bytes).unwrap();
        let project = Project::open(tmp.path()).unwrap();
        (tmp, project)
    }

    #[test]
    fn alpha_trim_shared_scaled_frame_and_history() {
        let (_tmp, project) = fixture();
        let mut file = project.read_movieclip("P", "m").unwrap();
        let s = &mut file.state;
        s.width = 16;
        s.height = 12;
        let mut png = std::io::Cursor::new(Vec::new());
        let mut img = image::RgbaImage::new(5, 4);
        img.put_pixel(1, 1, image::Rgba([18, 31, 4, 12]));
        img.put_pixel(3, 2, image::Rgba([7, 8, 9, 255]));
        img.write_to(&mut png, image::ImageFormat::Png).unwrap();
        s.textures[0] = png.into_inner();
        let f = &mut s.frames[0];
        f.width = 10;
        f.height = 8;
        f.x = 2;
        f.y = 1;
        s.frames.push(s.frames[0].clone());
        let mut d = Draft::new(file, None).unwrap();
        let before = d.clip.pixels(0).unwrap();
        let trim = |d: &mut Draft, all, threshold, pad| {
            d.change(
                0,
                Change::Trim {
                    all,
                    threshold,
                    pad,
                },
            )
        };
        trim(&mut d, false, 1, 0).unwrap();
        assert_eq!(d.clip.pixels(0).unwrap(), before);
        assert_eq!(d.clip.pixels(1).unwrap(), before);
        let f = &d.clip.state().frames[0];
        assert_eq!((f.x, f.y, f.width, f.height), (4, 3, 6, 4));
        assert_ne!(f.texture, d.clip.state().frames[1].texture);
        d.change(0, Change::Undo).unwrap();
        assert!(!d.dirty());
        trim(&mut d, false, 13, 1).unwrap();
        let f = &d.clip.state().frames[0];
        assert_eq!((f.x, f.y, f.width, f.height), (7, 4, 4, 4));
        d.change(0, Change::Undo).unwrap();
        d.change(0, Change::Offset(-4, -3)).unwrap();
        trim(&mut d, true, 12, 1).unwrap();
        assert_eq!(d.clip.pixels(0).unwrap().dimensions(), (14, 10));
        assert_eq!(d.clip.pixels(0).unwrap()[(1, 1)][3], 12);
        assert_eq!(d.clip.pixels(1).unwrap()[(12, 8)][3], 255);
        d.change(0, Change::Undo).unwrap();
        assert_eq!(d.clip.pixels(0).unwrap().dimensions(), (16, 12));
        d.change(0, Change::Redo).unwrap();
        d.save(&project).unwrap();
        let saved = project.read_movieclip("P", "m").unwrap().state;
        assert_eq!(saved.frames, d.clip.state().frames);
        assert_eq!((saved.width, saved.height), (14, 10));
    }

    #[test]
    fn alpha_trim_empty_frame_and_bad_bounds_are_atomic() {
        let (_tmp, project) = fixture();
        let mut d = Draft::new(project.read_movieclip("P", "m").unwrap(), None).unwrap();
        assert!(d
            .change(
                0,
                Change::Trim {
                    all: true,
                    threshold: 1,
                    pad: 8192
                }
            )
            .is_err());
        assert!(!d.dirty());
        let mut v = d.values(0);
        v[10] = "-1".into();
        d.change(0, Change::Apply(v)).unwrap();
        assert!(d
            .change(
                0,
                Change::Trim {
                    all: true,
                    threshold: 1,
                    pad: 0
                }
            )
            .is_err());
        d.change(0, Change::Undo).unwrap();
        assert!(!d.dirty());
    }

    #[test]
    fn frame_layout_selection_bounds_and_roundtrip() {
        use super::super::align::Layout;
        let (_tmp, project) = fixture();
        let file = project.read_movieclip("P", "m").unwrap();
        let mut d = Draft::new(file, None).unwrap();
        for i in 0..3 {
            d.change(i, Change::Duplicate).unwrap();
        }
        let mut v = d.values(1);
        v[1] = "-3".into();
        v[2] = "-2".into();
        v[3] = "2".into();
        v[4] = "2".into();
        d.change(1, Change::Apply(v)).unwrap();
        let mut blank = d.values(2);
        blank[1] = "-200".into();
        blank[10] = "-1".into();
        d.change(2, Change::Apply(blank)).unwrap();
        d.change(3, Change::Offset(5, 4)).unwrap();
        let group = BTreeSet::from([0, 1, 2]);
        let positions = |d: &Draft| {
            d.clip
                .state()
                .frames
                .iter()
                .map(|f| (f.x, f.y))
                .collect::<Vec<_>>()
        };
        let original = positions(&d);
        let apply = |d: &mut Draft, action| d.change(0, Change::Layout(group.clone(), action));
        apply(&mut d, Layout::Horizontal).unwrap();
        apply(&mut d, Layout::Vertical).unwrap();
        assert_eq!(positions(&d), [(1, 1), (1, 0), (-200, 0), (5, 4)]);
        apply(&mut d, Layout::Bottom).unwrap();
        assert_eq!(positions(&d), [(1, 2), (1, 1), (-200, 0), (5, 4)]);
        apply(&mut d, Layout::Shift(-2, 3)).unwrap();
        assert_eq!(positions(&d), [(-1, 5), (-1, 4), (-200, 0), (5, 4)]);
        for _ in 0..4 {
            d.change(0, Change::Undo).unwrap();
        }
        assert_eq!(positions(&d), original);
        assert!(apply(&mut d, Layout::Shift(-32767, 0)).is_err());
        assert_eq!(positions(&d), original);
        apply(&mut d, Layout::Fit).unwrap();
        assert_eq!(d.clip.pixels(1).unwrap().dimensions(), (9, 7));
        assert_eq!(positions(&d), [(4, 2), (0, 0), (-200, 0), (8, 6)]);
        d.change(0, Change::Undo).unwrap();
        assert_eq!(positions(&d), original);
        assert_eq!(d.clip.pixels(0).unwrap().dimensions(), (4, 3));
        d.change(0, Change::Redo).unwrap();
        d.save(&project).unwrap();
        let saved = project.read_movieclip("P", "m").unwrap().state;
        assert_eq!((saved.width, saved.height), (9, 7));
        assert_eq!(saved.frames, d.clip.state().frames);
        assert_eq!(saved.textures.len(), 1);
        d.change(0, Change::Offset(-32768, 0)).unwrap();
        let before = positions(&d);
        assert!(apply(&mut d, Layout::Fit).is_err());
        assert_eq!(positions(&d), before);
    }

    #[test]
    fn onion_preview_and_offset_history_are_isolated() {
        use super::super::onion::composite;
        let (_tmp, project) = fixture();
        let mut d = Draft::new(project.read_movieclip("P", "m").unwrap(), None).unwrap();
        d.change(0, Change::Duplicate).unwrap();
        d.change(1, Change::Offset(2, 0)).unwrap();
        d.change(1, Change::Duplicate).unwrap();
        d.change(2, Change::Offset(3, 0)).unwrap();
        let original = d.clip.pixels(1).unwrap();
        let preview = composite(&mut d.clip, 1, Some((0, 0)), true).unwrap();
        assert_eq!(preview[(0, 0)][3], 255);
        assert_eq!(preview[(2, 0)][3], 0);
        for x in [1, 3] {
            assert!((1..255).contains(&preview[(x, 0)][3]));
        }
        assert_eq!(d.clip.pixels(1).unwrap(), original);
        assert_eq!(original[(1, 0)][3], 0);
        assert_eq!(original[(2, 0)][3], 255);
        assert_eq!(composite(&mut d.clip, 0, None, true).unwrap()[(3, 0)][3], 0);
        assert!(d.change(1, Change::Offset(32768, 0)).is_err());
        d.change(1, Change::Offset(-1, 0)).unwrap();
        assert_eq!(d.clip.pixels(1).unwrap()[(0, 0)][3], 0);
        let recovered = composite(&mut d.clip, 1, Some((2, 0)), false).unwrap();
        assert_eq!(recovered, *original);
        d.change(1, Change::Undo).unwrap();
        assert_eq!(d.clip.pixels(1).unwrap(), original);
        d.change(1, Change::Redo).unwrap();
        d.save(&project).unwrap();
        let saved = project.read_movieclip("P", "m").unwrap().state;
        assert_eq!(
            saved.frames.iter().map(|f| f.x).collect::<Vec<_>>(),
            [1, -1, 3]
        );
        assert_eq!(saved.textures.len(), 1);
    }

    #[test]
    fn movie_timeline_batch_edit_reorder_history() {
        let (_tmp, project) = fixture();
        let mut d = Draft::new(project.read_movieclip("P", "m").unwrap(), None).unwrap();
        for i in 1..5 {
            d.change(i - 1, Change::Duplicate).unwrap();
            let mut v = d.values(i);
            v[0] = i.to_string();
            d.change(i, Change::Apply(v)).unwrap();
        }
        let delays = |d: &Draft| {
            d.clip
                .state()
                .frames
                .iter()
                .map(|f| f.delay)
                .collect::<Vec<_>>()
        };
        let selected = std::collections::BTreeSet::from([1, 3]);
        let count = d.clip.frame_count();
        assert_eq!(
            d.change(1, Change::DuplicateGroup(selected.clone()))
                .unwrap(),
            4
        );
        assert_eq!(d.clip.frame_count(), count + 2);
        assert_eq!(delays(&d), [0, 1, 2, 3, 1, 3, 4]);
        d.change(4, Change::Undo).unwrap();
        assert_eq!(d.clip.frame_count(), count);
        assert_eq!(
            d.change(1, Change::Reorder(selected.clone(), 4)).unwrap(),
            3
        );
        assert_eq!(delays(&d), [0, 2, 4, 1, 3]);
        d.change(3, Change::Undo).unwrap();
        assert_eq!(delays(&d), [0, 1, 2, 3, 4]);
        assert_eq!(
            d.change(3, Change::Reorder(selected.clone(), 0)).unwrap(),
            1
        );
        assert_eq!(delays(&d), [1, 3, 0, 2, 4]);
        d.change(1, Change::Undo).unwrap();
        assert!(d.change(1, Change::Delay(selected.clone(), 32768)).is_err());
        d.change(1, Change::Delay(selected, 7)).unwrap();
        assert_eq!(delays(&d), [0, 7, 2, 7, 4]);
        d.save(&project).unwrap();
        assert_eq!(
            project.read_movieclip("P", "m").unwrap().state.frames[3].delay,
            7
        );
        d.change(1, Change::Undo).unwrap();
        assert_eq!(delays(&d), [0, 1, 2, 3, 4]);
        d.change(1, Change::Redo).unwrap();
        assert_eq!(delays(&d), [0, 7, 2, 7, 4]);
    }

    #[test]
    fn sprite_sheet_preview_import_and_single_undo() {
        use super::super::sheet::Grid;
        let (tmp, project) = fixture();
        let mut d = Draft::new(project.read_movieclip("P", "m").unwrap(), None).unwrap();
        let file = tmp.path().join("assets/P/clip.jta");
        let original = fs::read(&file).unwrap();
        let mut img = image::RgbaImage::from_pixel(9, 9, image::Rgba([255, 0, 255, 255]));
        for i in 0..4 {
            for y in 0..2 {
                for x in 0..3 {
                    img.put_pixel(
                        1 + (i % 2) * 4 + x,
                        2 + (i / 2) * 3 + y,
                        image::Rgba([i as u8, x as u8, y as u8, if i == 2 { 0 } else { 128 }]),
                    );
                }
            }
        }
        let grid = Grid::new(img.dimensions(), [2, 2, 1, 2, 1, 1]).unwrap();
        assert_eq!(grid.cell(&img, 3).dimensions(), (3, 2));
        let batch = grid.batch(&img).unwrap();
        assert_eq!(d.change(0, Change::Images(batch)).unwrap(), 1);
        assert_eq!(d.clip.frame_count(), 5);
        for i in 0..4 {
            let expected = grid.cell(&img, i);
            assert_eq!(
                expected[(2, 1)].0,
                [i as u8, 2, 1, if i == 2 { 0 } else { 128 }]
            );
            let f = &d.clip.state().frames[i + 1];
            let tex = &d.clip.state().textures[f.texture as usize];
            assert_eq!(image::load_from_memory(tex).unwrap().to_rgba8(), expected);
        }
        assert_eq!(fs::read(&file).unwrap(), original);
        assert_eq!(d.change(1, Change::Undo).unwrap(), 0);
        assert!(!d.dirty());
        assert_eq!(d.clip.state().textures.len(), 1);
        d.change(0, Change::Redo).unwrap();
        d.save(&project).unwrap();
        assert_eq!(
            project.read_movieclip("P", "m").unwrap().state.frames.len(),
            5
        );
    }

    #[test]
    fn sprite_sheet_rejects_partial_empty_and_overflowing_grids() {
        use super::super::sheet::Grid;
        for args in [
            [0, 2, 0, 0, 0, 0],
            [2, 0, 0, 0, 0, 0],
            [2, 2, 0, 0, 0, 0],
            [2, 2, 4, 0, 1, 0],
            [3, 3, 0, 0, u32::MAX, 0],
            [1, 1, 0, u32::MAX, 0, 0],
            [u32::MAX, u32::MAX, 0, 0, 0, 0],
        ] {
            assert!(Grid::new((9, 9), args).is_err(), "{args:?}");
        }
        assert!(Grid::new((512, 512), [512, 512, 0, 0, 0, 0]).is_err());
    }

    #[test]
    fn movie_export_roundtrip_preserves_canvas_and_unsaved_edits() {
        use super::super::{export::write_sequence, import::Batch};
        let (tmp, project) = fixture();
        let file = project.read_movieclip("P", "m").unwrap();
        let original = fs::read(project.root.join(&file.file)).unwrap();
        let mut d = Draft::new(file, None).unwrap();
        d.change(0, Change::Duplicate).unwrap();
        let mut values = d.values(1);
        values[1] = "2".into();
        d.change(1, Change::Apply(values)).unwrap();
        d.change(1, Change::Duplicate).unwrap();
        let mut blank = d.values(2);
        blank[10] = "-1".into();
        d.change(2, Change::Apply(blank)).unwrap();
        d.change(2, Change::Swing).unwrap();
        let dest = tmp.path().join("动画_frames");
        let state = d.clip.state().clone();
        write_sequence(&dest, state.clone()).unwrap();
        assert_eq!(fs::read_dir(&dest).unwrap().count(), 3);
        let files: Vec<_> = (1..=3)
            .rev()
            .map(|i| dest.join(format!("frame_{i:05}.png")))
            .collect();
        let mut imported = Draft::new(project.read_movieclip("P", "m").unwrap(), None).unwrap();
        imported
            .change(
                0,
                Change::Images(Batch::read(files.clone(), false).unwrap()),
            )
            .unwrap();
        for i in 0..3 {
            assert_eq!(
                d.clip.pixels(i).unwrap(),
                imported.clip.pixels(i + 1).unwrap()
            );
        }
        assert!(imported
            .clip
            .pixels(3)
            .unwrap()
            .pixels()
            .all(|px| px[3] == 0));
        assert_eq!(imported.clip.pixels(2).unwrap()[(2, 0)][0], 255);
        assert!(d.dirty());
        assert_eq!(
            fs::read(tmp.path().join("assets/P/clip.jta")).unwrap(),
            original
        );
        fs::write(&files[0], b"keep").unwrap();
        assert!(write_sequence(&dest, state.clone()).is_err());
        assert_eq!(fs::read(&files[0]).unwrap(), b"keep");
        let mut bad = state;
        bad.textures.push(vec![0]);
        bad.frames[1].texture = 1;
        let failed = tmp.path().join("bad_frames");
        assert!(write_sequence(&failed, bad).is_err());
        assert!(!failed.exists());
    }

    #[test]
    fn movie_draft_import_replace_and_undo_restore_file() {
        use super::super::import::Batch;
        let (tmp, project) = fixture();
        let file = project.read_movieclip("P", "m").unwrap();
        let path = project.root.join(&file.file);
        let original = fs::read(&path).unwrap();
        let mut d = Draft::new(file, None).unwrap();
        let a = tmp.path().join("run2.png");
        let b = tmp.path().join("run10.jpg");
        image::RgbaImage::from_pixel(5, 1, image::Rgba([0, 255, 0, 255]))
            .save(&a)
            .unwrap();
        image::RgbImage::from_pixel(3, 4, image::Rgb([0, 0, 255]))
            .save(&b)
            .unwrap();
        let bad = tmp.path().join("run3.png");
        fs::write(&bad, b"not an image").unwrap();
        assert!(Batch::read(vec![a.clone(), bad], false).is_err());
        assert!(Batch::read(vec![a.clone(), b.clone()], true).is_err());
        let batch = Batch::read(vec![b.clone(), a.clone()], false).unwrap();
        assert_eq!(d.change(0, Change::Images(batch)).unwrap(), 1);
        assert_eq!(d.clip.frame_count(), 3);
        assert_eq!(d.clip.pixels(1).unwrap().dimensions(), (5, 4));
        assert_eq!(d.clip.pixels(1).unwrap()[(0, 0)][1], 255);
        assert!(d.clip.pixels(2).unwrap()[(0, 0)][2] > 245);
        assert_eq!(fs::read(&path).unwrap(), original);
        d.save(&project).unwrap();
        let disk = project.read_movieclip("P", "m").unwrap().state;
        assert_eq!(disk.textures[1], fs::read(&a).unwrap());
        assert_eq!(disk.textures[2], fs::read(&b).unwrap());
        d.change(1, Change::Undo).unwrap();
        d.save(&project).unwrap();
        assert_eq!(fs::read(&path).unwrap(), original);
        d.change(0, Change::Redo).unwrap();
        d.change(1, Change::Duplicate).unwrap();
        d.change(2, Change::Images(Batch::read(vec![b], true).unwrap()))
            .unwrap();
        assert_eq!(d.clip.pixels(1).unwrap()[(0, 0)][1], 255);
        assert!(d.clip.pixels(2).unwrap()[(0, 0)][2] > 245);
        d.save(&project).unwrap();
        let disk = project.read_movieclip("P", "m").unwrap().state;
        assert_eq!(disk.frames.len(), 4);
        assert_ne!(disk.frames[1].texture, disk.frames[2].texture);
        assert_eq!(disk.textures.len(), 3);
    }

    #[test]
    fn movie_draft_preview_save_undo_and_conflict() {
        let (_tmp, project) = fixture();
        let file = project.read_movieclip("P", "m").unwrap();
        let path = project.root.join(&file.file);
        let before = fs::read(&path).unwrap();
        let mut draft = Draft::new(file, None).unwrap();
        assert!(draft.change(0, Change::Remove).is_err());
        assert_eq!(draft.change(0, Change::Duplicate).unwrap(), 1);
        let mut fields = draft.values(1);
        fields[0] = "2".into();
        fields[1] = "2".into();
        draft.change(1, Change::Apply(fields)).unwrap();
        assert_eq!(draft.clip.pixels(1).unwrap()[(2, 0)][0], 255);
        assert_eq!(draft.clip.sample(41), (1, 124));
        assert_eq!(draft.change(1, Change::Move(-1)).unwrap(), 0);
        assert_eq!(draft.clip.sample(0), (0, 124));
        assert_eq!(draft.change(0, Change::Undo).unwrap(), 1);
        assert_eq!(draft.change(1, Change::Redo).unwrap(), 0);
        assert_eq!(fs::read(&path).unwrap(), before);
        draft.save(&project).unwrap();
        assert!(!draft.dirty());
        let saved = project.read_movieclip("P", "m").unwrap();
        assert_eq!(saved.state.frames[0].delay, 2);
        assert_eq!(saved.state.fps_raw, 0);
        assert_eq!(saved.state.textures.len(), 1);
        for i in [0, 1, 1] {
            draft.change(i, Change::Undo).unwrap();
        }
        draft.save(&project).unwrap();
        assert_eq!(fs::read(&path).unwrap(), before);
        draft.change(0, Change::Redo).unwrap();
        fs::write(&path, b"external edit").unwrap();
        assert!(draft.save(&project).is_err());
        assert!(draft.dirty());
        assert_eq!(fs::read(path).unwrap(), b"external edit");
    }

    #[test]
    fn movie_draft_invalid_change_preserves_redo_and_readonly_blocks_edits() {
        let (_tmp, project) = fixture();
        let mut draft = Draft::new(project.read_movieclip("P", "m").unwrap(), None).unwrap();
        draft.change(0, Change::Duplicate).unwrap();
        draft.change(1, Change::Undo).unwrap();
        let mut fields = draft.values(0);
        fields[0] = "-1".into();
        assert!(draft.change(0, Change::Apply(fields)).is_err());
        assert!(!draft.dirty());
        draft.change(0, Change::Redo).unwrap();
        assert_eq!(draft.clip.frame_count(), 2);
        let mut readonly =
            Draft::new(project.read_movieclip("P", "m").unwrap(), Some("只读")).unwrap();
        assert!(readonly.change(0, Change::Duplicate).is_err());
        assert!(readonly.save(&project).is_err());
    }
}
