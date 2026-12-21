# 500 Django 5.2.15 source expressions

Each entry identifies an extracted call by file, line and one-based byte column. Tests bind the operand to representative native values and compare results with CPython. Enclosing functions and original application inputs are outside this check.

1. `django/conf/__init__.py:180:54` — `isinstance( setting_value, (list, tuple) )`
2. `django/conf/urls/i18n.py:14:16` — `list(urls)`
3. `django/conf/urls/i18n.py:18:13` — `list(urls)`
4. `django/contrib/admin/checks.py:376:16` — `isinstance(fieldset, (list, tuple))`
5. `django/contrib/admin/checks.py:421:12` — `isinstance(fields, tuple)`
6. `django/contrib/admin/checks.py:674:16` — `isinstance(val, (list, tuple))`
7. `django/contrib/admin/checks.py:1023:14` — `isinstance(item, (tuple, list))`
8. `django/contrib/admin/filters.py:109:31` — `list(lookup_choices)`
9. `django/contrib/admin/helpers.py:138:46` — `isinstance(field, str)`
10. `django/contrib/admin/models.py:43:12` — `isinstance(change_message, list)`
11. `django/contrib/admin/models.py:79:12` — `isinstance(change_message, list)`
12. `django/contrib/admin/options.py:508:16` — `isinstance(filter_item, type)`
13. `django/contrib/admin/options.py:512:18` — `isinstance(filter_item, (list, tuple))`
14. `django/contrib/admin/options.py:802:47` — `list(excluded)`
15. `django/contrib/admin/options.py:1150:20` — `list(list_display)`
16. `django/contrib/admin/options.py:1288:16` — `isinstance(level, int)`
17. `django/contrib/admin/options.py:1927:13` — `list(fieldsets)`
18. `django/contrib/admin/options.py:2453:47` — `list(excluded)`
19. `django/contrib/admin/templatetags/admin_list.py:137:29` — `list(ordering_field_columns)`
20. `django/contrib/admin/templatetags/admin_list.py:226:16` — `isinstance(value, str)`
21. `django/contrib/admin/utils.py:62:25` — `isinstance(value, list)`
22. `django/contrib/admin/utils.py:69:8` — `isinstance(value, list)`
23. `django/contrib/admin/utils.py:94:38` — `isinstance(s, str)`
24. `django/contrib/admin/utils.py:108:12` — `isinstance(field, (list, tuple))`
25. `django/contrib/admin/utils.py:475:10` — `isinstance(value, bool)`
26. `django/contrib/admin/utils.py:483:10` — `isinstance(value, (list, tuple))`
27. `django/contrib/admin/views/main.py:204:20` — `isinstance(list_filter, (tuple, list))`
28. `django/contrib/admin/views/main.py:282:17` — `bool(filter_specs)`
29. `django/contrib/admin/views/main.py:297:22` — `list(p)`
30. `django/contrib/admin/views/main.py:339:70` — `bool( full_result_count )`
31. `django/contrib/admin/views/main.py:439:20` — `list(ordering)`
32. `django/contrib/admin/views/main.py:449:16` — `isinstance(part, str)`
33. `django/contrib/admin/widgets.py:122:16` — `isinstance(v, (tuple, list))`
34. `django/contrib/admin/widgets.py:124:18` — `isinstance(v, bool)`
35. `django/contrib/auth/__init__.py:69:16` — `isinstance(backend, str)`
36. `django/contrib/auth/backends.py:200:12` — `isinstance(perm, str)`
37. `django/contrib/auth/base_user.py:165:16` — `isinstance(username, str)`
38. `django/contrib/auth/decorators.py:103:8` — `isinstance(perm, str)`
39. `django/contrib/auth/management/commands/changepassword.py:35:21` — `tuple(connections)`
40. `django/contrib/auth/management/commands/createsuperuser.py:59:21` — `tuple(connections)`
41. `django/contrib/auth/models.py:226:18` — `isinstance(backend, str)`
42. `django/contrib/auth/models.py:413:51` — `isinstance(perm_list, str)`
43. `django/contrib/auth/models.py:419:51` — `isinstance(perm_list, str)`
44. `django/contrib/auth/models.py:607:51` — `isinstance(perm_list, str)`
45. `django/contrib/auth/models.py:612:51` — `isinstance(perm_list, str)`
46. `django/contrib/auth/password_validation.py:190:33` — `isinstance(value, str)`
47. `django/contrib/contenttypes/fields.py:776:20` — `tuple(objs)`
48. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:24:21` — `tuple(connections)`
49. `django/contrib/gis/db/backends/mysql/operations.py:76:16` — `tuple(disallowed_aggregates)`
50. `django/contrib/gis/db/backends/oracle/operations.py:49:16` — `isinstance(arg, str)`
51. `django/contrib/gis/db/backends/postgis/operations.py:422:16` — `isinstance(value, str)`
52. `django/contrib/gis/db/backends/spatialite/introspection.py:48:16` — `isinstance(ogr_type, int)`
53. `django/contrib/gis/db/backends/spatialite/introspection.py:61:17` — `isinstance(dim, str)`
54. `django/contrib/gis/db/models/fields.py:181:14` — `isinstance(value, dict)`
55. `django/contrib/gis/db/models/lookups.py:22:40` — `isinstance(rhs, (list, tuple))`
56. `django/contrib/gis/db/models/lookups.py:284:18` — `isinstance(pattern, str)`
57. `django/contrib/gis/feeds.py:37:16` — `isinstance(geom, (list, tuple))`
58. `django/contrib/gis/forms/fields.py:116:20` — `bool(initial)`
59. `django/contrib/gis/forms/fields.py:116:37` — `bool(data)`
60. `django/contrib/gis/forms/widgets.py:47:22` — `isinstance(value, str)`
61. `django/contrib/gis/gdal/datasource.py:95:12` — `isinstance(index, str)`
62. `django/contrib/gis/gdal/datasource.py:100:14` — `isinstance(index, int)`
63. `django/contrib/gis/gdal/driver.py:39:12` — `isinstance(dr_input, str)`
64. `django/contrib/gis/gdal/driver.py:52:14` — `isinstance(dr_input, int)`
65. `django/contrib/gis/gdal/envelope.py:85:14` — `isinstance(other, tuple)`
66. `django/contrib/gis/gdal/feature.py:38:12` — `isinstance(index, str)`
67. `django/contrib/gis/gdal/geometries.py:71:24` — `isinstance(geom_input, str)`
68. `django/contrib/gis/gdal/geometries.py:340:14` — `isinstance(srs, (int, str))`
69. `django/contrib/gis/gdal/geometries.py:361:12` — `isinstance(srid, int)`
70. `django/contrib/gis/gdal/geometries.py:484:14` — `isinstance(coord_trans, (int, str))`
71. `django/contrib/gis/gdal/geometries.py:789:14` — `isinstance(geom, str)`
72. `django/contrib/gis/gdal/geomtype.py:85:14` — `isinstance(type_input, str)`
73. `django/contrib/gis/gdal/geomtype.py:92:14` — `isinstance(type_input, int)`
74. `django/contrib/gis/gdal/geomtype.py:116:14` — `isinstance(other, str)`
75. `django/contrib/gis/gdal/geomtype.py:118:14` — `isinstance(other, int)`
76. `django/contrib/gis/gdal/layer.py:44:12` — `isinstance(index, int)`
77. `django/contrib/gis/gdal/layer.py:187:14` — `isinstance(filter, (tuple, list))`
78. `django/contrib/gis/gdal/prototypes/errcheck.py:80:8` — `isinstance(result, int)`
79. `django/contrib/gis/gdal/prototypes/errcheck.py:98:8` — `isinstance(result, int)`
80. `django/contrib/gis/gdal/prototypes/errcheck.py:126:8` — `isinstance(result, int)`
81. `django/contrib/gis/gdal/prototypes/geom.py:35:46` — `bool(result)`
82. `django/contrib/gis/gdal/prototypes/geom.py:137:75` — `bool(result)`
83. `django/contrib/gis/gdal/raster/band.py:166:18` — `isinstance(value, (int, float))`
84. `django/contrib/gis/gdal/raster/band.py:252:24` — `list(data_array)`
85. `django/contrib/gis/gdal/raster/source.py:83:12` — `isinstance(ds_input, str)`
86. `django/contrib/gis/gdal/raster/source.py:127:14` — `isinstance(ds_input, dict)`
87. `django/contrib/gis/gdal/raster/source.py:316:14` — `isinstance(value, (int, str))`
88. `django/contrib/gis/gdal/raster/source.py:347:16` — `list(gtf)`
89. `django/contrib/gis/gdal/raster/source.py:352:40` — `isinstance(x, (int, float))`
90. `django/contrib/gis/gdal/raster/source.py:494:14` — `isinstance(srs, (int, str))`
91. `django/contrib/gis/gdal/srs.py:72:14` — `isinstance(srs_input, str)`
92. `django/contrib/gis/gdal/srs.py:80:14` — `isinstance(srs_input, int)`
93. `django/contrib/gis/gdal/srs.py:137:12` — `isinstance(target, tuple)`
94. `django/contrib/gis/gdal/srs.py:152:16` — `isinstance(target, str)`
95. `django/contrib/gis/gdal/srs.py:152:47` — `isinstance(index, int)`
96. `django/contrib/gis/geoip2.py:156:12` — `isinstance(query, str)`
97. `django/contrib/gis/geos/coordseq.py:49:12` — `isinstance(value, (list, tuple))`
98. `django/contrib/gis/geos/factory.py:10:8` — `isinstance(file_h, str)`
99. `django/contrib/gis/geos/geometry.py:150:12` — `isinstance(other, str)`
100. `django/contrib/gis/geos/geometry.py:348:16` — `isinstance(pattern, str)`
101. `django/contrib/gis/geos/geometry.py:741:12` — `isinstance(geo_input, str)`
102. `django/contrib/gis/geos/geometry.py:779:21` — `isinstance(srid, int)`
103. `django/contrib/gis/geos/linestring.py:33:13` — `isinstance(coords, (tuple, list))`
104. `django/contrib/gis/geos/linestring.py:57:28` — `isinstance(coords, (tuple, list))`
105. `django/contrib/gis/geos/mutable_list.py:90:12` — `isinstance(index, int)`
106. `django/contrib/gis/geos/mutable_list.py:128:31` — `list(self)`
107. `django/contrib/gis/geos/mutable_list.py:132:31` — `list(self)`
108. `django/contrib/gis/geos/mutable_list.py:139:21` — `list(self)`
109. `django/contrib/gis/geos/mutable_list.py:198:16` — `isinstance(index, int)`
110. `django/contrib/gis/geos/mutable_list.py:248:25` — `list(values)`
111. `django/contrib/gis/geos/point.py:25:14` — `isinstance(x, (tuple, list))`
112. `django/contrib/gis/geos/point.py:28:14` — `isinstance(x, (float, int))`
113. `django/contrib/gis/geos/point.py:28:46` — `isinstance(y, (float, int))`
114. `django/contrib/gis/geos/point.py:30:16` — `isinstance(z, (float, int))`
115. `django/contrib/gis/geos/polygon.py:62:20` — `isinstance(z, (float, int))`
116. `django/contrib/gis/geos/prototypes/io.py:175:14` — `isinstance(wkb, str)`
117. `django/contrib/gis/geos/prototypes/io.py:228:12` — `bool(flag)`
118. `django/contrib/gis/geos/prototypes/io.py:229:26` — `bool(flag)`
119. `django/contrib/gis/geos/prototypes/io.py:238:17` — `isinstance(precision, int)`
120. `django/contrib/gis/geos/prototypes/io.py:315:47` — `bool(include)`
121. `django/contrib/gis/measure.py:62:29` — `isinstance(default_unit, str)`
122. `django/contrib/gis/measure.py:209:20` — `isinstance(value, float)`
123. `django/contrib/gis/sitemaps/kml.py:42:18` — `isinstance(source, (list, tuple))`
124. `django/contrib/gis/utils/layermapping.py:183:16` — `isinstance(fid_range, (tuple, list))`
125. `django/contrib/gis/utils/layermapping.py:273:20` — `isinstance(ogr_name, dict)`
126. `django/contrib/gis/utils/layermapping.py:316:14` — `isinstance(source_srs, (int, str))`
127. `django/contrib/gis/utils/layermapping.py:329:12` — `isinstance(unique, (list, tuple))`
128. `django/contrib/gis/utils/layermapping.py:334:14` — `isinstance(unique, str)`
129. `django/contrib/gis/utils/layermapping.py:607:40` — `isinstance(progress, int)`
130. `django/contrib/gis/utils/layermapping.py:700:21` — `isinstance(step, int)`
131. `django/contrib/gis/utils/ogrinfo.py:18:8` — `isinstance(data_source, str)`
132. `django/contrib/gis/utils/ogrinfo.py:46:24` — `isinstance(val, str)`
133. `django/contrib/gis/utils/ogrinspect.py:33:8` — `isinstance(data_source, str)`
134. `django/contrib/gis/utils/ogrinspect.py:148:8` — `isinstance(data_source, str)`
135. `django/contrib/gis/utils/ogrinspect.py:165:12` — `isinstance(kwarg, (list, tuple))`
136. `django/contrib/messages/storage/cookie.py:35:12` — `isinstance(obj, list)`
137. `django/contrib/messages/storage/cookie.py:41:12` — `isinstance(obj, dict)`
138. `django/contrib/messages/storage/session.py:50:21` — `isinstance(data, str)`
139. `django/contrib/postgres/aggregates/mixins.py:24:14` — `isinstance(order_by, (list, tuple))`
140. `django/contrib/postgres/constraints.py:47:13` — `isinstance(expr, (list, tuple))`
141. `django/contrib/postgres/constraints.py:62:24` — `tuple(include)`
142. `django/contrib/postgres/constraints.py:72:16` — `isinstance(expression, str)`
143. `django/contrib/postgres/constraints.py:82:16` — `isinstance(expr, str)`
144. `django/contrib/postgres/constraints.py:187:16` — `isinstance(expression, str)`
145. `django/contrib/postgres/fields/array.py:57:16` — `isinstance(value, (list, tuple))`
146. `django/contrib/postgres/fields/array.py:126:12` — `isinstance(value, (list, tuple))`
147. `django/contrib/postgres/fields/array.py:146:12` — `isinstance(value, str)`
148. `django/contrib/postgres/fields/array.py:247:12` — `isinstance(rhs, (tuple, list))`
149. `django/contrib/postgres/fields/array.py:268:16` — `isinstance(x, (list, tuple))`
150. `django/contrib/postgres/fields/array.py:321:40` — `tuple(value)`
151. `django/contrib/postgres/fields/hstore.py:33:20` — `isinstance(val, str)`
152. `django/contrib/postgres/fields/hstore.py:41:12` — `isinstance(value, str)`
153. `django/contrib/postgres/fields/hstore.py:59:12` — `isinstance(value, dict)`
154. `django/contrib/postgres/fields/hstore.py:68:12` — `isinstance(value, list)`
155. `django/contrib/postgres/fields/hstore.py:90:37` — `tuple(params)`
156. `django/contrib/postgres/fields/ranges.py:84:16` — `isinstance(value, (list, tuple))`
157. `django/contrib/postgres/fields/ranges.py:94:14` — `isinstance(value, (list, tuple))`
158. `django/contrib/postgres/fields/ranges.py:99:12` — `isinstance(value, str)`
159. `django/contrib/postgres/fields/ranges.py:106:14` — `isinstance(value, (list, tuple))`
160. `django/contrib/postgres/fields/ranges.py:152:12` — `isinstance(value, (list, tuple))`
161. `django/contrib/postgres/forms/array.py:38:12` — `isinstance(value, list)`
162. `django/contrib/postgres/forms/array.py:45:12` — `isinstance(value, list)`
163. `django/contrib/postgres/forms/array.py:120:35` — `isinstance(widget, type)`
164. `django/contrib/postgres/forms/hstore.py:22:12` — `isinstance(value, dict)`
165. `django/contrib/postgres/forms/hstore.py:29:16` — `isinstance(value, dict)`
166. `django/contrib/postgres/forms/hstore.py:38:16` — `isinstance(value, dict)`
167. `django/contrib/postgres/indexes.py:51:16` — `isinstance(columns, (list, tuple))`
168. `django/contrib/postgres/signals.py:18:16` — `tuple(oids)`
169. `django/contrib/postgres/signals.py:18:29` — `tuple(array_oids)`
170. `django/contrib/sessions/backends/base.py:290:12` — `isinstance(expiry, str)`
171. `django/contrib/sessions/backends/base.py:309:12` — `isinstance(expiry, str)`
172. `django/contrib/sessions/backends/base.py:332:14` — `isinstance(expiry, str)`
173. `django/contrib/sessions/backends/base.py:349:14` — `isinstance(expiry, str)`
174. `django/contrib/sessions/backends/cache.py:117:13` — `bool(session_key)`
175. `django/contrib/sessions/backends/cache.py:121:16` — `bool(session_key)`
176. `django/contrib/staticfiles/finders.py:98:16` — `isinstance(root, (list, tuple))`
177. `django/contrib/staticfiles/finders.py:122:16` — `isinstance(root, (list, tuple))`
178. `django/contrib/staticfiles/finders.py:357:16` — `isinstance(result, (list, tuple))`
179. `django/contrib/staticfiles/management/commands/collectstatic.py:149:20` — `isinstance(processed, Exception)`
180. `django/contrib/staticfiles/management/commands/findstatic.py:31:20` — `isinstance(result, (list, tuple))`
181. `django/contrib/staticfiles/storage.py:117:20` — `isinstance(pattern, (tuple, list))`
182. `django/contrib/staticfiles/storage.py:161:25` — `list(parsed_name)`
183. `django/contrib/staticfiles/storage.py:305:48` — `isinstance(processed, Exception)`
184. `django/contrib/staticfiles/storage.py:522:25` — `list(parsed_name)`
185. `django/core/cache/backends/db.py:79:17` — `list(key_map)`
186. `django/core/cache/backends/memcached.py:18:12` — `isinstance(server, str)`
187. `django/core/cache/backends/redis.py:48:12` — `isinstance(pool_class, str)`
188. `django/core/cache/backends/redis.py:52:12` — `isinstance(serializer, str)`
189. `django/core/cache/backends/redis.py:58:12` — `isinstance(parser_class, str)`
190. `django/core/cache/backends/redis.py:163:12` — `isinstance(server, str)`
191. `django/core/checks/caches.py:32:20` — `isinstance(staticfiles_dir, (list, tuple))`
192. `django/core/checks/messages.py:11:16` — `isinstance(level, int)`
193. `django/core/checks/translation.py:33:12` — `isinstance(tag, str)`
194. `django/core/checks/translation.py:44:16` — `isinstance(tag, str)`
195. `django/core/checks/translation.py:54:16` — `isinstance(tag, str)`
196. `django/core/checks/urls.py:85:8` — `isinstance(pattern, str)`
197. `django/core/checks/urls.py:90:10` — `isinstance(pattern, tuple)`
198. `django/core/exceptions.py:156:12` — `isinstance(message, dict)`
199. `django/core/exceptions.py:163:14` — `isinstance(message, list)`
200. `django/core/exceptions.py:192:16` — `list(self)`
201. `django/core/exceptions.py:216:21` — `list(self)`
202. `django/core/files/base.py:127:36` — `isinstance(content, str)`
203. `django/core/files/base.py:151:34` — `isinstance(line, str)`
204. `django/core/files/base.py:156:34` — `isinstance(line, str)`
205. `django/core/files/base.py:161:29` — `isinstance(line, str)`
206. `django/core/files/locks.py:89:16` — `bool(ret)`
207. `django/core/files/locks.py:95:16` — `bool(ret)`
208. `django/core/files/storage/memory.py:74:39` — `isinstance(content, str)`
209. `django/core/handlers/asgi.py:312:16` — `isinstance(header, str)`
210. `django/core/handlers/asgi.py:314:16` — `isinstance(value, str)`
211. `django/core/mail/__init__.py:128:16` — `isinstance(a, (list, tuple))`
212. `django/core/mail/__init__.py:148:16` — `isinstance(a, (list, tuple))`
213. `django/core/mail/backends/dummy.py:10:20` — `list(email_messages)`
214. `django/core/mail/message.py:84:12` — `isinstance(addr, tuple)`
215. `django/core/mail/message.py:223:16` — `isinstance(to, str)`
216. `django/core/mail/message.py:225:23` — `list(to)`
217. `django/core/mail/message.py:229:16` — `isinstance(cc, str)`
218. `django/core/mail/message.py:231:23` — `list(cc)`
219. `django/core/mail/message.py:235:16` — `isinstance(bcc, str)`
220. `django/core/mail/message.py:237:24` — `list(bcc)`
221. `django/core/mail/message.py:241:16` — `isinstance(reply_to, str)`
222. `django/core/mail/message.py:243:29` — `list(reply_to)`
223. `django/core/management/__init__.py:131:12` — `isinstance(arg, (list, tuple))`
224. `django/core/management/__init__.py:168:16` — `isinstance(value, (list, tuple))`
225. `django/core/management/commands/check.py:47:21` — `tuple(connections)`
226. `django/core/management/commands/compilemessages.py:94:28` — `list(dirnames)`
227. `django/core/management/commands/createcachetable.py:33:21` — `tuple(connections)`
228. `django/core/management/commands/dbshell.py:19:21` — `tuple(connections)`
229. `django/core/management/commands/dumpdata.py:59:21` — `tuple(connections)`
230. `django/core/management/commands/flush.py:28:21` — `tuple(connections)`
231. `django/core/management/commands/inspectdb.py:28:21` — `tuple(connections)`
232. `django/core/management/commands/loaddata.py:58:21` — `tuple(connections)`
233. `django/core/management/commands/migrate.py:45:21` — `tuple(connections)`
234. `django/core/management/commands/showmigrations.py:22:21` — `tuple(connections)`
235. `django/core/management/commands/sqlflush.py:19:21` — `tuple(connections)`
236. `django/core/management/commands/sqlmigrate.py:22:21` — `tuple(connections)`
237. `django/core/management/commands/sqlsequencereset.py:17:21` — `tuple(connections)`
238. `django/core/management/utils.py:59:8` — `isinstance(path, str)`
239. `django/core/paginator.py:63:16` — `isinstance(number, float)`
240. `django/core/serializers/__init__.py:111:12` — `list(_serializers)`
241. `django/core/serializers/base.py:222:12` — `isinstance(stream_or_string, str)`
242. `django/core/serializers/base.py:333:51` — `isinstance(value, str)`
243. `django/core/serializers/base.py:372:17` — `isinstance(field_value, str)`
244. `django/core/serializers/jsonl.py:48:12` — `isinstance(stream_or_string, str)`
245. `django/core/validators.py:119:16` — `isinstance(value, str)`
246. `django/core/validators.py:164:16` — `isinstance(value, str)`
247. `django/core/validators.py:359:26` — `list(ip_address_validator_map)`
248. `django/db/backends/base/introspection.py:108:18` — `list(tables)`
249. `django/db/backends/base/operations.py:299:12` — `isinstance(params, (list, tuple))`
250. `django/db/backends/base/operations.py:722:12` — `isinstance(value, int)`
251. `django/db/backends/base/operations.py:734:12` — `isinstance(start, int)`
252. `django/db/backends/base/operations.py:734:39` — `isinstance(end, int)`
253. `django/db/backends/base/operations.py:736:38` — `isinstance(start, int)`
254. `django/db/backends/base/operations.py:740:36` — `isinstance(end, int)`
255. `django/db/backends/base/operations.py:749:39` — `isinstance(start, int)`
256. `django/db/backends/base/operations.py:750:13` — `isinstance(start, int)`
257. `django/db/backends/base/operations.py:756:37` — `isinstance(end, int)`
258. `django/db/backends/base/operations.py:757:13` — `isinstance(end, int)`
259. `django/db/backends/base/schema.py:610:17` — `tuple(fields)`
260. `django/db/backends/base/schema.py:611:17` — `tuple(fields)`
261. `django/db/backends/base/schema.py:631:17` — `tuple(fields)`
262. `django/db/backends/base/schema.py:632:17` — `tuple(fields)`
263. `django/db/backends/ddl_references.py:270:22` — `tuple(params)`
264. `django/db/backends/mysql/compiler.py:44:34` — `tuple(params)`
265. `django/db/backends/mysql/compiler.py:67:34` — `tuple(order_by_params)`
266. `django/db/backends/mysql/operations.py:317:21` — `bool(value)`
267. `django/db/backends/mysql/operations.py:355:51` — `tuple(lhs_params)`
268. `django/db/backends/mysql/operations.py:355:75` — `tuple( rhs_params )`
269. `django/db/backends/mysql/schema.py:61:12` — `isinstance(value, str)`
270. `django/db/backends/oracle/base.py:458:40` — `isinstance(param, bool)`
271. `django/db/backends/oracle/base.py:622:22` — `tuple(args)`
272. `django/db/backends/oracle/base.py:626:22` — `tuple(args)`
273. `django/db/backends/oracle/operations.py:263:21` — `bool(value)`
274. `django/db/backends/oracle/operations.py:315:16` — `tuple(columns)`
275. `django/db/backends/oracle/operations.py:339:16` — `isinstance(params, (tuple, list))`
276. `django/db/backends/oracle/operations.py:343:18` — `isinstance(params, dict)`
277. `django/db/backends/oracle/operations.py:420:12` — `tuple(params)`
278. `django/db/backends/oracle/operations.py:628:12` — `isinstance(value, str)`
279. `django/db/backends/oracle/schema.py:34:14` — `isinstance(value, str)`
280. `django/db/backends/oracle/schema.py:38:14` — `isinstance(value, bool)`
281. `django/db/backends/sqlite3/_functions.py:242:12` — `isinstance(param, int)`
282. `django/db/backends/sqlite3/_functions.py:305:12` — `isinstance(string, str)`
283. `django/db/backends/sqlite3/base.py:257:20` — `bool(enabled)`
284. `django/db/backends/sqlite3/base.py:358:23` — `list(params)`
285. `django/db/backends/sqlite3/base.py:367:27` — `list(params)`
286. `django/db/backends/sqlite3/creation.py:128:16` — `tuple(sig)`
287. `django/db/backends/sqlite3/introspection.py:127:17` — `bool(pk)`
288. `django/db/backends/sqlite3/introspection.py:370:35` — `bool(unique)`
289. `django/db/backends/sqlite3/operations.py:187:16` — `isinstance(params, (list, tuple))`
290. `django/db/backends/sqlite3/operations.py:364:16` — `bool(value)`
291. `django/db/backends/sqlite3/schema.py:56:12` — `isinstance(value, bool)`
292. `django/db/backends/sqlite3/schema.py:60:14` — `isinstance(value, str)`
293. `django/db/migrations/autodetector.py:79:12` — `isinstance(obj, list)`
294. `django/db/migrations/autodetector.py:81:14` — `isinstance(obj, tuple)`
295. `django/db/migrations/autodetector.py:83:14` — `isinstance(obj, dict)`
296. `django/db/migrations/autodetector.py:93:14` — `isinstance(obj, type)`
297. `django/db/migrations/autodetector.py:395:49` — `list(dependencies)`
298. `django/db/migrations/autodetector.py:552:25` — `isinstance(base, str)`
299. `django/db/migrations/autodetector.py:682:20` — `isinstance(base, str)`
300. `django/db/migrations/autodetector.py:874:20` — `isinstance(base, str)`
301. `django/db/migrations/autodetector.py:1264:49` — `tuple(old_from_fields)`
302. `django/db/migrations/autodetector.py:1380:53` — `list(removed_index_together)`
303. `django/db/migrations/autodetector.py:1946:26` — `list(changes)`
304. `django/db/migrations/operations/models.py:62:42` — `isinstance(base, str)`
305. `django/db/migrations/operations/special.py:122:12` — `isinstance(sqls, (list, tuple))`
306. `django/db/migrations/operations/special.py:125:20` — `isinstance(sql, (list, tuple))`
307. `django/db/migrations/optimizer.py:48:20` — `isinstance(result, list)`
308. `django/db/migrations/serializer.py:393:8` — `isinstance(value, type)`
309. `django/db/migrations/state.py:26:8` — `isinstance(model, str)`
310. `django/db/migrations/state.py:28:16` — `tuple(split)`
311. `django/db/migrations/state.py:194:40` — `tuple(obj)`
312. `django/db/migrations/state.py:194:54` — `tuple(value_to_remove)`
313. `django/db/migrations/state.py:200:32` — `list(managers)`
314. `django/db/migrations/state.py:563:21` — `isinstance(base, str)`
315. `django/db/migrations/state.py:890:14` — `isinstance(base, str)`
316. `django/db/migrations/state.py:970:42` — `isinstance(base, str)`
317. `django/db/migrations/utils.py:34:8` — `isinstance(model, str)`
318. `django/db/migrations/writer.py:26:74` — `isinstance( _arg_value, (list, tuple, dict) )`
319. `django/db/migrations/writer.py:29:20` — `isinstance(_arg_value, dict)`
320. `django/db/migrations/writer.py:164:21` — `list(imports)`
321. `django/db/models/base.py:671:17` — `isinstance(pk_val, tuple)`
322. `django/db/models/base.py:948:16` — `isinstance(force_insert, tuple)`
323. `django/db/models/base.py:1440:56` — `tuple(check)`
324. `django/db/models/base.py:2141:17` — `isinstance(fields, (tuple, list))`
325. `django/db/models/base.py:2346:40` — `isinstance(f, str)`
326. `django/db/models/base.py:2507:20` — `isinstance(child, tuple)`
327. `django/db/models/base.py:2574:8` — `isinstance(model_id, tuple)`
328. `django/db/models/constraints.py:359:16` — `isinstance(opclasses, (list, tuple))`
329. `django/db/models/constraints.py:368:23` — `tuple(fields)`
330. `django/db/models/constraints.py:371:24` — `tuple(include)`
331. `django/db/models/constraints.py:375:30` — `isinstance(expression, str)`
332. `django/db/models/deletion.py:342:47` — `tuple(referenced_fields)`
333. `django/db/models/deletion.py:445:24` — `list(instances)`
334. `django/db/models/enums.py:37:17` — `isinstance(value, (list, tuple))`
335. `django/db/models/enums.py:42:25` — `tuple(value)`
336. `django/db/models/expressions.py:220:33` — `isinstance(arg, str)`
337. `django/db/models/expressions.py:528:12` — `isinstance(value, tuple)`
338. `django/db/models/expressions.py:530:12` — `isinstance(value, dict)`
339. `django/db/models/expressions.py:552:16` — `tuple(identity)`
340. `django/db/models/expressions.py:1001:12` — `isinstance(subscript, int)`
341. `django/db/models/expressions.py:1477:20` — `isinstance(expr, str)`
342. `django/db/models/expressions.py:1671:22` — `list(cases)`
343. `django/db/models/expressions.py:1993:30` — `tuple(sql_params)`
344. `django/db/models/expressions.py:1998:30` — `tuple(order_params)`
345. `django/db/models/expressions.py:2003:30` — `tuple(frame_params)`
346. `django/db/models/fields/__init__.py:244:28` — `list(validators)`
347. `django/db/models/fields/__init__.py:352:36` — `isinstance(value, str)`
348. `django/db/models/fields/__init__.py:363:52` — `isinstance(value, str)`
349. `django/db/models/fields/__init__.py:367:16` — `isinstance(choices_group, str)`
350. `django/db/models/fields/__init__.py:809:20` — `isinstance(option_value, (list, tuple))`
351. `django/db/models/fields/__init__.py:1130:22` — `list(kwargs)`
352. `django/db/models/fields/__init__.py:1175:20` — `bool(value)`
353. `django/db/models/fields/__init__.py:1293:12` — `isinstance(value, str)`
354. `django/db/models/fields/__init__.py:1814:16` — `isinstance(value, float)`
355. `django/db/models/fields/__init__.py:2273:16` — `isinstance(value, str)`
356. `django/db/models/fields/__init__.py:2490:12` — `isinstance(value, str)`
357. `django/db/models/fields/__init__.py:2724:12` — `isinstance(value, str)`
358. `django/db/models/fields/__init__.py:2764:35` — `isinstance(value, int)`
359. `django/db/models/fields/composite.py:41:16` — `isinstance(values, (list, tuple))`
360. `django/db/models/fields/composite.py:56:24` — `isinstance(field, str)`
361. `django/db/models/fields/composite.py:127:16` — `tuple(values)`
362. `django/db/models/fields/composite.py:149:12` — `isinstance(value, str)`
363. `django/db/models/fields/files.py:197:12` — `isinstance(file, str)`
364. `django/db/models/fields/json.py:89:57` — `isinstance(value, str)`
365. `django/db/models/fields/json.py:175:18` — `tuple(lhs_params)`
366. `django/db/models/fields/json.py:175:38` — `tuple(rhs_params)`
367. `django/db/models/fields/json.py:190:18` — `tuple(rhs_params)`
368. `django/db/models/fields/json.py:190:38` — `tuple(lhs_params)`
369. `django/db/models/fields/json.py:213:16` — `isinstance(rhs, (list, tuple))`
370. `django/db/models/fields/json.py:239:52` — `tuple(params)`
371. `django/db/models/fields/json.py:261:52` — `tuple(params)`
372. `django/db/models/fields/json.py:334:20` — `tuple(func)`
373. `django/db/models/fields/json.py:382:47` — `tuple(params)`
374. `django/db/models/fields/json.py:407:46` — `tuple(params)`
375. `django/db/models/fields/json.py:413:25` — `tuple(params)`
376. `django/db/models/fields/json.py:418:63` — `tuple(params)`
377. `django/db/models/fields/json.py:429:48` — `tuple(params)`
378. `django/db/models/fields/json.py:445:42` — `tuple(params)`
379. `django/db/models/fields/json.py:493:55` — `tuple(params)`
380. `django/db/models/fields/json.py:493:71` — `tuple(lhs_params)`
381. `django/db/models/fields/json.py:521:20` — `isinstance(value, (list, dict))`
382. `django/db/models/fields/json.py:545:20` — `isinstance(value, (list, dict))`
383. `django/db/models/fields/json.py:549:20` — `tuple(func)`
384. `django/db/models/fields/json.py:557:20` — `tuple(func)`
385. `django/db/models/fields/json.py:570:17` — `tuple(has_key_params)`
386. `django/db/models/fields/json.py:570:41` — `tuple(is_null_params)`
387. `django/db/models/fields/related.py:63:8` — `isinstance(relation, str)`
388. `django/db/models/fields/related.py:421:12` — `isinstance(descriptor_filter, dict)`
389. `django/db/models/fields/related.py:815:16` — `tuple(ret)`
390. `django/db/models/fields/related.py:999:20` — `isinstance(to, str)`
391. `django/db/models/fields/related.py:1238:28` — `isinstance(value, str)`
392. `django/db/models/fields/related.py:1402:20` — `isinstance(to, str)`
393. `django/db/models/fields/related.py:1539:16` — `isinstance(to_model, str)`
394. `django/db/models/fields/related.py:1543:65` — `isinstance( to_model, str )`
395. `django/db/models/fields/related_descriptors.py:199:17` — `list(instances_dict)`
396. `django/db/models/fields/related_descriptors.py:956:20` — `tuple(objs)`
397. `django/db/models/fields/related_descriptors.py:1328:20` — `tuple(objs)`
398. `django/db/models/fields/related_lookups.py:34:30` — `isinstance(pk, tuple)`
399. `django/db/models/fields/related_lookups.py:35:16` — `tuple(value_list)`
400. `django/db/models/fields/related_lookups.py:36:12` — `isinstance(value, tuple)`
401. `django/db/models/fields/tuple_lookups.py:143:12` — `isinstance(rhs, (tuple, list))`
402. `django/db/models/fields/tuple_lookups.py:145:12` — `isinstance(rhs, bool)`
403. `django/db/models/fields/tuple_lookups.py:287:20` — `isinstance(vals, (tuple, list))`
404. `django/db/models/functions/datetime.py:59:40` — `tuple(params)`
405. `django/db/models/functions/datetime.py:65:40` — `tuple(params)`
406. `django/db/models/functions/datetime.py:69:40` — `tuple(params)`
407. `django/db/models/functions/datetime.py:77:40` — `tuple(params)`
408. `django/db/models/functions/datetime.py:268:33` — `tuple(params)`
409. `django/db/models/functions/datetime.py:272:33` — `tuple(params)`
410. `django/db/models/functions/datetime.py:276:33` — `tuple(params)`
411. `django/db/models/functions/datetime.py:411:59` — `tuple(params)`
412. `django/db/models/functions/datetime.py:423:59` — `tuple(params)`
413. `django/db/models/indexes.py:35:16` — `isinstance(fields, (list, tuple))`
414. `django/db/models/indexes.py:37:16` — `isinstance(opclasses, (list, tuple))`
415. `django/db/models/indexes.py:59:31` — `isinstance(field, str)`
416. `django/db/models/indexes.py:65:23` — `list(fields)`
417. `django/db/models/indexes.py:75:24` — `tuple(include)`
418. `django/db/models/indexes.py:77:30` — `isinstance(expression, str)`
419. `django/db/models/lookups.py:254:25` — `list(params)`
420. `django/db/models/lookups.py:330:28` — `isinstance(prep_value, str)`
421. `django/db/models/lookups.py:373:21` — `tuple(params)`
422. `django/db/models/lookups.py:384:18` — `tuple(lhs_params)`
423. `django/db/models/lookups.py:384:38` — `tuple(rhs_params)`
424. `django/db/models/lookups.py:467:12` — `isinstance(rhs, int)`
425. `django/db/models/options.py:73:16` — `isinstance(option_together, (tuple, list))`
426. `django/db/models/options.py:76:16` — `isinstance(first_element, (tuple, list))`
427. `django/db/models/options.py:79:22` — `tuple(ot)`
428. `django/db/models/options.py:394:12` — `isinstance(connection, str)`
429. `django/db/models/options.py:716:16` — `tuple(result)`
430. `django/db/models/query.py:410:13` — `isinstance(k, int)`
431. `django/db/models/query.py:433:20` — `list(qs)`
432. `django/db/models/query.py:803:16` — `list(objs)`
433. `django/db/models/query.py:877:16` — `tuple(objs)`
434. `django/db/models/query.py:1066:33` — `isinstance(order_by, (tuple, list))`
435. `django/db/models/query.py:1157:23` — `tuple(id_list)`
436. `django/db/models/query.py:1244:16` — `isinstance(alias, str)`
437. `django/db/models/query.py:1257:26` — `tuple(new_order_by)`
438. `django/db/models/query.py:1369:19` — `tuple(expressions)`
439. `django/db/models/query.py:2175:16` — `list(self)`
440. `django/db/models/query.py:2454:24` — `isinstance(new_obj, list)`
441. `django/db/models/query.py:2609:27` — `list(rel_qs)`
442. `django/db/models/query_utils.py:112:16` — `isinstance(child, tuple)`
443. `django/db/models/query_utils.py:152:16` — `isinstance(child, tuple)`
444. `django/db/models/query_utils.py:213:16` — `isinstance(child, tuple)`
445. `django/db/models/query_utils.py:219:16` — `tuple(identity)`
446. `django/db/models/signals.py:20:12` — `isinstance(sender, str)`
447. `django/db/models/sql/compiler.py:91:33` — `bool(extra_select)`
448. `django/db/models/sql/compiler.py:280:20` — `isinstance(expression, str)`
449. `django/db/models/sql/compiler.py:283:22` — `isinstance(expression, int)`
450. `django/db/models/sql/compiler.py:742:18` — `list(inner_params)`
451. `django/db/models/sql/compiler.py:767:54` — `bool(combinator)`
452. `django/db/models/sql/compiler.py:977:38` — `tuple(params)`
453. `django/db/models/sql/compiler.py:1343:25` — `list(requested)`
454. `django/db/models/sql/compiler.py:1661:20` — `list(result)`
455. `django/db/models/sql/compiler.py:1672:24` — `isinstance(value, str)`
456. `django/db/models/sql/compiler.py:1920:16` — `list(rows)`
457. `django/db/models/sql/compiler.py:1956:43` — `tuple(params)`
458. `django/db/models/sql/compiler.py:2154:18` — `tuple(params)`
459. `django/db/models/sql/datastructures.py:103:16` — `isinstance(lhs, str)`
460. `django/db/models/sql/query.py:87:14` — `isinstance(child, tuple)`
461. `django/db/models/sql/query.py:101:8` — `isinstance(child, tuple)`
462. `django/db/models/sql/query.py:935:19` — `list(aliases)`
463. `django/db/models/sql/query.py:971:19` — `list(aliases)`
464. `django/db/models/sql/query.py:1308:14` — `isinstance(value, (list, tuple))`
465. `django/db/models/sql/query.py:1502:12` — `isinstance(filter_expr, dict)`
466. `django/db/models/sql/query.py:1564:25` — `list(value)`
467. `django/db/models/sql/query.py:2223:23` — `tuple(cols)`
468. `django/db/models/sql/query.py:2302:16` — `isinstance(item, str)`
469. `django/db/models/sql/query.py:2365:34` — `tuple(values_select)`
470. `django/db/models/sql/query.py:2377:25` — `tuple(group_by)`
471. `django/db/models/sql/query.py:2424:34` — `tuple(tables)`
472. `django/db/models/sql/query.py:2492:28` — `isinstance(value, str)`
473. `django/db/models/sql/query.py:2534:31` — `list(fields)`
474. `django/db/models/sql/query.py:2581:29` — `tuple(group_by)`
475. `django/db/models/sql/query.py:2583:30` — `tuple(field_names)`
476. `django/db/models/utils.py:12:12` — `isinstance(model, tuple)`
477. `django/db/models/utils.py:14:14` — `isinstance(model, str)`
478. `django/db/models/utils.py:46:44` — `tuple(self)`
479. `django/db/utils.py:210:16` — `isinstance(r, str)`
480. `django/dispatch/dispatcher.py:157:16` — `bool(sync_receivers)`
481. `django/dispatch/dispatcher.py:157:40` — `bool(async_receivers)`
482. `django/dispatch/dispatcher.py:487:12` — `isinstance(signal, (list, tuple))`
483. `django/forms/boundfield.py:203:24` — `bool(id_)`
484. `django/forms/fields.py:147:12` — `isinstance(widget, type)`
485. `django/forms/fields.py:611:12` — `isinstance(regex, str)`
486. `django/forms/fields.py:829:12` — `isinstance(value, str)`
487. `django/forms/fields.py:832:21` — `bool(value)`
488. `django/forms/fields.py:922:16` — `isinstance(v, (list, tuple))`
489. `django/forms/fields.py:973:18` — `isinstance(value, (list, tuple))`
490. `django/forms/fields.py:1123:34` — `isinstance(value, list)`
491. `django/forms/fields.py:1125:25` — `isinstance(value, (list, tuple))`
492. `django/forms/fields.py:1187:20` — `isinstance(initial, list)`
493. `django/forms/fields.py:1383:12` — `isinstance(converted, str)`
494. `django/forms/models.py:286:16` — `isinstance(value, str)`
495. `django/forms/models.py:1611:16` — `isinstance(value, (list, tuple))`
496. `django/forms/models.py:1663:21` — `isinstance(value, str)`
497. `django/forms/utils.py:34:12` — `isinstance(value, bool)`
498. `django/forms/utils.py:188:21` — `list(self)`
499. `django/forms/utils.py:191:24` — `list(self)`
500. `django/forms/utils.py:194:16` — `list(self)`
