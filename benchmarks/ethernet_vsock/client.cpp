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
#include <arpa/inet.h>
#include <linux/vm_sockets.h>
#include <netinet/in.h>

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <netdb.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>

#include <algorithm>
#include <chrono>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <numeric>
#include <span>
#include <thread>
#include <vector>

#include <benchmark.pb.h>

namespace android::sdv::benchmarks::ethernet_vsock::client {
using namespace benchmark;

static void print_help() {
    auto exec_name = android::base::Basename(android::base::GetExecutablePath());

    printf("usage: %s [-v] ip_address/context_id port\n", exec_name.c_str());
    puts("\t-v\twhen specified, vsock is used instead of ethernet");
}

// see function with same name in server.cpp for overview of
// the communication sequence for the throughput benchmark
// the options exchange happens before this function is called
static void roundtrip_benchmark(BenchmarkOptions options, base::unique_fd sock_fd,
                                std::vector<uint8_t>& buffer, BenchmarkIterationInfo bmi) {
    int ret = 0;

    // Send iteration info
    std::string bmi_buffer;
    bmi.SerializeToString(&bmi_buffer);
    uint32_t bmi_buffer_size = htobe32(bmi_buffer.size());

    ret = write(sock_fd, &bmi_buffer_size, sizeof(bmi_buffer_size));
    if (ret == -1) {
        perror("write()");
        exit(EXIT_FAILURE);
    }

    ret = write(sock_fd, bmi_buffer.data(), bmi_buffer.size());
    if (ret == -1) {
        perror("write()");
        exit(EXIT_FAILURE);
    }

    /* wait for ready from server */
    char ready;
    ret = read(sock_fd, &ready, sizeof(ready));
    if (ret == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    uint32_t read_calls = 0;
    uint32_t write_calls = 0;

    auto start_time_stamp = std::chrono::steady_clock::now();

    // Send and receive data for each round trip
    for (uint32_t rtidx = 0; rtidx < options.round_trip_count(); ++rtidx) {
        uint32_t written = 0;
        while (written < bmi.data_size()) {
            uint32_t left = bmi.data_size() - written;
            uint32_t to_write = std::min(left, options.max_write_size());
            ret = write(sock_fd, buffer.data(), to_write);

            if (ret == -1) {
                perror("write()");
                exit(EXIT_FAILURE);
            }

            written += ret;
            write_calls++;
        }

        uint32_t total_read = 0;
        while (total_read < bmi.data_size()) {
            ssize_t readb = read(sock_fd, buffer.data(), buffer.size());
            total_read += readb;
            read_calls++;

            if (readb == -1) {
                perror("read()");
                exit(EXIT_FAILURE);
            }
        }
    }

    auto end_time_stamp = std::chrono::steady_clock::now();
    uint64_t delta_time_us =
            std::chrono::duration_cast<std::chrono::microseconds>(end_time_stamp - start_time_stamp)
                    .count();

    BenchmarkRoundtripInfo brti;
    brti.set_delta_time_us(delta_time_us);
    brti.set_write_calls(write_calls);
    brti.set_read_calls(read_calls);

    // Send calls to read and write to server
    std::string brti_buffer;
    brti.SerializeToString(&brti_buffer);
    uint32_t brti_buffer_size = htobe32(brti_buffer.size());
    ret = write(sock_fd, &brti_buffer_size, sizeof(brti_buffer_size));
    if (ret == -1) {
        perror("write()");
        exit(EXIT_FAILURE);
    }

    ret = write(sock_fd, brti_buffer.data(), brti_buffer.size());
    if (ret == -1) {
        perror("write()");
        exit(EXIT_FAILURE);
    }
}

// see function with same name in server.cpp for overview of
// the communication sequence for the throughput benchmark
// the options exchange happens before this function is called
static void throughput_benchmark(BenchmarkOptions options, base::unique_fd sock_fd,
                                 std::vector<uint8_t>& buffer, BenchmarkIterationInfo bmi) {
    int ret = 0;

    // Send iteration info
    std::string bmi_buffer;
    bmi.SerializeToString(&bmi_buffer);
    uint32_t bmi_buffer_size = htobe32(bmi_buffer.size());
    ret = write(sock_fd, &bmi_buffer_size, sizeof(bmi_buffer_size));
    if (ret == -1) {
        perror("write()");
        exit(EXIT_FAILURE);
    }

    ret = write(sock_fd, bmi_buffer.data(), bmi_buffer.size());
    if (ret == -1) {
        perror("write()");
        exit(EXIT_FAILURE);
    }

    /* wait for ready from server */
    char ready;
    ret = read(sock_fd, &ready, sizeof(ready));
    if (ret == -1) {
        perror("read()");
        exit(EXIT_FAILURE);
    }

    auto start_time_stamp = std::chrono::steady_clock::now();

    while (std::chrono::duration_cast<std::chrono::seconds>(std::chrono::steady_clock::now() -
                                                            start_time_stamp)
                   .count() < options.duration()) {
        uint32_t written = 0;
        while (written < bmi.data_size()) {
            uint32_t left = bmi.data_size() - written;
            uint32_t to_write = std::min(left, options.max_write_size());
            ret = write(sock_fd, buffer.data(), to_write);

            if (ret != int32_t(to_write)) {
                printf("Warning: write() didn't write the expected number of bytes - no. of write "
                       "calls may be incorrect\n");
            }

            if (ret == -1) {
                perror("write()");
                exit(EXIT_FAILURE);
            }

            written += ret;
        }
    }
}
}  // namespace android::sdv::benchmarks::ethernet_vsock::client

int main(int argc, char** argv) {
    using namespace android::sdv::benchmarks::ethernet_vsock::client;
    using namespace android;

    // Configuration
    bool vsock = false;

    int c;
    while ((c = getopt(argc, argv, "vh")) != -1) {
        switch (c) {
            case 'v': {
                vsock = true;
            } break;
            case 'h': {
                print_help();
                return EXIT_SUCCESS;
            } break;
            case '?': {
                print_help();
                return EXIT_FAILURE;
            };
            default: {
                break;
            }
        }
    }

    if (argc - optind < 2) {
        if (vsock) {
            printf("Please provide context id and port of server\n");
        } else {
            printf("Please provide IPv4 address and port of server\n");
        }
        print_help();
        return EXIT_FAILURE;
    }

    char* ip_address = argv[optind];
    char* context_id = ip_address;  // in case of vsock
    uint32_t port = try_u32_from_cstr(argv[optind + 1], "port");

    // Establish connection
    struct sockaddr_in server_addr_ipv4;
    struct sockaddr_vm server_addr_vsock;
    int ret;

    if (vsock) {
        server_addr_vsock = (struct sockaddr_vm){
                .svm_family = AF_VSOCK,
                .svm_port = port,
                .svm_cid = try_u32_from_cstr(context_id, "context_id"),
                .svm_flags = VMADDR_FLAG_TO_HOST,
        };
    } else {
        server_addr_ipv4.sin_family = AF_INET;
        server_addr_ipv4.sin_addr.s_addr = inet_addr(ip_address);
        server_addr_ipv4.sin_port = htons(port);  // Any local port will do
    }

    struct sockaddr* server_addr;
    socklen_t server_addr_len;
    if (vsock) {
        server_addr = (struct sockaddr*)&server_addr_vsock;
        server_addr_len = sizeof(server_addr_vsock);
    } else {
        server_addr = (struct sockaddr*)&server_addr_ipv4;
        server_addr_len = sizeof(server_addr_ipv4);
    }

    // assumes at least one data size and one iteration
    // iterations cannot be 0, checked in server.cpp
    // data size count must be greater than 0, asserted in benchmark.h
    uint32_t total_ds = 1;
    for (uint32_t ds_it = 0; ds_it < total_ds; ++ds_it) {
        uint32_t total_it = 1;

        for (uint32_t done_it = 0; done_it < total_it; ++done_it) {
            // Sleep for 100ms to void bug on Osprey using vsock,
            // where transmitting of data stops
            std::this_thread::sleep_for(std::chrono::milliseconds(100));

            /* Create socket for communication with server */
            base::unique_fd sock_fd;
            if (vsock) {
                sock_fd = base::unique_fd(socket(AF_VSOCK, SOCK_STREAM, 0));
            } else {
                sock_fd = base::unique_fd(socket(AF_INET, SOCK_STREAM, IPPROTO_TCP));
            }

            if (sock_fd == -1) {
                perror("socket()");
                return EXIT_FAILURE;
            }

            ret = connect(sock_fd, server_addr, server_addr_len);
            if (ret == -1) {
                perror("connect()");
                return EXIT_FAILURE;
            }

            // Read benchmark options
            uint32_t options_buffer_size;
            ret = read(sock_fd, &options_buffer_size, sizeof(options_buffer_size));
            if (ret == -1) {
                perror("read()");
                exit(EXIT_FAILURE);
            }

            options_buffer_size = be32toh(options_buffer_size);

            std::string options_buffer;
            options_buffer.resize(options_buffer_size, ' ');
            ret = read(sock_fd, options_buffer.data(), options_buffer_size);
            if (ret == -1) {
                perror("read()");
                exit(EXIT_FAILURE);
            }

            BenchmarkOptions options;
            if (!options.ParseFromString(options_buffer)) {
                perror("ParseFromString()");
                exit(EXIT_FAILURE);
            }

            if (options.round_trip()) {
                uint32_t max_data_size = *std::max_element(std::begin(g_roundtrip_data_sizes),
                                                           std::end(g_roundtrip_data_sizes));
                std::vector<uint8_t> buffer(std::max(options.max_write_size(), max_data_size));
                std::iota(buffer.begin(), buffer.end(), 0);

                BenchmarkIterationInfo bmi;
                bmi.set_iteration(done_it);
                bmi.set_data_size((uint32_t)g_roundtrip_data_sizes[ds_it]);

                roundtrip_benchmark(options, std::move(sock_fd), buffer, bmi);

                total_ds = g_roundtrip_data_sizes.size();
            } else {
                uint32_t max_data_size = *std::max_element(std::begin(g_throughput_write_sizes),
                                                           std::end(g_throughput_write_sizes));
                std::vector<uint8_t> buffer(std::max(options.max_write_size(), max_data_size));
                std::iota(buffer.begin(), buffer.end(), 0);

                BenchmarkIterationInfo bmi;
                bmi.set_iteration(done_it);
                bmi.set_data_size((uint32_t)g_throughput_write_sizes[ds_it]);

                throughput_benchmark(options, std::move(sock_fd), buffer, bmi);

                total_ds = g_throughput_write_sizes.size();
            }

            total_it = options.iterations();
        }
    }

    return EXIT_SUCCESS;
}
