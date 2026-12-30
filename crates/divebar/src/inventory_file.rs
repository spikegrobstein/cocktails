//! Shared atomic writes for active-only inventories and tri-state editor drafts.

use std::{
    fs,
    io::{self, Write},
    path::Path,
};

use crate::CatalogError;

/// Write complete inventory text atomically, requiring explicit replacement authorization.
pub(crate) fn write_text(path: &Path, text: &str, replace: bool) -> Result<(), CatalogError> {
    let write_error = |source| CatalogError::Write {
        path: path.to_owned(),
        source,
    };
    if path.file_name().is_none() {
        return Err(write_error(io::Error::new(
            io::ErrorKind::InvalidInput,
            "inventory target must name a file",
        )));
    }
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.is_file() => {
            return Err(write_error(io::Error::new(
                io::ErrorKind::InvalidInput,
                "inventory target must be a regular file, not a symlink or directory",
            )));
        }
        Ok(_) if !replace => {
            return Err(write_error(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "inventory target already exists",
            )));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(write_error(error)),
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(write_error)?;
    temporary.write_all(text.as_bytes()).map_err(write_error)?;
    temporary.as_file().sync_all().map_err(write_error)?;
    if replace {
        temporary
            .persist(path)
            .map_err(|error| write_error(error.error))?;
    } else {
        temporary
            .persist_noclobber(path)
            .map_err(|error| write_error(error.error))?;
    }
    Ok(())
}
