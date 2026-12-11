//! software-arc-raiders-2026 weights table (build 3q42-5babb2).

pub const BUILD: &str = "3q42-5babb2";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 1),
    ("misc", 2),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 55rt-dfe6
