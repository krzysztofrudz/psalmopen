pub const FILE_BYTES: usize = 8 * 1024 * 1024;
pub const TEXT_BYTES: usize = 128 * 1024;
pub const METADATA_BYTES: usize = 64 * 1024;
pub const TITLE_BYTES: usize = 640;
pub const ORDER_REFS: usize = 512;
pub const SLIDES: usize = 5_000;
pub const SONG_BYTES: usize = 8 * 1024 * 1024;
pub const QUEUE_BYTES: usize = 32 * 1024 * 1024;
pub const STAGING_BYTES: usize = 32 * 1024 * 1024;

pub fn title(value: &str) -> Result<&str, &'static str> {
    let value = value.trim();
    if value.is_empty() || value.len() > TITLE_BYTES || value.chars().count() > 160 {
        return Err("invalid-song-title");
    }
    Ok(value)
}

pub fn add(
    total: usize,
    amount: usize,
    max: usize,
    error: &'static str,
) -> Result<usize, &'static str> {
    total
        .checked_add(amount)
        .filter(|sum| *sum <= max)
        .ok_or(error)
}

pub fn copy(value: &str) -> Result<String, &'static str> {
    let mut result = String::new();
    result
        .try_reserve_exact(value.len())
        .map_err(|_| "Not enough memory")?;
    result.push_str(value);
    Ok(result)
}
