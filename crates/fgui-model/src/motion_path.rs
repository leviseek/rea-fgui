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

/// A segment is encoded on its starting knot; the endpoint belongs to the next segment.
/// Editing one segment must not reconstruct unrelated control points or smooth flags.
#[derive(Clone)]
pub struct Segments {
    rows: Vec<PathKnot>,
}
fn lerp(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [0, 1].map(|i| a[i] + (b[i] - a[i]) * t)
}
impl Segments {
    pub fn open(raw: &str) -> Result<Self, String> {
        let rows = parse_path(raw)?;
        if rows[0].point != [0., 0.] {
            return Err("仅支持从原点开始的路径".into());
        }
        Ok(Self { rows })
    }
    pub fn count(&self) -> usize {
        self.rows.len() - 1
    }
    pub fn knots(&self) -> &[PathKnot] {
        &self.rows
    }
    pub fn encode(&self) -> String {
        self.rows
            .iter()
            .map(|k| {
                format!(
                    "{},{},{},{},{},{},{},{}",
                    k.kind,
                    k.point[0],
                    k.point[1],
                    k.first[0],
                    k.first[1],
                    k.second[0],
                    k.second[1],
                    u8::from(k.smooth)
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    }
    pub fn check_ends(&self, origin: &str, end: &str) -> Result<(), String> {
        let a = point(origin)?;
        let b = point(end)?;
        let z = self.rows[self.count()].point;
        if (0..2).any(|i| (a[i] + z[i] - b[i]).abs() > 0.0001) {
            return Err("路径终点与补间不一致".into());
        }
        Ok(())
    }
    pub fn split(&mut self, i: usize) -> Result<(), String> {
        if i >= self.count() || self.rows.len() >= 512 {
            return Err("无法继续添加节点".into());
        }
        let mut a = self.rows[i].clone();
        let spline_mid = if a.kind == 0 {
            sample_span(&self.rows, i, 0.5)
        } else {
            None
        };
        let b = self.rows[i + 1].point;
        let mut n = PathKnot {
            point: spline_mid.unwrap_or_else(|| lerp(a.point, b, 0.5)),
            kind: a.kind,
            first: [0.; 2],
            second: [0.; 2],
            smooth: false,
        };
        // de Casteljau subdivision preserves the exact locus, including asymmetric curves.
        if a.kind == 2 {
            let q = lerp(a.point, a.first, 0.5);
            let r = lerp(a.first, a.second, 0.5);
            let s = lerp(a.second, b, 0.5);
            a.first = q;
            a.second = lerp(q, r, 0.5);
            n.first = lerp(r, s, 0.5);
            n.second = s;
            n.point = lerp(a.second, n.first, 0.5);
            n.smooth = true;
        } else if a.kind == 1 {
            n.first = lerp(a.first, b, 0.5);
            a.first = lerp(a.point, a.first, 0.5);
            n.point = lerp(a.first, n.first, 0.5);
        }
        self.rows[i] = a;
        self.rows.insert(i + 1, n);
        Ok(())
    }
    fn join_index(&self, i: usize) -> Result<usize, String> {
        if i >= self.count() - 1 || self.rows[i].kind != 2 || self.rows[i + 1].kind != 2 {
            return Err("请选择相邻的两段三次贝塞尔曲线".into());
        }
        Ok(i + 1)
    }
    pub fn smooth_join(&mut self, i: usize) -> Result<(), String> {
        let j = self.join_index(i)?;
        let mid = self.rows[j].point;
        let incoming = self.rows[i].second;
        let out = [0, 1].map(|k| 2. * mid[k] - incoming[k]);
        if out.iter().any(|v| v.abs() > 131072.) {
            return Err("镜像控制点超出范围".into());
        }
        self.rows[j].first = out;
        self.rows[j].smooth = true;
        Ok(())
    }
    pub fn break_join(&mut self, i: usize) -> Result<(), String> {
        let j = self.join_index(i)?;
        self.rows[j].smooth = false;
        Ok(())
    }
    pub fn remove_join(&mut self, i: usize) -> Result<(), String> {
        if i + 1 >= self.count() {
            return Err("只能移除中间节点".into());
        }
        let n = self.rows.remove(i + 1);
        let a = &mut self.rows[i];
        if a.kind == 2 && n.kind == 2 {
            a.second = n.second;
        }
        Ok(())
    }
    pub fn set_kind(&mut self, i: usize, kind: u8) -> Result<(), String> {
        if i >= self.count() || kind > 3 {
            return Err("路径段类型无效".into());
        }
        let b = self.rows[i + 1].point;
        let a = &mut self.rows[i];
        if a.kind == kind {
            return Ok(());
        }
        let old = a.first;
        if kind == 2 {
            if a.kind == 1 {
                a.first = lerp(a.point, old, 2. / 3.);
                a.second = lerp(b, old, 2. / 3.);
            } else {
                a.first = lerp(a.point, b, 1. / 3.);
                a.second = lerp(a.point, b, 2. / 3.);
            }
        }
        if kind == 1 {
            a.first = if a.kind == 2 {
                lerp(a.first, a.second, 0.5)
            } else {
                lerp(a.point, b, 0.5)
            };
        }
        a.kind = kind;
        Ok(())
    }
    pub fn move_join(&mut self, i: usize, pos: [f64; 2]) -> Result<(), String> {
        if i + 1 >= self.count() || pos.iter().any(|v| !v.is_finite() || v.abs() > 131072.) {
            return Err("请选择有效的中间节点".into());
        }
        let mut next = self.clone();
        let old = next.rows[i + 1].point;
        let shift = |v: [f64; 2]| [0, 1].map(|j| v[j] + (pos[j] - old[j]));
        let left = &mut next.rows[i];
        if left.kind == 2 {
            left.second = shift(left.second)
        } else if left.kind == 1 {
            left.first = shift(left.first)
        }
        let right = &mut next.rows[i + 1];
        if matches!(right.kind, 1 | 2) {
            right.first = shift(right.first)
        }
        right.point = pos;
        *self = Self::open(&next.encode())?;
        Ok(())
    }
    pub fn handles(
        &mut self,
        i: usize,
        left: [f64; 2],
        right: [f64; 2],
        linked: bool,
    ) -> Result<(), String> {
        if i >= self.count() {
            return Err("无效路径段".into());
        }
        let mut next = self.clone();
        let k = &mut next.rows[i];
        let changed = [k.first != left, k.second != right];
        if k.kind != 3 {
            k.first = left;
        }
        if k.kind == 2 {
            k.second = right;
        }
        if self.rows[i].kind == 2 {
            let reflect = |p: [f64; 2], v: [f64; 2]| [0, 1].map(|j| 2. * p[j] - v[j]);
            if changed[0] && i > 0 && self.rows[i - 1].kind == 2 && (linked || self.rows[i].smooth)
            {
                next.rows[i - 1].second = reflect(self.rows[i].point, left);
                next.rows[i].smooth = true;
            }
            if changed[1]
                && i + 1 < self.count()
                && self.rows[i + 1].kind == 2
                && (linked || self.rows[i + 1].smooth)
            {
                next.rows[i + 1].first = reflect(self.rows[i + 1].point, right);
                next.rows[i + 1].smooth = true;
            }
        }
        *self = Self::open(&next.encode())?;
        Ok(())
    }
}
#[cfg(test)]
mod segment_tests {
    use super::*;
    #[test]
    fn subdivide_link_and_convert() {
        let mut path = Segments::open("2,0,0,0,80,80,80,0,2,80,0,1,2,3,4,1").unwrap();
        let before = path.clone();
        path.split(0).unwrap();
        assert_eq!(path.knots()[1].point, [40., 60.]);
        for n in 0..=20 {
            let t = n as f64 / 20.;
            let a = sample_path(before.knots(), t).unwrap();
            let b = sample_path(path.knots(), t).unwrap();
            for i in 0..2 {
                assert!((a[i] - b[i]).abs() < 1e-9);
            }
        }
        path.break_join(0).unwrap();
        path.handles(0, [0., 40.], [5., 40.], false).unwrap();
        assert_ne!(path.knots()[1].first, [75., 80.]);
        path.smooth_join(0).unwrap();
        assert_eq!(path.knots()[1].first, [75., 80.]);
        assert!(path.smooth_join(1).is_err());
        path.handles(0, [0., 40.], [10., 50.], false).unwrap();
        assert_eq!(path.knots()[1].first, [70., 70.]);
        path.move_join(0, [40., 62.]).unwrap();
        assert_eq!(path.knots()[0].second, [10., 52.]);
        assert_eq!(path.knots()[1].first, [70., 72.]);
        assert!(path.remove_join(1).is_err());
        path.set_kind(1, 3).unwrap();
        path.set_kind(0, 1).unwrap();
        let restored = Segments::open(&path.encode()).unwrap();
        assert_eq!(restored.knots(), path.knots());
        path.remove_join(0).unwrap();
        assert_eq!(path.count(), 1);
        assert_eq!(path.knots()[1], before.knots()[1]);
    }
}
/// Evaluate an individual span, duplicating the endpoints of a contiguous
/// Catmull-Rom run. Coordinates at a change of curve type are shared.
pub fn sample_span(knots: &[PathKnot], i: usize, t: f64) -> Option<[f64; 2]> {
    let a = knots.get(i)?;
    let b = knots.get(i + 1)?;
    let t = t.clamp(0., 1.);
    let u = 1. - t;
    let prev = if i > 0 && knots[i - 1].kind == 0 {
        knots[i - 1].point
    } else {
        a.point
    };
    let next = if b.kind == 0 {
        knots.get(i + 2).unwrap_or(b).point
    } else {
        b.point
    };
    Some([0, 1].map(|j| {
        let x = a.point[j];
        let y = b.point[j];
        match a.kind {
            0 => {
                x + 0.5
                    * t
                    * ((y - prev[j])
                        + t * ((2. * prev[j] - 5. * x + 4. * y - next[j])
                            + t * (3. * (x - y) + next[j] - prev[j])))
            }
            1 => u * u * x + 2. * t * u * a.first[j] + t * t * y,
            2 => {
                u * u * u * x
                    + 3. * u * u * t * a.first[j]
                    + 3. * u * t * t * a.second[j]
                    + t * t * t * y
            }
            _ => u * x + t * y,
        }
    }))
}
/// GPath weights runs by chord length and splits a spline run uniformly in time.
pub fn sample_path(knots: &[PathKnot], t: f64) -> Option<[f64; 2]> {
    let last = knots.last()?;
    if t >= 1. {
        return Some(last.point);
    }
    if t <= 0. {
        return Some(knots[0].point);
    }
    let chord = |pair: &[PathKnot]| {
        (pair[1].point[0] - pair[0].point[0]).hypot(pair[1].point[1] - pair[0].point[1])
    };
    let total = knots.windows(2).map(chord).sum::<f64>();
    let mut remaining = t * total;
    let mut i = 0;
    while i + 1 < knots.len() {
        let mut end = i + 1;
        if knots[i].kind == 0 {
            while end + 1 < knots.len() && knots[end].kind == 0 {
                end += 1;
            }
        }
        let weight = knots[i..=end].windows(2).map(chord).sum::<f64>();
        if total == 0. || weight > 0. && remaining <= weight {
            let fraction = if total == 0. { t } else { remaining / weight };
            let pos = fraction * (end - i) as f64;
            let index = (pos.floor() as usize).min(end - i - 1);
            return sample_span(knots, i + index, pos - index as f64);
        }
        remaining -= weight;
        i = end;
    }
    Some(last.point)
}
#[cfg(test)]
#[test]
fn spline_run_uses_uniform_intervals_and_preserves_boundaries() {
    let raw = "0,0,0,0,0,0,0,0,0,10,0,0,0,0,0,0,3,40,0,0,0,0,0,0,3,80,0,0,0,0,0,0";
    let s = Segments::open(raw).unwrap();
    assert_eq!(sample_path(s.knots(), 0.25), Some([10., 0.]));
    assert_eq!(sample_path(s.knots(), 0.5), Some([40., 0.]));
    assert_eq!(sample_path(s.knots(), 0.75), Some([60., 0.]));
    assert_eq!(sample_span(s.knots(), 0, 0.5), Some([3.125, 0.]));
    assert_eq!(sample_path(s.knots(), 1.), Some([80., 0.]));
}
