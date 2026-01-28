// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use sdv_oem_partition_updater_test_utils::FakeSystemProperties;
use sdv_oem_updater_impl::oem_update_state::UpdateState;
use sdv_oem_updater_impl::oem_updater_error::OemUpdaterError;
use sdv_oem_updater_impl::{MockMetadataWriter, OemUpdaterImpl, SystemProperties};
use std::sync::Arc;

const SLOT_A: &str = "a";
const SLOT_B: &str = "b";
const EMPTY_SLOT: &str = "";
const ACTIVE_OEM_SLOT_PROPERTY: &str = "persist.sdv.active_oem_slot";
const CURRENT_OEM_SLOT_PROPERTY: &str = "ro.sdv.current_oem_slot";
const OEM_UPDATE_STATE_PROPERTY: &str = "persist.sdv.oem_update_state";

mod tests {
    use super::*;

    fn setup_oem_updater_impl() -> (OemUpdaterImpl, Arc<FakeSystemProperties>) {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());

        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties
            .write(OEM_UPDATE_STATE_PROPERTY, UpdateState::Ready.into())
            .is_ok());

        (
            OemUpdaterImpl::new(
                Some(fake_system_properties.clone()),
                Some(get_mock_metadata_writer()),
            )
            .unwrap(),
            fake_system_properties,
        )
    }

    // LINT.IfChange(update_status_constructor)
    fn fake_reboot(fake_system_properties: Arc<FakeSystemProperties>) {
        match fake_system_properties.read(OEM_UPDATE_STATE_PROPERTY).unwrap().as_str() {
            "ActivePreReboot" => {
                assert!(fake_system_properties
                    .write(OEM_UPDATE_STATE_PROPERTY, UpdateState::ActivePostReboot.into())
                    .is_ok());
            }
            "RollbackReboot" => {
                assert!(fake_system_properties
                    .write(OEM_UPDATE_STATE_PROPERTY, UpdateState::Ready.into())
                    .is_ok());
            }
            _ => {}
        }
    }
    // LINT.ThenChange(/oem/oem_update_state.rs:update_status_constructor)

    fn get_mock_metadata_writer() -> Arc<MockMetadataWriter> {
        let mut mock_metadata_writer = MockMetadataWriter::new();
        mock_metadata_writer.expect_write_update_state().returning(|_, _| Ok(()));
        mock_metadata_writer.expect_write_active_slot().returning(|_| Ok(()));
        Arc::new(mock_metadata_writer)
    }

    #[test]
    fn test_prepare_success() {
        let (oem_updater_impl, _) = setup_oem_updater_impl();

        let writable_path = oem_updater_impl.prepare();

        assert_eq!(writable_path.unwrap().to_string_lossy(), "/oem_ab_updates");
    }

    #[test]
    fn test_activate_success() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());

        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(
            Some(fake_system_properties.clone()),
            Some(get_mock_metadata_writer()),
        )
        .unwrap();

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        let active_slot = fake_system_properties.read(ACTIVE_OEM_SLOT_PROPERTY);

        assert_eq!(active_slot.unwrap(), SLOT_B);
    }

    #[test]
    fn test_activate_failure() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());
        let oem_updater_impl =
            OemUpdaterImpl::new(Some(fake_system_properties), Some(get_mock_metadata_writer()))
                .unwrap();

        assert!(oem_updater_impl.activate().is_err());
    }

    #[test]
    fn test_get_active_slot_success() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl =
            OemUpdaterImpl::new(Some(fake_system_properties), Some(get_mock_metadata_writer()))
                .unwrap();

        let active_slot = oem_updater_impl.get_active_slot();

        assert_eq!(active_slot.unwrap().to_string(), SLOT_A);
    }

    #[test]
    fn test_get_active_slot_not_set() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(
            Some(fake_system_properties.clone()),
            Some(get_mock_metadata_writer()),
        )
        .unwrap();
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());

        assert!(oem_updater_impl.get_active_slot().is_err());
    }

    #[test]
    fn test_get_current_slot_success() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl =
            OemUpdaterImpl::new(Some(fake_system_properties), Some(get_mock_metadata_writer()))
                .unwrap();

        let current_slot = oem_updater_impl.get_current_slot();

        assert_eq!(current_slot.unwrap().to_string(), SLOT_A);
    }

    #[test]
    fn test_get_current_slot_not_set() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl =
            OemUpdaterImpl::new(Some(fake_system_properties), Some(get_mock_metadata_writer()))
                .unwrap();

        assert!(oem_updater_impl.get_current_slot().is_err());
    }

    #[test]
    fn test_commit_success() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();
        assert!(fake_system_properties
            .write(OEM_UPDATE_STATE_PROPERTY, UpdateState::ActivePostReboot.into())
            .is_ok());

        assert!(oem_updater_impl.commit().is_ok());
        assert_eq!(oem_updater_impl.get_current_state().unwrap(), UpdateState::Ready);
    }

    #[test]
    fn test_commit_failure() {
        let (oem_updater_impl, _) = setup_oem_updater_impl();
        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(oem_updater_impl.commit().is_err());
    }

    #[test]
    fn test_rollback_prepare_success() {
        let (oem_updater_impl, _) = setup_oem_updater_impl();
        assert!(oem_updater_impl.prepare().is_ok());

        assert!(oem_updater_impl.rollback().is_ok());
        assert_eq!(oem_updater_impl.get_current_state().unwrap(), UpdateState::Ready);
    }

    #[test]
    fn test_rollback_active_pre_reboot_success() {
        let (oem_updater_impl, _) = setup_oem_updater_impl();
        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(oem_updater_impl.rollback().is_ok());
        assert_eq!(oem_updater_impl.get_current_state().unwrap(), UpdateState::Ready);
    }

    #[test]
    fn test_rollback_active_post_reboot_success() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();
        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());
        fake_reboot(fake_system_properties);

        assert!(oem_updater_impl.rollback().is_ok());
        assert_eq!(oem_updater_impl.get_current_state().unwrap(), UpdateState::RollbackReboot);
    }

    #[test]
    fn test_rollback_active_pre_reboot_failure() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();
        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());

        let err = oem_updater_impl.rollback().unwrap_err();
        assert!(
            matches!(
                err,
                OemUpdaterError::InvalidSlotError { ref slot_name } if *slot_name == *EMPTY_SLOT
            ),
            "rollback() should return an InvalidSlotError, but it returned {err:?}"
        );
    }

    #[test]
    fn test_rollback_twice_failure() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();
        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());
        fake_reboot(fake_system_properties);

        assert!(oem_updater_impl.rollback().is_ok());
        assert_eq!(oem_updater_impl.get_current_state().unwrap(), UpdateState::RollbackReboot);

        let err = oem_updater_impl.rollback().unwrap_err();
        assert!(
            matches!(
                err,
                OemUpdaterError::InvalidRequestError { ref reason } if *reason == "Invalid transition from RollbackReboot to Rollback"
            ),
            "rollback() should return a InvalidRequestError, but it returned {err:?}"
        );
    }

    #[test]
    fn test_rollback_active_pre_reboot_slots_equivalent() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();
        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_B).is_ok());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_B).is_ok());

        assert!(oem_updater_impl.rollback().is_ok());
        // In this case, the active slot failed to be flipped. Thus, ensure that the OemUpdater has transitioned back to Ready.
        assert_eq!(oem_updater_impl.get_current_state().unwrap(), UpdateState::Ready);
        assert_eq!(oem_updater_impl.get_current_slot().unwrap().to_string(), SLOT_B);
        assert_eq!(oem_updater_impl.get_active_slot().unwrap().to_string(), SLOT_B);
    }

    #[test]
    fn test_rollback_active_post_reboot_slots_equivalent() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();
        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_B).is_ok());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_B).is_ok());
        // After a reboot, the active and current slot should be the same.
        fake_reboot(fake_system_properties);

        assert!(oem_updater_impl.rollback().is_ok());
        // In this case, the active slot failed to be flipped. Thus, ensure that the OemUpdater has transitioned back to RollbackReboot.
        assert_eq!(oem_updater_impl.get_current_state().unwrap(), UpdateState::RollbackReboot);
        assert_eq!(oem_updater_impl.get_active_slot().unwrap().to_string(), SLOT_A);
        assert_eq!(oem_updater_impl.get_current_slot().unwrap().to_string(), SLOT_B);
    }

    #[test]
    fn test_prepare_transitions() {
        let (oem_updater_impl, _) = setup_oem_updater_impl();

        assert!(oem_updater_impl.prepare().is_ok());

        assert!(oem_updater_impl.prepare().is_err());
        assert!(oem_updater_impl.commit().is_err());

        assert!(oem_updater_impl.rollback().is_ok());

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());
    }

    #[test]
    fn test_activate_transitions() {
        let (oem_updater_impl, _) = setup_oem_updater_impl();

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(oem_updater_impl.prepare().is_err());

        assert!(oem_updater_impl.rollback().is_ok());

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(oem_updater_impl.commit().is_err());
        assert!(oem_updater_impl.rollback().is_ok());
    }

    #[test]
    fn test_commit_transitions() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        fake_reboot(fake_system_properties);
        assert!(oem_updater_impl.commit().is_ok());

        // Assert that another update can be prepared after committing the previous update.
        assert!(oem_updater_impl.prepare().is_ok());
    }

    #[test]
    fn test_rollback_transitions() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        fake_reboot(fake_system_properties);
        assert!(oem_updater_impl.rollback().is_ok());

        // Assert that another update cannot be prepared after rolling back the previous update without a reboot.
        assert!(oem_updater_impl.prepare().is_err());
    }
}
