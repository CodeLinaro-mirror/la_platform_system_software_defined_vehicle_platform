#!/bin/sh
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

TOOL_NAME=$(basename "$0")

COMMAND=""
DICE_HANDOVER_FILENAME=""

# The vvmconfig.example file that the sample SDV VM lunch targets have define
# a vehicle mesh of three VMs named "instance1", "instance2" and "instance3".
# If not specified on the command line, we default to the VM name below.
SDV_INSTANCE_NAME="instance1"

FACTORY_TRUST=""
SDV_BOOT_MODE="locked"
AUTHZ_ENABLE="true"
PREPROVISIONED="img"
ENFORCE_SELINUX="true"
ENABLE_SANDBOX="true"

GOT_BLANK_ARG="false"
GOT_PREPROVISIONED_ARG="false"

print_help() {
  echo "Helps putting toguether the very long list of parameters needed to properly create or"
  echo "start a sample SDV VM with Cuttlefish."
  echo "It expects either an sdv_core_cf or an sdv_ivi_cf lunch target that was already built with m"
  echo ""
  echo "Usage:"
  echo "$TOOL_NAME COMMAND OPTIONS"
  echo ""
  echo "Commands:"
  echo "  create                    Issues a \"cvd create\""
  echo "  start                     Issues a \"cvd start\""
  echo ""
  echo "Options:"
  echo "  -i|--instance_name=...   The SDV VM instance name. Default: $SDV_INSTANCE_NAME"
  echo "  -d|--dice_handover=...   [OPTIONAL] The init_open_dice DICE handover file."
  echo "  -b|--boot_mode=...       [OPTIONAL] The SDV Boot Mode. Either locked or unlocked. Default: $SDV_BOOT_MODE"
  echo "  -f|--factory_trust=...   [OPTIONAL] The VVMFactoryTrust. Default: automatically set"
  echo "                           Useful when testing the factory provisioning flow."
  echo "  -z|--authz_enable=...    [OPTIONAL] Set Authz enforcement mode: permissions_only|acls_only|lenient|strict|disabled|true|false. Default: $AUTHZ_ENABLE"
  echo "  --blank                  [OPTIONAL] Use a blank vvmtruststore image. Useful to test the factory"
  echo "                                      provisioning flow."
  echo "  -s|--enforce_selinux=... [OPTIONAL] Enable/disable SELinux. Default: $ENFORCE_SELINUX"
  echo "  --enable_sandbox=...     [OPTIONAL] Enable/disable sandbox. Default: $ENABLE_SANDBOX"
  echo "                           b/409265231 - TODO: Remove sandbox option once undelying kernel bug is fixed."
  echo "  -h|--help                Prints what you're seeing here an exits."
}

if [ "$#" -eq 0 ]; then
  print_help
  exit 1
fi

for i in "$@"; do
  case $i in
    -i=*|--instance_name=*)
      SDV_INSTANCE_NAME="${i#*=}"
      shift # past argument=value
      ;;
    -d=*|--dice_handover=*)
      DICE_HANDOVER_FILENAME="${i#*=}"
      shift # past argument=value
      ;;
    -b=*|--boot_mode=*)
      SDV_BOOT_MODE="${i#*=}"
      shift # past argument=value
      ;;
    -f=*|--factory_trust=*)
      FACTORY_TRUST="${i#*=}"
      shift # past argument=value
      ;;
    -z=*|--authz_enable=*)
      AUTHZ_ENABLE="${i#*=}"
      shift # past argument=value
      ;;
    -p|--preprovisioned)
      GOT_PREPROVISIONED_ARG="true"
      echo "WARNING: --preprovisioned is obsolete. It is now the default behavior."
      echo ""
      PREPROVISIONED="img"
      shift # past argument
      ;;
    -p=*|--preprovisioned=*)
      GOT_PREPROVISIONED_ARG="true"
      PREPROVISIONED="${i#*=}"
      shift # past argument
      ;;
    -a|--dice_authn)
      echo "WARNING: --dice_authn is obsolete, because DICE-based authentication is always enabled"
      echo ""
      shift # past argument
      ;;
    -s=*|--enforce_selinux=*)
      ENFORCE_SELINUX="${i#*=}"
      shift # past argument
      ;;
    --enable_sandbox=*)
      ENABLE_SANDBOX="${i#*=}"
      shift # past argument
      ;;
    --blank)
      GOT_BLANK_ARG="true"
      PREPROVISIONED="none"
      shift # past argument
      ;;
    -h|--help)
      print_help
      exit 1
      ;;
    create|start)
      COMMAND=$i
      shift # past command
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

if [ -z "${COMMAND}" ]; then
  echo "Missing command. Run with --help for available commands."
  exit 1
fi

if [ "${GOT_BLANK_ARG}" = "true" ] && [ "${GOT_PREPROVISIONED_ARG}" = "true" ]; then
  echo "The arguments --preprovisioned and --blank cannot be used together."
  exit 1
fi

# HBK = The hardware-backed key used by the fake KeyMint implementation.
# Used to generate the UDS (Unique Device Secret) of its DICE Chain.
# In other words: the HBK defines the UDS of the Secure World DICE Chain.
#
# All HBK values below are just random bytes. The important thing is that each
# SDV VM has a different one, to emulate the situation where each SDV VM sits in
# a different piece of hardware.
#
# androidboot.virt.address is a hack needed for the IP address configuration of
# the VM's network interface
# See device/google/sdv/sdv_cf/ethernet/ethernet.sh
if [ "$SDV_INSTANCE_NAME" = "instance1" ]; then
  VIRT_ADDRESS="androidboot.virt.address=3"
  HBK="799da7577efd41d5b27810c5952fcec0291cbcfd687e77ac9a6cec8370651b1d"
elif [ "$SDV_INSTANCE_NAME" = "instance2" ]; then
  VIRT_ADDRESS="androidboot.virt.address=4"
  HBK="a3b876291ff7341d861e325406b96a0b58d0a3daf6b030681b8afc24b84d1160"
elif [ "$SDV_INSTANCE_NAME" = "instance3" ]; then
  VIRT_ADDRESS="androidboot.virt.address=5"
  HBK="c1e9daeff3917170e81ea6fe9157ebbc95982462b6c7e622082c22db71972e83"
else
  echo "Invalid instance name: $SDV_INSTANCE_NAME"
  exit 1
fi

if [ "${PREPROVISIONED}" = "img" ] || [ "${PREPROVISIONED}" = "etc" ]; then
  # Set the factory trust to match the preprovisioned uds_pubs
  if [ -z "${FACTORY_TRUST}" ]; then
    # SHA256(uds_pubs)
    FACTORY_TRUST="c779a73d0595a6814ba0414a419e99ad4026ad0feb603f2ad80ee6a9e4d1adb7"
  fi
elif [ "${PREPROVISIONED}" = "none" ]; then
  if [ -z "${FACTORY_TRUST}" ]; then
    # 00 indicates that the factory trust has not yet been written.
    FACTORY_TRUST="00"
  fi
else
  echo "Invalid value for --preprovisioned: ${PREPROVISIONED}"
  exit 1
fi


if [ "${PREPROVISIONED}" = "etc" ]; then
  if [ "${SDV_BOOT_MODE}" = "unlocked" ]; then
    echo "A /vvmtruststore that is bind-mounted from /etc cannot be writable (--boot_mode=unlocked)"
    exit 1
  fi
fi

if [ "${PREPROVISIONED}" = "img" ]; then
  # Truncate the instance name (e.g. instance1 -> 1), because, due to character count limits, the
  # image files don't have "instance" in their names.
  VVM_IMG_ID="${SDV_INSTANCE_NAME#instance}"
  VVMTRUSTSTORE_IMG_FILENAME="vvmtruststore_preprovisioned_${VVM_IMG_ID}.img"
else
  VVMTRUSTSTORE_IMG_FILENAME="vvmtruststore.img"
fi

PARAM_INSTANCE_NAME="androidboot.sdv.instance_name=$SDV_INSTANCE_NAME"
PARAM_BOOT_MODE="androidboot.sdv.boot_mode=$SDV_BOOT_MODE"

if [ -z "$DICE_HANDOVER_FILENAME" ]; then
  PARAM_DICE_HANDOVER="androidboot.sdv.init_open_dice.sample_file=dice_handover_$SDV_INSTANCE_NAME"
else
  PARAM_DICE_HANDOVER="androidboot.sdv.init_open_dice.sample_file=$2"
fi

PARAM_FACTORY_TRUST="androidboot.sdv.vvmfactorytrust=$FACTORY_TRUST"
PARAM_HBK="androidboot.sdv.keymint.rpc.hbk=${HBK}"
PARAM_AUTHZ_ENABLE="androidboot.sdv.authz.enable=$AUTHZ_ENABLE"

# Build our long list of kernel parameters
PARAMS="${PARAM_INSTANCE_NAME} ${PARAM_BOOT_MODE} ${VIRT_ADDRESS}"
PARAMS="${PARAMS} ${PARAM_DICE_HANDOVER} ${PARAM_FACTORY_TRUST}"
PARAMS="${PARAMS} ${PARAM_HBK} ${PARAM_AUTHZ_ENABLE}"
if [ "${PREPROVISIONED}" != "none" ]; then
  # init needs to know that we are using a preprovisioned vvmstruststore mount.
  # So that it can set the SELinux context and file onwership appropriately. See
  # //device/google/sdv/sdv_cf/vvmtruststore.rc
  PARAMS="${PARAMS} androidboot.sdv.preprovisioned_vvmtruststore=${PREPROVISIONED}"

  # To further simplify the setup of the SDV VM, skip the need of the
  # AVB-locking step when using a preprovisioned vvmtruststore image.
  # Enables developers and automated tests to create a working SDV Boot Mode LOCKED
  # VM.
  # Ideally it should be possible to create a cuttlefish VM that is already
  # AVB-locked.
  PARAMS="${PARAMS} androidboot.sdv.ignore_avb_state=true"
fi

# Similar to an OEM setup, start someip agents only on one SDV Instance
if [ "${SDV_INSTANCE_NAME}" = "instance1" ]; then
  PARAMS="${PARAMS} androidboot.sdv.someip.enable=true"
else
  PARAMS="${PARAMS} androidboot.sdv.someip.enable=false"
fi

# Exit if a command fails
set -e

# Print issued commands
set -o xtrace

cvd \
 -instance_name="$SDV_INSTANCE_NAME" \
 "$COMMAND" \
 -guest_enforce_security="$ENFORCE_SELINUX" \
 -report_anonymous_usage_stats=y \
 -extra_bootconfig_args="$PARAMS" \
 -default_vvmtruststore_file_name="$VVMTRUSTSTORE_IMG_FILENAME" \
 --enable_sandbox="$ENABLE_SANDBOX"
