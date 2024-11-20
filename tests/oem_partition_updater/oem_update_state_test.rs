// Copyright 2024 Google LLC

use sdv_oem_partition_updater_test_utils::FakeSystemProperties;
use sdv_oem_updater_impl::oem_update_state::{UpdateState::*, UpdateStatus};

use std::sync::Arc;

mod tests {
    use super::*;

    #[test]
    fn test_update_from_ready_state_success() {
        let update_status =
            UpdateStatus::new_with_state(Ready, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Prepare).is_ok());
    }

    #[test]
    fn test_update_from_ready_state_failure() {
        let update_status =
            UpdateStatus::new_with_state(Ready, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Rollback).is_err());
    }

    #[test]
    fn test_update_from_prepare_state_success() {
        let update_status =
            UpdateStatus::new_with_state(Prepare, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Active).is_ok());
    }

    #[test]
    fn test_update_from_prepare_state_failure() {
        let update_status =
            UpdateStatus::new_with_state(Prepare, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Prepare).is_err());
    }

    #[test]
    fn test_update_from_active_state_success() {
        let update_status =
            UpdateStatus::new_with_state(Active, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(ActivePreReboot).is_ok());
    }

    #[test]
    fn test_update_from_active_state_failure() {
        let update_status =
            UpdateStatus::new_with_state(Active, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Commit).is_err());
    }

    #[test]
    fn test_update_from_active_pre_reboot_state_success() {
        let update_status = UpdateStatus::new_with_state(
            ActivePreReboot,
            Some(Arc::new(FakeSystemProperties::new())),
        );

        assert!(update_status.unwrap().update(ActivePostReboot).is_ok());
    }

    #[test]
    fn test_update_from_active_pre_reboot_state_failure() {
        let update_status = UpdateStatus::new_with_state(
            ActivePreReboot,
            Some(Arc::new(FakeSystemProperties::new())),
        );

        assert!(update_status.unwrap().update(Commit).is_err());
    }

    #[test]
    fn test_update_from_active_post_reboot_state_success() {
        let update_status = UpdateStatus::new_with_state(
            ActivePostReboot,
            Some(Arc::new(FakeSystemProperties::new())),
        );

        assert!(update_status.unwrap().update(Commit).is_ok());
    }

    #[test]
    fn test_update_from_active_post_reboot_state_failure() {
        let update_status = UpdateStatus::new_with_state(
            ActivePostReboot,
            Some(Arc::new(FakeSystemProperties::new())),
        );

        assert!(update_status.unwrap().update(Ready).is_err());
    }

    #[test]
    fn test_update_from_rollback_reboot_state_success() {
        let update_status = UpdateStatus::new_with_state(
            RollbackReboot,
            Some(Arc::new(FakeSystemProperties::new())),
        );

        assert!(update_status.unwrap().update(Ready).is_ok());
    }

    #[test]
    fn test_update_from_rollback_reboot_state_failure() {
        let update_status = UpdateStatus::new_with_state(
            RollbackReboot,
            Some(Arc::new(FakeSystemProperties::new())),
        );

        assert!(update_status.unwrap().update(Active).is_err());
    }

    #[test]
    fn test_update_from_commit_state_success() {
        let update_status =
            UpdateStatus::new_with_state(Commit, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Ready).is_ok());
    }

    #[test]
    fn test_update_from_commit_state_failure() {
        let update_status =
            UpdateStatus::new_with_state(Commit, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Active).is_err());
    }

    #[test]
    fn test_update_from_rollback_state_success() {
        let update_status =
            UpdateStatus::new_with_state(Rollback, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Ready).is_ok());
    }

    #[test]
    fn test_update_from_rollback_state_failure() {
        let update_status =
            UpdateStatus::new_with_state(Rollback, Some(Arc::new(FakeSystemProperties::new())));

        assert!(update_status.unwrap().update(Active).is_err());
    }
}
