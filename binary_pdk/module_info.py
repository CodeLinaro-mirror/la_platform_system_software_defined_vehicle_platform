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

import copy
import enum
import functools
import json
import re

from pathlib import Path
from typing import Literal
import soong

from conf import (
  CLONED_MODULES,
  DEVICE_PREBUILT_DIR,
  HOST_PREBUILT_DIR,
  IGNORED_DEPENDENCIES,
  SDV_MODULES_TEMPLATES,
)
from dist_files import FileType
from module_info_types import Variants, Class

SOONG_RULES_TEMPLATES = {
  soong.RuleType.CC_PREBUILT_BINARY: {
    "check_elf_files": False,
  },
  soong.RuleType.CC_PREBUILT_LIBRARY_SHARED: {
    "check_elf_files": False,
  },
}

@functools.cache
def is_ignored_dependency(dep_name):
  return any(
    map(lambda regex: re.search(regex, dep_name), IGNORED_DEPENDENCIES)
  )

# TODO(b/361473297): After we investigated how we can deal with the comms_stubs and why they
# are not part of the module_info.json
# we should remove this function and replace it by something better / with the real solution

COMM_STUB = ("libsdv_comms_ctx_stub", "libsdv_comms_dt_stub", "libsdv_comms_id_stub", "libsdv_comms_sd_stub")

@functools.cache
def is_comms_stub(dep_name: str) -> bool:
  return any(
    map(lambda prefix: dep_name.startswith(prefix), COMM_STUB)
  )

class Mutations(enum.Enum):
  """List of mutations that Soong can perform.

  A mutation in Soong is mostly controlled by the <mutation>_available: true
  variable. For instance, if a target is available "vendor_available: true",
  then a mutated <target>.vendor will be automatically created by Soong.
  """
  PRODUCT = "product"
  RAMDISK = "ramdisk"
  RECOVERY = "recovery"
  VENDOR = "vendor"
  VENDOR_RAMDISK = "vendor_ramdisk"

  def get_name(self, module_name):
    """Return the name of the mutated module.
    """
    return f"{module_name}.{self.value.lower()}"


def partition_from_module_name(module_name: str) -> tuple[str, Literal[""] | Literal["_product"] | Literal["_vendor"]]:
  partition = ""
  if '.' in module_name:
    module_name_without_partition, _sep, partition = module_name.rpartition('.')
    if partition in ("product", "vendor", ""):
      partition = "_" + partition
      module_name = module_name_without_partition
    else:
      partition = ""

  return (module_name, partition)


def clone_module(clone_name: str, cloned_module: dict, target_architecture: str) -> dict:
  output = copy.deepcopy(cloned_module)
  clone_module_name_without_partition, partition = partition_from_module_name(clone_name)
  cloned_module_name = cloned_module["module_name"]
  output_path = output["path"][0]
  output["module_name"] = clone_name
  output["installed"] = [f"out/soong/.intermediates/{output_path}/{clone_module_name_without_partition}/android{partition}_{target_architecture}_shared/unstripped/{cloned_module_name}.so"]

  return output

class ModuleInfo:
  """A high-level interface for the 'module-info.json' file produced by Soong.

  The `module-info.json` file is a JSON payload which contains a list with
  various entries (objects) with meta-information for each Soong module.
  """
  def __init__(self, path, target_name, target_architecture):
    self.target_name = target_name
    self.target_architecture = target_architecture
    self.base_out_dir = Path(f"out/target/product/{self.target_name}/")
    self.base_src_dir = Path("system/software_defined_vehicle")

    with path.open("r") as fd:
      self.data = json.load(fd)

    # Apply the list cloned modules.
    for clone_name, cloned_module in CLONED_MODULES.items():
      if clone_name in self.data:
        raise ValueError("Cloned module already exists in module-info.json", clone_name)

      self.assert_module(cloned_module)

      self.data[clone_name] = clone_module(clone_name, self.data[cloned_module], self.target_architecture)

  def assert_module(self, module_name):
    """Assert that a given module name exists.
    """
    if module_name not in self.data:
      raise ValueError("Unknown module", module_name)

  def assert_is_sdv_module(self, module_name):
    if not self.is_sdv_module(module_name):
      raise ValueError("Not SDV module", module_name)

  def is_sdv_module(self, module_name: str) -> bool:
    """Return `True` if a given module is a SDV module.

    A SDV module is a module whose source code lives in `system/software_defined_vehicle`.
    """
    self.assert_module(module_name)

    module_data = self.data[module_name]

    module_path = Path(module_data["path"][0])

    try:
      # parents[3] = ./system/software_defined_vehicle
      return module_path.parents[-3] == self.base_src_dir
    except IndexError:
      return False

  def get_sdv_dependencies(self, module_name):
    """Return all the SDV modules which the given module depends on.

    The returned list includes also the transitive dependencies.
    """
    self.assert_module(module_name)

    output = []

    def recurse_deps(dep, dep_list):
      module_data = self.data[dep]
      for dep in module_data.get("dependencies", []) + module_data.get("required", []):
        self.assert_module(dep)

        if (
          self.is_sdv_module(dep) and
          dep not in dep_list and
          dep not in module_data.get("static_libs", []) # no need to include static libs
        ):
          dep_list.append(dep)

          recurse_deps(dep, dep_list)

    recurse_deps(module_name, output)

    # Return a copy of the dependency list
    return output

  def get_module(self, module_name) -> "Module":
    self.assert_module(module_name)

    return Module(self.data[module_name], self)

class Module:
  """Wrapper class for each entry in the `module-info.json`.
  """
  def __init__(self, data, parent):
    self.data = data
    self.bp_generator = soong.AndroidBPGenerator()

    self.parent = parent

  @property
  def name(self):
    return self.data["module_name"]

  @property
  def partition(self):
    target_files = self.installed_files[FileType.TARGET_FILE] or self.installed_files[FileType.VINTF_FRAGMENT]
    if target_files:
      return target_files[0].parts[0]

    return None

  @property
  def class_(self):
    classes = [Class(class_) for class_ in self.data["class"]]
    if len(classes) == 0:
      raise RuntimeError(f"{self.name} does not have a class associated!")

    # We have the case that two classes are assigned, which one of those is
    # ignored, the other one isn't. Therefore we want to know the non-ignored
    # class here
    relevant_classes = []

    for class_ in classes:
      if not class_.is_ignored():
        relevant_classes.append(class_)
    if len(relevant_classes) == 0:
      return classes[0]

    if len(relevant_classes) > 1:
      raise RuntimeError(f"{self.name} has more than one relevant class!")

    return relevant_classes[0]

  @property
  def sdv_module(self):
    path = self.data["path"][0].split("/")

    if len(path) == 3:
      return "."

    return self.data["path"][0].split("/")[3]

  @property
  def repo(self):
    return self.data["path"][0].split("/")[2]

  @property
  def within_apex(self):
    if self.installed_files[FileType.TARGET_FILE]:
      # ./<product>/apex/<apex name> relative to ./<product> = apex
      return self.installed_files[FileType.TARGET_FILE][0].parents[-2].name == "apex"

    return False

  @property
  def installed_files(self) -> dict[FileType, list[Path]]:
    output = { type_: [] for type_ in FileType }

    for file in map(Path, sorted(self.data.get("installed", []))):
      file_type = FileType.get(file)

      if file_type == FileType.HOST_FILE:
        if file.name.endswith(".dylib.so"):
          continue

        output[file_type].append(file.relative_to(file.parents[-3]))

      elif file_type in (FileType.TARGET_FILE, FileType.VINTF_FRAGMENT, FileType.INIT_RC, FileType.INTERMEDIATE_FILE):
        output[file_type].append(file.relative_to(file.parents[-5]))

      else:
        raise RuntimeError("Unknown file type", file)

    return output

  @property
  def variants(self):
    return Variants.get(self.data["supported_variants"])

  @property
  def mutations(self):
    """Return a list of mutations that the module has.
    """
    output = []
    for mutation in Mutations:
      try:
        self.parent.assert_module(mutation.get_name(self.name))
        output.append(mutation)
      except ValueError:
        pass

    return output

  @property
  def is_mutation(self):
    """Check whether or not the module is a mutation.

    This is a poor's man implementation that relies on the fact that, usually,
    mutations modules ends in .<mutation name>. If someone, for instance,
    creates a module named "foo.vendor", this function will return true for the
    actual base module, even though the actual "vendor" mutation of such a module
    would be "foo.vendor.vendor".
    """
    for mutation in Mutations:
      if self.name.endswith(f".{mutation.value.lower()}"):
        return True

    return False

  @property
  def base_module(self):
    base_module = f"{self.name}"

    for mutation in Mutations:
      base_module = base_module.replace(f".{mutation.value.lower()}", "")

    return base_module

  @property
  def soong_rule(self):
    if self.data["installed"][0].endswith(".apex"):
      return soong.RuleType.PREBUILT_APEX

    # We treat rust dylibs as "normal" shared libraries as rust_prebuilt_library
    # doesn't like installing files to /vendor.
    if self.class_ in (Class.DYLIB_LIBRARIES, Class.SHARED_LIBRARIES):
      return soong.RuleType.CC_PREBUILT_LIBRARY_SHARED

    if self.class_ == Class.EXECUTABLES:
      return soong.RuleType.CC_PREBUILT_BINARY

    if self.class_ == Class.ETC:
      if self.installed_files[FileType.TARGET_FILE]:
        file = Path(self.installed_files[FileType.TARGET_FILE][0])
        file = file.relative_to(file.parents[-2])

        if len(file.parents) == 1:
          return soong.RuleType.PREBUILT_ROOT

        if file.parents[-2] == Path("etc"):
          return soong.RuleType.PREBUILT_ETC

        raise RuntimeError("Unsupported")

      elif self.installed_files[FileType.HOST_FILE]:
        file = Path(self.installed_files[FileType.HOST_FILE][0])
        file = file.relative_to(file.parents[-2])

        if len(file.parents) == 1:
          return soong.RuleType.PREBUILT_ROOT_HOST

        if file.parents[-2] == Path("etc"):
          return soong.RuleType.PREBUILT_ETC_HOST

        raise RuntimeError("Unsupported")

      elif self.installed_files[FileType.VINTF_FRAGMENT]:
        return soong.RuleType.VINTF_FRAGMENT

      else:
        raise KeyError("No valid files found")

    if self.class_ == Class.APPS:
      return soong.RuleType.ANDROID_APP_IMPORT

    raise RuntimeError("Unsupported class", self.class_)

  @staticmethod
  def get_host_relative_path(file):
    """Return the relative install path for a given host file.

    The relative install path is the path relative to the host files. For
    instance, if the file is installed in <host_type>/bin/sdv_hello_sample
    the relative install path is bin/sdv_hello_sample.

    If the file is installed in <host_type>/file, the relative path is ./file,
    which in this case is represented by returning `None`.
    """
    try:
        # ./<host_type>/etc/<rel_path>/sdv_hello_sample.json relative to ./<host_type>/etc = <rel_path>/sdv_hello_sample.json
      relative_path = file.relative_to(file.parents[-3])
      if relative_path.name != ".":
        return relative_path
    except IndexError: # No relative path
      pass

    return None

  @staticmethod
  def get_target_relative_path(file):
    """Return the relative install path for a given target file.

    The relative install path is the path relative to the partition. For
    instance, if the file is installed in /system/bin/sdv_hello_sample.so,
    the relative install path is bin/sdv_hello_sample.so.

    If the file is installed in /system/file, the relative path is ./file, which
    in this case is represented by returning `None`.
    """
    try:
        # ./<partition>/etc/<rel_path>/sdv_hello_sample.json relative to ./<partition>/etc = <rel_path>/sdv_hello_sample.json
      relative_path = file.relative_to(file.parents[-3])
      if relative_path.name != ".":
        return relative_path
    except IndexError: # No relative path
      pass

    return None

  def to_android_bp(self, stream):
    try:
      module = {**SOONG_RULES_TEMPLATES[self.soong_rule]}
    except KeyError:
      module = {}

    try:
      module.update(SDV_MODULES_TEMPLATES[self.name])
    except KeyError:
      pass

    init_rc_files = self.installed_files[FileType.INIT_RC]
    vintf_fragments = self.installed_files[FileType.VINTF_FRAGMENT]
    target_files = self.installed_files[FileType.TARGET_FILE]
    target_files.extend(self.installed_files[FileType.INTERMEDIATE_FILE])
    host_files = self.installed_files[FileType.HOST_FILE]

    module["name"] = self.data["module_name"]

    android_module = {}
    host_module = {}

    # Below we populate either the `src` or `srcs` fields, depending on the Soong rule
    if self.soong_rule is soong.RuleType.PREBUILT_APEX:
      module["src"] = str(DEVICE_PREBUILT_DIR / target_files[0])

    elif self.soong_rule is soong.RuleType.PREBUILT_ETC:
      installed_file = Path(target_files[0])
      relative_install_path = self.get_target_relative_path(installed_file)
      module["src"] = str(DEVICE_PREBUILT_DIR / installed_file)
      module["filename"] = installed_file.name

      if relative_install_path:
        module["relative_install_path"] = str(relative_install_path.parent)

    elif self.soong_rule in (soong.RuleType.PREBUILT_ETC_HOST, soong.RuleType.PREBUILT_ROOT_HOST):
      installed_file = Path(host_files[0])
      relative_install_path = self.get_host_relative_path(installed_file)
      module["src"] = str(HOST_PREBUILT_DIR / installed_file)
      module["filename"] = installed_file.name

      if relative_install_path:
        module["relative_install_path"] = str(relative_install_path.parent)

    elif self.soong_rule is soong.RuleType.ANDROID_APP_IMPORT:
      apk_path = None
      for file_path in target_files:
        if file_path.suffix == ".apk":
          apk_path = file_path
          break

      module["apk"] = str(DEVICE_PREBUILT_DIR / apk_path)
    elif self.soong_rule is soong.RuleType.VINTF_FRAGMENT:
      installed_file = Path(vintf_fragments[0])
      module["src"] = str(DEVICE_PREBUILT_DIR / installed_file)

    else:
      if target_files:
        android_module["srcs"] = [
          str(DEVICE_PREBUILT_DIR / file)
          for file in target_files
        ]

      if host_files:
        host_module["srcs"] = [
          str(HOST_PREBUILT_DIR / file)
          for file in host_files
        ]

    # cc_prebuilt_binary may have only one installed file.
    if self.soong_rule in (soong.RuleType.CC_PREBUILT_BINARY, soong.RuleType.CC_PREBUILT_LIBRARY_SHARED):
      if len(host_files) != 1 and len(target_files) != 1:
        raise RuntimeError(
          f"{soong.RuleType.CC_PREBUILT_BINARY} must have only one src file", target_files
        )

      module["device_supported"] = len(target_files) > 0
      module["host_supported"] = len(host_files) > 0

      if self.soong_rule == soong.RuleType.CC_PREBUILT_BINARY:
        if init_rc_files:
            module["init_rc"] = [
              str(DEVICE_PREBUILT_DIR / file)
              for file in init_rc_files
            ]

        if vintf_fragments:
            module["vintf_fragments"] = [
              str(DEVICE_PREBUILT_DIR / file)
              for file in vintf_fragments
            ]

        if android_module:
          relative_install_path = self.get_target_relative_path(Path(target_files[0]))
          if relative_install_path and relative_install_path.parent.name:
            android_module["relative_install_path"] = str(relative_install_path.parent)

        if host_module:
          relative_install_path = self.get_host_relative_path(Path(host_files[0]))

          if relative_install_path and relative_install_path.parent.name:
            host_module["relative_install_path"] = str(relative_install_path.parent)

    for mutation in self.mutations:
      module[f"{mutation.value.lower()}_available"] = True

    if self.partition == "product":
      module["product_specific"] = True
    elif self.partition == "system_ext":
      module["system_ext_specific"] = True
    elif self.partition == "vendor":
      module["vendor"] = True

    # Soong will install the .so files named after the module name. That isn't
    # necessarily correct, for example:
    #   * Rust libraries are named .dylib.so
    #   * Vendor variants will get a <lib name>.vendor.so
    # Use the `stem` parameter to enforce the original filename, regardless of
    # how the Soong module is named.
    #
    # The exception to the rule above are stub libraries, which should have their
    # concrete implementation deployed to the filesystem, though, having the stubs
    # deployed (with a different filename) doesn't hurt.
    #
    # Particularly for SDV, the only stubs present are `sdv_comms_*_(stub|ffi)`.
    if (self.soong_rule == soong.RuleType.CC_PREBUILT_LIBRARY_SHARED) and not is_comms_stub(module["name"]):
      if android_module:
        android_module["stem"] = Path(android_module["srcs"][0]).stem

      if host_module:
        host_module["stem"] = Path(host_module["srcs"][0]).stem

    # Force all the runtime dependencies to be installed
    required = [
      dep
      for dep in sorted(self.data.get("dependencies", []))
      # Don't require static_libs
      if dep not in self.data.get("static_libs", []) and
      # is not a comms stub class
      not is_comms_stub(dep) and
      # don't require ignored classes
      not self.parent.get_module(dep).class_.is_ignored() and
      # exclude explicitly ignored dependencies.
      not is_ignored_dependency(dep)
    ]

    # Soong doesn't mutate dependencies in the "required" field, thus, we manually
    # inject all the mutated dependencies to make sure that they are also installed
    # Note however, that certain dependencies doesn't have mutations, e.g. if
    # they are deemed ABI stable.
    for mutation in self.mutations:
      mutated_required = map(lambda dep: f"{dep}.{mutation.value.lower()}", required)
      for dep in mutated_required:
        try:
          self.parent.assert_module(dep)
          required.append(dep)
        except ValueError:
          pass

    # And finally the original "required" modules...
    for dep in sorted(self.data.get("required", [])):
      if is_comms_stub(dep):
        continue

      # ..that aren't within APEXes...
      if self.parent.get_module(dep).within_apex:
        continue

      # ..and aren't ignored dependencies
      if is_ignored_dependency(dep):
        continue

      required.append(dep)

    android_required = [
      dep for dep in required
      if self.parent.get_module(dep).variants & Variants.DEVICE
    ]
    if android_required:
      android_module["required"] = android_required

    host_required = [
      dep for dep in required
      if self.parent.get_module(dep).variants & Variants.HOST
    ]
    if host_required:
      host_module["required"] = host_required

    if android_module:
      if not host_module:
        module.update(**android_module)
      else:
        module["target"] = {}
        module["target"]["android"] = android_module

    if host_module:
      if not android_module:
        module.update(**host_module)
      else:
        if "target" not in module:
          module["target"] = {}
        module["target"]["host"] = host_module

    self.bp_generator.get_android_bp({self.soong_rule: module}, stream)
