// Copyright 2024 Google LLC

use sdv_oem_updater_impl::oem_update_state::{UpdateState::*, UpdateStatus};
// use sdv_oem_updater_impl::oem_update_state::UpdateStatus;

mod tests {
    use super::*;

    #[test]
    fn test_update_from_ready_state_success() {
        let mut update_status = UpdateStatus::new(Ready);

        assert!(update_status.update(Prepare).is_ok());
    }

    #[test]
    fn test_update_from_ready_state_failure() {
        let mut update_status = UpdateStatus::new(Ready);

        assert!(update_status.update(Rollback).is_err());
    }

    #[test]
    fn test_update_from_prepare_state_success() {
        let mut update_status = UpdateStatus::new(Prepare);

        assert!(update_status.update(Active).is_ok());
    }

    #[test]
    fn test_update_from_prepare_state_failure() {
        let mut update_status = UpdateStatus::new(Prepare);

        assert!(update_status.update(Prepare).is_err());
    }

    #[test]
    fn test_update_from_active_state_success() {
        let mut update_status = UpdateStatus::new(Active);

        assert!(update_status.update(ActivePreReboot).is_ok());
    }

    #[test]
    fn test_update_from_active_state_failure() {
        let mut update_status = UpdateStatus::new(Active);

        assert!(update_status.update(Commit).is_err());
    }

    #[test]
    fn test_update_from_active_pre_reboot_state_success() {
        let mut update_status = UpdateStatus::new(ActivePreReboot);

        assert!(update_status.update(ActivePostReboot).is_ok());
    }

    #[test]
    fn test_update_from_active_pre_reboot_state_failure() {
        let mut update_status = UpdateStatus::new(ActivePreReboot);

        assert!(update_status.update(Commit).is_err());
    }

    #[test]
    fn test_update_from_active_post_reboot_state_success() {
        let mut update_status = UpdateStatus::new(ActivePostReboot);

        assert!(update_status.update(Commit).is_ok());
    }

    #[test]
    fn test_update_from_active_post_reboot_state_failure() {
        let mut update_status = UpdateStatus::new(ActivePostReboot);

        assert!(update_status.update(Ready).is_err());
    }

    #[test]
    fn test_update_from_rollback_reboot_state_success() {
        let mut update_status = UpdateStatus::new(RollbackReboot);

        assert!(update_status.update(Ready).is_ok());
    }

    #[test]
    fn test_update_from_rollback_reboot_state_failure() {
        let mut update_status = UpdateStatus::new(RollbackReboot);

        assert!(update_status.update(Active).is_err());
    }

    #[test]
    fn test_update_from_commit_state_success() {
        let mut update_status = UpdateStatus::new(Commit);

        assert!(update_status.update(Ready).is_ok());
    }

    #[test]
    fn test_update_from_commit_state_failure() {
        let mut update_status = UpdateStatus::new(Commit);

        assert!(update_status.update(Active).is_err());
    }

    #[test]
    fn test_update_from_rollback_state_success() {
        let mut update_status = UpdateStatus::new(Rollback);

        assert!(update_status.update(Ready).is_ok());
    }

    #[test]
    fn test_update_from_rollback_state_failure() {
        let mut update_status = UpdateStatus::new(Rollback);

        assert!(update_status.update(Active).is_err());
    }
}
