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

## Pre-requisites

The `OemUpdater` requires several custom images to be supplied.

The custom images are defined within `device/google/sdv/sdv_core_cf/oem/oem.mk` and `device/google/sdv/sdv_core_cf/oem/oem_metadata.mk`.

Run the following to build the custom image:

   ```bash
   m custom_images
   ```

Run the following to determine if the image was created successfully.
`$OUT` represents the out directory where build artifacts reside.

   ```bash
   ls $OUT/oem.img
   ls $OUT/oem_metadata.img
   ```

**Important Note:**
By default cuttlefish will map the custom partition paths using the following nomenclature: custom, custom_1, custom_2, etc.

Thus, ensure that in `device/google/sdv/sdv_core_base/oem_partition.rc` the following are used to specify the block devices correctly for slots A and B. For example in `oem_partition.rc` the following are set:

   ```bash
   setprop persist.sdv.oem_slot_a_device /dev/block/by-name/custom
   setprop persist.sdv.oem_slot_b_device /dev/block/by-name/custom_1
   setprop persist.sdv.oem_metadata_device /dev/block/by-name/custom_2
   ```

After ensuring that the block devices are correctly mapped, run the following to create a new VM with the 3 custom images:

   ```bash
   cvd create --custom_partition_path="$OUT/oem.img;$OUT/oem.img;$OUT/oem_metadata.img"
   ```

Run the following to observe that the `/oem` partition has been successfully mounted.

   ```bash
   adb root
   adb shell df | grep -i /oem
   ```

Example output:

   ```bash
   /dev/block/vda15     653312  67636    585676  11% /oem
   ```

## How to perform an update

1. Prepare an update.

   ```bash
   adb root
   adb shell /product/bin/sdv_oem_partition_update_client prepare
   adb shell /product/bin/sdv_oem_partition_update_client write-update-payload test-data /oem_updates/test-payload
   adb shell /product/bin/sdv_oem_partition_update_client read-update-payload /oem_updates/test-payload
   ```

 This will return a writable path `/oem_updates` that can be used to write data.
 There is also a `/oem_metadata` directory that should not be touched as it is used
 in the event that the data partition is cleared. After an update, any payload
 data written in this directory will appear in `/oem`.

2. Activate an update.

   ```bash
   adb shell /product/bin/sdv_oem_partition_update_client activate
   adb reboot
   ```

 Activating an update means that the active slot will be switched after reboot.
 The contents of `/oem_updates` will be swapped and remounted under `/oem`.
 After activation, the `/oem_updates` partition will be remounted as read-only.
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

## How to utilize the library in a new service

If utilizing the library in another service, import the `sdv_oem_updater::OemUpdater` crate as demonstrated in `oem_partition_client.rs`.

Furthermore, specify the SELinux policies defined in `device/google/sdv/sdv_core_cf/sepolicy/system_ext/private/oem_partition_client.te`

Depending on the `user` and `group` defined for the service, one may also need to change the ownership in `device/google/sdv/sdv_core_base/oem_partition.rc`. Currently, the sample is running from the shell, so the group has been defined accordingly. In the script the following is specified, but will need to change if the service is utilizing the library under another group:

   ```bash
   chown root shell /oem_updates
   ```

Similarly, the following will also need to be changed for `/oem_metadata`

   ```bash
   chown root shell /oem_metadata
   ```
