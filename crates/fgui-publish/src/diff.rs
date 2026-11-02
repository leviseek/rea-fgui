//! 字节级对照：把两个 `*_fui.bytes` 的差异切成"连续差异段"，并归因到
//! 解码器记录的结构条目（`items[73] component ah2b83 ...`）。

use crate::decode::Package;

#[derive(Debug)]
pub struct Run {
    /// 期望文件里的起点
    pub start: usize,
    /// 期望文件里的终点（不含）
    pub end_exp: usize,
    /// 实际文件里的终点（不含）；长度不同时与 `end_exp` 不等
    pub end_act: usize,
}

#[derive(Debug)]
pub struct ByteDiff {
    pub expected_len: usize,
    pub actual_len: usize,
    /// 前缀一致的长度（从 0 开始就不同则为 0）
    pub common_prefix: usize,
    pub common_suffix: usize,
    /// 相同长度的前缀内逐字节一致的个数（长度不同时无意义，等于 common_prefix）
    pub same_len_matches: usize,
    pub runs: Vec<Run>,
    /// 长度相同且完全一致
    pub identical: bool,
}

impl ByteDiff {
    /// 一致率（按字节）：相同长度时 = 1 - 差异字节数 / 长度。
    pub fn ratio(&self) -> f64 {
        if self.expected_len == 0 {
            return 1.0;
        }
        if self.expected_len == self.actual_len {
            let diff_bytes: usize = self.runs.iter().map(|r| r.end_exp - r.start).sum();
            1.0 - diff_bytes as f64 / self.expected_len as f64
        } else {
            self.common_prefix as f64 / self.expected_len.max(self.actual_len) as f64
        }
    }
}

pub fn diff(expected: &[u8], actual: &[u8]) -> ByteDiff {
    let n = expected.len().min(actual.len());
    let mut common_prefix = 0;
    while common_prefix < n && expected[common_prefix] == actual[common_prefix] {
        common_prefix += 1;
    }
    let mut common_suffix = 0;
    while common_suffix < n - common_prefix
        && expected[expected.len() - 1 - common_suffix] == actual[actual.len() - 1 - common_suffix]
    {
        common_suffix += 1;
    }
    let identical = expected.len() == actual.len() && common_prefix == expected.len();
    let mut runs = Vec::new();
    if !identical {
        if expected.len() == actual.len() {
            // 等长：逐字节切成差异段
            let mut i = common_prefix;
            let end = expected.len() - common_suffix;
            while i < end {
                if expected[i] != actual[i] {
                    let start = i;
                    while i < end && expected[i] != actual[i] {
                        i += 1;
                    }
                    runs.push(Run {
                        start,
                        end_exp: i,
                        end_act: i,
                    });
                } else {
                    i += 1;
                }
            }
        } else {
            runs.push(Run {
                start: common_prefix,
                end_exp: expected.len() - common_suffix,
                end_act: actual.len() - common_suffix,
            });
        }
    }
    ByteDiff {
        expected_len: expected.len(),
        actual_len: actual.len(),
        common_prefix,
        common_suffix,
        same_len_matches: if expected.len() == actual.len() {
            expected.len() - runs.iter().map(|r| r.end_exp - r.start).sum::<usize>()
        } else {
            common_prefix
        },
        runs,
        identical,
    }
}

fn hexbytes(d: &[u8], limit: usize) -> String {
    let mut s = String::new();
    for (i, b) in d.iter().take(limit).enumerate() {
        if i > 0 && i % 16 == 0 {
            s.push_str(" … ");
        }
        s.push_str(&format!("{b:02x}"));
    }
    if d.len() > limit {
        s.push('…');
    }
    s
}

/// 生成人读报告。`pkg` 是**期望文件**的模型，用来把差异段归因到字段。
pub fn report(d: &ByteDiff, pkg: Option<&Package>, max_runs: usize) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "期望 {} 字节，实际 {} 字节；一致率 {:.4}%\n",
        d.expected_len,
        d.actual_len,
        d.ratio() * 100.0
    ));
    if d.identical {
        out.push_str("结果：完全一致（0 字节差异）\n");
        return out;
    }
    if d.expected_len != d.actual_len {
        out.push_str(&format!(
            "长度不同：期望 {} vs 实际 {}；公共前缀 {}，公共后缀 {}\n",
            d.expected_len, d.actual_len, d.common_prefix, d.common_suffix
        ));
    } else {
        out.push_str(&format!(
            "差异段 {} 个，差异字节 {}，一致字节 {}\n",
            d.runs.len(),
            d.expected_len - d.same_len_matches,
            d.same_len_matches
        ));
    }
    for (i, r) in d.runs.iter().take(max_runs).enumerate() {
        let len = r.end_exp - r.start;
        let label = pkg
            .and_then(|p| p.mark_at(r.start))
            .map(|m| m.label.clone())
            .unwrap_or_else(|| "?".into());
        out.push_str(&format!("  #{i} @{} 长 {len} → {label}\n", r.start));
    }
    if d.runs.len() > max_runs {
        out.push_str(&format!("  … 另有 {} 段\n", d.runs.len() - max_runs));
    }
    out
}

/// 打印某段差异的十六进制细节（期望 vs 实际）。
pub fn detail(d: &ByteDiff, expected: &[u8], actual: &[u8], run: usize, limit: usize) -> String {
    let Some(r) = d.runs.get(run) else {
        return format!("没有第 {run} 段差异");
    };
    let e = &expected[r.start..r.end_exp.min(expected.len())];
    let a = &actual[r.start..r.end_act.min(actual.len())];
    format!(
        "@{} 长 {}（实际 {}）\n  期望 {}\n  实际 {}",
        r.start,
        e.len(),
        a.len(),
        hexbytes(e, limit),
        hexbytes(a, limit)
    )
}
