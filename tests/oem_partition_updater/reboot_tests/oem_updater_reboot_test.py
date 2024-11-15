# Copyright 2024 Google LLC

"""
SDV Oem Updater Reboot Test

Check that Oem Updater state is maintained after reboots.

"""
from mobly import asserts
from mobly import base_test, test_runner
from mobly.controllers import android_device

class SdvOemUpdaterRebootTest(base_test.BaseTestClass):
    def setup_class(self):
        super().setup_class()
        self.device = self.register_controller(android_device)[0]
        self.UPDATE_CLIENT_PATH = "/product/bin/sdv_oem_partition_update_client"


    def test_prepare_update_and_reboot(self):
        self.device.adb.root()
        current_state = self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-state").decode('utf-8').strip()
        asserts.assert_in("Ready", current_state)

        self.device.handle_reboot()
        current_state = self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-state").decode('utf-8').strip()
        asserts.assert_in("Ready", current_state)

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        current_state = self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-state").decode('utf-8').strip()
        asserts.assert_in("Prepare", current_state)

        self.device.handle_reboot()
        current_state = self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-state").decode('utf-8').strip()
        asserts.assert_in("Prepare", current_state)

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        self.device.handle_reboot()
        current_state = self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-state").decode('utf-8').strip()
        asserts.assert_in("ActivePostReboot", current_state)

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        current_state = self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-state").decode('utf-8').strip()
        asserts.assert_in("Ready", current_state)


if __name__ == '__main__':
    index = sys.argv.index('--')
    sys.argv = sys.argv[:1] + sys.argv[index + 1:]
    test_runner.main()
