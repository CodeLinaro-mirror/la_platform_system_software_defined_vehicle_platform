// Copyright 2024 Google LLC
#include "sqlite_sample_service_bundle.h"

#include "sqlite_utils.h"
#include "user_repository.h"

#include <sdv/logging.h>
#include <sdv/sb_macro.h>

#include <iostream>

using android::sdv::samples::sqlite::SQLiteSampleServiceBundle;

// Registers service bundle to receive lifecycle events.
REGISTER_SERVICE_BUNDLE(SQLiteSampleServiceBundle);

namespace {

// TODO: b/381209295 - Use the API for determining a service bundle's data directory once available
std::string get_service_bundle_data_dir_path(sdv_comms::id::ServiceFqin fqin) {
    return "/data/service_bundle_data/" + std::string(fqin.sdv_package_name()) + "/" +
            std::string(fqin.service_bundle_name());
}

}  // namespace

namespace android::sdv::samples::sqlite {
SQLiteSampleServiceBundle::SQLiteSampleServiceBundle(sdv_comms::ctx::Context context) :
      ServiceBundle(context) {
    LOG(INFO) << "SQLiteSampleServiceBundle - creating or opening database";

    auto fqinResult = context.GetSelfFqin();
    if (!fqinResult.has_value()) {
        LOG(ERROR) << "Failed to obtain FQIN: " << fqinResult.error();
        return;
    }

    const std::string kDbPath = get_service_bundle_data_dir_path(fqinResult.value()) + "/sqlite.db";
    const int kSqliteFlags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE;
    const int openResult = sqlite3_open_v2(kDbPath.c_str(), &mDb, kSqliteFlags,
                                           /*zVfsModuleName=*/nullptr);
    if (openResult != SQLITE_OK) {
        logSqliteError(openResult, "Failed to open database");
        return;
    }

    auto user_repository = UserRepository::createUserRepository(mDb);
    if (user_repository == nullptr) {
        LOG(ERROR) << "Failed creating user repository";
        return;
    }

    if (!user_repository->addUser({.id = 1, .name = "Monsieur Durand"})) {
        LOG(ERROR) << "Failed to add user";
    }
    if (!user_repository->addUser({.id = 2, .name = "Erika Mustermann"})) {
        LOG(ERROR) << "Failed to add user";
    }
    if (!user_repository->addUser({.id = 3, .name = "John Doe"})) {
        LOG(ERROR) << "Failed to add user";
    }

    std::vector<UserRepository::User> users;
    if (user_repository->listUsers(users)) {
        for (const auto& user : users) {
            LOG(INFO) << "user ID: " << user.id << ", user name: " << user.name;
        }
    } else {
        LOG(ERROR) << "Failed to list users";
    }
}

void SQLiteSampleServiceBundle::SQLiteSampleServiceBundle::onStart() {
    LOG(INFO) << "SQLiteSampleServiceBundle::onStart()";
}

void SQLiteSampleServiceBundle::onStop() {
    LOG(INFO) << "SQLiteSampleServiceBundle::onStop()";
}

SQLiteSampleServiceBundle::~SQLiteSampleServiceBundle() {
    LOG(INFO) << "SQLiteSampleServiceBundle::destructor";
    // Invoking sqlite3_close() on a nullptr is a harmless no-op.
    int closeResult = sqlite3_close(mDb);
    if (closeResult != SQLITE_OK) {
        logSqliteError(closeResult, "Failed to close database");
    }
}
}  // namespace android::sdv::samples::sqlite
