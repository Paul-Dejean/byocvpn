use std::{error::Error as StdError, result::Result as StdResult};

use pretty_assertions::assert_eq;

use super::*;

fn build_credentials() -> OracleCredentials {
    OracleCredentials {
        tenancy_ocid: "ocid1.tenancy.oc1..example".to_string(),
        user_ocid: "ocid1.user.oc1..example".to_string(),
        fingerprint: "aa:bb:cc:dd".to_string(),
        private_key_pem: include_str!("../../tests/fixtures/test_signing_key.pem").to_string(),
        region: "eu-frankfurt-1".to_string(),
    }
}

#[test]
fn signs_the_target_host_and_date_when_the_request_has_no_body() -> StdResult<(), Box<dyn StdError>>
{
    // Given
    let credentials = build_credentials();

    // When
    let headers = build_signed_headers(
        &credentials,
        &Method::GET,
        "iaas.eu-paris-1.oraclecloud.com",
        "/20160918/instances",
        "Thu, 01 Jan 2026 00:00:00 GMT",
        None,
    )?;

    // Then
    assert_eq!(
        headers.authorization,
        r#"Signature version="1",keyId="ocid1.tenancy.oc1..example/ocid1.user.oc1..example/aa:bb:cc:dd",algorithm="rsa-sha256",headers="(request-target) host date",signature="U/mpG9fFRaPOg2QBfsuEk4J2SOpZL8g/2wbbSELcQ0nvh74tJ/eGm2ouFzN8a7IGqi10G5C371s/F+2fJy/p6iz6NlWQFNyZpZ+wdSDFp3Ce1GZ6/f/ZQ8B+uBIS0VdLX9qveupz+1TuRbB1EIi7Ahr4T+wTT8Zb0eagY70yhL2luD7uFZ2sPcj/6bC6wLoz07a8v+xNSysjaNh3w0SzQYCRK6wVwlOOxtLdWRT4FVujo44DEo6YYCGJ6WL8MUyWZx6qCDBDF92SyoN2DaX0F7JMja/RuPciljUPvnoXoR4lOm2Oijnn/CMEJ+QPqKL3YBmOyq34YzBLXiYp6L9bMw==""#
    );
    Ok(())
}

#[test]
fn signs_the_digest_type_and_length_of_the_body_when_the_request_has_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let credentials = build_credentials();

    // When
    let headers = build_signed_headers(
        &credentials,
        &Method::POST,
        "iaas.eu-paris-1.oraclecloud.com",
        "/20160918/instances",
        "Thu, 01 Jan 2026 00:00:00 GMT",
        Some(br#"{"regionKey":"CDG"}"#),
    )?;

    // Then
    assert_eq!(
        headers.authorization,
        r#"Signature version="1",keyId="ocid1.tenancy.oc1..example/ocid1.user.oc1..example/aa:bb:cc:dd",algorithm="rsa-sha256",headers="(request-target) host date x-content-sha256 content-type content-length",signature="J1NAABMGfdJXRmNKK4E23sSEkBDIT7PrvKc/kZl6w0d09hFq/L8G3C/KMKgKwJvj9o7LCUAmKelh2/LjLflYp/4bUCYM11jVJalJ3615cKkBOEmgzqoHAtv9aJ1pua5JXd9VM9kSsrPJAvzoIhRXMcnu2dC7deq8F+ftzcGw518VrdTMrz5TTCygN/mYNxDAcGpK8KWdwrp0M2IedzEz7k9DIrX0D4AB6x9SmNXAl5jC0aTfRXx4qcC691xIeLt8Dys2BQ/+ogqvJWuJIrpI2YrpNDVS6efjSV5dyOnTUdoTtDPyP42jNPdsbOkSvxgNpL9KAxcdC2jbkapHT+0Niw==""#
    );
    Ok(())
}

#[test]
fn returns_the_sha256_digest_of_the_body_when_the_request_has_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let credentials = build_credentials();

    // When
    let headers = build_signed_headers(
        &credentials,
        &Method::POST,
        "iaas.eu-paris-1.oraclecloud.com",
        "/20160918/instances",
        "Thu, 01 Jan 2026 00:00:00 GMT",
        Some(br#"{"regionKey":"CDG"}"#),
    )?;

    // Then
    assert_eq!(
        headers.content_sha256,
        Some("rH6iv+rbJJ1G3PCRnac3JZ0Vjn0Mku4QdlQeDesYDRE=".to_string())
    );
    Ok(())
}

#[test]
fn returns_no_body_digest_when_the_request_has_no_body() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let credentials = build_credentials();

    // When
    let headers = build_signed_headers(
        &credentials,
        &Method::GET,
        "iaas.eu-paris-1.oraclecloud.com",
        "/20160918/instances",
        "Thu, 01 Jan 2026 00:00:00 GMT",
        None,
    )?;

    // Then
    assert_eq!(headers.content_sha256, None);
    Ok(())
}

#[test]
fn fails_when_the_private_key_is_not_a_pkcs8_key() {
    // Given
    let credentials = OracleCredentials {
        private_key_pem: "not a key".to_string(),
        ..build_credentials()
    };

    // When
    let message = build_signed_headers(
        &credentials,
        &Method::GET,
        "iaas.eu-paris-1.oraclecloud.com",
        "/20160918/instances",
        "Thu, 01 Jan 2026 00:00:00 GMT",
        None,
    )
    .err()
    .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "invalid private key");
}
