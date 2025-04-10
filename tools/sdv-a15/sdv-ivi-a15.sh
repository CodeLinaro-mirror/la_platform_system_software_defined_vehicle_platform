#!/usr/bin/env bash
# Copyright 2025 Google LLC

# To override the default root and output directory for Android 16 and 15 use cmd line options or
# declare environment variables with the respective names.
ROOT_DIR_A16="${ROOT_DIR_A16:-$HOME/sdv/main-swcar-dev}"
ROOT_DIR_A15="${ROOT_DIR_A15:-$HOME/sdv/24Q4-release}"
OUT_DIR_A16_SDV="${OUT_DIR_A16_SDV:-out_sdv}"
OUT_DIR_A16_IVI="${OUT_DIR_A16_IVI:-out}"
OUT_DIR_A15_IVI="${OUT_DIR_A15_IVI:-out}"
COMMAND=""

print_help() {
  local TOOL_NAME=$(basename "$0")
  echo "Helps putting together the Android 15 IVI image"
  echo ""
  echo "Usage:"
  echo "$TOOL_NAME COMMAND OPTIONS"
  echo ""
  echo "Commands:"
  echo "  build              Builds the Android 16 SDV and Android 15 IVI images."
  echo "  create             Creates the VMs for Android 16 SDV and Android 15 IVI."
  echo "  build_and_create   Builds the images and creates the VMs."
  echo "                     Equivalent to running the tool with 'build' and 'create'."
  echo "  print_a15_ivi_env  Prints the commands for opening an Android 15 IVI shell."
  echo "  print_a16_ivi_env  Prints the commands for opening an Android 16 IVI shell."
  echo "  a15-sdv-cf         Invoke 'sdv-cf \$@' with remaining arguments in the"
  echo "                     Android 15 IVI shell. Consumes all remaining arguments."
  echo "  a16-sdv-cf         Invoke 'sdv-cf \$@' with remaining arguments in the"
  echo "                     Android 16 SDV shell. Consumes all remaining arguments."
  echo ""
  echo "Options:"
  echo "  --a15_root_repo_dir=..."
  echo "          [OPTIONAL] The cloned A15 repo root directory. Default: $ROOT_DIR_A15"
  echo "  --a16_root_repo_dir=..."
  echo "          [OPTIONAL] The cloned A16 repo root directory. Default: $ROOT_DIR_A16"
  echo "  --a15_ivi_out_dir=..."
  echo "          [OPTIONAL] The OUT_DIR for the A15 repo. Default: $OUT_DIR_A15_IVI"
  echo "  --a16_ivi_out_dir=..."
  echo "          [OPTIONAL] The OUT_DIR for the A16 repo. Default: $OUT_DIR_A16_IVI"
  echo "  --a16_sdv_out_dir=..."
  echo "          [OPTIONAL] The OUT_DIR for the A16 repo. Default: $OUT_DIR_A16_SDV"
  echo ""
  echo "  -h|--help        Prints what you're seeing here an exits."
}

if [ "$#" -eq 0 ]; then
  print_help
  exit 1
fi

for i in "$@"; do
  case $i in
    --a15_root_repo_dir=*)
      ROOT_DIR_A15="${i#*=}"
      shift # past argument=value
      ;;
    --a16_root_repo_dir=*)
      ROOT_DIR_A16="${i#*=}"
      shift # past argument=value
      ;;
    --a15_ivi_out_dir=*)
      OUT_DIR_A15_IVI="${i#*=}"
      shift # past argument=value
      ;;
    --a16_ivi_out_dir=*)
      OUT_DIR_A16_IVI="${i#*=}"
      shift # past argument=value
      ;;
    --a16_sdv_out_dir=*)
      OUT_DIR_A16_SDV="${i#*=}"
      shift # past argument=value
      ;;
    -h|--help)
      print_help
      exit 1
      ;;
    build|create|build_and_create|print_a15_ivi_env|print_a16_ivi_env)
      COMMAND=$i
      shift # past command
      ;;
    a15-sdv-cf|a16-sdv-cf)
      COMMAND=$i
      shift # past command
      break
      ;;
    -*)
      echo "Unknown option: $i"
      exit 1
      ;;
    *)
      echo "Unknown command: $i"
      exit 1
      ;;
  esac
done

START_A16_SDV_ENV="cd ${ROOT_DIR_A16}; export OUT_DIR=${OUT_DIR_A16_SDV}; source build/envsetup.sh; lunch sdv_core_cf-next-userdebug"
START_A16_IVI_ENV="cd ${ROOT_DIR_A16}; export OUT_DIR=${OUT_DIR_A16_IVI}; source build/envsetup.sh; lunch sdv_ivi_cf-next-userdebug"
START_A15_IVI_ENV="cd ${ROOT_DIR_A15}; export OUT_DIR=${OUT_DIR_A15_IVI}; source build/envsetup.sh; lunch sdv_ivi_prebuilt_cf-next-userdebug"

if [ -z "${COMMAND}" ]; then
  echo "Missing command. Run with --help for available commands."
  exit 1
elif [ "${COMMAND}" = "print_a16_ivi_env" ]; then
  echo "${START_A16_IVI_ENV}"
  exit 0
elif [ "${COMMAND}" = "print_a15_ivi_env" ]; then
  echo "${START_A15_IVI_ENV}"
  exit 0
fi

echo "Android 16 root_dir: ${ROOT_DIR_A16}"
echo "Android 15 root_dir: ${ROOT_DIR_A15}"

declare -A ALL_PIDS

clean_up() {
  #kill all started processes
  for process_name in "${!ALL_PIDS[@]}"; do
    local pid="${ALL_PIDS[$process_name]}"
    if ps --pid "${pid}" >/dev/null; then
      echo "Killing ${process_name}: ${pid}"
      # Kill entire process group, not just the top level child process.
      kill ${pid} 2>/dev/null &
    fi
  done
}
trap "clean_up" EXIT

runCmd() {
  if [ -z "$1" ]; then
    echo "Usage: runCmd <command>"
    return 1
  fi

  # Start a new shell and execute the command, then wait for it
  (bash -c "$@") &
  local pid=$!
  ALL_PIDS["$@ (pid=$pid)"]=$pid
  echo "Started process '$@' in a new shell with PID: $pid at: $(date +'%Y-%m-%d %H:%M:%S')"
  wait "$pid"
  echo "Process '$@' (PID: $pid) finished at: $(date +'%Y-%m-%d %H:%M:%S')."
}

runA16SdvCmd() {
  runCmd "${START_A16_SDV_ENV}; $@"
}

runA15IviCmd() {
  runCmd "${START_A15_IVI_ENV}; $@"
}

buildCommand() {
  # A16 IVI build steps - create APEX
  # Switch the A16 config to support IVI acl provider
  sed -i 's/^$(call soong_config_set,sdv_authz,acl_provider_type,sdv_acl_provider)/$(call soong_config_set,sdv_authz,acl_provider_type,ivi_acl_provider)/g' "${ROOT_DIR_A16}/device/google/sdv/sdv_core_base/BoardConfig.mk"
  cat "${ROOT_DIR_A16}/device/google/sdv/sdv_core_base/BoardConfig.mk" | grep acl_provider
  sleep 1
  runA16SdvCmd "make droid dist sdv-comms-for-ivi -j 128"
  # Revert the A16 config
  sed -i 's/^$(call soong_config_set,sdv_authz,acl_provider_type,ivi_acl_provider)/$(call soong_config_set,sdv_authz,acl_provider_type,sdv_acl_provider)/g' "${ROOT_DIR_A16}/device/google/sdv/sdv_core_base/BoardConfig.mk"
  cat "${ROOT_DIR_A16}/device/google/sdv/sdv_core_base/BoardConfig.mk" | grep acl_provider

  # A15 IVI build step - Add the sdv_ivi_prebuilt_cf target to A15
  rm -rf "${ROOT_DIR_A15}/device/google/sdv"
  cp -r "${ROOT_DIR_A16}/system/software_defined_vehicle/core_services/sdv_comms_for_ivi/device" "${ROOT_DIR_A15}/device/google/sdv"
  for ANDROID_BP_IN in $(find "${ROOT_DIR_A15}/device/google/sdv/" -type f -name "Android.bp.in"); do
    ANDROID_BP=${ANDROID_BP_IN%.in}
    echo "Rename: ${ANDROID_BP_IN}"
    echo "    to: ${ANDROID_BP}"
    mv "${ANDROID_BP_IN}" "${ANDROID_BP}"
  done
  # A15 IVI build step - Create the product_comp_matrix.xml symlink
  (cd "${ROOT_DIR_A15}/device/google/sdv/sdv_ivi_prebuilt_cf" &&
   ln -s sdv_comms/product_comp_matrix.xml product_comp_matrix.xml)
  # A15 IVI build step - Extract the APEX from the A16 SDV image to the A15 IVI repo
  mkdir -p "${ROOT_DIR_A15}/device/google/sdv/sdv_ivi_prebuilt_cf/sdv_comms"
  unzip "${ROOT_DIR_A16}/${OUT_DIR_A16_SDV}/dist/sdv-comms-for-ivi/sdv-comms-for-ivi.zip" -d "${ROOT_DIR_A15}/device/google/sdv/sdv_ivi_prebuilt_cf/sdv_comms"
  # A15 IVI build step - Cherry-pick the CLs:
  #    “Add support for vvmtruststore partition to Cuttlefish”
  #    "Add default_vvmtruststore_file_name parameter"
  (cd "${ROOT_DIR_A15}/device/google/cuttlefish";
    if [ "$(git rev-parse --abbrev-ref HEAD)" = "b2_vvmtruststore_cf" ]; then
        echo "Already on b2_vvmtruststore_cf, nothing to do..."
    else
        repo start b2_vvmtruststore_cf
        git fetch https://android.googlesource.com/device/google/cuttlefish refs/changes/61/3290461/5
        git cherry-pick FETCH_HEAD
        git fetch https://android.googlesource.com/device/google/cuttlefish refs/changes/99/3551899/4
        git cherry-pick FETCH_HEAD
    fi
  )

  # Build the A16 SDV and A15 IVI images
  runA15IviCmd "m installclean && m"
  runA16SdvCmd "m installclean && m"
  # A15 IVI post-build step - Copy the vvmtruststore images from the A16 to the A15 IVI output directory.
  cp "${ROOT_DIR_A16}/${OUT_DIR_A16_SDV}/target/product/sdv_core_cf/vvmtruststore.img" \
     "${ROOT_DIR_A15}/${OUT_DIR_A15_IVI}/target/product/sdv_ivi_prebuilt_cf/vvmtruststore.img"
  cp "${ROOT_DIR_A16}/${OUT_DIR_A16_SDV}/target/product/sdv_core_cf/vvmtruststore_preprovisioned_instance1.img" \
     "${ROOT_DIR_A15}/${OUT_DIR_A15_IVI}/target/product/sdv_ivi_prebuilt_cf/vvmtruststore_preprovisioned_instance1.img"
  cp "${ROOT_DIR_A16}/${OUT_DIR_A16_SDV}/target/product/sdv_core_cf/vvmtruststore_preprovisioned_instance2.img" \
     "${ROOT_DIR_A15}/${OUT_DIR_A15_IVI}/target/product/sdv_ivi_prebuilt_cf/vvmtruststore_preprovisioned_instance2.img"
  cp "${ROOT_DIR_A16}/${OUT_DIR_A16_SDV}/target/product/sdv_core_cf/vvmtruststore_preprovisioned_instance3.img" \
     "${ROOT_DIR_A15}/${OUT_DIR_A15_IVI}/target/product/sdv_ivi_prebuilt_cf/vvmtruststore_preprovisioned_instance3.img"
}

createCommand() {
  cvd clear; cvd reset -y; cvd reset -y;

  # A16 run steps
  runA16SdvCmd 'cvd create -vsock_guest_cid=3 -base_instance_num=1 --extra_bootconfig_args="androidboot.sdv.instance_name=instance1 androidboot.virt.address=3"'
  adb -s 0.0.0.0:6520 wait-for-device
  adb -s 0.0.0.0:6520 root

  # A15 run steps
  # TODO: b/409265231 - Remove --enable_sandbox=false option
  runA15IviCmd 'cvd create -vsock_guest_cid=4 -base_instance_num=2 -memory_mb=2048 --extra_bootconfig_args="androidboot.sdv.instance_name=instance2 androidboot.virt.address=4" --enable_sandbox=false'
  adb -s 0.0.0.0:6521 wait-for-device
  adb -s 0.0.0.0:6521 root
}


# Be verbose for the build steps to allow for better debugging
set -e
set -x
set -o xtrace

if [ "${COMMAND}" = "build" ]; then
  buildCommand
elif [ "${COMMAND}" = "create" ]; then
  createCommand
elif [ "${COMMAND}" = "build_and_create" ]; then
  buildCommand
  createCommand
elif [ "${COMMAND}" = "a15-sdv-cf" ]; then
  bash -c "${START_A15_IVI_ENV}; sdv-cf \"\$@\"" bash "$@"
elif [ "${COMMAND}" = "a16-sdv-cf" ]; then
  bash -c "${START_A16_SDV_ENV}; sdv-cf \"\$@\"" bash "$@"
else
  echo "Unknown command: ${COMMAND}"
  exit 1
fi
