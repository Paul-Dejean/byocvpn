use pretty_assertions::assert_eq;

use super::*;

#[test]
fn keeps_the_arn_unchanged_when_the_caller_is_a_user() {
    // When
    let source_arn = build_policy_source_arn("arn:aws:iam::123456789012:user/byocvpn");

    // Then
    assert_eq!(source_arn, "arn:aws:iam::123456789012:user/byocvpn");
}

#[test]
fn converts_the_session_arn_to_its_role_arn_when_the_caller_assumed_a_role() {
    // When
    let source_arn =
        build_policy_source_arn("arn:aws:sts::123456789012:assumed-role/Deployer/session-1");

    // Then
    assert_eq!(source_arn, "arn:aws:iam::123456789012:role/Deployer");
}
