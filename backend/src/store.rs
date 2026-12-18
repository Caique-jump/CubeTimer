//! 存储模块：把成绩持久化到本地 JSON 文件 `data/solves.json`。
//! 写入通过互斥锁串行化，并采用「先写临时文件、再重命名替换」避免并发或中断造成文件损坏。

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// 一条成绩记录。
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Solve {
    pub id: u64,
    /// 魔方类型："3x3" 或 "2x2"。
    pub cube: String,
    /// 用时（毫秒）。
    pub time_ms: u64,
    /// 本次打乱公式。
    pub scramble: String,
    /// 记录时间戳（Unix 毫秒）。
    pub created_at: u64,
}

struct State {
    solves: Vec<Solve>,
    next_id: u64,
}

pub struct Store {
    path: PathBuf,
    inner: Mutex<State>,
}

impl Store {
    /// 打开（或初始化）数据文件：文件不存在时自动创建并写入空数组。
    pub fn new(path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("创建数据目录失败 {}: {e}", parent.display()))?;
        }
        let solves: Vec<Solve> = if path.exists() {
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("读取数据文件失败 {}: {e}", path.display()))?;
            if text.trim().is_empty() {
                Vec::new()
            } else {
                serde_json::from_str(&text)
                    .map_err(|e| format!("数据文件格式损坏 {}: {e}", path.display()))?
            }
        } else {
            Vec::new()
        };
        let next_id = solves.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        let store = Self {
            path,
            inner: Mutex::new(State { solves, next_id }),
        };
        if !store.path.exists() {
            let state = store.inner.lock().map_err(|_| "存储锁异常".to_string())?;
            persist(&store.path, &state.solves)?;
        }
        Ok(store)
    }

    /// 列出成绩（按写入时间正序，最旧在前）。传入 cube 时只返回该规格。
    pub fn list(&self, cube: Option<&str>) -> Result<Vec<Solve>, String> {
        let state = self.inner.lock().map_err(|_| "存储锁异常".to_string())?;
        Ok(state
            .solves
            .iter()
            .filter(|s| cube.map_or(true, |c| s.cube == c))
            .cloned()
            .collect())
    }

    /// 追加一条成绩：先写盘成功，再更新内存，保证磁盘与内存一致。
    pub fn add(&self, cube: &str, time_ms: u64, scramble: &str) -> Result<Solve, String> {
        let mut state = self.inner.lock().map_err(|_| "存储锁异常".to_string())?;
        let solve = Solve {
            id: state.next_id,
            cube: cube.to_string(),
            time_ms,
            scramble: scramble.to_string(),
            created_at: now_ms(),
        };
        let mut next = state.solves.clone();
        next.push(solve.clone());
        persist(&self.path, &next)?;
        state.next_id += 1;
        state.solves = next;
        Ok(solve)
    }

    /// 按 id 删除单条成绩，返回是否存在该记录。
    pub fn delete(&self, id: u64) -> Result<bool, String> {
        let mut state = self.inner.lock().map_err(|_| "存储锁异常".to_string())?;
        if !state.solves.iter().any(|s| s.id == id) {
            return Ok(false);
        }
        let next: Vec<Solve> = state.solves.iter().filter(|s| s.id != id).cloned().collect();
        persist(&self.path, &next)?;
        state.solves = next;
        Ok(true)
    }

    /// 清空成绩：传入 cube 只清该规格，不传清空全部。返回删除条数。
    pub fn clear(&self, cube: Option<&str>) -> Result<usize, String> {
        let mut state = self.inner.lock().map_err(|_| "存储锁异常".to_string())?;
        let before = state.solves.len();
        let next: Vec<Solve> = state
            .solves
            .iter()
            .filter(|s| cube.map_or(false, |c| s.cube != c))
            .cloned()
            .collect();
        let removed = before - next.len();
        if removed > 0 {
            persist(&self.path, &next)?;
            state.solves = next;
        }
        Ok(removed)
    }
}

/// 原子写盘：写入同目录临时文件后重命名覆盖目标文件。
fn persist(path: &Path, solves: &[Solve]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(solves).map_err(|e| format!("序列化成绩失败: {e}"))?;
    let tmp = tmp_path(path);
    fs::write(&tmp, json).map_err(|e| format!("写入临时文件失败 {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path)
        .map_err(|e| format!("替换数据文件失败 {}: {e}", path.display()))?;
    Ok(())
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_else(|| "solves.json".into());
    name.push(".tmp");
    path.with_file_name(name)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
