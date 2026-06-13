use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("storage I/O failed: {0}")]
    Io(#[from] std::io::Error),
}

pub fn ensure_directory(path: &Path) -> Result<(), StorageError> {
    fs::create_dir_all(path)?;
    Ok(())
}

pub fn write_secure_file(path: &Path, contents: &[u8]) -> Result<(), StorageError> {
    if let Some(parent) = path.parent() {
        ensure_directory(parent)?;
    }

    let mut options = OpenOptions::new();
    options.create(true).truncate(true).write(true);

    #[cfg(unix)]
    options.mode(0o600);

    let mut file = options.open(path)?;
    file.write_all(contents)?;
    file.sync_all()?;

    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;

    Ok(())
}

pub fn read_file(path: &Path) -> Result<Vec<u8>, StorageError> {
    let mut file = OpenOptions::new().read(true).open(path)?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)?;
    Ok(contents)
}

pub fn file_exists(path: &Path) -> bool {
    path.exists()
}

#[cfg(test)]
mod tests {
    use super::{read_file, write_secure_file};

    #[test]
    fn writes_and_reads_file_contents() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("vault.enc");

        write_secure_file(&path, b"encrypted bytes").unwrap();

        assert_eq!(read_file(&path).unwrap(), b"encrypted bytes");
    }

    #[cfg(unix)]
    #[test]
    fn writes_owner_only_file_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("vault.enc");

        write_secure_file(&path, b"encrypted bytes").unwrap();

        let permissions = std::fs::metadata(path).unwrap().permissions().mode() & 0o777;

        assert_eq!(permissions, 0o600);
    }
}
