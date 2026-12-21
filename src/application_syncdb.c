#include <sqlite3.h>
#include <stdio.h>
#include <string.h>

struct table_plan { const char *name, *create, *deferred; };
#include "syncdb.inc"

int app_syncdb(void) {
    sqlite3 *db = NULL;
    sqlite3_stmt *exists = NULL;
    sqlite3_stmt *check = NULL;
    unsigned char created[sizeof(schema) / sizeof(schema[0])] = {0};
    int rc = sqlite3_open_v2(database_name, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, NULL);
    if (rc != SQLITE_OK) goto done;
    sqlite3_busy_timeout(db, 5000);
    rc = sqlite3_exec(db, "BEGIN IMMEDIATE", NULL, NULL, NULL);
    if (rc != SQLITE_OK) goto done;
    rc = sqlite3_prepare_v2(db, "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?",
                            -1, &exists, NULL);
    if (rc != SQLITE_OK) goto done;
    for (size_t i = 0; schema[i].name; ++i) {
        rc = sqlite3_bind_text(exists, 1, schema[i].name, -1, SQLITE_STATIC);
        if (rc != SQLITE_OK) goto done;
        rc = sqlite3_step(exists);
        if (rc != SQLITE_ROW && rc != SQLITE_DONE) goto done;
        int missing = rc == SQLITE_DONE;
        rc = sqlite3_reset(exists);
        if (rc != SQLITE_OK) goto done;
        if (missing) {
            rc = sqlite3_exec(db, schema[i].create, NULL, NULL, NULL);
            if (rc != SQLITE_OK) goto done;
            created[i] = 1;
        }
    }
    for (size_t i = 0; schema[i].name; ++i) {
        if (created[i]) {
            rc = sqlite3_exec(db, schema[i].deferred, NULL, NULL, NULL);
            if (rc != SQLITE_OK) goto done;
        }
    }
    rc = sqlite3_prepare_v2(db, "PRAGMA foreign_key_check", -1, &check, NULL);
    if (rc != SQLITE_OK) goto done;
    rc = sqlite3_step(check);
    if (rc == SQLITE_ROW) {
        fprintf(stderr, "Foreign key violation in %s\n", sqlite3_column_text(check, 0));
        rc = SQLITE_CONSTRAINT_FOREIGNKEY;
        goto done;
    }
    if (rc != SQLITE_DONE) goto done;
    rc = sqlite3_exec(db, "COMMIT", NULL, NULL, NULL);
done:
    if (rc != SQLITE_OK) {
        fprintf(stderr, "Cannot sync %s: %s\n", database_name,
                db && rc != SQLITE_CONSTRAINT_FOREIGNKEY ? sqlite3_errmsg(db) : sqlite3_errstr(rc));
    }
    sqlite3_finalize(check);
    sqlite3_finalize(exists);
    sqlite3_close(db); /* Closing an uncommitted transaction rolls it back. */
    if (rc == SQLITE_OK) printf("Synchronized %s\n", database_name);
    return rc != SQLITE_OK;
}
