/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

// This include must be first to catch any missing includes inside
#include <libsdvrpc/libsdvrpc.h>

#define GTEST_C_TEST_COUNT 1
#include "gtest-c.h"

TEST(CApi, ThreadPoolSettings) {
    ASDV_setAutoThreadPool(false);
    ASDV_setAutoThreadPool(true);
    ASDV_setAutoThreadPool(false);
} TEST_END

int main() {
    GTEST_C_START_ALL();
    test_CApi_ThreadPoolSettings();
    GTEST_C_END_ALL();

    return 0;
}
