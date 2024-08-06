// Copyright 2024 Google LLC

#pragma once

#include <android-base/parseint.h>
#include <arpa/inet.h>

#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/time.h>

#include <array>
#include <chrono>
#include <cstdint>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <vector>

namespace {

uint32_t try_u32_from_cstr(const char* s, const char* err_parameter) {
    uint32_t number;
    bool success = android::base::ParseUint<uint32_t>(s, &number);

    if (!success) {
        printf("Failed to convert %s argument to an int\n", err_parameter);
        exit(EXIT_FAILURE);
    }

    return number;
}

constexpr uint64_t kilobytes(uint64_t b) {
    return b << 10;
}

constexpr uint64_t megabytes(uint64_t b) {
    return b << 20;
}

constexpr uint64_t gigabytes(uint64_t b) {
    return b << 30;
}
}  // namespace

// benchmark.h is only included once
// defining them here makes it really easy to change them and
// makes the implementation easier
const std::array g_throughput_write_sizes{128UL,        256UL,         512UL,
                                          kilobytes(1), kilobytes(2),  kilobytes(4),
                                          kilobytes(8), kilobytes(16), kilobytes(32)};
const std::array g_roundtrip_data_sizes{128UL,         256UL,        512UL,        kilobytes(1),
                                        kilobytes(2),  kilobytes(4), kilobytes(8), kilobytes(16),
                                        kilobytes(32), kilobytes(64)};

static_assert(g_roundtrip_data_sizes.size() > 0 && g_throughput_write_sizes.size() > 0);