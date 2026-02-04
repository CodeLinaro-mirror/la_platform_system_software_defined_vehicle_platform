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
