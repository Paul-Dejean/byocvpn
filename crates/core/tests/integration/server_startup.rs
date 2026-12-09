mod amazon_linux;
mod ubuntu;

use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::instances::server_startup::{PackageManager, generate_server_startup_script};
use serde_json::{Value, from_str, json};

use crate::support::server_container::{ServerContainer, ServerImage};
