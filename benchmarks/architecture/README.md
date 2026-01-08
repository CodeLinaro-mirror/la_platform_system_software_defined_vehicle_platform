<!--
  Copyright (C) 2026 The Android Open Source Project

  Licensed under the Apache License, Version 2.0 (the "License");
  you may not use this file except in compliance with the License.
  You may obtain a copy of the License at

      http://www.apache.org/licenses/LICENSE-2.0

  Unless required by applicable law or agreed to in writing, software
  distributed under the License is distributed on an "AS IS" BASIS,
  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
  See the License for the specific language governing permissions and
  limitations under the License.
-->

# SDV RPC and Pub/Sub Benchmarks

## Build

1.  Start cuttlefish or osprey instance(s)
2.  Ensure adb connection and adb running as root
3.  Configure data sizes and file locations in config.py. By default, output is
    written to a "results" directory, and data sizes are all powers of 2 from
    128 bytes to 1MB.

By default, the following scripts expect the Cuttlefish instance to be running
on 0.0.0.0:6520 (0.0.0.0:6521 for the second one in the cross-vm case). \
And for Osprey the first VM is expected to be 127.0.0.1:5555 (127.0.0.1:5556 for
the second one in the cross-vm case). \
You can set the environment variables $VM1_IP and $VM2_IP to manually set the ip
addresses and the following scripts will use those instead.

```bash
  ./build_all <args>
```

Run ./build_all without arguments to get description of arguments. You might
need to compile the vsidl_code_generator first with

```bash
  m vsidl_code_generator
```

## Run

```bash
  python3 ./supervisor <args> prefix=test
```

Run ./supervisor without arguments to get description of arguments \
The prefix is prepended to the output file names.

To generate graphs from the output csv files, run

```bash
  python3 ./visualize prefix=test
```

## Folder structure

-   **catalog** - protobuf and vsidl files generated from templates
-   **generated** - generated code from vsidl
-   **src**
    -   **pubsub_latency** contains the pubsub latency benchmark code, generated
        from the templates
    -   **pubsub_throughput** contains the pubsub throughput benchmark code,
        generated from the templates
    -   **rpc** - contains the rpc latency and throughput benchmark code
    -   **usage** - tool to record cpu and memory usage of a program. It outputs
        a history in csv format that can be easily plotted and a summary
        containing some statistical values.
-   **templates** - contains the templates for the generation with the specified
    data sizes

## Overview of the benchmarks

-   The RPC benchmark uses the protobuf definitions in
    *catalog/benchmark_rpc.proto*. The client simply sends a request which
    contains information about how much data it wants in the response, and the
    server upon receiving that request, sends the response with the according
    data size.
-   The Pub/Sub throughput benchmark uses the BenchmarkPublisher and
    BenchmarkSubscriber service bundles, which are publishing/subscribing to
    topic *ONE* of each message representing a different message size.
-   The Pub/Sub latency benchmark uses the BenchmarkPublisherLatency and
    BenchmarkSubscriberLatency service bundles. Both service bundles publish and
    subscribe to all messages. The Publisher publishes topic *ONE*, which the
    Subscriber subscribes to, as with the throughput benchmark. But to
    accomplish the roundtrip and to measure latency, the Subscriber publishes
    the message back through topic *TWO*, which the Publisher subscribes to.

## Change data sizes

To change the tested data sizes you need to change the *config.py* file and the
constant in *src/rpc/client.rs*
