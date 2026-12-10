mod socket_paths;
pub use socket_paths::{get_metrics_socket_path, get_socket_path};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::{IpcSocket, IpcStream};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{IpcSocket, IpcStream};
