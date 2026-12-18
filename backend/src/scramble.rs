//! 打乱模块：生成合法打乱公式，并按公式模拟魔方状态输出贴纸颜色数组。

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// 支持的魔方规格。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CubeKind {
    Three, // 3x3
    Two,   // 2x2
}

impl CubeKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "3x3" => Some(Self::Three),
            "2x2" => Some(Self::Two),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Three => "3x3",
            Self::Two => "2x2",
        }
    }

    /// 每面边长（贴纸数/行）。
    pub fn size(self) -> usize {
        match self {
            Self::Three => 3,
            Self::Two => 2,
        }
    }

    /// 生成步数：3x3 取 18~22 中建议值 20，2x2 取 9~11 中建议值 11。
    pub fn scramble_len(self) -> usize {
        match self {
            Self::Three => 20,
            Self::Two => 11,
        }
    }

    /// 合法步数区间（用于校验）。
    pub fn len_range(self) -> (usize, usize) {
        match self {
            Self::Three => (18, 22),
            Self::Two => (9, 11),
        }
    }
}

/// 六个面在数组中的固定顺序：U R F D L B。
pub const FACE_LETTERS: [char; 6] = ['U', 'R', 'F', 'D', 'L', 'B'];
/// 初始（复原）状态的颜色，与面顺序一致：U 白、R 红、F 绿、D 黄、L 橙、B 蓝。
const FACE_COLORS: [&str; 6] = ["W", "R", "G", "Y", "O", "B"];

/// 各面外法线与观察方向（u 朝上、r 朝右），用于把 3D 贴纸映射到展开图槽位。
const FACE_NORMALS: [[i32; 3]; 6] = [
    [0, 1, 0],  // U
    [1, 0, 0],  // R
    [0, 0, 1],  // F
    [0, -1, 0], // D
    [-1, 0, 0], // L
    [0, 0, -1], // B
];
const FACE_UP: [[i32; 3]; 6] = [
    [0, 0, -1], // U：背面在上
    [0, 1, 0],  // R
    [0, 1, 0],  // F
    [0, 0, 1],  // D：正面在上
    [0, 1, 0],  // L
    [0, 1, 0],  // B
];
const FACE_RIGHT: [[i32; 3]; 6] = [
    [1, 0, 0],  // U
    [0, 0, -1], // R
    [1, 0, 0],  // F
    [1, 0, 0],  // D
    [0, 0, 1],  // L
    [-1, 0, 0], // B
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    Cw,    // 90°
    Half,  // 180°
    Prime, // -90°
}

impl Turn {
    fn suffix(self) -> &'static str {
        match self {
            Turn::Cw => "",
            Turn::Half => "2",
            Turn::Prime => "'",
        }
    }

    /// 顺时针四分之一转的次数。
    fn quarters(self) -> usize {
        match self {
            Turn::Cw => 1,
            Turn::Half => 2,
            Turn::Prime => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Move {
    face: usize,
    turn: Turn,
}

impl Move {
    fn notation(self) -> String {
        format!("{}{}", FACE_LETTERS[self.face], self.turn.suffix())
    }
}

fn face_index(c: char) -> Option<usize> {
    FACE_LETTERS.iter().position(|&f| f == c)
}

fn parse_move(token: &str) -> Result<Move, String> {
    let mut chars = token.chars();
    let face_char = chars.next().ok_or_else(|| format!("空步骤: {token:?}"))?;
    let face = face_index(face_char).ok_or_else(|| format!("非法步骤: {token}"))?;
    let turn = match chars.next() {
        None => Turn::Cw,
        Some('\'') => Turn::Prime,
        Some('2') => Turn::Half,
        Some(other) => return Err(format!("非法后缀 {other:?}: {token}")),
    };
    if chars.next().is_some() {
        return Err(format!("非法步骤: {token}"));
    }
    Ok(Move { face, turn })
}

fn parse_scramble(scramble: &str, kind: CubeKind) -> Result<Vec<Move>, String> {
    let tokens: Vec<&str> = scramble.split_whitespace().collect();
    let (min, max) = kind.len_range();
    if tokens.len() < min || tokens.len() > max {
        return Err(format!(
            "{} 打乱步数应在 {}~{} 之间，当前 {} 步",
            kind.as_str(),
            min,
            max,
            tokens.len()
        ));
    }
    let mut moves = Vec::with_capacity(tokens.len());
    for token in tokens {
        moves.push(parse_move(token)?);
    }
    Ok(moves)
}

/// 校验打乱公式是否合法：
/// 1. 只使用 `R L U D F B` 及 `'`、`2` 变体（即以面转动表示，不含整体转体）；
/// 2. 步数落在该规格的合法区间（3x3: 18~22，2x2: 9~11）；
/// 3. 相邻两步不能是同一面或同一对相对面（U/D、R/L、F/B 同轴），因此也不会出现同面重复或两步抵消。
pub fn validate(scramble: &str, kind: CubeKind) -> Result<(), String> {
    let moves = parse_scramble(scramble, kind)?;
    for pair in moves.windows(2) {
        // 面编号 mod 3 相同的两步落在同一转动轴上：同面或相对面。
        if pair[0].face % 3 == pair[1].face % 3 {
            return Err(format!(
                "相邻步骤冲突: {} 与 {} 是同一面或相对面",
                pair[0].notation(),
                pair[1].notation()
            ));
        }
    }
    Ok(())
}

/// 生成一条经合法性校验的随机打乱公式（空格分隔的标准记号）。
pub fn generate(kind: CubeKind) -> Result<String, String> {
    let len = kind.scramble_len();
    let mut rng = SmallRng::new();
    let mut moves: Vec<Move> = Vec::with_capacity(len);
    let mut last_face: Option<usize> = None;
    while moves.len() < len {
        let face = rng.below(6);
        if let Some(prev) = last_face {
            if prev % 3 == face % 3 {
                continue;
            }
        }
        let turn = match rng.below(3) {
            0 => Turn::Cw,
            1 => Turn::Prime,
            _ => Turn::Half,
        };
        moves.push(Move { face, turn });
        last_face = Some(face);
    }
    let notation = moves
        .iter()
        .map(|m| m.notation())
        .collect::<Vec<_>>()
        .join(" ");
    validate(&notation, kind)?;
    Ok(notation)
}

/// 按打乱公式模拟魔方，返回贴纸颜色数组。
/// 顺序为 U R F D L B 六个面依次展开，每面按行主序（自上而下、自左而右）排列：3x3 共 54 个，2x2 共 24 个。
pub fn simulate(kind: CubeKind, scramble: &str) -> Result<Vec<&'static str>, String> {
    let moves = parse_scramble(scramble, kind)?;
    Ok(simulate_moves(kind, &moves))
}

fn simulate_moves(kind: CubeKind, moves: &[Move]) -> Vec<&'static str> {
    let n = kind.size() as i32;
    let k = n - 1; // 坐标范围 -(n-1)..=(n-1)，层坐标为 ±k 或 0（3x3）/ ±1（2x2）
    let mut stickers: Vec<Sticker> = Vec::with_capacity((n * n * 6) as usize);
    // 展开图槽位（面顺序 × 行主序）对应的规范 (位置, 法线)。
    let mut slots: Vec<([i32; 3], [i32; 3])> = Vec::with_capacity((n * n * 6) as usize);
    for face in 0..6 {
        let normal = FACE_NORMALS[face];
        let up = FACE_UP[face];
        let right = FACE_RIGHT[face];
        for row in 0..n {
            for col in 0..n {
                let up_off = k - 2 * row;
                let right_off = 2 * col - k;
                let pos = [
                    normal[0] * k + up[0] * up_off + right[0] * right_off,
                    normal[1] * k + up[1] * up_off + right[1] * right_off,
                    normal[2] * k + up[2] * up_off + right[2] * right_off,
                ];
                stickers.push(Sticker {
                    pos,
                    normal,
                    color: FACE_COLORS[face],
                });
                slots.push((pos, normal));
            }
        }
    }

    for mv in moves {
        let axis = FACE_NORMALS[mv.face];
        // 该面所在层：位置在外法线方向上的投影等于 k。
        // 从面外侧看顺时针 = 绕外法线旋转 -90°，即每次做一次“顺时针四分之一转”。
        for sticker in stickers.iter_mut() {
            if dot(sticker.pos, axis) == k {
                for _ in 0..mv.turn.quarters() {
                    sticker.pos = rot_cw(sticker.pos, axis);
                    sticker.normal = rot_cw(sticker.normal, axis);
                }
            }
        }
    }

    // 把每个贴纸的颜色写回它当前占据的槽位。
    let mut slot_index: std::collections::HashMap<([i32; 3], [i32; 3]), usize> =
        std::collections::HashMap::with_capacity(slots.len());
    for (idx, key) in slots.iter().enumerate() {
        slot_index.insert(*key, idx);
    }
    let mut state = vec![""; stickers.len()];
    for sticker in &stickers {
        let idx = slot_index[&(sticker.pos, sticker.normal)];
        state[idx] = sticker.color;
    }
    state
}

#[derive(Clone, Copy)]
struct Sticker {
    pos: [i32; 3],
    normal: [i32; 3],
    color: &'static str,
}

fn dot(a: [i32; 3], b: [i32; 3]) -> i32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// 绕轴 axis 顺时针四分之一转（从 axis 正方向外侧看）：v' = -(axis × v) + axis * (axis · v)。
fn rot_cw(v: [i32; 3], axis: [i32; 3]) -> [i32; 3] {
    let c = cross(axis, v);
    let d = dot(axis, v);
    [-c[0] + axis[0] * d, -c[1] + axis[1] * d, -c[2] + axis[2] * d]
}

/// 轻量随机源：xorshift64*，种子取自系统时间与进程内计数，足够打乱使用。
struct SmallRng {
    state: u64,
}

impl SmallRng {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let bump = COUNTER
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut seed = nanos ^ bump ^ 0xA076_1D64_78BD_642F;
        if seed == 0 {
            seed = 0x2545_F491_4F6C_DD1D;
        }
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn below(&mut self, n: u64) -> usize {
        (self.next_u64() % n) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_solved(state: &[&str], kind: CubeKind) -> bool {
        let area = kind.size() * kind.size();
        state
            .chunks(area)
            .enumerate()
            .all(|(face, chunk)| chunk.iter().all(|&c| c == FACE_COLORS[face]))
    }

    fn moves_from(text: &str) -> Vec<Move> {
        text.split_whitespace()
            .map(|t| parse_move(t).expect("合法步骤"))
            .collect()
    }

    #[test]
    fn solved_state_colors_and_order() {
        for kind in [CubeKind::Three, CubeKind::Two] {
            let state = simulate_moves(kind, &[]);
            let area = kind.size() * kind.size();
            assert_eq!(state.len(), area * 6);
            assert!(is_solved(&state, kind));
            // U R F D L B 顺序：第一面全 W，第二面全 R，第五面全 O，第六面全 B
            assert_eq!(state[0], "W");
            assert_eq!(state[area], "R");
            assert_eq!(state[area * 4], "O");
            assert_eq!(state[area * 5], "B");
        }
    }

    #[test]
    fn four_turns_restore_cube() {
        for kind in [CubeKind::Three, CubeKind::Two] {
            for m in "U U U U|R2 R2|F' F' F' F'|D D2 D".split('|') {
                let state = simulate_moves(kind, &moves_from(m));
                assert!(is_solved(&state, kind), "{m} on {:?}", kind);
            }
        }
    }

    #[test]
    fn inverse_moves_cancel() {
        let seq = moves_from("R U R' U' F2 L' B");
        let mut full = seq.clone();
        full.extend(
            seq.iter().rev().map(|m| Move {
                face: m.face,
                turn: match m.turn {
                    Turn::Cw => Turn::Prime,
                    Turn::Prime => Turn::Cw,
                    Turn::Half => Turn::Half,
                },
            }),
        );
        let state = simulate_moves(CubeKind::Three, &full);
        assert!(is_solved(&state, CubeKind::Three));
    }

    #[test]
    fn sexy_move_order_is_six() {
        let mut full = Vec::new();
        for _ in 0..6 {
            full.extend(moves_from("R U R' U'"));
        }
        let state = simulate_moves(CubeKind::Three, &full);
        assert!(is_solved(&state, CubeKind::Three));

        let mut five = Vec::new();
        for _ in 0..5 {
            five.extend(moves_from("R U R' U'"));
        }
        let state = simulate_moves(CubeKind::Three, &five);
        assert!(!is_solved(&state, CubeKind::Three));
    }

    #[test]
    fn ru_order_divides_105() {
        let mut full = Vec::new();
        for _ in 0..105 {
            full.extend(moves_from("R U"));
        }
        let state = simulate_moves(CubeKind::Three, &full);
        assert!(is_solved(&state, CubeKind::Three));
    }

    #[test]
    fn single_moves_keep_color_counts() {
        let mut full = moves_from("R U F' L2 D B' R2 U'");
        full.extend(moves_from(""));
        for kind in [CubeKind::Three, CubeKind::Two] {
            let state = simulate_moves(kind, &full);
            let area = kind.size() * kind.size();
            for color in FACE_COLORS {
                assert_eq!(state.iter().filter(|&&c| c == color).count(), area);
            }
            // 中心块（3x3）不应移动：U/R/F/D/L/B 的中心贴纸仍是本面颜色
            if kind == CubeKind::Three {
                for face in 0..6 {
                    assert_eq!(state[face * 9 + 4], FACE_COLORS[face]);
                }
            }
        }
    }

    #[test]
    fn r_move_known_mapping() {
        // 标准记号下 R（从右侧看顺时针）：F 右列 → U 右列，D 右列 → F 右列，
        // B 左列（反向）→ D 右列，U 右列（反向）→ B 左列。
        let state = simulate_moves(CubeKind::Three, &moves_from("R"));
        assert!(!is_solved(&state, CubeKind::Three));
        // U 面右列（下标 2,5,8）变为 F 的颜色 G
        assert_eq!(state[2], "G");
        assert_eq!(state[5], "G");
        assert_eq!(state[8], "G");
        // F 面右列（下标 20,23,26）变为 D 的颜色 Y
        assert_eq!(state[20], "Y");
        assert_eq!(state[23], "Y");
        assert_eq!(state[26], "Y");
        // D 面右上（下标 29，D 面第 0 行第 2 列）变为 B 的颜色 B
        assert_eq!(state[29], "B");
        // B 面左下（下标 51，B 面第 2 行第 0 列）变为 U 的颜色 W
        assert_eq!(state[51], "W");
        // B 面左上（下标 45）同样来自 U 右列，变为 W；B 面右上（下标 47）不受影响
        assert_eq!(state[45], "W");
        assert_eq!(state[47], "B");
        // 未受影响的位置保持原色
        assert_eq!(state[0], "W");
        assert_eq!(state[9], "R");
        assert_eq!(state[27], "Y");
    }

    #[test]
    fn generated_scrambles_are_legal() {
        for kind in [CubeKind::Three, CubeKind::Two] {
            let expected_len = kind.scramble_len();
            for _ in 0..300 {
                let s = generate(kind).expect("生成成功");
                assert_eq!(s.split_whitespace().count(), expected_len);
                assert_eq!(validate(&s, kind), Ok(()));
                let state = simulate(kind, &s).expect("模拟成功");
                let area = kind.size() * kind.size();
                assert_eq!(state.len(), area * 6);
                for color in FACE_COLORS {
                    assert_eq!(state.iter().filter(|&&c| c == color).count(), area);
                }
            }
        }
    }

    #[test]
    fn validator_rejects_illegal_scrambles() {
        // 同面相邻
        assert!(validate("R R U F U F U F U F U F U F U F U F U R", CubeKind::Three).is_err());
        // 相对面相邻
        assert!(validate("R L U F U F U F U F U F U F U F U F U F", CubeKind::Three).is_err());
        // 非法字符 / 转体
        assert!(validate("x U R U F U F U F U F U F U F U F U F U F", CubeKind::Three).is_err());
        assert!(validate("R3 U F U F U F U F U F U F U F U F U F U", CubeKind::Three).is_err());
        // 步数越界
        assert!(validate("R U F", CubeKind::Three).is_err());
        assert!(validate("R U F R U F R U F R U R", CubeKind::Two).is_err());
        // 合法样例
        assert_eq!(
            validate("R U F' D L2 B R2 U' F D' L B2 U R' F2 D L' U' B", CubeKind::Three),
            Ok(())
        );
    }
}
