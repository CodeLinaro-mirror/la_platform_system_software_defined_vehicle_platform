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

#include <gtest/gtest.h>
#include <sdv/status.h>

#include <sstream>

#include <sdv/status.hpp>

namespace sdv {

using sdv::SdvStatus;
using sdv::SdvStatusCode;

constexpr char kMessage[] = "Operation aborted";

TEST(SdvStatusTest, CreatesStatusWithoutMessage) {
    SdvStatus status = SdvStatus(SdvStatusCode::kAborted);
    EXPECT_FALSE(status.isOk());
    EXPECT_EQ(SdvStatusCode::kAborted, status.getStatusCode());
}

TEST(SdvStatusTest, CreatesStatusWithMessage) {
    SdvStatus status = SdvStatus(SdvStatusCode::kAborted, kMessage);
    EXPECT_FALSE(status.isOk());
    EXPECT_EQ(SdvStatusCode::kAborted, status.getStatusCode());
}

TEST(SdvStatusTest, CreatesDefaultUnknownStatus) {
    SdvStatus status;
    EXPECT_FALSE(status.isOk());
    EXPECT_EQ(SdvStatusCode::kUnknown, status.getStatusCode());
}

TEST(SdvStatusTest, CreateFromABICode) {
    SdvStatus status = SdvStatus(ASDV_STATUS_INVALID_ARGUMENT);
    EXPECT_FALSE(status.isOk());
    EXPECT_EQ(SdvStatusCode::kInvalidArgument, status.getStatusCode());
}

TEST(SdvStatusTest, CreateFromInvalidABICode) {
    SdvStatus status = SdvStatus(31337);
    EXPECT_FALSE(status.isOk());
    EXPECT_EQ(SdvStatusCode::kUnknown, status.getStatusCode());
}

TEST(SdvStatusTest, CreateFromABICodeCoversAllKnown) {
    for (sdv_status_t code = 0; code <= ASDV_STATUS_MAX; code++) {
        auto status = SdvStatus(code);
        ASSERT_EQ(static_cast<sdv_status_t>(status.getStatusCode()), code);
    }
}

TEST(SdvStatusTest, CopyConstructorReturnsCopiedStatus) {
    SdvStatus status1 = SdvStatus(SdvStatusCode::kAborted);
    SdvStatus status2 = SdvStatus(status1);
    EXPECT_EQ(status1.getStatusCode(), status2.getStatusCode());
}

TEST(SdvStatusTest, CopyAssignmentOperatorReturnsCopiedStatus) {
    SdvStatus status1 = SdvStatus(SdvStatusCode::kAborted);
    SdvStatus status2 = status1;
    EXPECT_EQ(status1.getStatusCode(), status2.getStatusCode());
}

TEST(SdvStatusTest, MoveConstructorReturnsMovedStatus) {
    SdvStatus status1 = SdvStatus(SdvStatusCode::kAborted, kMessage);
    SdvStatus status2(std::move(status1));
    EXPECT_EQ(SdvStatusCode::kUnknown, status1.getStatusCode());
    EXPECT_EQ(SdvStatusCode::kAborted, status2.getStatusCode());
}

TEST(SdvStatusTest, MoveAssignmentOperatorReturnsMovedStatus) {
    SdvStatus status1 = SdvStatus(SdvStatusCode::kAborted, kMessage);
    SdvStatus status2 = std::move(status1);
    EXPECT_EQ(SdvStatusCode::kUnknown, status1.getStatusCode());
    EXPECT_EQ(SdvStatusCode::kAborted, status2.getStatusCode());
}

TEST(SdvStatusTest, ConversionConstructorReturnsClonedStatus) {
    ASDV_Status* c_status = ASDV_Status_create(ASDV_STATUS_ABORTED, "error message");
    SdvStatus status(c_status);
    ASDV_Status_destroy(c_status);
    EXPECT_FALSE(status.isOk());
    EXPECT_EQ(SdvStatusCode::kAborted, status.getStatusCode());
}

TEST(SdvStatusTest, OStreamOperatorPrintsErrorCodeAndMessage) {
    const std::string message("this is a test");
    SdvStatus status = SdvStatus(SdvStatusCode::kAborted, message);
    std::ostringstream os;
    os << status;
    EXPECT_EQ("10: this is a test", os.str());
}

TEST(SdvStatusTest, ToStringPrintsErrorCodeAndMessage) {
    const std::string message("this is a test");
    SdvStatus status = SdvStatus(SdvStatusCode::kAborted, message);
    EXPECT_EQ("10: this is a test", status.toString());
}

}  // namespace sdv
