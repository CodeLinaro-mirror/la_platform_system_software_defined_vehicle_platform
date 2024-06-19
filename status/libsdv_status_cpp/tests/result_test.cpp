/*
 * Copyright 2024 Google LLC
 */

#include <gtest/gtest.h>

#include <memory>

#include <sdv/result.hpp>
#include <sdv/status.hpp>

namespace sdv {

using sdv::SdvResult;
using sdv::SdvStatus;
using sdv::SdvStatusCode;

static std::vector<uint8_t> kData = {1, 2, 3, 4};
constexpr char kMessage[] = "Operation aborted";

TEST(SdvResultTest, CreatesResultWithValue) {
    SdvResult<std::vector<uint8_t>> result(kData);
    EXPECT_TRUE(result.isOk());
    EXPECT_EQ(kData, result.getValue());
}

TEST(SdvResultTest, CreateResultWithMovedValue) {
    std::unique_ptr<int> ptr{std::make_unique<int>(1)};
    SdvResult<std::unique_ptr<int>> result(std::move(ptr));
    EXPECT_TRUE(result.isOk());
    EXPECT_EQ(1, *result.getValue());
}

TEST(SdvResultTest, CreatesResultWithStatus) {
    SdvResult<int> result = SdvStatus(SdvStatusCode::kAborted, kMessage);
    EXPECT_FALSE(result.isOk());
    EXPECT_EQ(SdvStatusCode::kAborted, result.getStatus().getStatusCode());
}

TEST(SdvResultTest, CreateResultWithMovedStatus) {
    SdvStatus status{SdvStatusCode::kAborted, kMessage};
    SdvResult<std::vector<uint8_t>> result(std::move(status));
    EXPECT_FALSE(result.isOk());
    EXPECT_EQ(SdvStatusCode::kAborted, result.getStatus().getStatusCode());
}

TEST(SdvResultTest, CreatesResultWithStatusForTypeWithoutDefaultCtor) {
    class Foo {
        Foo() = delete;
    };
    SdvResult<Foo> result = SdvStatus(SdvStatusCode::kAborted, kMessage);
    EXPECT_FALSE(result.isOk());
    EXPECT_EQ(SdvStatusCode::kAborted, result.getStatus().getStatusCode());
}

TEST(SdvResultTest, CopyConstructorReturnsCopiedResult) {
    SdvResult<std::vector<uint8_t>> result1(kData);
    auto result2(result1);

    EXPECT_TRUE(result1.isOk());
    EXPECT_TRUE(result2.isOk());

    EXPECT_EQ(result1.getValue(), result2.getValue());
}

TEST(SdvResultTest, CopyAssignmentOperatorReturnsCopiedResult) {
    SdvResult<std::vector<uint8_t>> result1(kData);
    auto result2 = result1;

    EXPECT_TRUE(result1.isOk());
    EXPECT_TRUE(result2.isOk());

    EXPECT_EQ(result1.getValue(), result2.getValue());
}

TEST(SdvStatusTest, MoveConstructorReturnsMovedResult) {
    SdvResult<std::string> result1(SdvStatus(SdvStatusCode::kAborted, kMessage));
    auto result2(std::move(result1));

    EXPECT_TRUE(!result1.isOk());
    EXPECT_TRUE(!result2.isOk());

    EXPECT_EQ(SdvStatusCode::kUnknown, result1.getStatus().getStatusCode());
    EXPECT_EQ(SdvStatusCode::kAborted, result2.getStatus().getStatusCode());
}

TEST(SdvResultTest, MoveAssignmentOperatorReturnsMovedResult) {
    SdvResult<std::string> result1(SdvStatus(SdvStatusCode::kAborted, kMessage));
    auto result2 = std::move(result1);

    EXPECT_TRUE(!result1.isOk());
    EXPECT_TRUE(!result2.isOk());

    EXPECT_EQ(SdvStatusCode::kUnknown, result1.getStatus().getStatusCode());
    EXPECT_EQ(SdvStatusCode::kAborted, result2.getStatus().getStatusCode());
}

}  // namespace sdv
