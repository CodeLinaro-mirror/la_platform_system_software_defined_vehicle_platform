# Copyright 2024 Google LLC

import datetime

from pathlib import Path

# Copyright header to be injected in the generated Android.bp files
COPYRIGHT_HEADER = f"""// Copyright(C) {datetime.date.today().year} Google LLC.
// This file is auto-generated do not manually modify.

"""

# Soong's license rule for the generated Android.bp files
SDV_LICENSE_RULE = {
  "package": {
    "default_applicable_licenses": ["sdv_license"]
  }
}

# Path to the base directory in which SDV source repositories are located
SDV_SRC_DIR = Path("system/software_defined_vehicle")

# Path to the base directory in which SDV **prebuilt** repositories are located
SDV_BIN_DIR = Path("system/software_defined_vehicle")

# Path to where the artifacts of the binary PDK archive are, relative to $DIST_DIR
SDV_BINARY_PDK_DIR = Path("sdv-binary-pdk")

# Path to where the host artifacts of the binary PDK are
SDV_BINARY_PDK_HOST_ARCHIVE_DIR = SDV_BINARY_PDK_DIR / "host"

DEVICE_PREBUILT_DIR = Path("device")
HOST_PREBUILT_DIR = Path("host")

MODULES = [
  "AUTOMOTIVE_SERVICES",
  "CORE_SERVICES",
  "PLATFORM",
  "TELEMETRY",
]

# In the dictionaries below, the key is a regex for the target name.
# List of files describing modules for the device.
DEVICE_MODULES_FILES = {
  r"^.*$": [f"SDV_{module_type}_PACKAGES.txt" for module_type in MODULES],
  r"^sdv_ivi_(arm64|cf)$": ["SDV_IVI_SERVICES_PACKAGES.txt"]
}

# List of files describing samples for the device.
DEVICE_SAMPLES_FILES = {
  r"^.*$": [f"SDV_{module_type}_SAMPLES_PACKAGES.txt" for module_type in MODULES],
  r"^sdv_ivi_(arm64|cf)$": ["SDV_IVI_SERVICES_SAMPLES_PACKAGES.txt"]
}

# List of files describing modules for the host.
HOST_MODULES_FILES = {
  r"^.*$": [f"SDV_{module_type}_HOST_PACKAGES.txt" for module_type in MODULES]
}

# List of files describing samples for the device.
HOST_SAMPLES_FILES = {
  r"^.*$": [f"SDV_{module_type}_HOST_SAMPLES_PACKAGES.txt" for module_type in MODULES]
}

# List of ignored modules. These are regexes consumed by `is_ignored`.
# These ignored modules are usually provided as sources. Some of them are also
# AIDL interfaces.
IGNORED_MODULES = [
  # automotive_services/diagnostics/vsidl
  r"^libdiagnostics_api.*$",

  # core_services/package_registry
  r"^android\.sdv\.package_registry.*$",

  # core_services/rpc_agent
  r"^google\.sdv\.rpc-aidl.*$", # RPC agent interfaces

  # core_services/service_discovery
  r"^google\.sdv\.sd-aidl.*$", # SD public interfaces

  # core_services/samples/hal_proxy
  r"^libvhal_proxy_proto_(cpp|rust)$", # VHAL proxy demo, build from sources

  # core_services/service_authn
  r"^libbinary_layout$", # open source

  # core_services/service_discovery - service discovery AIDLs
  r"^google\.sdv\.identity-aidl.*$",
  r"^google\.sdv\.sd_common-aidl.*$",
  r"^google\.sdv\.sd-aidl.*$",
  r"^google\.sdv\.service_discovery\.common-aidl.*$",
  r"^google\.sdv\.service_discovery\.discovery-aidl.*$",

  # core_services/data_tunnel
  r"^libsdv_dt_rust.*$", # build from sources

  # core_services/some_ip
  r"^google\.sdv\.someip.*$", # SOME/IP AIDLs are available
  r"^sdv_someip_stack_agent$", # build from sources
  r"^vsomeip_config\.json$", # build from sources

  # core_services/vsidl
  r"^libsdv_config_provider.*$",
  r"^libsdv_middleware_pubsub.*$",
  r"^libsdv_vsidl_common.*$",
  r"^libsdvmiddleware_common.*$",
  r"^libsdvmiddleware_rpc_grpc_cpp_transport.*$",
  r"^libsdvmiddleware_rpc_grpc_proto.*$",
  r"^libsdvmiddleware_rpc_grpc_transport.*$",
  r"^libsdvmiddleware_rpc.*$",
  r"^libvsidl_syntax_cpp.*$",
  r"^libvsidl_syntax.*$",

  # platform/logging
  r"^libsdv_log.*$", # build from sources

  # platform/tracing
  r"^libsdv_tracing_(cpp|rust).*$",
]

# Extra configurations per module. The values defined here will appear in the
# generated Android.bp file.
SDV_MODULES_TEMPLATES = {
  # libsdv_dt header files
  "libsdv_dt": {
    "export_include_dirs": ["libsdv_dt/cpp/include"]
  },
  # libsdv_dt_core header files
  "libsdv_dt_core": {
    "export_include_dirs": ["libsdv_dt_core/include"]
  },
  # libsdvgateway
  "libsdvgateway": {
    "export_include_dirs": ["libsdvgateway/include"]
  }
}
