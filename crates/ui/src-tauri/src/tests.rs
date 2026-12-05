use super::*;

#[test]
fn writes_the_typescript_bindings_when_the_commands_are_exported()
-> Result<(), specta_typescript::Error> {
    // Given
    let specta_builder = build_specta_builder();

    // When
    let outcome = export_typescript_bindings(&specta_builder);

    // Then
    outcome
}
