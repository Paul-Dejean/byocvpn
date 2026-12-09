use std::{error::Error as StdError, io::Error as IoError};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum DaemonError {
    #[error("daemon is not running")]
    NotRunning,

    #[error("daemon socket error")]
    Socket(#[from] IoError),

    #[error("daemon closed the connection without a response")]
    EmptyResponse,

    #[error("daemon did not answer in time")]
    Timeout,

    #[error("VPN service call failed")]
    Plugin(#[source] Box<dyn StdError + Send + Sync>),

    #[error("already connected to {instance_id}; disconnect first")]
    AlreadyConnected { instance_id: String },

    #[error("no dropped session to reconnect to")]
    NoSessionToReconnect,

    #[error("{operation} is not available on this platform")]
    Unsupported { operation: &'static str },
}
