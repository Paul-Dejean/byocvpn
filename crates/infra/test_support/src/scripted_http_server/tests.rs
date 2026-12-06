use std::{error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;
use reqwest::Client as HttpClient;

use super::*;

#[tokio::test]
async fn answers_with_the_scripted_status_and_body_when_the_request_line_matches()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond("GET /regions?limit=2", 200, r#"["eu-paris-1"]"#);

    // When
    let response = HttpClient::new()
        .get(format!("{}/regions?limit=2", server.get_url()))
        .send()
        .await?;

    // Then
    assert_eq!(
        (response.status().as_u16(), response.text().await?),
        (200, r#"["eu-paris-1"]"#.to_string())
    );
    Ok(())
}

#[tokio::test]
async fn names_the_request_when_it_has_no_scripted_response() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;

    // When
    let response = HttpClient::new()
        .delete(format!("{}/instances/1", server.get_url()))
        .send()
        .await?;

    // Then
    assert_eq!(
        (response.status().as_u16(), response.text().await?),
        (
            501,
            "no scripted response for DELETE /instances/1".to_string()
        )
    );
    Ok(())
}

#[tokio::test]
async fn answers_in_the_scripted_order_when_a_request_line_has_several_responses()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond("GET /instances/1", 200, "PROVISIONING");
    server.respond("GET /instances/1", 200, "RUNNING");
    let url = format!("{}/instances/1", server.get_url());
    let client = HttpClient::new();

    // When
    let first = client.get(&url).send().await?.text().await?;
    let second = client.get(&url).send().await?.text().await?;

    // Then
    assert_eq!(
        (first, second),
        ("PROVISIONING".to_string(), "RUNNING".to_string())
    );
    Ok(())
}

#[tokio::test]
async fn keeps_answering_with_the_last_response_when_the_script_is_exhausted()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond("GET /instances/1", 200, "PROVISIONING");
    server.respond("GET /instances/1", 200, "RUNNING");
    let url = format!("{}/instances/1", server.get_url());
    let client = HttpClient::new();
    client.get(&url).send().await?;
    client.get(&url).send().await?;

    // When
    let third = client.get(&url).send().await?.text().await?;

    // Then
    assert_eq!(third, "RUNNING");
    Ok(())
}

#[tokio::test]
async fn records_the_method_path_and_body_of_each_request() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let client = HttpClient::new();

    // When
    client
        .post(format!("{}/instances", server.get_url()))
        .body(r#"{"shape":"small"}"#)
        .send()
        .await?;
    client
        .get(format!("{}/instances?state=RUNNING", server.get_url()))
        .send()
        .await?;

    // Then
    assert_eq!(
        server.requests_received(),
        [
            ReceivedRequest {
                method: "POST".to_string(),
                path: "/instances".to_string(),
                body: r#"{"shape":"small"}"#.to_string(),
            },
            ReceivedRequest {
                method: "GET".to_string(),
                path: "/instances?state=RUNNING".to_string(),
                body: String::new(),
            },
        ]
    );
    Ok(())
}

#[tokio::test]
async fn returns_only_the_requests_of_a_method_when_asked_for_that_method()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let client = HttpClient::new();
    client
        .get(format!("{}/instances", server.get_url()))
        .send()
        .await?;
    client
        .put(format!("{}/instances/1", server.get_url()))
        .body("stop")
        .send()
        .await?;

    // When
    let puts = server.requests_received_with_method("PUT");

    // Then
    assert_eq!(
        puts,
        [ReceivedRequest {
            method: "PUT".to_string(),
            path: "/instances/1".to_string(),
            body: "stop".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn answers_with_the_response_scripted_for_the_body_when_the_body_contains_the_fragment()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains("POST /", "Action=DescribeRegions&", 200, "regions");
    server.respond_when_body_contains("POST /", "Action=DescribeVpcs&", 200, "networks");

    // When
    let response = HttpClient::new()
        .post(format!("{}/", server.get_url()))
        .body("Action=DescribeVpcs&Version=2016-11-15")
        .send()
        .await?;

    // Then
    assert_eq!(
        (response.status().as_u16(), response.text().await?),
        (200, "networks".to_string())
    );
    Ok(())
}

#[tokio::test]
async fn falls_back_to_the_response_of_the_request_line_when_no_fragment_is_in_the_body()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains("POST /", "Action=DescribeRegions&", 200, "regions");
    server.respond("POST /", 200, "anything else");

    // When
    let response = HttpClient::new()
        .post(format!("{}/", server.get_url()))
        .body("Action=DescribeVpcs&Version=2016-11-15")
        .send()
        .await?;

    // Then
    assert_eq!(response.text().await?, "anything else");
    Ok(())
}

#[tokio::test]
async fn ignores_a_body_fragment_scripted_for_another_request_line()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains("POST /other", "Action=DescribeVpcs&", 200, "networks");

    // When
    let response = HttpClient::new()
        .post(format!("{}/", server.get_url()))
        .body("Action=DescribeVpcs&Version=2016-11-15")
        .send()
        .await?;

    // Then
    assert_eq!(
        (response.status().as_u16(), response.text().await?),
        (501, "no scripted response for POST /".to_string())
    );
    Ok(())
}

#[tokio::test]
async fn answers_in_the_scripted_order_when_a_body_fragment_has_several_responses()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_when_body_contains("POST /", "Action=DescribeInstances&", 200, "pending");
    server.respond_when_body_contains("POST /", "Action=DescribeInstances&", 200, "running");
    let url = format!("{}/", server.get_url());
    let client = HttpClient::new();

    // When
    let first = client
        .post(&url)
        .body("Action=DescribeInstances&Version=2016-11-15")
        .send()
        .await?
        .text()
        .await?;
    let second = client
        .post(&url)
        .body("Action=DescribeInstances&Version=2016-11-15")
        .send()
        .await?
        .text()
        .await?;
    let third = client
        .post(&url)
        .body("Action=DescribeInstances&Version=2016-11-15")
        .send()
        .await?
        .text()
        .await?;

    // Then
    assert_eq!(
        (first, second, third),
        (
            "pending".to_string(),
            "running".to_string(),
            "running".to_string()
        )
    );
    Ok(())
}

#[tokio::test]
async fn returns_only_the_requests_holding_a_fragment_when_asked_for_that_fragment()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let client = HttpClient::new();
    client
        .post(format!("{}/", server.get_url()))
        .body("Action=DescribeVpcs&Version=2016-11-15")
        .send()
        .await?;
    client
        .post(format!("{}/", server.get_url()))
        .body("Action=CreateVpc&Version=2016-11-15")
        .send()
        .await?;

    // When
    let creations = server.requests_received_with_body_containing("Action=CreateVpc&");

    // Then
    assert_eq!(
        creations,
        [ReceivedRequest {
            method: "POST".to_string(),
            path: "/".to_string(),
            body: "Action=CreateVpc&Version=2016-11-15".to_string(),
        }]
    );
    Ok(())
}

#[tokio::test]
async fn answers_when_a_wildcard_stands_for_one_path_segment() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond("GET /groups/*/machines/server-*?version=1", 200, "found");

    // When
    let response = HttpClient::new()
        .get(format!(
            "{}/groups/europe/machines/server-0a1b?version=1",
            server.get_url()
        ))
        .send()
        .await?;

    // Then
    assert_eq!(response.text().await?, "found");
    Ok(())
}

#[tokio::test]
async fn does_not_answer_when_a_wildcard_would_have_to_span_two_path_segments()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond("GET /machines/*", 200, "found");

    // When
    let response = HttpClient::new()
        .get(format!("{}/machines/server-1/disks", server.get_url()))
        .send()
        .await?;

    // Then
    assert_eq!(response.status().as_u16(), 501);
    Ok(())
}

#[tokio::test]
async fn prefers_the_exact_request_line_when_a_wildcard_also_matches()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond("GET /machines/*", 200, "any machine");
    server.respond("GET /machines/server-1", 200, "that machine");

    // When
    let response = HttpClient::new()
        .get(format!("{}/machines/server-1", server.get_url()))
        .send()
        .await?;

    // Then
    assert_eq!(response.text().await?, "that machine");
    Ok(())
}

#[tokio::test]
async fn sends_the_scripted_header_with_the_response() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond_with_header(
        "DELETE /machines/server-1",
        202,
        ("Operation-Location", "/operations/7"),
        "",
    );

    // When
    let response = HttpClient::new()
        .delete(format!("{}/machines/server-1", server.get_url()))
        .send()
        .await?;

    // Then
    assert_eq!(
        response
            .headers()
            .get("operation-location")
            .and_then(|value| value.to_str().ok()),
        Some("/operations/7")
    );
    Ok(())
}

#[tokio::test]
async fn records_the_values_of_a_request_header_whatever_its_case()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    let client = HttpClient::new();
    client
        .get(format!("{}/machines", server.get_url()))
        .header("Authorization", "Bearer first")
        .send()
        .await?;
    client
        .get(format!("{}/machines", server.get_url()))
        .header("Authorization", "Bearer second")
        .send()
        .await?;

    // When
    let values = server.header_values_received("authorization");

    // Then
    assert_eq!(values, ["Bearer first", "Bearer second"]);
    Ok(())
}
