#!/usr/bin/env python3
# Copyright 2023 Google LLC


from argparse import ArgumentParser
from pathlib import Path

import binary_pdk
import log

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
  )
  parser.add_argument(
    "--dist-dir",
    help="Path to the 'dist/' directory of the Android build system. (deprecated)",
    required=True,
    type=Path,
  )
  parser.add_argument(
    "--out-dir",
    help="Path to the 'out/' directory of the Android build system.",
    required=False,
    type=Path,
  )

  args = parser.parse_args()

  if args.dist_dir is not None and args.out_dir is None:
    log.warning("--dist-dir is going to be deprecated in favor of --out-dir")
    args.out_dir = args.dist_dir.parent

  return args

if __name__ == "__main__":
  args = parse_args()
  binary_pdk.main(args)
