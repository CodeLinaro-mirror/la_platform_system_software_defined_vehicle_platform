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

# SDV MultiVD IPv4 and VSock communication benchmarks

## Build

```bash
  cd path/to/android-repo
  source build/envsetup.sh
  lunch sdv_core_cf-userdebug
  m sdv_benchmark_ethernet_vsock_server sdv_benchmark_ethernet_vsock_client
```

There are two executables *sdv_benchmark_ethernet_vsock_server* and
*sdv_benchmark_ethernet_vsock_client*. There are several optional command line
options to configure the benchmark.

On the server side, you can specify

* `-o <file>` – sets the output file (.csv) to which the benchmark appends the
    results. The benchmark adds a header for each run, so that there is a split
    between runs. CSV can then, for example, be imported into Google Sheets or
    using Python Pandas.
* `-v` – when specified, vsock is used instead of ethernet
* `-w <write-size>` – specifies the maximum number of kilobytes per call to
    the system call write.
* `-r <roundtrip count>` – number of roundtrips per iteration
* `-i <iterations>` – specifies the number of iterations
* `-d <duration>` – specifies the number of seconds for each iteration in the
    throughput benchmark

On the client side, you can specify

* `-v` – when specified, vsock is used instead of ethernet

Mandatory command line arguments (positional after optional arguments)

```
Client vsock: client-id port
Client ipv4:  ip-address port
Server: port
```

## Run the benchmarks

After building, push the binaries and libraries to the device as follows:

```bash
adb -s 0.0.0.0:6520 push $OUT/apex/com.android.sdv.sample.benchmarks.ethernet_vsock/bin/sdv_benchmark_ethernet_vsock_server /data/local/tmp
adb -s 0.0.0.0:6521 push $OUT/apex/com.android.sdv.sample.benchmarks.ethernet_vsock/bin/sdv_benchmark_ethernet_vsock_client /data/local/tmp

# Push protobuf library (you might need to change the version or build target in the path)

adb -s 0.0.0.0:6520 push $T/out/soong/.intermediates/external/protobuf/libprotobuf-cpp-lite/android_product_x86_64_silvermont_shared_apex10000/libprotobuf-cpp-lite-6.33.5.so /data/local/tmp
adb -s 0.0.0.0:6521 push $T/out/soong/.intermediates/external/protobuf/libprotobuf-cpp-lite/android_product_x86_64_silvermont_shared_apex10000/libprotobuf-cpp-lite-6.33.5.so /data/local/tmp
```

Lastly, you need to set the *LD_LIBRARY_PATH* environment variable to the path
you just pushed the library to (*/data/local/tmp*). In each adb shell you would
like to execute the binaries in, run: `export LD_LIBRARY_PATH=/data/local/tmp`

Now you can run the binaries from the path you pushed the binaries to.

## Examples

The following examples assume running the server and client on two different
Cuttlefish instances.

If you want to run them on Osprey or on the same instance, you have to adjust
the IP address argument for starting the client.

**Example 1 (Throughput, Ethernet, 2 iterations per data size with a duration of
3 seconds)**

```bash
./sdv_benchmark_ethernet_vsock_server -w 64 -i 2 -d 3 1234
./sdv_benchmark_ethernet_vsock_client 192.168.98.3 1234
```

**Example 2 (100 Roundtrips, vsock, 20 iterations)**

```bash
./sdv_benchmark_ethernet_vsock_server -v -w 4 -r 100 -i 20 1234
./sdv_benchmark_ethernet_vsock_client -v 3 1234
```
