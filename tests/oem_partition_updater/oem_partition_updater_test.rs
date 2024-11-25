// Copyright 2024 Google LLC

use regex::Regex;
use sdv_oem_partition_updater_test_utils::FakeSystemProperties;
use sdv_oem_updater_impl::oem_update_state::UpdateState;
use sdv_oem_updater_impl::{MockLibcMounter, OemUpdaterImpl, SystemProperties};
use std::sync::Arc;

const SLOT_A: &str = "a";
const SLOT_B: &str = "b";
const EMPTY_SLOT: &str = "";
const ACTIVE_OEM_SLOT_PROPERTY: &str = "persist.sdv.active_oem_slot";
const CURRENT_OEM_SLOT_PROPERTY: &str = "ro.boot.sdv.current_oem_slot";
const SLOT_B_DEVICE_PROPERTY: &str = "persist.sdv.oem_slot_b_device";
const SLOT_B_BLOCK_DEVICE_PATH: &str = "/dev/block/by-name/custom_1";
const OEM_UPDATE_STATE_PROPERTY: &str = "persist.sdv.oem_update_state";

mod tests {
    use super::*;

    fn setup_oem_updater_impl() -> (OemUpdaterImpl, Arc<FakeSystemProperties>) {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        let mut mock_mounter = MockLibcMounter::new();
        mock_mounter.expect_mount().returning(|_, _, _, _| Ok(()));
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties
            .write(SLOT_B_DEVICE_PROPERTY, SLOT_B_BLOCK_DEVICE_PATH)
            .is_ok());
        assert!(fake_system_properties
            .write(OEM_UPDATE_STATE_PROPERTY, UpdateState::Ready.into())
            .is_ok());

        (
            OemUpdaterImpl::new(Some(fake_system_properties.clone()), Some(Box::new(mock_mounter)))
                .unwrap(),
            fake_system_properties,
        )
    }

    #[test]
    fn test_prepare_success() {
        let (oem_updater_impl, _) = setup_oem_updater_impl();

        let writable_path = oem_updater_impl.prepare();

        assert_eq!(writable_path.unwrap().to_string_lossy(), "/oem_updates");
    }

    #[test]
    fn test_prepare_failure() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        let mut mock_mounter = MockLibcMounter::new();
        mock_mounter.expect_mount().returning(|_, _, _, _| Err(nix::Error::EINVAL));
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties
            .write(SLOT_B_DEVICE_PROPERTY, SLOT_B_BLOCK_DEVICE_PATH)
            .is_ok());
        let oem_updater_impl =
            OemUpdaterImpl::new(Some(fake_system_properties.clone()), Some(Box::new(mock_mounter)))
                .unwrap();

        let writable_path = oem_updater_impl.prepare();

        assert!(writable_path.is_err());

        if let Err(e) = writable_path {
            let error_message = e.to_string();
            let re = Regex::new(
                r"Failed to mount: .* for source path: .* and target path: /oem_updates",
            )
            .unwrap();
            assert!(re.is_match(&error_message));
        }
    }

    #[test]
    fn test_activate_success() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        let mut mock_mounter = MockLibcMounter::new();
        mock_mounter.expect_mount().returning(|_, _, _, _| Ok(()));
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties
            .write(SLOT_B_DEVICE_PROPERTY, SLOT_B_BLOCK_DEVICE_PATH)
            .is_ok());
        let oem_updater_impl =
            OemUpdaterImpl::new(Some(fake_system_properties.clone()), Some(Box::new(mock_mounter)))
                .unwrap();

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        let active_slot = fake_system_properties.read(ACTIVE_OEM_SLOT_PROPERTY);

        assert_eq!(active_slot.unwrap(), SLOT_B);
    }

    #[test]
    fn test_activate_failure() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        assert!(oem_updater_impl.activate().is_err());
    }

    #[test]
    fn test_get_active_slot_success() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        let active_slot = oem_updater_impl.get_active_slot();

        assert_eq!(active_slot.unwrap().to_string(), SLOT_A);
    }

    #[test]
    fn test_get_active_slot_not_set() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        assert!(oem_updater_impl.activate().is_err());
    }

    #[test]
    fn test_get_current_slot_success() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        let current_slot = oem_updater_impl.get_current_slot();

        assert_eq!(current_slot.unwrap().to_string(), SLOT_A);
    }

    #[test]
    fn test_get_current_slot_not_set() {
        let fake_system_properties = Arc::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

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

        // TODO(b/375338705): Add rollback transitions when they are implemented.
    }

    #[test]
    fn test_commit_transitions() {
        let (oem_updater_impl, fake_system_properties) = setup_oem_updater_impl();

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(fake_system_properties
            .write(OEM_UPDATE_STATE_PROPERTY, UpdateState::ActivePostReboot.into())
            .is_ok());
        assert!(oem_updater_impl.commit().is_ok());

        // Assert that another update can be prepared after committing the previous update.
        assert!(oem_updater_impl.prepare().is_ok());
    }
}
