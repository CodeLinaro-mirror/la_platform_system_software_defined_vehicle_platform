# Copyright 2023 Google LLC

import json

from pathlib import Path

import soong

from dist_files import FileType

CLASS_SOONG_MAP = {
  # We treat rust dylibs as "normal" shared libraries as rust_prebuilt_library
  # doesn't like installing files to /vendor.
  "DYLIB_LIBRARIES": soong.RuleType.CC_PREBUILT_LIBRARY_SHARED,
  "EXECUTABLES": soong.RuleType.CC_PREBUILT_BINARY,
  "SHARED_LIBRARIES": soong.RuleType.CC_PREBUILT_LIBRARY_SHARED,
  "ETC": soong.RuleType.PREBUILT_ETC,
}

TEMPLATES = {
  soong.RuleType.CC_PREBUILT_BINARY: {
    "check_elf_files": False,
  },
  soong.RuleType.CC_PREBUILT_LIBRARY_SHARED: {
    "check_elf_files": False,
  },
}

class Variants(enum.IntFlag):
  """Strongly typed values for the `supported_variants` of the module-info.json
  file.
  """
  HOST = enum.auto()
  DEVICE = enum.auto()

  @staticmethod
  def get(types):
    my_type = Variants(0)
    if "DEVICE" in types:
      my_type |= Variants.DEVICE

    if "HOST" in types:
      my_type |= Variants.HOST

    return my_type

class Class(enum.Enum):
  """Strongly typed values for the `class` field of the module-info.json file.
  """
  APPS = "APPS"
  DYLIB_LIBRARIES = "DYLIB_LIBRARIES"
  ETC = "ETC"
  EXECUTABLES = "EXECUTABLES"
  FAKE = "FAKE"
  HEADER_LIBRARIES = "HEADER_LIBRARIES"
  JAVA_LIBRARIES = "JAVA_LIBRARIES"
  NATIVE_TESTS = "NATIVE_TESTS"
  PACKAGING = "PACKAGING"
  PROC_MACRO_LIBRARIES = "PROC_MACRO_LIBRARIES"
  RENDERSCRIPT_BITCODE = "RENDERSCRIPT_BITCODE"
  RLIB_LIBRARIES = "RLIB_LIBRARIES"
  ROBOLECTRIC = "ROBOLECTRIC"
  SHARED_LIBRARIES = "SHARED_LIBRARIES"
  STATIC_LIBRARIES = "STATIC_LIBRARIES"

class ModuleInfo:
  """A high-level interface for the 'module-info.json' file produced by Soong.

  The `module-info.json` file is a JSON payload which contains a list with
  various entries (objects) with meta-information for each Soong module.
  """
  def __init__(self, path, target_name):
    with path.open("r") as fd:
      self.data = json.load(fd)

    self.target_name = target_name
    self.base_out_dir = Path(f"out/target/product/{self.target_name}/")
    self.base_src_dir = Path("system/software_defined_vehicle")

  def assert_module(self, module_name):
    """Assert that a given module name exists.
    """
    if module_name not in self.data:
      raise ValueError("Unknown module", module_name)

  def assert_is_sdv_module(self, module_name):
    if not self.is_sdv_module(module_name):
      raise ValueError("Not SDV module", module_name)

  def is_sdv_module(self, module_name):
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
      for dep in module_data.get("dependencies", []):
        self.assert_module(dep)
        dep_data = self.data[dep]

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

  def get_module(self, module_name):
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
    return self.data["installed"][0].split("/")[4]

  @property
  def class_(self):
    return self.data["class"][0]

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
  def installed_files(self):
    output = { type_: [] for type_ in FileType }

    for file in map(Path, self.data.get("installed", [])):
      file_type = FileType.get(file)

      output[file_type].append(str(file.relative_to(file.parents[-5])))

    return output

  @property
  def soong_rule(self):
    if self.data["installed"][0].endswith(".apex"):
      return soong.RuleType.PREBUILT_APEX

    return CLASS_SOONG_MAP[self.class_]

  def to_android_bp(self, stream):
    try:
      module = {**TEMPLATES[self.soong_rule]}
    except KeyError:
      module = {}

    vintf_fragments = self.installed_files[FileType.VINTF_FRAGMENT]
    target_files = self.installed_files[FileType.TARGET_FILE]

    module["name"] = self.data["module_name"]

    if self.soong_rule in (soong.RuleType.PREBUILT_ETC, soong.RuleType.PREBUILT_APEX):
      module["src"] = target_files[0]
    else:
      module["srcs"] = target_files

    # cc_prebuilt_binary may have only one installed file.
    if self.soong_rule == soong.RuleType.CC_PREBUILT_BINARY and len(target_files) != 1:
      raise RuntimeError(
        f"{soong.RuleType.CC_PREBUILT_BINARY} must have only one src file", target_files
      )

    if vintf_fragments and self.soong_rule in (soong.RuleType.CC_PREBUILT_BINARY,):
        module["vintf_fragments"] = vintf_fragments

    if self.soong_rule == soong.RuleType.PREBUILT_ETC:
      installed_file = Path(module["src"])
      module["relative_install_path"] = str(
        # vendor/etc/foo/bar.relative_to(vendor/etc) = foo/bar
        installed_file.relative_to(installed_file.parents[-3]).parent
      )
      module["filename"] = installed_file.name

    # Partition to install the module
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
    if self.soong_rule == soong.RuleType.CC_PREBUILT_LIBRARY_SHARED:
      module["stem"] = Path(module["srcs"][0]).stem

    # Force all the runtime dependencies to be installed
    required = [
      dep
      for dep in self.data.get("dependencies", [])
      # Ignore all the static dependencies
      if dep not in self.data["static_libs"] and
      # and also Rust rlib and modules marked as static libraries --
      # this covers the whole_static_library case too.
      self.parent.get_module(dep).class_ not in ("RLIB_LIBRARIES", "STATIC_LIBRARIES")
    ]

    if required:
      module["required"] = required

    self.bp_generator.get_android_bp({self.soong_rule: module}, stream)
