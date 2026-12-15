//! 在仓库根目录执行：cargo run -p fgui-render --example sweep -- <project> <out>
use fgui_model::Project;
use fgui_render::Renderer;
use serde_json::{json, Value};
use std::{fs, path::PathBuf, process::Command};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let project = Project::open(&PathBuf::from(args.next().ok_or("缺少工程目录")?))?;
    let out = PathBuf::from(args.next().ok_or("缺少输出目录")?);
    fs::create_dir_all(&out)?;
    let exe =
        PathBuf::from("target/release").join(format!("imgdiff{}", std::env::consts::EXE_SUFFIX));
    if !exe.is_file() {
        return Err("请先 cargo build --release --bin imgdiff".into());
    }
    let mut renderer = Renderer::default();
    let mut rows = vec![];
    let mut rendered = 0;
    let mut pass = 0;
    let mut exact = 0;
    let mut compared = 0;
    for key in include_str!("../../../scripts/sets/287.txt")
        .lines()
        .map(str::trim)
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let (pkg, file) = key.split_once('/').ok_or("无效组件键")?;
        let slug = format!("{pkg}__{}.png", file.trim_end_matches(".xml"));
        let reference = PathBuf::from("refs/sweep287/ref").join(&slug);
        let png = out.join(&slug);
        let frame = match renderer.render(&project, pkg, file) {
            Ok(f) => f,
            Err(e) => {
                rows.push(json!({"key":key,"error":e}));
                continue;
            }
        };
        frame.pixels.save(&png)?;
        rendered += 1;
        if !reference.is_file() {
            rows.push(json!({"key":key,"error":"missing reference"}));
            continue;
        }
        let result = Command::new(&exe)
            .arg("--a")
            .arg(reference)
            .arg("--b")
            .arg(&png)
            .args(["--bg", "202020", "--alpha-model", "premult"])
            .output()?;
        let diff: Value = serde_json::from_slice(&result.stdout)?;
        let ratio = diff["diff_ratio"].as_f64().ok_or("missing ratio")?;
        let ok = diff["same_size"] == true && ratio <= 0.005;
        pass += usize::from(ok);
        exact += usize::from(ok && diff["max_delta"] == 0);
        compared += 1;
        rows.push(json!({"key":key,"ratio":ratio,"pass05":ok,"pixels":diff["diff_pixels"],"sameSize":diff["same_size"],"warnings":frame.warnings}));
    }
    let total = rows.len();
    let report = json!({"total":total,"rendered":rendered,"compared":compared,"pass05":pass,"exact":exact,"rows":rows});
    fs::write(
        out.join("results.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    println!("total={total} rendered={rendered} compared={compared} pass05={pass} exact={exact}");
    if total != 287 || pass != total {
        return Err("未达到 287/287 像素门槛".into());
    }
    Ok(())
}
