use std::path::Path;

use chardetng::EncodingDetector;
use encoding_rs::Encoding;
use memmap2::Mmap;

use crate::error::AppResult;

/// Result of loading and decoding a file.
pub struct LoadedDocument {
    /// UTF-8 text content.
    pub content: String,
    /// Detected encoding name (e.g. "UTF-8", "Shift_JIS").
    pub encoding: &'static str,
    /// Original file size in bytes.
    pub file_size: u64,
}

/// Load a file from disk using memory-mapping, detect its encoding, and decode to UTF-8.
///
/// The memory map is dropped immediately after reading — we only keep the decoded String.
pub fn load_file(path: &Path) -> AppResult<LoadedDocument> {
    let file = std::fs::File::open(path)?;
    let metadata = file.metadata()?;
    let file_size = metadata.len();

    // For empty files, skip mmap and return directly.
    if file_size == 0 {
        return Ok(LoadedDocument {
            content: String::new(),
            encoding: "UTF-8",
            file_size: 0,
        });
    }

    // SAFETY: We only read from the mmap and drop it before returning.
    let mmap = unsafe { Mmap::map(&file)? };
    let raw_bytes: &[u8] = &mmap;

    // Detect encoding using chardetng.
    let mut detector = EncodingDetector::new();
    detector.feed(raw_bytes, true);
    let detected_encoding = detector.guess(None, true);

    // Decode to UTF-8.
    let (content, encoding) = decode_to_utf8(raw_bytes, detected_encoding)?;

    // mmap is dropped here — file handle released.
    drop(mmap);

    Ok(LoadedDocument {
        content,
        encoding,
        file_size,
    })
}

/// Decode raw bytes to a UTF-8 String using the given encoding.
fn decode_to_utf8(bytes: &[u8], encoding: &'static Encoding) -> AppResult<(String, &'static str)> {
    let (decoded, actual_encoding, had_errors) = encoding.decode(bytes);

    if had_errors {
        tracing::warn!(
            "Encoding errors detected while decoding as {}",
            actual_encoding.name()
        );
    }

    // encoding_rs returns a Cow<str>. We convert to owned String.
    Ok((decoded.into_owned(), actual_encoding.name()))
}

/// Detect language from file extension.
pub fn detect_language(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
        .as_deref()
    {
        Some("json") => "json",
        Some("md" | "markdown") => "markdown",
        Some("yaml" | "yml") => "yaml",
        Some("toml") => "toml",
        Some("rs") => "rust",
        Some("js" | "mjs" | "cjs") => "javascript",
        Some("ts" | "mts" | "cts") => "typescript",
        Some("jsx") => "javascriptreact",
        Some("tsx") => "typescriptreact",
        Some("html" | "htm") => "html",
        Some("css") => "css",
        Some("scss") => "scss",
        Some("py") => "python",
        Some("go") => "go",
        Some("java") => "java",
        Some("c" | "h") => "c",
        Some("cpp" | "cc" | "cxx" | "hpp") => "cpp",
        Some("svelte") => "svelte",
        Some("xml") => "xml",
        Some("sql") => "sql",
        Some("sh" | "bash" | "zsh") => "shellscript",
        Some("txt") => "plaintext",
        _ => "plaintext",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn load_utf8_file() {
        let dir = tempdir();
        let file_path = dir.join("test.txt");
        std::fs::write(&file_path, "hello world").unwrap();

        let doc = load_file(&file_path).unwrap();
        assert_eq!(doc.content, "hello world");
        assert_eq!(doc.encoding, "UTF-8");
        assert_eq!(doc.file_size, 11);
    }

    #[test]
    fn load_empty_file() {
        let dir = tempdir();
        let file_path = dir.join("empty.txt");
        std::fs::write(&file_path, "").unwrap();

        let doc = load_file(&file_path).unwrap();
        assert_eq!(doc.content, "");
        assert_eq!(doc.encoding, "UTF-8");
        assert_eq!(doc.file_size, 0);
    }

    #[test]
    fn load_utf8_with_bom() {
        let dir = tempdir();
        let file_path = dir.join("bom.txt");
        let mut f = std::fs::File::create(&file_path).unwrap();
        // UTF-8 BOM + content
        f.write_all(&[0xEF, 0xBB, 0xBF]).unwrap();
        f.write_all(b"with bom").unwrap();
        drop(f);

        let doc = load_file(&file_path).unwrap();
        // encoding_rs strips BOM for UTF-8
        assert!(doc.content.contains("with bom"));
        assert_eq!(doc.encoding, "UTF-8");
    }

    #[test]
    fn load_multiline_file() {
        let dir = tempdir();
        let file_path = dir.join("multi.txt");
        std::fs::write(&file_path, "line1\nline2\nline3").unwrap();

        let doc = load_file(&file_path).unwrap();
        assert_eq!(doc.content, "line1\nline2\nline3");
        assert_eq!(doc.file_size, 17);
    }

    #[test]
    fn load_nonexistent_file() {
        let result = load_file(Path::new("/nonexistent/path/file.txt"));
        assert!(result.is_err());
    }

    #[test]
    fn detect_language_common_extensions() {
        assert_eq!(detect_language(Path::new("file.json")), "json");
        assert_eq!(detect_language(Path::new("file.md")), "markdown");
        assert_eq!(detect_language(Path::new("file.yaml")), "yaml");
        assert_eq!(detect_language(Path::new("file.yml")), "yaml");
        assert_eq!(detect_language(Path::new("file.toml")), "toml");
        assert_eq!(detect_language(Path::new("file.rs")), "rust");
        assert_eq!(detect_language(Path::new("file.js")), "javascript");
        assert_eq!(detect_language(Path::new("file.ts")), "typescript");
        assert_eq!(detect_language(Path::new("file.tsx")), "typescriptreact");
        assert_eq!(detect_language(Path::new("file.py")), "python");
        assert_eq!(detect_language(Path::new("file.go")), "go");
        assert_eq!(detect_language(Path::new("file.html")), "html");
        assert_eq!(detect_language(Path::new("file.css")), "css");
        assert_eq!(detect_language(Path::new("file.svelte")), "svelte");
    }

    #[test]
    fn detect_language_unknown_extension() {
        assert_eq!(detect_language(Path::new("file.xyz")), "plaintext");
        assert_eq!(detect_language(Path::new("noext")), "plaintext");
    }

    #[test]
    fn detect_language_case_insensitive() {
        assert_eq!(detect_language(Path::new("FILE.JSON")), "json");
        assert_eq!(detect_language(Path::new("file.Rs")), "rust");
        assert_eq!(detect_language(Path::new("file.PY")), "python");
    }

    /// Create a temporary directory for test files.
    fn tempdir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ue-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
