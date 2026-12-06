use super::*;

mod wildcard {
    use super::*;

    #[test]
    fn matches_when_the_pattern_is_the_action_itself() {
        // When
        let is_match =
            wildcard_matches("Microsoft.Compute/skus/read", "Microsoft.Compute/skus/read");

        // Then
        assert!(is_match);
    }

    #[test]
    fn matches_when_a_wildcard_stands_for_several_path_segments() {
        // When
        let is_match = wildcard_matches(
            "Microsoft.Network/*/read",
            "Microsoft.Network/virtualNetworks/subnets/read",
        );

        // Then
        assert!(is_match);
    }

    #[test]
    fn matches_when_a_wildcard_stands_for_nothing() {
        // When
        let is_match = wildcard_matches(
            "Microsoft.Compute/skus/read*",
            "Microsoft.Compute/skus/read",
        );

        // Then
        assert!(is_match);
    }

    #[test]
    fn matches_when_the_text_after_the_wildcard_first_appears_too_early() {
        // When
        let is_match = wildcard_matches("*/read", "Microsoft.Compute/readers/read");

        // Then
        assert!(is_match);
    }

    #[test]
    fn matches_when_the_pattern_has_two_wildcards() {
        // When
        let is_match = wildcard_matches(
            "Microsoft.*/virtualMachines/*",
            "Microsoft.Compute/virtualMachines/delete",
        );

        // Then
        assert!(is_match);
    }

    #[test]
    fn does_not_match_when_the_action_continues_after_the_pattern() {
        // When
        let is_match = wildcard_matches("Microsoft.Compute/skus", "Microsoft.Compute/skus/read");

        // Then
        assert!(!is_match);
    }

    #[test]
    fn does_not_match_when_the_pattern_continues_after_the_action() {
        // When
        let is_match = wildcard_matches(
            "Microsoft.Compute/skus/read/all",
            "Microsoft.Compute/skus/read",
        );

        // Then
        assert!(!is_match);
    }

    #[test]
    fn does_not_match_when_the_text_after_the_wildcard_is_missing() {
        // When
        let is_match = wildcard_matches(
            "Microsoft.Network/*/write",
            "Microsoft.Network/virtualNetworks/read",
        );

        // Then
        assert!(!is_match);
    }

    #[test]
    fn does_not_match_when_the_pattern_is_empty() {
        // When
        let is_match = wildcard_matches("", "Microsoft.Compute/skus/read");

        // Then
        assert!(!is_match);
    }
}
