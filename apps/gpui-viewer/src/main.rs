use fgui_model::Project;
use std::path::PathBuf;
#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
mod input;
#[cfg(any(test, feature = "desktop"))]
mod workspace;
fn check(project: &Project) -> Result<(), String> {
    let mut count = 0;
    let mut failed = 0;
    let mut nodes = 0;
    for pkg in &project.packages {
        for r in pkg.info.resources.iter().filter(|r| r.kind == "component") {
            count += 1;
            match project.load_component_snapshot(pkg, &r.id) {
                Ok((comp, _)) => nodes += comp.display_elements().len(),
                Err(e) => {
                    failed += 1;
                    eprintln!("{}/{}: {e}", pkg.info.dir, r.name);
                }
            }
        }
    }
    println!(
        "{} packages, {count} components, {nodes} display elements, {failed} errors",
        project.packages.len()
    );
    if count == 0 {
        return Err("工程中没有组件".into());
    }
    if failed != 0 {
        return Err(format!("{failed} 个组件读取失败"));
    }
    Ok(())
}
fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    let check_only = args.next_if(|arg| arg == "--check").is_some();
    let usage = "用法: rea-gpui-viewer [--check] <工程目录> [分支名]";
    #[cfg(feature = "desktop")]
    if !check_only && args.peek().is_none() {
        return desktop::show(None);
    }
    let root = PathBuf::from(args.next().ok_or(usage)?);
    if !root.is_dir() {
        return Err(format!("工程目录不存在: {}", root.display()));
    }
    let branch = args
        .next()
        .map(|s| s.into_string().map_err(|_| usage))
        .transpose()?;
    if args.next().is_some() {
        return Err(usage.to_owned());
    }
    let project = Project::open_branch(&root, branch.as_deref()).map_err(|e| e.to_string())?;
    if branch.is_some() && project.branch.is_none() {
        return Err("指定的分支不存在".into());
    }
    if check_only {
        return check(&project);
    }
    #[cfg(feature = "desktop")]
    return desktop::show(Some(project));
    #[cfg(not(feature = "desktop"))]
    Err("无窗口构建仅支持 --check".into())
}
