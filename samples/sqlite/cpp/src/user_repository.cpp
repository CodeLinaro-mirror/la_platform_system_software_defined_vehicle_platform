// Copyright 2024 Google LLC

#include "user_repository.h"

#include "sqlite_utils.h"

#include <sdv/logging.h>

namespace android::sdv::samples::sqlite {

namespace {

const std::string kInsertUserQueryString =
        "INSERT INTO users (id, name) VALUES (?, ?) ON CONFLICT(id) DO NOTHING";
const std::string kSelectUsersQueryString = "SELECT id, name FROM users";

int prepareSqliteStatementFromQueryString(sqlite3* db, const std::string& query,
                                          ScopedSQLiteStatement& statement) {
    sqlite3_stmt* rawStatement;
    const int kPrepareResult = sqlite3_prepare_v2(db, query.c_str(), query.size(), &rawStatement,
                                                  /*pQueryStringTail=*/nullptr);
    if (kPrepareResult == SQLITE_OK) {
        statement = ScopedSQLiteStatement(rawStatement);
    }
    return kPrepareResult;
}

}  // namespace

UserRepository::UserRepository(sqlite3* db) : mDb(db) {}

std::unique_ptr<UserRepository> UserRepository::createUserRepository(sqlite3* db) {
    const std::string kCreateTableQueryString = "CREATE TABLE IF NOT EXISTS users ("
                                                "    id INTEGER PRIMARY KEY,"
                                                "    name TEXT"
                                                ")";
    ScopedSQLiteStatement createTableQuery;
    int sqliteResult =
            prepareSqliteStatementFromQueryString(db, kCreateTableQueryString, createTableQuery);
    if (sqliteResult != SQLITE_OK) {
        logSqliteError(sqliteResult, "Failed to prepare create table query");
        return nullptr;
    }
    sqliteResult = sqlite3_step(createTableQuery.get());
    if (sqliteResult != SQLITE_DONE) {
        logSqliteError(sqliteResult, "Failed to execute create table query");
        return nullptr;
    }

    return std::unique_ptr<UserRepository>(new UserRepository(db));
}

bool UserRepository::addUser(const User& user) {
    ScopedSQLiteStatement insertUserQuery;
    int sqliteResult =
            prepareSqliteStatementFromQueryString(mDb, kInsertUserQueryString, insertUserQuery);
    if (sqliteResult != SQLITE_OK) {
        logSqliteError(sqliteResult, "Failed to prepare insert user query");
        return false;
    }

    sqliteResult = sqlite3_bind_int(insertUserQuery.get(), /*parameterIndex=*/1, user.id);
    if (sqliteResult != SQLITE_OK) {
        logSqliteError(sqliteResult, "Failed to bind user ID parameter");
        return false;
    }
    const int kParameterStringIsNullTerminatedFlag = -1;
    sqliteResult = sqlite3_bind_text(insertUserQuery.get(), /*parameterIndex=*/2, user.name.c_str(),
                                     kParameterStringIsNullTerminatedFlag, SQLITE_STATIC);
    if (sqliteResult != SQLITE_OK) {
        logSqliteError(sqliteResult, "Failed to bind user name parameter");
        return false;
    }

    sqliteResult = sqlite3_step(insertUserQuery.get());
    if (sqliteResult != SQLITE_DONE) {
        logSqliteError(sqliteResult, "Failed to execute insert user query");
        return false;
    }
    // Make sure the query is no longer bound to the statement SQL string and
    // that is no longer holding any table locks.
    sqliteResult = sqlite3_reset(insertUserQuery.get());
    if (sqliteResult != SQLITE_OK) {
        logSqliteError(sqliteResult, "Failed to reset insert user query");
    }
    return true;
}

bool UserRepository::listUsers(std::vector<User>& users) {
    users.clear();

    ScopedSQLiteStatement selectUsersQuery;
    int sqliteResult =
            prepareSqliteStatementFromQueryString(mDb, kSelectUsersQueryString, selectUsersQuery);
    if (sqliteResult != SQLITE_OK) {
        logSqliteError(sqliteResult, "Failed to prepare select users query");
        return false;
    }

    sqliteResult = sqlite3_step(selectUsersQuery.get());
    while (sqliteResult == SQLITE_ROW) {
        int userId = sqlite3_column_int64(selectUsersQuery.get(), /*iCol=*/0);
        std::string userName(
                reinterpret_cast<const char*>(sqlite3_column_text(selectUsersQuery.get(),
                                                                  /*iCol=*/1)));
        users.push_back({
                .id = userId,
                .name = std::move(userName),
        });
        sqliteResult = sqlite3_step(selectUsersQuery.get());
    }
    if (sqliteResult != SQLITE_DONE) {
        logSqliteError(sqliteResult, "Failed to execute select users query");
        return false;
    }

    // Make sure the query is no longer bound to the statement SQL string and
    // that is no longer holding any table locks.
    sqliteResult = sqlite3_reset(selectUsersQuery.get());
    if (sqliteResult != SQLITE_OK) {
        logSqliteError(sqliteResult, "Failed to reset select users query");
    }
    return true;
}

}  // namespace android::sdv::samples::sqlite
