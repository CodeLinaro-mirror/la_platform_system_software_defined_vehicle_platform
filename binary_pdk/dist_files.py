# Copyright 2023 Google LLC

from enum import Enum
from pathlib import Path

import shutil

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
  def __init__(self, host_archive):
    self.host_archive = host_archive

  def ls(self, glob):
    return [
      str(file.relative_to(self.host_archive)) for file in self.host_archive.glob(glob)
    ]

  def extract(self, glob, dest_dir):
    files = self.ls(glob)
    output = []

    dest_dir = Path(dest_dir)

    for file in map(lambda f: self.host_archive / f, files):
      try:
        copied_file = shutil.copytree(file, dest_dir / file.name, dirs_exist_ok=True)
      except NotADirectoryError:
        copied_file = shutil.copy(file, dest_dir / file.name)

      output.append(copied_file)

    return output
