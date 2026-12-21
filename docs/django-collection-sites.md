# 500 additional Django source sites

Django 5.2.15. Locations include the one-based line and UTF-8 byte column. The test compiles the extracted expression with representative operands.

1. `django/apps/config.py:84:30` (set) — `set(paths)`
2. `django/apps/registry.py:318:21` (set) — `set(available)`
3. `django/conf/__init__.py:87:20` (set display) — `{"MEDIA_URL", "STATIC_URL"}`
4. `django/conf/__init__.py:175:35` (set) — `set()`
5. `django/conf/__init__.py:229:37` (set) — `set()`
6. `django/contrib/admin/checks.py:335:31` (set) — `set(fields)`
7. `django/contrib/admin/checks.py:401:36` (set) — `set(seen_fields)`
8. `django/contrib/admin/checks.py:1187:53` (set display) — `{"DateField", "DateTimeField"}`
9. `django/contrib/admin/options.py:275:14` (dict.get) — `kwargs.get("using")`
10. `django/contrib/admin/options.py:311:14` (dict.get) — `kwargs.get("using")`
11. `django/contrib/admin/options.py:546:29` (set) — `set()`
12. `django/contrib/admin/options.py:548:13` (add) — `registered_models.add(model)`
13. `django/contrib/admin/options.py:910:12` (dict.get) — `defaults.get("fields")`
14. `django/contrib/admin/options.py:911:13` (dict.get) — `defaults.get("form")`
15. `django/contrib/admin/sites.py:82:23` (set) — `set(app_configs)`
16. `django/contrib/admin/utils.py:134:24` (set) — `set()`
17. `django/contrib/admin/utils.py:139:20` (set) — `set()`
18. `django/contrib/admin/utils.py:187:26` (set) — `set()`
19. `django/contrib/admin/utils.py:236:16` (set) — `set()`
20. `django/contrib/admin/views/main.py:440:27` (set) — `set()`
21. `django/contrib/admin/views/main.py:441:33` (set display) — `{"pk"}`
22. `django/contrib/auth/backends.py:24:16` (set) — `set()`
23. `django/contrib/auth/backends.py:30:16` (set) — `set()`
24. `django/contrib/auth/backends.py:111:20` (set) — `set()`
25. `django/contrib/auth/backends.py:128:20` (set) — `set()`
26. `django/contrib/auth/backends.py:168:20` (set) — `set()`
27. `django/contrib/auth/checks.py:184:21` (set) — `set()`
28. `django/contrib/auth/checks.py:235:13` (add) — `codenames.add(codename)`
29. `django/contrib/auth/migrations/0001_initial.py:42:36` (set display) — `{("content_type", "codename")}`
30. `django/contrib/auth/models.py:244:19` (set) — `set()`
31. `django/contrib/auth/models.py:253:19` (set) — `set()`
32. `django/contrib/auth/models.py:589:16` (set) — `set()`
33. `django/contrib/auth/views.py:38:33` (set) — `set()`
34. `django/contrib/contenttypes/management/__init__.py:28:63` (set display) — `{"model"}`
35. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:68:40` (set display) — `{ct}`
36. `django/contrib/contenttypes/migrations/0001_initial.py:43:29` (set display) — `{("app_label", "model")}`
37. `django/contrib/gis/db/backends/base/operations.py:36:29` (set display) — `{ "Area", "AsGeoJSON", "AsGML", "AsKML", "AsSVG", "Azimuth", "BoundingCircle", "Centroid", "ClosestPoint", "Difference", "Distance", "Envelope", "FromWKB", "FromWKT", "GeoHash", "GeometryDistance", "Intersection", "IsEmpty", "IsValid", "Length", "LineLocatePoint", "MakeValid", "MemSize", "NumGeometries", "NumPoints", "Perimeter", "PointOnSurface", "Reverse", "Scale", "SnapToGrid", "SymDifference", "Transform", "Translate", "Union", }`
38. `django/contrib/gis/db/backends/mysql/features.py:16:35` (set display) — `{"crs"}`
39. `django/contrib/gis/db/backends/mysql/operations.py:85:23` (set display) — `{ "AsGML", "AsKML", "AsSVG", "Azimuth", "BoundingCircle", "ClosestPoint", "ForcePolygonCW", "GeometryDistance", "IsEmpty", "LineLocatePoint", "MakeValid", "MemSize", "Perimeter", "PointOnSurface", "Reverse", "Scale", "SnapToGrid", "Transform", "Translate", }`
40. `django/contrib/gis/db/backends/mysql/operations.py:108:32` (set display) — `{"GeoHash", "IsValid"}`
41. `django/contrib/gis/db/backends/oracle/features.py:15:35` (set display) — `{"bbox", "crs", "precision"}`
42. `django/contrib/gis/db/backends/oracle/features.py:22:77` (set display) — `{ "gis_tests.gis_migrations.test_operations.OperationTests." "test_add_check_constraint", }`
43. `django/contrib/gis/db/backends/oracle/operations.py:120:29` (set display) — `{ "AsKML", "AsSVG", "Azimuth", "ClosestPoint", "ForcePolygonCW", "GeoHash", "GeometryDistance", "IsEmpty", "LineLocatePoint", "MakeValid", "MemSize", "Scale", "SnapToGrid", "Translate", }`
44. `django/contrib/gis/db/backends/postgis/base.py:104:12` (dict.get) — `kwargs.get("alias", "")`
45. `django/contrib/gis/db/backends/postgis/operations.py:171:29` (set) — `set()`
46. `django/contrib/gis/db/backends/postgis/pgraster.py:85:12` (set) — `set(pixeltypes)`
47. `django/contrib/gis/db/backends/postgis/schema.py:110:25` (dict.get) — `kwargs.get("name")`
48. `django/contrib/gis/db/backends/spatialite/features.py:21:87` (set display) — `{ "gis_tests.geogapp.tests.GeographyTest.test02_distance_lookup", }`
49. `django/contrib/gis/db/backends/spatialite/operations.py:85:23` (set display) — `{"GeometryDistance", "IsEmpty", "MemSize"}`
50. `django/contrib/gis/db/backends/spatialite/operations.py:87:28` (set display) — `{"Azimuth", "GeoHash", "MakeValid"}`
51. `django/contrib/gis/db/backends/spatialite/operations.py:89:28` (set display) — `{"BoundingCircle"}`
52. `django/contrib/gis/geoip2.py:39:28` (set display) — `{ "DBIP-City-Lite", "DBIP-Country-Lite", "GeoIP2-City", "GeoIP2-Country", "GeoLite2-City", "GeoLite2-Country", }`
53. `django/contrib/gis/geoip2.py:65:21` (frozenset) — `frozenset( (MODE_AUTO, MODE_MMAP_EXT, MODE_MMAP, MODE_FILE, MODE_MEMORY) )`
54. `django/contrib/gis/geos/linestring.py:40:16` (dict.get) — `kwargs.get("srid")`
55. `django/contrib/messages/storage/fallback.py:19:31` (set) — `set()`
56. `django/contrib/postgres/apps.py:32:46` (set) — `set(value)`
57. `django/contrib/postgres/constraints.py:37:53` (set display) — `{"gist", "spgist"}`
58. `django/contrib/postgres/constraints.py:80:22` (set) — `set()`
59. `django/contrib/postgres/validators.py:44:21` (set) — `set(keys)`
60. `django/contrib/postgres/validators.py:50:16` (set) — `set(value)`
61. `django/contrib/redirects/migrations/0001_initial.py:57:36` (set display) — `{("site", "old_path")}`
62. `django/contrib/sessions/backends/file.py:57:16` (set) — `set(session_key)`
63. `django/contrib/staticfiles/finders.py:214:25` (set) — `set(app_names)`
64. `django/contrib/staticfiles/storage.py:494:16` (dict.get) — `kwargs.get("dry_run")`
65. `django/contrib/syndication/views.py:133:24` (dict.get) — `kwargs.get("item")`
66. `django/contrib/syndication/views.py:133:52` (dict.get) — `kwargs.get("site")`
67. `django/core/cache/backends/base.py:71:49` (dict.get) — `options.get("MAX_ENTRIES", 300)`
68. `django/core/cache/backends/base.py:77:55` (dict.get) — `options.get("CULL_FREQUENCY", 3)`
69. `django/core/checks/caches.py:30:21` (set) — `set()`
70. `django/core/checks/model_checks.py:64:28` (set) — `set(model_labels)`
71. `django/core/checks/model_checks.py:78:28` (set) — `set(model_labels)`
72. `django/core/checks/model_checks.py:104:65` (set) — `set()`
73. `django/core/checks/registry.py:31:34` (set) — `set()`
74. `django/core/checks/registry.py:32:34` (set) — `set()`
75. `django/core/checks/registry.py:59:20` (dict.get) — `kwargs.get("deploy")`
76. `django/core/checks/security/base.py:6:37` (set display) — `{ "same-origin", "same-origin-allow-popups", "unsafe-none", }`
77. `django/core/checks/security/base.py:11:26` (set display) — `{ "no-referrer", "no-referrer-when-downgrade", "origin", "origin-when-cross-origin", "same-origin", "strict-origin", "strict-origin-when-cross-origin", "unsafe-url", }`
78. `django/core/checks/security/base.py:209:13` (set) — `set(secret_key)`
79. `django/core/files/utils.py:9:34` (set display) — `{"", ".", ".."}`
80. `django/core/handlers/base.py:346:69` (set) — `set()`
81. `django/core/handlers/wsgi.py:75:34` (dict.get) — `environ.get("CONTENT_LENGTH")`
82. `django/core/handlers/wsgi.py:134:70` (dict.get) — `environ.get( "wsgi.file_wrapper" )`
83. `django/core/handlers/wsgi.py:193:13` (dict.get) — `environ.get(key, default)`
84. `django/core/mail/message.py:41:19` (set display) — `{ "from", "sender", "reply-to", "to", "cc", "bcc", "resent-from", "resent-sender", "resent-to", "resent-cc", "resent-bcc", }`
85. `django/core/mail/message.py:290:36` (set display) — `{"from", "to", "cc", "reply-to"}`
86. `django/core/management/__init__.py:178:23` (set) — `set(options)`
87. `django/core/management/base.py:126:17` (set display) — `{ "--version", "--verbosity", "--traceback", "--settings", "--pythonpath", "--no-color", "--force-color", "--skip-checks", }`
88. `django/core/management/base.py:139:78` (set) — `set()`
89. `django/core/management/base.py:276:33` (set) — `set()`
90. `django/core/management/base.py:454:12` (dict.get) — `options.get("stdout")`
91. `django/core/management/base.py:456:12` (dict.get) — `options.get("stderr")`
92. `django/core/management/base.py:467:42` (dict.get) — `options.get("database", DEFAULT_DB_ALIAS)`
93. `django/core/management/commands/compilemessages.py:120:19` (set) — `set(locales)`
94. `django/core/management/commands/flush.py:38:27` (dict.get) — `options.get("reset_sequences", True)`
95. `django/core/management/commands/flush.py:39:25` (dict.get) — `options.get("allow_cascade", False)`
96. `django/core/management/commands/flush.py:40:32` (dict.get) — `options.get("inhibit_post_migrate", False)`
97. `django/core/management/commands/inspectdb.py:58:29` (dict.get) — `options.get("table_name_filter")`
98. `django/core/management/commands/inspectdb.py:80:21` (set display) — `{"t"}`
99. `django/core/management/commands/inspectdb.py:141:34` (set) — `set()`
100. `django/core/management/commands/inspectdb.py:194:25` (add) — `used_relations.add(rel_to)`
101. `django/core/management/commands/inspectdb.py:349:26` (set display) — `{"CharField", "TextField"}`
102. `django/core/management/commands/loaddata.py:147:23` (set) — `set()`
103. `django/core/management/commands/loaddata.py:366:37` (set) — `set(fixture_dirs)`
104. `django/core/management/commands/makemessages.py:329:37` (set) — `set(ignore_patterns)`
105. `django/core/management/commands/makemessages.py:409:23` (set) — `set(locales)`
106. `django/core/management/commands/makemigrations.py:127:22` (set) — `set(app_labels)`
107. `django/core/management/commands/runserver.py:31:33` (set display) — `{"--verbosity", "--traceback"}`
108. `django/core/management/commands/runserver.py:77:25` (set) — `set()`
109. `django/core/management/commands/runserver.py:128:28` (dict.get) — `options.get("shutdown_message", "")`
110. `django/core/management/commands/shell.py:151:24` (dict.get) — `options.get("no_imports")`
111. `django/core/management/commands/showmigrations.py:100:21` (set) — `set()`
112. `django/core/management/commands/showmigrations.py:130:25` (add) — `shown.add(plan_node)`
113. `django/core/management/commands/showmigrations.py:149:16` (set) — `set()`
114. `django/core/management/commands/showmigrations.py:157:21` (add) — `seen.add(migration)`
115. `django/core/management/commands/squashmigrations.py:139:24` (set) — `set()`
116. `django/core/management/commands/squashmigrations.py:154:25` (add) — `dependencies.add(("__setting__", "AUTH_USER_MODEL"))`
117. `django/core/management/commands/squashmigrations.py:156:25` (add) — `dependencies.add(dependency)`
118. `django/core/management/commands/squashmigrations.py:158:21` (add) — `dependencies.add(dependency)`
119. `django/core/management/commands/test.py:57:39` (dict.get) — `options.get("timing", False)`
120. `django/core/management/commands/test.py:58:20` (dict.get) — `options.get("parallel")`
121. `django/core/management/templates.py:122:23` (dict.get) — `options.get("exclude")`
122. `django/core/management/utils.py:53:12` (set) — `set(ext_list)`
123. `django/core/management/utils.py:96:12` (set) — `set()`
124. `django/core/management/utils.py:97:14` (set) — `set()`
125. `django/core/management/utils.py:105:13` (add) — `models.add(model)`
126. `django/core/management/utils.py:111:13` (add) — `apps.add(app_config)`
127. `django/core/serializers/__init__.py:179:14` (set) — `set()`
128. `django/core/serializers/__init__.py:185:13` (add) — `models.add(model)`
129. `django/core/servers/basehttp.py:125:34` (dict.get) — `environ.get("CONTENT_LENGTH")`
130. `django/core/validators.py:155:20` (frozenset) — `frozenset("\t\r\n")`
131. `django/core/validators.py:540:24` (set display) — `{"F", "n", "N"}`
132. `django/db/backends/base/base.py:25:24` (set) — `set()`
133. `django/db/backends/base/creation.py:154:23` (set) — `set()`
134. `django/db/backends/base/features.py:285:33` (set) — `set()`
135. `django/db/backends/base/features.py:389:37` (set) — `set()`
136. `django/db/backends/base/introspection.py:98:18` (set) — `set()`
137. `django/db/backends/base/schema.py:947:23` (set) — `set()`
138. `django/db/backends/base/schema.py:955:24` (set display) — `{"db_comment"}`
139. `django/db/backends/base/schema.py:1660:28` (set) — `set()`
140. `django/db/backends/mysql/base.py:195:24` (set display) — `{ "read uncommitted", "read committed", "repeatable read", "serializable", }`
141. `django/db/backends/mysql/features.py:79:44` (set display) — `{ "db_functions.comparison.test_greatest.GreatestTests." "test_coalesce_workaround", "db_functions.comparison.test_least.LeastTests." "test_coalesce_workaround", }`
142. `django/db/backends/mysql/features.py:86:29` (set display) — `{ "schema.tests.SchemaTests.test_func_index_json_key_transform", }`
143. `django/db/backends/mysql/features.py:90:64` (set display) — `{ "expressions.tests.FTimeDeltaTests.test_durationfield_multiply_divide", }`
144. `django/db/backends/mysql/features.py:94:32` (set display) — `{ "update.tests.AdvancedTests." "test_update_ordered_by_inline_m2m_annotation", "update.tests.AdvancedTests.test_update_ordered_by_m2m_annotation", "update.tests.AdvancedTests.test_update_ordered_by_m2m_annotation_desc", }`
145. `django/db/backends/mysql/features.py:106:67` (set display) — `{ "schema.tests.SchemaTests." "test_alter_not_unique_field_to_primary_key", }`
146. `django/db/backends/mysql/features.py:115:62` (set display) — `{ "queries.test_explain.ExplainTests.test_mysql_analyze", }`
147. `django/db/backends/mysql/features.py:124:81` (set display) — `{ "aggregation.tests.AggregateTestCase." "test_group_by_nested_expression_with_params", }`
148. `django/db/backends/mysql/features.py:134:39` (set display) — `{ "queries.test_qs_combinators.QuerySetSetOperationTests." "test_union_nested" }`
149. `django/db/backends/mysql/features.py:144:32` (set display) — `{ "migrations.test_operations.OperationTests." "test_invalid_generated_field_changes_on_rename_stored", "migrations.test_operations.OperationTests." "test_invalid_generated_field_changes_on_rename_virtual", }`
150. `django/db/backends/mysql/features.py:240:19` (set display) — `{"JSON", "TEXT", "TRADITIONAL"}`
151. `django/db/backends/mysql/introspection.py:275:39` (set display) — `{"PRIMARY KEY", "UNIQUE"}`
152. `django/db/backends/mysql/introspection.py:318:20` (set) — `set(constraint_columns)`
153. `django/db/backends/mysql/introspection.py:318:47` (set display) — `{constraint}`
154. `django/db/backends/mysql/validation.py:14:40` (set display) — `{"STRICT_TRANS_TABLES", "STRICT_ALL_TABLES"}`
155. `django/db/backends/oracle/creation.py:23:16` (dict.get) — `settings_dict.get("SAVED_USER")`
156. `django/db/backends/oracle/creation.py:24:20` (dict.get) — `settings_dict.get("SAVED_PASSWORD")`
157. `django/db/backends/oracle/features.py:79:37` (set display) — `{ # A bug in Django/oracledb with respect to string handling (#23843). "annotations.tests.NonAggregateAnnotationTestCase.test_custom_functions", "annotations.tests.NonAggregateAnnotationTestCase." "test_custom_functions_can_ref_other_functions", }`
158. `django/db/backends/oracle/features.py:92:47` (set display) — `{ "db_functions.text.test_sha224.SHA224Tests.test_basic", "db_functions.text.test_sha224.SHA224Tests.test_transform", }`
159. `django/db/backends/oracle/features.py:97:70` (set display) — `{ "db_functions.datetime.test_extract_trunc.DateFunctionTests." "test_trunc_week_before_1000", "db_functions.datetime.test_extract_trunc." "DateFunctionWithTimeZoneTests.test_trunc_week_before_1000", }`
160. `django/db/backends/oracle/features.py:103:52` (set display) — `{ "expressions.tests.ExpressionOperatorTests.test_lefthand_bitwise_xor", "expressions.tests.ExpressionOperatorTests." "test_lefthand_bitwise_xor_null", "expressions.tests.ExpressionOperatorTests." "test_lefthand_bitwise_xor_right_null", }`
161. `django/db/backends/oracle/features.py:110:74` (set display) — `{ "expressions_window.tests.WindowFunctionTests." "test_row_number_no_ordering", "prefetch_related.tests.PrefetchLimitTests.test_empty_order", }`
162. `django/db/backends/oracle/features.py:115:88` (set display) — `{ "migrations.test_operations.OperationTests." "test_alter_field_pk_fk_db_collation", }`
163. `django/db/backends/oracle/features.py:119:66` (set display) — `{ "generic_relations_regress.tests.GenericRelationTests." "test_textlink_filter", }`
164. `django/db/backends/oracle/features.py:123:66` (set display) — `{ "lookup.tests.LookupQueryingTests.test_aggregate_combined_lookup", }`
165. `django/db/backends/oracle/features.py:130:79` (set display) — `{ "model_fields.test_jsonfield.TestQuerying." "test_usage_in_subquery", }`
166. `django/db/backends/oracle/features.py:139:72` (set display) — `{ "backends.base.test_base.ConnectionHealthChecksTests." "test_health_checks_enabled", "backends.base.test_base.ConnectionHealthChecksTests." "test_health_checks_enabled_errors_occurred", "backends.base.test_base.ConnectionHealthChecksTests." "test_health_checks_disabled", "backends.base.test_base.ConnectionHealthChecksTests." "test_set_autocommit_health_checks_enabled", "servers.tests.LiveServerTestCloseConnectionTest." "test_closes_connections", "backends.oracle.tests.TransactionalTests." "test_password_with_at_sign", }`
167. `django/db/backends/oracle/features.py:159:64` (set display) — `{ "backends.oracle.tests.TransactionalTests." "test_hidden_no_data_found_exception" }`
168. `django/db/backends/oracle/operations.py:475:23` (set) — `set()`
169. `django/db/backends/oracle/operations.py:486:17` (add) — `constraints.add((foreign_table, constraint))`
170. `django/db/backends/oracle/schema.py:173:28` (set display) — `{"AutoField", "BigAutoField", "SmallAutoField"}`
171. `django/db/backends/postgresql/client.py:14:16` (dict.get) — `settings_dict.get("HOST")`
172. `django/db/backends/postgresql/client.py:15:16` (dict.get) — `settings_dict.get("PORT")`
173. `django/db/backends/postgresql/client.py:16:18` (dict.get) — `settings_dict.get("NAME")`
174. `django/db/backends/postgresql/client.py:17:16` (dict.get) — `settings_dict.get("USER")`
175. `django/db/backends/postgresql/client.py:18:18` (dict.get) — `settings_dict.get("PASSWORD")`
176. `django/db/backends/postgresql/client.py:19:20` (dict.get) — `options.get("passfile")`
177. `django/db/backends/postgresql/client.py:20:19` (dict.get) — `options.get("service")`
178. `django/db/backends/postgresql/client.py:21:19` (dict.get) — `options.get("sslmode")`
179. `django/db/backends/postgresql/client.py:22:23` (dict.get) — `options.get("sslrootcert")`
180. `django/db/backends/postgresql/client.py:23:19` (dict.get) — `options.get("sslcert")`
181. `django/db/backends/postgresql/client.py:24:18` (dict.get) — `options.get("sslkey")`
182. `django/db/backends/postgresql/features.py:60:33` (set display) — `{"JSON", "TEXT", "XML", "YAML"}`
183. `django/db/backends/postgresql/features.py:82:47` (set display) — `{ "indexes.tests.SchemaIndexesNotPostgreSQLTests." "test_create_index_ignores_opclasses", }`
184. `django/db/backends/postgresql/features.py:86:53` (set display) — `{ "lookup.tests.LookupTests.test_textfield_exact_null", }`
185. `django/db/backends/postgresql/features.py:93:57` (set display) — `{ "backends.base.test_base.ConnectionHealthChecksTests." "test_health_checks_enabled", "backends.base.test_base.ConnectionHealthChecksTests." "test_set_autocommit_health_checks_enabled", }`
186. `django/db/backends/postgresql/features.py:104:87` (set display) — `{ "backends.base.test_base.ExecuteWrapperTests." "test_wrapper_debug", }`
187. `django/db/backends/postgresql/features.py:114:29` (set) — `set()`
188. `django/db/backends/postgresql/features.py:117:17` (set display) — `{ # Parameters passed to expressions in SELECT and GROUP BY # clauses are not recognized as the same values when using # server-side binding cursors (#34255). "aggregation.tests.AggregateTestCase." "test_group_by_nested_expression_with_params", }`
189. `django/db/backends/postgresql/features.py:130:32` (dict.get) — `options.get("server_side_binding")`
190. `django/db/backends/postgresql/operations.py:31:23` (frozenset) — `frozenset( [ "ANALYZE", "BUFFERS", "COSTS", "GENERIC_PLAN", "MEMORY", "SETTINGS", "SERIALIZE", "SUMMARY", "TIMING", "VERBOSE", "WAL", ] )`
191. `django/db/backends/postgresql/operations.py:375:37` (set display) — `{"TEXT", "BINARY"}`
192. `django/db/backends/postgresql/schema.py:175:28` (set display) — `{ "AutoField", "BigAutoField", "SmallAutoField", }`
193. `django/db/backends/sqlite3/base.py:144:25` (frozenset) — `frozenset(["DEFERRED", "EXCLUSIVE", "IMMEDIATE"])`
194. `django/db/backends/sqlite3/features.py:49:37` (set display) — `{ # The django_format_dtdelta() function doesn't properly handle mixed # Date/DateTime fields and timedeltas. "expressions.tests.FTimeDeltaTests.test_mixed_comparisons1", }`
195. `django/db/backends/sqlite3/features.py:62:71` (set display) — `{ "model_fields.test_decimalfield.DecimalFieldTests." "test_fetch_from_db_without_float_rounding", }`
196. `django/db/backends/sqlite3/features.py:66:70` (set display) — `{ "schema.tests.SchemaTests.test_unique_no_unnecessary_fk_drops", "schema.tests.SchemaTests.test_unique_and_reverse_m2m", "schema.tests.SchemaTests." "test_alter_field_default_doesnt_perform_queries", "schema.tests.SchemaTests." "test_rename_column_renames_deferred_sql_references", }`
197. `django/db/backends/sqlite3/features.py:74:71` (set display) — `{ "db_functions.math.test_round.RoundTests." "test_null_with_negative_precision", "db_functions.math.test_round.RoundTests." "test_decimal_with_negative_precision", "db_functions.math.test_round.RoundTests." "test_float_with_negative_precision", "db_functions.math.test_round.RoundTests." "test_integer_with_negative_precision", }`
198. `django/db/backends/sqlite3/features.py:84:64` (set display) — `{ "backends.base.test_base.ExecuteWrapperTests.test_wrapper_debug", }`
199. `django/db/backends/sqlite3/features.py:92:43` (set display) — `{ "servers.test_liveserverthread.LiveServerThreadTest." "test_closes_connections", "servers.tests.LiveServerTestCloseConnectionTest." "test_closes_connections", }`
200. `django/db/backends/sqlite3/features.py:99:38` (set display) — `{ "test_utils.tests.AssertNumQueriesUponConnectionTests." "test_ignores_connection_configuration_queries", }`
201. `django/db/backends/sqlite3/features.py:109:39` (set display) — `{ "servers.tests.LiveServerInMemoryDatabaseLockTest." "test_in_memory_database_lock", }`
202. `django/db/backends/sqlite3/features.py:114:41` (set display) — `{ "backends.sqlite.test_creation.TestDbSignatureTests." "test_get_test_db_clone_settings_not_supported", }`
203. `django/db/backends/sqlite3/features.py:124:33` (set display) — `{ "model_fields.test_jsonfield.TestQuerying." "test_lookups_special_chars_double_quotes", }`
204. `django/db/backends/sqlite3/introspection.py:64:45` (set display) — `{ "BigIntegerField", "IntegerField", "SmallIntegerField", }`
205. `django/db/backends/sqlite3/introspection.py:98:24` (set) — `set()`
206. `django/db/backends/sqlite3/introspection.py:115:21` (add) — `json_columns.add(column)`
207. `django/db/backends/sqlite3/operations.py:29:33` (frozenset) — `frozenset(["null", "false", "true"])`
208. `django/db/backends/sqlite3/schema.py:395:30` (set) — `set()`
209. `django/db/backends/utils.py:22:24` (frozenset) — `frozenset(["fetchone", "fetchmany", "fetchall", "nextset"])`
210. `django/db/migrations/autodetector.py:151:31` (set) — `set()`
211. `django/db/migrations/autodetector.py:152:31` (set) — `set()`
212. `django/db/migrations/autodetector.py:153:35` (set) — `set()`
213. `django/db/migrations/autodetector.py:154:31` (set) — `set()`
214. `django/db/migrations/autodetector.py:155:31` (set) — `set()`
215. `django/db/migrations/autodetector.py:156:35` (set) — `set()`
216. `django/db/migrations/autodetector.py:318:32` (set) — `set()`
217. `django/db/migrations/autodetector.py:321:46` (set) — `set()`
218. `django/db/migrations/autodetector.py:770:39` (set) — `set(dependencies)`
219. `django/db/migrations/autodetector.py:990:35` (set) — `set(dependencies)`
220. `django/db/migrations/autodetector.py:1381:33` (set) — `set(kwargs)`
221. `django/db/migrations/autodetector.py:1381:48` (set display) — `{"name", "fields"}`
222. `django/db/migrations/autodetector.py:1664:22` (set) — `set()`
223. `django/db/migrations/autodetector.py:1668:25` (set) — `set(new_value)`
224. `django/db/migrations/autodetector.py:1668:58` (set) — `set()`
225. `django/db/migrations/autodetector.py:1936:60` (set) — `set()`
226. `django/db/migrations/autodetector.py:1937:25` (set) — `set(app_labels)`
227. `django/db/migrations/autodetector.py:1941:33` (set) — `set(required_apps)`
228. `django/db/migrations/graph.py:17:25` (set) — `set()`
229. `django/db/migrations/graph.py:18:24` (set) — `set()`
230. `django/db/migrations/graph.py:131:20` (set) — `set(replaced)`
231. `django/db/migrations/graph.py:176:26` (set) — `set()`
232. `django/db/migrations/graph.py:177:34` (set) — `set()`
233. `django/db/migrations/graph.py:181:17` (add) — `replaced_nodes.add(replaced_node)`
234. `django/db/migrations/graph.py:223:23` (set) — `set()`
235. `django/db/migrations/graph.py:230:17` (add) — `visited_set.add(node)`
236. `django/db/migrations/graph.py:245:17` (set) — `set()`
237. `django/db/migrations/graph.py:250:17` (add) — `roots.add(node)`
238. `django/db/migrations/graph.py:261:18` (set) — `set()`
239. `django/db/migrations/graph.py:266:17` (add) — `leaves.add(node)`
240. `django/db/migrations/loader.py:76:32` (set) — `set()`
241. `django/db/migrations/loader.py:77:30` (set) — `set()`
242. `django/db/migrations/loader.py:286:63` (set) — `set()`
243. `django/db/migrations/loader.py:289:65` (set) — `set()`
244. `django/db/migrations/loader.py:345:28` (set) — `set()`
245. `django/db/migrations/loader.py:348:17` (add) — `conflicting_apps.add(app_label)`
246. `django/db/migrations/loader.py:349:45` (set) — `set()`
247. `django/db/migrations/operations/models.py:12:17` (set) — `set()`
248. `django/db/migrations/operations/models.py:18:9` (add) — `used_vals.add(val)`
249. `django/db/migrations/operations/models.py:106:21` (set) — `set()`
250. `django/db/migrations/operations/models.py:307:41` (dict.get) — `options.get("order_with_respect_to")`
251. `django/db/migrations/operations/models.py:326:30` (dict.get) — `options.get(option_name)`
252. `django/db/migrations/operations/models.py:335:41` (dict.get) — `options.get("order_with_respect_to")`
253. `django/db/migrations/operations/models.py:719:67` (set) — `set()`
254. `django/db/migrations/operations/models.py:720:65` (set) — `set()`
255. `django/db/migrations/questioner.py:24:49` (set) — `set()`
256. `django/db/migrations/serializer.py:48:19` (set) — `set()`
257. `django/db/migrations/serializer.py:65:34` (set) — `set()`
258. `django/db/migrations/serializer.py:77:34` (set display) — `{"import datetime"}`
259. `django/db/migrations/serializer.py:87:34` (set) — `set(imports)`
260. `django/db/migrations/serializer.py:92:34` (set display) — `{"from decimal import Decimal"}`
261. `django/db/migrations/serializer.py:114:23` (set display) — `{"from django.db import models"}`
262. `django/db/migrations/serializer.py:127:19` (set) — `set()`
263. `django/db/migrations/serializer.py:164:54` (set) — `set()`
264. `django/db/migrations/serializer.py:225:19` (set) — `set()`
265. `django/db/migrations/serializer.py:272:55` (set display) — `{"import pathlib"}`
266. `django/db/migrations/serializer.py:305:57` (set display) — `{ "from django.conf import settings" }`
267. `django/db/migrations/serializer.py:325:32` (set) — `set(imports)`
268. `django/db/migrations/serializer.py:329:45` (set) — `set()`
269. `django/db/migrations/serializer.py:338:46` (set display) — `{"import uuid"}`
270. `django/db/migrations/state.py:40:29` (set) — `set()`
271. `django/db/migrations/state.py:79:12` (set) — `set()`
272. `django/db/migrations/state.py:88:9` (add) — `seen.add((rel_app_label, rel_model_name))`
273. `django/db/migrations/state.py:104:25` (set) — `set()`
274. `django/db/migrations/state.py:152:21` (set) — `set()`
275. `django/db/migrations/state.py:374:26` (set) — `set()`
276. `django/db/migrations/state.py:392:33` (set) — `set()`
277. `django/db/migrations/state.py:416:9` (add) — `related_models.add((app_label, model_name))`
278. `django/db/migrations/state.py:427:30` (set) — `set()`
279. `django/db/migrations/state.py:656:83` (set) — `set()`
280. `django/db/migrations/state.py:860:14` (dict.get) — `options.get("order_with_respect_to")`
281. `django/db/migrations/state.py:895:25` (set) — `set()`
282. `django/db/migrations/writer.py:74:19` (set) — `set()`
283. `django/db/migrations/writer.py:136:19` (set) — `set()`
284. `django/db/migrations/writer.py:154:17` (add) — `imports.add("from django.conf import settings")`
285. `django/db/migrations/writer.py:163:29` (set) — `set()`
286. `django/db/migrations/writer.py:173:13` (discard) — `imports.discard("from django.db import models")`
287. `django/db/migrations/writer.py:174:13` (add) — `imports.add("from django.db import migrations, models")`
288. `django/db/migrations/writer.py:176:13` (add) — `imports.add("from django.db import migrations")`
289. `django/db/models/base.py:250:32` (set) — `set()`
290. `django/db/models/base.py:703:22` (set) — `set(fields)`
291. `django/db/models/base.py:875:29` (frozenset) — `frozenset(update_fields)`
292. `django/db/models/base.py:893:27` (set) — `set()`
293. `django/db/models/base.py:900:33` (frozenset) — `frozenset(loaded_fields)`
294. `django/db/models/base.py:1347:23` (set) — `set()`
295. `django/db/models/base.py:1419:23` (set) — `set()`
296. `django/db/models/base.py:1642:23` (set) — `set()`
297. `django/db/models/base.py:1644:23` (set) — `set(exclude)`
298. `django/db/models/base.py:1662:21` (add) — `exclude.add(name)`
299. `django/db/models/base.py:1672:21` (add) — `exclude.add(name)`
300. `django/db/models/base.py:1687:23` (set) — `set()`
301. `django/db/models/base.py:1717:25` (dict.get) — `kwargs.get("databases")`
302. `django/db/models/base.py:2162:22` (set) — `set()`
303. `django/db/models/constraints.py:99:18` (set) — `set()`
304. `django/db/models/constraints.py:103:17` (add) — `fields.add(field_name)`
305. `django/db/models/constraints.py:225:26` (set) — `set()`
306. `django/db/models/constraints.py:471:22` (set) — `set()`
307. `django/db/models/deletion.py:415:27` (set) — `set()`
308. `django/db/models/expressions.py:435:16` (set) — `set()`
309. `django/db/models/expressions.py:791:35` (set display) — `{lhs_type, rhs_type}`
310. `django/db/models/expressions.py:795:31` (set display) — `{"DateField", "DateTimeField", "TimeField"}`
311. `django/db/models/expressions.py:847:34` (set display) — `{ "DecimalField", "DurationField", "FloatField", "IntegerField", }`
312. `django/db/models/fields/__init__.py:635:29` (set display) — `{"choices", "validators"}`
313. `django/db/models/fields/__init__.py:1220:21` (dict.get) — `kwargs.get("databases")`
314. `django/db/models/fields/__init__.py:1993:12` (dict.get) — `kwargs.get("max_length")`
315. `django/db/models/fields/__init__.py:2263:12` (dict.get) — `kwargs.get("max_length")`
316. `django/db/models/fields/__init__.py:2422:12` (dict.get) — `kwargs.get("max_length")`
317. `django/db/models/fields/__init__.py:2453:21` (dict.get) — `kwargs.get("databases")`
318. `django/db/models/fields/__init__.py:2650:12` (dict.get) — `kwargs.get("max_length")`
319. `django/db/models/fields/composite.py:57:20` (set) — `set(args)`
320. `django/db/models/fields/composite.py:62:12` (dict.get) — `kwargs.get("default", NOT_PROVIDED)`
321. `django/db/models/fields/composite.py:64:12` (dict.get) — `kwargs.get("db_default", NOT_PROVIDED)`
322. `django/db/models/fields/composite.py:66:12` (dict.get) — `kwargs.get("db_column", None)`
323. `django/db/models/fields/files.py:306:12` (dict.get) — `kwargs.get("max_length")`
324. `django/db/models/fields/generated.py:23:12` (dict.get) — `kwargs.get("default", NOT_PROVIDED)`
325. `django/db/models/fields/generated.py:25:12` (dict.get) — `kwargs.get("db_default", NOT_PROVIDED)`
326. `django/db/models/fields/generated.py:70:21` (dict.get) — `kwargs.get("databases")`
327. `django/db/models/fields/json.py:48:21` (dict.get) — `kwargs.get("databases")`
328. `django/db/models/fields/related.py:661:21` (frozenset) — `frozenset(ut)`
329. `django/db/models/fields/related.py:2049:12` (dict.get) — `defaults.get("initial")`
330. `django/db/models/fields/related_descriptors.py:900:27` (set) — `set()`
331. `django/db/models/fields/related_descriptors.py:1427:26` (set) — `set()`
332. `django/db/models/fields/related_descriptors.py:1443:21` (add) — `target_ids.add(target_id)`
333. `django/db/models/fields/related_descriptors.py:1585:23` (set) — `set()`
334. `django/db/models/fields/related_descriptors.py:1589:21` (add) — `old_ids.add(fk_val)`
335. `django/db/models/fields/related_descriptors.py:1591:21` (add) — `old_ids.add(obj)`
336. `django/db/models/functions/comparison.py:22:23` (set display) — `{"datetime", "time"}`
337. `django/db/models/indexes.py:251:38` (set) — `set(wrapper_types)`
338. `django/db/models/options.py:91:26` (set display) — `{ "fields", "many_to_many", "concrete_fields", "local_concrete_fields", "_non_pk_concrete_field_names", "_reverse_one_to_one_field_names", "_forward_fields_map", "managers", "managers_map", "base_manager", "default_manager", }`
339. `django/db/models/options.py:104:26` (set display) — `{"related_objects", "fields_map", "_relation_tree"}`
340. `django/db/models/options.py:448:25` (set) — `set()`
341. `django/db/models/options.py:916:29` (set) — `set()`
342. `django/db/models/options.py:935:25` (add) — `parent_fields.add(obj)`
343. `django/db/models/options.py:994:17` (set) — `set()`
344. `django/db/models/options.py:995:16` (set) — `set()`
345. `django/db/models/options.py:1003:16` (frozenset) — `frozenset(names)`
346. `django/db/models/options.py:1019:16` (frozenset) — `frozenset(names)`
347. `django/db/models/query.py:45:28` (frozenset) — `frozenset(["_connector", "_negated"])`
348. `django/db/models/query.py:654:37` (frozenset) — `frozenset(kwargs)`
349. `django/db/models/query.py:998:29` (set) — `set(update_defaults)`
350. `django/db/models/query.py:2320:20` (set) — `set()`
351. `django/db/models/query.py:2321:28` (set) — `set()`
352. `django/db/models/query.py:2429:17` (add) — `followed_descriptors.add(descriptor)`
353. `django/db/models/sql/compiler.py:136:25` (set) — `set()`
354. `django/db/models/sql/compiler.py:174:16` (set) — `set()`
355. `django/db/models/sql/compiler.py:195:17` (add) — `seen.add((sql, params_hash))`
356. `django/db/models/sql/compiler.py:489:16` (set) — `set()`
357. `django/db/models/sql/compiler.py:536:13` (add) — `seen.add((without_ordering, params_hash))`
358. `django/db/models/sql/compiler.py:676:24` (set) — `set()`
359. `django/db/models/sql/compiler.py:1092:44` (set) — `set()`
360. `django/db/models/sql/compiler.py:1212:24` (set) — `set()`
361. `django/db/models/sql/compiler.py:1293:17` (add) — `fields_found.add(related_field_name)`
362. `django/db/models/sql/compiler.py:1348:21` (add) — `fields_found.add(name)`
363. `django/db/models/sql/compiler.py:1393:32` (set) — `set(requested)`
364. `django/db/models/sql/query.py:64:16` (set) — `set()`
365. `django/db/models/sql/query.py:227:20` (frozenset) — `frozenset([alias_prefix])`
366. `django/db/models/sql/query.py:291:25` (frozenset) — `frozenset()`
367. `django/db/models/sql/query.py:312:29` (set) — `set()`
368. `django/db/models/sql/query.py:432:32` (set) — `set()`
369. `django/db/models/sql/query.py:550:39` (set) — `set()`
370. `django/db/models/sql/query.py:560:29` (add) — `annotation_mask.add(annotation_alias)`
371. `django/db/models/sql/query.py:716:39` (set display) — `{initial_alias}`
372. `django/db/models/sql/query.py:734:17` (set) — `set()`
373. `django/db/models/sql/query.py:739:21` (set) — `set()`
374. `django/db/models/sql/query.py:750:17` (add) — `rhs_votes.add(new_alias)`
375. `django/db/models/sql/query.py:792:29` (set) — `set()`
376. `django/db/models/sql/query.py:1000:16` (set) — `set(change_map)`
377. `django/db/models/sql/query.py:1166:33` (set) — `set(reuse)`
378. `django/db/models/sql/query.py:1166:46` (set display) — `{alias}`
379. `django/db/models/sql/query.py:1224:77` (set display) — `{alias}`
380. `django/db/models/sql/query.py:2430:34` (frozenset) — `frozenset()`
381. `django/db/models/sql/query.py:2454:32` (set) — `set(field_names)`
382. `django/db/models/sql/query.py:2468:23` (set) — `set(field_names)`
383. `django/db/models/sql/query.py:2479:37` (frozenset) — `frozenset(field_names)`
384. `django/db/models/sql/query.py:2486:43` (set) — `set(names)`
385. `django/db/models/sql/query.py:2512:38` (set) — `set(names)`
386. `django/db/models/sql/query.py:2772:22` (set) — `set()`
387. `django/db/models/sql/query.py:2773:21` (set) — `set()`
388. `django/db/models/sql/query.py:2788:17` (add) — `to_promote.add(table)`
389. `django/db/models/sql/query.py:2802:17` (add) — `to_demote.add(table)`
390. `django/db/models/sql/where.py:241:16` (set) — `set()`
391. `django/db/transaction.py:330:37` (set display) — `{using}`
392. `django/db/utils.py:122:38` (set display) — `{"base", "dummy"}`
393. `django/forms/fields.py:320:12` (dict.get) — `kwargs.get("localize")`
394. `django/forms/fields.py:1265:20` (dict.get) — `kwargs.get("localize", False)`
395. `django/forms/models.py:397:19` (set) — `set()`
396. `django/forms/models.py:669:21` (set) — `set()`
397. `django/forms/models.py:805:29` (set) — `set()`
398. `django/forms/models.py:806:27` (set) — `set()`
399. `django/forms/models.py:825:25` (set) — `set()`
400. `django/forms/models.py:860:21` (add) — `seen_data.add(row_data)`
401. `django/forms/models.py:863:25` (set) — `set()`
402. `django/forms/models.py:894:21` (add) — `seen_data.add(data)`
403. `django/forms/models.py:1183:16` (dict.get) — `kwargs.get("to_field")`
404. `django/forms/models.py:1632:21` (frozenset) — `frozenset(value)`
405. `django/http/multipartparser.py:44:15` (frozenset) — `frozenset([FIELD, RAW])`
406. `django/http/multipartparser.py:403:25` (set display) — `{"", ".", ".."}`
407. `django/http/request.py:512:26` (set display) — `{"CONTENT_TYPE", "CONTENT_LENGTH"}`
408. `django/template/autoreload.py:15:13` (set) — `set()`
409. `django/template/defaultfilters.py:142:24` (set display) — `{"gu", "ug"}`
410. `django/template/defaulttags.py:853:21` (frozenset) — `frozenset((" ", '"', "'", FILTER_SEPARATOR))`
411. `django/template/loader_tags.py:351:24` (dict.get) — `options.get("only", False)`
412. `django/templatetags/i18n.py:409:12` (set) — `set()`
413. `django/templatetags/i18n.py:410:23` (set display) — `{"as", "noop"}`
414. `django/templatetags/i18n.py:451:9` (add) — `seen.add(option)`
415. `django/templatetags/i18n.py:558:15` (dict.get) — `options.get("trimmed", False)`
416. `django/test/html.py:15:22` (set display) — `{ "allowfullscreen", "async", "autofocus", "autoplay", "checked", "controls", "default", "defer ", "disabled", "formnovalidate", "hidden", "ismap", "itemscope", "loop", "multiple", "muted", "nomodule", "novalidate", "open", "playsinline", "readonly", "required", "reversed", "selected", # Attributes for deprecated tags. "truespeed", }`
417. `django/test/runner.py:339:25` (set display) — `{"addError", "addFailure", "addSubTest", "addUnexpectedSuccess"}`
418. `django/test/runner.py:379:50` (set display) — `{"fork", "spawn"}`
419. `django/test/runner.py:1078:30` (set) — `set(databases)`
420. `django/test/selenium.py:197:32` (set display) — `{"chrome", "edge"}`
421. `django/test/selenium.py:260:31` (set display) — `{"screenshot"}`
422. `django/test/selenium.py:260:74` (set) — `set()`
423. `django/test/signals.py:23:29` (set display) — `{"DATABASES"}`
424. `django/test/signals.py:72:19` (set display) — `{"TIME_ZONE", "USE_TZ"}`
425. `django/test/signals.py:93:19` (set display) — `{ "TEMPLATES", "DEBUG", "INSTALLED_APPS", }`
426. `django/test/signals.py:145:19` (set display) — `{"LANGUAGES", "LANGUAGE_CODE", "LOCALE_PATHS"}`
427. `django/test/signals.py:150:19` (set display) — `{"LANGUAGES", "LOCALE_PATHS"}`
428. `django/test/signals.py:185:19` (set display) — `{ "STATIC_ROOT", "STATIC_URL", }`
429. `django/test/signals.py:196:19` (set display) — `{ "STATICFILES_DIRS", "STATIC_ROOT", }`
430. `django/test/testcases.py:213:17` (set) — `set()`
431. `django/test/testcases.py:240:20` (frozenset) — `frozenset(connections)`
432. `django/test/testcases.py:1106:17` (set display) — `{DEFAULT_DB_ALIAS}`
433. `django/test/utils.py:276:26` (set) — `set()`
434. `django/test/utils.py:283:20` (set) — `set()`
435. `django/test/utils.py:620:43` (set) — `set()`
436. `django/test/utils.py:625:47` (set) — `set()`
437. `django/test/utils.py:979:34` (set) — `set(tags)`
438. `django/urls/resolvers.py:511:31` (set) — `set()`
439. `django/urls/resolvers.py:760:24` (set) — `set(kwargs)`
440. `django/urls/resolvers.py:766:28` (dict.get) — `kwargs.get(k, v)`
441. `django/utils/autoreload.py:119:44` (frozenset) — `frozenset(_error_files)`
442. `django/utils/autoreload.py:153:15` (set) — `set()`
443. `django/utils/autoreload.py:168:9` (add) — `results.add(resolved_path)`
444. `django/utils/autoreload.py:169:12` (frozenset) — `frozenset(results)`
445. `django/utils/autoreload.py:280:28` (set) — `set()`
446. `django/utils/autoreload.py:409:22` (set) — `set()`
447. `django/utils/autoreload.py:418:13` (add) — `seen_files.add(file)`
448. `django/utils/cache.py:95:26` (set display) — `{True}`
449. `django/utils/formats.py:31:19` (frozenset) — `frozenset( [ "DECIMAL_SEPARATOR", "THOUSAND_SEPARATOR", "NUMBER_GROUPING", "FIRST_DAY_OF_WEEK", "MONTH_DAY_FORMAT", "TIME_FORMAT", "DATE_FORMAT", "DATETIME_FORMAT", "SHORT_DATE_FORMAT", "SHORT_DATETIME_FORMAT", "YEAR_MONTH_FORMAT", "DATE_INPUT_FORMATS", "TIME_INPUT_FORMATS", "DATETIME_INPUT_FORMATS", ] )`
450. `django/utils/html.py:21:17` (frozenset) — `frozenset( ( "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr", # Deprecated tags. "frame", "spacer", ) )`
451. `django/utils/http.py:262:25` (set) — `set()`
452. `django/utils/http.py:264:25` (set display) — `{allowed_hosts}`
453. `django/utils/module_loading.py:50:19` (dict.get) — `kwargs.get("register_to")`
454. `django/utils/text.py:276:13` (set display) — `{"", ".", ".."}`
455. `django/views/generic/dates.py:227:27` (set display) — `{"%W", "%V"}`
456. `django/views/i18n.py:119:20` (dict.get) — `kwargs.get("packages", "")`
457. `django/views/i18n.py:182:21` (set) — `set()`
458. `django/views/i18n.py:194:17` (add) — `seen_keys.add(key)`
459. `django/contrib/admin/checks.py:542:25` (f-string) — `f"The value of '{label}' cannot include the ManyToManyField " f"'{field_name}', because that field manually specifies a " f"relationship model."`
460. `django/contrib/admin/checks.py:936:21` (f-string) — `f"The value of '{label}' must not be a many-to-many field or a " f"reverse foreign key."`
461. `django/contrib/admin/filters.py:141:24` (f-string) — `f"{i}__c"`
462. `django/contrib/admin/filters.py:158:47` (f-string) — `f"{i}__c"`
463. `django/contrib/admin/filters.py:159:29` (f-string) — `f"{title} ({count})"`
464. `django/contrib/admin/filters.py:161:29` (f-string) — `f"{title} (-)"`
465. `django/contrib/admin/filters.py:277:13` (f-string) — `f"{pk_val}__c"`
466. `django/contrib/admin/filters.py:301:38` (f-string) — `f"{pk_val}__c"`
467. `django/contrib/admin/filters.py:302:23` (f-string) — `f"{val} ({count})"`
468. `django/contrib/admin/filters.py:315:31` (f-string) — `f"{empty_title} ({count})"`
469. `django/contrib/admin/filters.py:372:29` (f-string) — `f"{title} ({count})"`
470. `django/contrib/admin/filters.py:384:27` (f-string) — `f"{display} ({count})"`
471. `django/contrib/admin/filters.py:414:13` (f-string) — `f"{i}__c"`
472. `django/contrib/admin/filters.py:438:38` (f-string) — `f"{i}__c"`
473. `django/contrib/admin/filters.py:439:25` (f-string) — `f"{title} ({count})"`
474. `django/contrib/admin/filters.py:537:13` (f-string) — `f"{i}__c"`
475. `django/contrib/admin/filters.py:547:38` (f-string) — `f"{i}__c"`
476. `django/contrib/admin/filters.py:548:25` (f-string) — `f"{title} ({count})"`
477. `django/contrib/admin/filters.py:589:13` (f-string) — `f"{i}__c"`
478. `django/contrib/admin/filters.py:615:38` (f-string) — `f"{i}__c"`
479. `django/contrib/admin/filters.py:618:31` (f-string) — `f"{empty_title} ({count})"`
480. `django/contrib/admin/filters.py:626:28` (f-string) — `f"{val} ({count})"`
481. `django/contrib/admin/filters.py:709:29` (f-string) — `f"{title} ({count})"`
482. `django/contrib/admin/options.py:1209:36` (f-string) — `f"{alias_name}_str"`
483. `django/contrib/admin/templatetags/admin_list.py:104:25` (f-string) — `f'<input type="checkbox" id="action-toggle" ' f'aria-label="{aria_label}">'`
484. `django/contrib/admin/views/main.py:194:54` (f-string) — `f"Filtering by {key} not allowed"`
485. `django/contrib/admin/widgets.py:348:50` (f-string) — `f"{TO_FIELD_VAR}={related_field_name}"`
486. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:78:25` (f-string) — `"Some content types in your database are stale and can be " "deleted.\n" "Any objects that depend on these content types will also be " "deleted.\n" "The content types and dependent objects that would be deleted " "are:\n\n" f"{content_type_display}\n\n" "This list doesn't include any cascade deletions to data " "outside of Django\n" "models (uncommon).\n\n" "Are you sure you want to delete these content types?\n" "If you're unsure, answer 'no'."`
487. `django/contrib/gis/db/backends/mysql/schema.py:41:21` (f-string) — `f"Cannot create SPATIAL INDEX {sql}. Only MyISAM, Aria, and InnoDB " f"support them."`
488. `django/contrib/gis/db/backends/postgis/operations.py:56:33` (f-string) — `f"Band index must be an integer, but got {name!r}."`
489. `django/contrib/gis/db/backends/postgis/operations.py:70:33` (f-string) — `f"Band index must be an integer, but got {name!r}."`
490. `django/contrib/gis/gdal/geometries.py:290:30` (f-string) — `f"Input to 'set_3d' must be a boolean, got '{value!r}'."`
491. `django/contrib/gis/gdal/geometries.py:305:17` (f-string) — `f"Input to 'set_measured' must be a boolean, got '{value!r}'."`
492. `django/contrib/gis/geoip2.py:122:35` (f-string) — `f"Unable to handle database edition: {database_type}"`
493. `django/contrib/gis/measure.py:246:34` (f-string) — `f"Unknown unit type: {unit_str}"`
494. `django/contrib/postgres/fields/array.py:361:20` (f-string) — `f"({lhs})[%s:]"`
495. `django/contrib/postgres/fields/array.py:363:20` (f-string) — `f"({lhs})[%s:%s]"`
496. `django/contrib/postgres/operations.py:205:21` (f-string) — `f"{option}={value}"`
497. `django/contrib/postgres/search.py:323:48` (f-string) — `f"{option}=%s"`
498. `django/contrib/sitemaps/__init__.py:157:39` (f-string) — `f"/{lang_code}/"`
499. `django/contrib/staticfiles/checks.py:6:5` (f-string) — `f"The STORAGES setting must define a '{STATICFILES_STORAGE_ALIAS}' storage."`
500. `django/contrib/staticfiles/finders.py:22:49` (f-string) — `f"{class_name}.find"`
