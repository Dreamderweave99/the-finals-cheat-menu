//! the-finals-cheat-menu weights table (build kb7k-d28ace).

pub const BUILD: &str = "kb7k-d28ace";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 3),
    ("misc", 6),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// sq8b-0787
