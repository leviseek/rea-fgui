//! 显式资源 id 重映射（发布入口 `--id-map old=new[,old=new]`）。
//!
//! 官方 `getPublishedItemId(item) = effectiveResourceIds.get(id) ?? id`；有效 id 来自
//! 分支覆盖合并。工程 XML 不带分支成员信息，因此这里只接受调用方显式给出的映射。
//!
//! 实现放在构建之后：rawData / block3 里的 `S` 字段都是**字符串表下标**，所以只要
//! 重写 `Package::strings` 对应表项，所有引用（component rawData、item id、sprite id、
//! ui:// URL、sound/misc 文件名）都会一起指向新 id；下标序列保持不变。

use crate::{decode::Package, Error};
use std::collections::{HashMap, HashSet};

fn valid_id(s: &str) -> bool {
    s.len() == 8 && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn remap_value(s: &str, map: &HashMap<String, String>) -> String {
    if let Some(v) = map.get(s) {
        return v.clone();
    }
    // ui://<pkg8><item8>：只替换资源 id 段。
    if s.len() >= 21 && s.starts_with("ui://") {
        let item = &s[13..21];
        if let Some(v) = map.get(item) {
            return format!("{}{}{}", &s[..13], v, &s[21..]);
        }
    }
    // sound/misc 文件名 `{id}.{ext}`。
    if let Some(dot) = s.find('.') {
        if let Some(v) = map.get(&s[..dot]) {
            return format!("{}{}", v, &s[dot..]);
        }
    }
    s.to_string()
}

/// 对构建结果应用显式 id 映射；空映射是 no-op。
pub fn apply(pkg: &mut Package, map: &HashMap<String, String>) -> Result<(), Error> {
    if map.is_empty() {
        return Ok(());
    }
    let mut values = HashSet::new();
    for (old, new) in map {
        if !valid_id(old) || !valid_id(new) {
            return Err(Error::Format(format!(
                "id 映射必须是 8 位字母数字：{old}={new}"
            )));
        }
        if !values.insert(new.clone()) {
            return Err(Error::Format(format!(
                "id 映射的目标重复：{new}（一个发布包内 id 必须唯一）"
            )));
        }
    }

    for s in &mut pkg.strings {
        *s = remap_value(s, map);
    }
    for (_, s) in &mut pkg.custom_strings {
        *s = remap_value(s, map);
    }
    for it in &mut pkg.items {
        if let Some(id) = &mut it.id {
            *id = remap_value(id, map);
        }
        if let Some(file) = &mut it.file {
            *file = remap_value(file, map);
        }
    }
    for sp in &mut pkg.sprites {
        if let Some(id) = &mut sp.sprite_id {
            *id = remap_value(id, map);
        }
    }

    let mut ids = HashSet::new();
    for it in &pkg.items {
        if let Some(id) = &it.id {
            if !ids.insert(id.clone()) {
                return Err(Error::Format(format!("id 映射后出现重复 item id：{id}")));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::{Item, Sprite};

    fn pkg() -> Package {
        Package {
            strings: vec![
                "old00001".into(),
                "ui://pkg00000old00001".into(),
                "old00001.png".into(),
                "keep0001".into(),
            ],
            custom_strings: vec![(0, "old00001".into())],
            items: vec![Item {
                id: Some("old00001".into()),
                file: Some("old00001.png".into()),
                ..Default::default()
            }],
            sprites: vec![Sprite {
                sprite_id: Some("old00001".into()),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn remaps_strings_urls_files_and_model_ids() {
        let mut p = pkg();
        apply(
            &mut p,
            &HashMap::from([("old00001".into(), "new00001".into())]),
        )
        .unwrap();
        assert_eq!(
            p.strings,
            [
                "new00001",
                "ui://pkg00000new00001",
                "new00001.png",
                "keep0001"
            ]
        );
        assert_eq!(p.items[0].id.as_deref(), Some("new00001"));
        assert_eq!(p.items[0].file.as_deref(), Some("new00001.png"));
        assert_eq!(p.sprites[0].sprite_id.as_deref(), Some("new00001"));
        assert_eq!(p.custom_strings[0].1, "new00001");
    }

    #[test]
    fn rejects_duplicate_targets_and_bad_ids() {
        let mut p = pkg();
        let dup = HashMap::from([
            ("old00001".into(), "new00001".into()),
            ("old00002".into(), "new00001".into()),
        ]);
        assert!(apply(&mut p, &dup).is_err());
        assert!(apply(&mut p, &HashMap::from([("bad".into(), "new00001".into())])).is_err());
    }
}
