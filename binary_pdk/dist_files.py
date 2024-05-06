# Copyright 2023 Google LLC

from abc import ABC, abstractmethod
from enum import Enum
from pathlib import Path

import fnmatch
import re
import shutil
import zipfile

import log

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

class DistFiles(ABC):
  """Base class to provide interfaces for handling files in the $DIST_DIR
  directory. The intended usage is to have two subclasses, one for target files
  and another one for host files.
  """
  def __init__(self, base):
    self.base = Path(base)

  @abstractmethod
  def ls(self, glob) -> list[str]:
    """Locate files in the archive.
    """
    pass

  @abstractmethod
  def extract(self, glob, dest_dir) -> list[str]:
    """Extract files from the archive.
    """
    pass

class HostFiles(DistFiles):
  """
  Wrapper for the host-side archive collected by `make dist sdv-binary-pdk`.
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

class TargetFiles(DistFiles):
  """Wrapper for Android's generated target-files.zip archive.

  This is a convenience wrapper to Android's target-files.zip, which contains
  a copy of the images generated to be flashed on actual targets.

  In that archive, the partition names are represented in upper case while
  in the actual runtime environment they are mounted in directories using lower
  case. E.g:
    - target-files.zip: VENDOR/
    - actual filesystem: vendor/
  """

  REPLACEMENTS = (
    r"BOOT/",
    r"BOOT/RAMDISK",
    r"DATA/",
    r"IMAGES/",
    r"INIT_BOOT/",
    r"INIT_BOOT/RAMDISK/",
    r"META/",
    r"OTA/",
    r"PRODUCT/",
    r"ROOT/",
    r"SYSTEM_EXT/",
    r"SYSTEM/",
    r"VENDOR_BOOT/",
    r"VENDOR_BOOT/RAMDISK/",
    r"VENDOR/",
  )

  def __init__(self, target_files):
    self.archive = Path(target_files)

  @staticmethod
  def upper(expr):
    for replacement in TargetFiles.REPLACEMENTS:
      expr = re.sub(rf"^{replacement.lower()}", replacement, expr)

    return expr

  @staticmethod
  def lower(expr):
    for replacement in TargetFiles.REPLACEMENTS:
      expr = re.sub(rf"^{replacement}", replacement.lower(), expr)

    return expr

  def ls(self, glob="**"):
    glob = self.upper(glob)
    with zipfile.ZipFile(self.archive) as archive:
      return [
        self.lower(entry)
        for entry in fnmatch.filter(archive.namelist(), glob)
      ]

  def extract(self, glob, dest_dir):
    dest_dir = Path(dest_dir)
    dest_dir.mkdir(parents=True, exist_ok=True)
    files = map(self.upper, self.ls(glob))
    with zipfile.ZipFile(self.archive) as archive:
      return list(
        map(lambda x: archive.extract(x, path=dest_dir), files)
      )
