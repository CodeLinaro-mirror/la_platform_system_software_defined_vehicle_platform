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

#include "sdv/status.h"

#include <ostream>
#include <sstream>
#include <unordered_set>
#include <utility>

#include <sdv/status.hpp>

namespace sdv {

// Converts any unknown value to kUnknown
static SdvStatusCode _SdvStatusCodeFromABICode(sdv_status_t abi_code) {
    // The codes in this table are drawn from constants defined in libsdv_status/ffi.rs.
    // Any new codes added there will need to be added to this list.
    static const auto& kKnownCodes = *new std::unordered_set<int32_t>{
            ASDV_STATUS_OK,
            ASDV_STATUS_CANCELLED,
            ASDV_STATUS_UNKNOWN,
            ASDV_STATUS_INVALID_ARGUMENT,
            ASDV_STATUS_DEADLINE_EXCEEDED,
            ASDV_STATUS_NOT_FOUND,
            ASDV_STATUS_ALREADY_EXISTS,
            ASDV_STATUS_PERMISSION_DENIED,
            ASDV_STATUS_RESOURCE_EXHAUSTED,
            ASDV_STATUS_FAILED_PRECONDITION,
            ASDV_STATUS_ABORTED,
            ASDV_STATUS_OUT_OF_RANGE,
            ASDV_STATUS_UNIMPLEMENTED,
            ASDV_STATUS_INTERNAL,
            ASDV_STATUS_UNAVAILABLE,
            ASDV_STATUS_DATA_LOSS,
            ASDV_STATUS_UNAUTHENTICATED,
    };
    return kKnownCodes.contains(abi_code) ? static_cast<SdvStatusCode>(abi_code)
                                          : SdvStatusCode::kUnknown;
};

std::ostream& operator<<(std::ostream& os, SdvStatusCode code) {
    return os << std::to_string(static_cast<uint8_t>(code));
}

SdvStatus::SdvStatus(SdvStatusCode code) {
    mStatus = ASDV_Status_create(static_cast<int32_t>(code), nullptr);
}

SdvStatus::SdvStatus(SdvStatusCode code, const std::string& message) {
    mStatus = ASDV_Status_create(static_cast<int32_t>(code), message.data());
}

SdvStatus::SdvStatus(sdv_status_t status) : SdvStatus(_SdvStatusCodeFromABICode(status)) {}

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

std::string SdvStatus::toString() const {
    std::ostringstream os;
    os << *this;
    return os.str();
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
