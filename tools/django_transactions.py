"""Emit stock SQLite atomic blocks and savepoints for the synchronous application."""
from django.db.transaction import TransactionManagementError


def transaction_source(orm):
    uri = orm.database_uri()
    setup = "" if uri == "postgresql:" else "        AotConnection.execute(conn, 'PRAGMA foreign_keys = ON', ()).fetchall()\n"
    broken = orm.exception_name(TransactionManagementError)
    return f"""aot_tx = {{'db': None, 'depth': 0, 'broken': False, 'hooks': []}}

def aot_open_db(write):
    if write:
        conn = aot_connect({uri + '?mode=rw'!r}, uri=True, isolation_level=None)
{setup}        return conn
    return aot_connect({uri + '?mode=ro'!r}, uri=True, isolation_level=None)

def aot_sql(sql, args, write, count):
    conn = aot_tx['db']
    if aot_tx['broken']:
        raise {broken}("An error occurred in the current transaction. You can't execute queries until the end of the 'atomic' block.")
    if conn is None:
        conn = aot_open_db(write)
    try:
        if count:
            rows = AotConnection.execute(conn, sql, args).rowcount
        else:
            rows = AotConnection.execute(conn, sql, args).fetchall()
    except aot_sql_DatabaseError:
        if write and aot_tx['depth']:
            aot_tx['broken'] = True
        raise
    return rows

def aot_begin(savepoint=True, durable=False):
    level = aot_tx['depth']
    if level and durable:
        raise RuntimeError("A durable atomic block cannot be nested within another atomic block.")
    if not level:
        conn = aot_open_db(True)
        AotConnection.execute(conn, 'BEGIN', ()).fetchall()
        aot_tx['db'] = conn
    elif savepoint and not aot_tx['broken']:
        AotConnection.execute(aot_tx['db'], 'SAVEPOINT aot_' + str(level), ()).fetchall()
    aot_tx['hooks'].append([])
    aot_tx['depth'] = level + 1
    return -level if level and (not savepoint or aot_tx['broken']) else level

def aot_end(level, failed):
    conn = aot_tx['db']
    hooks = aot_tx['hooks'].pop()
    aot_tx['depth'] = aot_tx['depth'] - 1
    if level < 0:
        if failed:
            aot_tx['broken'] = True
        elif not aot_tx['broken']:
            aot_tx['hooks'][-1].extend(hooks)
        return
    failed = failed or aot_tx['broken']
    aot_tx['broken'] = False
    if level:
        savepoint = 'aot_' + str(level)
        if failed:
            AotConnection.execute(conn, 'ROLLBACK TO SAVEPOINT ' + savepoint, ()).fetchall()
        AotConnection.execute(conn, 'RELEASE SAVEPOINT ' + savepoint, ()).fetchall()
        if not failed:
            aot_tx['hooks'][-1].extend(hooks)
    else:
        aot_tx['db'] = None
        if failed:
            AotConnection.execute(conn, 'ROLLBACK', ()).fetchall()
        else:
            try:
                AotConnection.execute(conn, 'COMMIT', ()).fetchall()
            except aot_sql_DatabaseError:
                AotConnection.execute(conn, 'ROLLBACK', ()).fetchall()
                raise
            for action, args in hooks:
                action(*args)

def aot_on_commit(action, args):
    if aot_tx['depth']:
        aot_tx['hooks'][-1].append((action, args))
    else:
        action(*args)

def aot_atomic_call(action, args, savepoint=True, durable=False):
    level = aot_db_call(aot_begin, (savepoint, durable))
    try:
        result = action(*args)
    except BaseException:
        aot_db_call(aot_end, (level, True))
        raise
    aot_db_call(aot_end, (level, False))
    return result"""
