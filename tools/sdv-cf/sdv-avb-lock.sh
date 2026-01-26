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
# These fastboot commands wait for the device and automatically connect to it.
# TODO: b/376256325 - the userdata and metadata partitions should be wiped automatically when
#       changing between AVB locked and unlocked modes, these manual steps to wipe them should not
#       be needed with SDV Core Cutlefish, they are not needed with the IVI Cuttlefish target.
"$FASTBOOT" -s tcp:"$SERIAL" erase userdata
"$FASTBOOT" -s tcp:"$SERIAL" erase metadata
"$FASTBOOT" -s tcp:"$SERIAL" flashing lock
# TODO: this command would wait for the device to come online to fastboot, but that of course
#       never happens, because the device is rebooted to Android. Hence, the 1 second timeout,
#       before sending an interrupt signal to fastboot. There should be a more elegant solution
#       to this.
timeout --foreground -s 2 1 "$FASTBOOT" -s tcp:"$SERIAL" reboot || true
adb -s "$SERIAL" wait-for-device
