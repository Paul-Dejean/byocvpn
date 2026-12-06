use super::*;

mod pem_normalization {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn keeps_a_clean_key_as_it_is() {
        // When
        let normalized =
            normalize_pem("-----BEGIN PRIVATE KEY-----\nMIIEvQ\n-----END PRIVATE KEY-----");

        // Then
        assert_eq!(
            normalized,
            "-----BEGIN PRIVATE KEY-----\nMIIEvQ\n-----END PRIVATE KEY-----"
        );
    }

    #[test]
    fn uses_unix_line_endings_when_the_key_was_pasted_from_windows() {
        // When
        let normalized =
            normalize_pem("-----BEGIN PRIVATE KEY-----\r\nMIIEvQ\r\n-----END PRIVATE KEY-----\r\n");

        // Then
        assert_eq!(
            normalized,
            "-----BEGIN PRIVATE KEY-----\nMIIEvQ\n-----END PRIVATE KEY-----"
        );
    }

    #[test]
    fn drops_the_text_before_the_key_when_the_whole_file_was_pasted() {
        // When
        let normalized = normalize_pem(
            "Bag Attributes\nfriendlyName: oci\n-----BEGIN PRIVATE KEY-----\nMIIEvQ\n-----END PRIVATE KEY-----\n",
        );

        // Then
        assert_eq!(
            normalized,
            "-----BEGIN PRIVATE KEY-----\nMIIEvQ\n-----END PRIVATE KEY-----"
        );
    }

    #[test]
    fn drops_the_text_after_the_key_when_the_file_has_a_trailer() {
        // When
        let normalized = normalize_pem(
            "-----BEGIN PRIVATE KEY-----\nMIIEvQ\n-----END PRIVATE KEY-----\nOCI_API_KEY\n",
        );

        // Then
        assert_eq!(
            normalized,
            "-----BEGIN PRIVATE KEY-----\nMIIEvQ\n-----END PRIVATE KEY-----"
        );
    }

    #[test]
    fn trims_the_text_when_it_holds_no_key() {
        // When
        let normalized = normalize_pem("  not a key \n");

        // Then
        assert_eq!(normalized, "not a key");
    }
}
