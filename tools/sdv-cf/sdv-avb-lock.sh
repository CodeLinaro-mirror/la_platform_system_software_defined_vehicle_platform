#!/bin/sh
# Copyright 2024 Google LLC

TOOL_NAME=$(basename $0)

# TODO: Account for the presence of the ANDROID_SERIAL environment variable.
# Note that it would still have to be passed explicitly to fastboot.
if [ "$#" -ne 1 ]; then
    echo "Usage: "$TOOL_NAME" ADB_SERIAL"
    exit 1
fi

SERIAL=$1

# Use the fastboot from the build environment when it's set. This also makes the script use the
# fastboot from the build artifacts in the QA flow.
if [ -z "$ANDROID_HOST_OUT" ]; then
  FASTBOOT="fastboot"
else
  FASTBOOT="$ANDROID_HOST_OUT/bin/fastboot"
fi

# Exit early if any command fails
set -e

# Print issued commands
set -o xtrace

adb -s "$SERIAL" wait-for-device
adb -s "$SERIAL" reboot bootloader
sleep 10 # give some time to the reboot to happen
"$FASTBOOT" connect tcp:"$SERIAL"
sleep 2
# TODO: b/376256325 - the userdata and metadata partitions should be wiped automatically when
#       changing between AVB locked and unlocked modes, these manual steps to wipe them should not
#       be needed with SDV Core Cutlefish, they are not needed with the IVI Cuttlefish target.
"$FASTBOOT" -s tcp:"$SERIAL" erase userdata
"$FASTBOOT" -s tcp:"$SERIAL" erase metadata
"$FASTBOOT" -s tcp:"$SERIAL" flashing lock
"$FASTBOOT" -s tcp:"$SERIAL" reboot # you need to manually Ctrl+C as the wait never ends.
