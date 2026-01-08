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

from enum import Enum
from pathlib import Path

import re
import shutil
import subprocess
from typing import Callable
import log

from binary_pdk_file_reporter import BinaryPDKFileReporter

class FileType(Enum):
  UNKNOWN = 0
  TARGET_FILE = Path("target")
  HOST_FILE = Path("host")
  VINTF_FRAGMENT = Path("etc/vintf/manifest")
  INIT_RC = Path("etc/init")
  INTERMEDIATE_FILE = 1


  @staticmethod
  def get(file):
    # file.parents = ./out/target/product/<product>/<partition>/...
    # file.parents = ./out/host/linux-x86/...
    token = file.parents[-3].relative_to(file.parents[-2])

    if token.name == "target":
      # vintf manifest fragments are always "target" files
      if file.parent.relative_to(file.parents[3]) == FileType.VINTF_FRAGMENT.value:
        return FileType.VINTF_FRAGMENT

      # init rc files are always "target" files
      if file.parent.relative_to(file.parents[2]) == FileType.INIT_RC.value:
        return FileType.INIT_RC

      return FileType.TARGET_FILE

    if token == Path("host"):
      return FileType.HOST_FILE

    # separate handling of Soong intermediate files, right now only for the target
    if file.parents[-4] == Path("out/soong/.intermediates"):
      parent_folder_name = file.parents[1].relative_to(file.parents[2])

      if re.fullmatch("android_(.*)_shared", str(parent_folder_name)):
        return FileType.INTERMEDIATE_FILE

    return FileType.UNKNOWN

class OutFiles:
  """Base class to provide interfaces for handling files in the $OUT_DIR
  directory. The intended usage is to have two subclasses, one for target files
  and another one for host files.
  """
  host_archive: Path
  file_reporter: BinaryPDKFileReporter

  def __init__(self, host_archive: Path, file_reporter: BinaryPDKFileReporter):
    self.host_archive = host_archive
    self.file_reporter = file_reporter

  def ls(self, glob: str) -> list[str]:
    return [
      str(file.relative_to(self.host_archive)) for file in self.host_archive.glob(glob)
    ]

  def copy(self, glob: str, dest_dir: str) -> list[str]:
    files = self.ls(glob)
    copy_file_function = self._create_copy_file_function(glob)
    output = []
    dest_dir = Path(dest_dir)

    for file in map(lambda f: self.host_archive / f, files):
      try:
        copied_file = shutil.copytree(file, dest_dir / file.name, dirs_exist_ok=True, copy_function=copy_file_function)
      except NotADirectoryError:
        copied_file = copy_file_function(file, dest_dir / file.name)

      output.append(copied_file)

    return output

  def _create_copy_file_function(self, glob: str) -> Callable[[str, str], str]:
    # We need to capture the glob inside the wrapped copy to report it to the file report
    def wrapped_copy(source:str, destination: str) -> str:
      self.file_reporter.add_copied_binary_file(glob, source_file=Path(source), destination_file=Path(destination))
      return shutil.copy2(source, destination)
    return wrapped_copy


class IntermediateOutFiles(OutFiles):
  strip_binary_location: Path

  def __init__(self, host_archive: Path, file_reporter: BinaryPDKFileReporter, strip_binary: Path):
    super().__init__(host_archive=host_archive, file_reporter=file_reporter)
    self.strip_binary_location = strip_binary

  def copy(self, glob: str, dest_dir: str) -> list[str]:
    files = self.ls(glob)
    copy_function = self._create_copy_stripped_binary_file_function(glob)
    output = []
    dest_dir = Path(dest_dir)

    for file in map(lambda f: self.host_archive / f, files):
      try:
        copied_file = shutil.copytree(file, dest_dir / file.name, dirs_exist_ok=True, copy_function=copy_function)
      except NotADirectoryError:
        copied_file = copy_function(file, dest_dir / file.name)

      output.append(copied_file)

    return output

  def _create_copy_stripped_binary_file_function(self, glob: str) -> Callable[[str, str], None]:
    # We need to return a separately defined function, to capture the value of the glob variable
    def wrapped_copy(source:str, destination: str) -> None:
      self.file_reporter.add_copied_binary_file(glob, source_file=Path(source), destination_file=Path(destination))
      self._strip_binary(Path(source), Path(destination))
      return shutil.copystat(source, destination)

    return wrapped_copy

  def _strip_binary(self, source: Path, destination: Path):
    command = [
      str(self.strip_binary_location),
      "--strip-all",
      "-o",
      str(destination.absolute()),
      str(source.absolute())
    ]
    env = {
      "LC_ALL": "C",
    }

    try:
      subprocess.run(command, check=True, capture_output=True, encoding="UTF-8", env=env, cwd=self.host_archive)
      log.debug("    Stripped binary at '%s' to '%s'", source, destination)
    except subprocess.CalledProcessError as process_error:
      log.error("Command '%s' failed with non-zero exit code %i", " ".join(process_error.cmd), process_error.returncode)
      if len(process_error.stdout) > 0:
          log.error("Command's stdout: %s", process_error.stdout)
      if len(process_error.stderr) > 0:
          log.error("Command's stderr: %s", process_error.stderr)
      raise process_error
