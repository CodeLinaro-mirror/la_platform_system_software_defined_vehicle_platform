# Copyright 2024 Google LLC
from __future__ import annotations

import datetime
import json
from pathlib import Path
import dataclasses
import log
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

DEVICE_PREBUILT_DIR = Path("device")
HOST_PREBUILT_DIR = Path("host")

CORE_MODULES = [
  "AUTOMOTIVE_SERVICES",
  "BASE_SERVICES",
  "CORE_SERVICES",
  "CORE_TELEMETRY",
  "PLATFORM",
]

IVI_MODULES = [
  "IVI_SERVICES",
  "IVI_TELEMETRY",
]

TargetNameRegex = str
ModuleList = list[str]

@dataclasses.dataclass
class AdditionalModulesConfig:
  device_modules: ModuleList = dataclasses.field(default_factory=lambda: [ "^sdv_ivi_(arm64|cf)$" ])
  device_samples: ModuleList = dataclasses.field(default_factory=lambda: [ "^sdv_ivi_(arm64|cf)$" ])
  host_modules: ModuleList = dataclasses.field(default_factory=lambda: [ "^sdv_ivi_(arm64|cf)$" ])
  host_samples: ModuleList = dataclasses.field(default_factory=lambda: [ "^sdv_ivi_(arm64|cf)$" ])

  @classmethod
  def read(cls, config_path: Path) -> AdditionalModulesConfig:
    """Raises FileNotFoundError or JSONDecodeError on configuration problems"""
    config_text = config_path.read_text(encoding="utf8")
    config_json = json.loads(config_text)
    return AdditionalModulesConfig(**config_json)

def module_list(module_list, suffix=None) -> ModuleList:
  if suffix is None:
    template = "SDV_{0}_PACKAGES.txt"
  else:
    template = "SDV_{0}_{1}_PACKAGES.txt".format("{0}", suffix)

  return [template.format(module_type) for module_type in module_list]


@dataclasses.dataclass
class TargetModuleMapping:
  suffix: str | None = None
  ivi_targets: ModuleList = dataclasses.field(default_factory=lambda: [ "^sdv_ivi_(arm64|cf)$" ])

  @property
  def target_module_mapping(self) -> dict[TargetNameRegex, ModuleList]:
    """
    Here we create a mapping from the target name (e.g., sdv_core_cf) to the files with
    the module names (our interface to the build system; those files are also called
    "module files") we want to include.
    """
    mapping = {
      r"^.*$": module_list(CORE_MODULES, suffix=self.suffix),
    }

    for target in self.ivi_targets:
      mapping[target] = module_list(IVI_MODULES, suffix=self.suffix)

    return mapping


# In the dictionaries below, the key is a regex for the target name.
# List of files describing modules for the device.
DEVICE_MODULES_FILES = TargetModuleMapping().target_module_mapping

# List of files describing samples for the device.
DEVICE_SAMPLES_FILES = TargetModuleMapping(suffix="SAMPLES").target_module_mapping

# List of files describing modules for the host.
HOST_MODULES_FILES = TargetModuleMapping(suffix="HOST").target_module_mapping

# List of files describing samples for the device.
HOST_SAMPLES_FILES = TargetModuleMapping(suffix="HOST_SAMPLES").target_module_mapping

# A dictionary with code to be archived. The structure is as follows:
# <base_directory>:
#   <glob>: <list with Soong modules related in that path>
#
# The soong modules listed here are ignored as they are understood as built
# from sources. The regexes in the list of ignored modules are consumed by
# `is_ignored`.
ARCHIVED_MODULES: dict[str, dict[str, list[str]]] = {
  "automotive_services": {
    "concal/README.md": [],
    "concal/vsidl/**/*": [
      r"^libconcal_api.*$",
    ],
    "diagnostics/middleware_extension/**/*": [
      r"^libsdv_middleware_extension_diagnostics.*$",
    ],
    "diagnostics/README.md": [],
    "diagnostics/serde/**/": [
      r"^libsdv_uds_serde.*$",
    ],
    "diagnostics/vsidl/**/*": [
      r"^libdiagnostics_api.*$",
    ],
    "samples/user_preferences/generated/sdv/user_preferences/user_controllable/user_controllable_service/**/*":[
      r"libsdvgenerated_rpc_sdv_user_preferences_user_controllable_user_controllable_service.*$",
    ],
    "samples/user_preferences/generated/sdv/user_preferences/user_preferences_admin_service/**/*": [
      r"^libsdvgenerated_rpc_sdv_user_preferences_user_preferences_admin_service.*$",
    ],
    "samples/user_preferences/generated/sdv/user_preferences/user_preferences_management_service/**/*": [
      r"^libsdvgenerated_rpc_sdv_user_preferences_user_preferences_management_service.*$",
    ],
    "samples/user_preferences/generated/sdv/user_preferences/user_preferences_registry_service/**/*": [
      r"^libsdvgenerated_rpc_sdv_user_preferences_user_preferences_registry_service.*$",
    ],
    "samples/user_preferences/generated/sdv/sample/user_preferences/user_preferences_server/**/*": [
      r"^libsdvgenerated_user_preferences_server.*$",
    ],
    "samples/user_preferences/generated/sdv/user_preferences/view/change_notifier/**/*": [
      r"^libsdvgenerated_rpc_sdv_user_preferences_view_change_notifier.*$",
    ],
    "samples/user_preferences/utils/**/*": [
      r"^libuser_preferences_utils.*$",
    ],
    "user_preferences/vsidl/*.proto": [],
    "user_preferences/vsidl/Android.bp": [
      r"^libuser_preferences_api.*$",
    ],
    "samples/user_preferences/catalog/**/*": [
      r"^libuser_preferences_sample.*$"
    ]
  },
  "core_services": {
    # RPC agent interfaces
    "rpc_agent/aidl/**/*": [
      r"^google\.sdv\.rpc-aidl.*$",
    ],

    # SD public interfaces
    "service_discovery/aidl/public/**/*": [
      r"^google\.sdv\.sd-aidl.*$",
      r"^google\.sdv\.identity-aidl.*$",
      r"^google\.sdv\.sd_common-aidl.*$",
      r"^google\.sdv\.service_discovery\.common-aidl.*$",
      r"^google\.sdv\.service_discovery\.discovery-aidl.*$",
    ],
    "service_discovery/aidl/Android.bp": [],

    # VHAL proxy demo, build from sources
    "vhal_proxy/proto/**/*": [
      r"^libvhal_proxy_proto_(cpp|rust)$",
    ],

    # open source
    "service_authn/third_party/**/*": [
      r"^libbinary_layout$",
    ],

    # Data tunnel headers and Rust wrappers
    "data_tunnel/libsdv_dt/rs/**/*": [
      r"^libsdv_dt_rust.*$",
    ],
    "data_tunnel/libsdv_dt/cpp/include/*": [],
    "data_tunnel/libsdv_dt_core/include/*": [],

    # SOME/IP AIDLs are available
    "some_ip/aidl/**/*": [
      r"^google\.sdv\.someip.*$",
    ],
    "some_ip/vsomeip_stack/**/*": [
      r"^sdv_someip_stack_agent$",
      r"^vsomeip_config\.json$",
    ],
    # core_services/vsidl
    "vsidl/provider/**/*": [
      r"^libsdv_config_provider.*$",
    ],
    "vsidl/middleware/**/*": [
      r"^libsdvmiddleware_rpc_grpc_cpp_transport.*$",
      r"^libsdvmiddleware_rpc_grpc_proto.*$",
      r"^libsdvmiddleware_rpc_grpc_transport.*$",
      r"^libsdvmiddleware_rpc.*$",
      r"^libsdv_middleware_pubsub.*$",
      r"^libsdvmiddleware_common.*$",
    ],
    "vsidl/common/**/*": [
      r"^libsdv_vsidl_common.*$",
    ],
    # This is the Android.bp for the vsidl/protos which is archived in the next key
    "vsidl/Android.bp": [
      r"^libvsidl_syntax_cpp.*$",
      r"^libvsidl_syntax.*$",
      r"^libvsidl_reflection.*$",
    ],
    "vsidl/protos/**/*": [],
    # OEM-overrideable config files
    "service_discovery/sdv_sd_agent/configs/vvm_config.textproto": [],
  },
  "platform": {
    "tracing/**/*": [
      r"^libsdv_tracing_(cpp|rust).*$",
    ],
    "logging/**/*": [
      r"^libsdv_log.*$",
    ],
    "Android.bp": [],
    "sdv-binary-pdk.bp": [],
    # make the libsdv_status also available as source code
    "status/**/*": [
      r"^libsdv_status_cpp.*$",
      r"^libsdv_status_hdrs.*$",
      r"^libsdv_status_rs.*$",
      r"^libsdv_status_sys.*$",
      r"^libsdv_status.*$",
    ],
  },
}

# These dependencies are not added to the `required` field of the generated
# Android.bp files and thus not guaranteed to be installed due to the binary PDK
# dependencies, although, they are actually required at runtime. Dependencies
# listed there must be ensured to be available at runtime and but may cause
# build time issues because of the way Soong handles module visibility.
IGNORED_DEPENDENCIES = [
  r"^libbinder(\..*)?$",
  r"^libbinder_ndk(\..*)?$",
  r"^libbinder_sys(\..*)?$",
  r"^libbinder_ndk_sys(\..*)?$",
]

# These classes don't directly deploy into the target.
# WARNING: there is a strongly typed enum for these strings in `module_info.py`,
# though, using those here will cause a circular import as `module_info.py`
# also imports `conf.py` (this file).
IGNORED_CLASSES = [
  "STATIC_LIBRARIES",     # Static libraries
  "RLIB_LIBRARIES",       # Rust static libraries
  "PROC_MACRO_LIBRARIES", # Rust macros, only useful at build time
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
  # telemetry sample app on the vendor partition
  "telemetry_java_sample_ivi_publisher": {
    "privileged": True,
    "presigned": True,
    "preprocessed": True,
  },
  # for the telemetry sample app on the product partition
  "telemetry_java_sample_ivi_publisher_prod": {
    "privileged": True,
    "presigned": True,
    "preprocessed": True,
  },
}
