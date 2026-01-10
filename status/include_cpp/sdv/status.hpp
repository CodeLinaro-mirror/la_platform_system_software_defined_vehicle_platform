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

#pragma once

#include <android-base/expected.h>
#include <sdv/status.h>

#include <ostream>
#include <string>

namespace sdv {

/**
 * SDV error status codes.
 */
enum class SdvStatusCode : int32_t {
    /// The operation completed successfully.
    kOk = ASDV_STATUS_OK,

    /// The operation was cancelled.
    kCancelled = ASDV_STATUS_CANCELLED,

    /// Unknown error.
    kUnknown = ASDV_STATUS_UNKNOWN,

    /// Client specified an invalid argument.
    kInvalidArgument = ASDV_STATUS_INVALID_ARGUMENT,

    /// Deadline expired before operation could complete.
    kDeadlineExceeded = ASDV_STATUS_DEADLINE_EXCEEDED,

    /// Some requested entity was not found.
    kNotFound = ASDV_STATUS_NOT_FOUND,

    /// Some entity that we attempted to create already exists.
    kAlreadyExists = ASDV_STATUS_ALREADY_EXISTS,

    /// The caller does not have permission to execute the specified operation.
    kPermissionDenied = ASDV_STATUS_PERMISSION_DENIED,

    /// Some resource has been exhausted.
    kResourceExhausted = ASDV_STATUS_RESOURCE_EXHAUSTED,

    /// The system is not in a state required for the operation's execution.
    kFailedPrecondition = ASDV_STATUS_FAILED_PRECONDITION,

    /// The operation was aborted.
    kAborted = ASDV_STATUS_ABORTED,

    /// Operation was attempted past the valid range.
    kOutOfRange = ASDV_STATUS_OUT_OF_RANGE,

    /// Operation is not implemented or not supported.
    kUnimplemented = ASDV_STATUS_UNIMPLEMENTED,

    /// Internal error.
    kInternal = ASDV_STATUS_INTERNAL,

    /// The service is currently unavailable.
    kUnavailable = ASDV_STATUS_UNAVAILABLE,

    /// Unrecoverable data loss or corruption.
    kDataLoss = ASDV_STATUS_DATA_LOSS,

    /// The request does not have valid authentication credentials.
    kUnauthenticated = ASDV_STATUS_UNAUTHENTICATED,

};

// Prints a human readable representation of SdvStatusCode.
std::ostream& operator<<(std::ostream&, SdvStatusCode);

/**
 * SDV error type.
 */
class SdvStatus final {
public:
    /**
     * Creates an UNKNOWN SdvStatus as default.
     */
    SdvStatus() : SdvStatus(SdvStatusCode::kUnknown) {}

    /**
     * Creates a SdvStatus without error message.
     */
    explicit SdvStatus(SdvStatusCode);

    /**
     * Creates a new SdvStatus with a human readable error message.
     *
     * std::string is always NUL-terminated.
     */
    SdvStatus(SdvStatusCode, const std::string&);

    /**
     * Creates a SdvStatus without a message from an sdv_status_t from the ABI.
     *
     * If the given status does not map to a known code, it's replaced with kUnknown.
     */
    explicit SdvStatus(sdv_status_t);

    /**
     * Clones and converts an ASDV_Status into a SdvStatus.
     *
     * This function does not takes ownership of the ASDV_Status pointer. The
     * owner of the original ASDV_Status still needs to call
     * ASDV_Status_destroy().
     *
     * Internally, this function increments the internal reference counter in
     * the pointer of ASDV_Status.
     */
    explicit SdvStatus(const ASDV_Status*);

    /**
     * Destructor.
     */
    ~SdvStatus();

    /*
     * Copy-constructing / assignment
     */
    SdvStatus(const SdvStatus&) noexcept;
    SdvStatus& operator=(const SdvStatus&) noexcept;

    /*
     * Move-constructing / assignment
     */
    SdvStatus(SdvStatus&&) noexcept;
    SdvStatus& operator=(SdvStatus&&) noexcept;

    /**
     * See ASDV_Status_isOk.
     */
    bool isOk() const;

    /**
     * See ASDV_Status_getStatus.
     */
    SdvStatusCode getStatusCode() const;

    /**
     * String form of status.
     * Produces same format as operator<<, but convenient for use with ALOG*
     * and other non-ostream-based mechanisms.
     */
    std::string toString() const;

    /*
     * See operator below.
     */
    friend std::ostream& operator<<(std::ostream&, const SdvStatus&);

private:
    ASDV_Status* mStatus = nullptr;
};

/*
 * Prints a human readable representation of SdvStatus.
 */
std::ostream& operator<<(std::ostream&, const SdvStatus&);

template <typename T>
using SdvResult = android::base::expected<T, SdvStatus>;

}  // namespace sdv
