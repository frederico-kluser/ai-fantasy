//! Local identifiers are fabricated entirely in memory.

use super::*;

fn id(n: u8) -> LocalId {
    LocalId::new([n; 16]).unwrap()
}
fn cuda(n: u8) -> Adapter {
    Adapter::Nvidia {
        id: id(n),
        device: n.into(),
        reference: true,
    }
}

#[test]
fn given_an_integrated_card_and_the_reference_when_selecting_then_only_cuda_is_considered() {
    let chosen = pick(&[Adapter::Integrated, cuda(7)], None).unwrap();

    assert_eq!(chosen.id, id(7));
}

#[test]
fn given_two_matching_cards_when_reversed_then_the_explicit_identity_is_stable() {
    let first = pick(&[cuda(1), cuda(2)], Some(id(1))).unwrap();
    let other = pick(&[cuda(2), cuda(1)], Some(id(1))).unwrap();

    assert_eq!(first, other);
}

#[test]
fn given_changed_ordinals_when_the_identity_matches_then_the_new_handle_is_selected() {
    let changed = Adapter::Nvidia {
        id: id(2),
        device: 9,
        reference: true,
    };

    assert_eq!(
        pick(&[changed, Adapter::Integrated], Some(id(2)))
            .unwrap()
            .device,
        9
    );
}

#[test]
fn given_a_hidden_selected_card_when_another_is_present_then_no_substitution_is_allowed() {
    assert_eq!(pick(&[cuda(4)], Some(id(5))), Err(Error::UnknownSelector));
}

#[test]
fn given_duplicate_device_ids_when_a_selector_is_present_then_the_ambiguity_is_rejected() {
    assert_eq!(
        pick(&[cuda(7), cuda(7)], Some(id(7))),
        Err(Error::Duplicate)
    );
}

#[test]
fn given_an_empty_list_when_selecting_then_missing_is_distinct_from_unavailable() {
    assert_eq!(pick(&[], None), Err(Error::NoDevice));
}

#[test]
fn given_an_integrated_card_alone_when_selecting_then_there_is_no_fallback() {
    assert_eq!(pick(&[Adapter::Integrated], None), Err(Error::NoDevice));
}

#[test]
fn given_two_reference_cards_when_no_selector_is_supplied_then_the_choice_is_ambiguous() {
    assert_eq!(pick(&[cuda(1), cuda(2)], None), Err(Error::Ambiguous));
}

#[test]
fn given_a_wrong_model_when_the_selector_matches_then_the_reference_requirement_wins() {
    let other = Adapter::Nvidia {
        id: id(8),
        device: 3,
        reference: false,
    };

    assert_eq!(pick(&[other, cuda(9)], Some(id(8))), Err(Error::Model));
}

#[test]
fn given_a_wrong_model_when_alone_then_it_is_never_accepted() {
    let other = Adapter::Nvidia {
        id: id(7),
        device: 1,
        reference: false,
    };

    assert_eq!(pick(&[other], None), Err(Error::Model));
}

fn uuid(n: u8) -> String {
    let pair = format!("{n:02x}");
    format!(
        "GPU-{}-{}-{}-{}-{}",
        pair.repeat(4),
        pair.repeat(2),
        pair.repeat(2),
        pair.repeat(2),
        pair.repeat(6)
    )
}

#[test]
fn given_a_canonical_local_selector_when_parsed_then_it_matches_the_raw_driver_bytes() {
    assert_eq!(LocalId::parse(&uuid(177)), Ok(id(177)));
}

#[test]
fn given_an_all_zero_id_when_parsing_then_implicit_default_is_impossible() {
    assert_eq!(LocalId::parse(&uuid(0)), Err(Error::InvalidSelector));
}

#[test]
fn given_only_a_prefix_when_parsing_then_the_identifier_is_not_unique_enough() {
    assert_eq!(LocalId::parse(&uuid(2)[..12]), Err(Error::InvalidSelector));
}

#[test]
fn given_malformed_hyphens_when_parsing_then_the_identifier_is_invalid() {
    assert_eq!(
        LocalId::parse(&uuid(8).replace('-', "_")),
        Err(Error::InvalidSelector)
    );
}

#[test]
fn given_full_length_non_hex_input_when_parsing_then_the_identifier_is_invalid() {
    assert_eq!(
        LocalId::parse(&uuid(3).replace('3', "z")),
        Err(Error::InvalidSelector)
    );
}

#[test]
fn given_a_private_identifier_when_debugged_then_the_bytes_and_text_are_redacted() {
    assert_eq!(format!("{:?}", id(212)), "LocalId([redacted])");
}

#[test]
fn given_a_selected_card_when_sent_over_a_private_pipe_then_no_text_identifier_is_used() {
    let mut pipe = Vec::new();
    id(6).send(&mut pipe).unwrap();

    assert_eq!(pipe.len(), 16);
    assert_eq!(LocalId::receive(&mut pipe.as_slice()), Ok(id(6)));
}

#[test]
fn given_a_truncated_private_pipe_when_reading_then_the_selection_is_refused() {
    assert_eq!(
        LocalId::receive(&mut [7u8; 15].as_slice()),
        Err(Error::Protocol)
    );
}

#[test]
fn given_reordered_cli_output_when_selecting_then_the_correct_local_id_is_retained() {
    let gpu = format!("{}, {}\n{}, other", uuid(17), MODEL, uuid(18));
    let reversed = format!("{}, other\n{}, {}", uuid(18), uuid(17), MODEL);

    assert_eq!(from_inventory(&gpu, None), Ok(id(17)));
    assert_eq!(from_inventory(&reversed, None), Ok(id(17)));
}

#[test]
fn given_a_truncated_device_row_when_resolving_then_inventory_is_invalid() {
    assert_eq!(from_inventory("truncated", None), Err(Error::Inventory));
}

#[test]
fn given_an_unknown_driver_failure_when_interpreting_then_only_the_numeric_status_is_reported() {
    assert_eq!(status(999), Err(Error::Driver(999)));
}

#[test]
fn given_driver_access_denied_when_enumerating_then_the_error_is_permission() {
    assert_eq!(status(800), Err(Error::Permission));
}

#[test]
fn given_a_missing_device_status_when_enumerating_then_the_error_is_absence() {
    assert_eq!(status(100), Err(Error::NoDevice));
}

#[test]
fn given_out_of_memory_when_querying_the_driver_then_it_cannot_be_reported_as_absence() {
    assert_eq!(status(2), Err(Error::Memory));
}

#[test]
fn given_a_driver_mismatch_when_initializing_then_the_driver_is_unavailable() {
    assert_eq!(status(803), Err(Error::Unavailable));
}

#[test]
fn given_a_missing_shared_library_when_loading_then_the_driver_is_unavailable() {
    assert!(matches!(
        bindings::unavailable_library(),
        Err(Error::Unavailable)
    ));
}

#[test]
fn given_an_incomplete_abi_when_loading_then_no_driver_function_is_called() {
    assert!(matches!(
        bindings::incomplete_library(),
        Err(Error::MissingSymbol)
    ));
}

mod profile;

#[test]
fn given_a_plus_sign_when_reading_an_octet_then_it_is_not_valid_hex() {
    assert_eq!(
        LocalId::parse(&uuid(3).replacen('0', "+", 1)),
        Err(Error::InvalidSelector)
    );
}

#[test]
fn given_a_duplicate_with_a_different_model_when_selecting_then_the_snapshot_is_invalid() {
    let other = Adapter::Nvidia {
        id: id(5),
        device: 2,
        reference: false,
    };
    assert_eq!(pick(&[other, cuda(5)], Some(id(5))), Err(Error::Duplicate));
}

#[test]
fn given_a_card_connector_when_discovering_intel_then_it_is_not_counted_twice() {
    assert!(is_card("card20"));
    assert!(!is_card("card"));
    assert!(!is_card("card0-eDP-1"));
    assert!(!is_card("renderD128"));
}

#[test]
fn given_a_missing_handle_when_reading_attributes_then_it_is_not_substituted() {
    assert_eq!(status(101), Err(Error::UnknownSelector));
}
