use byocvpn_core::retry::{RetryPolicy, retry};
use serde_json::Value;
use tokio::time::Duration;
use tracing::{debug, info};

use crate::{
    client::OciClient,
    error::{OracleError, Result},
    models::{RegionResponse, RegionSubscriptionResponse, SubscribeRegionRequest},
    network::{ensure_internet_gateway, ensure_vcn},
    state::OciRegionSubscriptionStatus,
};

const REGION_SUBSCRIPTION_POLL_POLICY: RetryPolicy =
    RetryPolicy::fixed(40, Duration::from_secs(15));

pub async fn ensure_account_network(home_client: &OciClient) -> Result<()> {
    let vcn = ensure_vcn(home_client).await?;
    ensure_internet_gateway(home_client, &vcn).await?;
    info!(region = %home_client.get_region(), "home region network ready");
    Ok(())
}

pub async fn ensure_region_subscribed(home_client: &OciClient, region_name: &str) -> Result<()> {
    match read_subscription_status(home_client, region_name).await? {
        Some(OciRegionSubscriptionStatus::Ready) => return Ok(()),
        Some(OciRegionSubscriptionStatus::InProgress) => {
            debug!(%region_name, "subscription already in progress, waiting for ready");
        }
        Some(OciRegionSubscriptionStatus::Other(_)) | None => {
            subscribe_to_region(home_client, region_name).await?;
        }
    }

    retry(
        || async move {
            if is_region_ready(home_client, region_name).await? {
                info!(%region_name, "region ready");
                return Ok(());
            }
            debug!(%region_name, "region not ready yet, retrying");
            Err(OracleError::RegionSubscriptionTimedOut {
                region: region_name.to_string(),
            })
        },
        REGION_SUBSCRIPTION_POLL_POLICY,
    )
    .await
}

async fn subscribe_to_region(home_client: &OciClient, region_name: &str) -> Result<()> {
    let region_key = find_region_key(home_client, region_name).await?;
    home_client
        .post::<_, Value>(
            &build_subscriptions_url(home_client),
            &SubscribeRegionRequest {
                region_key: region_key.clone(),
            },
        )
        .await?;
    info!(%region_name, %region_key, "subscribed to region, waiting for ready");
    Ok(())
}

async fn is_region_ready(home_client: &OciClient, region_name: &str) -> Result<bool> {
    Ok(read_subscription_status(home_client, region_name).await?
        == Some(OciRegionSubscriptionStatus::Ready))
}

async fn read_subscription_status(
    home_client: &OciClient,
    region_name: &str,
) -> Result<Option<OciRegionSubscriptionStatus>> {
    let subscriptions: Vec<RegionSubscriptionResponse> = home_client
        .get(&build_subscriptions_url(home_client))
        .await?;
    Ok(subscriptions
        .into_iter()
        .find(|subscription| subscription.region_name == region_name)
        .map(|subscription| subscription.status))
}

async fn find_region_key(home_client: &OciClient, region_name: &str) -> Result<String> {
    let regions: Vec<RegionResponse> = home_client
        .get(&home_client.build_identity_url("/regions"))
        .await?;
    regions
        .into_iter()
        .find(|region| region.name == region_name)
        .map(|region| region.key)
        .ok_or(OracleError::RegionNotFound {
            region: region_name.to_string(),
        })
}

fn build_subscriptions_url(home_client: &OciClient) -> String {
    home_client.build_identity_url(&format!(
        "/tenancies/{}/regionSubscriptions",
        home_client.get_compartment_ocid()
    ))
}
