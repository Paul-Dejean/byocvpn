#![forbid(unsafe_code)]

use std::{
    env::{args_os, current_exe, var_os},
    process::{Command, ExitCode},
};

mod connect;
mod error;
mod progress;
mod providers;
mod spawn;
mod terminate;

use byocvpn_app::open_app_context;
use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::{CapacityMode, CloudProviderName},
    daemon::{
        cloud_relay::{PROXY_ENVIRONMENT_VARIABLE, build_relay_proxy_url},
        session::{fetch_lockdown, set_lockdown},
    },
    logging::{LoggingFormat, initialize_logging},
};
use clap::{Parser, Subcommand, ValueEnum};
use tracing::{error, info};

use crate::{
    connect::{run_connect, run_disconnect},
    error::{CliError, CliResult},
    providers::{describe_instance, list_instances_across_providers},
    spawn::spawn_new_server,
    terminate::run_terminate,
};

#[derive(Parser)]
#[command(name = "byocvpn")]
#[command(about = "BYOC VPN CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Spawn a new server without connecting to it")]
    Spawn {
        #[arg(short, long, help = "Cloud provider (asked if you have several)")]
        provider: Option<CloudProviderName>,

        #[arg(short, long, help = "Region to spawn in (asked if omitted)")]
        region: Option<String>,

        #[arg(
            long,
            help = "Launch a spot server: cheaper, but the provider can reclaim it at any time"
        )]
        spot: bool,
    },
    Terminate {
        #[arg(help = "The instance ID to terminate (chosen from a list if omitted)")]
        instance_id: Option<String>,
    },
    List {
        #[arg(short, long, help = "Only list instances of this provider")]
        provider: Option<CloudProviderName>,

        #[arg(short, long, help = "Only list instances in this region")]
        region: Option<String>,
    },
    #[command(
        about = "Connect to a server, choosing from your instances or spawning a new one if no ID is given"
    )]
    Connect {
        #[arg(help = "The instance ID to connect to")]
        instance_id: Option<String>,
    },
    #[command(about = "Disconnect from the server you are currently connected to")]
    Disconnect,
    #[command(about = "Block all traffic outside the VPN, even when disconnected")]
    Lockdown {
        #[arg(value_enum, help = "Turn lockdown on or off, or show whether it is on")]
        action: LockdownAction,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum LockdownAction {
    On,
    Off,
    Status,
}

fn main() -> ExitCode {
    initialize_logging(default_log_filter(), LoggingFormat::MESSAGE_ONLY);

    rerun_through_cloud_relay().unwrap_or_else(run_cli)
}

fn rerun_through_cloud_relay() -> Option<ExitCode> {
    let relay_proxy_url = build_relay_proxy_url();
    let already_routed = var_os(PROXY_ENVIRONMENT_VARIABLE)
        .is_some_and(|configured_proxy| configured_proxy == relay_proxy_url.as_str());
    if already_routed {
        return None;
    }

    let executable = match current_exe() {
        Ok(executable) => executable,
        Err(error) => {
            error!(%error, "failed to locate the executable, cloud traffic is not relayed");
            return None;
        }
    };
    match Command::new(executable)
        .args(args_os().skip(1))
        .env(PROXY_ENVIRONMENT_VARIABLE, relay_proxy_url)
        .status()
    {
        Ok(status) if status.success() => Some(ExitCode::SUCCESS),
        Ok(_) => Some(ExitCode::FAILURE),
        Err(error) => {
            error!(%error, "failed to restart through the cloud relay");
            Some(ExitCode::FAILURE)
        }
    }
}

#[tokio::main]
async fn run_cli() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            error!("{}", describe_cli_error(&error));
            ExitCode::FAILURE
        }
    }
}

fn describe_cli_error(error: &CliError) -> String {
    match error {
        CliError::Core(core_error) => core_error.describe(),
        other => other.to_string(),
    }
}

async fn run(cli: Cli) -> CliResult<()> {
    let context = open_app_context()?;
    match cli.command {
        Commands::Spawn {
            provider,
            region,
            spot,
        } => {
            let capacity_mode = if spot {
                CapacityMode::Spot
            } else {
                CapacityMode::OnDemand
            };
            let instance = spawn_new_server(&context, provider, region, capacity_mode).await?;
            info!(
                "instance ID: {}\nPublic IPv4: {}\nPublic IPv6: {}",
                instance.id, instance.public_ip_v4, instance.public_ip_v6
            );
        }
        Commands::Connect { instance_id } => {
            run_connect(&context, instance_id).await?;
        }
        Commands::Disconnect => {
            run_disconnect(&context, true).await?;
        }
        Commands::Terminate { instance_id } => {
            run_terminate(&context, instance_id).await?;
        }
        Commands::Lockdown { action } => {
            run_lockdown(&context, action).await?;
        }
        Commands::List { provider, region } => {
            let active_instances =
                list_instances_across_providers(&context, provider, region.as_deref()).await?;
            if active_instances.is_empty() {
                info!("no active instances");
            }
            for instance in active_instances {
                info!("{}  {:?}", describe_instance(&instance), instance.state);
            }
        }
    }
    Ok(())
}

async fn run_lockdown(context: &AppContext, action: LockdownAction) -> CliResult<()> {
    let daemon_client = context.daemon_client.as_ref();
    match action {
        LockdownAction::On => set_lockdown(daemon_client, true).await?,
        LockdownAction::Off => set_lockdown(daemon_client, false).await?,
        LockdownAction::Status => {}
    }
    let lockdown_state = if fetch_lockdown(daemon_client).await? {
        "on"
    } else {
        "off"
    };
    info!("lockdown is {lockdown_state}");
    Ok(())
}

const fn default_log_filter() -> &'static str {
    if cfg!(debug_assertions) {
        "info"
    } else {
        "warn,byocvpn_cli=info"
    }
}
