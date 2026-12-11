//! software-arc-raiders-2026 weights table (build 3q42-5babb2).

pub const BUILD: &str = "3q42-5babb2";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 7),
    ("misc", 7),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// yzak-043f
