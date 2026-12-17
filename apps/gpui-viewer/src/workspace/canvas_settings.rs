//! Local editor state. Keep component guides out of FGUI files and edit history.
use super::{Project, Workspace};
use std::{fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub visible: bool,
    pub snap: bool,
    pub step: i32,
}
impl Default for Grid {
    fn default() -> Self {
        Self {
            visible: false,
            snap: false,
            step: 10,
        }
    }
}
impl Grid {
    pub fn parse_step(raw: &str) -> Result<i32, &'static str> {
        raw.trim()
            .parse::<i32>()
            .ok()
            .filter(|v| (1..=1024).contains(v))
            .ok_or("网格间距须为 1 至 1024 的整数")
    }
}

/// Insets are kept in source pixels. An optional reference size enables exact
/// per-axis proportional scaling without serializing rounded percentages.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NinePreset {
    pub insets: [i32; 4],
    pub reference: Option<[i32; 2]>,
}
impl NinePreset {
    pub fn validate(self) -> Result<(), String> {
        if self.insets.iter().any(|&v| !(0..=65536).contains(&v)) {
            return Err("边距须为 0–65536 的整数".into());
        }
        if let Some([w, h]) = self.reference {
            let [l, t, r, b] = self.insets;
            if w <= l + r || h <= t + b {
                return Err("比例基准必须保留至少一个中心像素".into());
            }
        }
        Ok(())
    }
    pub fn grid(self, size: [i32; 2]) -> Result<[i32; 4], &'static str> {
        if size.iter().any(|&v| v <= 0) || self.insets.iter().any(|&v| !(0..=65536).contains(&v)) {
            return Err("图片尺寸或预设边距无效");
        }
        let mut pad = self.insets;
        if let Some(base) = self.reference {
            for axis in 0..2 {
                if base[axis] <= self.insets[axis] + self.insets[axis + 2] {
                    return Err("比例基准不允许空中心区");
                }
            }
            for (i, n) in pad.iter_mut().enumerate() {
                let den = i64::from(base[i % 2]);
                *n = ((i64::from(*n) * i64::from(size[i % 2]) + den / 2) / den) as i32;
            }
        }
        let [l, t, r, b] = pad;
        if l >= size[0] - r || t >= size[1] - b {
            return Err("边距超出原图或中心区不足 1 像素");
        }
        Ok([l, t, size[0] - l - r, size[1] - t - b])
    }
}
#[derive(Default, PartialEq, Eq, Clone)]
pub struct NineLibrary(pub std::collections::BTreeMap<String, NinePreset>);
impl NineLibrary {
    pub fn check_name(name: &str) -> Result<(), String> {
        preset_name(name)
    }
    fn file(ws: &Workspace) -> Result<LocalFile, String> {
        LocalFile::new(&ws.project, "nine-presets-v1", None).map_err(|e| e.to_string())
    }
    pub fn load(ws: &Workspace) -> Result<Self, String> {
        let json = match Self::file(ws)?.read() {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("读取九宫格预设失败：{e}")),
        };
        let values: std::collections::BTreeMap<String, ([i32; 4], Option<[i32; 2]>)> =
            serde_json::from_value(json).map_err(|e| format!("九宫格预设格式错误：{e}"))?;
        if values.len() > 256 {
            return Err("九宫格预设数量超限".into());
        }
        let mut out = Self::default();
        for (name, (insets, reference)) in values {
            preset_name(&name)?;
            let preset = NinePreset { insets, reference };
            preset.validate()?;
            out.0.insert(name, preset);
        }
        Ok(out)
    }
    pub fn save(&mut self, ws: &Workspace, name: &str, preset: NinePreset) -> Result<(), String> {
        self.change(ws, None, Some((name, preset)))
    }
    pub fn change(
        &mut self,
        ws: &Workspace,
        old: Option<&str>,
        replacement: Option<(&str, NinePreset)>,
    ) -> Result<(), String> {
        let mut next = self.clone();
        if let Some(key) = old {
            next.0.remove(key).ok_or("原预设已不存在，请重新打开")?;
        }
        if let Some((name, preset)) = replacement {
            preset_name(name)?;
            preset.validate()?;
            if next.0.contains_key(name) {
                return Err("已有同名预设，请更换名称".into());
            }
            next.0.insert(name.to_owned(), preset);
        } else if old.is_none() {
            return Err("未选择预设".into());
        }
        if next.0.len() > 256 {
            return Err("当前工程分支最多保存 256 个预设".into());
        }
        let values = next
            .0
            .iter()
            .map(|(n, p)| (n, (p.insets, p.reference)))
            .collect::<std::collections::BTreeMap<_, _>>();
        if Self::load(ws)? != *self {
            return Err("预设库已更新，请重新打开".into());
        }
        Self::file(ws)?
            .write(serde_json::json!(values))
            .map_err(|e| format!("保存九宫格预设失败：{e}"))?;
        *self = next;
        Ok(())
    }
}
#[cfg(test)]
#[test]
fn nine_preset_exact_axes_and_rounding() {
    let prop = NinePreset {
        insets: [2, 3, 4, 1],
        reference: Some([10, 8]),
    };
    assert_eq!(prop.grid([15, 16]), Ok([3, 6, 6, 8]));
    assert_eq!(prop.grid([10, 8]), Ok([2, 3, 4, 4]));
    let fixed = NinePreset {
        reference: None,
        ..prop
    };
    assert_eq!(fixed.grid([15, 16]), Ok([2, 3, 9, 12]));
    assert!(fixed.grid([6, 16]).is_err());
    assert!(NinePreset {
        insets: [1; 4],
        reference: Some([3, 3])
    }
    .grid([2, 2])
    .is_err());
}

type Values = std::collections::BTreeMap<String, String>;
#[derive(Default)]
pub struct StyleLibrary(std::collections::BTreeMap<String, Values>);
fn preset_name(name: &str) -> Result<(), String> {
    if name.trim() != name
        || name.is_empty()
        || name.chars().count() > 48
        || name.chars().any(char::is_control)
    {
        return Err("预设名须为 1–48 个字符，首尾不能有空白".into());
    }
    Ok(())
}
impl StyleLibrary {
    pub fn load(ws: &Workspace) -> Result<Self, String> {
        let local = LocalFile::new(&ws.project, "styles", None).map_err(|e| e.to_string())?;
        let value = match local.read() {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("样式预设读取失败：{e}")),
        };
        let items: std::collections::BTreeMap<String, Values> =
            serde_json::from_value(value).map_err(|e| format!("样式预设格式错误：{e}"))?;
        for (name, values) in &items {
            preset_name(name)?;
            super::StyleBrush::from_values(name.clone(), values)?;
        }
        Ok(Self(items))
    }
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }
    pub fn get(&self, name: &str) -> Result<super::StyleBrush, String> {
        super::StyleBrush::from_values(name.to_owned(), self.0.get(name).ok_or("找不到该预设")?)
    }
    pub fn save(
        &mut self,
        ws: &Workspace,
        original: Option<&str>,
        name: &str,
        values: Values,
    ) -> Result<(), String> {
        preset_name(name)?;
        super::StyleBrush::from_values(name.to_owned(), &values)?;
        if Some(name) != original && self.0.contains_key(name) {
            return Err("已有同名预设，请改名或选择编辑".into());
        }
        if Self::load(ws)?.0 != self.0 {
            return Err("预设库已在其他窗口更新，请重新打开".into());
        }
        let mut next = self.0.clone();
        if let Some(old) = original {
            next.remove(old).ok_or("预设已变化，请重新打开")?;
        }
        next.insert(name.to_owned(), values);
        if next.len() > 256 {
            return Err("单个工程分支最多保存 256 个样式预设".into());
        }
        LocalFile::new(&ws.project, "styles", None)
            .and_then(|f| f.write(serde_json::json!(next)))
            .map_err(|e| format!("保存样式预设失败：{e}"))?;
        self.0 = next;
        Ok(())
    }
}
#[derive(Default, Clone, PartialEq, Eq)]
pub struct Palette {
    pub favorites: Vec<[u8; 4]>,
    pub recent: Vec<[u8; 4]>,
}
impl Palette {
    pub fn load(ws: &Workspace) -> Result<Self, String> {
        let file = LocalFile::new(&ws.project, "palette", None).map_err(|e| e.to_string())?;
        let json = match file.read() {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("读取调色板失败：{e}")),
        };
        let (favorites, recent): (Vec<[u8; 4]>, Vec<[u8; 4]>) =
            serde_json::from_value(json).map_err(|e| format!("调色板格式错误：{e}"))?;
        if favorites.len() > 32 || recent.len() > 12 {
            return Err("调色板中的颜色过多".into());
        }
        Ok(Self { favorites, recent })
    }
    pub fn record(&mut self, ws: &Workspace, color: [u8; 4], favorite: bool) -> Result<(), String> {
        let mut next = Self::load(ws)?;
        if favorite {
            if self.favorites != next.favorites {
                return Err("收藏已更新，请重新打开调色板".into());
            }
            if next.favorites.contains(&color) {
                next.favorites.retain(|c| *c != color);
            } else if next.favorites.len() >= 32 {
                return Err("最多收藏 32 个颜色".into());
            } else {
                next.favorites.insert(0, color);
            }
        } else {
            next.recent.retain(|c| *c != color);
            next.recent.insert(0, color);
            next.recent.truncate(12);
        }
        LocalFile::new(&ws.project, "palette", None)
            .and_then(|f| f.write(serde_json::json!([next.favorites, next.recent])))
            .map_err(|e| format!("保存调色板失败：{e}"))?;
        *self = next;
        Ok(())
    }
}
// Use stable XML attribute names on disk, never UI filter indices.
pub type ThemeRules = Vec<([u8; 4], Option<String>, [u8; 4])>;
#[derive(Default)]
pub struct ThemeLibrary(std::collections::BTreeMap<String, ThemeRules>);
impl ThemeLibrary {
    pub fn check_import(
        &self,
        exceptions: &ThemeExceptions,
        name: &str,
        rules: &ThemeRules,
    ) -> Result<(), String> {
        preset_name(name)?;
        Self::validate(rules)?;
        if self.0.contains_key(name) || exceptions.0.contains_key(name) {
            return Err("已有同名方案或例外，请更换名称".into());
        }
        Ok(())
    }
    pub fn import(
        &mut self,
        ws: &Workspace,
        exceptions: &mut ThemeExceptions,
        name: &str,
        rules: ThemeRules,
        keys: Vec<ThemeException>,
    ) -> Result<(), String> {
        self.check_import(exceptions, name, &rules)?;
        if Self::load(ws)?.0 != self.0 || ThemeExceptions::load(ws)? != *exceptions {
            return Err("本地方案或例外已更新，请重新打开方案库".into());
        }
        if keys.is_empty() {
            return self.save(ws, name, rules);
        }
        let previous = exceptions.clone();
        exceptions.update(ws, name, keys.into_iter().map(|k| (k, true)))?;
        if let Err(e) = self.save(ws, name, rules) {
            exceptions
                .publish(ws, previous)
                .map_err(|reason| format!("{e}；恢复例外失败，请核对例外管理：{reason}"))?;
            return Err(e);
        }
        Ok(())
    }
    fn validate(rules: &ThemeRules) -> Result<(), String> {
        if rules.is_empty() || rules.len() > 512 {
            return Err("每套方案需包含 1–512 条规则".into());
        }
        let mut seen = std::collections::HashSet::new();
        for (from, key, to) in rules {
            if !matches!(
                key.as_deref(),
                None | Some("color" | "fillColor" | "lineColor")
            ) || from == to
                || !seen.insert((from, key))
            {
                return Err("方案含无效属性、重复或无变化的规则".into());
            }
        }
        Ok(())
    }
    pub fn load(ws: &Workspace) -> Result<Self, String> {
        let file = LocalFile::new(&ws.project, "themes-v1", None).map_err(|e| e.to_string())?;
        let json = match file.read() {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("读取主题方案失败：{e}")),
        };
        let items: std::collections::BTreeMap<String, ThemeRules> =
            serde_json::from_value(json).map_err(|e| format!("主题方案格式错误：{e}"))?;
        for (name, rules) in &items {
            preset_name(name)?;
            Self::validate(rules)?;
        }
        Ok(Self(items))
    }
    pub fn entries(&self) -> impl Iterator<Item = (&String, &ThemeRules)> {
        self.0.iter()
    }
    pub fn save(&mut self, ws: &Workspace, name: &str, rules: ThemeRules) -> Result<(), String> {
        preset_name(name)?;
        Self::validate(&rules)?;
        if self.0.contains_key(name) {
            return Err("已有同名方案，请更换名称".into());
        }
        if Self::load(ws)?.0 != self.0 {
            return Err("方案库已更新，请重新打开".into());
        }
        let mut next = self.0.clone();
        next.insert(name.to_owned(), rules);
        let value = serde_json::json!(next);
        if serde_json::to_vec(&value).map_err(|e| e.to_string())?.len() > 960 * 1024 {
            return Err("方案库已达本地容量上限".into());
        }
        LocalFile::new(&ws.project, "themes-v1", None)
            .and_then(|f| f.write(value))
            .map_err(|e| format!("保存主题失败：{e}"))?;
        self.0 = next;
        Ok(())
    }
}
// Stable package/component/object IDs survive renames. Keep exceptions separate
// from themes-v1 so existing libraries and clients can still read the rules.
pub type ThemeException = (String, String, String, String);
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ThemeExceptions(
    std::collections::BTreeMap<String, std::collections::BTreeSet<ThemeException>>,
);
impl ThemeExceptions {
    pub fn for_preview(name: &str, keys: impl IntoIterator<Item = ThemeException>) -> Self {
        Self(std::collections::BTreeMap::from([(
            name.into(),
            keys.into_iter().collect(),
        )]))
    }
    pub fn entries(&self) -> impl Iterator<Item = (&str, &ThemeException)> {
        self.0
            .iter()
            .flat_map(|(theme, keys)| keys.iter().map(move |key| (theme.as_str(), key)))
    }
    // Apply a multi-theme restoration to a copy, then publish once, with the same
    // stale-window guard and local file limits as normal exception updates.
    pub fn restore(
        &mut self,
        ws: &Workspace,
        selected: impl Iterator<Item = (String, ThemeException)>,
    ) -> Result<(), String> {
        let mut next = self.clone();
        for (theme, key) in selected {
            let keys = next
                .0
                .get_mut(&theme)
                .ok_or("例外已变化，请重新打开方案库")?;
            if !keys.remove(&key) {
                return Err("例外已变化，请重新打开方案库".into());
            }
            if keys.is_empty() {
                next.0.remove(&theme);
            }
        }
        self.publish(ws, next)
    }
    pub fn key(ws: &Workspace, entry: usize, id: &str, key: &str) -> ThemeException {
        let e = &ws.entries[entry];
        (
            ws.project.packages[e.package].info.id.clone(),
            e.id.clone(),
            id.to_owned(),
            key.to_owned(),
        )
    }
    pub fn load(ws: &Workspace) -> Result<Self, String> {
        let local =
            LocalFile::new(&ws.project, "theme-exceptions-v1", None).map_err(|e| e.to_string())?;
        let json = match local.read() {
            Ok(value) => value,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("无法读取换肤例外：{e}")),
        };
        let data =
            Self(serde_json::from_value(json).map_err(|e| format!("换肤例外格式错误：{e}"))?);
        for (name, keys) in &data.0 {
            preset_name(name)?;
            for (pkg, component, id, field) in keys {
                if pkg.is_empty()
                    || component.is_empty()
                    || id.is_empty()
                    || !matches!(field.as_str(), "color" | "fillColor" | "lineColor")
                {
                    return Err("换肤例外含无效的组件、对象或属性".into());
                }
            }
        }
        Ok(data)
    }
    pub fn contains(&self, name: &str, key: &ThemeException) -> bool {
        self.0.get(name).is_some_and(|set| set.contains(key))
    }
    pub fn update(
        &mut self,
        ws: &Workspace,
        name: &str,
        changes: impl Iterator<Item = (ThemeException, bool)>,
    ) -> Result<(), String> {
        preset_name(name)?;
        let mut next = self.clone();
        let set = next.0.entry(name.to_owned()).or_default();
        for (key, omit) in changes {
            if key.0.is_empty()
                || key.1.is_empty()
                || key.2.is_empty()
                || !matches!(key.3.as_str(), "color" | "lineColor" | "fillColor")
            {
                return Err("不能保存无效的换肤例外".into());
            }
            if omit {
                set.insert(key);
            } else {
                set.remove(&key);
            }
        }
        if set.is_empty() {
            next.0.remove(name);
        }
        self.publish(ws, next)
    }
    fn publish(&mut self, ws: &Workspace, next: Self) -> Result<(), String> {
        if Self::load(ws)? != *self {
            return Err("其他窗口已更改例外，请重新打开批量换肤".into());
        }
        let value = serde_json::json!(next.0);
        if serde_json::to_vec(&value).map_err(|e| e.to_string())?.len() > 960 * 1024 {
            return Err("换肤例外已达本地容量上限".into());
        }
        LocalFile::new(&ws.project, "theme-exceptions-v1", None)
            .and_then(|file| file.write(value))
            .map_err(|e| format!("保存例外失败：{e}"))?;
        *self = next;
        Ok(())
    }
}
struct LocalFile {
    path: PathBuf,
    key: String,
}
impl LocalFile {
    fn new(project: &Project, kind: &str, component: Option<(&str, &str)>) -> io::Result<Self> {
        #[cfg(test)]
        let base = project
            .journal_dir
            .clone()
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        #[cfg(not(test))]
        let base = std::env::home_dir()
            .ok_or_else(|| io::Error::other("找不到本地用户目录"))?
            .join(".rea");
        let key = serde_json::to_string(&(&project.root, &project.branch, component))?;
        // Only a fixed-format filename reaches the filesystem. Check the full identity on read.
        let id = key.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        let path = base
            .join("gpui-canvas-v1")
            .join(format!("{kind}-{id:016x}.json"));
        Ok(Self { path, key })
    }
    fn read(&self) -> io::Result<serde_json::Value> {
        let file = fs::File::open(&self.path)?;
        if file.metadata()?.len() > 1024 * 1024 {
            return Err(io::Error::other("画布设置文件过大"));
        }
        let mut json: serde_json::Value = serde_json::from_reader(file)?;
        if json["key"].as_str() != Some(self.key.as_str()) {
            return Err(io::Error::other("画布设置标识不匹配"));
        }
        Ok(json["value"].take())
    }
    fn write(&self, value: serde_json::Value) -> io::Result<()> {
        let parent = self.path.parent().expect("canvas directory");
        fs::create_dir_all(parent)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer(
            file.as_file_mut(),
            &serde_json::json!({"key":self.key,"value":value}),
        )?;
        file.as_file().sync_all()?;
        file.persist(&self.path).map_err(|e| e.error)?;
        Ok(())
    }
}
impl Grid {
    pub(super) fn load(project: &Project) -> Self {
        let Some((visible, snap, step)) = LocalFile::new(project, "grid", None)
            .and_then(|p| p.read())
            .ok()
            .and_then(|v| serde_json::from_value::<(bool, bool, i32)>(v).ok())
        else {
            return Self::default();
        };
        if !(1..=1024).contains(&step) {
            return Self::default();
        }
        Self {
            visible,
            snap,
            step,
        }
    }
}
impl Workspace {
    pub(crate) fn grid_draft_list(
        &self,
    ) -> Result<
        Vec<(
            Option<std::time::SystemTime>,
            String,
            String,
            serde_json::Value,
        )>,
        String,
    > {
        let location =
            LocalFile::new(&self.project, "nine-draft-v1", None).map_err(|e| e.to_string())?;
        let dir = match fs::read_dir(location.path.parent().unwrap()) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("无法读取本地草稿：{e}")),
        };
        let mut values = Vec::new();
        for entry in dir {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with("nine-draft-v1-")
                || !name.ends_with(".json")
                || !entry.file_type().is_ok_and(|t| t.is_file())
            {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.len() > 1024 * 1024 {
                continue;
            }
            let Ok(file) = fs::File::open(entry.path()) else {
                continue;
            };
            let Ok(mut json) = serde_json::from_reader::<_, serde_json::Value>(file) else {
                continue;
            };
            let Some(key) = json["key"].as_str() else {
                continue;
            };
            let Ok((_, _, (package, scope))) =
                serde_json::from_str::<(PathBuf, Option<String>, (String, String))>(key)
            else {
                continue;
            };
            let expected = LocalFile::new(&self.project, "nine-draft-v1", Some((&package, &scope)))
                .map_err(|e| e.to_string())?;
            if expected.key == key && expected.path == entry.path() {
                values.push((meta.modified().ok(), package, scope, json["value"].take()));
            }
        }
        values.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        Ok(values)
    }

    pub(crate) fn grid_draft(
        &self,
        package: &str,
        scope: &str,
    ) -> Result<Option<serde_json::Value>, String> {
        let file = LocalFile::new(&self.project, "nine-draft-v1", Some((package, scope)))
            .map_err(|e| e.to_string())?;
        match file.read() {
            Ok(v) => Ok(Some(v)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("草稿读取失败：{e}")),
        }
    }
    pub(crate) fn finish_grid_recovery(
        &self,
        package: &str,
        scope: &str,
        expected: &Option<serde_json::Value>,
    ) -> Result<(), String> {
        if !scope.starts_with("auto-")
            || expected.is_none()
            || &self.grid_draft(package, scope)? != expected
        {
            return Err("自动恢复点已变化，已保留".into());
        }
        let file = LocalFile::new(&self.project, "nine-draft-v1", Some((package, scope)))
            .map_err(|e| e.to_string())?;
        fs::remove_file(file.path).map_err(|e| format!("无法清理本次自动暂存：{e}"))
    }
    pub(crate) fn grid_recovery_count(&self) -> usize {
        self.grid_draft_list()
            .map(|rows| {
                rows.iter()
                    .filter(|(_, _, scope, _)| scope.starts_with("auto-"))
                    .count()
            })
            .unwrap_or_default()
    }
    pub(crate) fn store_grid_draft(
        &self,
        package: &str,
        scope: &str,
        expected: &Option<serde_json::Value>,
        value: &serde_json::Value,
    ) -> Result<(), String> {
        let file = LocalFile::new(&self.project, "nine-draft-v1", Some((package, scope)))
            .map_err(|e| e.to_string())?;
        if serde_json::to_vec(&serde_json::json!({"key":file.key,"value":value}))
            .map_err(|e| e.to_string())?
            .len()
            > 1024 * 1024
        {
            return Err("草稿超过 1 MiB".into());
        }
        if &self.grid_draft(package, scope)? != expected {
            return Err("草稿已更新，请重新打开".into());
        }
        file.write(value.clone())
            .map_err(|e| format!("暂存失败：{e}"))
    }
    fn guide_file(&self, index: usize) -> io::Result<LocalFile> {
        let entry = &self.entries[index];
        LocalFile::new(
            &self.project,
            "guides",
            Some((&self.project.packages[entry.package].info.id, &entry.id)),
        )
    }
    pub(super) fn load_guides(&self, index: usize) -> [Vec<i32>; 2] {
        let mut axes = self
            .guide_file(index)
            .and_then(|p| p.read())
            .ok()
            .and_then(|v| serde_json::from_value::<[Vec<i32>; 2]>(v).ok())
            .unwrap_or_default();
        for values in &mut axes {
            values.retain(|n| n.unsigned_abs() <= 16_777_216);
            values.sort_unstable();
            values.dedup();
        }
        axes
    }
    pub fn save_guides(&self) -> io::Result<()> {
        let doc = self.doc().ok_or_else(|| io::Error::other("未打开组件"))?;
        self.guide_file(doc.entry)?
            .write(serde_json::json!(doc.guide_lines))
    }
    pub fn save_grid(&self) -> io::Result<()> {
        let g = self.grid;
        LocalFile::new(&self.project, "grid", None)?
            .write(serde_json::json!([g.visible, g.snap, g.step]))
    }
}
