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

import argparse
import os
from pathlib import Path
import subprocess
import logging
import sys
from enum import Enum

from typing import Dict, Any

logger = logging.getLogger()

def check_folder_exists(folder_path: str):
    """
    Checks if a folder exists

    Args:
        folder_path: The path to the folder.

    Returns:
        True if the folder exists, False otherwise.
    """
    return os.path.isdir(folder_path)

def create_folder_if_not_exists(folder_path: str):
    """Creates the folder if it doesn't exist."""
    os.makedirs(folder_path, exist_ok=True)
    logger.debug(f"Folder '{folder_path}' created.")

def read_file(filename: str):
  """Reads the content of a file and returns it as a string.

  Args:
    filename: The name of the file to read.

  Returns:
    The content of the file as a string, or None if the file
    could not be read.
  """
  with open(filename, 'r') as f:
    content = f.read()
  return content

CATALOG_GLOBAL_ANDROID_BP = read_file("templates/catalog/catalog_global_android_bp.tmpl")

VSIDL_HEADER = read_file("templates/catalog/header_vsidl.tmpl")

SERVICE_BUNDLE_ANDROID_BP_TEMPLATE = read_file("templates/catalog/service_bundle_android_bp.tmpl")

SERVICE_BUNDLE_RUST_TEMPLATE = read_file("templates/catalog/service_bundle_rust.tmpl")

PUBSUB_PROTO_HEADER = read_file("templates/catalog/pubsub_proto_header.tmpl")

PUBSUB_PROTO_TEMPLATE = read_file("templates/catalog/pubsub_proto_message.tmpl")

RPC_PROTO_HEADER = read_file("templates/catalog/rpc_proto_header.tmpl")

RPC_PROTO_TEMPLATE = read_file("templates/catalog/rpc_proto_message.tmpl")

RPC_TEMPLATE = read_file("templates/catalog/rpc_vsidl.tmpl")

PUBSUB_TEMPLATE = read_file("templates/catalog/pubsub_vsidl.tmpl")

MIXED_TEMPLATE = read_file("templates/catalog/mixed_vsidl.tmpl")

def create_file(filename: str):
    """Creates an empty file with the given filename.

    Args:
        filename: The name of the file to create (including extension).
    """
    Path(filename).touch()  # Creates an empty file or updates the timestamp if it exists


def delete_files_with_extension(folder_path: str, extension: str):
    """Deletes all files with the specified extension in the given folder.

    Args:
        folder_path: The path to the folder.
        extension: The file extension to match (e.g., ".exe", ".txt").  Include the leading dot.
    """

    folder_path = Path(folder_path)  # Convert to Path object for easier handling

    for filename in folder_path.iterdir():
        if filename.is_file() and filename.suffix == extension:  # Check if it's a file and has the extension
            os.remove(filename)
            logger.debug(f"Deleted: {filename}")

def generate_file(filename: str, template_string: str, template_args: Dict[str, Any] = {}):
    """Create a file named {filename} with the content provider by {template_string}"""
    with open(filename, "w") as f:
        f.write(template_string.format(**template_args))
    logger.debug(f"File '{filename}' created successfully.")

def write_service_bundle_rust(output_dir: str, filename: str, number: int, split_in_different_files: bool):
    proto_file_name = f"pubsub{number}" if split_in_different_files else "pubsub"
    proto_message_name = f"BenchmarkInfo128B{number}"
    publisher_bundle_name = f"Publisher{number}"
    generated_library_name = f"sdv_mw_rs_com_android_sdv_sample_benchmark_publisher{number}"

    generate_file(f"{output_dir}/service_bundle_{filename}.rs", SERVICE_BUNDLE_RUST_TEMPLATE, {
            "proto_file_name":proto_file_name,
            "proto_message_name":proto_message_name,
            "publisher_bundle_name":publisher_bundle_name,
            "generated_library_name":generated_library_name
    })

def add_templates_to_file(base_filename: str, identifier: int, split_files: bool, header: str, formatted_body: str):
    if split_files:
        filename = base_filename.format(identifier=identifier)
        with open(filename, "w") as f:
            f.write(header.format(**{}))
            f.write(formatted_body)
    else:
        filename = base_filename.format(identifier="")
        with open(filename, "a") as f:  # Open in append mode
            f.write(formatted_body)

def add_pubsub_vsidl(output_dir: str, identifier: int, split_in_different_files: bool):
    if split_in_different_files:
        filename = f"{output_dir}/pubsub{identifier}.vsidl"
        with open(filename, "w") as f:
            f.write(VSIDL_HEADER)
            f.write(PUBSUB_TEMPLATE.format(number=identifier))
    else:
        with open(f"{output_dir}/benchmark.vsidl", "a") as f:  # Open in append mode
            f.write(PUBSUB_TEMPLATE.format(number=identifier))

def add_pubsub(output_dir: str, identifier: int, split_in_different_files: bool = False, split_vsidl: bool = False):
    # add the message to the proto definition
    add_templates_to_file(output_dir + "/pubsub{identifier}.proto", identifier, split_in_different_files, PUBSUB_PROTO_HEADER, PUBSUB_PROTO_TEMPLATE.format(number=identifier))

    # add service bundle to vsidl
    add_pubsub_vsidl(output_dir, identifier, split_vsidl)

def add_rpc_vsidl(output_dir: str, identifier: int, split_in_different_files: bool):
    if split_in_different_files:
        filename = f"{output_dir}/rpc{identifier}.vsidl"
        with open(filename, "w") as f:
            f.write(VSIDL_HEADER)
            f.write(RPC_TEMPLATE.format(number=identifier))
    else:
        with open(f"{output_dir}/benchmark.vsidl", "a") as f:  # Open in append mode
            f.write(RPC_TEMPLATE.format(number=identifier))

def add_rpc(output_dir: str, identifier:int, split_in_different_files: bool, split_vsidl: bool):
    add_templates_to_file(output_dir + "/rpc{identifier}.proto", identifier, split_in_different_files, RPC_PROTO_HEADER, RPC_PROTO_TEMPLATE.format(number=identifier))
    # add service bundle to vsidl
    add_rpc_vsidl(output_dir, identifier, split_vsidl)

def add_mixed_vsidl(output_dir: str,mixed_number: int, pubsub_number: int, rpc_number: int, split_in_different_files: bool):
    if split_in_different_files:
        filename = f"{output_dir}/mixed{mixed_number}.vsidl"
        with open(filename, "w") as f:
            f.write(VSIDL_HEADER)
            f.write(MIXED_TEMPLATE.format(mixed_number=mixed_number, pubsub_number=pubsub_number, rpc_number=rpc_number))
    else:
        with open(f"{output_dir}/benchmark.vsidl", "a") as f:  # Open in append mode
            f.write(MIXED_TEMPLATE.format(mixed_number=mixed_number, pubsub_number=pubsub_number, rpc_number=rpc_number))

def add_mixed(output_dir: str, mixed_number: int, pubsub_number: int, rpc_number: int, split_in_different_files: bool = False, split_vsidl: bool = False):
    # add the pubsub message to the proto definition
    add_templates_to_file(output_dir + "/pubsub{identifier}.proto", pubsub_number, split_in_different_files, PUBSUB_PROTO_HEADER, PUBSUB_PROTO_TEMPLATE.format(number=pubsub_number))
    # add the service to the proto definition
    add_templates_to_file(output_dir + "/rpc{identifier}.proto", rpc_number, split_in_different_files, RPC_PROTO_HEADER, RPC_PROTO_TEMPLATE.format(number=rpc_number))
    # add service bundle to vsidl
    add_mixed_vsidl(output_dir, mixed_number, pubsub_number, rpc_number, split_vsidl)

def main():
    parser = argparse.ArgumentParser(description="A script to generate a catalog with multiple ServiceBundles.")
    parser.add_argument("--pub", required=True, type=int, help="Number of generated ServiceBundles having a single Publisher and Subscriber")
    parser.add_argument("--rpc", required=True, type=int, help="Number of generated ServiceBundles having a single Server and Client")
    parser.add_argument("--mixed", required=True, type=int, help="Number of generated ServiceBundles having both Publisher/Subscriber and Server/Client")
    parser.add_argument("--prefer-rlib", action='store_true', default=False, help="Set prefer_rlib flag in Android.bp")
    parser.add_argument("--split-proto", action='store_true', default=False, help="Create a single proto file per message")
    parser.add_argument("--split-vsidl", action='store_true', default=False, help="Create a single vsidl file per service bundle")
    parser.add_argument("--verbose", action='store_true', default=False, help="Enable verbose logging")
    parser.add_argument("--catalog-output-dir", default="catalog", help="The folder where the catalog will be generated")
    parser.add_argument("--user-code-output-dir", default="services", help="The folder where the service bundle user code will be generated")
    args = parser.parse_args()

    # if output folder exists, exit
    # needs to be sure the catalog will be build from scratch
    if check_folder_exists(args.catalog_output_dir):
        logger.error(f"Please remove the output folder '{args.catalog_output_dir}' before generating a new catalog")
        sys.exit(1)

    # create output folder
    create_folder_if_not_exists(args.catalog_output_dir)
    create_folder_if_not_exists(args.user_code_output_dir)

    if args.verbose:
        logging.basicConfig(level=logging.DEBUG)
    else:
        logging.basicConfig(level=logging.INFO)

    # recreate the files
    if not args.split_proto:
        generate_file(f"{args.catalog_output_dir}/pubsub.proto", PUBSUB_PROTO_HEADER)
        generate_file(f"{args.catalog_output_dir}/rpc.proto", RPC_PROTO_HEADER)

    if not args.split_vsidl:
        generate_file(f"{args.catalog_output_dir}/benchmark.vsidl", VSIDL_HEADER)

    # create Android.bp in service/sdv/benchmark folder
    # the one having the rust_ffi_shared library used by the apex
    generate_file(f"{args.user_code_output_dir}/Android.bp", SERVICE_BUNDLE_ANDROID_BP_TEMPLATE, {"prefer_rlib": str(args.prefer_rlib).lower()})
    write_service_bundle_rust(args.user_code_output_dir, "zero", 0, args.split_proto)
    write_service_bundle_rust(args.user_code_output_dir, "one", 1, args.split_proto)


    service_bundle_counter = 0
    pubsub = 0
    rpc = 0
    mixed = 0

    # append PubSub
    if args.pub is not None:
        for i in range(args.pub):
            add_pubsub(args.catalog_output_dir, pubsub, args.split_proto, args.split_vsidl)
            pubsub += 1

    # append RPC
    if args.rpc is not None:
        for i in range(args.rpc):
            add_rpc(args.catalog_output_dir, rpc, args.split_proto, args.split_vsidl)
            rpc += 1

    # append both
    if args.mixed is not None:
        for i in range(args.mixed):
            add_mixed(args.catalog_output_dir, mixed, pubsub, rpc, args.split_proto, args.split_vsidl)
            mixed, rpc, pubsub = mixed + 1, rpc + 1, pubsub + 1

    generate_file(f"{args.catalog_output_dir}/Android.bp", CATALOG_GLOBAL_ANDROID_BP)

    # regenerating vsidlc
    result = subprocess.run(['vsidlc', '--catalog-path', args.catalog_output_dir, '--output-path', '.', '-p'], capture_output=True, text=True, check=True)
    logger.debug(result.stdout)
    logger.debug(result.stderr)



if __name__ == "__main__":
    main()
