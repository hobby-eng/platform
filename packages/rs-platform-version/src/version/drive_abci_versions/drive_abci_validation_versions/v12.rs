use super::v11::DRIVE_ABCI_VALIDATION_VERSIONS_V11;
use super::{DriveAbciStateTransitionValidationVersions, DriveAbciValidationVersions};

/// Drive ABCI validation versions 12. Differs from v11 in `data_contract_reference_validation`
/// 1: on contract create it also checks each leaf of the contract's shared roles
/// (`config.roles`) that names another contract against that contract's stored state, as a
/// cross-contract `refersTo` is checked. Roles are frozen on update, so an update re-checks
/// none.
///
/// No protocol version selects it: only the mock version exercising document permissions
/// (`TEST_PLATFORM_V5`) does.
pub const DRIVE_ABCI_VALIDATION_VERSIONS_V12: DriveAbciValidationVersions =
    DriveAbciValidationVersions {
        state_transitions: DriveAbciStateTransitionValidationVersions {
            data_contract_reference_validation: 1, // changed: also checks the leaves of shared roles naming another contract, on contract create
            ..DRIVE_ABCI_VALIDATION_VERSIONS_V11.state_transitions
        },
        ..DRIVE_ABCI_VALIDATION_VERSIONS_V11
    };
