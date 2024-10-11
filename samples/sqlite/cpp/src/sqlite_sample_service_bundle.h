// Copyright 2024 Google LLC
// AAOS SDV sqlite API sample.
#pragma once

#include <sdv/service_bundle.h>

#include <sqlite3.h>

#include <sdv/context.hpp>

namespace android::sdv::samples::sqlite {

/// Sample implementation of the service bundle interface.
class SQLiteSampleServiceBundle : public android::sdv::service_bundle::ServiceBundle {
public:
    SQLiteSampleServiceBundle(sdv_comms::ctx::Context context);

    void onStart() override;

    void onStop() override;

    ~SQLiteSampleServiceBundle();

private:
    sqlite3* mDb = nullptr;
};
}  // namespace android::sdv::samples::sqlite
