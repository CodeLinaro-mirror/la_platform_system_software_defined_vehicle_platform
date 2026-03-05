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

import os
import math
import fnmatch
import subprocess
import re
import argparse
import datetime

def get_folders_in_path(folder_path):
    return [ f for f in os.listdir(folder_path)
            if not os.path.isfile(os.path.join(folder_path, f))
    ]

def get_files_in_path(folder_path, filename_pattern):
    return [ f for f in os.listdir(folder_path)
            if os.path.isfile(os.path.join(folder_path, f)) and fnmatch.fnmatch(f, filename_pattern)
    ]

def group_files_by_group_size(folder_path, filename_pattern, group_size: int = 100):
    """
    Lists files in a folder, groups them into sets of {group_size}, and returns two maps
    - the first one: keys are group numbers and values are lists of files in that group.
    - the second one: keys are filename and the values is the group containing that file.

    Args:
        folder_path: The path to the folder.
        filename_pattern: The pattern of files that we want to group. Useful if there are others
            unrelated files in the same folder
        group_size: optional. The number of files belonging to one group. Default = 100

    Returns:
        A dictionary where keys are group numbers and values are lists of filenames.
        A dictionary where keys are filenames and the values is the group number.
    """
    file_groups = {}
    filename_to_group = {}

    if group_size <= 0:
        print("Cannot create groups with {group_size} files")
        return file_groups, filename_to_group

    files = get_files_in_path(folder_path, filename_pattern)
    if not files:  # Handle empty directory case
        return file_groups, filename_to_group

    num_groups = math.ceil(len(files) / group_size)  # Calculate the number of groups needed

    for i in range(num_groups):
        start_index = i * group_size
        end_index = min((i + 1) * group_size, len(files))  # Avoid going past the end of the list
        file_groups[i + 1] = files[start_index:end_index]  # Group numbers start from 1
        for f in files[start_index:end_index]:
            filename_to_group[f] = i + 1

    return file_groups, filename_to_group

def get_current_year():
  """Returns the current year as an integer."""
  now = datetime.datetime.now()
  return now.year

DEFAULT_ANDROID_BP = """
// Copyright (C) {current_year} The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

package {{
  default_applicable_licenses: ["Android-Apache-2.0"],
}}
"""

SUBSET_ANDROID_BP = """

rust_protobuf {{
    name: "libbenchmark_messages_big_catalog_pubsub{i}",
    crate_name: "benchmark_messages_big_catalog_pubsub{i}",
    source_stem: "benchmark_messages_big_catalog_pubsub{i}_source",
    protos: [
      {filenames}
    ],
    rustlibs: [
        "libvsidl_v1_proto_rs",
    ],
    proto_flags: [
        "-I external/protobuf/src",
    ],
    apex_available: [
        "//apex_available:platform",
        "//apex_available:anyapex",
    ],
    vendor_available: true,
    product_available: true,
    // SDK version when the library was introduced.
    min_sdk_version: "35",
}}

"""


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="A script to generate a catalog with multiple ServiceBundles.")
    parser.add_argument("--pub", required=True, type=int, help="Number of generated ServiceBundles having a single Publisher and Subscriber")
    parser.add_argument("--rpc", required=True, type=int, help="Number of generated ServiceBundles having a single RPC Server and Client")
    parser.add_argument("--mixed", required=True, type=int, help="Number of generated ServiceBundles having both PubSub and RPC")
    args = parser.parse_args()

    BASE_INDEX_PUBSUB = args.pub
    BASE_INDEX_RPC = args.rpc
    NUMBER_OF_MIXED_SB = args.mixed

    folder_path = "./catalog"
    grouped_files, filename_to_group = group_files_by_group_size(folder_path, "*.proto")
    print("groups:", len(grouped_files), " filename: ", len(filename_to_group))

    # Update catalog/Android.bp
    with open(f"catalog/Android.bp", "w") as f:
        f.write(DEFAULT_ANDROID_BP.format(current_year=get_current_year()))

    for group, files in grouped_files.items():
        with open(f"catalog/Android.bp", "a") as f:
            f.write(SUBSET_ANDROID_BP.format(i=group, filenames='"' + '","'.join(files) + '"'))

    # update generated Android.bp
    # lib_big_catalog to only the specific one.
    for generated_folder in get_folders_in_path("generated_rs/com/android/sdv/sample/benchmark"):
        android_bp_to_update = "generated_rs/com/android/sdv/sample/benchmark/" + generated_folder + "/Android.bp"
        full_sed_command = """sed -i 's/"libbenchmark_messages_big_catalog"/"{libname}"/g' {filename}"""

        if generated_folder[0] == "r":
            # rpcXXX
            group = filename_to_group[f"{generated_folder}.proto"]
            full_sed_command = full_sed_command.format(libname=f"libbenchmark_messages_big_catalog_pubsub{group}", filename=android_bp_to_update)
        elif generated_folder[0] == "p":
            # publisherXXX
            folder_to_update = re.sub(r".*(\d+).*", r"pubsub\1.proto", generated_folder)
            group = filename_to_group[folder_to_update]
            full_sed_command = full_sed_command.format(libname=f"libbenchmark_messages_big_catalog_pubsub{group}", filename=android_bp_to_update)
        else:
            # mixed
            current_index = int(re.sub(r"mixed(\d+)", r"\1", generated_folder))
            rpc_group_to_use = filename_to_group[f"rpc{current_index + BASE_INDEX_RPC}.proto"]
            pubsub_group_to_use = filename_to_group[f"pubsub{current_index + BASE_INDEX_PUBSUB}.proto"]
            full_sed_command = full_sed_command.format(libname='","'.join(list(set([f"libbenchmark_messages_big_catalog_pubsub{rpc_group_to_use}", f"libbenchmark_messages_big_catalog_pubsub{pubsub_group_to_use}"]))), filename=android_bp_to_update)

        subprocess.run(full_sed_command, shell=True, check=True, capture_output=True, text=True)

    ## Update generated Rust code
    # update pubsub
    for i in range(BASE_INDEX_PUBSUB):
        group_name = filename_to_group[f"pubsub{i}.proto"]
        find_and_replace_generated_rust_code_command = f"find generated_rs/com/android/sdv/sample/benchmark/publisher{i} -type f -exec sed -i 's/benchmark_messages_big_catalog::pubsub{i}::/benchmark_messages_big_catalog_pubsub{group_name}::pubsub{i}::/g' {{}} \;"
        subprocess.run(find_and_replace_generated_rust_code_command, shell=True, check=True, capture_output=True, text=True)

        find_and_replace_generated_rust_code_command = f"find generated_rs/com/android/sdv/sample/benchmark/publisher{i} -type f -exec sed -i -E 's/benchmark_messages_big_catalog::pubsub[0-9]+::/benchmark_messages_big_catalog_pubsub{group_name}::pubsub{i}::/g' {{}} \;"
        subprocess.run(find_and_replace_generated_rust_code_command, shell=True, check=True, capture_output=True, text=True)

    # update rpc
    find_rpc_messages_command = 'grep -oP "big_catalog::rpc(\d+)::" generated_rs/com/android/sdv/sample/benchmark/rpc0/benchmark_service0/lib.rs | grep -oE "[0-9]+" | uniq'
    result = subprocess.run(find_rpc_messages_command, shell=True, capture_output=True, text=True, check=True)
    used_rpc_message = int(result.stdout)

    rpc_group = filename_to_group[f"rpc{used_rpc_message}.proto"]
    find_and_replace_rpc_command = f"find generated_rs/ -type f -exec sed -i 's/benchmark_messages_big_catalog::rpc/benchmark_messages_big_catalog_pubsub{rpc_group}::rpc/g' {{}} \;"
    subprocess.run(find_and_replace_rpc_command, shell=True, check=True, capture_output=True, text=True)

    # update mixed
    for i in range(NUMBER_OF_MIXED_SB):
        group_name = filename_to_group[f"pubsub{i + BASE_INDEX_PUBSUB}.proto"]
        find_and_replace_mixed_service_bundle_command = f"find generated_rs/com/android/sdv/sample/benchmark/mixed{i} -type f -exec sed -i 's/benchmark_messages_big_catalog::pubsub{i + BASE_INDEX_PUBSUB}::/benchmark_messages_big_catalog_pubsub{group_name}::pubsub{i + BASE_INDEX_PUBSUB}::/g' {{}} \;"
        subprocess.run(find_and_replace_mixed_service_bundle_command, shell=True, check=True, capture_output=True, text=True)

    ## Update ServiceBundle OEM code
    # Android.bp
    # - Note: since we have to replace "libbenchmark_messages_big_catalog" with different files based on the target,
    #         the sed command here will not replace all of the matches, but only the first one, therefore the order those operation
    #         are executed matters.
    pubsub0_group = filename_to_group["pubsub0.proto"]
    update_service_bundle_android_bp_command = """sed -i '1,/"libbenchmark_messages_big_catalog"/s/"libbenchmark_messages_big_catalog"/"{libname}"/' {filename}""".format(
        libname=f"libbenchmark_messages_big_catalog_pubsub{pubsub0_group}",
        filename="services/Android.bp"
    )
    subprocess.run(update_service_bundle_android_bp_command, shell=True, check=True, capture_output=True, text=True)

    pubsub1_group = filename_to_group["pubsub1.proto"]
    update_service_bundle_android_bp_command = """sed -i 's/"libbenchmark_messages_big_catalog"/"{libname}"/g' {filename}""".format(
        libname=f"libbenchmark_messages_big_catalog_pubsub{pubsub1_group}",
        filename="services/Android.bp"
    )
    subprocess.run(update_service_bundle_android_bp_command, shell=True, check=True, capture_output=True, text=True)

    # service_bundle_zero.rs
    find_and_replace_command = f"find services/ -type f -exec sed -i 's/benchmark_messages_big_catalog::pubsub0::/benchmark_messages_big_catalog_pubsub{pubsub0_group}::pubsub0::/g' {{}} \;"
    subprocess.run(find_and_replace_command, shell=True, check=True, capture_output=True, text=True)
    # service_bundle_one.rs
    find_and_replace_command = f"find services/ -type f -exec sed -i 's/benchmark_messages_big_catalog::pubsub1::/benchmark_messages_big_catalog_pubsub{pubsub1_group}::pubsub1::/g' {{}} \;"
    subprocess.run(find_and_replace_command, shell=True, check=True, capture_output=True, text=True)
