#!/bin/bash
# Copyright 2024 Google LLC

set -euo pipefail

# Exit Codes:
EXIT_ZIP_DOES_NOT_EXIST=1
EXIT_MISSING_PARAMETER=2
EXIT_COULD_NOT_CREATE_TEMPDIR=3

# Mandatory variables from the command line or env var.
: ${TARGET_PRODUCT:=}
: ${TARGET_RELEASE:=}
: ${TARGET_BUILD_VARIANT:=}

# Required variables for the script.
: ${ANDROID_BUILD_TOP:=}
: ${TARGET_DEVICE:=}
: ${DIST_DIR:=}

# Run these Soong modules on top of the binary PDK, after the
# automotive_services_samples.zip file has been applied (i.e, automotive
# samples are present in source)
# These targets are sorted by automotive service and then alphabetically.
AUTOMOTIVE_SAMPLE_TARGETS=(
  # Automotive Services Configuration and Calibration Samples
  "sdv_concal_sample_client"

  # Automotive Services Diagnostics Samples
  "com.sdv.oem.sample.diagnostics"
  "diag_v1_provider1_sample"
  "diag_v1_provider2_sample"
  "generate_vsidl_files_libdiagnostics_v1_sample_catalog_files"
  "generate_vsidl_files_single_bundle_com.sdv.oem.diagnostics.DiagnosticsAgent"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsGenerationTestForEventNameSupport"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsGenerationTestWithManyServersAndHandlers"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsProvider1"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsProvider2"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsSampleWithAuthentication"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsSampleWithDataItem"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsSampleWithEcuReset"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsSampleWithEvent"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsSampleWithFileTransfer"
  "generate_vsidl_files_single_bundle_com.sdv.oem.sample.diagnostics.DiagnosticsSampleWithSecurityAccess"
  "libdiagnostics_v1_sample_catalog"
  "liboem_diagnostics_sample_with_data_item"
  "liboem_diagnostics_sample_with_event"

  # Automotive Services User Preferences Samples
  "com.sdv.oem.user_preferences"
  "sdv_car_seats_service_stable"
  "sdv_hmi_service_stable"
  "sdv_hvac_service_stable"
  "libuser_preferences_service_stable"
  "libuser_controllable_service_impl_stable"
  "libuser_preferences_utils_stable"

  # Automotive Services Vehicle Power Management Samples
  "com.sdv.google.vpm.client"
  "vpm_power_state_client"
  "vpm_vehicle_state_client"
  "vepsm"

  # CoreServices Some/IP samples
  "middleware_someip_sample"
)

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

# The files generated in the out folder are deleted when running `m clean`.
# To retrieve those files again, we copy them to a folder in tmp, and retrieve
# the later on again.
store_dist_files() {
  local dist_location
  dist_location=$(realpath "${DIST_DIR}/sdv-binary-pdk")
  log_info "Storing sdv binary PDK dist files from $dist_location"
  cp --recursive --verbose "$dist_location" "$TEMP_LOCATION"
}

# The trap handler to clean up the temporary directory
cleanup_temporary_directory() {
  rm -rf "$TEMP_LOCATION"
  log_info "Deleted temp directory $TEMP_LOCATION"
}

apply_samples() {
  # remove the prebuilt automotive samples
  local automotive_samples_path
  automotive_samples_path=$(realpath "$ANDROID_BUILD_TOP/system/software_defined_vehicle/automotive_services/samples")
  rm -rf --verbose "$automotive_samples_path"

  unzip "${TEMP_LOCATION}/sdv-binary-pdk/automotive_services_samples.zip" -d "$ANDROID_BUILD_TOP"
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

# Create temporary directory to store dist files
TEMP_LOCATION=$(mktemp -d)
if [[ ! "$TEMP_LOCATION" || ! -d "$TEMP_LOCATION" ]]; then
  log_err "Could not create temp dir"
  exit $EXIT_COULD_NOT_CREATE_TEMPDIR
fi
trap cleanup_temporary_directory EXIT
log_info "Created temporary directory to store the built zip files at $TEMP_LOCATION"

# Build sdv-binary-pdk.zip
echo "======================================="
log_info "Building sdv-binary-pdk.zip"
soong_ui_bash sdv-binary-pdk dist

# Store the generated dist files at a safe location
echo "======================================="
log_info "Store dist files from dist/sdv-binary-pdk"
store_dist_files

# Inject binary PDK
echo "======================================="
log_info "Injecting binary PDK"
inject_binary_pdk

# !!! After the stage above all files that are not part of the binary PDK are
# !!! gone, for example this script as well.

# Cleaning up
echo "======================================="
log_info "Cleaning up"
soong_ui_bash clean

# Build with binary PDK
echo "======================================="
log_info "Building with binary PDK"
export SDV_PREBUILT=true
"${ANDROID_BUILD_TOP}/build/soong/soong_ui.bash" "$@"

# Apply Samples
echo "======================================="
log_info "Applying samples on top of the binary PDK"
apply_samples

# Build the samples
echo "======================================="
log_info "Building samples on top of the binary PDK"
soong_ui_bash "${AUTOMOTIVE_SAMPLE_TARGETS[@]}"
