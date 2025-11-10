#!/usr/bin/env python3
# Copyright 2023 Google LLC


from argparse import ArgumentParser
from pathlib import Path

import binary_pdk

def parse_args():
  parser = ArgumentParser()
  parser.add_argument(
    "--binary-dir",
    help="Path to the checkout of the binary PDK",
    type=Path,
    required=True
  )
  parser.add_argument(
    "--target-name",
    help="The target name which is being updated. Do not include the build type (i.e userdebug, eng, etc.)",
    required=True,
    type=str,
  )

  parser.add_argument(
    "--target-architecture",
    help="The target's architecture which is being updated. Eg., x86_64_silvermont or arm64_armv8-a_cortex-a53. It is used to look up the correct library in out/soong/.intermediates",
    required=True,
    type=str,
  )

  parser.add_argument(
    "--src-dir",
    help="Path to the directory where the source code is located.",
    required=True,
    type=Path,
  )
  parser.add_argument(
    "--out-dir",
    help="Path to the 'out/' directory of the Android build system.",
    required=False,
    type=Path,
  )
  parser.add_argument(
    "--target-overrides",
    help="Path to a JSON file that specifies target names which should be used when collecting modules.",
    required=False,
    default=None,
    type=Path,
  )
  parser.add_argument(
    "--file-report-path",
    help="Path to write the file report to. Defaults to a file in the product output directory.",
    required=False,
    default=None,
    type=Path,
  )
  parser.add_argument(
    "--packages-dir",
    help="Path to the packages directory. Defaults to a directory in the product output directory.",
    required=False,
    default=None,
    type=Path,
  )

  args = parser.parse_args()

  return args

if __name__ == "__main__":
  args = parse_args()
  binary_pdk.main(args)
