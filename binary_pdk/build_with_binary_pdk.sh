#!/bin/bash
# Copyright 2024 Google LLC

set -euo pipefail

# Exit Codes:
EXIT_ZIP_DOES_NOT_EXIST=1
EXIT_MISSING_PARAMETER=2

# Mandatory variables from the command line or env var.
: ${TARGET_PRODUCT:=}
: ${TARGET_RELEASE:=}
: ${TARGET_BUILD_VARIANT:=}

# Required variables for the script.
: ${ANDROID_BUILD_TOP:=}
: ${TARGET_DEVICE:=}

# Log an error message to stderr.
log_err() {
  echo "[ERROR]" "$*" >&2
}

# Log an info message to stdout.
log_info() {
  echo "[INFO]" "$*"
}

# Assert that a given variable exists and is not empty.
assert_not_empty() {
  local variable_name=$1
  local variable_value=${!variable_name}

  if [[ -z "${variable_value}" ]]; then
    log_err "$variable_name is empty"
    exit "${EXIT_MISSING_PARAMETER}"
  fi
}

# Adjust the `$ANDROID_BUILD_TOP` variable by either taking the one form the
# environment or computing it based on the script path.
set_android_build_top_var() {
  local script_dir=$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")

  if [[ -z "${ANDROID_BUILD_TOP}" ]]; then
    log_info "The \$ANDROID_BUILD_TOP variable is empty, using fallback"

    # This assumes that this script is in `system/software_defined_vehicle/platform/binary_pdk`
    ANDROID_BUILD_TOP=$(realpath "${script_dir}/../../../..")
  fi
}

# Compute the `$TARGET_DEVICE` variable, used to compose where the
# `sdv-binary-pdk.zip` is located. This only exists because sdv_media_har_*
# targets don't have TARGET_PRODUCT = TARGET_DEVICE.
#
# TARGET_DEVICE is the first token of the lunch target name.
set_target_device_var() {
  case "${TARGET_PRODUCT}" in
    sdv_media_har_*)
      TARGET_DEVICE=${TARGET_PRODUCT/media_/}
      ;;
    *)
      TARGET_DEVICE=${TARGET_PRODUCT}
      ;;
  esac
}

# Remove the content of system/software_defined_vehicle and inject the content
# of the binary PDK.
inject_binary_pdk() {
  local sdv_path=$(realpath "$ANDROID_BUILD_TOP/system/software_defined_vehicle")
  local sdv_binary_pdk_zip=out/target/product/${TARGET_DEVICE}/sdv-binary-pdk/sdv-binary-pdk.zip

  log_info "Deleting '$sdv_path' and its subdirectories"
  rm --recursive --force --verbose "$sdv_path"

  if [[ ! -e "${sdv_binary_pdk_zip}" ]]; then
    log_err "${sdv_binary_pdk_zip} doesn't exist."
    exit "${EXIT_ZIP_DOES_NOT_EXIST}"
  fi

  log_info "Extracting SDV binary PDK from '$sdv_binary_pdk_zip' to '$ANDROID_BUILD_TOP'"
  unzip "${sdv_binary_pdk_zip}" -d "$ANDROID_BUILD_TOP"
}

# Extracts relevant arguments from the arguments given to this script.
parse_args() {
  local arg=

  while [[ "$#" -gt 0 ]]; do
  arg=$1

  case "${arg}" in
    TARGET_PRODUCT=*)
      TARGET_PRODUCT=${arg##TARGET_PRODUCT=}
      ;;
    TARGET_RELEASE=*)
      TARGET_RELEASE=${arg##TARGET_RELEASE=}
      ;;
    TARGET_BUILD_VARIANT=*)
      TARGET_BUILD_VARIANT=${arg##TARGET_BUILD_VARIANT=}
      ;;
  esac

  shift
  done
}

# Wrap the call to `soong_ui.bash` and inject the detected "lunch target"
# and forward the rest of the arguments.
#
# PS: `soong_ui.bash` is called with `--make-mode` already.
soong_ui_bash() {
  "${ANDROID_BUILD_TOP}/build/soong/soong_ui.bash" --make-mode \
    TARGET_PRODUCT="${TARGET_PRODUCT}" \
    TARGET_RELEASE="${TARGET_RELEASE}" \
    TARGET_BUILD_VARIANT="${TARGET_BUILD_VARIANT}" "$@"
}

parse_args "$@"

set_android_build_top_var
set_target_device_var

assert_not_empty TARGET_PRODUCT
assert_not_empty TARGET_RELEASE
assert_not_empty TARGET_BUILD_VARIANT
assert_not_empty ANDROID_BUILD_TOP
assert_not_empty TARGET_DEVICE

echo "======================================="
log_info "Command line: $0 $*"
log_info "TARGET_PRODUCT=${TARGET_PRODUCT}"
log_info "TARGET_RELEASE=${TARGET_RELEASE}"
log_info "TARGET_BUILD_VARIANT=${TARGET_BUILD_VARIANT}"
log_info "ANDROID_BUILD_TOP=${ANDROID_BUILD_TOP}"


## Build sdv-binary-pdk.zip
echo "======================================="
log_info "Building sdv-binary-pdk.zip"
soong_ui_bash sdv-binary-pdk

# Inject binary PDK
echo "======================================="
log_info "Injecting binary PDK"
inject_binary_pdk

# Cleaning up
echo "======================================="
log_info "Cleaning up"
soong_ui_bash clean

# Build with binary PDK
echo "======================================="
log_info "Building with binary PDK"
export SDV_PREBUILT=true
exec "${ANDROID_BUILD_TOP}/build/soong/soong_ui.bash" "$@"
