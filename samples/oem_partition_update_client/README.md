<!-- Copyright 2024 Google LLC -->

# SDV OEM Partition Update Client

This sample client code demonstrates how to manage updates of the `/oem`
partition via the OemUpdater.

## How to utilize the client

1. Open a terminal, build, and start the VM:

   ```bash
   source build/envsetup.sh
   lunch sdv_core_cf-trunk_staging-userdebug
   m
   cvd create
   ```

2. Run the following to use the client:

The following options are available:

- Prepare: prepare the OEM Partition Updater to perform an update.
- Activate: activate an update.
- Commit: confirm that an update was successful.
- Rollback: revert back to the previous update.
- Get Current Slot: retrieve the current slot.
- Get Active Slot: retrieve the active slot.
- Get Current State: retrieve the current update state of the OemUpdater.

Example Usage:

   ```bash
   adb root
   adb shell /product/bin/sdv_oem_partition_update_client get-current-slot
   ```

Example Output:

```bash
Current slot: "A"
```

## How to perform an update

1. Prepare an update.

   ```bash
   adb root
   adb shell /product/bin/sdv_oem_partition_update_client prepare
   adb shell echo "test" > /oem_updates/payload
   ```

 This will return a writable path `/oem_updates` that can be used to write data.
 There is also a `/metadata` directory that should not be touched as it is used
 in the event that the data partition is cleared. After an update, any payload
 data written in this directory will appear in `/oem`.

2. Activate an update.

   ```bash
   adb shell /product/bin/sdv_oem_partition_update_client activate
   adb reboot
   ```

 Activating an update means that the active slot will be switched after reboot.
 The contents of `/oem_updates` will be swapped and remounted under `/oem`.
 One must reboot the device before proceeding to either commit or rollback an update.

3. Commit or rollback an update.

   ```bash
   adb shell /product/bin/sdv_oem_partition_update_client commit
   ```

   Rolling back an update requires a device reboot:

   ```bash
   adb shell /product/bin/sdv_oem_partition_update_client rollback
   adb reboot
   ```
