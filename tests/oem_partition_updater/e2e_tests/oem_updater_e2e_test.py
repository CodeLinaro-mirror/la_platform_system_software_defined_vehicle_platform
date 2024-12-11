# Copyright 2024 Google LLC

"""
SDV Oem Updater E2E Test

Verify core Oem Updater flows.

Ensure that a sdv_core_cf VM is running before the test is started.
"""
import logging
from mobly import asserts
from mobly import base_test, test_runner
from mobly.controllers import android_device
from mobly.controllers.android_device_lib.adb import AdbError

PAYLOAD_FILE = "payload"

class SdvOemUpdaterE2ETest(base_test.BaseTestClass):
    def setup_class(self):
        super().setup_class()
        self.device = self.register_controller(android_device)[0]
        self.UPDATE_CLIENT_PATH = "/product/bin/sdv_oem_partition_update_client"

    def teardown_test(self):
        # Clean up test files
        self.device.adb.shell("mount -o rw,remount /oem")
        self.device.adb.shell(f"rm -f /oem/{PAYLOAD_FILE}")
        self.device.adb.shell("mount -o ro,remount /oem")

    def assert_read_only(self,file, error_message):
        try:
            self.device.adb.shell(f"echo 0 > {file}")
        except AdbError as e:
            error_output = e.stderr.decode()
            asserts.assert_in(error_message, error_output)
        else:
            asserts.fail(f"Expected {error_message} error, but command succeeded.")

    def test_oem_dir_contents_update(self):
        payload_data = "test"
        self.device.adb.root()
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")

        self.device.adb.shell(f"echo {payload_data} > /oem_updates/{PAYLOAD_FILE}")

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        self.device.reboot()
        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")

        payload_output = self.device.adb.shell(f"cat /oem/{PAYLOAD_FILE}").decode('utf-8').strip()
        asserts.assert_equal(payload_data, payload_output)
        self.assert_read_only("/oem/test.txt", "Read-only file system")

    def test_oem_updates_dir_read_only(self):
        self.device.adb.root()
        self.assert_read_only("/oem_updates/test.txt", "Read-only file system")

    def test_oem_dir_read_only(self):
        self.device.adb.root()
        self.assert_read_only("/oem/test.txt", "Read-only file system")

if __name__ == '__main__':
    index = sys.argv.index('--')
    sys.argv = sys.argv[:1] + sys.argv[index + 1:]
    test_runner.main()
