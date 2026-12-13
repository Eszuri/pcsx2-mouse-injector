pub fn normalize(serial: &str) -> String {
    serial
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub fn region(serial: &str) -> &'static str {
    let norm = normalize(serial);
    match norm.get(..4) {
        Some("SLUS" | "SCUS") => "NTSC-U",
        Some("SLES" | "SCES") => "PAL",
        Some("SLPS" | "SCPS" | "SLPM" | "SCPM" | "SLAJ" | "SCAJ") => "NTSC-J",
        Some("SLKA" | "SCKA") => "NTSC-K",
        _ => "Unknown",
    }
}