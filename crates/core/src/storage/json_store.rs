use std::{
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use serde::{Serialize, de::DeserializeOwned};
use tracing::warn;

use crate::{
    error::{ConfigurationError, Result},
    storage::private_files::{create_private_directory_blocking, write_private_file},
};

#[derive(Debug)]
pub struct JsonFileStore<Data> {
    path: PathBuf,
    data: Mutex<Data>,
}

impl<Data: Serialize + DeserializeOwned + Default> JsonFileStore<Data> {
    pub fn open_in(directory: &Path, file_name: &str) -> Result<Self> {
        create_private_directory_blocking(directory).map_err(|source| {
            ConfigurationError::DataFile {
                operation: "create",
                path: directory.to_path_buf(),
                source,
            }
        })?;
        let path = directory.join(file_name);
        let data = load_data(&path);
        Ok(Self {
            path,
            data: Mutex::new(data),
        })
    }

    pub fn read<Output>(&self, read: impl FnOnce(&Data) -> Output) -> Output {
        let data = self.data.lock().unwrap_or_else(PoisonError::into_inner);
        read(&data)
    }

    pub fn modify<Output>(&self, modify: impl FnOnce(&mut Data) -> Output) -> Output {
        let mut data = self.data.lock().unwrap_or_else(PoisonError::into_inner);
        let output = modify(&mut data);
        let write_result = write_data(&self.path, &*data);
        drop(data);
        if let Err(error) = write_result {
            warn!(%error, "failed to save {}", self.path.display());
        }
        output
    }
}

fn load_data<Data: DeserializeOwned + Default>(path: &Path) -> Data {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|error| {
            warn!(%error, "ignoring unreadable store {}", path.display());
            Data::default()
        }),
        Err(error) if error.kind() == ErrorKind::NotFound => Data::default(),
        Err(error) => {
            warn!(%error, "failed to read store {}", path.display());
            Data::default()
        }
    }
}

fn write_data<Data: Serialize>(path: &Path, data: &Data) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(data).map_err(io::Error::other)?;
    let temporary_path = path.with_extension("json.tmp");
    write_private_file(&temporary_path, &bytes)?;
    fs::rename(&temporary_path, path)
}

#[cfg(test)]
mod tests;
