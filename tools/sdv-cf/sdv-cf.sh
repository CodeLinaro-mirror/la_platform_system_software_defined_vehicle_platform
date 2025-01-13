#!/bin/sh
# Copyright 2024 Google LLC

TOOL_NAME=$(basename "$0")

COMMAND=""
DICE_HANDOVER_FILENAME=""
SDV_INSTANCE_NAME=""
FACTORY_TRUST="00"
SDV_BOOT_MODE="unlocked"

print_help() {
  echo "Helps putting toguether the very long list of parameters needed to properly create or"
  echo "start an SDV VM with Cuttlefish."
  echo "It expects an SDV lunch target that was built with: m && m custom_images"
  echo ""
  echo "Usage:"
  echo "$TOOL_NAME COMMAND OPTIONS"
  echo ""
  echo "Commands:"
  echo "  create                 Issues a \"cvd create\""
  echo "  start                  Issues a \"cvd start\""
  echo ""
  echo "Options:"
  echo "  -i|--instance_name=... The SDV VM instance name"
  echo "  -d|--dice_handover=... [OPTIONAL] The init_open_dice DICE handover file."
  echo "  -b|--boot_mode=...     [OPTIONAL] The SDV Boot Mode. Either locked or unlocked. Default: $SDV_BOOT_MODE"
  echo "  -f|--factory_trust=... [OPTIONAL] The VVMFactoryTrust. Default: $FACTORY_TRUST"
  echo "  -h|--help              Prints what you're seeing here an exits."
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

PARAM_INSTANCE_NAME="androidboot.sdv.instance_name=$SDV_INSTANCE_NAME"
PARAM_BOOT_MODE="androidboot.sdv.boot_mode=$SDV_BOOT_MODE"

if [ -z "$DICE_HANDOVER_FILENAME" ]; then
  PARAM_DICE_HANDOVER="androidboot.sdv.init_open_dice.sample_file=dice_handover_$SDV_INSTANCE_NAME"
else
  PARAM_DICE_HANDOVER="androidboot.sdv.init_open_dice.sample_file=$2"
fi

PARAM_FACTORY_TRUST="androidboot.sdv.vvmfactorytrust=$FACTORY_TRUST"
PARAM_HBK="androidboot.sdv.keymint.rpc.hbk=${HBK}"

# Build our long list of kernel parameters
PARAMS="${PARAM_INSTANCE_NAME} ${PARAM_BOOT_MODE} ${VIRT_ADDRESS}"
PARAMS="${PARAMS} ${PARAM_DICE_HANDOVER} ${PARAM_FACTORY_TRUST}"
PARAMS="${PARAMS} ${PARAM_HBK}"

# Exit if a command fails
set -e

if [ ! -f "$ANDROID_PRODUCT_OUT/vvmtruststore.img" ]; then
    echo "Building vvmstruststore.img"
    echo ""
    m custom_images
fi

# Print issued commands
set -o xtrace

cvd \
 -instance_name="$SDV_INSTANCE_NAME" \
 "$COMMAND" \
 -report_anonymous_usage_stats=y \
 -extra_bootconfig_args="$PARAMS" \
 -vvmtruststore_path="$ANDROID_PRODUCT_OUT/vvmtruststore.img"
