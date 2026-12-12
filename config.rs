//! the-finals-cheat-menu weights table (build kb7k-d28ace).

pub const BUILD: &str = "kb7k-d28ace";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 2),
    ("misc", 9),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// z5ms-a1d6
