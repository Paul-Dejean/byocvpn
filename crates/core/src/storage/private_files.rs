use std::{
    fs::{DirBuilder, OpenOptions},
    io::{Result as IoResult, Write},
    path::Path,
};
#[cfg(unix)]
use std::{
    fs::{Permissions, set_permissions},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
};

use tokio::fs::DirBuilder as AsyncDirBuilder;
#[cfg(unix)]
use tokio::fs::set_permissions as set_permissions_async;

#[cfg(unix)]
const OWNER_ONLY_FILE_MODE: u32 = 0o600;
#[cfg(unix)]
const OWNER_ONLY_DIRECTORY_MODE: u32 = 0o700;

pub fn write_private_file(path: &Path, contents: &[u8]) -> IoResult<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    options.mode(OWNER_ONLY_FILE_MODE);
    let mut file = options.open(path)?;
    #[cfg(unix)]
    file.set_permissions(Permissions::from_mode(OWNER_ONLY_FILE_MODE))?;
    file.write_all(contents)
}

pub async fn create_private_directory(path: &Path) -> IoResult<()> {
    let mut builder = AsyncDirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    builder.mode(OWNER_ONLY_DIRECTORY_MODE);
    builder.create(path).await?;
    #[cfg(unix)]
    set_permissions_async(path, Permissions::from_mode(OWNER_ONLY_DIRECTORY_MODE)).await?;
    Ok(())
}

pub fn create_private_directory_blocking(path: &Path) -> IoResult<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    builder.mode(OWNER_ONLY_DIRECTORY_MODE);
    builder.create(path)?;
    #[cfg(unix)]
    set_permissions(path, Permissions::from_mode(OWNER_ONLY_DIRECTORY_MODE))?;
    Ok(())
}

#[cfg(test)]
mod tests;
