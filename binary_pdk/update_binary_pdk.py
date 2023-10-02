#!/usr/bin/env python3

from pathlib import Path
from zipfile import ZipFile
from argparse import ArgumentParser
from time import time

from module_info import ModuleInfo
from target_files import TargetFiles
from soong import AndroidBPGenerator

import json
import re
import shutil
import sys
import log

COPYRIGHT_HEADER = """// Copyright(C) 2023 Google LLC.
// This file is auto-generated do not manually modify.

"""

SDV_LICENSE_RULE = {
  "package": {
    "default_applicable_licenses": ["sdv_license"]
  }
}

SDV_SRC_DIR = Path("system/software_defined_vehicle")
SDV_BIN_DIR = Path("system/software_defined_vehicle_prebuilt")

MODULES = [
  # automotive_services
  "diag_manager_sample",
  "diag_service_sample",
  "sdv_vpm_agent",

  # core_services
  "dt_agent",
  "libsdv_authn",
  "libsdv_dt",
  "libsdv_dt_rust",
  "libsdv_lifecycle_client",
  "libsdv_sd",
  "libsdv_sd_rs",
  "libsdvmiddleware_pubsub",
  "libsomeip_runtime",
  "orch_config.textproto",
  "rpcagent",
  "sdv_lifecycle_agent",
  "sdv_mesh_agent",
  "sdv_orchestration_agent",
  "sdv_package_registry_agent",
  "sdv_sd_agent",
  "sdv_sd_cli",
  "sdv_someip_broker_agent",
  "sdv_someip_discovery_agent",
  "sdv_someip_stack_agent",
  "someip_deployment.json",
  "someip_stack_deployment.json",
  "vsomeip_config.json",
  "vvm_config.textproto",

  # platform
  "deployment_configuration.json",
  "libsdvrpc",

  # telemetry
  "sdv_telemetry_service"
]

# List of ignored modules. These are regexes consumed by `is_ignored`.
IGNORED_MODULES = [
  # core_services/service_authn
  r"libbinary_layout", # open source

  # core_service/some_ip
  r"android\.system\.someip.*", # SOME/IP AIDLs are available
  r"sdv_someip_stack_agent", # build from sources
  r"vsomeip_config\.json", # build from sources

  # platform/logging
  r"libsdv_log.*" # build from sources
]

SAMPLES = [
  # automotive services
  "diag_manager_sample",
  "diag_service_sample",

  # core_services
  "client_rpc_sdv_sample",
  "client_rust_tokio_sdv_sample",
  "client_sdv_benchmark_sample",
  "client_sdv_sample",
  "client_some_ip_sdv_sample",
  "com.android.sdv.hello.apex",
  "com.android.sdv.samples.rochambeau",
  "com.android.sdv.samples.rpc",
  "compile_time_log_filtering_sdv_sample",
  "dt_sample_client_cpp",
  "dt_sample_publisher_rust",
  "dt_sample_subscriber_rust",
  "lifecycle_sample",
  "log_filtering_sdv_sample",
  "logging_sdv_rust_sample",
  "logging_sdv_sample",
  "sdv_client_cpp_tracing_sample",
  "sdv_client_rust_tracing_sample",
  "sdv_poc",
  "sdv_poc_client",
  "sdv_sample_property_service",
  "sdv_sample_rpc_server",
  "sdv_server_cpp_tracing_sample",
  "sdv_server_rust_tracing_sample",
  "sdv_vsomeip_conf_counter_tester_target",
  "sdv_vsomeip_conf_hello_tester_target",
  "sdv_vsomeip_conf_virtual_ecu_target",
  "sdv_vsomeip_counter_tester",
  "sdv_vsomeip_hello_tester",
  "sdv_vsomeip_virtual_ecu",
  "server_rpc_sdv_sample",
  "server_rust_tokio_sdv_sample",
  "server_sdv_sample",
  "service_authn_sample_bench",
  "service_authn_sample_rs",
  "some_ip_dt_sample",
  "some_ip_dt_sample",
  "structured_logging_sdv_sample",
  "tracing_sdv_rust_sample",
  "vpm_client_sample",
  "vpm_system_agent_sample",
  # platform

  # telemetry
  "telemetry_cpp_client",
  "telemetry_rust_client",
  "telemetry_rust_c_client",
]

def is_ignored(module_name):
  for pattern in IGNORED_MODULES:
    if re.search(pattern, module_name):
      return True

  return False

def parse_args():
  parser = ArgumentParser()
  parser.add_argument(
    "--binary-dir",
    help="Path to the checkout of the binary PDK",
    type=Path,
    required=True
  )
  parser.add_argument(
    "--target-name",
    help="The target name which is being updated. Do not include the build type (i.e userdebug, eng, etc.)",
    required=True,
  )
  parser.add_argument(
    "--dist-dir",
    help="Path to the 'dist/' directory of the Android build system.",
    required=True,
    type=Path,
  )

  return parser.parse_args()

def glob_once(path, glob):
  output = list(path.glob(glob))

  if len(output) != 1:
    raise FileNotFoundError("Expected to glob once", path, glob)

  return output.pop()

def inject_zip_archive(zip_file, binary_dir):
  path = Path(f"/tmp/sdv_binary_pdk_inject_{int(time())}")
  log.info("Handling %s (%s)", zip_file, path)

  with ZipFile(zip_file, "r") as zip_archive:

    zip_archive.extractall(path)

    for repo in (path / SDV_SRC_DIR).glob("*"):
      log.info("  Injecting %s into %s", repo, binary_dir)
      shutil.copytree(repo, binary_dir / SDV_BIN_DIR / repo.name, dirs_exist_ok=True)

def truncate_android_bp(android_bp):
  try:
    android_bp.unlink()
    log.debug("  Removed old %s", android_bp)
  except FileNotFoundError:
    pass

  log.info("  Generating %s", android_bp)
  with android_bp.open("w") as fd:
    fd.write(COPYRIGHT_HEADER)
    bp_generator = AndroidBPGenerator()
    bp_generator.render(SDV_LICENSE_RULE, fd)

def main():
  args = parse_args()

  target_files = glob_once(args.dist_dir, f"{args.target_name}-target_files-*.zip")
  module_info = glob_once(args.dist_dir, "module-info.json")
  module_info = ModuleInfo(module_info, args.target_name)
  archive = TargetFiles(target_files)

  required_modules = {}

  # extract zip archives
  for zip_file in args.dist_dir.glob("sdv-binary-pdk/*.zip"):
    inject_zip_archive(zip_file, args.binary_dir)

  log.info("Starting to find dependencies")

  for module in MODULES + SAMPLES:
    log.debug("Finding dependencies for %s", module)
    required_modules[module] = module_info.get_installed_files(module)
    for dep in module_info.get_sdv_dependencies(module):
      log.debug("  New dependency: %s", dep)
      if dep not in required_modules:
        required_modules[dep] = module_info.get_installed_files(dep)

  log.info("Done finding dependencies")

  truncated = []

  log.debug("Required modules are: %s", "\n".join(required_modules.keys()))

  for module in required_modules:
    module = module_info.get_module(module)
    base_dir = args.binary_dir / SDV_BIN_DIR / module.repo / module.sdv_module
    base_dir.mkdir(parents=True, exist_ok=True)
    android_bp = base_dir / "Android.bp"

    # Static and rust rlib libraries don't deploy anything into the target
    if module.class_ in ("STATIC_LIBRARIES", "RLIB_LIBRARIES"):
      log.debug("NOT Updating module %s: class=%s", module.name, module.class_)
      continue

    if is_ignored(module.name):
      log.debug("NOT Updating module %s: ignored", module.name)
      continue

    log.debug("Updating module %s", module.name)

    if android_bp not in truncated:
      truncate_android_bp(android_bp)
      truncated.append(android_bp)

    for installed_file in module.installed_files:
      log.debug("  Installed file: %s", installed_file)
      archived_files = archive.ls(installed_file)
      log.debug("    Found in archive: %s", archived_files)

      if not archived_files:
        raise FileNotFoundError("Missing file from archive", installed_file)

      dest_file = base_dir / installed_file
      dest_file.parent.mkdir(parents=True, exist_ok=True)

      for archived_file in archived_files:
        extracted_file = archive.extract(archived_file, "/tmp")
        if len(extracted_file) != 1:
          raise RuntimeError("  More than one file found in archive.")

        log.debug("  Inject prebuilt %s", installed_file)
        shutil.move(extracted_file[0], dest_file)

    log.info("  Appending %s", android_bp)

    with android_bp.open("a") as fd:
      module.to_android_bp(fd)

if __name__ == "__main__":
  main()
