<!--
  Copyright (C) 2026 The Android Open Source Project

  Licensed under the Apache License, Version 2.0 (the "License");
  you may not use this file except in compliance with the License.
  You may obtain a copy of the License at

      http://www.apache.org/licenses/LICENSE-2.0

  Unless required by applicable law or agreed to in writing, software
  distributed under the License is distributed on an "AS IS" BASIS,
  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
  See the License for the specific language governing permissions and
  limitations under the License.
-->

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

### Option 1

**WARNING:**
1. THIS WILL WIPE `system/software_defined_vehicle` and replace it with prebuilts.
2. Non-committed changes will be irreversibly lost.

```sh
rm -rf "$SOURCE_REPO/system/software_defined_vehicle"
./system/software_defined_vehicle/platform/binary_pdk/build_with_binary_pdk.sh \
    --make-mode TARGET_PRODUCT=sdv_core_cf \
    TARGET_RELEASE=trunk_staging \
    TARGET_BUILD_VARIANT=userdebug \
    droid dist custom_images
```

### Option 2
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
  1. For this case our `lunch` target is called `sdv_ivi_fantasy_device` and we
  want to the following Soong module building a simple rust binary. The actual
  Rust code does not matter, as we are only interested in the Soong module name,
  here `hello_rust_on_android`.

  ```
  rust_binary {
      name: "hello_rust_on_android",
      srcs: [
          "src/main.rs",
      ],
      vendor: true,
      prefer_rlib: true,
  }
  ```

2. First, create a `device_modules.txt` file (also chosen to fit the purpose, it just needs to match the path in the JSON file), for example at `<ANDROID_BUILD_TOP>/sample_device_module.txt`. It needs to contain the Soong module names one per line. The content for our example is therefore:

  ```
  hello_rust_on_android
  ```

3. Create a JSON file that contains the following (the name and path can be arbitrarily chosen).
Remember that the `sdv_ivi_fantasy_device` is our `lunch` target we chose earlier.
The path to the `sample_device_module.txt` needs to be relative to
`out/target/product/sdv_core_cf/sdv-binary-pdk/packages`, for our example above
that would be: `../../../../../../sample_device_module.txt`.

  ```json
  {
    "device_modules": {
      "^sdv_ivi_fantasy_device$": ["../../../../../../sample_device_module.txt"]},
    "device_samples": {
      "^sdv_ivi_fantasy_device$": []},
    "host_modules": {
      "^sdv_ivi_fantasy_device$": []},
    "host_samples": {
      "^sdv_ivi_fantasy_device$": []}
  }
  ```

The JSON file defines a mapping that extends the list of modules we already get
from the build system in `device/google/sdv/sdv-binary-pdk.mk` for each target.
Therefore the entries of the list per target are relative to the `packages`
directory. Keep in mind that this `packages` directory is deleted every time
before a binary PDK is built.

  **Note:** Each entry per `.*_(modules|samples)` can either override an entry from the default config or add additional targets with modules to collect.
    If you want to override the automatically collected modules (and reset it to this list of modules), use the keys `^.*$` or `^sdv_ivi_(arm64|cf)$`.
    To **add** entries, add entries to the JSON file that do not share those key-values.

  3. Adapt your build target definition and set `SDV_BINARY_PDK_OVERRIDE_MODULES_FILE` to the path where you put the JSON file from above.

  4. Execute the PDK generation as normal. The JSON override file is automatically included from the `SDV_BINARY_PDK_OVERRIDE_MODULES_FILE` if the variable is not empty.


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
