use std::{
    fs::{read_to_string, remove_file, write},
    io::Result as IoResult,
    path::Path,
    sync::Arc,
};

use byocvpn_core::storage::private_files::write_private_file;

pub trait FileSystem: Send + Sync {
    fn read_to_string(&self, path: &str) -> IoResult<String>;
    fn write(&self, path: &str, content: &str) -> IoResult<()>;
    fn write_private(&self, path: &str, content: &str) -> IoResult<()>;
    fn remove_file(&self, path: &str) -> IoResult<()>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemFileSystem;

impl FileSystem for SystemFileSystem {
    fn read_to_string(&self, path: &str) -> IoResult<String> {
        read_to_string(path)
    }

    fn write(&self, path: &str, content: &str) -> IoResult<()> {
        write(path, content)
    }

    fn write_private(&self, path: &str, content: &str) -> IoResult<()> {
        write_private_file(Path::new(path), content.as_bytes())
    }

    fn remove_file(&self, path: &str) -> IoResult<()> {
        remove_file(path)
    }
}

impl<T: FileSystem + ?Sized> FileSystem for &T {
    fn read_to_string(&self, path: &str) -> IoResult<String> {
        (**self).read_to_string(path)
    }

    fn write(&self, path: &str, content: &str) -> IoResult<()> {
        (**self).write(path, content)
    }

    fn write_private(&self, path: &str, content: &str) -> IoResult<()> {
        (**self).write_private(path, content)
    }

    fn remove_file(&self, path: &str) -> IoResult<()> {
        (**self).remove_file(path)
    }
}

impl<T: FileSystem + ?Sized> FileSystem for Arc<T> {
    fn read_to_string(&self, path: &str) -> IoResult<String> {
        (**self).read_to_string(path)
    }

    fn write(&self, path: &str, content: &str) -> IoResult<()> {
        (**self).write(path, content)
    }

    fn write_private(&self, path: &str, content: &str) -> IoResult<()> {
        (**self).write_private(path, content)
    }

    fn remove_file(&self, path: &str) -> IoResult<()> {
        (**self).remove_file(path)
    }
}
