use byocvpn_core::{
    error::Result,
    managed_resources::ResourceNamespace,
    storage::storage_layout::{StorageLayout, locate_user_data_directory},
};

pub fn locate_daemon_storage() -> Result<StorageLayout> {
    let namespace = ResourceNamespace::from_environment()?;
    Ok(StorageLayout::rooted_at(locate_user_data_directory(
        &namespace,
    )?))
}
