use std::path::PathBuf;

#[cfg(unix)]
const SOCKET_DIRECTORY: &str = if cfg!(debug_assertions) {
    "/var/run/byocvpn/dev"
} else {
    "/var/run/byocvpn/release"
};

#[cfg(windows)]
const PIPE_PREFIX: &str = if cfg!(debug_assertions) {
    r"\\.\pipe\byocvpn\dev"
} else {
    r"\\.\pipe\byocvpn\release"
};

#[cfg(unix)]
pub fn get_socket_path() -> PathBuf {
    PathBuf::from(SOCKET_DIRECTORY).join("daemon.sock")
}

#[cfg(unix)]
pub fn get_metrics_socket_path() -> PathBuf {
    PathBuf::from(SOCKET_DIRECTORY).join("metrics.sock")
}

#[cfg(windows)]
pub fn get_socket_path() -> PathBuf {
    PathBuf::from(format!(r"{PIPE_PREFIX}\daemon"))
}

#[cfg(windows)]
pub fn get_metrics_socket_path() -> PathBuf {
    PathBuf::from(format!(r"{PIPE_PREFIX}\metrics"))
}
