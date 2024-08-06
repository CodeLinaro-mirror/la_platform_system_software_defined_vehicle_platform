<!-- Copyright 2024 Google LLC -->

# SDV MultiVD IPv4 and VSock communication benchmarks

## Build

```bash
  cd path/to/android-repo
  source build/envsetup.sh
  lunch sdv_core_cf-userdebug
  m
```

There are two executables *sdv_benchmark_ethernet_vsock_server* and
*sdv_benchmark_ethernet_vsock_client*. There are several optional command line
options to configure the benchmark.

On the server side, you can specify

*   `-o <file>` – sets the output file (.csv) to which the benchmark appends the
    results. The benchmark adds a header for each run, so that there is a split
    between runs. CSV can then, for example, be imported into Google Sheets or
    using Python Pandas.
*   `-v` – when specified, vsock is used instead of ethernet
*   `-w <write-size>` – specifies the maximum number of kilobytes per call to
    the system call write.
*   `-r <roundtrip count>` – number of roundtrips per iteration Additional
    client side options
*   `-i <iterations>` – specifies the number of iterations
*   `-d <duration>` – specifies the number of seconds for each iteration in the
    throughput benchmark

On the client sode, you can specify

*   `-v` – when specified, vsock is used instead of ethernet

Mandatory command line arguments (positional after optional arguments)

```
Client vsock: client-id   port
Client ipv4:  ip-address  port
Server:       port
```

**Example 1 (Throughput, Ethernet, 10 iterations)**
`./sdv_benchmark_ethernet_vsock_server -w 64 -i 10 1234
./sdv_benchmark_ethernet_vsock_client 192.168.101.3 1234`

**Example 2 (100 Roundtrips, vsock, 20 iterations)**
`./sdv_benchmark_ethernet_vsock_server -v -w 4 -r 100 -i 20 1234
./sdv_benchmark_ethernet_vsock_client -v 3 1234`
