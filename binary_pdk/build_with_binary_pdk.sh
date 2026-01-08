#!/bin/bash
# Copyright (C) 2026 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

set -euo pipefail

# Exit Codes:
EXIT_MISSING_PARAMETER=2

# Mandatory variables from the command line or env var.
: ${TARGET_PRODUCT:=}
: ${TARGET_RELEASE:=}
: ${TARGET_BUILD_VARIANT:=}

# Required variables for the script.
: ${ANDROID_BUILD_TOP:=}
: ${TARGET_DEVICE:=}
: ${DIST_DIR:=}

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

# Adjust the `$ANDROID_BUILD_TOP` variable by either taking the one from the
# environment or computing it based on the script path.
set_android_build_top_var() {
  local script_dir=$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")

  if [[ -z "${ANDROID_BUILD_TOP}" ]]; then
    log_info "The \$ANDROID_BUILD_TOP variable is empty, using fallback"

    # This assumes that this script is in `system/software_defined_vehicle/platform/binary_pdk`
    ANDROID_BUILD_TOP=$(realpath "${script_dir}/../../../..")
  fi
}

# Setting the DIST_DIR variable to out/dist in case it is not set in the
# environment. It is used to find the sample zip files.
set_dist_var() {
  if [[ -z "${DIST_DIR}" ]]; then
    log_info "The \$DIST_DIR variable is empty, using fallback"

    local alternate_dist_location
    alternate_dist_location="$ANDROID_BUILD_TOP/out/dist"
    DIST_DIR=$(realpath "${alternate_dist_location}")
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

parse_args "$@"

set_android_build_top_var
set_target_device_var
set_dist_var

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
log_info "DIST_DIR=${DIST_DIR}"

log_info "Handing over to Soong to build the target as normal"
exec "${ANDROID_BUILD_TOP}/build/soong/soong_ui.bash" "$@"
