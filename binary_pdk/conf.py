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
SDV_BIN_DIR = Path("system/software_defined_vehicle_prebuilt")

# List of files describing modules.
MODULES_FILES = [
  "SDV_AUTOMOTIVE_SERVICES_PACKAGES.txt",
  "SDV_CORE_SERVICES_PACKAGES.txt",
  "SDV_PLATFORM_PACKAGES.txt",
  "SDV_TELEMETRY_PACKAGES.txt",
]

# List of ignored modules. These are regexes consumed by `is_ignored`.
IGNORED_MODULES = [
  # core_services/service_authn
  r"libbinary_layout", # open source

  # core_service/some_ip
  r"google\.sdv\.someip.*", # SOME/IP AIDLs are available
  r"sdv_someip_stack_agent", # build from sources
  r"vsomeip_config\.json", # build from sources

  # platform/logging
  r"libsdv_log.*" # build from sources
]

# List of files describing samples.
SAMPLES_FILES = [
  "SDV_AUTOMOTIVE_SERVICES_SAMPLES_PACKAGES.txt",
  "SDV_CORE_SERVICES_SAMPLE_PACKAGES.txt",
  "SDV_CORE_SERVICES_HOST_PACKAGES.txt",
  "SDV_PLATFORM_SAMPLE_PACKAGES.txt",
  "SDV_TELEMETRY_SAMPLE_PACKAGES.txt",
  "SDV_TELEMETRY_HOST_PACKAGES.txt",
  "SDV_PLATFORM_SAMPLE_PACKAGES.txt",
]
