mod rejection;

use std::io::{Error as IoError, ErrorKind as IoErrorKind};

use pretty_assertions::assert_eq;

use super::*;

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
