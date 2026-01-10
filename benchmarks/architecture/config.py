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

# config file specifying the output files used by the supervisor and the visualize scripts.
# also responsible for parsing the prefix argument which is used by the supervisor and visualizer

from pathlib import Path
import sys

def kb(n):
    return n << 10

def mb(n):
    return n << 20

data_size_bounds = (7, 21)
data_sizes = [2**i for i in range(data_size_bounds[0], data_size_bounds[1])]

output_path = Path("results/")

prefix = ""
for arg in sys.argv[1:]:
    if arg.startswith("prefix="):
        prefix = arg[len("prefix="):]

pubsub_throughput_file = output_path / f"{prefix}pubsub_throughput.csv"
rpc_throughput_file = output_path / f"{prefix}rpc_throughput.csv"
pubsub_latency_file = output_path / f"{prefix}pubsub_latency.csv"
rpc_latency_file = output_path / f"{prefix}rpc_latency.csv"