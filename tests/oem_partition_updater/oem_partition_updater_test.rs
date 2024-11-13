// Copyright 2024 Google LLC

use regex::Regex;
use sdv_oem_updater_impl::oem_updater_error::OemUpdaterError;
use sdv_oem_updater_impl::{MockLibcMounter, OemUpdaterImpl, SystemProperties};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const SLOT_A: &str = "a";
const SLOT_B: &str = "b";
const EMPTY_SLOT: &str = "";
const ACTIVE_OEM_SLOT_PROPERTY: &str = "persist.sdv.active_oem_slot";
const CURRENT_OEM_SLOT_PROPERTY: &str = "ro.boot.sdv.current_oem_slot";
const SLOT_B_DEVICE_PROPERTY: &str = "persist.sdv.oem_slot_b_device";
const SLOT_B_BLOCK_DEVICE_PATH: &str = "/dev/block/by-name/custom_1";

mod tests {
    use super::*;

    #[derive(Clone)]
    struct FakeSystemProperties {
        properties: Arc<Mutex<HashMap<String, String>>>,
    }

    impl FakeSystemProperties {
        fn new() -> Self {
            FakeSystemProperties { properties: Arc::new(Mutex::new(HashMap::new())) }
        }
    }

    impl SystemProperties for FakeSystemProperties {
        fn read(&self, property_name: &str) -> Result<String, OemUpdaterError> {
            let properties = self.properties.lock().unwrap();
            match properties.get(property_name) {
                Some(value) => Ok(value.to_string()),
                None => Err(OemUpdaterError::PropertyNotDefined {
                    property_name: property_name.to_string(),
                }),
            }
        }

        fn write(&self, property_name: &str, value: &str) -> Result<(), OemUpdaterError> {
            let mut properties = self.properties.lock().unwrap();
            properties.insert(property_name.to_string(), value.to_string());

            Ok(())
        }
    }

    fn setup_oem_updater_impl() -> OemUpdaterImpl {
        let fake_system_properties = Box::new(FakeSystemProperties::new());
        let mut mock_mounter = MockLibcMounter::new();
        mock_mounter.expect_mount().returning(|_, _, _, _| Ok(()));
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        assert!(fake_system_properties
            .write(SLOT_B_DEVICE_PROPERTY, SLOT_B_BLOCK_DEVICE_PATH)
            .is_ok());

        OemUpdaterImpl::new(Some(fake_system_properties.clone()), Some(Box::new(mock_mounter)))
            .unwrap()
    }

    #[test]
    fn test_prepare_success() {
        let oem_updater_impl = setup_oem_updater_impl();

        let writable_path = oem_updater_impl.prepare();

        assert_eq!(writable_path.unwrap().to_string_lossy(), "/oem_updates");
    }

    #[test]
    fn test_prepare_failure() {
        let fake_system_properties = Box::new(FakeSystemProperties::new());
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
        let fake_system_properties = Box::new(FakeSystemProperties::new());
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
        let fake_system_properties = Box::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        assert!(oem_updater_impl.activate().is_err());
    }

    #[test]
    fn test_get_active_slot_success() {
        let fake_system_properties = Box::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        let active_slot = oem_updater_impl.get_active_slot();

        assert_eq!(active_slot.unwrap().to_string(), SLOT_A);
    }

    #[test]
    fn test_get_active_slot_not_set() {
        let fake_system_properties = Box::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(ACTIVE_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        assert!(oem_updater_impl.activate().is_err());
    }

    #[test]
    fn test_get_current_slot_success() {
        let fake_system_properties = Box::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, SLOT_A).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        let current_slot = oem_updater_impl.get_current_slot();

        assert_eq!(current_slot.unwrap().to_string(), SLOT_A);
    }

    #[test]
    fn test_get_current_slot_not_set() {
        let fake_system_properties = Box::new(FakeSystemProperties::new());
        assert!(fake_system_properties.write(CURRENT_OEM_SLOT_PROPERTY, EMPTY_SLOT).is_ok());
        let oem_updater_impl = OemUpdaterImpl::new(Some(fake_system_properties), None).unwrap();

        assert!(oem_updater_impl.get_current_slot().is_err());
    }

    #[test]
    fn test_prepare_transitions() {
        let oem_updater_impl = setup_oem_updater_impl();

        assert!(oem_updater_impl.prepare().is_ok());

        assert!(oem_updater_impl.prepare().is_err());
        assert!(oem_updater_impl.commit().is_err());

        assert!(oem_updater_impl.rollback().is_ok());

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());
    }

    #[test]
    fn test_activate_transitions() {
        let oem_updater_impl = setup_oem_updater_impl();

        assert!(oem_updater_impl.prepare().is_ok());
        assert!(oem_updater_impl.activate().is_ok());

        assert!(oem_updater_impl.prepare().is_err());

        // TODO(b/375338705): Add commit and rollback transitions when they are implemented.
    }
}
