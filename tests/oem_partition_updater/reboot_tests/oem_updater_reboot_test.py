# Copyright (C) 2026 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

"""
SDV Oem Updater Reboot Test

Check that Oem Updater state is maintained after reboots.

"""
import sys
from mobly import asserts
from mobly import base_test, test_runner
from mobly.controllers import android_device

class SdvOemUpdaterRebootTest(base_test.BaseTestClass):
    def setup_class(self):
        super().setup_class()
        self.device = self.register_controller(android_device)[0]
        self.UPDATE_CLIENT_PATH = "/product/bin/sdv_oem_partition_update_client"

    def get_current_state(self):
        return self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-state").decode('utf-8').split(": ")[1].strip()

    def get_active_slot(self):
        return self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-active-slot").decode('utf-8').split(": ")[1].strip()

    def get_current_slot(self):
        return self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-slot").decode('utf-8').split(": ")[1].strip()

    # Wipe the active_oem_slot and oem_update_state properties, simulating wiping the data partition.
    def fake_data_partition_wipe(self):
        self.device.adb.shell("setprop persist.sdv.active_oem_slot ''")
        self.device.adb.shell("setprop persist.sdv.oem_update_state ''")

    def test_full_update(self):
        self.device.adb.root()
        asserts.assert_equal("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_equal("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        self.device.reboot()
        asserts.assert_equal("ActivePostReboot", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        asserts.assert_equal("Ready", self.get_current_state())

    def test_prepare_update_commit_and_reboot(self):
        self.device.adb.root()
        asserts.assert_equal("Ready", self.get_current_state())

        self.device.reboot()
        asserts.assert_equal("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_equal("Prepare", self.get_current_state())

        self.device.reboot()
        asserts.assert_equal("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        asserts.assert_equal("ActivePreReboot", self.get_current_state())
        self.device.reboot()
        asserts.assert_equal("ActivePostReboot", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        asserts.assert_equal("Ready", self.get_current_state())

    def test_prepare_update_rollback_and_reboot(self):
        self.device.adb.root()
        asserts.assert_equal("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_equal("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        asserts.assert_equal("ActivePreReboot", self.get_current_state())
        self.device.reboot()
        asserts.assert_equal("ActivePostReboot", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " rollback")
        asserts.assert_equal("RollbackReboot", self.get_current_state())
        self.device.reboot()
        asserts.assert_equal("Ready", self.get_current_state())

    def test_ready_reset_system_properties(self):
        self.device.adb.root()
        asserts.assert_equal("Ready", self.get_current_state())
        prev_active_slot = self.get_active_slot()

        self.fake_data_partition_wipe()
        self.device.reboot()

        active_slot = self.get_active_slot()
        # Ensure that the same active slot is maintained after rebooting.
        asserts.assert_equal(prev_active_slot, active_slot)
        # Ensure that the current slot is the same as the active slot.
        asserts.assert_equal(active_slot, self.get_current_slot())
        asserts.assert_equal("Ready", self.get_current_state())

    def test_prepare_reset_system_properties(self):
        self.device.adb.root()
        asserts.assert_equal("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_equal("Prepare", self.get_current_state())

        prev_active_slot = self.get_active_slot()
        self.fake_data_partition_wipe()
        self.device.reboot()

        active_slot = self.get_active_slot()
        asserts.assert_equal(prev_active_slot, active_slot)
        asserts.assert_equal(active_slot, self.get_current_slot())
        asserts.assert_equal("Prepare", self.get_current_state())

        # Reset device to Ready
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        asserts.assert_equal("ActivePreReboot", self.get_current_state())
        self.device.reboot()
        asserts.assert_equal("ActivePostReboot", self.get_current_state())
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        asserts.assert_equal("Ready", self.get_current_state())

    def test_prepare_update_reset_system_properties(self):
        self.device.adb.root()
        asserts.assert_equal("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_equal("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        asserts.assert_equal("ActivePreReboot", self.get_current_state())
        prev_active_slot = self.get_active_slot()

        self.fake_data_partition_wipe()
        self.device.reboot()
        # Ensure that the active slot has been flipped and the update state has changed to ActivePostReboot.
        asserts.assert_equal("ActivePostReboot", self.get_current_state())
        asserts.assert_equal(prev_active_slot, self.get_current_slot())

        prev_active_slot = self.get_active_slot()
        self.fake_data_partition_wipe()
        self.device.reboot()

        active_slot = self.get_active_slot()
        asserts.assert_equal(prev_active_slot, active_slot)
        asserts.assert_equal(active_slot, self.get_current_slot())
        asserts.assert_equal("ActivePostReboot", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        asserts.assert_equal("Ready", self.get_current_state())

        self.fake_data_partition_wipe()
        self.device.reboot()

        active_slot = self.get_active_slot()
        asserts.assert_equal(prev_active_slot, active_slot)
        asserts.assert_equal(active_slot, self.get_current_slot())

        asserts.assert_equal("Ready", self.get_current_state())

    def test_rollback_reboot_reset_system_properties(self):
        self.device.adb.root()
        asserts.assert_equal("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_equal("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        asserts.assert_equal("ActivePreReboot", self.get_current_state())

        self.device.reboot()
        asserts.assert_equal("ActivePostReboot", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " rollback")
        asserts.assert_equal("RollbackReboot", self.get_current_state())

        prev_active_slot = self.get_active_slot()
        self.fake_data_partition_wipe()
        self.device.reboot()

        active_slot = self.get_active_slot()
        asserts.assert_equal(prev_active_slot, active_slot)
        asserts.assert_equal(active_slot, self.get_current_slot())
        asserts.assert_equal("Ready", self.get_current_state())

if __name__ == '__main__':
    index = sys.argv.index('--')
    sys.argv = sys.argv[:1] + sys.argv[index + 1:]
    test_runner.main()
