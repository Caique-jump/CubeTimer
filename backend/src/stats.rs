//! 统计模块：最佳成绩、ao5、ao12、ao50、ao100、总次数与最近成绩序列。

use crate::store::Solve;
use serde::Serialize;

/// 折线图最多返回的最近成绩条数。
pub const RECENT_LIMIT: usize = 30;

#[derive(Debug, Serialize, PartialEq)]
pub struct Stats {
    pub best_ms: Option<u64>,
    pub ao5: Option<u64>,
    pub ao12: Option<u64>,
    pub ao50: Option<u64>,
    pub ao100: Option<u64>,
    pub count: usize,
    /// 最近成绩（按时间正序，最旧 → 最新），最多 RECENT_LIMIT 条。
    pub recent: Vec<u64>,
}

/// 对已按该规格过滤、时间正序排列的成绩计算统计。
pub fn compute(solves: &[Solve]) -> Stats {
    let times: Vec<u64> = solves.iter().map(|s| s.time_ms).collect();
    let recent: Vec<u64> = times
        .iter()
        .rev()
        .take(RECENT_LIMIT)
        .rev()
        .copied()
        .collect();
    Stats {
        best_ms: times.iter().min().copied(),
        ao5: average_of_last(&times, 5),
        ao12: average_of_last(&times, 12),
        ao50: average_of_last(&times, 50),
        ao100: average_of_last(&times, 100),
        count: times.len(),
        recent,
    }
}

/// 取最近 n 次成绩，去掉 1 个最好和 1 个最差后求平均（四舍五入到毫秒）；不足 n 次返回 None。
pub fn average_of_last(times: &[u64], n: usize) -> Option<u64> {
    if n < 3 || times.len() < n {
        return None;
    }
    let mut window: Vec<u64> = times[times.len() - n..].to_vec();
    window.sort_unstable();
    let sum: u64 = window[1..n - 1].iter().sum();
    let avg = (sum as f64) / ((n - 2) as f64);
    Some(avg.round() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solves_with(times: &[u64]) -> Vec<Solve> {
        times
            .iter()
            .enumerate()
            .map(|(i, &t)| Solve {
                id: i as u64 + 1,
                cube: "3x3".to_string(),
                time_ms: t,
                scramble: String::new(),
                created_at: i as u64,
            })
            .collect()
    }

    #[test]
    fn ao5_drops_best_and_worst() {
        // 去掉 9000（最好）和 13000（最差）→ (10000 + 11000 + 12000) / 3 = 11000
        assert_eq!(average_of_last(&[10000, 12000, 11000, 13000, 9000], 5), Some(11000));
    }

    #[test]
    fn ao5_rounding() {
        // 去掉 100 与 500 → (200 + 201 + 202) / 3 = 201
        assert_eq!(average_of_last(&[100, 200, 201, 202, 500], 5), Some(201));
        // 去掉 100 与 500 → (200 + 200 + 201) / 3 = 200.33 → 200
        assert_eq!(average_of_last(&[100, 200, 200, 201, 500], 5), Some(200));
        // 去掉 100 与 500 → (200 + 200 + 202) / 3 = 200.67 → 201
        assert_eq!(average_of_last(&[100, 200, 200, 202, 500], 5), Some(201));
    }

    #[test]
    fn needs_enough_solves() {
        assert_eq!(average_of_last(&[1000, 2000, 3000, 4000], 5), None);
        assert_eq!(average_of_last(&[], 5), None);
    }

    #[test]
    fn ao12_uses_last_twelve_only() {
        // 先放两条很早的大成绩，不计入最近 12 次；最近 12 次为 1000..12000
        let mut times = vec![99_000, 99_000];
        times.extend([1000u64, 2000, 3000, 4000, 5000, 6000, 7000, 8000, 9000, 10000, 11000, 12000]);
        let s = compute(&solves_with(&times));
        // 最近 12 次去掉 1000 与 12000 → 2000..11000 共 10 项，平均 6500
        assert_eq!(s.ao12, Some(6500));
        // ao5 取最近 5 次 8000..12000 → 去掉 8000 与 12000 → 9000,10000,11000 平均 10000
        assert_eq!(s.ao5, Some(10000));
        assert_eq!(s.best_ms, Some(1000));
        assert_eq!(s.count, 14);
        assert_eq!(s.recent.len(), 14);
        assert_eq!(s.recent[0], 99_000);
        assert_eq!(s.recent[13], 12000);
    }

    #[test]
    fn ao50_and_ao100_need_enough_solves() {
        // 49 条时都不足
        let times: Vec<u64> = (1..=49).map(|i| i * 100).collect();
        let s = compute(&solves_with(&times));
        assert_eq!(s.ao50, None);
        assert_eq!(s.ao100, None);

        // 第 50 条后 ao50 可用：100..5000 去掉 100 和 5000，平均 2550
        let mut times50 = times.clone();
        times50.push(5000);
        let s = compute(&solves_with(&times50));
        assert_eq!(s.ao50, Some(2550));
        assert_eq!(s.ao100, None);

        // 100 条时：ao50 取最近 50 条（5100..10000）→ 7550；ao100 取全部 → 5050
        let times100: Vec<u64> = (1..=100).map(|i| i * 100).collect();
        let s = compute(&solves_with(&times100));
        assert_eq!(s.ao50, Some(7550));
        assert_eq!(s.ao100, Some(5050));
    }

    #[test]
    fn empty_stats() {
        let s = compute(&[]);
        assert_eq!(s.best_ms, None);
        assert_eq!(s.ao5, None);
        assert_eq!(s.ao12, None);
        assert_eq!(s.ao50, None);
        assert_eq!(s.ao100, None);
        assert_eq!(s.count, 0);
        assert!(s.recent.is_empty());
    }
}
