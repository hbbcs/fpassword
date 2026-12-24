//! 密码生成器与强度评估
use rand::Rng;

/// 生成器选项
#[derive(Clone, Debug)]
pub struct GenOptions {
    pub length: usize,
    pub use_lower: bool,
    pub use_upper: bool,
    pub use_digits: bool,
    pub use_symbols: bool,
}

impl Default for GenOptions {
    fn default() -> Self {
        Self {
            length: 16,
            use_lower: true,
            use_upper: true,
            use_digits: true,
            use_symbols: true,
        }
    }
}

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.?/";

impl GenOptions {
    /// 生成随机密码
    pub fn generate(&self) -> String {
        let mut charset = String::new();
        if self.use_lower { charset.push_str(LOWER); }
        if self.use_upper { charset.push_str(UPPER); }
        if self.use_digits { charset.push_str(DIGITS); }
        if self.use_symbols { charset.push_str(SYMBOLS); }
        if charset.is_empty() {
            charset.push_str(LOWER);
        }
        let chars: Vec<char> = charset.chars().collect();
        let mut rng = rand::thread_rng();
        let len = self.length.max(1);
        (0..len).map(|_| chars[rng.gen_range(0..chars.len())]).collect()
    }
}

/// 评估密码强度，返回 (等级 0..=4, 描述)
pub fn strength(password: &str) -> (u8, &'static str) {
    let len = password.chars().count();
    let mut score = 0u8;
    if len >= 8 { score += 1; }
    if len >= 12 { score += 1; }
    if len >= 16 { score += 1; }
    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_sym = password.chars().any(|c| !c.is_ascii_alphanumeric());
    let variety = [has_lower, has_upper, has_digit, has_sym]
        .iter()
        .filter(|x| **x)
        .count();
    if variety >= 3 { score += 1; }
    let level = score.min(4);
    let desc = match level {
        0 => "很弱",
        1 => "弱",
        2 => "中等",
        3 => "强",
        _ => "很强",
    };
    (level, desc)
}