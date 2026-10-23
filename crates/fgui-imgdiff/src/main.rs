//! 像素级对照：两张 PNG 的差异统计（给"官方截图 vs 我们渲染"用）。

use image::{Rgba, RgbaImage};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct Cell {
    row: usize,
    col: usize,
    ratio: f64,
}

#[derive(Debug, Serialize)]
struct Report {
    a: String,
    b: String,
    size_a: [u32; 2],
    size_b: [u32; 2],
    same_size: bool,
    pixels: u64,
    diff_pixels: u64,
    diff_ratio: f64,
    max_delta: u8,
    mean_delta: f64,
    bbox: Option<[u32; 4]>,
    tolerance: u8,
    /// 容差内的像素占比（1.0 = 完全一致）
    match_ratio: f64,
    verdict: String,
    grid: Vec<Cell>,
}

fn main() {
    let mut a: Option<String> = None;
    let mut b: Option<String> = None;
    let mut out: Option<String> = None;
    let mut tolerance: u8 = 12;
    let mut max_ratio: f64 = 0.005;
    let mut bg: Option<[u8; 3]> = None;
    // 官方抓图是 sRGB 空间 straight-alpha 合成的结果：rgb 已乘过覆盖率，alpha 又被乘一次
    // （透明底 alpha = coverage²）。带这个开关时用 coverage = sqrt(alpha) 做 --bg 合成。
    let mut capture_straight = false;
    let mut grid: usize = 0;
    let mut args = std::env::args().skip(1);
    while let Some(x) = args.next() {
        match x.as_str() {
            "--a" => a = args.next(),
            "--b" => b = args.next(),
            "--out" => out = args.next(),
            "--tolerance" => tolerance = args.next().and_then(|v| v.parse().ok()).unwrap_or(12),
            "--max-ratio" => max_ratio = args.next().and_then(|v| v.parse().ok()).unwrap_or(0.005),
            "--grid" => grid = args.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            "--capture-straight" | "--premultiplied-linear" => capture_straight = true,
            "--bg" => {
                let hex = args.next().unwrap_or_default();
                let hex = hex.trim_start_matches('#');
                if hex.len() == 6 {
                    bg = Some([
                        u8::from_str_radix(&hex[0..2], 16).unwrap_or(0),
                        u8::from_str_radix(&hex[2..4], 16).unwrap_or(0),
                        u8::from_str_radix(&hex[4..6], 16).unwrap_or(0),
                    ]);
                }
            }
            "-h" | "--help" => {
                println!("usage: imgdiff --a ref.png --b actual.png [--tolerance 12] [--max-ratio 0.005] [--bg RRGGBB] [--capture-straight] [--out diff.png]");
                return;
            }
            other => panic!("unknown argument: {other}"),
        }
    }
    let (Some(a), Some(b)) = (a, b) else {
        eprintln!("usage: imgdiff --a ref.png --b actual.png");
        std::process::exit(2);
    };

    let mut ia = image::open(&a).expect("open a").to_rgba8();
    let mut ib = image::open(&b).expect("open b").to_rgba8();
    // 官方抓图是 sRGB 空间 straight-alpha 合成：RGB 已乘过覆盖率，alpha 又被乘一次
    // （透明底 alpha = coverage²，不透明底 1-a+a²）。因此带 --capture-straight 时
    // 覆盖率取 sqrt(alpha)，显示色 = rgb + bg*(1-cov)，不做「除 alpha」。
    // 2026-10-24 纠正：旧「线性预乘除 alpha」口径会给不透明底文字提亮 30+ 灰阶（Button
    // 假 3.671%），也会错误提亮透明底文字。
    if let Some(bg) = bg {
        for img in [&mut ia, &mut ib] {
            for px in img.pixels_mut() {
                let alpha = px[3] as f64 / 255.0;
                let cov = if capture_straight { alpha.sqrt() } else { alpha };
                for c in 0..3 {
                    let v = px[c] as f64 + bg[c] as f64 * (1.0 - cov);
                    px[c] = v.round().clamp(0.0, 255.0) as u8;
                }
                px[3] = 255;
            }
        }
    }
    let (wa, ha) = ia.dimensions();
    let (wb, hb) = ib.dimensions();

    let same_size = wa == wb && ha == hb;
    let mut diff = RgbaImage::new(wa.min(wb), ha.min(hb));
    let mut diff_pixels = 0u64;
    let mut max_delta = 0u8;
    let mut sum_delta = 0f64;
    let mut bbox: Option<[u32; 4]> = None;
    let mut total = 0u64;

    if same_size {
        for (x, y, pa) in ia.enumerate_pixels() {
            let pb = ib.get_pixel(x, y);
            let d = (0..3)
                .map(|i| (pa[i] as i16 - pb[i] as i16).unsigned_abs() as u8)
                .max()
                .unwrap_or(0);
            max_delta = max_delta.max(d);
            sum_delta += d as f64;
            total += 1;
            if d > tolerance {
                diff_pixels += 1;
                bbox = Some(match bbox {
                    None => [x, y, x, y],
                    Some([x0, y0, x1, y1]) => [x0.min(x), y0.min(y), x1.max(x), y1.max(y)],
                });
                diff.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            } else {
                let dim = ((pa[0] as u16 + pa[1] as u16 + pa[2] as u16) / 3 / 4) as u8;
                diff.put_pixel(x, y, Rgba([dim, dim, dim, 255]));
            }
        }
    }

    if let Some(path) = out {
        let _ = diff.save(path);
    }

    // 网格热力：每格差异比例（按格内像素统计，忽略透明格）
    let mut cells: Vec<Cell> = Vec::new();
    if grid > 0 && same_size {
        let cw = (wa as usize + grid - 1) / grid;
        let ch = (ha as usize + grid - 1) / grid;
        for row in 0..grid {
            for col in 0..grid {
                let mut n = 0u64;
                let mut d = 0u64;
                for y in (row * ch)..((row + 1) * ch).min(ha as usize) {
                    for x in (col * cw)..((col + 1) * cw).min(wa as usize) {
                        let pa = ia.get_pixel(x as u32, y as u32);
                        let pb = ib.get_pixel(x as u32, y as u32);
                        let delta = (0..3)
                            .map(|i| (pa[i] as i16 - pb[i] as i16).unsigned_abs() as u8)
                            .max()
                            .unwrap_or(0);
                        n += 1;
                        if delta > tolerance {
                            d += 1;
                        }
                    }
                }
                if n > 0 {
                    cells.push(Cell { row, col, ratio: d as f64 / n as f64 });
                }
            }
        }
        cells.sort_by(|a, b| b.ratio.partial_cmp(&a.ratio).unwrap_or(std::cmp::Ordering::Equal));
        cells.truncate(12);
    }

    let ratio = if total == 0 { 1.0 } else { diff_pixels as f64 / total as f64 };
    let report = Report {
        a,
        b,
        size_a: [wa, ha],
        size_b: [wb, hb],
        same_size,
        pixels: total,
        diff_pixels,
        diff_ratio: ratio,
        max_delta,
        mean_delta: if total == 0 { 0.0 } else { sum_delta / total as f64 },
        bbox,
        tolerance,
        match_ratio: 1.0 - ratio,
        grid: cells,
        verdict: if !same_size {
            "size-mismatch"
        } else if ratio <= max_ratio {
            "pass"
        } else {
            "fail"
        }
        .to_string(),
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
    if report.verdict != "pass" {
        std::process::exit(1);
    }
}
