//! the-finals-cheat-menu weights table (build kb7k-d28ace).

pub const BUILD: &str = "kb7k-d28ace";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 6),
    ("misc", 8),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// ddz3-455e
