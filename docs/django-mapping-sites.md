# 500 additional Django mapping and loop sites

Django 5.2.15. Each entry identifies a tested expression or loop header by file, line and one-based UTF-8 byte column. The harness supplies representative operands and compares outputs and post-call state with CPython.

1. `django/conf/__init__.py:120:28` (items) — `options.items()`
2. `django/contrib/admin/checks.py:1203:9` (unpack) — `for func, name, _ in actions:`
3. `django/contrib/admin/checks.py:1223:28` (items) — `names.items()`
4. `django/contrib/admin/checks.py:70:5` (unpack) — `for app_name, error_code in app_dependencies:`
5. `django/contrib/admin/filters.py:183:25` (pop) — `params.pop(p)`
6. `django/contrib/admin/filters.py:468:34` (items) — `params.items()`
7. `django/contrib/admin/filters.py:545:65` (items) — `param_dict.items()`
8. `django/contrib/admin/helpers.py:52:45` (items) — `prepopulated_fields.items()`
9. `django/contrib/admin/helpers.py:568:33` (values) — `errors_in_inline_form.values()`
10. `django/contrib/admin/options.py:1192:13` (enumerate) — `for i, path_part in enumerate(lookup_fields):`
11. `django/contrib/admin/options.py:159:13` (setdefault) — `overrides.setdefault(k, {})`
12. `django/contrib/admin/options.py:1650:9` (pop) — `data.pop("index", None)`
13. `django/contrib/admin/options.py:1780:9` (zip) — `for inline, formset in zip(inline_instances, formsets):`
14. `django/contrib/admin/options.py:2449:22` (pop) — `kwargs.pop("fields")`
15. `django/contrib/admin/options.py:798:22` (pop) — `kwargs.pop("fields")`
16. `django/contrib/admin/sites.py:485:35` (items) — `models.items()`
17. `django/contrib/admin/sites.py:496:28` (values) — `perms.values()`
18. `django/contrib/admin/sites.py:549:27` (values) — `app_dict.values()`
19. `django/contrib/admin/templatetags/admin_list.py:149:22` (items) — `ordering_field_columns.items()`
20. `django/contrib/admin/templatetags/admin_list.py:400:37` (items) — `date_range.items()`
21. `django/contrib/admin/utils.py:118:5` (unpack) — `for name, opts in fieldsets:`
22. `django/contrib/admin/utils.py:24:38` (items) — `QUOTE_MAP.items()`
23. `django/contrib/admin/utils.py:82:35` (items) — `parameters.items()`
24. `django/contrib/admin/views/main.py:190:32` (items) — `lookup_params.items()`
25. `django/contrib/admin/views/main.py:277:31` (items) — `lookup_params.items()`
26. `django/contrib/admin/views/main.py:300:21` (items) — `new_params.items()`
27. `django/contrib/admin/views/main.py:306:41` (items) — `p.items()`
28. `django/contrib/admin/widgets.py:119:21` (items) — `lookups.items()`
29. `django/contrib/admin/widgets.py:517:9` (setdefault) — `attrs.setdefault("class", "")`
30. `django/contrib/admin/widgets.py:559:9` (unpack) — `for option_value, option_label in choices:`
31. `django/contrib/admindocs/utils.py:173:26` (items) — `ROLES.items()`
32. `django/contrib/admindocs/utils.py:230:5` (unpack) — `for group_pattern, group_name in group_pattern_and_name:`
33. `django/contrib/admindocs/utils.py:261:5` (unpack) — `for start, end, _ in group_start_end_indices:`
34. `django/contrib/admindocs/utils.py:52:29` (items) — `metadata.items()`
35. `django/contrib/admindocs/views.py:156:9` (unpack) — `for func, regex, namespace, name in view_functions:`
36. `django/contrib/admindocs/views.py:433:13` (enumerate) — `for index, directory in enumerate(directories):`
37. `django/contrib/auth/checks.py:142:39` (values) — `builtin_permissions.values()`
38. `django/contrib/auth/checks.py:162:47` (keys) — `builtin_permissions.keys()`
39. `django/contrib/auth/checks.py:18:5` (enumerate) — `for index, path in enumerate(candidate_paths):`
40. `django/contrib/auth/forms.py:74:9` (setdefault) — `kwargs.setdefault("required", False)`
41. `django/contrib/auth/forms.py:75:9` (setdefault) — `kwargs.setdefault("disabled", True)`
42. `django/contrib/auth/management/__init__.py:88:34` (values) — `ctypes.values()`
43. `django/contrib/auth/models.py:173:9` (setdefault) — `extra_fields.setdefault("is_staff", False)`
44. `django/contrib/auth/models.py:174:9` (setdefault) — `extra_fields.setdefault("is_superuser", False)`
45. `django/contrib/auth/models.py:180:9` (setdefault) — `extra_fields.setdefault("is_staff", False)`
46. `django/contrib/auth/models.py:181:9` (setdefault) — `extra_fields.setdefault("is_superuser", False)`
47. `django/contrib/auth/models.py:187:9` (setdefault) — `extra_fields.setdefault("is_staff", True)`
48. `django/contrib/auth/models.py:188:9` (setdefault) — `extra_fields.setdefault("is_superuser", True)`
49. `django/contrib/auth/models.py:202:9` (setdefault) — `extra_fields.setdefault("is_staff", True)`
50. `django/contrib/auth/models.py:203:9` (setdefault) — `extra_fields.setdefault("is_superuser", True)`
51. `django/contrib/contenttypes/admin.py:100:22` (pop) — `kwargs.pop("fields")`
52. `django/contrib/contenttypes/fields.py:202:29` (items) — `fk_dict.items()`
53. `django/contrib/contenttypes/management/__init__.py:139:36` (items) — `app_models.items()`
54. `django/contrib/contenttypes/management/__init__.py:66:5` (unpack) — `for migration, backward in plan:`
55. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:51:9` (unpack) — `for app_label, content_types in apps_content_types:`
56. `django/contrib/contenttypes/models.py:86:46` (items) — `needed_models.items()`
57. `django/contrib/contenttypes/models.py:97:53` (items) — `needed_opts.items()`
58. `django/contrib/gis/db/backends/oracle/adapter.py:58:9` (enumerate) — `for i, geom in enumerate(coll):`
59. `django/contrib/gis/db/models/aggregates.py:37:13` (pop) — `source_expressions.pop()`
60. `django/contrib/gis/gdal/field.py:253:44` (items) — `OGRFieldTypes.items()`
61. `django/contrib/gis/gdal/geomtype.py:79:44` (items) — `_types.items()`
62. `django/contrib/gis/gdal/raster/base.py:67:33` (items) — `value.items()`
63. `django/contrib/gis/gdal/raster/base.py:71:42` (items) — `metadata.items()`
64. `django/contrib/gis/geos/linestring.py:120:9` (enumerate) — `for i, c in enumerate(items):`
65. `django/contrib/gis/geos/mutable_list.py:297:9` (zip) — `for i, val in zip(indexList, valueList):`
66. `django/contrib/gis/geos/polygon.py:85:29` (pop) — `rings.pop(0)`
67. `django/contrib/gis/management/commands/ogrinspect.py:112:35` (pop) — `options.pop("data_source")`
68. `django/contrib/gis/management/commands/ogrinspect.py:112:63` (pop) — `options.pop("model_name")`
69. `django/contrib/gis/management/commands/ogrinspect.py:127:25` (items) — `options.items()`
70. `django/contrib/gis/management/commands/ogrinspect.py:143:45` (items) — `mapping_dict.items()`
71. `django/contrib/gis/measure.py:208:28` (items) — `kwargs.items()`
72. `django/contrib/gis/measure.py:326:40` (items) — `ALIAS.items()`
73. `django/contrib/gis/measure.py:358:40` (items) — `ALIAS.items()`
74. `django/contrib/gis/utils/layermapping.py:276:48` (items) — `ogr_name.items()`
75. `django/contrib/gis/utils/layermapping.py:472:37` (items) — `rel_mapping.items()`
76. `django/contrib/gis/utils/layermapping.py:711:13` (enumerate) — `for i, end in enumerate(indices):`
77. `django/contrib/gis/utils/ogrinfo.py:27:5` (enumerate) — `for i, layer in enumerate(data_source):`
78. `django/contrib/humanize/templatetags/humanize.py:139:5` (unpack) — `for exponent, converter in intword_converters:`
79. `django/contrib/messages/storage/cookie.py:106:13` (pop) — `messages.pop()`
80. `django/contrib/messages/storage/cookie.py:42:73` (items) — `obj.items()`
81. `django/contrib/postgres/constraints.py:184:61` (items) — `replacement_map.items()`
82. `django/contrib/postgres/fields/array.py:196:9` (enumerate) — `for index, part in enumerate(value):`
83. `django/contrib/postgres/fields/array.py:215:9` (enumerate) — `for index, part in enumerate(value):`
84. `django/contrib/postgres/fields/hstore.py:32:25` (items) — `value.items()`
85. `django/contrib/postgres/fields/hstore.py:61:29` (items) — `value.items()`
86. `django/contrib/postgres/forms/array.py:193:9` (setdefault) — `kwargs.setdefault("widget", widget)`
87. `django/contrib/postgres/forms/array.py:53:9` (enumerate) — `for index, item in enumerate(items):`
88. `django/contrib/postgres/forms/array.py:72:9` (enumerate) — `for index, item in enumerate(value):`
89. `django/contrib/postgres/forms/array.py:90:9` (enumerate) — `for index, item in enumerate(value):`
90. `django/contrib/postgres/forms/hstore.py:45:25` (items) — `value.items()`
91. `django/contrib/postgres/forms/ranges.py:57:9` (setdefault) — `kwargs.setdefault("required", False)`
92. `django/contrib/postgres/forms/ranges.py:58:9` (setdefault) — `kwargs.setdefault("require_all_fields", False)`
93. `django/contrib/postgres/forms/ranges.py:60:30` (pop) — `kwargs.pop("default_bounds", None)`
94. `django/contrib/postgres/operations.py:205:62` (items) — `args.items()`
95. `django/contrib/postgres/search.py:309:48` (items) — `options.items()`
96. `django/contrib/postgres/signals.py:41:9` (zip) — `for oid, array_oid in zip(oids, array_oids):`
97. `django/contrib/sitemaps/views.py:107:16` (values) — `sitemaps.values()`
98. `django/contrib/sitemaps/views.py:56:26` (items) — `sitemaps.items()`
99. `django/contrib/staticfiles/finders.py:24:22` (pop) — `kwargs.pop("all")`
100. `django/contrib/staticfiles/finders.py:40:22` (keys) — `kwargs.keys()`
101. `django/contrib/staticfiles/management/commands/collectstatic.py:148:13` (unpack) — `for original_path, processed_path, processed in processor:`
102. `django/contrib/staticfiles/storage.py:333:20` (values) — `processed_adjustable_paths.values()`
103. `django/contrib/staticfiles/storage.py:372:29` (unpack) — `for pattern, template in patterns:`
104. `django/core/cache/__init__.py:45:19` (pop) — `params.pop("BACKEND")`
105. `django/core/cache/__init__.py:46:20` (pop) — `params.pop("LOCATION", "")`
106. `django/core/cache/backends/base.py:315:27` (items) — `data.items()`
107. `django/core/cache/backends/base.py:320:27` (items) — `data.items()`
108. `django/core/cache/backends/db.py:89:9` (unpack) — `for key, value, expires in rows:`
109. `django/core/cache/backends/locmem.py:23:29` (setdefault) — `_expire_info.setdefault(name, {})`
110. `django/core/cache/backends/memcached.py:123:27` (items) — `data.items()`
111. `django/core/cache/backends/memcached.py:96:37` (keys) — `key_map.keys()`
112. `django/core/cache/backends/memcached.py:97:43` (items) — `ret.items()`
113. `django/core/cache/backends/redis.py:142:65` (items) — `data.items()`
114. `django/core/cache/backends/redis.py:206:36` (keys) — `key_map.keys()`
115. `django/core/cache/backends/redis.py:207:43` (items) — `ret.items()`
116. `django/core/cache/backends/redis.py:221:27` (items) — `data.items()`
117. `django/core/checks/model_checks.py:50:35` (items) — `db_table_models.items()`
118. `django/core/checks/model_checks.py:62:37` (items) — `indexes.items()`
119. `django/core/checks/model_checks.py:76:42` (items) — `constraints.items()`
120. `django/core/checks/security/base.py:234:9` (enumerate) — `for index, key in enumerate(fallbacks):`
121. `django/core/checks/urls.py:46:48` (items) — `counter.items()`
122. `django/core/exceptions.py:158:36` (items) — `message.items()`
123. `django/core/exceptions.py:197:17` (setdefault) — `error_dict.setdefault(field, [])`
124. `django/core/exceptions.py:199:13` (setdefault) — `error_dict.setdefault(NON_FIELD_ERRORS, [])`
125. `django/core/files/storage/handler.py:40:19` (pop) — `params.pop("BACKEND")`
126. `django/core/files/storage/handler.py:41:19` (pop) — `params.pop("OPTIONS", {})`
127. `django/core/files/storage/memory.py:107:28` (pop) — `path_segments.pop(0)`
128. `django/core/handlers/asgi.py:103:68` (items) — `_headers.items()`
129. `django/core/handlers/asgi.py:311:30` (items) — `response.items()`
130. `django/core/handlers/wsgi.py:130:14` (items) — `response.items()`
131. `django/core/management/__init__.py:128:71` (items) — `options.items()`
132. `django/core/management/__init__.py:158:57` (values) — `opt_mapping.values()`
133. `django/core/management/__init__.py:190:12` (pop) — `defaults.pop("args", ())`
134. `django/core/management/__init__.py:343:13` (unpack) — `for opt_label, require_arg in options:`
135. `django/core/management/base.py:307:9` (setdefault) — `kwargs.setdefault("formatter_class", DjangoHelpFormatter)`
136. `django/core/management/base.py:417:16` (pop) — `cmd_options.pop("args", ())`
137. `django/core/management/base.py:538:13` (unpack) — `for issues, group_name in sorted_issues:`
138. `django/core/management/base.py:63:17` (setdefault) — `kwargs.setdefault("color", False)`
139. `django/core/management/commands/createcachetable.py:102:9` (enumerate) — `for i, line in enumerate(table_output):`
140. `django/core/management/commands/dumpdata.py:152:38` (setdefault) — `app_list.setdefault(app_config, [])`
141. `django/core/management/commands/dumpdata.py:191:21` (items) — `app_list.items()`
142. `django/core/management/commands/dumpdata.py:197:47` (items) — `app_list.items()`
143. `django/core/management/commands/inspectdb.py:118:34` (values) — `constraints.values()`
144. `django/core/management/commands/inspectdb.py:167:28` (pop) — `extra_params.pop("unique", False)`
145. `django/core/management/commands/inspectdb.py:241:58` (items) — `extra_params.items()`
146. `django/core/management/commands/inspectdb.py:386:23` (values) — `constraints.values()`
147. `django/core/management/commands/makemessages.py:585:34` (items) — `file_groups.items()`
148. `django/core/management/commands/makemigrations.py:175:44` (items) — `conflicts.items()`
149. `django/core/management/commands/makemigrations.py:181:72` (items) — `conflicts.items()`
150. `django/core/management/commands/makemigrations.py:268:42` (items) — `changes.items()`
151. `django/core/management/commands/makemigrations.py:340:42` (items) — `changes.items()`
152. `django/core/management/commands/makemigrations.py:417:43` (items) — `conflicts.items()`
153. `django/core/management/commands/migrate.py:124:72` (items) — `conflicts.items()`
154. `django/core/management/commands/migrate.py:246:17` (unpack) — `for migration, backwards in plan:`
155. `django/core/management/commands/migrate.py:466:41` (items) — `manifest.items()`
156. `django/core/management/commands/shell.py:192:36` (values) — `auto_imports.values()`
157. `django/core/management/commands/shell.py:218:21` (pop) — `auto_imports.pop(None, [])`
158. `django/core/management/commands/shell.py:223:49` (items) — `auto_imports.items()`
159. `django/core/management/commands/startapp.py:12:20` (pop) — `options.pop("name")`
160. `django/core/management/commands/startapp.py:13:18` (pop) — `options.pop("directory")`
161. `django/core/management/commands/startproject.py:15:24` (pop) — `options.pop("name")`
162. `django/core/management/commands/startproject.py:16:18` (pop) — `options.pop("directory")`
163. `django/core/management/utils.py:50:5` (enumerate) — `for i, ext in enumerate(ext_list):`
164. `django/core/serializers/__init__.py:117:27` (items) — `_serializers.items()`
165. `django/core/serializers/__init__.py:180:5` (unpack) — `for app_config, model_list in app_list:`
166. `django/core/serializers/__init__.py:225:27` (pop) — `model_dependencies.pop()`
167. `django/core/serializers/__init__.py:240:28` (pop) — `skipped.pop()`
168. `django/core/serializers/python.py:115:42` (pop) — `options.pop("handle_forward_references", False)`
169. `django/core/serializers/pyyaml.py:30:64` (items) — `data.items()`
170. `django/core/serializers/xml_serializer.py:221:42` (pop) — `options.pop("handle_forward_references", False)`
171. `django/core/validators.py:100:28` (pop) — `kwargs.pop("accept_idna", True)`
172. `django/db/backends/base/base.py:757:31` (pop) — `current_run_on_commit.pop(0)`
173. `django/db/backends/base/operations.py:304:64` (items) — `params.items()`
174. `django/db/backends/base/operations.py:793:71` (keys) — `options.keys()`
175. `django/db/backends/base/schema.py:1164:13` (unpack) — `for sql, params in actions:`
176. `django/db/backends/base/schema.py:1191:17` (unpack) — `for sql, params in null_actions:`
177. `django/db/backends/base/schema.py:1201:13` (unpack) — `for sql, params in post_actions:`
178. `django/db/backends/base/schema.py:1236:9` (unpack) — `for old_rel, new_rel in rels_to_update:`
179. `django/db/backends/base/schema.py:1258:13` (unpack) — `for sql, params in other_actions:`
180. `django/db/backends/base/schema.py:1274:13` (unpack) — `for _, rel in rels_to_update:`
181. `django/db/backends/base/schema.py:1670:13` (pop) — `old_kwargs.pop(attr, None)`
182. `django/db/backends/base/schema.py:1672:13` (pop) — `new_kwargs.pop(attr, None)`
183. `django/db/backends/base/schema.py:1680:13` (pop) — `old_kwargs.pop("to", None)`
184. `django/db/backends/base/schema.py:1681:13` (pop) — `new_kwargs.pop("to", None)`
185. `django/db/backends/base/schema.py:1688:13` (pop) — `old_kwargs.pop("db_default")`
186. `django/db/backends/base/schema.py:1689:13` (pop) — `new_kwargs.pop("db_default")`
187. `django/db/backends/base/schema.py:1987:31` (items) — `constraints.items()`
188. `django/db/backends/base/schema.py:69:5` (unpack) — `for old_rel, new_rel in related_fields:`
189. `django/db/backends/mysql/base.py:238:27` (pop) — `options.pop("isolation_level", "read committed")`
190. `django/db/backends/mysql/base.py:344:22` (items) — `relations.items()`
191. `django/db/backends/mysql/introspection.py:354:27` (values) — `constraints.values()`
192. `django/db/backends/mysql/operations.py:370:19` (pop) — `options.pop("analyze", False)`
193. `django/db/backends/oracle/base.py:224:21` (items) — `_pattern_ops.items()`
194. `django/db/backends/oracle/base.py:227:54` (items) — `_pattern_ops.items()`
195. `django/db/backends/oracle/base.py:265:28` (pop) — `connect_kwargs.pop("pool")`
196. `django/db/backends/oracle/base.py:43:9` (unpack) — `for name, value in environ:`
197. `django/db/backends/oracle/base.py:555:63` (items) — `params.items()`
198. `django/db/backends/oracle/base.py:564:33` (items) — `params.items()`
199. `django/db/backends/oracle/base.py:573:17` (enumerate) — `for i, value in enumerate(params):`
200. `django/db/backends/oracle/base.py:582:50` (items) — `params.items()`
201. `django/db/backends/oracle/base.py:620:67` (items) — `params_dict.items()`
202. `django/db/backends/oracle/operations.py:344:60` (items) — `params.items()`
203. `django/db/backends/oracle/operations.py:688:13` (enumerate) — `for i, placeholder in enumerate(row):`
204. `django/db/backends/postgresql/base.py:269:9` (pop) — `conn_params.pop("assume_role", None)`
205. `django/db/backends/postgresql/base.py:270:9` (pop) — `conn_params.pop("isolation_level", None)`
206. `django/db/backends/postgresql/base.py:272:24` (pop) — `conn_params.pop("pool", None)`
207. `django/db/backends/postgresql/base.py:276:31` (pop) — `conn_params.pop("server_side_binding", None)`
208. `django/db/backends/postgresql/base.py:299:48` (pop) — `conn_params.pop( "prepare_threshold", None )`
209. `django/db/backends/postgresql/operations.py:374:25` (pop) — `options.pop("serialize", None)`
210. `django/db/backends/postgresql/operations.py:381:36` (items) — `options.items()`
211. `django/db/backends/postgresql/operations.py:384:25` (pop) — `options.pop(valid_option, None)`
212. `django/db/backends/postgresql/operations.py:391:64` (items) — `extra.items()`
213. `django/db/backends/sqlite3/base.py:182:28` (pop) — `kwargs.pop("transaction_mode", None)`
214. `django/db/backends/sqlite3/base.py:197:24` (pop) — `kwargs.pop("init_command", "")`
215. `django/db/backends/sqlite3/base.py:282:13` (unpack) — `for ( table_name, rowid, referenced_table_name, foreign_key_index, ) in violations:`
216. `django/db/backends/sqlite3/introspection.py:440:13` (enumerate) — `for index, token in enumerate(tokens):`
217. `django/db/backends/sqlite3/operations.py:190:32` (values) — `params.values()`
218. `django/db/backends/sqlite3/schema.py:130:37` (items) — `body.items()`
219. `django/db/backends/sqlite3/schema.py:258:27` (values) — `mapping.values()`
220. `django/db/migrations/autodetector.py:106:70` (items) — `kwargs.items()`
221. `django/db/migrations/autodetector.py:118:35` (items) — `fields.items()`
222. `django/db/migrations/autodetector.py:1459:13` (pop) — `old_kwargs.pop(attr, None)`
223. `django/db/migrations/autodetector.py:1461:13` (pop) — `new_kwargs.pop(attr, None)`
224. `django/db/migrations/autodetector.py:1569:66` (items) — `relations.items()`
225. `django/db/migrations/autodetector.py:1572:42` (values) — `fields.values()`
226. `django/db/migrations/autodetector.py:1612:9` (unpack) — `for app_label, model_name, added_field_name in newly_added_fields:`
227. `django/db/migrations/autodetector.py:1880:43` (items) — `changes.items()`
228. `django/db/migrations/autodetector.py:1902:13` (enumerate) — `for i, migration in enumerate(migrations):`
229. `django/db/migrations/autodetector.py:1917:27` (values) — `changes.values()`
230. `django/db/migrations/autodetector.py:1933:38` (items) — `changes.items()`
231. `django/db/migrations/autodetector.py:581:13` (unpack) — `for rem_app_label, rem_model_name in removed_models:`
232. `django/db/migrations/autodetector.py:599:46` (values) — `relations.values()`
233. `django/db/migrations/autodetector.py:652:9` (unpack) — `for app_label, model_name in all_added_models:`
234. `django/db/migrations/autodetector.py:749:39` (items) — `related_fields.items()`
235. `django/db/migrations/autodetector.py:838:62` (items) — `related_fields.items()`
236. `django/db/migrations/autodetector.py:84:73` (items) — `obj.items()`
237. `django/db/migrations/autodetector.py:914:9` (unpack) — `for app_label, model_name in all_deleted_models:`
238. `django/db/migrations/autodetector.py:953:42` (items) — `relation_related_fields.items()`
239. `django/db/migrations/executor.py:153:9` (unpack) — `for migration, _ in full_plan:`
240. `django/db/migrations/executor.py:195:9` (unpack) — `for migration, _ in full_plan:`
241. `django/db/migrations/executor.py:218:9` (unpack) — `for migration, _ in plan:`
242. `django/db/migrations/executor.py:39:33` (pop) — `applied.pop(migration)`
243. `django/db/migrations/executor.py:65:29` (pop) — `applied.pop(migration)`
244. `django/db/migrations/executor.py:89:13` (unpack) — `for migration, _ in full_plan:`
245. `django/db/migrations/graph.py:226:31` (pop) — `stack.pop()`
246. `django/db/migrations/graph.py:274:20` (pop) — `todo.pop()`
247. `django/db/migrations/graph.py:292:28` (pop) — `stack.pop()`
248. `django/db/migrations/loader.py:372:9` (unpack) — `for migration, backwards in plan:`
249. `django/db/migrations/migration.py:170:9` (unpack) — `for operation, to_state, from_state in to_run:`
250. `django/db/migrations/operations/models.py:175:21` (pop) — `options.pop(key, None)`
251. `django/db/migrations/operations/models.py:292:30` (pop) — `options.pop(option_name, None)`
252. `django/db/migrations/operations/models.py:523:13` (unpack) — `for old_field, new_field in fields:`
253. `django/db/migrations/optimizer.py:43:9` (enumerate) — `for i, operation in enumerate(operations):`
254. `django/db/migrations/questioner.py:111:9` (enumerate) — `for i, choice in enumerate(choices):`
255. `django/db/migrations/serializer.py:104:31` (items) — `kwargs.items()`
256. `django/db/migrations/serializer.py:323:9` (unpack) — `for case, string, imports in special_cases:`
257. `django/db/migrations/state.py:133:17` (pop) — `model_relations.pop(model_key, None)`
258. `django/db/migrations/state.py:174:53` (pop) — `model_relations.pop(old_name_key)`
259. `django/db/migrations/state.py:287:25` (pop) — `fields.pop(name)`
260. `django/db/migrations/state.py:310:21` (pop) — `fields.pop(old_name)`
261. `django/db/migrations/state.py:316:22` (values) — `fields.values()`
262. `django/db/migrations/state.py:404:9` (unpack) — `for rel_app_label, rel_model_name in direct_related_models:`
263. `django/db/migrations/state.py:428:13` (unpack) — `for app_label, model_name in models:`
264. `django/db/migrations/state.py:437:13` (unpack) — `for rel_app_label, rel_model_name in related_models:`
265. `django/db/migrations/state.py:449:9` (unpack) — `for rel_app_label, rel_model_name in related_models:`
266. `django/db/migrations/state.py:638:64` (values) — `models.values()`
267. `django/db/migrations/state.py:650:32` (values) — `models.values()`
268. `django/db/migrations/state.py:935:9` (unpack) — `for mgr_name, manager in sorted_managers:`
269. `django/db/migrations/state.py:964:9` (pop) — `meta_options.pop("index_together", None)`
270. `django/db/migrations/writer.py:32:39` (items) — `_arg_value.items()`
271. `django/db/migrations/writer.py:89:9` (enumerate) — `for i, arg in enumerate(args):`
272. `django/db/models/aggregates.py:75:13` (enumerate) — `for index, expr in enumerate(expressions):`
273. `django/db/models/base.py:107:18` (pop) — `attrs.pop("__module__")`
274. `django/db/models/base.py:109:21` (pop) — `attrs.pop("__classcell__", None)`
275. `django/db/models/base.py:112:21` (pop) — `attrs.pop("Meta", None)`
276. `django/db/models/base.py:117:30` (items) — `attrs.items()`
277. `django/db/models/base.py:1369:63` (items) — `field_map.items()`
278. `django/db/models/base.py:1404:21` (items) — `date_errors.items()`
279. `django/db/models/base.py:1405:13` (setdefault) — `errors.setdefault(k, [])`
280. `django/db/models/base.py:1436:9` (unpack) — `for model_class, unique_together in unique_togethers:`
281. `django/db/models/base.py:1443:13` (unpack) — `for model_class, model_constraints in constraints:`
282. `django/db/models/base.py:1458:9` (unpack) — `for model_class, fields in fields_with_class:`
283. `django/db/models/base.py:1481:9` (unpack) — `for model_class, unique_check in unique_checks:`
284. `django/db/models/base.py:1521:17` (setdefault) — `errors.setdefault(key, [])`
285. `django/db/models/base.py:1529:9` (unpack) — `for model_class, lookup_type, field, unique_for in date_checks:`
286. `django/db/models/base.py:1553:17` (setdefault) — `errors.setdefault(field, [])`
287. `django/db/models/base.py:1619:9` (unpack) — `for model_class, model_constraints in constraints:`
288. `django/db/models/base.py:1822:36` (items) — `seen_columns.items()`
289. `django/db/models/base.py:195:30` (items) — `contributable_attrs.items()`
290. `django/db/models/base.py:326:56` (items) — `base_parents.items()`
291. `django/db/models/base.py:490:13` (zip) — `for val, field in zip(args, fields_iter):`
292. `django/db/models/base.py:497:13` (zip) — `for val, field in zip(args, fields_iter):`
293. `django/db/models/base.py:553:32` (items) — `kwargs.items()`
294. `django/db/models/base.py:624:28` (items) — `state.items()`
295. `django/db/models/base.py:629:13` (unpack) — `for attr, value in _memoryview_attrs:`
296. `django/db/models/base.py:630:17` (pop) — `state.pop(attr)`
297. `django/db/models/base.py:651:32` (pop) — `state.pop("_memoryview_attrs")`
298. `django/db/models/base.py:824:63` (items) — `kwargs.items()`
299. `django/db/models/deletion.py:357:41` (values) — `protected_objects.values()`
300. `django/db/models/deletion.py:359:46` (items) — `model_fast_deletes.items()`
301. `django/db/models/deletion.py:382:40` (items) — `fields.items()`
302. `django/db/models/deletion.py:395:49` (values) — `restricted_objects.values()`
303. `django/db/models/deletion.py:517:20` (values) — `deleted_counter.values()`
304. `django/db/models/expressions.py:1076:66` (items) — `extra.items()`
305. `django/db/models/expressions.py:199:9` (pop) — `state.pop("convert_value", None)`
306. `django/db/models/expressions.py:531:68` (items) — `value.items()`
307. `django/db/models/expressions.py:546:9` (unpack) — `for arg, value in arguments:`
308. `django/db/models/expressions.py:707:35` (items) — `d.items()`
309. `django/db/models/expressions.py:708:9` (unpack) — `for lhs, rhs, result in field_types:`
310. `django/db/models/expressions.py:715:5` (unpack) — `for combinator_lhs_type, combinator_rhs_type, combined_type in combinators:`
311. `django/db/models/fields/__init__.py:1924:9` (setdefault) — `kwargs.setdefault("max_length", 254)`
312. `django/db/models/fields/__init__.py:1960:9` (setdefault) — `kwargs.setdefault("max_length", 100)`
313. `django/db/models/fields/__init__.py:2645:9` (setdefault) — `kwargs.setdefault("max_length", 200)`
314. `django/db/models/fields/__init__.py:2670:9` (setdefault) — `kwargs.setdefault("editable", False)`
315. `django/db/models/fields/__init__.py:636:30` (items) — `possibles.items()`
316. `django/db/models/fields/__init__.py:739:13` (pop) — `state.pop("_get_default", None)`
317. `django/db/models/fields/__init__.py:812:21` (unpack) — `for optgroup_key, optgroup_value in option_value:`
318. `django/db/models/fields/composite.py:46:9` (zip) — `for attname, value in zip(attnames, values):`
319. `django/db/models/fields/composite.py:68:12` (setdefault) — `kwargs.setdefault("editable", False)`
320. `django/db/models/fields/composite.py:70:16` (setdefault) — `kwargs.setdefault("primary_key", True)`
321. `django/db/models/fields/composite.py:72:16` (setdefault) — `kwargs.setdefault("blank", True)`
322. `django/db/models/fields/files.py:267:9` (setdefault) — `kwargs.setdefault("max_length", 100)`
323. `django/db/models/fields/generated.py:19:12` (setdefault) — `kwargs.setdefault("editable", False)`
324. `django/db/models/fields/generated.py:21:16` (setdefault) — `kwargs.setdefault("blank", True)`
325. `django/db/models/fields/related.py:1027:9` (setdefault) — `kwargs.setdefault("db_index", True)`
326. `django/db/models/fields/related.py:1148:9` (unpack) — `for from_field, to_field in related_fields:`
327. `django/db/models/fields/reverse_related.py:172:9` (pop) — `state.pop("path_infos", None)`
328. `django/db/models/fields/reverse_related.py:301:9` (pop) — `state.pop("related_model", None)`
329. `django/db/models/fields/tuple_lookups.py:180:9` (zip) — `for col, val in zip(cols_iter, vals_iter):`
330. `django/db/models/fields/tuple_lookups.py:208:9` (zip) — `for col, val in zip(cols_iter, vals_iter):`
331. `django/db/models/fields/tuple_lookups.py:236:9` (zip) — `for col, val in zip(cols_iter, vals_iter):`
332. `django/db/models/fields/tuple_lookups.py:264:9` (zip) — `for col, val in zip(cols_iter, vals_iter):`
333. `django/db/models/functions/json.py:74:27` (items) — `fields.items()`
334. `django/db/models/options.py:204:46` (pop) — `meta_attrs.pop(attr_name)`
335. `django/db/models/options.py:450:9` (enumerate) — `for depth, base in enumerate(bases):`
336. `django/db/models/query.py:1036:36` (items) — `kwargs.items()`
337. `django/db/models/query.py:132:43` (items) — `annotation_col_map.items()`
338. `django/db/models/query.py:136:13` (unpack) — `for field, rel_objs, rel_getter in known_related_objects:`
339. `django/db/models/query.py:1665:26` (values) — `kwargs.values()`
340. `django/db/models/query.py:1697:34` (items) — `annotations.items()`
341. `django/db/models/query.py:189:21` (unpack) — `for column, pos in annotation_fields:`
342. `django/db/models/query.py:2325:18` (pop) — `all_lookups.pop()`
343. `django/db/models/query.py:2341:9` (enumerate) — `for level, through_attr in enumerate(through_attrs):`
344. `django/db/models/query.py:2614:9` (setdefault) — `rel_obj_cache.setdefault(rel_attr_val, [])`
345. `django/db/models/query.py:578:22` (values) — `kwargs.values()`
346. `django/db/models/query.py:816:17` (zip) — `for obj_with_pk, results in zip(objs_with_pk, returned_columns):`
347. `django/db/models/query.py:839:17` (zip) — `for obj_without_pk, results in zip(objs_without_pk, returned_columns):`
348. `django/db/models/query.py:923:13` (unpack) — `for pks, update_kwargs in updates:`
349. `django/db/models/query_utils.py:172:28` (items) — `against.items()`
350. `django/db/models/query_utils.py:211:28` (items) — `kwargs.items()`
351. `django/db/models/query_utils.py:58:38` (items) — `kwargs.items()`
352. `django/db/models/sql/compiler.py:1282:13` (unpack) — `for related_object, related_field, model in related_fields:`
353. `django/db/models/sql/compiler.py:1520:40` (items) — `cols_converters.items()`
354. `django/db/models/sql/compiler.py:1536:27` (items) — `converters.items()`
355. `django/db/models/sql/compiler.py:2130:17` (unpack) — `for parent, index in related_ids_index:`
356. `django/db/models/sql/compiler.py:314:9` (unpack) — `for col, alias in select:`
357. `django/db/models/sql/compiler.py:675:30` (values) — `select.values()`
358. `django/db/models/sql/compiler.py:681:24` (pop) — `expressions.pop()`
359. `django/db/models/sql/compiler.py:700:56` (items) — `replacements.items()`
360. `django/db/models/sql/compiler.py:707:64` (items) — `replacements.items()`
361. `django/db/models/sql/compiler.py:733:72` (values) — `select.values()`
362. `django/db/models/sql/compiler.py:897:17` (unpack) — `for g_sql, g_params in group_by:`
363. `django/db/models/sql/datastructures.py:102:9` (unpack) — `for lhs, rhs in join_fields:`
364. `django/db/models/sql/query.py:1000:43` (values) — `change_map.values()`
365. `django/db/models/sql/query.py:1016:37` (items) — `change_map.items()`
366. `django/db/models/sql/query.py:1026:13` (enumerate) — `for pos, alias in enumerate(table_aliases):`
367. `django/db/models/sql/query.py:1041:39` (items) — `change_map.items()`
368. `django/db/models/sql/query.py:1720:13` (enumerate) — `for idx, lookup_field_part in enumerate(lookup_field_path):`
369. `django/db/models/sql/query.py:1757:9` (enumerate) — `for pos, name in enumerate(names):`
370. `django/db/models/sql/query.py:1833:21` (enumerate) — `for inner_pos, p in enumerate(pathinfos):`
371. `django/db/models/sql/query.py:2003:30` (pop) — `joins.pop()`
372. `django/db/models/sql/query.py:2364:33` (values) — `values_select.values()`
373. `django/db/models/sql/query.py:2367:17` (enumerate) — `for index, value_select in enumerate(values_select):`
374. `django/db/models/sql/query.py:2392:21` (setdefault) — `d.setdefault(part, {})`
375. `django/db/models/sql/query.py:2410:32` (items) — `select.items()`
376. `django/db/models/sql/query.py:2635:9` (unpack) — `for _, paths in names_with_path:`
377. `django/db/models/sql/query.py:2644:9` (enumerate) — `for trimmed_paths, path in enumerate(all_paths):`
378. `django/db/models/sql/query.py:2656:9` (unpack) — `for name, path in names_with_path:`
379. `django/db/models/sql/query.py:460:38` (items) — `aggregate_exprs.items()`
380. `django/db/models/sql/query.py:554:38` (values) — `aggregates.values()`
381. `django/db/models/sql/query.py:572:37` (items) — `aggregates.items()`
382. `django/db/models/sql/query.py:612:45` (items) — `aggregates.items()`
383. `django/db/models/sql/query.py:818:34` (pop) — `mask.pop(field_attname, None)`
384. `django/db/models/sql/query.py:820:17` (setdefault) — `select_mask.setdefault(field, {})`
385. `django/db/models/sql/query.py:831:37` (setdefault) — `select_mask.setdefault(field, {})`
386. `django/db/models/sql/query.py:838:39` (items) — `mask.items()`
387. `django/db/models/sql/query.py:855:39` (items) — `mask.items()`
388. `django/db/models/sql/query.py:857:33` (setdefault) — `select_mask.setdefault(field, {})`
389. `django/db/models/sql/query.py:883:29` (setdefault) — `part_mask.setdefault(part, {})`
390. `django/db/models/sql/query.py:937:21` (pop) — `aliases.pop(0)`
391. `django/db/models/sql/query.py:973:21` (pop) — `aliases.pop(0)`
392. `django/db/models/sql/subqueries.py:114:9` (unpack) — `for field, model, val in values_seq:`
393. `django/db/models/sql/subqueries.py:87:26` (items) — `values.items()`
394. `django/db/models/utils.py:33:17` (items) — `mapping.items()`
395. `django/db/utils.py:159:21` (values) — `databases.values()`
396. `django/db/utils.py:160:13` (setdefault) — `conn.setdefault("ATOMIC_REQUESTS", False)`
397. `django/db/utils.py:161:13` (setdefault) — `conn.setdefault("AUTOCOMMIT", True)`
398. `django/db/utils.py:162:13` (setdefault) — `conn.setdefault("ENGINE", "django.db.backends.dummy")`
399. `django/db/utils.py:165:13` (setdefault) — `conn.setdefault("CONN_MAX_AGE", 0)`
400. `django/db/utils.py:166:13` (setdefault) — `conn.setdefault("CONN_HEALTH_CHECKS", False)`
401. `django/db/utils.py:167:13` (setdefault) — `conn.setdefault("OPTIONS", {})`
402. `django/db/utils.py:168:13` (setdefault) — `conn.setdefault("TIME_ZONE", None)`
403. `django/db/utils.py:170:17` (setdefault) — `conn.setdefault(setting, "")`
404. `django/db/utils.py:172:29` (setdefault) — `conn.setdefault("TEST", {})`
405. `django/db/utils.py:180:13` (unpack) — `for key, value in default_test_settings:`
406. `django/db/utils.py:181:17` (setdefault) — `test_settings.setdefault(key, value)`
407. `django/dispatch/dispatcher.py:446:9` (unpack) — `for receiver, is_async in receivers:`
408. `django/forms/fields.py:1009:28` (pop) — `kwargs.pop("empty_value", [])`
409. `django/forms/fields.py:1303:9` (setdefault) — `kwargs.setdefault("max_length", MAX_IPV6_ADDRESS_LENGTH)`
410. `django/forms/fields.py:398:13` (setdefault) — `attrs.setdefault("step", step)`
411. `django/forms/fields.py:457:13` (setdefault) — `attrs.setdefault("step", step)`
412. `django/forms/fields.py:603:9` (setdefault) — `kwargs.setdefault("strip", False)`
413. `django/forms/fields.py:632:9` (setdefault) — `kwargs.setdefault("max_length", 320)`
414. `django/forms/fields.py:767:13` (setdefault) — `attrs.setdefault("accept", "image/*")`
415. `django/forms/fields.py:924:17` (unpack) — `for k2, v2 in v:`
416. `django/forms/forms.py:27:18` (pop) — `attrs.pop(key)`
417. `django/forms/forms.py:28:36` (items) — `attrs.items()`
418. `django/forms/forms.py:298:34` (items) — `error.items()`
419. `django/forms/forms.py:44:21` (pop) — `declared_fields.pop(attr)`
420. `django/forms/formsets.py:47:9` (setdefault) — `cleaned_data.setdefault(TOTAL_FORM_COUNT, 0)`
421. `django/forms/formsets.py:48:9` (setdefault) — `cleaned_data.setdefault(INITIAL_FORM_COUNT, 0)`
422. `django/forms/models.py:329:48` (items) — `fields.items()`
423. `django/forms/models.py:453:32` (items) — `error_dict.items()`
424. `django/forms/models.py:824:9` (unpack) — `for uclass, unique_check in all_unique_checks:`
425. `django/forms/utils.py:33:24` (items) — `attrs.items()`
426. `django/forms/widgets.py:136:36` (items) — `css_list.items()`
427. `django/forms/widgets.py:138:65` (items) — `css.items()`
428. `django/forms/widgets.py:499:17` (setdefault) — `attrs.setdefault("multiple", True)`
429. `django/forms/widgets.py:736:13` (unpack) — `for subvalue, sublabel in choices:`
430. `django/forms/widgets.py:968:23` (values) — `widgets.values()`
431. `django/forms/widgets.py:989:22` (pop) — `final_attrs.pop("type", None)`
432. `django/http/multipartparser.py:329:29` (enumerate) — `for i, handler in enumerate(handlers):`
433. `django/http/multipartparser.py:731:49` (items) — `params.items()`
434. `django/http/request.py:516:30` (items) — `environ.items()`
435. `django/http/request.py:549:39` (items) — `headers.items()`
436. `django/http/request.py:556:39` (items) — `headers.items()`
437. `django/http/request.py:752:9` (pop) — `params.pop("q", None)`
438. `django/http/response.py:761:9` (setdefault) — `kwargs.setdefault("content_type", "application/json")`
439. `django/template/backends/base.py:18:21` (pop) — `params.pop("NAME")`
440. `django/template/backends/base.py:19:26` (pop) — `params.pop("DIRS")`
441. `django/template/backends/base.py:20:25` (pop) — `params.pop("APP_DIRS")`
442. `django/template/backends/django.py:21:19` (pop) — `params.pop("OPTIONS")`
443. `django/template/backends/django.py:22:9` (setdefault) — `options.setdefault("autoescape", True)`
444. `django/template/backends/django.py:24:9` (setdefault) — `options.setdefault("file_charset", "utf-8")`
445. `django/template/backends/django.py:60:36` (items) — `libraries.items()`
446. `django/template/backends/dummy.py:16:19` (pop) — `params.pop("OPTIONS")`
447. `django/template/backends/dummy.py:47:61` (items) — `context.items()`
448. `django/template/backends/jinja2.py:19:19` (pop) — `params.pop("OPTIONS")`
449. `django/template/backends/jinja2.py:22:35` (pop) — `options.pop("context_processors", [])`
450. `django/template/backends/jinja2.py:24:23` (pop) — `options.pop("environment", "jinja2.Environment")`
451. `django/template/backends/jinja2.py:29:9` (setdefault) — `options.setdefault("autoescape", True)`
452. `django/template/base.py:740:13` (unpack) — `for lookup, arg in args:`
453. `django/template/defaultfilters.py:238:9` (enumerate) — `for i, line in enumerate(lines):`
454. `django/template/defaultfilters.py:241:9` (enumerate) — `for i, line in enumerate(lines):`
455. `django/template/defaulttags.py:1132:9` (pop) — `bits.pop()`
456. `django/template/defaulttags.py:1135:18` (pop) — `bits.pop()`
457. `django/template/defaulttags.py:1140:17` (pop) — `bits.pop()`
458. `django/template/defaulttags.py:1198:23` (items) — `kwargs.items()`
459. `django/template/defaulttags.py:210:13` (enumerate) — `for i, item in enumerate(values):`
460. `django/template/defaulttags.py:264:9` (setdefault) — `state_frame.setdefault(self)`
461. `django/template/engine.py:125:27` (items) — `libraries.items()`
462. `django/template/loader_tags.py:23:28` (items) — `blocks.items()`
463. `django/template/smartif.py:114:16` (items) — `OPERATORS.items()`
464. `django/template/utils.py:83:23` (pop) — `params.pop("BACKEND")`
465. `django/test/client.py:227:25` (pop) — `scope.pop("_body_file")`
466. `django/test/client.py:272:5` (setdefault) — `store.setdefault("templates", [])`
467. `django/test/client.py:298:23` (items) — `data.items()`
468. `django/test/client.py:725:25` (pop) — `request.pop("_body_file")`
469. `django/test/client.py:767:30` (pop) — `extra.pop("QUERY_STRING", None)`
470. `django/test/client.py:780:31` (items) — `extra.items()`
471. `django/test/html.py:51:5` (unpack) — `for name, value in attributes:`
472. `django/test/runner.py:1076:43` (items) — `databases.items()`
473. `django/test/runner.py:1212:9` (zip) — `for test_bin, test_class in zip(class_bins, classes):`
474. `django/test/runner.py:1221:52` (values) — `test_bin.values()`
475. `django/test/runner.py:173:9` (pop) — `state.pop("_stdout_buffer", None)`
476. `django/test/runner.py:174:9` (pop) — `state.pop("_stderr_buffer", None)`
477. `django/test/runner.py:175:9` (pop) — `state.pop("_original_stdout", None)`
478. `django/test/runner.py:176:9` (pop) — `state.pop("_original_stderr", None)`
479. `django/test/runner.py:94:9` (unpack) — `for test, err, sql_debug in errors:`
480. `django/test/selenium.py:34:76` (items) — `attrs.items()`
481. `django/test/testcases.py:1833:21` (values) — `connections_override.values()`
482. `django/test/testcases.py:332:31` (items) — `state.items()`
483. `django/test/testcases.py:921:30` (items) — `valid.items()`
484. `django/test/testcases.py:925:30` (items) — `invalid.items()`
485. `django/test/utils.py:194:29` (values) — `test_databases.values()`
486. `django/test/utils.py:227:32` (items) — `mirrored_aliases.items()`
487. `django/test/utils.py:364:46` (items) — `test_databases.items()`
488. `django/test/utils.py:370:5` (unpack) — `for connection, old_name, destroy in old_config:`
489. `django/test/utils.py:527:9` (unpack) — `for _, response in responses:`
490. `django/test/utils.py:566:36` (items) — `kwargs.items()`
491. `django/test/utils.py:587:34` (items) — `operations.items()`
492. `django/urls/base.py:61:26` (pop) — `current_path.pop()`
493. `django/urls/base.py:95:45` (items) — `ns_converters.items()`
494. `django/urls/resolvers.py:214:40` (items) — `kwargs.items()`
495. `django/urls/resolvers.py:329:31` (items) — `kwargs.items()`
496. `django/urls/resolvers.py:610:29` (setdefault) — `apps.setdefault(app_name, [])`
497. `django/urls/resolvers.py:753:9` (unpack) — `for possibility, pattern, defaults, converters in possibilities:`
498. `django/urls/resolvers.py:754:13` (unpack) — `for result, params in possibility:`
499. `django/urls/resolvers.py:763:33` (items) — `defaults.items()`
500. `django/urls/resolvers.py:775:29` (items) — `candidate_subs.items()`
