# 500 Django superclass calls

Each entry identifies an unchanged Django 5.2.15 call by file, line, and one-based byte column. Fixture parents record the receiver and positional arguments. Each override runs on its defining subclass and on a further subclass. Complete constructors are marked.

1. `django/contrib/sessions/backends/db.py:18:9` · `SessionStore.__init__` (complete constructor) — `super().__init__(session_key)`
2. `django/db/migrations/operations/models.py:759:9` · `AlterUniqueTogether.__init__` (complete constructor) — `super().__init__(name, unique_together)`
3. `django/db/migrations/operations/models.py:771:9` · `AlterIndexTogether.__init__` (complete constructor) — `super().__init__(name, index_together)`
4. `django/contrib/admin/apps.py:26:9` · `AdminConfig.ready` (instance method) — `super().ready()`
5. `django/contrib/admin/checks.py:806:14` · `ModelAdminChecks.check` (instance method) — `super().check(admin_obj)`
6. `django/contrib/admin/checks.py:1244:14` · `InlineModelAdminChecks.check` (instance method) — `super().check(inline_obj)`
7. `django/contrib/admin/checks.py:1256:18` · `InlineModelAdminChecks._check_exclude_of_parent_model` (instance method) — `super()._check_exclude(obj)`
8. `django/contrib/admin/filters.py:97:9` · `SimpleListFilter.__init__` (constructor call) — `super().__init__(request, params, model, model_admin)`
9. `django/contrib/admin/filters.py:180:9` · `FieldListFilter.__init__` (constructor call) — `super().__init__(request, params, model, model_admin)`
10. `django/contrib/admin/filters.py:231:9` · `RelatedFieldListFilter.__init__` (constructor call) — `super().__init__(field, request, params, model, model_admin, field_path)`
11. `django/contrib/admin/filters.py:334:9` · `BooleanFieldListFilter.__init__` (constructor call) — `super().__init__(field, request, params, model, model_admin, field_path)`
12. `django/contrib/admin/filters.py:407:9` · `ChoicesFieldListFilter.__init__` (constructor call) — `super().__init__(field, request, params, model, model_admin, field_path)`
13. `django/contrib/admin/filters.py:527:9` · `DateFieldListFilter.__init__` (constructor call) — `super().__init__(field, request, params, model, model_admin, field_path)`
14. `django/contrib/admin/filters.py:582:9` · `AllValuesFieldListFilter.__init__` (constructor call) — `super().__init__(field, request, params, model, model_admin, field_path)`
15. `django/contrib/admin/filters.py:667:9` · `EmptyFieldListFilter.__init__` (constructor call) — `super().__init__(field, request, params, model, model_admin, field_path)`
16. `django/contrib/admin/forms.py:21:9` · `AdminAuthenticationForm.confirm_login_allowed` (instance method) — `super().confirm_login_allowed(user)`
17. `django/contrib/admin/helpers.py:492:9` · `InlineAdminForm.__init__` (constructor call) — `super().__init__( form, fieldsets, prepopulated_fields, readonly_fields, model_admin )`
18. `django/contrib/admin/helpers.py:561:9` · `AdminErrorList.__init__` (constructor call) — `super().__init__()`
19. `django/contrib/admin/options.py:687:9` · `ModelAdmin.__init__` (constructor call) — `super().__init__()`
20. `django/contrib/admin/options.py:2417:9` · `InlineModelAdmin.__init__` (constructor call) — `super().__init__()`
21. `django/contrib/admin/options.py:2519:26` · `DeleteProtectedModelForm.is_valid` (instance method) — `super().is_valid()`
22. `django/contrib/admin/options.py:2529:24` · `DeleteProtectedModelForm.has_changed` (instance method) — `super().has_changed()`
23. `django/contrib/admin/options.py:2544:20` · `InlineModelAdmin.get_queryset` (instance method) — `super().get_queryset(request)`
24. `django/contrib/admin/options.py:2576:16` · `InlineModelAdmin.has_add_permission` (instance method) — `super().has_add_permission(request)`
25. `django/contrib/admin/options.py:2582:16` · `InlineModelAdmin.has_change_permission` (instance method) — `super().has_change_permission(request)`
26. `django/contrib/admin/options.py:2588:16` · `InlineModelAdmin.has_delete_permission` (instance method) — `super().has_delete_permission(request, obj)`
27. `django/contrib/admin/options.py:2595:16` · `InlineModelAdmin.has_view_permission` (instance method) — `super().has_view_permission(request)`
28. `django/contrib/admin/templatetags/base.py:47:16` · `InclusionAdminNode.render` (instance method) — `super().render(context)`
29. `django/contrib/admin/utils.py:212:14` · `NestedObjects.related_objects` (instance method) — `super().related_objects(related_model, related_fields, objs)`
30. `django/contrib/admin/widgets.py:40:9` · `FilteredSelectMultiple.__init__` (constructor call) — `super().__init__(attrs, choices)`
31. `django/contrib/admin/widgets.py:43:19` · `FilteredSelectMultiple.get_context` (instance method) — `super().get_context(name, value, attrs)`
32. `django/contrib/admin/widgets.py:98:19` · `AdminSplitDateTime.get_context` (instance method) — `super().get_context(name, value, attrs)`
33. `django/contrib/admin/widgets.py:144:9` · `ForeignKeyRawIdWidget.__init__` (constructor call) — `super().__init__(attrs)`
34. `django/contrib/admin/widgets.py:147:19` · `ForeignKeyRawIdWidget.get_context` (instance method) — `super().get_context(name, value, attrs)`
35. `django/contrib/admin/widgets.py:225:19` · `ManyToManyRawIdWidget.get_context` (instance method) — `super().get_context(name, value, attrs)`
36. `django/contrib/admin/widgets.py:392:19` · `AdminURLFieldWidget.get_context` (instance method) — `super().get_context(name, value, attrs)`
37. `django/contrib/auth/admin.py:88:16` · `UserAdmin.get_fieldsets` (instance method) — `super().get_fieldsets(request, obj)`
38. `django/contrib/auth/admin.py:107:13` · `UserAdmin.get_urls` (instance method) — `super().get_urls()`
39. `django/contrib/auth/admin.py:113:54` · `UserAdmin.lookup_allowed` (instance method) — `super().lookup_allowed( lookup, value, request )`
40. `django/contrib/auth/admin.py:152:16` · `UserAdmin._add_view` (instance method) — `super().add_view(request, form_url, extra_context)`
41. `django/contrib/auth/admin.py:256:16` · `UserAdmin.response_add` (instance method) — `super().response_add(request, obj, post_url_continue)`
42. `django/contrib/auth/backends.py:170:36` · `ModelBackend.get_all_permissions` (instance method) — `super().get_all_permissions(user_obj)`
43. `django/contrib/auth/forms.py:41:19` · `ReadOnlyPasswordHashWidget.get_context` (instance method) — `super().get_context(name, value, attrs)`
44. `django/contrib/auth/forms.py:81:17` · `UsernameField.to_python` (instance method) — `super().to_python(value)`
45. `django/contrib/auth/forms.py:93:15` · `UsernameField.widget_attrs` (instance method) — `super().widget_attrs(widget)`
46. `django/contrib/auth/forms.py:214:9` · `SetUnusablePasswordMixin.validate_passwords` (instance method) — `super().validate_passwords(password1_field_name, password2_field_name)`
47. `django/contrib/auth/forms.py:255:16` · `BaseUserCreationForm.clean` (instance method) — `super().clean()`
48. `django/contrib/auth/forms.py:258:9` · `BaseUserCreationForm._post_clean` (instance method) — `super()._post_clean()`
49. `django/contrib/auth/forms.py:525:16` · `SetPasswordForm.clean` (instance method) — `super().clean()`
50. `django/contrib/auth/forms.py:595:16` · `AdminPasswordChangeForm.clean` (instance method) — `super().clean()`
51. `django/contrib/auth/middleware.py:121:9` · `RemoteUserMiddleware.__init__` (constructor call) — `super().__init__()`
52. `django/contrib/auth/models.py:498:9` · `AbstractUser.clean` (instance method) — `super().clean()`
53. `django/contrib/auth/views.py:102:18` · `LoginView.get_form_kwargs` (instance method) — `super().get_form_kwargs()`
54. `django/contrib/auth/views.py:243:16` · `PasswordResetView.form_valid` (instance method) — `super().form_valid(form)`
55. `django/contrib/auth/views.py:317:18` · `PasswordResetConfirmView.get_form_kwargs` (instance method) — `super().get_form_kwargs()`
56. `django/contrib/auth/views.py:326:16` · `PasswordResetConfirmView.form_valid` (instance method) — `super().form_valid(form)`
57. `django/contrib/auth/views.py:367:18` · `PasswordChangeView.get_form_kwargs` (instance method) — `super().get_form_kwargs()`
58. `django/contrib/auth/views.py:376:16` · `PasswordChangeView.form_valid` (instance method) — `super().form_valid(form)`
59. `django/contrib/contenttypes/admin.py:141:24` · `PermissionProtectedModelForm.has_changed` (instance method) — `super().has_changed()`
60. `django/contrib/contenttypes/fields.py:57:27` · `GenericForeignKey.get_attname_column` (instance method) — `super().get_attname_column()`
61. `django/contrib/contenttypes/fields.py:593:13` · `GenericRelatedObjectManager.__init__` (constructor call) — `super().__init__()`
62. `django/contrib/contenttypes/fields.py:640:28` · `GenericRelatedObjectManager.get_queryset` (instance method) — `super().get_queryset()`
63. `django/contrib/contenttypes/fields.py:660:55` · `GenericRelatedObjectManager.get_prefetch_querysets` (instance method) — `super().get_queryset()`
64. `django/contrib/contenttypes/fields.py:807:20` · `GenericRelatedObjectManager.create` (instance method) — `super().using(db)`
65. `django/contrib/contenttypes/fields.py:820:20` · `GenericRelatedObjectManager.get_or_create` (instance method) — `super().using(db)`
66. `django/contrib/contenttypes/fields.py:833:20` · `GenericRelatedObjectManager.update_or_create` (instance method) — `super().using(db)`
67. `django/contrib/contenttypes/forms.py:52:16` · `BaseGenericInlineFormSet.initial_form_count` (instance method) — `super().initial_form_count()`
68. `django/contrib/flatpages/forms.py:74:16` · `FlatpageForm.clean` (instance method) — `super().clean()`
69. `django/contrib/gis/db/backends/base/operations.py:148:9` · `BaseSpatialOperations.check_expression_support` (instance method) — `super().check_expression_support(expression)`
70. `django/contrib/gis/db/backends/base/operations.py:178:22` · `BaseSpatialOperations.get_db_converters` (instance method) — `super().get_db_converters(expression)`
71. `django/contrib/gis/db/backends/mysql/schema.py:21:16` · `MySQLGISSchemaEditor.skip_default` (instance method) — `super().skip_default(field)`
72. `django/contrib/gis/db/backends/mysql/schema.py:26:16` · `MySQLGISSchemaEditor.quote_value` (instance method) — `super().quote_value(value)`
73. `django/contrib/gis/db/backends/mysql/schema.py:45:16` · `MySQLGISSchemaEditor._field_indexes_sql` (instance method) — `super()._field_indexes_sql(model, field)`
74. `django/contrib/gis/db/backends/mysql/schema.py:59:9` · `MySQLGISSchemaEditor.remove_field` (instance method) — `super().remove_field(model, field)`
75. `django/contrib/gis/db/backends/oracle/operations.py:138:16` · `OracleOperations.geo_quote_name` (instance method) — `super().geo_quote_name(name)`
76. `django/contrib/gis/db/backends/oracle/operations.py:202:16` · `OracleOperations.get_geom_placeholder` (instance method) — `super().get_geom_placeholder(f, value, compiler)`
77. `django/contrib/gis/db/backends/oracle/operations.py:228:16` · `OracleOperations.modify_insert_params` (instance method) — `super().modify_insert_params(placeholder, params)`
78. `django/contrib/gis/db/backends/oracle/schema.py:41:16` · `OracleGISSchemaEditor.quote_value` (instance method) — `super().quote_value(value)`
79. `django/contrib/gis/db/backends/oracle/schema.py:46:16` · `OracleGISSchemaEditor._field_indexes_sql` (instance method) — `super()._field_indexes_sql(model, field)`
80. `django/contrib/gis/db/backends/oracle/schema.py:49:22` · `OracleGISSchemaEditor.column_sql` (instance method) — `super().column_sql(model, field, include_default)`
81. `django/contrib/gis/db/backends/oracle/schema.py:67:9` · `OracleGISSchemaEditor.create_model` (instance method) — `super().create_model(model)`
82. `django/contrib/gis/db/backends/oracle/schema.py:71:9` · `OracleGISSchemaEditor.delete_model` (instance method) — `super().delete_model(model)`
83. `django/contrib/gis/db/backends/oracle/schema.py:80:9` · `OracleGISSchemaEditor.add_field` (instance method) — `super().add_field(model, field)`
84. `django/contrib/gis/db/backends/oracle/schema.py:94:9` · `OracleGISSchemaEditor.remove_field` (instance method) — `super().remove_field(model, field)`
85. `django/contrib/gis/db/backends/postgis/base.py:113:9` · `DatabaseWrapper.prepare_database` (instance method) — `super().prepare_database()`
86. `django/contrib/gis/db/backends/postgis/base.py:126:22` · `DatabaseWrapper.get_new_connection` (instance method) — `super().get_new_connection(conn_params)`
87. `django/contrib/gis/db/backends/postgis/introspection.py:33:16` · `PostGISIntrospection.get_field_type` (instance method) — `super().get_field_type(data_type, description)`
88. `django/contrib/gis/db/backends/postgis/operations.py:109:9` · `ST_Polygon.__init__` (constructor call) — `super().__init__(expr)`
89. `django/contrib/gis/db/backends/postgis/schema.py:24:16` · `PostGISSchemaEditor._field_should_be_indexed` (instance method) — `super()._field_should_be_indexed(model, field)`
90. `django/contrib/gis/db/backends/postgis/schema.py:39:20` · `PostGISSchemaEditor._alter_column_type_sql` (instance method) — `super()._alter_column_type_sql( table, old_field, new_field, new_type, old_collation, new_collation )`
91. `django/contrib/gis/db/backends/spatialite/base.py:41:16` · `DatabaseWrapper.get_new_connection` (instance method) — `super().get_new_connection(conn_params)`
92. `django/contrib/gis/db/backends/spatialite/base.py:71:9` · `DatabaseWrapper.prepare_database` (instance method) — `super().prepare_database()`
93. `django/contrib/gis/db/backends/spatialite/introspection.py:66:23` · `SpatiaLiteIntrospection.get_constraints` (instance method) — `super().get_constraints(cursor, table_name)`
94. `django/contrib/gis/db/backends/spatialite/operations.py:21:23` · `SpatialiteNullCheckOperator.as_sql` (instance method) — `super().as_sql(connection, lookup, template_params, sql_params)`
95. `django/contrib/gis/db/backends/spatialite/schema.py:43:20` · `SpatialiteSchemaEditor.column_sql` (instance method) — `super().column_sql(model, field, include_default)`
96. `django/contrib/gis/db/backends/spatialite/schema.py:85:9` · `SpatialiteSchemaEditor.create_model` (instance method) — `super().create_model(model)`
97. `django/contrib/gis/db/backends/spatialite/schema.py:122:13` · `SpatialiteSchemaEditor.add_field` (instance method) — `super().add_field(model, field)`
98. `django/contrib/gis/db/backends/spatialite/schema.py:135:13` · `SpatialiteSchemaEditor.remove_field` (instance method) — `super().remove_field(model, field)`
99. `django/contrib/gis/db/backends/spatialite/schema.py:156:9` · `SpatialiteSchemaEditor.alter_db_table` (instance method) — `super().alter_db_table(model, old_db_table, new_db_table)`
100. `django/contrib/gis/db/models/aggregates.py:52:13` · `GeoAggregate.resolve_expression` (instance method) — `super().resolve_expression(query, allow_joins, reuse, summarize, for_save)`
101. `django/contrib/gis/db/models/fields.py:111:36` · `BaseSpatialField.deconstruct` (instance method) — `super().deconstruct()`
102. `django/contrib/gis/db/models/fields.py:190:15` · `BaseSpatialField.get_prep_value` (instance method) — `super().get_prep_value(value)`
103. `django/contrib/gis/db/models/fields.py:279:36` · `GeometryField.deconstruct` (instance method) — `super().deconstruct()`
104. `django/contrib/gis/db/models/fields.py:409:16` · `RasterField.db_type` (instance method) — `super().db_type(connection)`
105. `django/contrib/gis/db/models/fields.py:434:16` · `RasterField.get_transform` (instance method) — `super().get_transform(name)`
106. `django/contrib/gis/db/models/lookups.py:23:9` · `GISLookup.__init__` (constructor call) — `super().__init__(lhs, rhs)`
107. `django/contrib/gis/db/models/lookups.py:63:20` · `GISLookup.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
108. `django/contrib/gis/db/models/lookups.py:66:27` · `GISLookup.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
109. `django/contrib/gis/db/models/lookups.py:286:23` · `RelateLookup.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
110. `django/contrib/gis/db/models/lookups.py:349:16` · `DWithinLookup.process_distance` (instance method) — `super().process_distance(compiler, connection)`
111. `django/contrib/gis/db/models/lookups.py:354:27` · `DWithinLookup.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
112. `django/contrib/gis/db/models/proxy.py:20:9` · `SpatialProxy.__init__` (constructor call) — `super().__init__(field)`
113. `django/contrib/gis/db/models/sql/conversion.py:16:9` · `AreaField.__init__` (constructor call) — `super().__init__()`
114. `django/contrib/gis/db/models/sql/conversion.py:49:9` · `DistanceField.__init__` (constructor call) — `super().__init__()`
115. `django/contrib/gis/db/models/sql/conversion.py:55:16` · `DistanceField.get_prep_value` (instance method) — `super().get_prep_value(value)`
116. `django/contrib/gis/feeds.py:93:17` · `GeoRSSFeed.rss_attributes` (instance method) — `super().rss_attributes()`
117. `django/contrib/gis/feeds.py:98:9` · `GeoRSSFeed.add_item_elements` (instance method) — `super().add_item_elements(handler, item)`
118. `django/contrib/gis/feeds.py:102:9` · `GeoRSSFeed.add_root_elements` (instance method) — `super().add_root_elements(handler)`
119. `django/contrib/gis/feeds.py:108:17` · `GeoAtom1Feed.root_attributes` (instance method) — `super().root_attributes()`
120. `django/contrib/gis/feeds.py:113:9` · `GeoAtom1Feed.add_item_elements` (instance method) — `super().add_item_elements(handler, item)`
121. `django/contrib/gis/feeds.py:117:9` · `GeoAtom1Feed.add_root_elements` (instance method) — `super().add_root_elements(handler)`
122. `django/contrib/gis/feeds.py:123:17` · `W3CGeoFeed.rss_attributes` (instance method) — `super().rss_attributes()`
123. `django/contrib/gis/feeds.py:128:9` · `W3CGeoFeed.add_item_elements` (instance method) — `super().add_item_elements(handler, item)`
124. `django/contrib/gis/feeds.py:132:9` · `W3CGeoFeed.add_root_elements` (instance method) — `super().add_root_elements(handler)`
125. `django/contrib/gis/forms/fields.py:73:16` · `GeometryField.clean` (instance method) — `super().clean(value)`
126. `django/contrib/gis/forms/widgets.py:44:19` · `BaseGeometryWidget.get_context` (instance method) — `super().get_context(name, value, attrs)`
127. `django/contrib/gis/forms/widgets.py:103:16` · `OpenLayersWidget.deserialize` (instance method) — `super().deserialize(value)`
128. `django/contrib/gis/forms/widgets.py:121:9` · `OSMWidget.__init__` (constructor call) — `super().__init__()`
129. `django/contrib/gis/gdal/geometries.py:601:62` · `Point._geos_ptr` (instance method) — `super()._geos_ptr()`
130. `django/contrib/gis/gdal/raster/band.py:260:9` · `BandList.__init__` (constructor call) — `super().__init__()`
131. `django/contrib/gis/geos/geometry.py:776:9` · `GEOSGeometry.__init__` (constructor call) — `super().__init__(g, None)`
132. `django/contrib/gis/geos/io.py:22:29` · `WKBReader.read` (instance method) — `super().read(wkb)`
133. `django/contrib/gis/geos/io.py:28:29` · `WKTReader.read` (instance method) — `super().read(wkt)`
134. `django/contrib/gis/geos/point.py:44:40` · `Point._to_pickle_wkb` (instance method) — `super()._to_pickle_wkb()`
135. `django/contrib/gis/geos/point.py:47:57` · `Point._from_pickle_wkb` (instance method) — `super()._from_pickle_wkb(wkb)`
136. `django/contrib/gis/geos/point.py:51:70` · `Point._ogr_ptr` (instance method) — `super()._ogr_ptr()`
137. `django/contrib/gis/geos/prototypes/io.py:201:9` · `WKTWriter.__init__` (constructor call) — `super().__init__()`
138. `django/contrib/gis/geos/prototypes/io.py:254:9` · `WKBWriter.__init__` (constructor call) — `super().__init__()`
139. `django/contrib/gis/management/commands/inspectdb.py:8:49` · `Command.get_field_type` (instance method) — `super().get_field_type( connection, table_name, row )`
140. `django/contrib/gis/serializers/geojson.py:14:9` · `Serializer._init_options` (instance method) — `super()._init_options()`
141. `django/contrib/gis/serializers/geojson.py:34:9` · `Serializer.start_object` (instance method) — `super().start_object(obj)`
142. `django/contrib/gis/serializers/geojson.py:72:13` · `Serializer.handle_field` (instance method) — `super().handle_field(obj, field)`
143. `django/contrib/messages/storage/cookie.py:26:16` · `MessageEncoder.default` (instance method) — `super().default(obj)`
144. `django/contrib/messages/views.py:12:20` · `SuccessMessageMixin.form_valid` (instance method) — `super().form_valid(form)`
145. `django/contrib/postgres/aggregates/mixins.py:31:16` · `OrderableAggMixin.get_source_expressions` (instance method) — `super().get_source_expressions()`
146. `django/contrib/postgres/aggregates/mixins.py:35:16` · `OrderableAggMixin.set_source_expressions` (instance method) — `super().set_source_expressions(exprs)`
147. `django/contrib/postgres/constraints.py:131:30` · `ExclusionConstraint.deconstruct` (instance method) — `super().deconstruct()`
148. `django/contrib/postgres/fields/array.py:57:52` · `ArrayField._choices_is_value` (class method) — `super()._choices_is_value(value)`
149. `django/contrib/postgres/fields/array.py:102:9` · `ArrayField.set_attributes_from_name` (instance method) — `super().set_attributes_from_name(name)`
150. `django/contrib/postgres/fields/array.py:118:21` · `ArrayField.db_parameters` (instance method) — `super().db_parameters(connection)`
151. `django/contrib/postgres/fields/array.py:134:36` · `ArrayField.deconstruct` (instance method) — `super().deconstruct()`
152. `django/contrib/postgres/fields/array.py:174:21` · `ArrayField.get_transform` (instance method) — `super().get_transform(name)`
153. `django/contrib/postgres/fields/array.py:195:9` · `ArrayField.validate` (instance method) — `super().validate(value, model_instance)`
154. `django/contrib/postgres/fields/array.py:214:9` · `ArrayField.run_validators` (instance method) — `super().run_validators(value)`
155. `django/contrib/postgres/fields/array.py:259:9` · `ArrayRHSMixin.__init__` (constructor call) — `super().__init__(lhs, rhs)`
156. `django/contrib/postgres/fields/array.py:262:27` · `ArrayRHSMixin.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
157. `django/contrib/postgres/fields/array.py:311:18` · `ArrayInLookup.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
158. `django/contrib/postgres/fields/hstore.py:25:21` · `HStoreField.get_transform` (instance method) — `super().get_transform(name)`
159. `django/contrib/postgres/fields/hstore.py:31:9` · `HStoreField.validate` (instance method) — `super().validate(value, model_instance)`
160. `django/contrib/postgres/fields/hstore.py:57:17` · `HStoreField.get_prep_value` (instance method) — `super().get_prep_value(value)`
161. `django/contrib/postgres/fields/ranges.py:84:52` · `RangeField._choices_is_value` (class method) — `super()._choices_is_value(value)`
162. `django/contrib/postgres/fields/ranges.py:111:9` · `RangeField.set_attributes_from_name` (instance method) — `super().set_attributes_from_name(name)`
163. `django/contrib/postgres/fields/ranges.py:154:16` · `ContinuousRangeField.get_prep_value` (instance method) — `super().get_prep_value(value)`
164. `django/contrib/postgres/fields/ranges.py:161:36` · `ContinuousRangeField.deconstruct` (instance method) — `super().deconstruct()`
165. `django/contrib/postgres/fields/ranges.py:216:16` · `RangeContains.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
166. `django/contrib/postgres/fields/ranges.py:238:16` · `DateTimeRangeContains.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
167. `django/contrib/postgres/fields/ranges.py:241:23` · `DateTimeRangeContains.as_postgresql` (instance method) — `super().as_postgresql(compiler, connection)`
168. `django/contrib/postgres/fields/ranges.py:276:27` · `RangeContainedBy.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
169. `django/contrib/postgres/fields/ranges.py:283:27` · `RangeContainedBy.process_lhs` (instance method) — `super().process_lhs(compiler, connection)`
170. `django/contrib/postgres/forms/array.py:34:17` · `SimpleArrayField.clean` (instance method) — `super().clean(value)`
171. `django/contrib/postgres/forms/array.py:70:9` · `SimpleArrayField.validate` (instance method) — `super().validate(value)`
172. `django/contrib/postgres/forms/array.py:88:9` · `SimpleArrayField.run_validators` (instance method) — `super().run_validators(value)`
173. `django/contrib/postgres/forms/array.py:113:16` · `SimpleArrayField.has_changed` (instance method) — `super().has_changed(initial, data)`
174. `django/contrib/postgres/forms/array.py:148:19` · `SplitArrayWidget.get_context` (instance method) — `super().get_context(name, value, attrs)`
175. `django/contrib/postgres/forms/array.py:209:17` · `SplitArrayField.to_python` (instance method) — `super().to_python(value)`
176. `django/contrib/postgres/forms/array.py:251:16` · `SplitArrayField.has_changed` (instance method) — `super().has_changed(initial, data)`
177. `django/contrib/postgres/forms/hstore.py:59:16` · `HStoreField.has_changed` (instance method) — `super().has_changed(initial_value, data)`
178. `django/contrib/postgres/forms/ranges.py:25:9` · `RangeWidget.__init__` (constructor call) — `super().__init__(widgets, attrs)`
179. `django/contrib/postgres/forms/ranges.py:37:9` · `HiddenRangeWidget.__init__` (constructor call) — `super().__init__(HiddenInput, attrs)`
180. `django/contrib/postgres/indexes.py:67:30` · `BloomIndex.deconstruct` (instance method) — `super().deconstruct()`
181. `django/contrib/postgres/indexes.py:98:30` · `BrinIndex.deconstruct` (instance method) — `super().deconstruct()`
182. `django/contrib/postgres/indexes.py:125:30` · `BTreeIndex.deconstruct` (instance method) — `super().deconstruct()`
183. `django/contrib/postgres/indexes.py:154:30` · `GinIndex.deconstruct` (instance method) — `super().deconstruct()`
184. `django/contrib/postgres/indexes.py:181:30` · `GistIndex.deconstruct` (instance method) — `super().deconstruct()`
185. `django/contrib/postgres/indexes.py:205:30` · `HashIndex.deconstruct` (instance method) — `super().deconstruct()`
186. `django/contrib/postgres/indexes.py:225:30` · `SpGistIndex.deconstruct` (instance method) — `super().deconstruct()`
187. `django/contrib/postgres/lookups.py:27:16` · `Overlap.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
188. `django/contrib/postgres/lookups.py:62:27` · `SearchLookup.process_lhs` (instance method) — `super().process_lhs(qn, connection)`
189. `django/contrib/postgres/operations.py:243:16` · `CreateCollation.reduce` (instance method) — `super().reduce(operation, app_label)`
190. `django/contrib/postgres/operations.py:284:9` · `AddConstraintNotValid.__init__` (constructor call) — `super().__init__(model_name, constraint)`
191. `django/contrib/postgres/search.py:22:27` · `SearchVectorExact.process_rhs` (instance method) — `super().process_rhs(qn, connection)`
192. `django/contrib/postgres/search.py:49:9` · `SearchConfig.__init__` (constructor call) — `super().__init__()`
193. `django/contrib/postgres/search.py:105:20` · `SearchVector.resolve_expression` (instance method) — `super().resolve_expression( query, allow_joins, reuse, summarize, for_save )`
194. `django/contrib/postgres/search.py:155:9` · `CombinedSearchVector.__init__` (constructor call) — `super().__init__(lhs, connector, rhs, output_field)`
195. `django/contrib/postgres/search.py:219:23` · `SearchQuery.as_sql` (instance method) — `super().as_sql(compiler, connection, function, template)`
196. `django/contrib/postgres/search.py:237:9` · `CombinedSearchQuery.__init__` (constructor call) — `super().__init__(lhs, connector, rhs, output_field)`
197. `django/contrib/redirects/middleware.py:21:9` · `RedirectFallbackMiddleware.__init__` (constructor call) — `super().__init__(get_response)`
198. `django/contrib/sessions/backends/cache.py:17:9` · `SessionStore.__init__` (constructor call) — `super().__init__(session_key)`
199. `django/contrib/sessions/backends/cached_db.py:25:9` · `SessionStore.__init__` (constructor call) — `super().__init__(session_key)`
200. `django/contrib/sessions/backends/cached_db.py:78:16` · `SessionStore.exists` (instance method) — `super().exists(session_key)`
201. `django/contrib/sessions/backends/cached_db.py:89:9` · `SessionStore.save` (instance method) — `super().save(must_create)`
202. `django/contrib/sessions/backends/cached_db.py:107:9` · `SessionStore.delete` (instance method) — `super().delete(session_key)`
203. `django/contrib/sessions/backends/file.py:26:9` · `SessionStore.__init__` (constructor call) — `super().__init__(session_key)`
204. `django/contrib/sessions/middleware.py:14:9` · `SessionMiddleware.__init__` (constructor call) — `super().__init__(get_response)`
205. `django/contrib/sites/managers.py:13:9` · `CurrentSiteManager.__init__` (constructor call) — `super().__init__()`
206. `django/contrib/sites/managers.py:62:13` · `CurrentSiteManager.get_queryset` (instance method) — `super() .get_queryset()`
207. `django/contrib/staticfiles/handlers.py:76:9` · `StaticFilesHandler.__init__` (constructor call) — `super().__init__()`
208. `django/contrib/staticfiles/management/commands/findstatic.py:12:9` · `Command.add_arguments` (instance method) — `super().add_arguments(parser)`
209. `django/contrib/staticfiles/management/commands/runserver.py:12:9` · `Command.add_arguments` (instance method) — `super().add_arguments(parser)`
210. `django/contrib/staticfiles/storage.py:44:16` · `StaticFilesStorage.path` (instance method) — `super().path(name)`
211. `django/contrib/staticfiles/storage.py:185:21` · `HashedFilesMixin._url` (instance method) — `super().url(hashed_name)`
212. `django/core/cache/backends/db.py:34:9` · `BaseDatabaseCache.__init__` (constructor call) — `super().__init__(params)`
213. `django/core/cache/backends/filebased.py:23:9` · `FileBasedCache.__init__` (constructor call) — `super().__init__(params)`
214. `django/core/cache/backends/locmem.py:21:9` · `LocMemCache.__init__` (constructor call) — `super().__init__(params)`
215. `django/core/cache/backends/memcached.py:17:9` · `BaseMemcachedCache.__init__` (constructor call) — `super().__init__(params)`
216. `django/core/cache/backends/redis.py:162:9` · `RedisCache.__init__` (constructor call) — `super().__init__(params)`
217. `django/core/exceptions.py:146:9` · `ValidationError.__init__` (constructor call) — `super().__init__(message, code, params)`
218. `django/core/files/storage/filesystem.py:198:16` · `FileSystemStorage.get_alternative_name` (instance method) — `super().get_alternative_name(file_root, file_ext)`
219. `django/core/files/storage/memory.py:49:9` · `InMemoryFileNode.__init__` (constructor call) — `super().__init__(content, name)`
220. `django/core/files/storage/memory.py:56:16` · `InMemoryFileNode.open` (instance method) — `super().open(mode)`
221. `django/core/files/storage/memory.py:59:9` · `InMemoryFileNode.write` (instance method) — `super().write(data)`
222. `django/core/files/uploadedfile.py:39:9` · `UploadedFile.__init__` (constructor call) — `super().__init__(file, name)`
223. `django/core/files/uploadedfile.py:80:9` · `TemporaryUploadedFile.__init__` (constructor call) — `super().__init__(file, name, content_type, size, charset, content_type_extra)`
224. `django/core/files/uploadedfile.py:111:9` · `InMemoryUploadedFile.__init__` (constructor call) — `super().__init__(file, name, content_type, size, charset, content_type_extra)`
225. `django/core/handlers/asgi.py:116:44` · `ASGIRequest._get_scheme` (instance method) — `super()._get_scheme()`
226. `django/core/handlers/asgi.py:139:9` · `ASGIRequest.close` (instance method) — `super().close()`
227. `django/core/handlers/asgi.py:151:9` · `ASGIHandler.__init__` (constructor call) — `super().__init__()`
228. `django/core/handlers/asgi.py:299:20` · `ASGIHandler.handle_uncaught_exception` (instance method) — `super().handle_uncaught_exception(request, resolver, exc_info)`
229. `django/core/mail/message.py:467:9` · `EmailMultiAlternatives.__init__` (constructor call) — `super().__init__( subject, body, from_email, to, bcc, connection, attachments, headers, cc, reply_to, )`
230. `django/core/management/base.py:72:16` · `CommandParser.parse_args` (instance method) — `super().parse_args(args, namespace)`
231. `django/core/management/base.py:76:13` · `CommandParser.error` (instance method) — `super().error(message)`
232. `django/core/management/commands/migrate.py:93:18` · `Command.get_check_kwargs` (instance method) — `super().get_check_kwargs(options)`
233. `django/core/management/commands/runserver.py:132:28` · `Command.inner_run` (instance method) — `super().get_check_kwargs(options)`
234. `django/core/management/commands/sqlflush.py:15:9` · `Command.add_arguments` (instance method) — `super().add_arguments(parser)`
235. `django/core/management/commands/sqlsequencereset.py:13:9` · `Command.add_arguments` (instance method) — `super().add_arguments(parser)`
236. `django/core/management/commands/test.py:24:9` · `Command.run_from_argv` (instance method) — `super().run_from_argv(argv)`
237. `django/core/serializers/json.py:78:24` · `Deserializer._handle_object` (instance method) — `super()._handle_object(obj)`
238. `django/core/serializers/json.py:114:20` · `DjangoJSONEncoder.default` (instance method) — `super().default(o)`
239. `django/core/serializers/jsonl.py:54:24` · `Deserializer._handle_object` (instance method) — `super()._handle_object(obj)`
240. `django/core/serializers/pyyaml.py:54:17` · `Serializer._value_from_field` (instance method) — `super()._value_from_field(obj, field)`
241. `django/core/serializers/pyyaml.py:83:24` · `Deserializer._handle_object` (instance method) — `super()._handle_object(obj)`
242. `django/core/serializers/xml_serializer.py:489:9` · `DTDForbidden.__init__` (constructor call) — `super().__init__()`
243. `django/core/serializers/xml_serializer.py:503:9` · `EntitiesForbidden.__init__` (constructor call) — `super().__init__()`
244. `django/core/serializers/xml_serializer.py:520:9` · `ExternalReferenceForbidden.__init__` (constructor call) — `super().__init__()`
245. `django/core/servers/basehttp.py:83:13` · `WSGIServer.handle_error` (instance method) — `super().handle_error(request, client_address)`
246. `django/core/servers/basehttp.py:103:9` · `ThreadedWSGIServer.process_request_thread` (instance method) — `super().process_request_thread(request, client_address)`
247. `django/core/servers/basehttp.py:111:9` · `ThreadedWSGIServer.close_request` (instance method) — `super().close_request(request)`
248. `django/core/servers/basehttp.py:133:9` · `ServerHandler.cleanup_headers` (instance method) — `super().cleanup_headers()`
249. `django/core/servers/basehttp.py:158:9` · `ServerHandler.close` (instance method) — `super().close()`
250. `django/core/servers/basehttp.py:174:13` · `ServerHandler.finish_response` (instance method) — `super().finish_response()`
251. `django/core/servers/basehttp.py:224:16` · `WSGIRequestHandler.get_environ` (instance method) — `super().get_environ()`
252. `django/core/signing.py:284:16` · `TimestampSigner.sign` (instance method) — `super().sign(value)`
253. `django/core/signing.py:291:18` · `TimestampSigner.unsign` (instance method) — `super().unsign(value)`
254. `django/core/validators.py:438:9` · `StepValueValidator.__init__` (constructor call) — `super().__init__(limit_value, message)`
255. `django/db/backends/ddl_references.py:95:9` · `Columns.__init__` (constructor call) — `super().__init__(table, columns)`
256. `django/db/backends/ddl_references.py:119:9` · `IndexName.__init__` (constructor call) — `super().__init__(table, columns)`
257. `django/db/backends/ddl_references.py:128:9` · `IndexColumns.__init__` (constructor call) — `super().__init__(table, columns, quote_name, col_suffixes)`
258. `django/db/backends/ddl_references.py:163:9` · `ForeignKeyName.__init__` (constructor call) — `super().__init__( from_table, from_columns, )`
259. `django/db/backends/ddl_references.py:169:16` · `ForeignKeyName.references_table` (instance method) — `super().references_table(table)`
260. `django/db/backends/ddl_references.py:174:16` · `ForeignKeyName.references_column` (instance method) — `super().references_column( table, column )`
261. `django/db/backends/ddl_references.py:179:9` · `ForeignKeyName.rename_table_references` (instance method) — `super().rename_table_references(old_table, new_table)`
262. `django/db/backends/ddl_references.py:183:9` · `ForeignKeyName.rename_column_references` (instance method) — `super().rename_column_references(table, old_column, new_column)`
263. `django/db/backends/ddl_references.py:248:9` · `Expressions.__init__` (constructor call) — `super().__init__(table, columns)`
264. `django/db/backends/ddl_references.py:254:9` · `Expressions.rename_table_references` (instance method) — `super().rename_table_references(old_table, new_table)`
265. `django/db/backends/mysql/base.py:266:9` · `DatabaseWrapper.init_connection_state` (instance method) — `super().init_connection_state()`
266. `django/db/backends/mysql/client.py:69:13` · `DatabaseClient.runshell` (instance method) — `super().runshell(parameters)`
267. `django/db/backends/mysql/compiler.py:30:20` · `SQLDeleteCompiler.as_sql` (instance method) — `super().as_sql()`
268. `django/db/backends/mysql/compiler.py:49:39` · `SQLUpdateCompiler.as_sql` (instance method) — `super().as_sql()`
269. `django/db/backends/mysql/creation.py:22:13` · `DatabaseCreation._execute_create_test_db` (instance method) — `super()._execute_create_test_db(cursor, parameters, keepdb)`
270. `django/db/backends/mysql/introspection.py:51:22` · `DatabaseIntrospection.get_field_type` (instance method) — `super().get_field_type(data_type, description)`
271. `django/db/backends/mysql/operations.py:301:16` · `DatabaseOperations.combine_expression` (instance method) — `super().combine_expression(connector, sub_expressions)`
272. `django/db/backends/mysql/operations.py:304:22` · `DatabaseOperations.get_db_converters` (instance method) — `super().get_db_converters(expression)`
273. `django/db/backends/mysql/operations.py:425:16` · `DatabaseOperations.conditional_expression_supported_in_where_clause` (instance method) — `super().conditional_expression_supported_in_where_clause(expression)`
274. `django/db/backends/mysql/operations.py:450:16` · `DatabaseOperations.on_conflict_suffix_sql` (instance method) — `super().on_conflict_suffix_sql( fields, on_conflict, update_fields, unique_fields, )`
275. `django/db/backends/mysql/schema.py:110:16` · `DatabaseSchemaEditor._column_default_sql` (instance method) — `super()._column_default_sql(field)`
276. `django/db/backends/mysql/schema.py:113:9` · `DatabaseSchemaEditor.add_field` (instance method) — `super().add_field(model, field)`
277. `django/db/backends/mysql/schema.py:138:9` · `DatabaseSchemaEditor.remove_constraint` (instance method) — `super().remove_constraint(model, constraint)`
278. `django/db/backends/mysql/schema.py:146:9` · `DatabaseSchemaEditor.remove_index` (instance method) — `super().remove_index(model, index)`
279. `django/db/backends/mysql/schema.py:149:16` · `DatabaseSchemaEditor._field_should_be_indexed` (instance method) — `super()._field_should_be_indexed(model, field)`
280. `django/db/backends/mysql/schema.py:239:16` · `DatabaseSchemaEditor._alter_column_type_sql` (instance method) — `super()._alter_column_type_sql( model, old_field, new_field, new_type, old_collation, new_collation )`
281. `django/db/backends/mysql/schema.py:249:20` · `DatabaseSchemaEditor._field_db_check` (instance method) — `super()._field_db_check(field, field_db_params)`
282. `django/db/backends/mysql/schema.py:258:16` · `DatabaseSchemaEditor._rename_field_sql` (instance method) — `super()._rename_field_sql(table, old_field, new_field, new_type)`
283. `django/db/backends/mysql/schema.py:265:23` · `DatabaseSchemaEditor._comment_sql` (instance method) — `super()._comment_sql(comment)`
284. `django/db/backends/mysql/schema.py:270:20` · `DatabaseSchemaEditor._alter_column_null_sql` (instance method) — `super()._alter_column_null_sql(model, old_field, new_field)`
285. `django/db/backends/oracle/base.py:311:9` · `DatabaseWrapper.init_connection_state` (instance method) — `super().init_connection_state()`
286. `django/db/backends/oracle/base.py:398:16` · `DatabaseWrapper.close_if_health_check_failed` (instance method) — `super().close_if_health_check_failed()`
287. `django/db/backends/oracle/introspection.py:57:16` · `DatabaseIntrospection.get_field_type` (instance method) — `super().get_field_type(data_type, description)`
288. `django/db/backends/oracle/operations.py:223:22` · `DatabaseOperations.get_db_converters` (instance method) — `super().get_db_converters(expression)`
289. `django/db/backends/oracle/operations.py:655:16` · `DatabaseOperations.combine_expression` (instance method) — `super().combine_expression(connector, sub_expressions)`
290. `django/db/backends/oracle/operations.py:714:16` · `DatabaseOperations.subtract_temporals` (instance method) — `super().subtract_temporals(internal_type, lhs, rhs)`
291. `django/db/backends/oracle/schema.py:48:9` · `DatabaseSchemaEditor.remove_field` (instance method) — `super().remove_field(model, field)`
292. `django/db/backends/oracle/schema.py:52:9` · `DatabaseSchemaEditor.delete_model` (instance method) — `super().delete_model(model)`
293. `django/db/backends/oracle/schema.py:75:13` · `DatabaseSchemaEditor.alter_field` (instance method) — `super().alter_field(model, old_field, new_field, strict)`
294. `django/db/backends/oracle/schema.py:155:9` · `DatabaseSchemaEditor._alter_field_type_workaround` (instance method) — `super().alter_field(model, new_temp_field, new_field)`
295. `django/db/backends/oracle/schema.py:181:16` · `DatabaseSchemaEditor._alter_column_type_sql` (instance method) — `super()._alter_column_type_sql( model, old_field, new_field, new_type, old_collation, new_collation )`
296. `django/db/backends/oracle/schema.py:204:24` · `DatabaseSchemaEditor._field_should_be_indexed` (instance method) — `super()._field_should_be_indexed(model, field)`
297. `django/db/backends/oracle/schema.py:252:16` · `DatabaseSchemaEditor._collate_sql` (instance method) — `super()._collate_sql(collation, old_collation, table_name)`
298. `django/db/backends/postgresql/base.py:398:9` · `DatabaseWrapper.init_connection_state` (instance method) — `super().init_connection_state()`
299. `django/db/backends/postgresql/base.py:501:16` · `DatabaseWrapper.close_if_health_check_failed` (instance method) — `super().close_if_health_check_failed()`
300. `django/db/backends/postgresql/base.py:507:18` · `DatabaseWrapper._nodb_cursor` (instance method) — `super()._nodb_cursor()`
301. `django/db/backends/postgresql/client.py:61:13` · `DatabaseClient.runshell` (instance method) — `super().runshell(parameters)`
302. `django/db/backends/postgresql/compiler.py:34:16` · `SQLCompiler.quote_name_unless_alias` (instance method) — `super().quote_name_unless_alias(name)`
303. `django/db/backends/postgresql/compiler.py:64:20` · `SQLInsertCompiler.assemble_as_sql` (instance method) — `super().assemble_as_sql(fields, value_rows)`
304. `django/db/backends/postgresql/creation.py:46:13` · `DatabaseCreation._execute_create_test_db` (instance method) — `super()._execute_create_test_db(cursor, parameters, keepdb)`
305. `django/db/backends/postgresql/creation.py:91:16` · `DatabaseCreation._destroy_test_db` (instance method) — `super()._destroy_test_db(test_database_name, verbosity)`
306. `django/db/backends/postgresql/introspection.py:42:22` · `DatabaseIntrospection.get_field_type` (instance method) — `super().get_field_type(data_type, description)`
307. `django/db/backends/postgresql/operations.py:156:16` · `DatabaseOperations.bulk_insert_sql` (instance method) — `super().bulk_insert_sql(fields, placeholder_rows)`
308. `django/db/backends/postgresql/operations.py:370:16` · `DatabaseOperations.subtract_temporals` (instance method) — `super().subtract_temporals(internal_type, lhs, rhs)`
309. `django/db/backends/postgresql/operations.py:407:16` · `DatabaseOperations.on_conflict_suffix_sql` (instance method) — `super().on_conflict_suffix_sql( fields, on_conflict, update_fields, unique_fields, )`
310. `django/db/backends/postgresql/operations.py:415:30` · `DatabaseOperations.prepare_join_on_clause` (instance method) — `super().prepare_join_on_clause( lhs_table, lhs_field, rhs_table, rhs_field )`
311. `django/db/backends/postgresql/psycopg_any.py:34:19` · `BaseTzLoader.load` (instance method) — `super().load(data)`
312. `django/db/backends/postgresql/psycopg_any.py:49:22` · `DjangoRangeDumper.upgrade` (instance method) — `super().upgrade(obj, format)`
313. `django/db/backends/postgresql/psycopg_any.py:113:22` · `Jsonb.getquoted` (instance method) — `super().getquoted()`
314. `django/db/backends/postgresql/schema.py:45:20` · `DatabaseSchemaEditor.execute` (instance method) — `super().execute(sql, params)`
315. `django/db/backends/postgresql/schema.py:48:16` · `DatabaseSchemaEditor.execute` (instance method) — `super().execute(sql, None)`
316. `django/db/backends/postgresql/schema.py:62:18` · `DatabaseSchemaEditor._field_indexes_sql` (instance method) — `super()._field_indexes_sql(model, field)`
317. `django/db/backends/postgresql/schema.py:216:27` · `DatabaseSchemaEditor._alter_column_type_sql` (instance method) — `super()._alter_column_type_sql( model, old_field, new_field, new_type, old_collation, new_collation )`
318. `django/db/backends/postgresql/schema.py:234:27` · `DatabaseSchemaEditor._alter_column_type_sql` (instance method) — `super()._alter_column_type_sql( model, old_field, new_field, new_type, old_collation, new_collation )`
319. `django/db/backends/postgresql/schema.py:259:20` · `DatabaseSchemaEditor._alter_column_type_sql` (instance method) — `super()._alter_column_type_sql( model, old_field, new_field, new_type, old_collation, new_collation )`
320. `django/db/backends/postgresql/schema.py:274:9` · `DatabaseSchemaEditor._alter_field` (instance method) — `super()._alter_field( model, old_field, new_field, old_type, new_type, old_db_params, new_db_params, strict, )`
321. `django/db/backends/postgresql/schema.py:314:16` · `DatabaseSchemaEditor._index_columns` (instance method) — `super()._index_columns(table, columns, col_suffixes, opclasses)`
322. `django/db/backends/postgresql/schema.py:330:16` · `DatabaseSchemaEditor._delete_index_sql` (instance method) — `super()._delete_index_sql(model, name, sql)`
323. `django/db/backends/sqlite3/base.py:356:20` · `SQLiteCursorWrapper.execute` (instance method) — `super().execute(query)`
324. `django/db/backends/sqlite3/base.py:360:16` · `SQLiteCursorWrapper.execute` (instance method) — `super().execute(query, params)`
325. `django/db/backends/sqlite3/base.py:371:16` · `SQLiteCursorWrapper.executemany` (instance method) — `super().executemany(query, param_list)`
326. `django/db/backends/sqlite3/introspection.py:63:22` · `DatabaseIntrospection.get_field_type` (instance method) — `super().get_field_type(data_type, description)`
327. `django/db/backends/sqlite3/operations.py:299:22` · `DatabaseOperations.get_db_converters` (instance method) — `super().get_db_converters(expression)`
328. `django/db/backends/sqlite3/operations.py:373:16` · `DatabaseOperations.combine_expression` (instance method) — `super().combine_expression(connector, sub_expressions)`
329. `django/db/backends/sqlite3/operations.py:435:16` · `DatabaseOperations.on_conflict_suffix_sql` (instance method) — `super().on_conflict_suffix_sql( fields, on_conflict, update_fields, unique_fields, )`
330. `django/db/backends/sqlite3/schema.py:283:13` · `DatabaseSchemaEditor.delete_model` (instance method) — `super().delete_model(model)`
331. `django/db/backends/sqlite3/schema.py:328:13` · `DatabaseSchemaEditor.add_field` (instance method) — `super().add_field(model, field)`
332. `django/db/backends/sqlite3/schema.py:350:13` · `DatabaseSchemaEditor.remove_field` (instance method) — `super().remove_field(model, field)`
333. `django/db/backends/sqlite3/schema.py:487:13` · `DatabaseSchemaEditor.add_constraint` (instance method) — `super().add_constraint(model, constraint)`
334. `django/db/backends/sqlite3/schema.py:498:13` · `DatabaseSchemaEditor.remove_constraint` (instance method) — `super().remove_constraint(model, constraint)`
335. `django/db/backends/utils.py:122:20` · `CursorDebugWrapper.execute` (instance method) — `super().execute(sql, params)`
336. `django/db/backends/utils.py:126:20` · `CursorDebugWrapper.executemany` (instance method) — `super().executemany(sql, param_list)`
337. `django/db/migrations/graph.py:55:9` · `DummyNode.__init__` (constructor call) — `super().__init__(key)`
338. `django/db/migrations/operations/fields.py:70:16` · `FieldOperation.reduce` (instance method) — `super().reduce(operation, app_label)`
339. `django/db/migrations/operations/fields.py:82:9` · `AddField.__init__` (constructor call) — `super().__init__(model_name, name, field)`
340. `django/db/migrations/operations/fields.py:153:16` · `AddField.reduce` (instance method) — `super().reduce(operation, app_label)`
341. `django/db/migrations/operations/fields.py:199:16` · `RemoveField.reduce` (instance method) — `super().reduce(operation, app_label)`
342. `django/db/migrations/operations/fields.py:212:9` · `AlterField.__init__` (constructor call) — `super().__init__(model_name, name, field)`
343. `django/db/migrations/operations/fields.py:273:16` · `AlterField.reduce` (instance method) — `super().reduce(operation, app_label)`
344. `django/db/migrations/operations/fields.py:284:9` · `RenameField.__init__` (constructor call) — `super().__init__(model_name, old_name)`
345. `django/db/migrations/operations/models.py:33:16` · `ModelOperation.reduce` (instance method) — `super().reduce(operation, app_label)`
346. `django/db/migrations/operations/models.py:52:9` · `CreateModel.__init__` (constructor call) — `super().__init__(name)`
347. `django/db/migrations/operations/models.py:422:16` · `CreateModel.reduce` (instance method) — `super().reduce(operation, app_label)`
348. `django/db/migrations/operations/models.py:470:9` · `RenameModel.__init__` (constructor call) — `super().__init__(old_name)`
349. `django/db/migrations/operations/models.py:592:16` · `ModelOptionOperation.reduce` (instance method) — `super().reduce(operation, app_label)`
350. `django/db/migrations/operations/models.py:600:9` · `AlterModelTable.__init__` (constructor call) — `super().__init__(name)`
351. `django/db/migrations/operations/models.py:649:9` · `AlterModelTableComment.__init__` (constructor call) — `super().__init__(name)`
352. `django/db/migrations/operations/models.py:691:9` · `AlterTogetherOptionOperation.__init__` (constructor call) — `super().__init__(name)`
353. `django/db/migrations/operations/models.py:744:16` · `AlterTogetherOptionOperation.can_reduce_through` (instance method) — `super().can_reduce_through(operation, app_label)`
354. `django/db/migrations/operations/models.py:781:9` · `AlterOrderWithRespectTo.__init__` (constructor call) — `super().__init__(name)`
355. `django/db/migrations/operations/models.py:866:9` · `AlterModelOptions.__init__` (constructor call) — `super().__init__(name)`
356. `django/db/migrations/operations/models.py:904:9` · `AlterModelManagers.__init__` (constructor call) — `super().__init__(name)`
357. `django/db/migrations/operations/models.py:995:16` · `AddIndex.reduce` (instance method) — `super().reduce(operation, app_label)`
358. `django/db/migrations/operations/models.py:1194:16` · `RenameIndex.reduce` (instance method) — `super().reduce(operation, app_label)`
359. `django/db/migrations/operations/models.py:1251:16` · `AddConstraint.reduce` (instance method) — `super().reduce(operation, app_label)`
360. `django/db/migrations/operations/models.py:1342:16` · `AlterConstraint.reduce` (instance method) — `super().reduce(operation, app_label)`
361. `django/db/migrations/serializer.py:165:16` · `FloatSerializer.serialize` (instance method) — `super().serialize()`
362. `django/db/migrations/state.py:642:9` · `StateApps.__init__` (constructor call) — `super().__init__(app_configs)`
363. `django/db/models/aggregates.py:49:50` · `Aggregate.get_source_fields` (instance method) — `super().get_source_expressions()`
364. `django/db/models/aggregates.py:52:30` · `Aggregate.get_source_expressions` (instance method) — `super().get_source_expressions()`
365. `django/db/models/aggregates.py:57:16` · `Aggregate.set_source_expressions` (instance method) — `super().set_source_expressions(exprs)`
366. `django/db/models/aggregates.py:63:13` · `Aggregate.resolve_expression` (instance method) — `super().resolve_expression(query, allow_joins, reuse, summarize)`
367. `django/db/models/aggregates.py:144:19` · `Aggregate._get_repr_options` (instance method) — `super()._get_repr_options()`
368. `django/db/models/aggregates.py:213:19` · `StdDev._get_repr_options` (instance method) — `super()._get_repr_options()`
369. `django/db/models/aggregates.py:232:19` · `Variance._get_repr_options` (instance method) — `super()._get_repr_options()`
370. `django/db/models/base.py:573:9` · `Model.__init__` (constructor call) — `super().__init__()`
371. `django/db/models/constraints.py:299:30` · `CheckConstraint.deconstruct` (instance method) — `super().deconstruct()`
372. `django/db/models/constraints.py:607:30` · `UniqueConstraint.deconstruct` (instance method) — `super().deconstruct()`
373. `django/db/models/deletion.py:13:9` · `ProtectedError.__init__` (constructor call) — `super().__init__(msg, protected_objects)`
374. `django/db/models/deletion.py:19:9` · `RestrictedError.__init__` (constructor call) — `super().__init__(msg, restricted_objects)`
375. `django/db/models/expressions.py:775:20` · `CombinedExpression.resolve_expression` (instance method) — `super().resolve_expression( query, allow_joins, reuse, summarize, for_save, )`
376. `django/db/models/expressions.py:823:20` · `DurationExpression.as_sql` (instance method) — `super().as_sql(compiler, connection)`
377. `django/db/models/expressions.py:1131:16` · `Func.copy` (instance method) — `super().copy()`
378. `django/db/models/expressions.py:1186:13` · `Value.resolve_expression` (instance method) — `super().resolve_expression(query, allow_joins, reuse, summarize, for_save)`
379. `django/db/models/expressions.py:1252:16` · `RawSQL.resolve_expression` (instance method) — `super().resolve_expression( query, allow_joins, reuse, summarize, for_save )`
380. `django/db/models/expressions.py:1271:9` · `DatabaseDefault.__init__` (constructor call) — `super().__init__(output_field)`
381. `django/db/models/expressions.py:1407:9` · `Ref.__init__` (constructor call) — `super().__init__()`
382. `django/db/models/expressions.py:1509:16` · `ExpressionWrapper.get_group_by_cols` (instance method) — `super().get_group_by_cols()`
383. `django/db/models/expressions.py:1533:27` · `NegatedExpression.as_sql` (instance method) — `super().as_sql(compiler, connection)`
384. `django/db/models/expressions.py:1550:20` · `NegatedExpression.resolve_expression` (instance method) — `super().resolve_expression( query, allow_joins, reuse, summarize, for_save )`
385. `django/db/models/expressions.py:1611:13` · `When.resolve_expression` (instance method) — `super().resolve_expression(query, allow_joins, reuse, summarize, for_save)`
386. `django/db/models/expressions.py:1670:9` · `Case.__init__` (constructor call) — `super().__init__(output_field)`
387. `django/db/models/expressions.py:1691:13` · `Case.copy` (instance method) — `super().copy()`
388. `django/db/models/expressions.py:1731:16` · `Case.get_group_by_cols` (instance method) — `super().get_group_by_cols()`
389. `django/db/models/expressions.py:1756:9` · `Subquery.__init__` (constructor call) — `super().__init__(output_field)`
390. `django/db/models/expressions.py:1768:17` · `Subquery.copy` (instance method) — `super().copy()`
391. `django/db/models/fields/__init__.py:1187:17` · `BooleanField.get_prep_value` (instance method) — `super().get_prep_value(value)`
392. `django/db/models/fields/__init__.py:1282:16` · `CharField.cast_db_type` (instance method) — `super().cast_db_type(connection)`
393. `django/db/models/fields/__init__.py:1285:21` · `CharField.db_parameters` (instance method) — `super().db_parameters(connection)`
394. `django/db/models/fields/__init__.py:1298:17` · `CharField.get_prep_value` (instance method) — `super().get_prep_value(value)`
395. `django/db/models/fields/__init__.py:1313:36` · `CharField.deconstruct` (instance method) — `super().deconstruct()`
396. `django/db/models/fields/__init__.py:1466:36` · `DateField.deconstruct` (instance method) — `super().deconstruct()`
397. `django/db/models/fields/__init__.py:1515:20` · `DateField.pre_save` (instance method) — `super().pre_save(model_instance, add)`
398. `django/db/models/fields/__init__.py:1536:17` · `DateField.get_prep_value` (instance method) — `super().get_prep_value(value)`
399. `django/db/models/fields/__init__.py:1655:20` · `DateTimeField.pre_save` (instance method) — `super().pre_save(model_instance, add)`
400. `django/db/models/fields/__init__.py:1661:17` · `DateTimeField.get_prep_value` (instance method) — `super().get_prep_value(value)`
401. `django/db/models/fields/__init__.py:1800:36` · `DecimalField.deconstruct` (instance method) — `super().deconstruct()`
402. `django/db/models/fields/__init__.py:1833:17` · `DecimalField.get_db_prep_value` (instance method) — `super().get_db_prep_value(value, connection, prepared)`
403. `django/db/models/fields/__init__.py:1839:17` · `DecimalField.get_prep_value` (instance method) — `super().get_prep_value(value)`
404. `django/db/models/fields/__init__.py:1903:29` · `DurationField.get_db_converters` (instance method) — `super().get_db_converters(connection)`
405. `django/db/models/fields/__init__.py:1928:36` · `EmailField.deconstruct` (instance method) — `super().deconstruct()`
406. `django/db/models/fields/__init__.py:1982:36` · `FilePathField.deconstruct` (instance method) — `super().deconstruct()`
407. `django/db/models/fields/__init__.py:1998:17` · `FilePathField.get_prep_value` (instance method) — `super().get_prep_value(value)`
408. `django/db/models/fields/__init__.py:2028:17` · `FloatField.get_prep_value` (instance method) — `super().get_prep_value(value)`
409. `django/db/models/fields/__init__.py:2124:17` · `IntegerField.get_prep_value` (instance method) — `super().get_prep_value(value)`
410. `django/db/models/fields/__init__.py:2135:17` · `IntegerField.get_db_prep_value` (instance method) — `super().get_db_prep_value(value, connection, prepared)`
411. `django/db/models/fields/__init__.py:2203:36` · `IPAddressField.deconstruct` (instance method) — `super().deconstruct()`
412. `django/db/models/fields/__init__.py:2208:17` · `IPAddressField.get_prep_value` (instance method) — `super().get_prep_value(value)`
413. `django/db/models/fields/__init__.py:2258:36` · `GenericIPAddressField.deconstruct` (instance method) — `super().deconstruct()`
414. `django/db/models/fields/__init__.py:2288:17` · `GenericIPAddressField.get_prep_value` (instance method) — `super().get_prep_value(value)`
415. `django/db/models/fields/__init__.py:2329:36` · `NullBooleanField.deconstruct` (instance method) — `super().deconstruct()`
416. `django/db/models/fields/__init__.py:2421:36` · `SlugField.deconstruct` (instance method) — `super().deconstruct()`
417. `django/db/models/fields/__init__.py:2482:21` · `TextField.db_parameters` (instance method) — `super().db_parameters(connection)`
418. `django/db/models/fields/__init__.py:2495:17` · `TextField.get_prep_value` (instance method) — `super().get_prep_value(value)`
419. `django/db/models/fields/__init__.py:2511:36` · `TextField.deconstruct` (instance method) — `super().deconstruct()`
420. `django/db/models/fields/__init__.py:2568:36` · `TimeField.deconstruct` (instance method) — `super().deconstruct()`
421. `django/db/models/fields/__init__.py:2615:20` · `TimeField.pre_save` (instance method) — `super().pre_save(model_instance, add)`
422. `django/db/models/fields/__init__.py:2618:17` · `TimeField.get_prep_value` (instance method) — `super().get_prep_value(value)`
423. `django/db/models/fields/__init__.py:2649:36` · `URLField.deconstruct` (instance method) — `super().deconstruct()`
424. `django/db/models/fields/__init__.py:2691:36` · `BinaryField.deconstruct` (instance method) — `super().deconstruct()`
425. `django/db/models/fields/__init__.py:2707:19` · `BinaryField.get_default` (instance method) — `super().get_default()`
426. `django/db/models/fields/__init__.py:2713:17` · `BinaryField.get_db_prep_value` (instance method) — `super().get_db_prep_value(value, connection, prepared)`
427. `django/db/models/fields/__init__.py:2741:36` · `UUIDField.deconstruct` (instance method) — `super().deconstruct()`
428. `django/db/models/fields/__init__.py:2749:17` · `UUIDField.get_prep_value` (instance method) — `super().get_prep_value(value)`
429. `django/db/models/fields/__init__.py:2810:36` · `AutoFieldMixin.deconstruct` (instance method) — `super().deconstruct()`
430. `django/db/models/fields/composite.py:80:33` · `CompositePrimaryKey.deconstruct` (instance method) — `super().deconstruct()`
431. `django/db/models/fields/files.py:22:9` · `FieldFile.__init__` (constructor call) — `super().__init__(None, name)`
432. `django/db/models/fields/files.py:305:36` · `FileField.deconstruct` (instance method) — `super().deconstruct()`
433. `django/db/models/fields/files.py:318:17` · `FileField.get_prep_value` (instance method) — `super().get_prep_value(value)`
434. `django/db/models/fields/files.py:326:16` · `FileField.pre_save` (instance method) — `super().pre_save(model_instance, add)`
435. `django/db/models/fields/files.py:414:9` · `ImageFieldFile.delete` (instance method) — `super().delete(save)`
436. `django/db/models/fields/files.py:458:36` · `ImageField.deconstruct` (instance method) — `super().deconstruct()`
437. `django/db/models/fields/generated.py:44:16` · `GeneratedField.get_col` (instance method) — `super().get_col(alias, output_field)`
438. `django/db/models/fields/generated.py:182:36` · `GeneratedField.deconstruct` (instance method) — `super().deconstruct()`
439. `django/db/models/fields/json.py:77:36` · `JSONField.deconstruct` (instance method) — `super().deconstruct()`
440. `django/db/models/fields/json.py:118:16` · `JSONField.get_db_prep_save` (instance method) — `super().get_db_prep_save(value, connection)`
441. `django/db/models/fields/json.py:121:21` · `JSONField.get_transform` (instance method) — `super().get_transform(name)`
442. `django/db/models/fields/json.py:127:9` · `JSONField.validate` (instance method) — `super().validate(value, model_instance)`
443. `django/db/models/fields/json.py:269:16` · `HasKeyLookup.as_postgresql` (instance method) — `super().as_postgresql(compiler, connection)`
444. `django/db/models/fields/json.py:312:27` · `CaseInsensitiveMixin.process_lhs` (instance method) — `super().process_lhs(compiler, connection)`
445. `django/db/models/fields/json.py:318:27` · `CaseInsensitiveMixin.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
446. `django/db/models/fields/json.py:328:27` · `JSONExact.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
447. `django/db/models/fields/json.py:440:27` · `KeyTextTransform.as_mysql` (instance method) — `super().as_mysql(compiler, connection)`
448. `django/db/models/fields/json.py:508:23` · `KeyTransformIn.resolve_expression_parameter` (instance method) — `super().resolve_expression_parameter( compiler, connection, sql, param, )`
449. `django/db/models/fields/json.py:539:27` · `KeyTransformExact.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
450. `django/db/models/fields/json.py:561:27` · `KeyTransformExact.as_oracle` (instance method) — `super().process_rhs(compiler, connection)`
451. `django/db/models/fields/json.py:572:16` · `KeyTransformExact.as_oracle` (instance method) — `super().as_sql(compiler, connection)`
452. `django/db/models/fields/json.py:619:27` · `KeyTransformNumericLookupMixin.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
453. `django/db/models/fields/related.py:385:36` · `RelatedField.deconstruct` (instance method) — `super().deconstruct()`
454. `django/db/models/fields/related.py:715:36` · `ForeignObject.deconstruct` (instance method) — `super().deconstruct()`
455. `django/db/models/fields/related.py:818:27` · `ForeignObject.get_attname_column` (instance method) — `super().get_attname_column()`
456. `django/db/models/fields/related.py:1096:36` · `ForeignKey.deconstruct` (instance method) — `super().deconstruct()`
457. `django/db/models/fields/related.py:1125:9` · `ForeignKey.validate` (instance method) — `super().validate(value, model_instance)`
458. `django/db/models/fields/related.py:1147:26` · `ForeignKey.resolve_related_fields` (instance method) — `super().resolve_related_fields()`
459. `django/db/models/fields/related.py:1175:25` · `ForeignKey.get_default` (instance method) — `super().get_default()`
460. `django/db/models/fields/related.py:1243:22` · `ForeignKey.get_db_converters` (instance method) — `super().get_db_converters(connection)`
461. `django/db/models/fields/related.py:1255:16` · `ForeignKey.get_col` (instance method) — `super().get_col(alias, output_field)`
462. `django/db/models/fields/related.py:1283:36` · `OneToOneField.deconstruct` (instance method) — `super().deconstruct()`
463. `django/db/models/fields/related.py:1807:36` · `ManyToManyField.deconstruct` (instance method) — `super().deconstruct()`
464. `django/db/models/fields/related_descriptors.py:391:16` · `ForwardOneToOneDescriptor.get_object` (instance method) — `super().get_object(instance)`
465. `django/db/models/fields/related_descriptors.py:684:13` · `RelatedManager.__init__` (constructor call) — `super().__init__()`
466. `django/db/models/fields/related_descriptors.py:769:28` · `RelatedManager.get_queryset` (instance method) — `super().get_queryset()`
467. `django/db/models/fields/related_descriptors.py:789:55` · `RelatedManager.get_prefetch_querysets` (instance method) — `super().get_queryset()`
468. `django/db/models/fields/related_descriptors.py:1006:9` · `ManyToManyDescriptor.__init__` (constructor call) — `super().__init__(rel)`
469. `django/db/models/fields/related_descriptors.py:1045:13` · `ManyRelatedManager.__init__` (constructor call) — `super().__init__()`
470. `django/db/models/fields/related_descriptors.py:1149:28` · `ManyRelatedManager.get_queryset` (instance method) — `super().get_queryset()`
471. `django/db/models/fields/related_descriptors.py:1169:55` · `ManyRelatedManager.get_prefetch_querysets` (instance method) — `super().get_queryset()`
472. `django/db/models/fields/related_descriptors.py:1240:24` · `ManyRelatedManager.exists` (instance method) — `super().exists()`
473. `django/db/models/fields/related_descriptors.py:1250:24` · `ManyRelatedManager.count` (instance method) — `super().count()`
474. `django/db/models/fields/related_descriptors.py:1305:54` · `ManyRelatedManager.clear` (instance method) — `super().get_queryset()`
475. `django/db/models/fields/related_descriptors.py:1605:35` · `ManyRelatedManager._remove_items` (instance method) — `super().get_queryset()`
476. `django/db/models/fields/related_lookups.py:83:16` · `RelatedIn.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
477. `django/db/models/fields/related_lookups.py:94:16` · `RelatedIn.as_sql` (instance method) — `super().as_sql(compiler, connection)`
478. `django/db/models/fields/related_lookups.py:114:16` · `RelatedLookupMixin.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
479. `django/db/models/fields/related_lookups.py:127:16` · `RelatedLookupMixin.as_sql` (instance method) — `super().as_sql(compiler, connection)`
480. `django/db/models/fields/tuple_lookups.py:47:13` · `TupleLookupMixin.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
481. `django/db/models/fields/tuple_lookups.py:84:16` · `TupleLookupMixin.get_prep_lhs` (instance method) — `super().get_prep_lhs()`
482. `django/db/models/fields/tuple_lookups.py:87:23` · `TupleLookupMixin.process_lhs` (instance method) — `super().process_lhs(compiler, connection, lhs)`
483. `django/db/models/fields/tuple_lookups.py:108:24` · `TupleLookupMixin.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
484. `django/db/models/fields/tuple_lookups.py:123:16` · `TupleLookupMixin.as_sql` (instance method) — `super().as_sql(compiler, connection)`
485. `django/db/models/functions/comparison.py:115:9` · `Collate.__init__` (constructor call) — `super().__init__(expression)`
486. `django/db/models/functions/datetime.py:88:16` · `Extract.resolve_expression` (instance method) — `super().resolve_expression( query, allow_joins, reuse, summarize, for_save )`
487. `django/db/models/functions/datetime.py:287:16` · `TruncBase.resolve_expression` (instance method) — `super().resolve_expression( query, allow_joins, reuse, summarize, for_save )`
488. `django/db/models/functions/mixins.py:62:16` · `NumericOutputFieldMixin._resolve_output_field` (instance method) — `super()._resolve_output_field()`
489. `django/db/models/indexes.py:293:16` · `IndexExpression.resolve_expression` (instance method) — `super().resolve_expression( query, allow_joins, reuse, summarize, for_save )`
490. `django/db/models/lookups.py:233:27` · `BuiltinLookup.process_lhs` (instance method) — `super().process_lhs(compiler, connection, lhs)`
491. `django/db/models/lookups.py:350:20` · `FieldGetDbPrepValueIterableMixin.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
492. `django/db/models/lookups.py:361:25` · `FieldGetDbPrepValueIterableMixin.batch_process_rhs` (instance method) — `super().batch_process_rhs(compiler, connection, rhs)`
493. `django/db/models/lookups.py:410:16` · `Exact.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
494. `django/db/models/lookups.py:426:16` · `Exact.as_sql` (instance method) — `super().as_sql(compiler, connection)`
495. `django/db/models/lookups.py:435:23` · `IExact.process_rhs` (instance method) — `super().process_rhs(qn, connection)`
496. `django/db/models/lookups.py:476:16` · `IntegerFieldOverflow.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
497. `django/db/models/lookups.py:488:16` · `IntegerFieldFloatRounding.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
498. `django/db/models/lookups.py:536:16` · `In.get_prep_lookup` (instance method) — `super().get_prep_lookup()`
499. `django/db/models/lookups.py:562:16` · `In.process_rhs` (instance method) — `super().process_rhs(compiler, connection)`
500. `django/db/models/lookups.py:575:16` · `In.as_sql` (instance method) — `super().as_sql(compiler, connection)`
