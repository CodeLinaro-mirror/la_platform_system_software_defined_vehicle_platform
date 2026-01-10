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

print_help() {
  echo "Provisions the 3 SDV VMs that constitute the development SDV mesh. These VMs can be SDV"
  echo " Core or IVI or a mixture of those."
  echo ""
  echo "Usage:"
  echo ""
  echo "1. Start from a clean state:"
  echo ""
  echo "  cvd reset --clean-runtime-dir -y && cvd clear"
  echo ""
  echo "2. Create the 3 dev SDV VMs. You can create any of them as SDV Core or SDV IVI VMs by"
  echo "   issuing the create command in the respective environment:"
  echo ""
  echo "  sdv-cf create --instance_name=instance1"
  echo "  sdv-cf create --instance_name=instance2"
  echo "  sdv-cf create --instance_name=instance3"
  echo ""
  echo "3. Provision all 3 SDV VMs constituting the mesh:"
  echo ""
  echo "  sdv-provision-dev-mesh"
  echo ""
}

for i in "$@"; do
  case $i in
    -h|--help)
      print_help
      exit 1
      ;;
  esac
done

SERIAL1="0.0.0.0:6520"
SERIAL2="0.0.0.0:6521"
SERIAL3="0.0.0.0:6522"

# Exit early if any command fails
set -e

# Print issued commands
set -o xtrace

# AVB lock VM1
sdv-avb-lock "$SERIAL1"

# AVB lock VM2
sdv-avb-lock "$SERIAL2"

# AVB lock VM3
sdv-avb-lock "$SERIAL3"

FACTORY_TRUST="$(adb -s $SERIAL1 shell sdv_provisioning_tool)"
FACTORY_TRUST_NEXT_VM="$(adb -s $SERIAL2 shell sdv_provisioning_tool)"
if [ "${FACTORY_TRUST}" != "${FACTORY_TRUST_NEXT_VM}" ]; then
  # Stop printing issued commands
  set +o xtrace
  echo "The calculated factory trust is different on VMs:" >&2
  echo "  VM1: $FACTORY_TRUST" >&2
  echo "  VM2: $FACTORY_TRUST_NEXT_VM" >&2
  exit 1
fi
FACTORY_TRUST_NEXT_VM="$(adb -s $SERIAL3 shell sdv_provisioning_tool)"
if [ "${FACTORY_TRUST}" != "${FACTORY_TRUST_NEXT_VM}" ]; then
  # Stop printing issued commands
  set +o xtrace
  echo "The calculated factory trust is different on VMs:" >&2
  echo "  VM1: $FACTORY_TRUST" >&2
  echo "  VM3: $FACTORY_TRUST_NEXT_VM" >&2
  exit 1
fi

# Stop all devices, but do not wipe any data or status.
cvd --instance_name=instance1 stop
cvd --instance_name=instance2 stop
cvd --instance_name=instance3 stop

# Stop printing issued commands
set +o xtrace

echo ""
echo "The SDV VMs in the dev mesh are now provisioned and shut down. Restart them in SDV Boot"\
" Mode locked by issuing the following commands in their respective environments (e.g. SDV Core or"\
" IVI):"
echo ""
echo "sdv-cf start --instance_name=instance1 --boot_mode=locked --factory_trust=$FACTORY_TRUST"
echo "sdv-cf start --instance_name=instance2 --boot_mode=locked --factory_trust=$FACTORY_TRUST"
echo "sdv-cf start --instance_name=instance3 --boot_mode=locked --factory_trust=$FACTORY_TRUST"
