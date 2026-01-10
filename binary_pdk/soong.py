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

import enum
import json

from conf import COPYRIGHT_HEADER, SDV_LICENSE_RULE


class RuleType(enum.Enum):
  PREBUILT_ETC = "prebuilt_etc"
  PREBUILT_ETC_HOST = "prebuilt_etc_host"
  PREBUILT_ROOT = "prebuilt_root"
  PREBUILT_ROOT_HOST = "prebuilt_root_host"
  PREBUILT_APEX = "prebuilt_apex"
  CC_PREBUILT_BINARY = "cc_prebuilt_binary"
  CC_PREBUILT_LIBRARY_SHARED = "cc_prebuilt_library_shared"
  ANDROID_APP_IMPORT = "android_app_import"
  VINTF_FRAGMENT = "vintf_fragment"

  def __str__(self):
    return self.value

  def __repr__(self):
    return f"{__class__.__name__}('{self}')"

class AndroidBP:
  """Abstraction around Android.bp files, which caches known/previously created
  files.

  The first time a file gets created, it is truncated and the default copyright
  header and license rules are applied. The instance is also cached to be
  re-used later.
  """
  _known_files = []

  def __init__(self, path):
    self.path = path

    if self.path not in AndroidBP._known_files:
      self.truncate()
      AndroidBP._known_files.append(self.path)

  def truncate(self):
    try:
      self.path.unlink()
    except FileNotFoundError:
      pass

    with self.path.open("w") as fd:
      fd.write(COPYRIGHT_HEADER)
      bp_generator = AndroidBPGenerator()
      bp_generator.render(SDV_LICENSE_RULE, fd)

  def __str__(self):
    return str(self.path)

  def add_module(self, module):
    with self.path.open("a") as fd:
      module.to_android_bp(fd)

class AndroidBPGenerator:
  PRIORITY_KEYS = [
    "name",
    "srcs",
    "vendor",
    "system_ext_specific"
  ]

  def __init__(self):
    self.write_level = -1

  def sorted_dict_items(self, data: dict):
    """
    Equivalent to dict.items() but return items sorted by a certain priority
    and the remaining items sorted alphabetically.
    """
    visited = []
    for key in AndroidBPGenerator.PRIORITY_KEYS:
      if key in data:
        visited.append(key)
        yield (key, data[key])
    for key, value in sorted(data.items(), key=lambda i: i[0]):
      if key not in visited:
        yield (key, value)

  def render(self, obj, stream):
      """
      Given an object (dict or list), render a valid Soong version of such
      an object into a text `stream`.
      """
      self.write_level += 1
      if isinstance(obj, dict):
        for key, value in self.sorted_dict_items(obj):
          stream.write(" " * self.write_level + f"{key}")
          if self.write_level > 1:
            stream.write(": ")
          if isinstance(value, dict):
            self.write_level += 1
            stream.write(" {\n")
            self.render(value, stream)
            self.write_level -= 1
            stream.write(" " * self.write_level + "}")
            if self.write_level > 1:
              stream.write(",")
            stream.write("\n")
          elif isinstance(value, (str, bool, int, float)):
            stream.write(json.dumps(value) + ",\n")
          elif isinstance(value, list):
            self.render(value, stream)
          else:
            raise ValueError("Unsupported type in dict", key, value, type(value))
      elif isinstance(obj, list):
        rendered = json.dumps(obj, indent=self.write_level + 1).splitlines()
        rendered[-2] += ","
        rendered[-1] = " " * (self.write_level - 1) + rendered[-1] + ",\n"
        stream.write("\n".join(rendered))
      else:
        raise ValueError("Unsupported type", obj, type(obj))
      self.write_level -= 1
      if self.write_level == -1:
        stream.write("\n")

  def get_android_bp(self, module, stream):
      try:
        for key, value in self.sorted_dict_items(module):
          if isinstance(value, list):
            for i in value:
              self.render({key: i}, stream)
          else:
            self.render({key: value}, stream)
      except Exception:
        raise
