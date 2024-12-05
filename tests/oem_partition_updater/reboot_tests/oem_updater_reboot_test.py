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

    def get_current_state(self):
        return self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-current-state").decode('utf-8').strip()

    def test_full_update(self):
        self.device.adb.root()
        asserts.assert_in("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_in("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        self.device.reboot()
        asserts.assert_in("ActivePostReboot", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        asserts.assert_in("Ready", self.get_current_state())

    def test_prepare_update_commit_and_reboot(self):
        self.device.adb.root()
        asserts.assert_in("Ready", self.get_current_state())

        self.device.reboot()
        asserts.assert_in("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_in("Prepare", self.get_current_state())

        self.device.reboot()
        asserts.assert_in("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        asserts.assert_in("ActivePreReboot", self.get_current_state())
        self.device.reboot()
        asserts.assert_in("ActivePostReboot", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        asserts.assert_in("Ready", self.get_current_state())

    def test_prepare_update_rollback_and_reboot(self):
        self.device.adb.root()
        asserts.assert_in("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_in("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        asserts.assert_in("ActivePreReboot", self.get_current_state())
        self.device.reboot()
        asserts.assert_in("ActivePostReboot", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " rollback")
        asserts.assert_in("RollbackReboot", self.get_current_state())
        self.device.reboot()
        asserts.assert_in("Ready", self.get_current_state())

    def test_prepare_reset_system_properties(self):
        self.device.adb.root()
        asserts.assert_in("Ready", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " prepare")
        asserts.assert_in("Prepare", self.get_current_state())

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " activate")
        asserts.assert_in("ActivePreReboot", self.get_current_state())

        prev_active_slot = self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-active-slot").decode('utf-8').strip()

        # Wipe the active slot, simulating wiping the data partition.
        self.device.adb.shell("setprop persist.sdv.active_oem_slot ''")
        self.device.reboot()

        # Ensure that the same active slot is maintained after rebooting.
        active_slot = self.device.adb.shell(self.UPDATE_CLIENT_PATH + " get-active-slot").decode('utf-8').strip()
        asserts.assert_in(prev_active_slot, active_slot)

        self.device.adb.shell(self.UPDATE_CLIENT_PATH + " commit")
        asserts.assert_in("Ready", self.get_current_state())

if __name__ == '__main__':
    index = sys.argv.index('--')
    sys.argv = sys.argv[:1] + sys.argv[index + 1:]
    test_runner.main()
