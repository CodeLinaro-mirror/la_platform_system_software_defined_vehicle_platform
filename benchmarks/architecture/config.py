# Copyright 2024 Google LLC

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