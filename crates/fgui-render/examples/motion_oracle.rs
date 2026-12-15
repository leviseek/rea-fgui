//! Compare finite or looping transitions with TestView captures at measured timestamps.
use fgui_model::Project;
use fgui_render::{Renderer, Transition};
use image::{Rgba, RgbaImage};
use serde_json::{json, Value};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn compare(a: &RgbaImage, b: &RgbaImage) -> Result<(usize, u8)> {
    if a.dimensions() != b.dimensions() {
        return Err("reference size mismatch".into());
    }
    let mut count = 0;
    let mut peak = 0;
    for (x, y) in a.pixels().zip(b.pixels()) {
        let delta = (0..3).map(|i| x[i].abs_diff(y[i])).max().unwrap();
        count += usize::from(delta > 12);
        peak = peak.max(delta);
    }
    Ok((count, peak))
}
fn read(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let project = Project::open(Path::new(&args.next().ok_or("project directory required")?))?;
    let out = PathBuf::from(args.next().ok_or("output directory required")?);
    let refs = PathBuf::from(args.next().unwrap_or_else(|| "refs/runtime-trans".into()));
    let key = args
        .next()
        .unwrap_or_else(|| "Builder/RefreshButton.xml".into());
    let name = args.next().unwrap_or_else(|| "t0".into());
    let (package, file) = key.split_once('/').ok_or("expected package/file")?;
    let pkg = project.package(package)?;
    let base = project.load_component(pkg, file)?;
    let clip = Transition::read_linked(&project, pkg, &base)
        .into_iter()
        .find(|c| c.name == name)
        .ok_or("missing transition")?;
    if clip.skipped != 0 || !(1.0..=600.).contains(&clip.duration) || clip.duration.fract() != 0. {
        return Err("expected a supported clip with integer duration 1..600".into());
    }
    let report = read(&refs.join("results.json"))?;
    if report["oracle"] != "testview-runtime" {
        return Err("expected TestView evidence".into());
    }
    let entries: Vec<_> = report["rows"]
        .as_array()
        .ok_or("missing rows")?
        .iter()
        .filter(|r| r["baseKey"] == key && r["trans"] == name)
        .collect();
    if entries.is_empty() {
        return Err("no matching references".into());
    }
    let period = clip.duration as u32;
    let mut covered = std::collections::BTreeSet::new();
    let mut renderer = Renderer::default();
    let mut rows = Vec::new();
    let mut pass = 0;
    let mut exact = 0;
    let bg = entries[0]["bg"]
        .as_str()
        .and_then(|s| s.strip_prefix('#'))
        .filter(|s| s.len() == 6)
        .ok_or("missing RGB backdrop")?;
    let color = u32::from_str_radix(bg, 16)?;
    renderer.backdrop = Some([(color >> 16) as u8, (color >> 8) as u8, color as u8]);
    fs::create_dir_all(out.join("native"))?;
    fs::create_dir_all(out.join("diff"))?;
    let mut draw = |frame: f64| -> Result<RgbaImage> {
        let f =
            renderer.render_transition(&project, pkg, &base, &Default::default(), &clip, frame)?;
        if !f.warnings.is_empty() {
            return Err(format!("frame {frame}: {:?}", f.warnings).into());
        }
        Ok(f.pixels)
    };
    for (i, row) in entries.iter().enumerate() {
        let slug = row["slug"].as_str().ok_or("missing slug")?;
        if !slug
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            return Err("invalid capture name".into());
        }
        let meta = read(&refs.join("meta").join(format!("{slug}.json")))?;
        if row["bg"] != entries[0]["bg"]
            || meta["package"] != package
            || meta["component"] != file
            || meta["backdrop"] != row["bg"]
            || row["capture"]["ok"] != true
        {
            return Err(format!("inconsistent capture: {slug}").into());
        }
        let t = meta["transitionElapsed"]
            .as_f64()
            .filter(|n| n.is_finite() && *n >= 0.)
            .ok_or("missing measured time")?;
        let frame = t * clip.fps;
        if frame.round() <= f64::from(period) {
            covered.insert(frame.round() as u32);
        }
        let reference = image::open(refs.join("ref").join(format!("{slug}.png")))?.to_rgba8();
        let ours = draw(frame)?;
        let (pixels, peak) = compare(&ours, &reference)?;
        let ratio = pixels as f64 / (ours.width() * ours.height()) as f64;
        pass += usize::from(ratio <= 0.005);
        exact += usize::from(peak == 0);
        let mut diff = ours.clone();
        for (a, b) in diff.pixels_mut().zip(reference.pixels()) {
            *a = Rgba([
                a[0].abs_diff(b[0]),
                a[1].abs_diff(b[1]),
                a[2].abs_diff(b[2]),
                255,
            ]);
        }
        ours.save(out.join(format!("native/{i:03}.png")))?;
        diff.save(out.join(format!("diff/{i:03}.png")))?;
        rows.push(json!({
            "slug":slug,"elapsed":t,"nearestFrame":frame.round() as u32,"sampleFrame":frame,
            "pixels":pixels,"maxDelta":peak,"ratio":ratio,"pass05":ratio<=0.005
        }));
    }
    let mut mismatches = Vec::new();
    let sequence = if clip.looping { "cycle" } else { "frames" };
    let mut states = Vec::new();
    let targets = base
        .doc
        .root
        .elems()
        .find(|e| e.name == "transition" && e.attr("name") == Some(name.as_str()))
        .into_iter()
        .flat_map(|t| t.elems())
        .filter_map(|i| i.attr("target"))
        .collect::<std::collections::BTreeSet<_>>();
    let mut changed = 0;
    fs::create_dir_all(out.join(sequence))?;
    let start = draw(0.)?;
    for n in 0..=period {
        let frame = draw(n.into())?;
        frame.save(out.join(sequence).join(format!("{n:03}.png")))?;
        if !clip.looping {
            let sampled = clip.sample(&base, n.into());
            for el in sampled
                .doc
                .root
                .elems()
                .filter(|e| e.name == "displayList")
                .flat_map(|e| e.elems())
            {
                if let Some(id) = el.attr("id").filter(|id| targets.contains(id)) {
                    states.push(json!({"frame":n,"target":id,"xy":el.attr("xy"),"visible":!matches!(el.attr("visible"),Some("false"|"0"))}));
                }
            }
        }
        if frame != start {
            changed += 1;
        }
        if clip.looping && frame != draw(f64::from(n + period))? {
            mismatches.push(n);
        }
    }
    let total = rows.len();
    let held = if clip.looping {
        None
    } else {
        Some(draw(clip.duration)? == draw(clip.duration + 1.)?)
    };
    let result = json!({
        "key":key, "transition":name,"fps":clip.fps,"duration":period,"looping":clip.looping,
        "period":clip.looping.then_some(period),"references":refs,"total":total,"pass05":pass,"exact":exact,
        "tolerance":12,"officialFrames":covered,"background":entries[0]["bg"],
        "cycleComparisons":if clip.looping{period+1}else{0},"cycleMismatches":mismatches,
        "nonInitialFrames":changed,"holdsEnd":held,"targetStates":states,"rows":rows
    });
    fs::write(
        out.join("results.json"),
        serde_json::to_vec_pretty(&result)?,
    )?;
    println!("TestView {pass}/{total}, exact {exact}, cycle mismatches {mismatches:?}, changed {changed}");
    if pass != total || !mismatches.is_empty() || held == Some(false) || changed == 0 {
        return Err("motion oracle failed".into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threshold_is_per_pixel_and_strict() {
        let a = RgbaImage::from_pixel(2, 1, Rgba([0, 0, 0, 255]));
        let mut b = a.clone();
        b[(0, 0)] = Rgba([12, 12, 12, 255]);
        b[(1, 0)] = Rgba([13, 14, 0, 255]);
        assert_eq!(compare(&a, &b).unwrap(), (1, 14));
        assert!(compare(&a, &RgbaImage::new(1, 1)).is_err());
    }
}
