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

fn srgb_to_linear(v: u8) -> f64 {
    let c = v as f64 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(v: f64) -> f64 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn main() {
    let mut a: Option<String> = None;
    let mut b: Option<String> = None;
    let mut out: Option<String> = None;
    let mut tolerance: u8 = 12;
    let mut max_ratio: f64 = 0.005;
    let mut bg: Option<[u8; 3]> = None;
    let mut premultiplied_linear = false;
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
            "--premultiplied-linear" => premultiplied_linear = true,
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
                println!("usage: imgdiff --a ref.png --b actual.png [--tolerance 12] [--max-ratio 0.005] [--bg RRGGBB] [--premultiplied-linear] [--out diff.png]");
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
    if premultiplied_linear {
        // 只还原参考图：CaptureCamera 的 PNG 是线性空间预乘 alpha；
        // 实际渲染图（--b）是 canvas 直通 alpha，不能做同样的除法。
        for px in ia.pixels_mut() {
            let alpha = px[3] as f64 / 255.0;
            if alpha > 0.0 {
                for c in 0..3 {
                    let linear = srgb_to_linear(px[c]);
                    let straight = (linear / alpha).clamp(0.0, 1.0);
                    px[c] = (linear_to_srgb(straight) * 255.0).round() as u8;
                }
            }
        }
    }
    if let Some(bg) = bg {
        for img in [&mut ia, &mut ib] {
            for px in img.pixels_mut() {
                let a = px[3] as u32;
                px[0] = ((px[0] as u32 * a + bg[0] as u32 * (255 - a)) / 255) as u8;
                px[1] = ((px[1] as u32 * a + bg[1] as u32 * (255 - a)) / 255) as u8;
                px[2] = ((px[2] as u32 * a + bg[2] as u32 * (255 - a)) / 255) as u8;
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
