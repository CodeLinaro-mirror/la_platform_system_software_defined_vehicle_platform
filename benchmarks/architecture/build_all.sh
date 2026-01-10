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

# Support script to make life easy.
# Takes care of all steps from generating to compiling and pushing the binaries.
# Assumes Cuttlefish or Osprey adb connection

set -e

if [[ $# -eq 0 ]]; then
  echo "Usage: $0 <cf1|cf2|os1|os2>"
  echo "  cf1: build for cuttlefish"
  echo "  cf2: build for cuttlefish cross vm"
  echo "  os1: build for osprey"
  echo "  os2: build for osprey cross vm"
  echo ""
  echo "  In the case of one vm, assumes that sdv-1 is running by default"
  echo "  But you can always overwrite the used IP addresses by setting the environment variables VM1_IP and VM2_IP"
  exit 1
fi

case "$1" in
  cf1)
    IP1="0.0.0.0:6520"
    IP2="0.0.0.0:6520"
    ;;
  cf2)
    IP1="0.0.0.0:6520"
    IP2="0.0.0.0:6521"
    ;;
  os1)
    IP1="127.0.0.1:5555"
    IP2="127.0.0.1:5555"
    ;;
  os2)
    IP1="127.0.0.1:5555"
    IP2="127.0.0.1:5556"
    ;;
  *)
    echo "Invalid first argument: must be cf1, cf2, os1 or os2"
    exit 1
    ;;
esac

if [[ -n "$VM1_IP" ]]; then
    IP1="$VM1_IP"
fi

if [[ -n "$VM2_IP" ]]; then
    IP2="$VM2_IP"
fi

cd $ANDROID_BUILD_TOP/system/software_defined_vehicle/platform/benchmarks/architecture
python3 gen.py

vsidlc --catalog-path ./catalog/ --output-path .

m sdv_benchmark_subscriber_throughput sdv_benchmark_publisher_throughput sdv_benchmark_subscriber_latency sdv_benchmark_publisher_latency sdv_benchmark_rpc_client sdv_benchmark_rpc_server

adb -s $IP1 push ${OUT}/product/bin/sdv_benchmark_subscriber_throughput data/local/tests/vendor
adb -s $IP2 push ${OUT}/product/bin/sdv_benchmark_publisher_throughput data/local/tests/vendor

adb -s $IP1 push ${OUT}/product/bin/sdv_benchmark_publisher_latency data/local/tests/vendor
adb -s $IP2 push ${OUT}/product/bin/sdv_benchmark_subscriber_latency data/local/tests/vendor

adb -s $IP1 push ${OUT}/product/bin/sdv_benchmark_rpc_client data/local/tests/vendor
adb -s $IP2 push ${OUT}/product/bin/sdv_benchmark_rpc_server data/local/tests/vendor