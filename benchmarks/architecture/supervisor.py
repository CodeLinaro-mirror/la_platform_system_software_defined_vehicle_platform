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

# Support script to run the benchmark and collect their output

import subprocess
import time
import os
from pathlib import Path

from config import *

HELP_MESSAGE = """Usage: supervisor.py <cf1|cf2|os1|os2> <rplt> [prefix=<PREFIX>]

First argument specifies the scenario
    cf1 - run on cuttlefish (default 0.0.0.0:6520)
    cf2 - run on cuttlefish cross vm (default 0.0.0.0:6520 and 0.0.0.0:6521)
    os1 - run on osprey (default 127.0.0.1:5555)
    os2 - run on osprey cross vm (default 127.0.0.1:5555 and 127.0.0.1:5556)

Second argument can be any combination of the following letters
    r - to enable RPC benchmarks
    p - to enable Pub/Sub benchmarks
    l - to enable latency benchmarks
    t - to enable throughput benchmarks

Optional third argument prefix=<PREFIX> to prefix the outputted files

Full example: "python3 supervisor.py os2 rt prefix=os2_"
Runs the supervisor on the 2 different osprey VMs
Runs the throughput benchmark for RPC
Outputs 1 csv file that begins with os2_
In the case of one vm, assumes that sdv-1 is running by default
But you can always overwrite the used IP addresses by setting the environment variables VM1_IP and VM2_IP
"""

if len(sys.argv) <= 2:
    print(HELP_MESSAGE)
    exit(1)

arg1 = sys.argv[1]
if arg1 == "cf1":
    IP1 = "0.0.0.0:6520"
    IP2 = "0.0.0.0:6520"
elif arg1 == "cf2":
    IP1 = "0.0.0.0:6520"
    IP2 = "0.0.0.0:6521"
elif arg1 == "os1":
    IP1 = "127.0.0.1:5555"
    IP2 = "127.0.0.1:5555"
elif arg1 == "os2":
    IP1 = "127.0.0.1:5555"
    IP2 = "127.0.0.1:5556"
else:
    print(f"Illegal option \"{arg1}\". Expected one of cf1,cf2,os1,os2")

if "VM1_IP" in os.environ:
    IP1 = os.environ["VM1_IP"]

if "VM2_IP" in os.environ:
    IP2 = os.environ["VM2_IP"]

base_dir = Path("/data/local/tests/vendor/")

sub_path = base_dir / f"sdv_benchmark_subscriber_throughput"
pub_path = base_dir / f"sdv_benchmark_publisher_throughput"
sub_latency_path = base_dir / f"sdv_benchmark_subscriber_latency"
pub_latency_path = base_dir / f"sdv_benchmark_publisher_latency"
server_path = base_dir / f"sdv_benchmark_rpc_server"
client_path = base_dir / f"sdv_benchmark_rpc_client"

def cli_size(n: int) -> str:
    if n >= mb(1):
        return "mb" + str(n >> 20)
    elif n >= kb(1):
        return "kb" + str(n >> 10)
    else:
        return "b" + str(n)

if __name__ == "__main__":
    if IP1 != IP2:
        print(f"Running benchmarks on VM {IP1} and VM {IP2}")
    else:
        print(f"Running benchmarks on VM {IP1}")

    output_path.mkdir(exist_ok=True)

    options = sys.argv[2]
    enable_rpc = "r" in options
    enable_pubsub = "p" in options
    enable_latency = "l" in options
    enable_throughput = "t" in options

    # run Pub/Sub Throughput
    if enable_pubsub and enable_throughput:
        pub = subprocess.Popen(["adb", "-s", IP2, "shell", pub_path], stdout=subprocess.PIPE, universal_newlines=True)

        for expected_data_size in data_sizes:
            for line in pub.stdout:
                line = line.rstrip('\n')
                if line.startswith("ready"):
                    current_data_size = line.split(" ")[1]
                    if int(current_data_size) != expected_data_size:
                        print("Data size mismatch!")
                        exit(1)

                    with pubsub_throughput_file.open("a") as f:
                        sub = subprocess.check_call(["adb", "-s", IP1, "shell", sub_path, current_data_size], stdout=f)

        pub.terminate()

    # run RPC Throughput
    if enable_rpc and enable_throughput:
        server = subprocess.Popen(["adb", "-s", IP2, "shell", server_path])
        time.sleep(1.0)

        with rpc_throughput_file.open("w") as f:
            client = subprocess.check_call(["adb", "-s", IP1, "shell", client_path], stdout=f)

        server.terminate()

    # run Pub/Sub Latency
    if enable_pubsub and enable_latency:
        sub = subprocess.Popen(["adb", "-s", IP2, "shell", sub_latency_path])

        with pubsub_latency_file.open("w") as f:
            pub = subprocess.check_call(["adb", "-s", IP1, "shell", pub_latency_path], stdout=f)

        sub.terminate()

    # run RPC Latency
    if enable_rpc and enable_latency:
        server = subprocess.Popen(["adb", "-s", IP2, "shell", server_path])
        time.sleep(1.0)

        with rpc_latency_file.open("w") as f:
            client = subprocess.check_call(["adb", "-s", IP1, "shell", client_path, "--latency"], stdout=f)

        server.terminate()