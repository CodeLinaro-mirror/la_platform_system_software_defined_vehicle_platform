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
SDV Oem Updater E2E Test

Verify core Oem Updater flows.

Ensure that a sdv_core_cf VM is running before the test is started.
"""
import logging
import sys
from mobly import asserts
from mobly import base_test, test_runner
from mobly.controllers import android_device
from mobly.controllers.android_device_lib.adb import AdbError

OEM_AB_PAYLOAD_FILE_PATH = "/oem_ab/test_payload"
OEM_AB_UPDATES_PAYLOAD_FILE_PATH = "/oem_ab_updates/test_payload"

class SdvOemUpdaterE2ETest(base_test.BaseTestClass):
    def setup_class(self):
        super().setup_class()
        self.device = self.register_controller(android_device)[0]
        self.UPDATE_CLIENT_PATH = "/product/bin/sdv_oem_partition_update_client"

    def setup_test(self):
        self.device.adb.root()

    def teardown_test(self):
        # Clean up test files
        self.device.adb.root()
        self.device.adb.shell("mount -o rw,remount /oem_ab")
        self.device.adb.shell(f"rm -f {OEM_AB_PAYLOAD_FILE_PATH}")
        self.device.adb.shell("mount -o ro,remount /oem_ab")

    def assert_read_only(self, file, error_message):
        try:
            self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" write-update-payload null {file}")
        except AdbError as e:
            error_output = e.stderr.decode()
            asserts.assert_in(error_message, error_output)
        else:
            asserts.fail(f"Expected {error_message} error, but command succeeded.")

    def assert_partitions_read_only(self):
        self.assert_read_only("/oem_ab_updates/test.txt", "Read-only file system")
        self.assert_read_only("/oem_ab/test.txt", "Read-only file system")

    def assert_full_update(self, payload_data):
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" write-update-payload {payload_data} {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}")
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        self.device.reboot()
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        payload_output = self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" read-update-payload {OEM_AB_PAYLOAD_FILE_PATH}").decode('utf-8').strip()
        asserts.assert_in(payload_data, payload_output)

    def test_oem_dir_contents_update(self):
        payload_data = "test-payload-data"
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" write-update-payload {payload_data} {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}")

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        self.device.reboot()

        # Ensure that the /oem_ab_updates path has been unmounted after a successful activation.
        self.assert_partitions_read_only()

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")

        payload_output = self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" read-update-payload {OEM_AB_PAYLOAD_FILE_PATH}").decode('utf-8').strip()
        asserts.assert_in(payload_data, payload_output)
        self.assert_partitions_read_only()

    def test_oem_dir_contents_after_two_updates(self):
        self.assert_full_update("update1")
        self.assert_full_update("update2")

    def test_oem_dir_contents_after_rollback(self):
        payload_data = "update1"
        self.assert_full_update(payload_data)

        # Rollback to Update 1
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" write-update-payload update2 {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}")
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        self.device.reboot()
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " rollback")
        # Ensure that after a rollback the /oem_ab_updates and /oem path is not writable while awaiting a reboot.
        self.assert_partitions_read_only()
        self.device.reboot()

        payload_output = self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" read-update-payload {OEM_AB_PAYLOAD_FILE_PATH}").decode('utf-8').strip()
        asserts.assert_in(payload_data, payload_output)

    def test_prepare_rollback(self):
        payload_data = "test-data"
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" write-update-payload {payload_data} {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}")
        payload_output = self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" read-update-payload {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}").decode('utf-8').strip()
        asserts.assert_in(payload_data, payload_output)

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " rollback")

        # Ensure that after a rollback the /oem_ab_updates and /oem path is not writable.
        self.assert_partitions_read_only()

    def test_prepare_rollback_reboot(self):
        payload_data = "test-correct-slot"
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" write-update-payload {payload_data} {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}")
        payload_output = self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" read-update-payload {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}").decode('utf-8').strip()
        asserts.assert_in(payload_data, payload_output)

        # Ensure that the correct data is present on the /oem_ab_updates after a reboot.
        self.device.reboot()

        payload_output = self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" read-update-payload {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}").decode('utf-8').strip()
        asserts.assert_in(payload_data, payload_output)

        # Ensure that the /oem_ab_updates path is still writable.
        payload_data_2 = "test-correct-slot-2"
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" write-update-payload {payload_data_2} {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}")
        payload_output = self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" read-update-payload {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}").decode('utf-8').strip()
        asserts.assert_in(payload_data_2, payload_output)

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " rollback")

    def test_activate_rollback(self):
        payload_data = "test-data"
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" write-update-payload {payload_data} {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}")
        payload_output = self.device.adb.shell(self.UPDATE_CLIENT_PATH + f" read-update-payload {OEM_AB_UPDATES_PAYLOAD_FILE_PATH}").decode('utf-8').strip()
        asserts.assert_in(payload_data, payload_output)

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")

        # Ensure that after activation the /oem_ab_updates and /oem_ab path is not writable.
        self.assert_partitions_read_only()

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " rollback")

        # Ensure that after a rollback the /oem_ab_updates and /oem_ab path is not writable.
        self.assert_partitions_read_only()

    def test_assert_partitions_read_only(self):
        self.assert_partitions_read_only()

if __name__ == '__main__':
    index = sys.argv.index('--')
    sys.argv = sys.argv[:1] + sys.argv[index + 1:]
    test_runner.main()
