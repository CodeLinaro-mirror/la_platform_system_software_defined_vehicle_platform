/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

/* A simple library to produce GTest-like output for plain-C tests. */

#pragma once

#include <stdio.h>

#ifndef GTEST_C_TEST_COUNT
#error "Please define GTEST_C_TEST_COUNT"
#endif

#define GTEST_C_START "[==========] Running %u tests from 1 test case.\n"
#define GTEST_C_END "[==========] Done running all tests.\n"
#define GTEST_C_CASE_START "[ RUN      ] %s.%s\n"
#define GTEST_C_CASE_OK "[       OK ] %s.%s\n"
#define GTEST_C_CASE_FAILED "[  FAILED  ] %s.%s\n"

#define TEST(test_suite, test_name) \
    void test_##test_suite##_##test_name() { \
        const char gtest_c_test_suite[] = #test_suite; \
        const char gtest_c_test_name[] = #test_name; \
        printf(GTEST_C_CASE_START, gtest_c_test_suite, gtest_c_test_name);

#define TEST_END \
        printf(GTEST_C_CASE_OK, gtest_c_test_suite, gtest_c_test_name); \
    }

#define TEST_FAILED { \
    printf(GTEST_C_CASE_FAILED, gtest_c_test_suite, gtest_c_test_name); \
    return; \
}

#define GTEST_C_START_ALL() printf(GTEST_C_START, GTEST_C_TEST_COUNT);
#define GTEST_C_END_ALL() printf(GTEST_C_END);
