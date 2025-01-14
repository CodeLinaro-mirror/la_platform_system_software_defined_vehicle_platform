<!-- Copyright 2024 Google LLC -->

# Tooling for collecting a prebuilts for a binary PDK

This directory contains tooling for collecting prebuilts for assembly the
so-called binary PDK.

## Concepts

The binary PDK replaces source modules in `system/software_defined_vehicle` with
prebuilts.

Although it's called binary PDK, certain parts are still source code such as
configuration files and certain AIDL interfaces.

## Known limitations

- Soong's rust prebuilt module can only install prebuilts into the /system{_ext}
  partitions. There is no good workaround for this at this point in time.

## Building the images to collect the prebuilt artifacts

```sh
. build/envsetup.sh
lunch sdv_core_cf-userdebug
make droid dist sdv-binary-pdk
```

## Building the images from the binary PDK

1. Remove the modules in `system/software_defined_vehicle`:

    ```sh
    rm -rf "$DESTINATION_REPO/system/software_defined_vehicle"
    ```

2. Run the `update_binary_pdk.py` script:

    ```sh
    ./update_binary_pdk.py \
      --target-name sdv_core_cf \
      --target-architecture x86_64_silvermont \ # please adapt to the architecture you are actually building
      --out-dir "$SOURCE_REPO/out" \
      --binary-dir "$DESTINATION_REPO" \
      --src-dir "$SOURCE_REPO"
    ```

3. Build the images with the `SDV_PREBUILT` env. variable set to `true`:

    ```sh
    export SDV_PREBUILT=true
    . build/envsetup.sh
    lunch sdv_core_cf-userdebug
    make droid dist
    ```

## Tips and tricks

### Playing with repo groups

The repositories that are replaced by their prebuilt versions from the binary
PDK are marked with the `swcar-prebuilt` group in the manifest. One can do the
following to checkout the source tree for usage with the binary PDK:

```sh
repo init $PDK_URL \
  --manifest-branch=$PDK_BRANCH \
  --groups=all,-swcar,swcar-prebuilt
```

### Archiving IVI modules from a different target

In case you want to archive more modules, then you can add (or override) those by using the following approach:
  1. Create a JSON file that contains the following (the name can be arbitrarily chosen). In this case our target is be called `sdv_ivi_fantasy_device`:
  ```json
  {
    "device_modules": {
      "^sdv_ivi_fantasy_device$": ["important-device-module"]},
    "device_samples": {
      "^sdv_ivi_fantasy_device$": ["other-device-sample-module"]},
    "host_modules": {
      "^sdv_ivi_fantasy_device$": ["host-modules-for-the-pdk"]},
    "host_samples": {
      "^sdv_ivi_fantasy_device$": []}
  }
  ```
  **Note:** Each entry per `.*_(modules|samples)` can either override an entry from the default config or add additional targets with modules to collect.
    If you want to override the automatically collected modules, use the keys `^.*$` or `^sdv_ivi_(arm64|cf)$`).
    To add entries, add entries to the JSON file that do not share those key-values.

  2. Adapt your build target definition and set `SDV_BINARY_PDK_OVERRIDE_MODULES_FILE` to the path where you put the JSON file from above.
  3. Execute the PDK generation as normal. The JSON override file is automatically included from the `SDV_BINARY_PDK_OVERRIDE_MODULES_FILE` if the variable is not empty.


## Design decisions

### Handling of `libsdv_stub` Modules

For `libsdv_comms_*_stub` ("stub libraries" from hereon) we have the case that those modules are marked as `installable: false` to make sure that they cannot be installed on the target.
This comes with the drawback that those modules are not part of the `module_info.json` file, which is the data source for th binary PDK tooling.

In order to create services on top of the binary PDK, we need to make sure that our users also have access to those stub libraries.
These stub libraries are built during the generation of the binary PDK, as they are also needed to create some (if not most) of the SDV binaries. Therefore, we can also find those in
sub-folders of `$ANDROID_BUILD_TOP/out/soong/.intermediates/system/software_defined_vehicle/core_services/sdv_comms/`.
Those files are now collected from the folder, stripped and copied to the output location. In order to collect the
correct file, we need to know on which partition this file should land and the target architecture. With this
information, we can built the remaining folder path. For example, the resulting library `libsdv_comms_dt_ffi`
for `x86_64` is located at:
`dt/libsdv_comms_dt/libsdv_comms_dt_stub/android_x86_64_silvermont_shared/unstripped/libsdv_comms_dt_ffi.so`
