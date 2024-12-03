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

# Exit early if any command fails
set -e

# Print issued commands
set -o xtrace

adb -s "$SERIAL" wait-for-device
adb -s "$SERIAL" reboot bootloader
sleep 5 # give some time to the reboot to happen
fastboot connect tcp:"$SERIAL"
sleep 2
# TODO: b/376256325 - the userdata and metadata partitions should be wiped automatically when
#       changing between AVB locked and unlocked modes, these manual steps to wipe them should not
#       be needed with SDV Core Cutlefish, they are not needed with the IVI Cuttlefish target.
fastboot -s tcp:"$SERIAL" erase userdata
fastboot -s tcp:"$SERIAL" erase metadata
fastboot -s tcp:"$SERIAL" flashing lock
fastboot -s tcp:"$SERIAL" reboot # you need to manually Ctrl+C as the wait never ends.
