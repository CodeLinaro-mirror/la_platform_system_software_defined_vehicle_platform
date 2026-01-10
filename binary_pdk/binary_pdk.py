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

import functools
import re
import shutil
from pathlib import Path
from os import PathLike
from android_blueprint import module_names_from_android_bp
import log
from binary_pdk_file_report import BinaryPDKTextFileReport
from binary_pdk_file_reporter import BinaryPDKFileReporter
from conf import (
  ARCHIVED_MODULES,
  DEVICE_PREBUILT_DIR,
  HOST_PREBUILT_DIR,
  LLVM_STRIP_COMMAND,
  SAMPLE_MODULES,
  SDV_BIN_DIR,
  SDV_BINARY_PDK_DIR,
  SDV_SRC_DIR,
  AdditionalModulesConfig,
  ModuleFiles,
)
from dist_files import FileType, IntermediateOutFiles, OutFiles
from module_info import ModuleInfo
from soong import AndroidBP


def extract_modules(base_dir: Path, module_files: dict[str, list[str]], target_name: str) -> list[str]:
  output = []
  relevant_files = []

  for target_regex, files in module_files.items():
    if re.search(target_regex, target_name):
      relevant_files += files

  for file in (base_dir / i for i in relevant_files):
    output.extend(file.read_text().split())

  return output

@functools.cache
def all_ignored_modules():
  """
  A LRU-cached version of all the ignored modules.
  """
  output = []
  for globs in ARCHIVED_MODULES.values():
    for ignored_modules in globs.values():
      output.extend(ignored_modules)

  # Also add the sample modules
  for globs in SAMPLE_MODULES.values():
    for ignored_modules in globs.values():
      output.extend(ignored_modules)

  return output

@functools.cache
def is_ignored(module_name):
  return any(
    map(lambda regex: re.search(regex, module_name), all_ignored_modules())
  )

def glob_once(path, glob):
  output = list(path.glob(glob))

  if len(output) != 1:
    raise FileNotFoundError("Expected to glob once", path, glob)

  return output.pop()

def recursive_copy(base_dir: Path, glob: str, destination_dir: Path, file_reporter: BinaryPDKFileReporter) -> list[str]:
  def wrapped_copy(source:str | PathLike, destination: str | PathLike) -> str:
    file_reporter.add_copied_file(glob, source_file=Path(source), destination_file=Path(destination))
    return shutil.copy2(source, destination)
  copied_soong_modules = []
  destination_dir = Path(destination_dir)
  destination_dir.mkdir(parents=True, exist_ok=True)

  sources = list(base_dir.glob(glob))
  if not sources:
    raise FileNotFoundError("No file found when globbing", base_dir, glob)

  for source in sources:
    relative_path = source.relative_to(base_dir)
    destination_path = destination_dir / relative_path

    # Use copy2 to preserve metadata
    if source.is_file():
      destination_path.parent.mkdir(parents=True, exist_ok=True)
      wrapped_copy(source, destination_path)
    elif source.is_dir():
      shutil.copytree(source, destination_path, dirs_exist_ok=True, copy_function=wrapped_copy)

    # Parse the modules names from the Soong blueprint
    if source.name == "Android.bp":
      copied_soong_modules.extend(module_names_from_android_bp(source))

  return copied_soong_modules

def load_modules_of_interest(packages_dir: Path, target_name: str, target_override_path: Path | None = None) -> list[str]:
  override_modules = None
  if target_override_path is not None:
    override_modules = AdditionalModulesConfig.read(target_override_path)
  else:
    override_modules = AdditionalModulesConfig()
  modules = ModuleFiles(override_modules=override_modules)

  device_modules = extract_modules(packages_dir, modules.device_modules_files, target_name)
  log.debug("Device modules list %s", device_modules)

  device_samples = extract_modules(packages_dir, modules.device_samples_files, target_name)
  log.debug("Device samples list %s", device_samples)

  host_modules = extract_modules(packages_dir, modules.host_modules_files, target_name)
  log.debug("Host modules list %s", host_modules)

  host_samples = extract_modules(packages_dir, modules.host_samples_files, target_name)
  log.debug("Host samples list %s", host_samples)

  return device_modules + device_samples + host_modules + host_samples

def archive_modules(source_dir: Path, binary_dir: Path, file_reporter: BinaryPDKFileReporter) -> None:
  for module in (ARCHIVED_MODULES, SAMPLE_MODULES):
    for base_dir, globs in module.items():
      src_dir = source_dir / SDV_SRC_DIR / base_dir
      dest_dir = binary_dir / SDV_BIN_DIR / base_dir
      for glob, targets in globs.items():
        log.debug("   %s/%s", base_dir, glob)
        copied_modules = recursive_copy(src_dir, glob, dest_dir, file_reporter)
        for copied_module in copied_modules:
          if not any([re.search(target_regex, copied_module) for target_regex in targets]):
            log.debug("    Copied more Soong modules than captured by regexes: '%s'", copied_module)

def main(args):
  product_out_dir: Path = args.out_dir / "target/product" / args.target_name
  host_files = args.out_dir / "host"
  soong_intermediate_folder = args.out_dir / "soong/.intermediates/system"
  module_info = ModuleInfo(
    glob_once(product_out_dir, "module-info.json"), args.target_name, args.target_architecture
  )
  report_destination = args.file_report_path or product_out_dir / SDV_BINARY_PDK_DIR / "file_report.txt"
  txt_file_report = BinaryPDKTextFileReport(report_path=report_destination, source_dir=args.src_dir, destination_dir=args.binary_dir)
  file_reporter = BinaryPDKFileReporter(report=txt_file_report)

  log.info("Archiving modules for %s on %s", args.target_name, args.target_architecture)
  archive_modules(args.src_dir, args.binary_dir, file_reporter)

  packages_dir = args.packages_dir or product_out_dir / SDV_BINARY_PDK_DIR / "packages"
  modules_of_interest = load_modules_of_interest(packages_dir, args.target_name, args.target_overrides)

  # Let's figure out all the dependencies living in the SDV repositories
  required_modules = set()
  log.info("Starting to find dependencies")
  for module in modules_of_interest:
    log.debug("  Finding dependencies for %s", module)
    required_modules.add(module)
    for dep in module_info.get_sdv_dependencies(module):
      log.debug("    New dependency: %s", dep)
      if dep not in required_modules:
        required_modules.add(dep)

  log.info("Done finding dependencies")

  log.debug("Required modules are: %s", required_modules)

  device_archive = OutFiles(product_out_dir, file_reporter=file_reporter)
  archive = {
    FileType.INIT_RC: device_archive,
    FileType.TARGET_FILE: device_archive,
    FileType.VINTF_FRAGMENT: device_archive,
    FileType.HOST_FILE: OutFiles(host_files, file_reporter=file_reporter),
    FileType.INTERMEDIATE_FILE: IntermediateOutFiles(soong_intermediate_folder,
                                                     file_reporter=file_reporter,
                                                     strip_binary=(args.src_dir / LLVM_STRIP_COMMAND).absolute())
  }

  for module_name in required_modules:
    module = module_info.get_module(module_name)
    base_dir = args.binary_dir / SDV_BIN_DIR / module.repo / module.sdv_module
    device_prebuilt_dir = base_dir / DEVICE_PREBUILT_DIR
    host_prebuilt_dir = base_dir / HOST_PREBUILT_DIR

    base_dir.mkdir(parents=True, exist_ok=True)

    # Static and rust rlib libraries don't deploy anything into the target
    # Rust macros are only useful at build time
    if module.class_.is_ignored():
      log.debug("NOT Updating module %s: class=%s", module.name, module.class_)
      continue

    if is_ignored(module.name):
      log.debug("NOT Updating module %s: ignored", module.name)
      continue

    # Drop the mutated modules in case their base modules are required too
    if module.is_mutation:
      if module.base_module in required_modules:
        log.debug("NOT Updating module %s: mutation", module.name)
        continue

    if module.within_apex:
      log.debug("NOT Updating module %s: within APEX", module.name)
      continue

    log.debug("Updating module %s (%s)", module.name, module.variants)

    for file_type, installed_files in module.installed_files.items():
      for installed_file in installed_files:
        log.debug("  Installed file: %s (%s)", installed_file, file_type)
        archived_files = archive[file_type].ls(str(installed_file))

        if not archived_files:
          raise FileNotFoundError("Missing file from archive", installed_file)

        log.debug("    Found in [%s] archive: %s", file_type, archived_files)

        if file_type in (FileType.TARGET_FILE, FileType.VINTF_FRAGMENT, FileType.INIT_RC, FileType.INTERMEDIATE_FILE):
          dest_file = device_prebuilt_dir / installed_file
        elif file_type == FileType.HOST_FILE:
          dest_file = host_prebuilt_dir / installed_file
        else:
          raise RuntimeError("Unknown file type", file_type, installed_file)

        dest_file.parent.mkdir(parents=True, exist_ok=True)

        for archived_file in archived_files:
          extracted_file = archive[file_type].copy(str(archived_file), str(dest_file.parent))
          if len(extracted_file) != 1:
            raise RuntimeError(f"  More than one file found for {str(archived_file)} at {str(archive[file_type].host_archive)}.")

          log.debug("  Inject prebuilt %s", installed_file)

    android_bp = AndroidBP(base_dir / "Android.bp")
    log.info("  Appending %s", android_bp)

    android_bp.add_module(module)

  file_reporter.generate_report()
  log.info("Wrote file report to %s", report_destination)
