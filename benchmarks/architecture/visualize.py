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

# Support script to visualize the data from the benchmarks

from pathlib import Path

import numpy as np
import matplotlib.pyplot as plt

from config import *

iterations = 100

throughput_output_lines = output_path / f"{prefix}throughput_lines.png"
throughput_output_bars_low = output_path / f"{prefix}throughput_bars_low.png"
throughput_output_bars_high = output_path / f"{prefix}throughput_bars_high.png"
latency_output_lines = output_path / f"{prefix}latency_lines.png"
latency_output_bars_low = output_path / f"{prefix}latency_bars_low.png"
latency_output_bars_high = output_path / f"{prefix}latency_bars_high.png"

def print_size(n: int) -> str:
    if n >= mb(1):
        return str(n >> 20) + "MB"
    elif n >= kb(1):
        return str(n >> 10) + "KB"
    else:
        return str(n) + "B"

def visualize_lines(pubsub_data_sizes, pubsub_data, rpc_data_sizes, rpc_data, title, subtitle, file):
    pubsub_data_sizes_str = [print_size(size) for size in pubsub_data_sizes]
    rpc_data_sizes_str = [print_size(size) for size in rpc_data_sizes]

    fig, ax = plt.subplots(figsize=(10,5))
    ax.spines[["top","right","left"]].set_visible(False)

    ax.plot(pubsub_data_sizes_str, pubsub_data, color="#006CA4", marker="o", linewidth=2)
    ax.plot(rpc_data_sizes_str, rpc_data, color="#DC494D", marker="o", linewidth=2)

    ax.xaxis.set_tick_params(labelsize=9)

    ax.set_yticks(ax.get_yticks()) # get rid of warning
    ax.set_yticklabels(ax.get_yticklabels(), ha="right", verticalalignment="bottom")

    ax.yaxis.set_tick_params(pad=-2, labeltop=True, labelbottom=False, bottom=False, labelsize=9)

    ax.set_xlabel("Message Size")

    ax.text(x=0.13, y=0.89, s=title, fontsize=13, weight="bold", alpha=0.9, transform=fig.transFigure)
    ax.text(x=0.13, y=0.85, s=subtitle, fontsize=10, alpha=0.8, transform=fig.transFigure)

    annotate_index = -5
    rpc_y_off = 0
    pubsub_y_off = 0
    rpc_y = rpc_data[annotate_index]
    pubsub_y = pubsub_data[annotate_index]
    if rpc_y > pubsub_y:
        rpc_y_off = 15
        pubsub_y_off = -15
    else:
        rpc_y_off = -15
        pubsub_y_off = 15

    ax.annotate("Pub/Sub", xy=(pubsub_data_sizes_str[annotate_index], pubsub_y), xytext=(10, pubsub_y_off), textcoords='offset points', ha='center')
    ax.annotate("RPC", xy=(rpc_data_sizes_str[annotate_index], rpc_y), xytext=(0, rpc_y_off), textcoords='offset points', ha='center')

    ax.grid(axis="y", alpha=0.4)

    plt.savefig(file, dpi = 300, bbox_inches="tight", facecolor="white")

def visualize_bars(file, ds, data, labels, title, width=0.30):
    ds_str = [print_size(size) for size in ds]

    fig, ax = plt.subplots(figsize=(10,5))
    ax.spines[["top","right","left"]].set_visible(False)

    ds_idx = np.arange(len(ds_str))

    ax.bar(ds_idx - width / 2, data[0], width, label=labels[0], color="#006CA4")
    ax.bar(ds_idx + width / 2, data[1], width, label=labels[1], color="#DC494D")

    ax.set_title(title)

    ax.xaxis.set_tick_params(labelsize=9)
    ax.set_xticks(ds_idx)
    ax.set_xticklabels(ds_str)
    ax.legend()

    ax.set_xlabel("Message Size")
    ax.grid(axis="y", alpha=0.4)

    plt.savefig(file, dpi = 300, bbox_inches="tight", facecolor="white")

if __name__ == "__main__":
    # throughput
    pubsub_data_sizes = []
    rpc_data_sizes = []

    pubsub_throughputs = []
    rpc_throughputs = []

    # read throughput files
    with pubsub_throughput_file.open("r") as f:
        for line in f.readlines():
            split = line.split(",")
            pubsub_data_sizes.append(int(split[0]))
            pubsub_throughputs.append(float(split[1]))

    with rpc_throughput_file.open("r") as f:
        for line in f.readlines():
            split = line.split(",")
            rpc_data_sizes.append(int(split[0]))
            rpc_throughputs.append(float(split[1]))

    # line chart
    visualize_lines(
        pubsub_data_sizes, pubsub_throughputs, rpc_data_sizes, rpc_throughputs,
        "Throughput", "Throughput of Pub/Sub and RPC in MB/s", throughput_output_lines
    )

    # bar charts
    half = len(pubsub_data_sizes) // 2
    visualize_bars(
        throughput_output_bars_low, pubsub_data_sizes[:half],
        [pubsub_throughputs[:half], rpc_throughputs[:half]],
        ["PubSub", "RPC"], "Throughput in MB/s"
    )
    visualize_bars(
        throughput_output_bars_high, pubsub_data_sizes[half:],
        [pubsub_throughputs[half:], rpc_throughputs[half:]],
        ["PubSub", "RPC"], "Throughput in MB/s"
    )

    # latency
    pubsub_data_sizes = []
    rpc_data_sizes = []

    pubsub_latencies = []
    rpc_latencies = []

    # read latency files
    with pubsub_latency_file.open("r") as f:
        for line in f.readlines():
            split = line.split(",")
            pubsub_data_sizes.append(int(split[0]))
            pubsub_latencies.append(int(split[1]))

    with rpc_latency_file.open("r") as f:
        for line in f.readlines():
            split = line.split(",")
            rpc_data_sizes.append(int(split[0]))
            rpc_latencies.append(int(split[1]))

    pubsub_latencies = np.array(pubsub_latencies)
    rpc_latencies = np.array(rpc_latencies)

    # group iterations per data size
    pubsub_latencies = pubsub_latencies.reshape((-1, iterations))
    rpc_latencies = rpc_latencies.reshape((-1, iterations))

    # take mean and convert to ms
    pubsub_latencies = pubsub_latencies.mean(axis=1) / 1000 / 2 # divide by 2 because roundtrip
    rpc_latencies = rpc_latencies.mean(axis=1) / 1000

    pubsub_data_sizes = pubsub_data_sizes[::iterations]
    rpc_data_sizes = rpc_data_sizes[::iterations]

    # line chart
    visualize_lines(
        pubsub_data_sizes, pubsub_latencies, rpc_data_sizes, rpc_latencies,
        "Latency", "Latency of Pub/Sub and RPC in ms", latency_output_lines
    )

    # bar charts
    half = len(pubsub_data_sizes) // 2
    visualize_bars(
        latency_output_bars_low, pubsub_data_sizes[:half],
        [pubsub_latencies[:half], rpc_latencies[:half]],
        ["PubSub", "RPC"], "Latency in ms"
    )
    visualize_bars(latency_output_bars_high, pubsub_data_sizes[half:],
        [pubsub_latencies[half:], rpc_latencies[half:]],
        ["PubSub", "RPC"], "Latency in ms"
    )