// Copyright 2024 Google LLC

#include "sqlite_utils.h"

#include <sdv/logging.h>

namespace android::sdv::samples::sqlite {

void logSqliteError(int sqliteError, const char* message) {
    LOG(ERROR) << message << ": " << sqlite3_errstr(sqliteError);
}

ScopedSQLiteStatement::ScopedSQLiteStatement() {}
ScopedSQLiteStatement::ScopedSQLiteStatement(sqlite3_stmt* statement) : mStatement(statement) {}

ScopedSQLiteStatement::ScopedSQLiteStatement(ScopedSQLiteStatement&& other) :
      mStatement(other.mStatement) {
    other.mStatement = nullptr;
}
ScopedSQLiteStatement& ScopedSQLiteStatement::operator=(ScopedSQLiteStatement&& other) {
    this->mStatement = other.mStatement;
    other.mStatement = nullptr;
    return *this;
}

ScopedSQLiteStatement::~ScopedSQLiteStatement() {
    // Invoking sqlite3_finalize() on a nullptr is a harmless no-op.
    int kFinalizeResult = sqlite3_finalize(mStatement);
    if (kFinalizeResult != SQLITE_OK) {
        logSqliteError(kFinalizeResult, "Failed to finalize statement");
    }
    mStatement = nullptr;
}

sqlite3_stmt* ScopedSQLiteStatement::get() const {
    return mStatement;
}

}  // namespace android::sdv::samples::sqlite
