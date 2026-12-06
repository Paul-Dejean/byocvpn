use byocvpn_app::ProviderCredentials;
use byocvpn_aws::AwsCredentials;
use byocvpn_azure::AzureCredentials;
use byocvpn_gcp::GcpCredentials;
use byocvpn_infra_test_support::ScriptedHttpServer;
use byocvpn_oracle::OracleCredentials;

pub const SERVICE_ACCOUNT_JSON: &str =
    include_str!("../../../infra/gcp/tests/fixtures/test_service_account.json");

pub fn build_aws_credentials() -> ProviderCredentials {
    ProviderCredentials::Aws(AwsCredentials {
        access_key_id: "AKIAIOSFODNN7EXAMPLE".to_string(),
        secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_string(),
    })
}

pub fn build_azure_credentials() -> ProviderCredentials {
    ProviderCredentials::Azure(AzureCredentials {
        subscription_id: "11111111-2222-3333-4444-555555555555".to_string(),
        tenant_id: "66666666-7777-8888-9999-000000000000".to_string(),
        application_id: "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee".to_string(),
        secret_value: "azure-secret-value".to_string(),
    })
}

pub fn build_gcp_credentials() -> ProviderCredentials {
    ProviderCredentials::Gcp(GcpCredentials {
        project_id: "byocvpn-project".to_string(),
        service_account_json: SERVICE_ACCOUNT_JSON.to_string(),
    })
}

pub fn build_oracle_credentials() -> ProviderCredentials {
    ProviderCredentials::Oracle(OracleCredentials {
        tenancy_ocid: "ocid1.tenancy.oc1..tenancy".to_string(),
        user_ocid: "ocid1.user.oc1..user".to_string(),
        fingerprint: "12:34:56:78:9a:bc:de:f0:12:34:56:78:9a:bc:de:f0".to_string(),
        private_key_pem: "-----BEGIN PRIVATE KEY-----\nMIIBVQIBADANBgkq\n-----END PRIVATE KEY-----"
            .to_string(),
        region: "eu-paris-1".to_string(),
    })
}

pub fn script_aws_account(server: &ScriptedHttpServer) {
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
}
