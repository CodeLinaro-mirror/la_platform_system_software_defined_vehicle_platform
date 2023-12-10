# Tooling for collecting a prebuilts for a binary PDK

This directory contains tooling for collecting prebuilts for assembly the
so-called binary PDK.

## Concepts

The binary PDK replaces all the source modules in `system/software_defined_vehicle`
with `system/software_defined_vehicle_prebuilt`.

Although it's called binary PDK, certain parts are still source code such as
configuration files and certain AIDL interfaces.

## Known limitations

- Soong's rust prebuilt module can only install prebuilts into the /system{_ext}
  partitions. There is no good workaround for this at this point in time.
- Host binaries are not collected (though it can be implemented).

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
      --dist-dir "$SOURCE_REPO/out/dist" \
      --binary-dir "$DESTINATION_REPO"
    ```

3. Build the images with the `$SDV_PREBUILT` env. variable set to true:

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
