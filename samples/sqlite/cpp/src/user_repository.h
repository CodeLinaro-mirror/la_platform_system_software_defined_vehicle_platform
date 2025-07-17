// Copyright 2024 Google LLC

// A basic UserRepository sample struct for creating and listing users stored in an SQLite
// database.

#pragma once

#include <sqlite3.h>

#include <memory>
#include <string>
#include <vector>

namespace android::sdv::samples::sqlite {

class UserRepository {
public:
    struct User {
        int id;
        std::string name;
    };

    static std::unique_ptr<UserRepository> createUserRepository(sqlite3* db);

    bool addUser(const User& user);

    bool listUsers(std::vector<User>& users);

private:
    explicit UserRepository(sqlite3* db);

    // not owned by this object, must be valid throughout the lifetime of this object.
    sqlite3* const mDb;
};
}  // namespace android::sdv::samples::sqlite
