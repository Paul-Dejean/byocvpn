use std::io::{Error as IoError, ErrorKind as IoErrorKind};

use pretty_assertions::assert_eq;

use super::*;

mod rejection {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn shows_the_code_and_the_message_when_the_cloud_gives_both() {
        // When
        let description = describe_rejection(Some("AuthFailure"), Some("Not allowed"), 401);

        // Then
        assert_eq!(description, "AuthFailure: Not allowed");
    }

    #[test]
    fn shows_the_code_and_the_http_status_when_the_cloud_gives_no_message() {
        // When
        let description = describe_rejection(Some("AuthFailure"), None, 401);

        // Then
        assert_eq!(description, "AuthFailure (HTTP 401)");
    }

    #[test]
    fn shows_the_http_status_and_the_message_when_the_cloud_gives_no_code() {
        // When
        let description = describe_rejection(None, Some("Not allowed"), 401);

        // Then
        assert_eq!(description, "HTTP 401: Not allowed");
    }

    #[test]
    fn shows_only_the_http_status_when_the_cloud_gives_neither() {
        // When
        let description = describe_rejection(None, None, 401);

        // Then
        assert_eq!(description, "HTTP 401");
    }
}

#[test]
fn names_the_operation_and_each_cause_when_aws_cannot_be_reached() {
    // Given
    let sdk_error = SdkError::<DescribeRegionsError>::timeout_error(IoError::new(
        IoErrorKind::TimedOut,
        "no answer after 30 seconds",
    ));

    // When
    let message = convert_sdk_error("ec2:DescribeRegions", sdk_error).to_string();

    // Then
    assert_eq!(
        message,
        "ec2:DescribeRegions could not reach AWS: request has timed out: no answer after 30 seconds"
    );
}
