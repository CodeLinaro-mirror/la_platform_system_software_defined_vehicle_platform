/*
 * Copyright 2024 Google LLC
 */

#pragma once

#include "status.hpp"

#include <cassert>
#include <variant>

namespace sdv {

/**
 * SdvResult<T> is the union of a SdvStatus object and a T object. SdvResult models
 * the concept of an object that is either a usable value, or an error SdvStatus
 * explaining why such a value is not present.
 */
template <typename T>
class SdvResult final {
public:
    /*
     * Uninitialized SdvResult is not allowed.
     */
    SdvResult() = delete;

    /*
     * Constructs a new SdvResult with the given non-OK status.
     */
    SdvResult(const SdvStatus& status);
    SdvResult(SdvStatus&& status);

    /*
     * Construct a new SdvResult with the given value.
     */
    SdvResult(const T& value);
    SdvResult(T&& value);

    /*
     * Copying and assigning is allowed. When an SdvResult is copied, the
     * associated ASDV_Status is cloned, incrementing the reference count.
     */
    SdvResult(const SdvResult& other) = default;
    SdvResult& operator=(const SdvResult&) = default;

    /*
     * Move constructor and assignment operator.
     */
    SdvResult(SdvResult&& other) = default;
    SdvResult& operator=(SdvResult&&) = default;

    /*
     * Returns a reference to our status. If this contains a T, then
     * returns OK status.
     */
    const SdvStatus& getStatus() const;

    /*
     * Returns this->getStatus().isOk();
     */
    bool isOk() const;

    /*
     * Returns a reference to our current value.
     */
    const T& getValue() const;

private:
    std::variant<SdvStatus, T> mValue;
};

////////////////////////////////////////////////////////////////////////////////
// Implementation details for SdvResult<T>

template <typename T>
inline SdvResult<T>::SdvResult(const SdvStatus& status) {
    assert(!status.isOk());
    mValue = status;
}

template <typename T>
inline SdvResult<T>::SdvResult(SdvStatus&& status) {
    assert(!status.isOk());
    mValue = std::move(status);
}

template <typename T>
inline SdvResult<T>::SdvResult(const T& value) {
    mValue = value;
}

template <typename T>
inline SdvResult<T>::SdvResult(T&& value) {
    mValue = std::move(value);
}

template <typename T>
inline const SdvStatus& SdvResult<T>::getStatus() const {
    assert(!this->isOk());
    return std::get<SdvStatus>(mValue);
}

template <typename T>
inline bool SdvResult<T>::isOk() const {
    return std::holds_alternative<T>(mValue);
}

template <typename T>
inline const T& SdvResult<T>::getValue() const {
    assert(this->isOk());
    return std::get<T>(mValue);
}

}  // namespace sdv
