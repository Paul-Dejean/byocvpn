use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::{CapacityMode, CloudProvider, CloudProviderName, InstanceInfo},
    jobs::spawn::prepare_region_and_spawn,
};
use dialoguer::{Select, theme::ColorfulTheme};

use crate::{
    error::{CliError, CliResult},
    progress::TerminalJobObserver,
    providers::resolve_provider_name,
};

pub async fn spawn_new_server(
    context: &AppContext,
    requested_provider: Option<CloudProviderName>,
    requested_region: Option<String>,
    capacity_mode: CapacityMode,
) -> CliResult<InstanceInfo> {
    let provider_name = resolve_provider_name(context, requested_provider).await?;
    let provider = context.providers.create(provider_name).await?;
    let region = match requested_region {
        Some(region) => region,
        None => choose_region(&*provider).await?,
    };

    let observer = TerminalJobObserver::default();
    let instance =
        prepare_region_and_spawn(&*provider, context, &region, capacity_mode, &observer).await?;
    Ok(instance)
}

async fn choose_region(provider: &dyn CloudProvider) -> CliResult<String> {
    let regions = provider.get_regions().await?;
    let labels: Vec<String> = regions
        .iter()
        .map(|region| format!("{} ({})", region.name, region.country))
        .collect();

    let selected_index = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a region for the new server")
        .items(&labels)
        .default(0)
        .interact()?;

    regions
        .into_iter()
        .nth(selected_index)
        .map(|region| region.name)
        .ok_or(CliError::SelectionOutOfRange)
}
