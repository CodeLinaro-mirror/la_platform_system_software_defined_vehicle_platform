#! /usr/bin/env bash
# Copyright 2024 Google LLC

# Exit Codes:
EXIT_OUT_NOT_SPECIFIED=1
EXIT_ZIP_DOES_NOT_EXIST=2

set -euxo pipefail

if [[ -z "${ANDROID_BUILD_TOP-}" ]]; then
    echo "Using fallback mechanism to find the top of the Android source tree! (The \$ANDROID_BUILD_TOP variable is empty!)"

    SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" &>/dev/null && pwd)
    SOURCE_ROOT=$(realpath "$SCRIPT_DIR/../../../..")

    SDV_PATH=$(realpath "$SOURCE_ROOT/system/software_defined_vehicle")
else
    SDV_PATH=$(realpath "$ANDROID_BUILD_TOP/system/software_defined_vehicle")
fi

if [[ -z "${OUT-}" ]]; then
    echo "Please specify where to find the 'out/target/product/<target>' folder! (The \$OUT variable is empty!)"
    exit "$EXIT_OUT_NOT_SPECIFIED"
fi

binary_pdk_location="$OUT/sdv-binary-pdk/sdv-binary-pdk.zip"

if [[ ! -f "$binary_pdk_location" ]]; then
    echo "The binary PDK could not be found at '$binary_pdk_location'. Please make sure that it was generated before!"
    exit "$EXIT_ZIP_DOES_NOT_EXIST"
fi

echo "Deleting $SDV_PATH and its subdirectories"
rm --recursive --force --verbose "$SDV_PATH"

echo "Extracting SDV binary PDK from '$binary_pdk_location' to '$SDV_PATH'"
unzip "$OUT/sdv-binary-pdk/sdv-binary-pdk.zip" -d "$SDV_PATH"
