# Copyright 2023 Google LLC

import logging

logging.basicConfig(
  format="%(levelname)-8s | %(message)s"
)

LOG = logging.getLogger("binary-pdk")
LOG.setLevel(logging.DEBUG)

info = LOG.info
debug = LOG.debug
warning = LOG.warning
error = LOG.error
critical = LOG.critical
