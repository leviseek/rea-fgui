//! `publish-encode`：发布包编码 / 往返校验 / 从工程 XML 构建。
//!
//! ```text
//! # 解码 → 编码 → 与输入逐字节对照（0 差异即容器级格式完全正确）
//! cargo run -p fgui-publish --bin publish-encode -- roundtrip --in <pkg>_fui.bytes [--out <new.bytes>] [--fresh]
//!
//! # 直接对照两个已发布文件，差异归因到"哪个资源项/哪条切片/哪个字符串"
//! cargo run -p fgui-publish --bin publish-encode -- compare --in <a.bytes> --actual <b.bytes> [--detail]
//!
//! # 从工程 XML 构建容器，再与官方发布产物对照
//! cargo run -p fgui-publish --bin publish-encode -- from-xml \
//!     --project D:/git-clone/future_lab/fgui_lab --package Basic \
//!     --baseline <Basic_fui.bytes> [--fill-raw] [--fill-strings] [--out built.bytes]
//! ```
//!
//! `roundtrip` 默认走「回写下标」模式（[`encode_preserving`]）：字符串下标与
//! 不透明 rawData 复用原值，其余全部重算 —— 0 差异即证明容器布局正确。
//! 加 `--fresh` 则用重算字符串表 + 重新 intern（官方 `writeS` 行为），
//! 差异应只出现在 `writeSEx(noCache)` 造成的重复表项附近。
//!
//! `from-xml` 中 `--fill-raw` 借用官方包的构造数据（component rawData 及其内部
//! 字符串的字符串表下标），`--fill-strings` 借用整张字符串表 —— 这是为了把
//! "容器是否真的能从 XML 重建"与"尚未实现的构造序列化"分开验证。

use fgui_publish::decode::{decode, Package};
use fgui_publish::{diff, encode, xmlpkg};

use std::collections::{HashMap, HashSet};

fn read(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("读 {path} 失败：{e}"))
}

#[derive(Default)]
struct Flags {
    vals: HashMap<String, String>,
    bools: HashSet<String>,
}

impl Flags {
    fn parse(args: impl Iterator<Item = String>) -> Self {
        let mut f = Flags::default();
        let mut it = args.peekable();
        while let Some(a) = it.next() {
            if !a.starts_with("--") {
                panic!("多余参数：{a}");
            }
            let key = a.trim_start_matches("--").to_string();
            match it.peek() {
                Some(v) if !v.starts_with("--") => {
                    f.vals.insert(key, it.next().unwrap());
                }
                _ => {
                    f.bools.insert(key);
                }
            }
        }
        f
    }

    fn val(&self, k: &str) -> Option<&str> {
        self.vals.get(k).map(|s| s.as_str())
    }
    fn flag(&self, k: &str) -> bool {
        self.bools.contains(k)
    }
    fn num(&self, k: &str, default: usize) -> usize {
        self.val(k).and_then(|v| v.parse().ok()).unwrap_or(default)
    }
}

fn print_summary(label: &str, pkg: &Package) {
    let counts: Vec<String> = xmlpkg::type_counts(pkg)
        .into_iter()
        .map(|(k, v)| format!("{k}×{v}"))
        .collect();
    println!(
        "{label}: version={} id={} name={} 依赖={} 资源项={}（{}） 切片={} 字符串={}",
        pkg.version,
        pkg.id,
        pkg.name,
        pkg.dependencies.len(),
        pkg.items.len(),
        counts.join(" "),
        pkg.sprites.len(),
        pkg.strings.len()
    );
}

fn main() {
    let mut argv = std::env::args().skip(1).collect::<Vec<_>>();
    if argv.is_empty() {
        eprintln!("用法：publish-encode <roundtrip|compare|from-xml> [选项]（--help 查看）");
        std::process::exit(2);
    }
    let mode = argv.remove(0);
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        println!("publish-encode roundtrip --in <bytes> [--out <bytes>] [--fresh] [--detail] [--max-runs N]");
        println!(
            "publish-encode compare   --in <expected> --actual <actual> [--detail] [--max-runs N]"
        );
        println!(
            "publish-encode branch-plan --project <dir> --package <name> [--out <json>]
         publish-encode from-xml  --project <dir> --package <name> [--baseline <bytes>] [--layout <bytes>] [--atlas-page WxH] [--atlas-order <json>] [--atlas-png <path>] [--atlas-auto] [--from-scratch] [--fill-raw] [--fill-strings] [--branches a,b] [--branch-mode merged|separate] [--branch <name>] [--id-map old=new,...] [--rotated-wh] [--exclude id1,id2] [--out <bytes>] [--detail]"
        );
        std::process::exit(0);
    }
    let f = Flags::parse(argv.into_iter());
    let max_runs = f.num("max-runs", 20);
    let detail = f.flag("detail");

    match mode.as_str() {
        "roundtrip" | "normalize" => {
            let input = f.val("in").unwrap_or_else(|| panic!("缺少 --in"));
            let bytes = read(input);
            let pkg = decode(&bytes).unwrap_or_else(|e| panic!("解码 {input} 失败：{e}"));
            print_summary(&format!("解码 {input}"), &pkg);
            let fresh = f.flag("fresh");
            let re = if fresh {
                println!("模式：fresh（重算字符串表 + 重新 intern）");
                encode::encode(&pkg).unwrap_or_else(|e| panic!("编码失败：{e}"))
            } else {
                println!("模式：preserve（字符串下标照抄原文件）");
                encode::encode_preserving(&pkg).unwrap_or_else(|e| panic!("编码失败：{e}"))
            };
            if let Some(p) = f.val("out") {
                std::fs::write(p, &re).unwrap_or_else(|e| panic!("写 {p} 失败：{e}"));
                println!("已写出 {p}（{} 字节）", re.len());
            }
            let d = diff::diff(&bytes, &re);
            println!("\n== 往返对照 ==");
            print!("{}", diff::report(&d, Some(&pkg), max_runs));
            if detail {
                for i in 0..d.runs.len().min(max_runs) {
                    println!("\n{}", diff::detail(&d, &bytes, &re, i, 64));
                }
            }
            if !d.identical {
                std::process::exit(1);
            }
        }
        "compare" => {
            let expected = f.val("in").unwrap_or_else(|| panic!("缺少 --in"));
            let actual = f.val("actual").unwrap_or_else(|| panic!("缺少 --actual"));
            let eb = read(expected);
            let ab = read(actual);
            let pkg = decode(&eb).ok();
            let d = diff::diff(&eb, &ab);
            println!("== {expected} vs {actual} ==");
            print!("{}", diff::report(&d, pkg.as_ref(), max_runs));
            if detail {
                for i in 0..d.runs.len().min(max_runs) {
                    println!("\n{}", diff::detail(&d, &eb, &ab, i, 64));
                }
            }
            if !d.identical {
                std::process::exit(1);
            }
        }
        "branch-plan" => {
            let project = f
                .val("project")
                .unwrap_or_else(|| panic!("branch-plan 需要 --project"));
            let package = f
                .val("package")
                .unwrap_or_else(|| panic!("branch-plan 需要 --package"));
            let plan = fgui_publish::branch::discover(std::path::Path::new(project), package)
                .unwrap_or_else(|e| panic!("分支发现失败：{e}"));
            let items: Vec<_> = plan
                .items
                .iter()
                .map(|it| {
                    serde_json::json!({
                        "branch": it.branch,
                        "id": it.id,
                        "kind": it.kind,
                        "name": it.name,
                        "path": it.path,
                        "exported": it.exported,
                        "width": it.width,
                        "height": it.height,
                        "scale": it.scale,
                        "scale9": it.scale9,
                        "file": it.file.display().to_string(),
                        "mainId": it.main_id,
                    })
                })
                .collect();
            let json = serde_json::json!({
                "branches": plan.branches,
                "items": items,
            });
            let text = serde_json::to_string_pretty(&json).unwrap();
            if let Some(p) = f.val("out") {
                std::fs::write(p, &text).unwrap_or_else(|e| panic!("写 {p} 失败：{e}"));
                println!("已写出 {p}");
            } else {
                println!("{text}");
            }
        }
        "from-xml" => {
            let project = f.val("project").unwrap_or_else(|| panic!("缺少 --project"));
            let package = f.val("package").unwrap_or_else(|| panic!("缺少 --package"));
            let baseline = f.val("baseline").map(|p| {
                let b = read(p);
                let pkg = decode(&b).unwrap_or_else(|e| panic!("解码基线 {p} 失败：{e}"));
                (p, b, pkg)
            });
            let layout_src = f.val("layout").map(|p| {
                let b = read(p);
                decode(&b).unwrap_or_else(|e| panic!("解码图集布局 {p} 失败：{e}"))
            });
            let atlas_auto = f.flag("atlas-auto");
            let auto_atlas =
                atlas_auto || f.val("atlas-page").is_some() || f.val("atlas-order").is_some();
            let layout = match (&layout_src, &baseline) {
                (Some(p), _) => Some(xmlpkg::Layout::from_package(p)),
                (None, Some((_, _, p))) if !auto_atlas => Some(xmlpkg::Layout::from_package(p)),
                _ => None,
            };
            let atlas_page = f.val("atlas-page").map(|v| {
                let (w, h) = v
                    .split_once('x')
                    .or_else(|| v.split_once('X'))
                    .unwrap_or_else(|| panic!("--atlas-page 需要 WxH，例如 1024x512"));
                (
                    w.parse::<i32>()
                        .unwrap_or_else(|_| panic!("--atlas-page 宽度无效：{w}")),
                    h.parse::<i32>()
                        .unwrap_or_else(|_| panic!("--atlas-page 高度无效：{h}")),
                )
            });
            let mut atlas_order: Option<Vec<String>> = f.val("atlas-order").map(|p| {
                let text =
                    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("读 {p} 失败：{e}"));
                let v: serde_json::Value = serde_json::from_str(&text)
                    .unwrap_or_else(|e| panic!("解析 --atlas-order {p} 失败：{e}"));
                let arr = v
                    .as_array()
                    .unwrap_or_else(|| panic!("--atlas-order 需要 JSON 数组"));
                arr.iter()
                    .map(|it| {
                        it.as_str()
                            .or_else(|| it.get("sprite").and_then(|s| s.as_str()))
                            .unwrap_or_else(|| {
                                panic!("--atlas-order 元素需要字符串或 {{\"sprite\":...}}")
                            })
                            .to_string()
                    })
                    .collect()
            });
            if atlas_auto && atlas_order.is_none() {
                if let Some((_, _, p)) = &baseline {
                    atlas_order = Some(
                        p.sprites
                            .iter()
                            .filter_map(|s| s.sprite_id.clone())
                            .collect(),
                    );
                }
            }
            let atlas_png = f.val("atlas-png").map(std::path::PathBuf::from);
            let generate_raw = f.flag("from-scratch");
            let constructs = if f.flag("fill-raw") || f.flag("fill-strings") {
                baseline
                    .as_ref()
                    .map(|(_, _, p)| xmlpkg::Constructs::from_package(p))
            } else {
                None
            };
            let exclude: HashSet<String> = f
                .val("exclude")
                .map(|s| {
                    s.split(',')
                        .map(|x| x.trim().to_string())
                        .filter(|x| !x.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let branches: Vec<String> = f
                .val("branches")
                .map(|s| {
                    s.split(',')
                        .map(|x| x.trim().to_string())
                        .filter(|x| !x.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let id_map: HashMap<String, String> = f
                .val("id-map")
                .map(|s| {
                    s.split(',')
                        .filter_map(|pair| {
                            let (old, new) = pair.split_once('=')?;
                            Some((old.trim().to_string(), new.trim().to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default();

            let opts = xmlpkg::Options {
                project: std::path::Path::new(project),
                package,
                layout: layout.as_ref(),
                atlas_page,
                atlas_order: atlas_order.as_deref(),
                atlas_png: atlas_png.as_deref(),
                atlas_auto,
                generate_raw,
                constructs: constructs.as_ref(),
                exclude: &exclude,
                branches: if branches.is_empty() {
                    None
                } else {
                    Some(&branches)
                },
            };
            let branch_mode = f.val("branch-mode").map(|s| {
                fgui_publish::branch::BranchMode::parse(s)
                    .unwrap_or_else(|| panic!("--branch-mode 只支持 merged/separate：{s}"))
            });
            let branch = f.val("branch");
            let mut built = match branch_mode {
                None => xmlpkg::build(&opts),
                Some(mode) => {
                    let plan =
                        fgui_publish::branch::discover(std::path::Path::new(project), package)
                            .unwrap_or_else(|e| panic!("分支发现失败：{e}"));
                    let ctx = fgui_publish::branch::BranchContext {
                        mode,
                        plan: &plan,
                        active: branch,
                    };
                    xmlpkg::build_branch(&opts, &ctx)
                }
            }
            .unwrap_or_else(|e| panic!("从 XML 构建失败：{e}"));
            if !id_map.is_empty() {
                fgui_publish::idmap::apply(&mut built, &id_map)
                    .unwrap_or_else(|e| panic!("应用 id 映射失败：{e}"));
            }
            if f.flag("rotated-wh") {
                // 当前编辑器版本对 rotated sprite 的 rect 写 (x,y,h,w)；旧基线写 (x,y,w,h)。
                for sp in &mut built.sprites {
                    if sp.rotated {
                        sp.rect.swap(2, 3);
                    }
                }
            }
            print_summary("XML 构建", &built);
            if let Some(p) = f.val("items-tsv") {
                let mut s = String::new();
                for (i, it) in built.items.iter().enumerate() {
                    s.push_str(&format!(
                        "{i}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                        it.type_id,
                        it.id.clone().unwrap_or_default(),
                        it.name.clone().unwrap_or_default(),
                        it.path.clone().unwrap_or_default(),
                        it.exported,
                        it.width
                    ));
                }
                std::fs::write(p, s).unwrap_or_else(|e| panic!("写 {p} 失败：{e}"));
                println!("已写出 {p}（{} 项）", built.items.len());
            }

            let out = if constructs.is_some() || generate_raw {
                println!("编码：preserve（字符串下标由构建表生成）");
                encode::encode_preserving(&built).unwrap_or_else(|e| panic!("编码失败：{e}"))
            } else {
                println!("编码：fresh（字符串表由构建顺序重新生成）");
                encode::encode(&built).unwrap_or_else(|e| panic!("编码失败：{e}"))
            };
            if let Some(p) = f.val("out") {
                std::fs::write(p, &out).unwrap_or_else(|e| panic!("写 {p} 失败：{e}"));
                println!("已写出 {p}（{} 字节）", out.len());
            }

            if let Some((path, base_bytes, base_pkg)) = &baseline {
                print_summary(&format!("官方 {path}"), base_pkg);
                let fd = xmlpkg::compare(&built, base_pkg);
                println!("\n== 字段级对照（XML 构建 vs 官方） ==");
                if fd.mismatches == 0 {
                    println!("全部字段一致");
                } else {
                    println!("不一致字段 {} 个：", fd.mismatches);
                    for r in &fd.rows {
                        println!("  - {r}");
                    }
                }
                let d = diff::diff(base_bytes, &out);
                println!("\n== 字节级对照 ==");
                print!("{}", diff::report(&d, Some(base_pkg), max_runs));
                if detail {
                    for i in 0..d.runs.len().min(max_runs) {
                        println!("\n{}", diff::detail(&d, base_bytes, &out, i, 64));
                    }
                }
                if !d.identical || fd.mismatches > 0 {
                    std::process::exit(1);
                }
            }
        }
        other => {
            eprintln!("未知子命令 {other}（支持 roundtrip / compare / from-xml）");
            std::process::exit(2);
        }
    }
}
