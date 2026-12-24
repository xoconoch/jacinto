use std::fs;
use std::path::Path;

use anyhow::Result;
use jacinto::IgnoredLints;

/// Save the contents of a dictionary to a file.
/// Ensures that the path to the destination exists.
pub fn save_ignored_lints(path: impl AsRef<Path>, ignored_lints: &IgnoredLints) -> Result<()> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(ignored_lints)?;
    fs::write(path, json)?;
    Ok(())
}

/// Load ignored lints from a file on disk.
pub fn load_ignored_lints(path: impl AsRef<Path>) -> Result<IgnoredLints> {
    let text = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}
