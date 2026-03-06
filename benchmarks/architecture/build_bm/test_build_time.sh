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

# This script runs multiple Builds of an APEX target 'com.sdv.bechnmark'
# for different sizes of the same.
# This script relies on the python gen_multiple_sb.py script to generate catalogs of different sized
# and then:
# - builds the APEX
# - clean up cf devices
# - starts a new cf device to check the APEX folder size
# - retrieves additional information about intermediate library size generated during the build process

set -e

SCRIPT_DIR="$(dirname "$(readlink -f "$0")")"
pushd "$SCRIPT_DIR"

measurement() {
    m clean &> /dev/null

    # Measure the time required to complete an APEX build process
    /usr/bin/time -v m com.android.sdv.sample.benchmark > /dev/null

    echo "BUILD EVERYTHING"
    # build everything to be sure the image is updated
    m -j &> /dev/null

    echo "RESETTING CVD"
    # reset cuttlefish instances
    cvd reset -y &> /dev/null || true; cvd rm &> /dev/null || true; cvd clear &> /dev/null || true

    # create new cf instance
    cvd create -report_anonymous_usage_stats=yes &> /dev/null

    echo "WAIT FOR DEVICE"
    # wait for cf to be active
    adb wait-for-device

    # get size of the apex
    adb root
    echo "apex size on device: $(adb shell du -sh /apex/com.android.sdv.sample.benchmark | awk '{print $1}')"

    # start service bundle and read RAM used by that PID
    adb shell setprop sdv.authz.enable false
    adb shell sdv_service_bundle start local-vm:com.android.sdv.sample.benchmark.Publisher0ServiceBundle/instance1
    PID=$(adb shell ps -A -o PID,NAME | grep Publisher0 | grep -oE "[[:space:]]+[0-9]+[[:space:]]+")
    adb shell ps -p"$PID"

    # gather rlib size
    echo "rlib details"
    find "$OUT"/../../../soong/.intermediates/ -name libbenchmark_messages_big_catalog.rlib -type f -exec stat -c "%y %s %n" {} \;
    find "$OUT" -name libbenchmark_messages_big_catalog.rlib -type f -exec stat -c "%y %s %n" {} \;

    echo "ffi_library details"
    find "$OUT"/../../../soong/.intermediates/ -name libsdv_benchmark_zero.so -type f -exec stat -c "%y %s %n" {} \;
    find "$OUT" -name libsdv_benchmark_zero.so -type f -exec stat -c "%y %s %n" {} \;

    # gather dylib size
    echo "dylib details"
    find "$OUT"/../../../soong/.intermediates/ -name libbenchmark_messages_big_catalog.dylib.so -type f -exec stat -c "%y %s %n" {} \;
    find "$OUT" -name libbenchmark_messages_big_catalog.dylib.so -type f -exec stat -c "%y %s %n" {} \;
}

execute_test() {
    # $1 is the number of service_bundle we want to create
    # this script assumes we create the same number of pubsub service_bundle and rpc service_bundle
    # and mixed service_bundle (which has both one server, on client, one publisher and one subscriber)
    # all other parameter are forwarded to the gen_multiple_sb.py script
    local pub_num="$1"
    local rpc_num="$1"
    local mixed_num="$1"
    shift

    echo "execute test --pub $pub_num --rpc $rpc_num --mixed $mixed_num $* ... start $(date)"

    rm -rf catalog/
    python3 gen_multiple_sb.py --pub "$pub_num" --rpc "$rpc_num" --mixed "$mixed_num" "$@"

    measurement

    # print test results
    echo "execute test --pub $pub_num --rpc $rpc_num --mixed $mixed_num $* ... stop $(date)"

}

execute_test_split() {
    # $1 is the number of service_bundle we want to create
    # this script assumes we create the same number of pubsub service_bundle and rpc service_bundle
    # and mixed service_bundle (which has both one server, on client, one publisher and one subscriber)
    # all other parameter are forwarded to the gen_multiple_sb.py script
    local pub_num="$1"
    local rpc_num="$1"
    local mixed_num="$1"
    shift

    echo "execute test split --pub $pub_num --rpc $rpc_num --mixed $mixed_num $* ... start $(date)"

    rm -rf catalog/
    python3 gen_multiple_sb.py --pub "$pub_num" --rpc "$rpc_num" --mixed "$mixed_num" "$@"

    python3 splitting.py --pub "$pub_num" --rpc "$rpc_num" --mixed "$mixed_num"

    measurement

    # print test results
    echo "execute test split --pub $pub_num --rpc $rpc_num --mixed $mixed_num $* ... stop $(date)"
}

CATALOG_SIZES=(1000 1500 2000)

# one global proto file
for CATALOG_SIZE in "${CATALOG_SIZES[@]}"; do
    execute_test "$CATALOG_SIZE"
    execute_test "$CATALOG_SIZE" --prefer-rlib

    # one single proto file per message
    execute_test "$CATALOG_SIZE" --split-proto
    execute_test "$CATALOG_SIZE" --split-proto --prefer-rlib

    # execute tests with multiple protobuf_target
    execute_test_split "$CATALOG_SIZE" --split-proto
    execute_test_split "$CATALOG_SIZE" --split-proto --prefer-rlib

    # one single proto file per message and one single vsidl file per service bundle
    execute_test "$CATALOG_SIZE" --split-proto --split-vsidl
    execute_test "$CATALOG_SIZE" --split-proto --split-vsidl --prefer-rlib

    # one single vsidl file per service bundle
    execute_test "$CATALOG_SIZE" --split-vsidl
    execute_test "$CATALOG_SIZE" --split-vsidl --prefer-rlib
done

popd
