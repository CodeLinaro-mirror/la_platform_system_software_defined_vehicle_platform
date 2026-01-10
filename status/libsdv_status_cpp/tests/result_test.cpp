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

#include <android-base/expected.h>
#include <gtest/gtest.h>

#include <memory>

#include <sdv/status.hpp>

namespace sdv {

using sdv::SdvResult;
using sdv::SdvStatus;
using sdv::SdvStatusCode;

static std::vector<uint8_t> kData = {1, 2, 3, 4};
constexpr char kMessage[] = "Operation aborted";

TEST(SdvResultTest, CreatesResultWithValue) {
    SdvResult<std::vector<uint8_t>> result(kData);
    EXPECT_TRUE(result);
    EXPECT_EQ(kData, result.value());
}

TEST(SdvResultTest, CreateResultWithMovedValue) {
    std::unique_ptr<int> ptr{std::make_unique<int>(1)};
    SdvResult<std::unique_ptr<int>> result(std::move(ptr));
    EXPECT_TRUE(result);
    EXPECT_EQ(1, *result.value());
}

TEST(SdvResultTest, CreatesResultWithStatus) {
    SdvResult<int> result{android::base::unexpect, SdvStatus(SdvStatusCode::kAborted, kMessage)};
    EXPECT_FALSE(result);
    EXPECT_EQ(SdvStatusCode::kAborted, result.error().getStatusCode());
}

TEST(SdvResultTest, CreateResultWithMovedStatus) {
    SdvStatus status{SdvStatusCode::kAborted, kMessage};
    SdvResult<std::vector<uint8_t>> result(android::base::unexpect, std::move(status));
    EXPECT_FALSE(result);
    EXPECT_EQ(SdvStatusCode::kAborted, result.error().getStatusCode());
}

TEST(SdvResultTest, CreatesResultWithStatusForTypeWithoutDefaultCtor) {
    class Foo {
        Foo() = delete;
    };
    SdvResult<Foo> result = android::base::unexpected(SdvStatus(SdvStatusCode::kAborted, kMessage));
    EXPECT_FALSE(result);
    EXPECT_EQ(SdvStatusCode::kAborted, result.error().getStatusCode());
}

TEST(SdvResultTest, CopyConstructorReturnsCopiedResult) {
    SdvResult<std::vector<uint8_t>> result1(kData);
    auto result2(result1);

    EXPECT_TRUE(result1);
    EXPECT_TRUE(result2);

    EXPECT_EQ(result1.value(), result2.value());
}

TEST(SdvResultTest, CopyAssignmentOperatorReturnsCopiedResult) {
    SdvResult<std::vector<uint8_t>> result1(kData);
    auto result2 = result1;

    EXPECT_TRUE(result1);
    EXPECT_TRUE(result2);

    EXPECT_EQ(result1.value(), result2.value());
}

TEST(SdvStatusTest, MoveConstructorReturnsMovedResult) {
    SdvResult<std::string> result1{android::base::unexpect,
                                   SdvStatus(SdvStatusCode::kAborted, kMessage)};
    auto result2(std::move(result1));

    EXPECT_TRUE(!result1);
    EXPECT_TRUE(!result2);

    EXPECT_EQ(SdvStatusCode::kUnknown, result1.error().getStatusCode());
    EXPECT_EQ(SdvStatusCode::kAborted, result2.error().getStatusCode());
}

TEST(SdvResultTest, MoveAssignmentOperatorReturnsMovedResult) {
    SdvResult<std::string> result1{android::base::unexpect,
                                   SdvStatus(SdvStatusCode::kAborted, kMessage)};
    auto result2 = std::move(result1);

    EXPECT_TRUE(!result1);
    EXPECT_TRUE(!result2);

    EXPECT_EQ(SdvStatusCode::kUnknown, result1.error().getStatusCode());
    EXPECT_EQ(SdvStatusCode::kAborted, result2.error().getStatusCode());
}

}  // namespace sdv
