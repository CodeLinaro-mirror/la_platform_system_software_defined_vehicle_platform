# Copyright 2023 Google LLC

from enum import Enum
from pathlib import Path

import shutil

from binary_pdk_file_reporter import BinaryPDKFileReporter

class FileType(Enum):
  UNKNOWN = 0
  TARGET_FILE = Path("target")
  HOST_FILE = Path("host")
  VINTF_FRAGMENT = Path("etc/vintf/manifest")
  INIT_RC = Path("etc/init")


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
    output = []

    dest_dir = Path(dest_dir)

    def wrapped_copy(source:str, destination: str) -> str:
      self.file_reporter.add_copied_binary_file(glob, source_file=Path(source), destination_file=Path(destination))
      return shutil.copy2(source, destination)

    for file in map(lambda f: self.host_archive / f, files):
      try:
        copied_file = shutil.copytree(file, dest_dir / file.name, dirs_exist_ok=True, copy_function=wrapped_copy)
      except NotADirectoryError:
        copied_file = wrapped_copy(file, dest_dir / file.name)

      output.append(copied_file)

    return output
