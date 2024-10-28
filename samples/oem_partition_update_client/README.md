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
- Activate: activate an update
- Commit: confirm that an update was successful
- Rollback: revert back to the previous update
- Get Current Slot: retrieve the current slot
- Get Active Slot: retrieve the active slot

Example Usage:

   ```bash
   adb root
   adb shell /product/bin/sdv_oem_partition_update_client get-current-slot
   ```

Example Output:

```bash
Current slot: "A"
```
