use std::fs;
use std::io::Write;
use std::path::Path;

use encoding_rs::Encoding;

use crate::error::{AppError, AppResult};

/// Save content to a file using atomic write (temp file + rename).
///
/// The content is re-encoded from UTF-8 to the original encoding before saving.
pub fn save_file(path: &Path, content: &str, encoding_name: &str) -> AppResult<()> {
    let encoded_bytes = encode_from_utf8(content, encoding_name)?;

    // Write to a temporary file in the same directory, then atomically rename.
    let parent = path
        .parent()
        .ok_or_else(|| AppError::Other("Cannot determine parent directory".into()))?;

    // Create temp file in the same directory to ensure same filesystem for rename.
    let temp_path = parent.join(format!(".ue-save-{}.tmp", std::process::id()));

    // Write content to temp file.
    let mut temp_file = fs::File::create(&temp_path)?;
    temp_file.write_all(&encoded_bytes)?;
    temp_file.sync_all()?;
    drop(temp_file);

    // Atomic rename.
    fs::rename(&temp_path, path).inspect_err(|_| {
        // Clean up temp file on rename failure.
        let _ = fs::remove_file(&temp_path);
    })?;

    tracing::info!("Saved file: {}", path.display());
    Ok(())
}

/// Encode a UTF-8 string back to the target encoding.
fn encode_from_utf8(content: &str, encoding_name: &str) -> AppResult<Vec<u8>> {
    // If the target is UTF-8, just return the bytes directly.
    if encoding_name == "UTF-8" {
        return Ok(content.as_bytes().to_vec());
    }

    let encoding = Encoding::for_label(encoding_name.as_bytes())
        .ok_or_else(|| AppError::Encoding(format!("Unknown encoding: {encoding_name}")))?;

    let (encoded, _actual, had_errors) = encoding.encode(content);
    if had_errors {
        tracing::warn!("Encoding errors while saving as {encoding_name}");
    }

    Ok(encoded.into_owned())
}
