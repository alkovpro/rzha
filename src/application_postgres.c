#include <libpq-fe.h>
#include <stdlib.h>
#include "postgres_config.inc"

/* PG* environment variables take precedence over the build's non-secret defaults. */
PGconn *app_pg_connect(int writable) {
    const char *keys[] = {"dbname", "host", "port", "client_encoding", NULL};
    const char *values[] = {getenv("PGDATABASE"), getenv("PGHOST"), getenv("PGPORT"), "UTF8", NULL};
    for (size_t i = 0; i < 3; ++i)
        if (!values[i] || !*values[i]) values[i] = pg_defaults[i];
    PGconn *db = PQconnectdbParams(keys, values, 0);
    if (db && !writable && PQstatus(db) == CONNECTION_OK) {
        PGresult *r = PQexec(db, "SET default_transaction_read_only = on");
        int ok = PQresultStatus(r) == PGRES_COMMAND_OK;
        PQclear(r);
        if (!ok) { PQfinish(db); return NULL; }
    }
    return db;
}

#ifdef APP_SYNCDB
#include <stdio.h>
#include <string.h>
struct table_plan { const char *name, *create, *deferred; };
#include "syncdb.inc"

static int command(PGconn *db, const char *sql) {
    PGresult *r = PQexec(db, sql);
    ExecStatusType status = PQresultStatus(r);
    PQclear(r);
    return status == PGRES_COMMAND_OK || status == PGRES_TUPLES_OK;
}

int app_syncdb(void) {
    PGconn *db = app_pg_connect(1);
    if (!db) return 1;
    unsigned char created[sizeof(schema) / sizeof(schema[0])] = {0};
    int ok = PQstatus(db) == CONNECTION_OK && command(db, "BEGIN")
        && command(db, "SELECT pg_advisory_xact_lock(184995235, 1)");
    for (size_t i = 0; ok && schema[i].name; ++i) {
        PGresult *r = PQexecParams(db, "SELECT to_regclass(quote_ident($1)) IS NULL",
                                   1, NULL, &schema[i].name, NULL, NULL, 0);
        ok = PQresultStatus(r) == PGRES_TUPLES_OK;
        created[i] = ok && strcmp(PQgetvalue(r, 0, 0), "t") == 0;
        PQclear(r);
        if (created[i]) ok = command(db, schema[i].create);
    }
    for (size_t i = 0; ok && schema[i].name; ++i)
        if (created[i] && *schema[i].deferred) ok = command(db, schema[i].deferred);
    if (ok) ok = command(db, "COMMIT");
    if (!ok) fprintf(stderr, "Cannot sync PostgreSQL database: %s", PQerrorMessage(db));
    else printf("Synchronized PostgreSQL database %s\n", PQdb(db));
    PQfinish(db);
    return !ok;
}
#endif
