/*
 * Copyright (C) 2026 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#include "android-base/unique_fd.h"
#include "benchmark.h"

#include <android-base/file.h>
#include <android-base/logging.h>
#include <linux/in.h>
#include <linux/vm_sockets.h>
#include <netinet/in.h>

#include <stdio.h>
#include <stdlib.h>
#include <sys/endian.h>
#include <sys/socket.h>
#include <sys/types.h>
#include <unistd.h>

#include <chrono>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <span>
#include <string>
#include <vector>

#include <benchmark.pb.h>

namespace android::sdv::benchmarks::ethernet_vsock::server {
using namespace benchmark;

struct BenchmarkServerContext {
    std::ofstream of;
    std::vector<uint8_t> buffer;
    socklen_t client_addr_len;
    base::unique_fd listen_sock_fd;

    union {
        struct sockaddr_in client_addr_ipv4;
        struct sockaddr_vm client_addr_vsock;
    };
};

static void print_help() {
    auto exec_name = android::base::Basename(android::base::GetExecutablePath());

    printf("usage: %s [-v] [-o output_file] [-d duration] [-i iterations] [-r round_trip_count] "
           "[-w max_write_size_kb] port\n",
           exec_name.c_str());
    puts("\t-o <file>\tsets the output file (.csv) to which the benchmark appends the results.");
    puts("\t-v\t\twhen specified, vsock is used instead of ethernet");
    puts("\t-w <size>\tspecifies the maximum number of kb per call to write");
    puts("\t-r <count>\tswitches to the roundtrip benchmark and sets roundtrip count");
    puts("\t-i <count>\tspecifies the number of iterations");
    puts("\t-d <seconds>\tspecifies the number seconds for the throughput benchmark");
}

static inline std::ofstream benchmark_init(const char* output_file) {
    std::ofstream of(output_file, std::ios::app);
    if (!of.is_open()) {
        printf("Failed to open output file '%s'\n", output_file);
        exit(EXIT_FAILURE);
    }

    std::cout << "┌──────┬──────────────┬─────────┬────────────┬─────────┬──────────┬──────────┐\n";
    std::cout << "│ Iter │ Transf. (MB) │ Seconds │ TPS (MB/s) │ Payload │  Writes  │  Reads   │\n";
    std::cout << "├──────┼──────────────┼─────────┼────────────┼─────────┼──────────┼──────────┤\n";

    of << "Iteration,Transferred (mb),Time us,Throughput mb/s,Payload,Write Calls,Read Calls,\n";

    return of;
}

static inline void benchmark_save(std::ofstream& of, uint32_t iteration, uint64_t total_read,
                                  uint64_t delta_time_us, uint32_t payload, uint32_t write_calls,
                                  uint32_t read_calls) {
    double delta_seconds = ((double)delta_time_us / 1000000.0);
    double total_transfer = total_read / double(megabytes(1));
    double throughput = (total_transfer / delta_seconds);

    std::cout << std::format("│ {:4} │ {:12.3f} │ {:7.3f} │ {:10.3f} │ {:7} │ {:8} │ {:8} │\n",
                             iteration, total_transfer, delta_seconds, throughput, payload,
                             write_calls, read_calls);

    of << std::format("{},{},{},{},{},{},{},", iteration, total_transfer, delta_seconds, throughput,
                      payload, write_calls, read_calls)
       << std::endl;
}

/*
 * Roundtrip sequence:
 * - connection established
 * - server sends options to client
 * - client sends iteration info
 * - server sends ready
 * - client starts sending data for duation
 * - server reads data until roundtrips complete
 * - client sends info to server and closes
 */
static void roundtrip_benchmark(BenchmarkOptions options, BenchmarkServerContext& ctx,
                                base::unique_fd client_sock_fd) {
    int ret = 0;

    // Read iteration benchmark info
    uint32_t bmi_buffer_size;
    ret = read(client_sock_fd, &bmi_buffer_size, sizeof(bmi_buffer_size));
    if (ret == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    bmi_buffer_size = be32toh(bmi_buffer_size);
    std::string bmi_buffer;
    bmi_buffer.resize(bmi_buffer_size);
    ret = read(client_sock_fd, bmi_buffer.data(), bmi_buffer_size);
    if (ret == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    BenchmarkIterationInfo bmi;
    if (!bmi.ParseFromString(bmi_buffer)) {
        perror("ParseFromString()");
        exit(EXIT_FAILURE);
    }

    // Tell client that server is ready
    // data doesn't matter, client just expects a single byte of data
    char ready = 'd';
    ret = write(client_sock_fd, &ready, sizeof(ready));
    if (ret == -1) {
        perror("write()");
        return;
    }

    uint32_t data_size = bmi.data_size();
    uint32_t read_calls = 0;
    uint32_t write_calls = 0;

    for (uint32_t rtidx = 0; rtidx < options.round_trip_count(); ++rtidx) {
        ssize_t total_read = 0;
        while (total_read < data_size) {
            ssize_t readb = read(client_sock_fd, ctx.buffer.data(), ctx.buffer.size());
            total_read += readb;
            read_calls++;

            if (readb == -1) {
                perror("read()");
                exit(EXIT_FAILURE);
            }
        }

        uint32_t written = 0;
        while (written < data_size) {
            uint32_t left = data_size - written;
            uint32_t to_write = std::min(left, options.max_write_size());
            ret = write(client_sock_fd, ctx.buffer.data(), to_write);
            write_calls++;

            if (ret == -1) {
                perror("write()");
                exit(EXIT_FAILURE);
            }

            written += ret;
        }
    }

    // Read roundtrip benchmark info
    uint32_t brti_buffer_size;
    ret = read(client_sock_fd, &brti_buffer_size, sizeof(brti_buffer_size));
    if (ret == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    brti_buffer_size = be32toh(brti_buffer_size);
    std::string brti_buffer;
    brti_buffer.resize(brti_buffer_size);
    ret = read(client_sock_fd, brti_buffer.data(), brti_buffer_size);
    if (ret == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    BenchmarkRoundtripInfo brti;
    if (!brti.ParseFromString(brti_buffer)) {
        perror("ParseFromString()");
        exit(EXIT_FAILURE);
    }

    uint32_t total_read = data_size * options.round_trip_count();
    uint32_t total_write_calls = write_calls + brti.write_calls();
    uint32_t total_read_calls = read_calls + brti.write_calls();

    benchmark_save(ctx.of, bmi.iteration(), total_read, brti.delta_time_us(), bmi.data_size(),
                   total_write_calls, total_read_calls);
}

/*
 * Throughput sequence:
 * - connection established
 * - server sends options to client
 * - client responses with ThroughputInfo
 * - server sends ready
 * - client starts sending data for duration
 * - server reads data until client closes
 */
static void throughput_benchmark(BenchmarkOptions options, BenchmarkServerContext& ctx,
                                 base::unique_fd client_sock_fd) {
    int ret = 0;

    // Read iteration benchmark info
    uint32_t bmi_buffer_size;
    ret = read(client_sock_fd, &bmi_buffer_size, sizeof(bmi_buffer_size));
    if (ret == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    bmi_buffer_size = be32toh(bmi_buffer_size);
    std::string bmi_buffer;
    bmi_buffer.resize(bmi_buffer_size);
    ret = read(client_sock_fd, bmi_buffer.data(), bmi_buffer_size);
    if (ret == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    BenchmarkIterationInfo bmi;
    if (!bmi.ParseFromString(bmi_buffer)) {
        perror("ParseFromString()");
        exit(EXIT_FAILURE);
    }

    // Tell client that server is ready
    // data doesn't matter, client just expects a single byte of data
    char ready = 'd';
    ret = write(client_sock_fd, &ready, sizeof(ready));
    if (ret == -1) {
        perror("write()");
        exit(EXIT_FAILURE);
    }

    uint32_t read_calls = 0;
    auto start_time_stamp = std::chrono::steady_clock::now();

    /* Read data from client */
    ssize_t total_read = 0;
    ssize_t readb = 0;
    while ((readb = read(client_sock_fd, ctx.buffer.data(), ctx.buffer.size())) > 0) {
        total_read += readb;
        read_calls++;
    }

    auto end_time_stamp = std::chrono::steady_clock::now();
    uint64_t delta_time_us =
            std::chrono::duration_cast<std::chrono::microseconds>(end_time_stamp - start_time_stamp)
                    .count();

    if (readb == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    // Calculate write calls count
    // in theory, can be incorrect if the write call in the client doesn't send the expected number
    // of bytes. A warning is printed in the client if that happens. Communicating the actual number
    // of write calls from client to server would be unpleasent, as I use the closing of the
    // connection to mark the end of this benchmark.
    uint64_t effective_write_size = std::min(options.max_write_size(), bmi.data_size());
    uint64_t write_calls = total_read / effective_write_size;
    if ((total_read % effective_write_size) > 0) {
        write_calls++;
    }

    benchmark_save(ctx.of, bmi.iteration(), total_read, delta_time_us, bmi.data_size(), write_calls,
                   read_calls);
}

static void handle_client(BenchmarkOptions options, BenchmarkServerContext& ctx) {
    int ret = 0;

    while (1) {
        /* Do TCP handshake with client */
        base::unique_fd client_sock_fd;
        if (options.vsock()) {
            client_sock_fd = base::unique_fd(accept(ctx.listen_sock_fd,
                                                    (struct sockaddr*)&ctx.client_addr_vsock,
                                                    &ctx.client_addr_len));
        } else {
            client_sock_fd = base::unique_fd(accept(ctx.listen_sock_fd,
                                                    (struct sockaddr*)&ctx.client_addr_ipv4,
                                                    &ctx.client_addr_len));
        }

        if (client_sock_fd == -1) {
            perror("accept()");
            exit(EXIT_FAILURE);
        }

        // Write options to client
        std::string options_buffer;
        options.SerializeToString(&options_buffer);

        uint32_t options_buffer_size = htobe32(options_buffer.size());

        ret = write(client_sock_fd, &options_buffer_size, sizeof(options_buffer_size));
        if (ret == -1) {
            perror("write()");
            exit(EXIT_FAILURE);
        }

        ret = write(client_sock_fd, options_buffer.data(), options_buffer.size());
        if (ret == -1) {
            perror("write()");
            exit(EXIT_FAILURE);
        }

        if (options.round_trip()) {
            uint32_t max_data_size = *std::max_element(std::begin(g_roundtrip_data_sizes),
                                                       std::end(g_roundtrip_data_sizes));
            ctx.buffer.resize(std::max(options.max_write_size(), max_data_size));

            roundtrip_benchmark(options, ctx, std::move(client_sock_fd));
        } else {
            uint32_t max_data_size = *std::max_element(std::begin(g_throughput_write_sizes),
                                                       std::end(g_throughput_write_sizes));
            ctx.buffer.resize(std::max(options.max_write_size(), max_data_size));

            throughput_benchmark(options, ctx, std::move(client_sock_fd));
        }
    }
}

}  // namespace android::sdv::benchmarks::ethernet_vsock::server

int main(int argc, char** argv) {
    using namespace android::sdv::benchmarks::ethernet_vsock::server;
    using namespace android;

    // Configuration and options
    BenchmarkOptions options;
    options.set_vsock(false);
    options.set_round_trip(false);

    const char* output_file = "/data/local/tmp/benchmark_out_default.csv";
    const char* write_size_str = "4";
    const char* round_trip_str = "100";
    const char* iterations_str = "10";
    const char* duration_str = "5";

    int c;
    while ((c = getopt(argc, argv, "vhr:o:w:i:d:")) != -1) {
        switch (c) {
            case 'v': {
                options.set_vsock(true);
            } break;
            case 'h': {
                print_help();
                return EXIT_SUCCESS;
            };
            case 'r': {
                options.set_round_trip(true);
                round_trip_str = optarg;
            } break;
            case 'o': {
                output_file = optarg;
            } break;
            case 'w': {
                write_size_str = optarg;
            } break;
            case 'i': {
                iterations_str = optarg;
            } break;
            case 'd': {
                duration_str = optarg;
            } break;
            case '?': {
                print_help();
                return EXIT_FAILURE;
            };
            default: {
            } break;
        }
    }

    if (argc - optind < 1) {
        printf("Missing port argument\n");
        print_help();
        return EXIT_FAILURE;
    }

    uint32_t port = try_u32_from_cstr(argv[optind], "port");

    // duration in seconds
    options.set_duration(try_u32_from_cstr(duration_str, "duration"));
    options.set_max_write_size(kilobytes(try_u32_from_cstr(write_size_str, "write size")));
    options.set_round_trip_count(try_u32_from_cstr(round_trip_str, "roundtrip count"));
    options.set_iterations(try_u32_from_cstr(iterations_str, "iteration count"));

    if (options.iterations() == 0) {
        printf("Iterations argument must be at least 1\n");
        return EXIT_FAILURE;
    }

    printf("Config\n");
    printf("\tPort: %u\n", port);
    printf("\tOutput: %s\n", output_file);
    printf("\tNo. Iterations: %u\n", options.iterations());
    printf("\tMax Write Size: %u bytes\n", options.max_write_size());
    printf("\tVSock enabled: %s\n", options.vsock() ? "true" : "false");
    if (options.round_trip()) {
        printf("\tRound trips: %u\n", options.round_trip_count());
    } else {
        printf("\tDuration: %us\n", options.duration());
    }
    puts("\n");

    // Setup server
    base::unique_fd listen_sock_fd, client_sock_fd;
    struct sockaddr_in server_addr_ipv4, client_addr_ipv4;
    struct sockaddr_vm server_addr_vsock, client_addr_vsock;
    int ret, flag;

    if (options.vsock()) {
        listen_sock_fd = base::unique_fd(socket(AF_VSOCK, SOCK_STREAM, 0));
    } else {
        listen_sock_fd = base::unique_fd(socket(AF_INET, SOCK_STREAM, IPPROTO_TCP));
    }
    if (!listen_sock_fd.ok()) {
        perror("socket()");
        return EXIT_FAILURE;
    }

    /* Set socket to reuse address */
    flag = 1;
    ret = setsockopt(listen_sock_fd, SOL_SOCKET, SO_REUSEADDR, &flag, sizeof(flag));
    if (ret == -1) {
        perror("setsockopt()");
        return EXIT_FAILURE;
    }

    if (options.vsock()) {
        server_addr_vsock = (struct sockaddr_vm){.svm_family = AF_VSOCK,
                                                 .svm_port = port,
                                                 .svm_cid = VMADDR_CID_ANY};
    } else {
        server_addr_ipv4.sin_family = AF_INET;
        server_addr_ipv4.sin_addr.s_addr = INADDR_ANY;  // 0.0.0.0
        server_addr_ipv4.sin_port = htons(port);
    }

    /* Bind address and socket together */
    if (options.vsock()) {
        ret = bind(listen_sock_fd, (struct sockaddr*)&server_addr_vsock, sizeof(server_addr_vsock));
    } else {
        ret = bind(listen_sock_fd, (struct sockaddr*)&server_addr_ipv4, sizeof(server_addr_ipv4));
    }
    if (ret == -1) {
        perror("bind()");
        return EXIT_FAILURE;
    }

    /* Create listening queue (client requests) */
    ret = listen(listen_sock_fd, 1);
    if (ret == -1) {
        perror("listen()");
        return EXIT_FAILURE;
    }

    // Handle clients
    BenchmarkServerContext ctx;
    ctx.listen_sock_fd = std::move(listen_sock_fd);

    // Setup benchmark
    ctx.of = benchmark_init(output_file);

    if (options.vsock()) {
        ctx.client_addr_vsock = client_addr_vsock;
        ctx.client_addr_len = sizeof(client_addr_vsock);
    } else {
        ctx.client_addr_ipv4 = client_addr_ipv4;
        ctx.client_addr_len = sizeof(client_addr_ipv4);
    }

    handle_client(options, ctx);

    return EXIT_SUCCESS;
}
