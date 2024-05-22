/*
 * Copyright 2024 Google LLC
 */

#include "sdv/status.h"

#include <ostream>
#include <utility>

#include <sdv/status.hpp>

namespace sdv {

std::ostream& operator<<(std::ostream& os, SdvStatusCode code) {
    return os << std::to_string(static_cast<uint8_t>(code));
}

SdvStatus::SdvStatus(SdvStatusCode code) {
    mStatus = ASDV_Status_create(static_cast<int32_t>(code), nullptr);
}

SdvStatus::SdvStatus(SdvStatusCode code, const std::string& message) {
    mStatus = ASDV_Status_create(static_cast<int32_t>(code), message.data());
}

SdvStatus::SdvStatus(const ASDV_Status* c_status) : mStatus(ASDV_Status_clone(c_status)) {}

// Destructor.
SdvStatus::~SdvStatus() {
    if (mStatus != nullptr) {
        ASDV_Status_destroy(mStatus);
        mStatus = nullptr;
    }
}

// Copy.
SdvStatus::SdvStatus(const SdvStatus& other) noexcept {
    mStatus = ASDV_Status_clone(other.mStatus);
}

// Copy assignment.
SdvStatus& SdvStatus::operator=(const SdvStatus& other) noexcept {
    mStatus = ASDV_Status_clone(other.mStatus);
    return *this;
}

// Move.
SdvStatus::SdvStatus(SdvStatus&& other) noexcept : mStatus(std::move(other.mStatus)) {
    // Create a default UNKNOWN status.
    other.mStatus = ASDV_Status_create(ASDV_STATUS_UNKNOWN, nullptr);
}

// Move assignment.
SdvStatus& SdvStatus::operator=(SdvStatus&& other) noexcept {
    if (mStatus != nullptr) {
        ASDV_Status_destroy(mStatus);
    }
    mStatus = std::move(other.mStatus);
    other.mStatus = nullptr;
    return *this;
}

bool SdvStatus::isOk() const {
    return ASDV_Status_isOk(mStatus);
}

SdvStatusCode SdvStatus::getStatusCode() const {
    return static_cast<SdvStatusCode>(ASDV_Status_getStatus(mStatus));
}

std::ostream& operator<<(std::ostream& os, const SdvStatus& status) {
    const char* c_message = ASDV_Status_getMessage(status.mStatus);
    if (c_message == nullptr) {
        return os << status.getStatusCode();
    } else {
        return os << status.getStatusCode() << ": " << c_message;
    }
}

}  // namespace sdv