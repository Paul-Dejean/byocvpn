use std::{error::Error as StdError, net::Ipv4Addr, result::Result as StdResult};

use pretty_assertions::assert_eq;
use tokio::io::duplex;

use super::*;
use crate::system::test_support::InMemoryDialer;

#[test]
fn accepts_the_target_when_connecting_to_a_cloud_api() {
    // When
    let target = parse_connect_request("CONNECT ec2.us-east-1.amazonaws.com:443 HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(
        target,
        Ok(RelayTarget {
            host: "ec2.us-east-1.amazonaws.com".to_string(),
            port: 443
        })
    );
}

#[test]
fn lowercases_the_host_when_it_is_written_in_mixed_case() {
    // When
    let target = parse_connect_request("CONNECT Management.Azure.COM:443 HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(
        target,
        Ok(RelayTarget {
            host: "management.azure.com".to_string(),
            port: 443
        })
    );
}

#[test]
fn accepts_the_target_when_connecting_to_an_ipv4_server_on_the_status_port() {
    // When
    let target = parse_connect_request("CONNECT 203.0.113.10:51820 HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(
        target,
        Ok(RelayTarget {
            host: "203.0.113.10".to_string(),
            port: 51820
        })
    );
}

#[test]
fn accepts_the_target_when_connecting_to_an_ipv6_server_on_the_status_port() {
    // When
    let target = parse_connect_request("CONNECT [2001:db8::1]:51820 HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(
        target,
        Ok(RelayTarget {
            host: "2001:db8::1".to_string(),
            port: 51820
        })
    );
}

#[test]
fn rejects_the_port_when_a_server_address_is_not_on_the_status_port() {
    // When
    let target = parse_connect_request("CONNECT 203.0.113.10:443 HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(target, Err(RelayRejection::PortNotAllowed));
}

#[test]
fn rejects_the_port_when_a_cloud_host_is_on_the_status_port() {
    // When
    let target =
        parse_connect_request("CONNECT ec2.us-east-1.amazonaws.com:51820 HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(target, Err(RelayRejection::PortNotAllowed));
}

#[test]
fn rejects_the_port_when_a_cloud_host_is_on_plain_http() {
    // When
    let target = parse_connect_request("CONNECT management.azure.com:80 HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(target, Err(RelayRejection::PortNotAllowed));
}

#[test]
fn rejects_the_host_when_it_is_not_a_cloud_provider() {
    // When
    let target = parse_connect_request("CONNECT example.com:443 HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(target, Err(RelayRejection::HostNotAllowed));
}

#[test]
fn rejects_the_method_when_it_is_not_connect() {
    // When
    let target = parse_connect_request("GET http://management.azure.com/ HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(target, Err(RelayRejection::MethodNotAllowed));
}

#[test]
fn rejects_as_malformed_when_the_port_is_missing() {
    // When
    let target = parse_connect_request("CONNECT management.azure.com HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(target, Err(RelayRejection::MalformedRequest));
}

#[test]
fn rejects_as_malformed_when_the_port_is_not_a_number() {
    // When
    let target = parse_connect_request("CONNECT management.azure.com:https HTTP/1.1\r\n\r\n");

    // Then
    assert_eq!(target, Err(RelayRejection::MalformedRequest));
}

#[test]
fn rejects_as_malformed_when_the_authority_is_missing() {
    // When
    let target = parse_connect_request("CONNECT\r\n\r\n");

    // Then
    assert_eq!(target, Err(RelayRejection::MalformedRequest));
}

#[test]
fn rejects_as_malformed_when_the_request_is_empty() {
    // When
    let target = parse_connect_request("");

    // Then
    assert_eq!(target, Err(RelayRejection::MalformedRequest));
}

#[test]
fn allows_the_host_when_it_is_an_aws_regional_endpoint() {
    assert!(is_allowed_cloud_host("ec2.eu-west-3.amazonaws.com"));
}

#[test]
fn allows_the_host_when_it_is_an_aws_global_endpoint() {
    assert!(is_allowed_cloud_host("sts.amazonaws.com"));
}

#[test]
fn allows_the_host_when_it_is_the_azure_management_api() {
    assert!(is_allowed_cloud_host("management.azure.com"));
}

#[test]
fn allows_the_host_when_it_is_the_azure_login_endpoint() {
    assert!(is_allowed_cloud_host("login.microsoftonline.com"));
}

#[test]
fn allows_the_host_when_it_is_the_azure_price_list() {
    assert!(is_allowed_cloud_host("prices.azure.com"));
}

#[test]
fn allows_the_host_when_it_is_a_google_api() {
    assert!(is_allowed_cloud_host("compute.googleapis.com"));
}

#[test]
fn allows_the_host_when_it_is_an_oracle_regional_endpoint() {
    assert!(is_allowed_cloud_host("iaas.eu-paris-1.oraclecloud.com"));
}

#[test]
fn allows_the_host_when_it_is_the_oracle_price_list() {
    assert!(is_allowed_cloud_host("apexapps.oracle.com"));
}

#[test]
fn refuses_the_host_when_it_is_the_bare_provider_domain() {
    assert!(!is_allowed_cloud_host("amazonaws.com"));
}

#[test]
fn refuses_the_host_when_the_provider_domain_is_only_a_prefix() {
    assert!(!is_allowed_cloud_host("amazonaws.com.example.com"));
}

#[test]
fn refuses_the_host_when_the_provider_domain_is_glued_to_another_name() {
    assert!(!is_allowed_cloud_host("evilamazonaws.com"));
}

#[test]
fn refuses_the_host_when_it_is_an_unlisted_oracle_domain() {
    assert!(!is_allowed_cloud_host("oracle.com"));
}

#[test]
fn refuses_the_host_when_it_is_an_ip_address() {
    assert!(!is_allowed_cloud_host("203.0.113.10"));
}

#[test]
fn finds_no_head_end_when_the_blank_line_has_not_arrived() {
    // When
    let head_end = find_request_head_end(b"CONNECT a:443 HTTP/1.1\r\n");

    // Then
    assert_eq!(head_end, None);
}

#[test]
fn ends_the_head_after_the_first_blank_line_when_more_bytes_follow() {
    // When
    let head_end = find_request_head_end(b"CONNECT a:443 HTTP/1.1\r\n\r\nextra");

    // Then
    assert_eq!(head_end, Some(26));
}

#[tokio::test]
#[ignore = "binds local ports and reaches a cloud endpoint over the network"]
async fn forwards_cloud_hosts_and_refuses_the_rest_when_running_on_real_sockets()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let relay_address = listener.local_addr()?;
    let dialer = Arc::new(ResolvingDialer::new(build_resolver()?));
    drop(tokio::spawn(accept_relay_connections(listener, dialer)));
    let status_listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 51820)).await?;
    drop(tokio::spawn(async move {
        if let Ok((mut server_side, _client_address)) = status_listener.accept().await {
            let _write_outcome = server_side.write_all(br#"{"status":"ready"}"#).await;
        }
    }));

    // When
    let mut cloud_client = TcpStream::connect(relay_address).await?;
    cloud_client
        .write_all(b"CONNECT sts.amazonaws.com:443 HTTP/1.1\r\n\r\n")
        .await?;
    let mut cloud_response = [0_u8; 35];
    cloud_client.read_exact(&mut cloud_response).await?;
    let mut refused_client = TcpStream::connect(relay_address).await?;
    refused_client
        .write_all(b"CONNECT example.com:443 HTTP/1.1\r\n\r\n")
        .await?;
    let mut refused_response = String::new();
    refused_client.read_to_string(&mut refused_response).await?;
    let mut server_client = TcpStream::connect(relay_address).await?;
    server_client
        .write_all(b"CONNECT 127.0.0.1:51820 HTTP/1.1\r\n\r\n")
        .await?;
    let mut server_response = String::new();
    server_client.read_to_string(&mut server_response).await?;

    // Then
    assert_eq!(
        String::from_utf8_lossy(&cloud_response),
        "HTTP/1.1 200 Connection Established"
    );
    assert_eq!(
        refused_response,
        "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n"
    );
    assert_eq!(
        server_response,
        "HTTP/1.1 200 Connection Established\r\n\r\n{\"status\":\"ready\"}"
    );
    Ok(())
}

#[tokio::test]
async fn relays_bytes_both_ways_when_the_cloud_host_is_reached() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let (mut client, relay_side) = duplex(16_384);
    let (upstream_side, mut cloud_host) = duplex(16_384);
    let dialer = Arc::new(InMemoryDialer::reaching(upstream_side));
    let relay_dialer = Arc::clone(&dialer);
    let relay =
        tokio::spawn(async move { relay_connection(relay_side, relay_dialer.as_ref()).await });

    // When
    client
        .write_all(b"CONNECT sts.amazonaws.com:443 HTTP/1.1\r\n\r\n")
        .await?;
    let mut established = [0_u8; 39];
    client.read_exact(&mut established).await?;
    client.write_all(b"client hello").await?;
    let mut received_by_cloud_host = [0_u8; 12];
    cloud_host.read_exact(&mut received_by_cloud_host).await?;
    cloud_host.write_all(b"server hello").await?;
    let mut received_by_client = [0_u8; 12];
    client.read_exact(&mut received_by_client).await?;
    drop(client);
    drop(cloud_host);
    relay.await??;

    // Then
    assert_eq!(
        String::from_utf8_lossy(&established),
        "HTTP/1.1 200 Connection Established\r\n\r\n"
    );
    assert_eq!(&received_by_cloud_host, b"client hello");
    assert_eq!(&received_by_client, b"server hello");
    assert_eq!(
        dialer.dialed_targets(),
        [RelayTarget {
            host: "sts.amazonaws.com".to_string(),
            port: 443
        }]
    );
    Ok(())
}

#[tokio::test]
async fn answers_forbidden_and_dials_nothing_when_the_host_is_not_a_cloud_provider()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let (mut client, relay_side) = duplex(16_384);
    let (upstream_side, _cloud_host) = duplex(16_384);
    let dialer = InMemoryDialer::reaching(upstream_side);
    client
        .write_all(b"CONNECT example.com:443 HTTP/1.1\r\n\r\n")
        .await?;

    // When
    relay_connection(relay_side, &dialer).await?;

    // Then
    let mut response = String::new();
    client.read_to_string(&mut response).await?;
    assert_eq!(
        response,
        "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n"
    );
    assert_eq!(dialer.dialed_targets(), []);
    Ok(())
}

#[tokio::test]
async fn answers_method_not_allowed_when_the_request_is_plain_http()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let (mut client, relay_side) = duplex(16_384);
    let dialer = InMemoryDialer::unreachable();
    client
        .write_all(b"GET http://sts.amazonaws.com/ HTTP/1.1\r\n\r\n")
        .await?;

    // When
    relay_connection(relay_side, &dialer).await?;

    // Then
    let mut response = String::new();
    client.read_to_string(&mut response).await?;
    assert_eq!(
        response,
        "HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n"
    );
    Ok(())
}

#[tokio::test]
async fn answers_bad_request_when_the_request_has_no_port() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let (mut client, relay_side) = duplex(16_384);
    let dialer = InMemoryDialer::unreachable();
    client
        .write_all(b"CONNECT sts.amazonaws.com HTTP/1.1\r\n\r\n")
        .await?;

    // When
    relay_connection(relay_side, &dialer).await?;

    // Then
    let mut response = String::new();
    client.read_to_string(&mut response).await?;
    assert_eq!(
        response,
        "HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n"
    );
    Ok(())
}

#[tokio::test]
async fn answers_bad_gateway_when_the_cloud_host_is_unreachable() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let (mut client, relay_side) = duplex(16_384);
    let dialer = InMemoryDialer::unreachable();
    client
        .write_all(b"CONNECT sts.amazonaws.com:443 HTTP/1.1\r\n\r\n")
        .await?;

    // When
    relay_connection(relay_side, &dialer).await?;

    // Then
    let mut response = String::new();
    client.read_to_string(&mut response).await?;
    assert_eq!(
        response,
        "HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n"
    );
    Ok(())
}

#[tokio::test]
async fn dials_the_host_when_the_request_head_spans_several_reads()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let (mut client, relay_side) = duplex(16_384);
    let dialer = InMemoryDialer::unreachable();
    let padding = "a".repeat(3000);
    client
        .write_all(
            format!("CONNECT sts.amazonaws.com:443 HTTP/1.1\r\nX-Padding: {padding}\r\n\r\n")
                .as_bytes(),
        )
        .await?;

    // When
    relay_connection(relay_side, &dialer).await?;

    // Then
    assert_eq!(
        dialer.dialed_targets(),
        [RelayTarget {
            host: "sts.amazonaws.com".to_string(),
            port: 443
        }]
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_client_leaves_before_finishing_its_request()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let (mut client, relay_side) = duplex(16_384);
    let dialer = InMemoryDialer::unreachable();
    client.write_all(b"CONNECT sts.amazonaws.com:443").await?;
    drop(client);

    // When
    let message = relay_connection(relay_side, &dialer)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "connection closed before the request head ended");
    assert_eq!(dialer.dialed_targets(), []);
    Ok(())
}

#[tokio::test]
async fn fails_when_the_request_head_exceeds_the_size_limit() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let (mut client, relay_side) = duplex(16_384);
    let dialer = InMemoryDialer::unreachable();
    client.write_all("a".repeat(9000).as_bytes()).await?;

    // When
    let message = relay_connection(relay_side, &dialer)
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "request head exceeds the size limit");
    assert_eq!(dialer.dialed_targets(), []);
    Ok(())
}
