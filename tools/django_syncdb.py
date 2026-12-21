"""Collect Django's database DDL for apps that use syncdb."""
from django.apps import apps
from django.conf import settings
from django.db import connections, router
from django.db.migrations.loader import MigrationLoader
from django.db.models.signals import post_migrate, pre_migrate


def c_string(text):
    # Escape bytes, including UTF-8 identifiers, independently of the C locale.
    return '"' + "".join(chr(b) if 32 <= b < 127 and chr(b) not in '\\"?' else f"\\{b:03o}"
                         for b in text.encode()) + '"'


def write_syncdb_plan(path):
    config = connections["default"].settings_dict
    name = str(config["NAME"])
    if (config["ENGINE"] not in {"django.db.backends.sqlite3", "django.db.backends.postgresql"} or settings.DATABASE_ROUTERS or
            config["OPTIONS"] or not name or name == ":memory:" or name.startswith("file:")):
        return False
    loader = MigrationLoader(None, load=False)
    loader.load_disk()
    if loader.disk_migrations or any(pre_migrate.has_listeners(c) or post_migrate.has_listeners(c)
                                     for c in apps.get_app_configs()):
        return False

    db = connections["default"].copy()
    if db.vendor == "sqlite":
        db.settings_dict["NAME"] = ":memory:"
    groups = []
    try:
        for config in apps.get_app_configs():
            if config.label not in loader.unmigrated_apps:
                continue
            for model in router.get_migratable_models(config, "default", include_auto_created=False):
                if not model._meta.can_migrate(db):
                    continue
                editor = db.schema_editor(collect_sql=True, atomic=False)
                editor.deferred_sql = []
                editor.create_model(model)
                create = "\n".join(editor.collected_sql)
                editor.collected_sql.clear()
                for statement in editor.deferred_sql:
                    editor.execute(statement)
                groups.append((model._meta.db_table, create, "\n".join(editor.collected_sql)))
    finally:
        db.close()
    lines = [f"static const char *database_name = {c_string(name)};",
             "static const struct table_plan schema[] = {"]
    lines += ["    {" + ", ".join(map(c_string, group)) + "}," for group in groups]
    lines += ["    {NULL, NULL, NULL}", "};"]
    path.write_text("\n".join(lines) + "\n")
    return True
