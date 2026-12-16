//! FairyGUI XY paths are relative to the tween start, with eight numbers per knot.
#[derive(Clone, Debug, PartialEq)]
pub struct PathKnot {
    pub kind: u8,
    pub point: [f64; 2],
    pub first: [f64; 2],
    pub second: [f64; 2],
    pub smooth: bool,
}
fn coord(v: &str) -> Result<f64, String> {
    v.trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.abs() <= 131072.)
        .ok_or_else(|| "无效路径坐标".into())
}
pub fn point(raw: &str) -> Result<[f64; 2], String> {
    let (a, b) = raw.split_once(',').ok_or("请输入 x,y 坐标")?;
    Ok([coord(a)?, coord(b)?])
}
pub fn parse_path(raw: &str) -> Result<Vec<PathKnot>, String> {
    let mut fields = raw.split(',');
    let mut knots = vec![];
    while let Some(tag) = fields.next() {
        if knots.len() >= 512 {
            return Err("路径节点超过 512 个".into());
        }
        let kind = tag
            .parse::<u8>()
            .ok()
            .filter(|t| *t <= 3)
            .ok_or("不支持的路径类型")?;
        let mut pair = || -> Result<[f64; 2], String> {
            Ok([
                coord(fields.next().ok_or("路径数据不完整")?)?,
                coord(fields.next().ok_or("路径数据不完整")?)?,
            ])
        };
        let point = pair()?;
        let first = pair()?;
        let second = pair()?;
        let smooth = match fields.next() {
            Some("0") => false,
            Some("1") => true,
            _ => return Err("路径平滑标志无效".into()),
        };
        knots.push(PathKnot {
            kind,
            point,
            first,
            second,
            smooth,
        });
    }
    if knots.len() < 2 {
        return Err("至少需要两个路径节点".into());
    }
    Ok(knots)
}
pub fn cubic(start: &str, end: &str, controls: &str) -> Result<String, String> {
    let [x, y] = point(start)?;
    let [a, b] = point(end)?;
    let (left, right) = controls.split_once(';').ok_or("请输入两个控制点")?;
    let [l, t] = point(left)?;
    let [r, u] = point(right)?;
    if [l, t, r, u].iter().any(|v| v.abs() > 65536.) {
        return Err("控制点超出范围".into());
    }
    let raw = format!(
        "2,0,0,{},{},{},{},0,2,{},{},0,0,0,0,0",
        l - x,
        t - y,
        r - x,
        u - y,
        a - x,
        b - y
    );
    parse_path(&raw)?;
    Ok(raw)
}
/// A two-handle edit owns only the first segment's control coordinates.
/// Preserve flags, the terminal knot, and the original precision of other fields.
pub fn edit_controls(
    start: &str,
    end: &str,
    existing: Option<&str>,
    new_controls: &str,
) -> Result<String, String> {
    let updated = cubic(start, end, new_controls)?;
    let Some(raw) = existing else {
        return Ok(updated);
    };
    let original = controls(start, raw)?;
    if original == new_controls {
        return Ok(raw.to_owned());
    }
    let fields: Vec<_> = raw.split(',').collect();
    Ok(fields[..3]
        .iter()
        .copied()
        .chain(updated.split(',').skip(3).take(4))
        .chain(fields[7..].iter().copied())
        .collect::<Vec<_>>()
        .join(","))
}
pub fn controls(start: &str, raw: &str) -> Result<String, String> {
    let knots = parse_path(raw)?;
    let [a, _] = knots.as_slice() else {
        return Err("多段路径暂不支持双手柄编辑".into());
    };
    if a.kind != 2 || a.point != [0., 0.] {
        return Err("仅支持从原点开始的单段三次曲线".into());
    }
    let [x, y] = point(start)?;
    Ok(format!(
        "{},{};{},{}",
        a.first[0] + x,
        a.first[1] + y,
        a.second[0] + x,
        a.second[1] + y
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_terminal_metadata_and_reject_multisegment_edit() {
        let raw = "2,0,0,1,2,3,4,1,2,80,0,97.50,-2,1,0,1";
        assert_eq!(
            edit_controls("10,5", "90,5", Some(raw), "10,85;90,85").unwrap(),
            "2,0,0,0,80,80,80,1,2,80,0,97.50,-2,1,0,1"
        );
        let multi = format!("{raw},2,160,0,0,0,0,0,0");
        assert!(edit_controls("10,5", "170,5", Some(&multi), "10,85;90,85").is_err());
        assert_eq!(
            sample_path(&parse_path(&multi).unwrap(), 0.5),
            Some([80., 0.])
        );
    }
}
/// Segment weights are endpoint distances, matching GPath's Bezier parameterization.
pub fn sample_path(knots: &[PathKnot], t: f64) -> Option<[f64; 2]> {
    let last = knots.last()?;
    let distance =
        |p: &[PathKnot]| (p[1].point[0] - p[0].point[0]).hypot(p[1].point[1] - p[0].point[1]);
    let total = knots.windows(2).map(distance).sum::<f64>();
    let mut rest = total * t.clamp(0., 1.);
    for p in knots.windows(2) {
        let len = distance(p);
        if rest > len {
            rest -= len;
            continue;
        }
        let x = if total == 0. {
            t
        } else if len == 0. {
            continue;
        } else {
            rest / len
        };
        let u = 1. - x;
        let a = &p[0];
        let b = &p[1];
        if a.kind == 0 {
            return None;
        }
        return Some([0, 1].map(|i| match a.kind {
            1 => u * u * a.point[i] + 2. * x * u * a.first[i] + x * x * b.point[i],
            2 => {
                u * u * u * a.point[i]
                    + 3. * u * u * x * a.first[i]
                    + 3. * u * x * x * a.second[i]
                    + x * x * x * b.point[i]
            }
            _ => u * a.point[i] + x * b.point[i],
        }));
    }
    Some(last.point)
}
