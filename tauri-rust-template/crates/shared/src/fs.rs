//! File System Utilities
//! Common file system operations for Tauri applications.

use std::path::{Path, PathBuf};
use std::fs;
use walkdir::WalkDir;
use crate::error::Result;

/// Ensure a directory exists, creating it if necessary
pub fn ensure_dir(path: impl AsRef<Path>) -> Result<PathBuf> {
    let path = path.as_ref();
    fs::create_dir_all(path)?;
    Ok(path.to_path_buf())
}

/// Get the size of a file or directory in bytes
pub fn get_size(path: impl AsRef<Path>) -> Result<u64> {
    let path = path.as_ref();
    if path.is_file() {
        Ok(fs::metadata(path)?.len())
    } else if path.is_dir() {
        let mut total = 0;
        for entry in WalkDir::new(path) {
            let entry = entry?;
            if entry.file_type().is_file() {
                total += fs::metadata(entry.path())?.len();
            }
        }
        Ok(total)
    } else {
        Ok(0)
    }
}

/// List all files in a directory recursively
pub fn list_files(path: impl AsRef<Path>) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in WalkDir::new(path) {
        let entry = entry?;
        if entry.file_type().is_file() {
            files.push(entry.path().to_path_buf());
        }
    }
    Ok(files)
}

/// List all files with a specific extension
pub fn list_files_with_extension(path: impl AsRef<Path>, extension: &str) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in WalkDir::new(path) {
        let entry = entry?;
        if entry.file_type().is_file() {
            if let Some(ext) = entry.path().extension() {
                if ext == extension {
                    files.push(entry.path().to_path_buf());
                }
            }
        }
    }
    Ok(files)
}

/// Read a file as string
pub fn read_string(path: impl AsRef<Path>) -> Result<String> {
    Ok(fs::read_to_string(path)?)
}

/// Read a file as bytes
pub fn read_bytes(path: impl AsRef<Path>) -> Result<Vec<u8>> {
    Ok(fs::read(path)?)
}

/// Write a string to a file
pub fn write_string(path: impl AsRef<Path>, content: &str) -> Result<()> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(fs::write(path, content)?)
}

/// Write bytes to a file
pub fn write_bytes(path: impl AsRef<Path>, content: &[u8]) -> Result<()> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(fs::write(path, content)?)
}

/// Copy a file or directory recursively
pub fn copy_recursive(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
    let from = from.as_ref();
    let to = to.as_ref();

    if from.is_file() {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(from, to)?;
    } else if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let from_path = entry.path();
            let to_path = to.join(entry.file_name());
            copy_recursive(from_path, to_path)?;
        }
    }
    Ok(())
}

/// Remove a file or directory recursively
pub fn remove_recursive(path: impl AsRef<Path>) -> Result<()> {
    let path = path.as_ref();
    if path.is_file() {
        fs::remove_file(path)?;
    } else if path.is_dir() {
        fs::remove_dir_all(path)?;
    }
    Ok(())
}

/// Find files matching a glob pattern
pub fn glob_find(pattern: &str) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in glob::glob(pattern)? {
        files.push(entry?);
    }
    Ok(files)
}

/// Get the modification time of a file
pub fn modified_time(path: impl AsRef<Path>) -> Result<std::time::SystemTime> {
    Ok(fs::metadata(path)?.modified()?)
}

/// Check if a path exists and is a file
pub fn is_file(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_file()
}

/// Check if a path exists and is a directory
pub fn is_dir(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_dir()
}

/// Get the canonical path (resolves symlinks)
pub fn canonicalize(path: impl AsRef<Path>) -> Result<PathBuf> {
    Ok(fs::canonicalize(path)?)
}

/// Get the relative path from base to target
pub fn relative_path(base: impl AsRef<Path>, target: impl AsRef<Path>) -> Result<PathBuf> {
    let target = target.as_ref();
    Ok(pathdiff::diff_paths(target, base).unwrap_or_else(|| target.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_ensure_dir() {
        let dir = tempdir().unwrap();
        let subdir = dir.path().join("subdir");
        ensure_dir(&subdir).unwrap();
        assert!(subdir.is_dir());
    }

    #[test]
    fn test_write_read_string() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.txt");
        write_string(&file, "Hello, world!").unwrap();
        let content = read_string(&file).unwrap();
        assert_eq!(content, "Hello, world!");
    }

    #[test]
    fn test_list_files() {
        let dir = tempdir().unwrap();
        let file1 = dir.path().join("file1.txt");
        let file2 = dir.path().join("file2.txt");
        let subdir = dir.path().join("subdir");
        fs::create_dir(&subdir).unwrap();
        let file3 = subdir.join("file3.txt");

        write_string(&file1, "1").unwrap();
        write_string(&file2, "2").unwrap();
        write_string(&file3, "3").unwrap();

        let files = list_files(dir.path()).unwrap();
        assert_eq!(files.len(), 3);
    }
}