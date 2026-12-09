use pretty_assertions::assert_eq;

use super::*;

#[test]
fn carries_both_addresses_when_the_instance_has_both() {
    // Given
    let instance = InstanceInfo {
        id: "i-0123456789abcdef0".to_string(),
        region: "eu-west-3".to_string(),
        provider: CloudProviderName::Aws,
        public_ip_v4: "203.0.113.10".to_string(),
        public_ip_v6: "2001:db8::10".to_string(),
        ..build_instance()
    };

    // When
    let target = ConnectTarget::for_instance(&instance);

    // Then
    assert_eq!(
        target,
        ConnectTarget {
            provider: CloudProviderName::Aws,
            region: "eu-west-3".to_string(),
            instance_id: "i-0123456789abcdef0".to_string(),
            public_ip_v4: Some("203.0.113.10".to_string()),
            public_ip_v6: Some("2001:db8::10".to_string()),
        }
    );
}

#[test]
fn has_no_ipv6_address_when_the_instance_has_none() {
    // Given
    let instance = InstanceInfo {
        id: "i-0123456789abcdef0".to_string(),
        region: "eu-west-3".to_string(),
        provider: CloudProviderName::Aws,
        public_ip_v4: "203.0.113.10".to_string(),
        public_ip_v6: String::new(),
        ..build_instance()
    };

    // When
    let target = ConnectTarget::for_instance(&instance);

    // Then
    assert_eq!(
        target,
        ConnectTarget {
            provider: CloudProviderName::Aws,
            region: "eu-west-3".to_string(),
            instance_id: "i-0123456789abcdef0".to_string(),
            public_ip_v4: Some("203.0.113.10".to_string()),
            public_ip_v6: None,
        }
    );
}

#[test]
fn has_no_ipv4_address_when_the_instance_has_none() {
    // Given
    let instance = InstanceInfo {
        id: "i-0123456789abcdef0".to_string(),
        region: "eu-west-3".to_string(),
        provider: CloudProviderName::Aws,
        public_ip_v4: String::new(),
        public_ip_v6: "2001:db8::10".to_string(),
        ..build_instance()
    };

    // When
    let target = ConnectTarget::for_instance(&instance);

    // Then
    assert_eq!(
        target,
        ConnectTarget {
            provider: CloudProviderName::Aws,
            region: "eu-west-3".to_string(),
            instance_id: "i-0123456789abcdef0".to_string(),
            public_ip_v4: None,
            public_ip_v6: Some("2001:db8::10".to_string()),
        }
    );
}

#[test]
fn keeps_every_field_when_built_from_a_connected_instance() {
    // Given
    let connected_instance = ConnectedInstance {
        instance_id: "i-0123456789abcdef0".to_string(),
        public_ip_v4: Some("203.0.113.10".to_string()),
        public_ip_v6: None,
        region: "eu-west-3".to_string(),
        provider: CloudProviderName::Aws,
    };

    // When
    let target = ConnectTarget::from(connected_instance);

    // Then
    assert_eq!(
        target,
        ConnectTarget {
            provider: CloudProviderName::Aws,
            region: "eu-west-3".to_string(),
            instance_id: "i-0123456789abcdef0".to_string(),
            public_ip_v4: Some("203.0.113.10".to_string()),
            public_ip_v6: None,
        }
    );
}
