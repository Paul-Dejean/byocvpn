use byocvpn_core::{
    app_context::AppContext,
    cloud_provider::{CloudProviderName, InstanceInfo},
    instances,
};
use tracing::warn;

use crate::{
    error::CliResult,
    progress::{with_spinner, with_step},
};

pub async fn terminate_instance(
    context: &AppContext,
    provider_name: CloudProviderName,
    region: &str,
    instance_id: &str,
) -> CliResult<()> {
    with_step(
        &format!("Terminating {instance_id} in {region}"),
        instances::terminate_instance(context, provider_name, region, instance_id),
    )
    .await?;
    Ok(())
}

pub async fn list_instances_across_providers(
    context: &AppContext,
    requested_provider: Option<CloudProviderName>,
    region: Option<&str>,
) -> CliResult<Vec<InstanceInfo>> {
    if requested_provider.is_none() {
        context.providers.require_configured().await?;
    }

    let listing = with_spinner(
        "Fetching servers",
        instances::list_instances(context, requested_provider, region),
    )
    .await?;

    for failure in &listing.failures {
        warn!(provider = %failure.provider, error = %failure.error.describe(), "could not list servers");
    }
    Ok(listing.instances)
}

pub async fn find_instance(context: &AppContext, instance_id: &str) -> CliResult<InstanceInfo> {
    context.providers.require_configured().await?;
    Ok(with_spinner(
        "Fetching servers",
        instances::require_instance(context, instance_id),
    )
    .await?)
}

pub fn describe_instance(instance: &InstanceInfo) -> String {
    format!(
        "{}  {}  {}  {}",
        instance.provider, instance.id, instance.region, instance.public_ip_v4
    )
}
