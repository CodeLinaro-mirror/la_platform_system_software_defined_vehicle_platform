/*
 * Copyright 2024 Google LLC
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

}  // namespace sdv