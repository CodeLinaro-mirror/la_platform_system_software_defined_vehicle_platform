# Copyright 2023 Google LLC

import json

from pathlib import Path

import soong

from dist_files import FileType

CLASS_SOONG_MAP = {
  # We treat rust dylibs as "normal" shared libraries as rust_prebuilt_library
  # doesn't like installing files to /vendor.
  "DYLIB_LIBRARIES": "cc_prebuilt_library_shared",
  "EXECUTABLES": "cc_prebuilt_binary",
  "SHARED_LIBRARIES": "cc_prebuilt_library_shared",
  "ETC": "prebuilt_etc",
}

TEMPLATES = {
  "cc_prebuilt_binary": {
    "check_elf_files": False,
  },
  "cc_prebuilt_library_shared": {
    "check_elf_files": False,
  },
}

VINTF_FRAGMENTS_DIR = Path("etc/vintf/manifest")

def is_target_file(file):
  # file.parents = ./out/target/product/<product>/<partition>/...
  # file.parents = ./out/host/linux-x86/...
  return file.parents[-3].relative_to(file.parents[-2]) == Path("target")

def is_vintf_fragment(file):
  return file.parent.relative_to(file.parents[3]) == VINTF_FRAGMENTS_DIR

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

  def get_installed_files(self, module_name):
    """Return a list of files installed into the target.
    """
    self.assert_module(module_name)

    output = []

    module_data = self.data[module_name]
    for file in map(Path, module_data.get("installed", [])):
      # parents[-5] = ./out/target/product/<target_name>/
      if (file.parents[-5] == self.base_out_dir):
        output.append(file.relative_to(self.base_out_dir))

    return output

  def get_vintf_manifests(self, module_name):
    """Return a list of VINTF manifests installed into the target..
    """
    self.assert_module(module_name)

    output = []

    module_data = self.data[module_name]
    for file in map(Path, module_data.get("installed", [])):
      if FileType.get(file) == FileType.VINTF_FRAGMENT:
        output.append(file.relative_to(self.base_out_dir))

    return output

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

  def get_module_sdv_project(self, module_name):
    self.assert_is_sdv_module(module_name)

    module_data = self.data[dep]

    return str(Path(module_data["path"]).parents[-4])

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
    output = []
    for file in map(Path, self.data["installed"]):
      file_type = FileType.get(file)
      if file_type in (FileType.TARGET_FILE, FileType.VINTF_FRAGMENT):
        # vint manifests must be added into the `vintf_fragments` entry
        if self.soong_rule == "cc_prebuilt_binary" and file_type == FileType.VINTF_FRAGMENT:
            continue
        output.append(str(file.relative_to(file.parents[-5])))

    return output

  @property
  def soong_rule(self):
    if self.data["installed"][0].endswith(".apex"):
      return "prebuilt_apex"

    return CLASS_SOONG_MAP[self.class_]

  @property
  def vintf_fragments(self):
    output = []
    for file in map(Path, self.data["installed"]):
      if FileType.get(file) == FileType.VINTF_FRAGMENT:
        output.append(str(file.relative_to(file.parents[-5])))

    return output

  def to_android_bp(self, stream):
    try:
      module = {**TEMPLATES[self.soong_rule]}
    except KeyError:
      module = {}

    module["name"] = self.data["module_name"]

    if self.soong_rule in ("prebuilt_etc", "prebuilt_apex"):
      module["src"] = self.installed_files[0]
    else:
      module["srcs"] = self.installed_files

    # cc_prebuilt_binary may have only one installed file.
    if self.soong_rule == "cc_prebuilt_binary" and len(self.installed_files) != 1:
      raise RuntimeError("cc_prebuilt_binary must have only one src file", self.installed_files)

    if self.soong_rule in ("cc_prebuilt_binary",):
      if self.vintf_fragments:
        module["vintf_fragments"] = self.vintf_fragments

    if self.soong_rule == "prebuilt_etc":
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
    if self.soong_rule == "cc_prebuilt_library_shared":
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
