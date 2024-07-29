// Copyright 2024 Google LLC

// A basic UserRepository sample struct for creating and listing users stored in an SQLite
// database.

#pragma once

#include <sqlite3.h>

namespace android::sdv::samples::sqlite {

void logSqliteError(int sqliteError, const char* message);

class ScopedSQLiteStatement {
public:
    ScopedSQLiteStatement();
    explicit ScopedSQLiteStatement(sqlite3_stmt* statement);

    ScopedSQLiteStatement(const ScopedSQLiteStatement&) = delete;
    ScopedSQLiteStatement& operator=(const ScopedSQLiteStatement&) = delete;
    ScopedSQLiteStatement(ScopedSQLiteStatement&& other);
    ScopedSQLiteStatement& operator=(ScopedSQLiteStatement&& other);

    ~ScopedSQLiteStatement();

    sqlite3_stmt* get() const;

private:
    sqlite3_stmt* mStatement = nullptr;
};
}  // namespace android::sdv::samples::sqlite
