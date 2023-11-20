# Copyright 2023 Google LLC

from pathlib import Path

import fnmatch
import zipfile
import re

import log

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

class TargetFiles:
  """Wrapper for Android's generated target-files.zip archive.

  This is a convenience wrapper to Android's target-files.zip, which contains
  a copy of the images generated to be flashed on actual targets.

  In that archive, the partition names are represented in upper case while
  in the actual runtime environment they are mounted in directories using lower
  case. E.g:
    - target-files.zip: VENDOR/
    - actual filesystem: vendor/
  """
  def __init__(self, target_files):
    self.archive = Path(target_files)

  @staticmethod
  def upper(expr):
    for replacement in REPLACEMENTS:
      expr = re.sub(rf"^{replacement.lower()}", replacement, expr)

    return expr

  @staticmethod
  def lower(expr):
    for replacement in REPLACEMENTS:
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

