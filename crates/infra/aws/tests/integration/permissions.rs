use std::{error::Error as StdError, result::Result as StdResult};

use byocvpn_core::cloud_provider::CloudProvider;
use byocvpn_infra_test_support::ScriptedHttpServer;
use pretty_assertions::assert_eq;

use crate::support::{build_provider, decode_form, select_fields};

#[tokio::test]
async fn reports_every_required_permission_as_granted_when_the_simulation_allows_them_all()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>false</IsTruncated><EvaluationResults><member><EvalActionName>ec2:RunInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:TerminateInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateVpc</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeVpcs</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSubnet</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSubnets</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:ModifySubnetAttribute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSecurityGroup</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSecurityGroups</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:AuthorizeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:RevokeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateTags</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeAvailabilityZones</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:AttachInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInternetGateways</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateRoute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRouteTables</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRegions</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ssm:GetParameter</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>pricing:GetProducts</EvalActionName><EvalDecision>allowed</EvalDecision></member></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    let provider = build_provider(&server);

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .map(|status| (status.permission.as_str(), status.granted))
            .collect::<Vec<(&str, bool)>>(),
        [
            ("ec2:RunInstances", true),
            ("ec2:TerminateInstances", true),
            ("ec2:DescribeInstances", true),
            ("ec2:CreateVpc", true),
            ("ec2:DescribeVpcs", true),
            ("ec2:CreateSubnet", true),
            ("ec2:DescribeSubnets", true),
            ("ec2:ModifySubnetAttribute", true),
            ("ec2:CreateSecurityGroup", true),
            ("ec2:DescribeSecurityGroups", true),
            ("ec2:AuthorizeSecurityGroupIngress", true),
            ("ec2:RevokeSecurityGroupIngress", true),
            ("ec2:CreateTags", true),
            ("ec2:DescribeAvailabilityZones", true),
            ("ec2:CreateInternetGateway", true),
            ("ec2:AttachInternetGateway", true),
            ("ec2:DescribeInternetGateways", true),
            ("ec2:CreateRoute", true),
            ("ec2:DescribeRouteTables", true),
            ("ec2:DescribeRegions", true),
            ("ssm:GetParameter", true),
            ("pricing:GetProducts", true),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn reports_a_permission_as_missing_when_the_simulation_denies_it()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>false</IsTruncated><EvaluationResults><member><EvalActionName>ec2:RunInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:TerminateInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateVpc</EvalActionName><EvalDecision>implicitDeny</EvalDecision></member><member><EvalActionName>ec2:DescribeVpcs</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSubnet</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSubnets</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:ModifySubnetAttribute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSecurityGroup</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSecurityGroups</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:AuthorizeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:RevokeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateTags</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeAvailabilityZones</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:AttachInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInternetGateways</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateRoute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRouteTables</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRegions</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ssm:GetParameter</EvalActionName><EvalDecision>explicitDeny</EvalDecision></member><member><EvalActionName>pricing:GetProducts</EvalActionName><EvalDecision>allowed</EvalDecision></member></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    let provider = build_provider(&server);

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        ["ec2:CreateVpc", "ssm:GetParameter"]
    );
    Ok(())
}

#[tokio::test]
async fn reports_a_permission_as_missing_when_the_simulation_does_not_mention_it()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>false</IsTruncated><EvaluationResults><member><EvalActionName>ec2:RunInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:TerminateInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateVpc</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeVpcs</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSubnet</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSubnets</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:ModifySubnetAttribute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSecurityGroup</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSecurityGroups</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:AuthorizeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:RevokeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateTags</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeAvailabilityZones</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:AttachInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInternetGateways</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateRoute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRouteTables</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRegions</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ssm:GetParameter</EvalActionName><EvalDecision>allowed</EvalDecision></member></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    let provider = build_provider(&server);

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        ["pricing:GetProducts"]
    );
    Ok(())
}

#[tokio::test]
async fn reads_every_page_when_the_simulation_is_truncated() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>true</IsTruncated><Marker>page-2</Marker><EvaluationResults><member><EvalActionName>ec2:RunInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:TerminateInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateVpc</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeVpcs</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSubnet</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSubnets</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:ModifySubnetAttribute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSecurityGroup</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSecurityGroups</EvalActionName><EvalDecision>allowed</EvalDecision></member></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>false</IsTruncated><EvaluationResults><member><EvalActionName>ec2:AuthorizeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:RevokeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateTags</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeAvailabilityZones</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:AttachInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInternetGateways</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateRoute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRouteTables</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRegions</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ssm:GetParameter</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>pricing:GetProducts</EvalActionName><EvalDecision>allowed</EvalDecision></member></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    let provider = build_provider(&server);

    // When
    let permissions = provider.verify_permissions().await?;

    // Then
    assert_eq!(
        permissions
            .iter()
            .filter(|status| !status.granted)
            .map(|status| status.permission.as_str())
            .collect::<Vec<&str>>(),
        Vec::<&str>::new()
    );
    Ok(())
}

#[tokio::test]
async fn asks_for_the_next_page_with_the_marker_of_the_previous_one()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>true</IsTruncated><Marker>page-2</Marker><EvaluationResults><member><EvalActionName>ec2:RunInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:TerminateInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInstances</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateVpc</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeVpcs</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSubnet</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSubnets</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:ModifySubnetAttribute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateSecurityGroup</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeSecurityGroups</EvalActionName><EvalDecision>allowed</EvalDecision></member></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>false</IsTruncated><EvaluationResults><member><EvalActionName>ec2:AuthorizeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:RevokeSecurityGroupIngress</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateTags</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeAvailabilityZones</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:AttachInternetGateway</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeInternetGateways</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:CreateRoute</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRouteTables</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ec2:DescribeRegions</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>ssm:GetParameter</EvalActionName><EvalDecision>allowed</EvalDecision></member><member><EvalActionName>pricing:GetProducts</EvalActionName><EvalDecision>allowed</EvalDecision></member></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.verify_permissions().await?;

    // Then
    assert_eq!(
        server
            .requests_received_with_body_containing("Action=SimulatePrincipalPolicy&")
            .iter()
            .map(|request| select_fields(&decode_form(&request.body), &["Marker"]))
            .collect::<Vec<Vec<String>>>(),
        [vec![], vec!["Marker=page-2".to_string()]]
    );
    Ok(())
}

#[tokio::test]
async fn simulates_the_policies_of_the_user_behind_the_credentials()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>false</IsTruncated><EvaluationResults></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.verify_permissions().await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=SimulatePrincipalPolicy&");
    let form = decode_form(&requests.first().ok_or("no simulation request")?.body);
    assert_eq!(
        select_fields(&form, &["PolicySourceArn"]),
        ["PolicySourceArn=arn:aws:iam::123456789012:user/deployer"]
    );
    Ok(())
}

#[tokio::test]
async fn simulates_the_policies_of_the_role_when_the_credentials_belong_to_a_role_session()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:sts::123456789012:assumed-role/Deployer/session-1</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        200,
        "<SimulatePrincipalPolicyResponse><SimulatePrincipalPolicyResult><IsTruncated>false</IsTruncated><EvaluationResults></EvaluationResults></SimulatePrincipalPolicyResult></SimulatePrincipalPolicyResponse>",
    );
    let provider = build_provider(&server);

    // When
    provider.verify_permissions().await?;

    // Then
    let requests = server.requests_received_with_body_containing("Action=SimulatePrincipalPolicy&");
    let form = decode_form(&requests.first().ok_or("no simulation request")?.body);
    assert_eq!(
        select_fields(&form, &["PolicySourceArn"]),
        ["PolicySourceArn=arn:aws:iam::123456789012:role/Deployer"]
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_credentials_are_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        403,
        "<ErrorResponse><Error><Type>Sender</Type><Code>InvalidClientTokenId</Code><Message>The security token included in the request is invalid.</Message></Error><RequestId>request-1</RequestId></ErrorResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .verify_permissions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "sts:GetCallerIdentity rejected with InvalidClientTokenId: The security token included in the request is invalid."
    );
    Ok(())
}

#[tokio::test]
async fn fails_with_the_message_of_the_cloud_when_the_simulation_is_refused()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Arn>arn:aws:iam::123456789012:user/deployer</Arn><UserId>AIDAEXAMPLE</UserId><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    server.respond(
        "POST /iam.us-east-1/",
        403,
        "<ErrorResponse><Error><Type>Sender</Type><Code>AccessDenied</Code><Message>User is not authorized to perform iam:SimulatePrincipalPolicy</Message></Error><RequestId>request-1</RequestId></ErrorResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .verify_permissions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(
        message,
        "iam:SimulatePrincipalPolicy rejected with AccessDenied: User is not authorized to perform iam:SimulatePrincipalPolicy"
    );
    Ok(())
}

#[tokio::test]
async fn fails_when_the_identity_has_no_arn() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let server = ScriptedHttpServer::start().await?;
    server.respond(
        "POST /sts.us-east-1/",
        200,
        "<GetCallerIdentityResponse><GetCallerIdentityResult><Account>123456789012</Account></GetCallerIdentityResult></GetCallerIdentityResponse>",
    );
    let provider = build_provider(&server);

    // When
    let message = provider
        .verify_permissions()
        .await
        .err()
        .map_or_else(String::new, |error| error.to_string());

    // Then
    assert_eq!(message, "caller identity is missing arn");
    Ok(())
}
