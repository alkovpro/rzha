# 5,000 Django call, signature, and attribute sites

Django 5.2.15 source locations use one-based lines and byte columns. Call and field fixtures retain the expression and supply its operands. Signature fixtures exercise the original parameter list with a body that returns the bound values. Each site runs twice against CPython.

1. `django/apps/registry.py:437:8` · call · `(module)` — `Apps(installed_apps=None)`
2. `django/apps/registry.py:213:16` · call · `Apps.get_model` — `app_config.get_model(model_name, require_ready=require_ready)`
3. `django/apps/registry.py:296:22` · call · `Apps.get_swappable_settings_name` — `self.get_models(include_swapped=True)`
4. `django/apps/registry.py:384:30` · call · `Apps.clear_cache` — `app_config.get_models(include_auto_created=True)`
5. `django/apps/registry.py:412:17` · call · `Apps.lazy_model_operation.apply_next_model` — `self.lazy_model_operation(next_function, *more_models)`
6. `django/apps/registry.py:421:31` · call · `Apps.lazy_model_operation` — `self.get_registered_model(*next_model)`
7. `django/conf/__init__.py:153:13` · call · `LazySettings._show_deprecation_warning` — `warnings.warn(message, category, stacklevel=2)`
8. `django/conf/urls/i18n.py:38:5` · call · `(module)` — `path("setlang/", set_language, name="set_language")`
9. `django/conf/urls/i18n.py:17:13` · call · `i18n_patterns` — `LocalePrefixPattern(prefix_default_language=prefix_default_language)`
10. `django/contrib/admin/__init__.py:52:5` · call · `autodiscover` — `autodiscover_modules("admin", register_to=site)`
11. `django/contrib/admin/checks.py:1267:14` · call · `InlineModelAdminChecks._check_exclude_of_parent_model` — `_get_foreign_key(parent_model, obj.model, fk_name=obj.fk_name)`
12. `django/contrib/admin/checks.py:87:13` · call · `check_dependencies` — `checks.Error( "A 'django.template.backends.django.DjangoTemplates' instance " "must be configured in TEMPLATES in order to use the admin " "application.", id="admin.E403", )`
13. `django/contrib/admin/checks.py:142:13` · call · `check_dependencies` — `checks.Error( "'django.contrib.auth.middleware.AuthenticationMiddleware' must " "be in MIDDLEWARE in order to use the admin application.", id="admin.E408", )`
14. `django/contrib/admin/checks.py:152:13` · call · `check_dependencies` — `checks.Error( "'django.contrib.messages.middleware.MessageMiddleware' must " "be in MIDDLEWARE in order to use the admin application.", id="admin.E409", )`
15. `django/contrib/admin/checks.py:162:13` · call · `check_dependencies` — `checks.Error( "'django.contrib.sessions.middleware.SessionMiddleware' must " "be in MIDDLEWARE in order to use the admin application.", hint=( "Insert " "'django.contrib.sessions.middleware.SessionMiddleware' " "before " "'django.contrib.auth.middleware.AuthenticationMiddleware'." ), id="admin.E410", )`
16. `django/contrib/admin/checks.py:200:20` · call · `BaseModelAdminChecks._check_autocomplete_fields` — `must_be( "a list or tuple", option="autocomplete_fields", obj=obj, id="admin.E036", )`
17. `django/contrib/admin/checks.py:274:20` · call · `BaseModelAdminChecks._check_raw_id_fields` — `must_be( "a list or tuple", option="raw_id_fields", obj=obj, id="admin.E001" )`
18. `django/contrib/admin/checks.py:377:20` · call · `BaseModelAdminChecks._check_fieldsets_item` — `must_be("a list or tuple", option=label, obj=obj, id="admin.E008")`
19. `django/contrib/admin/checks.py:486:20` · call · `BaseModelAdminChecks._check_form` — `must_inherit_from( parent="BaseModelForm", option="form", obj=obj, id="admin.E016" )`
20. `django/contrib/admin/checks.py:495:20` · call · `BaseModelAdminChecks._check_filter_vertical` — `must_be( "a list or tuple", option="filter_vertical", obj=obj, id="admin.E017" )`
21. `django/contrib/admin/checks.py:511:20` · call · `BaseModelAdminChecks._check_filter_horizontal` — `must_be( "a list or tuple", option="filter_horizontal", obj=obj, id="admin.E018" )`
22. `django/contrib/admin/checks.py:555:20` · call · `BaseModelAdminChecks._check_radio_fields` — `must_be( "a dictionary", option="radio_fields", obj=obj, id="admin.E021" )`
23. `django/contrib/admin/checks.py:627:20` · call · `BaseModelAdminChecks._check_prepopulated_fields` — `must_be( "a dictionary", option="prepopulated_fields", obj=obj, id="admin.E026" )`
24. `django/contrib/admin/checks.py:675:20` · call · `BaseModelAdminChecks._check_prepopulated_fields_value` — `must_be("a list or tuple", option=label, obj=obj, id="admin.E029")`
25. `django/contrib/admin/checks.py:826:20` · call · `ModelAdminChecks._check_save_as` — `must_be("a boolean", option="save_as", obj=obj, id="admin.E101")`
26. `django/contrib/admin/checks.py:834:20` · call · `ModelAdminChecks._check_save_on_top` — `must_be("a boolean", option="save_on_top", obj=obj, id="admin.E102")`
27. `django/contrib/admin/checks.py:842:20` · call · `ModelAdminChecks._check_inlines` — `must_be( "a list or tuple", option="inlines", obj=obj, id="admin.E103" )`
28. `django/contrib/admin/checks.py:895:20` · call · `ModelAdminChecks._check_list_display` — `must_be( "a list or tuple", option="list_display", obj=obj, id="admin.E107" )`
29. `django/contrib/admin/checks.py:984:20` · call · `ModelAdminChecks._check_list_filter` — `must_be( "a list or tuple", option="list_filter", obj=obj, id="admin.E112" )`
30. `django/contrib/admin/checks.py:1058:20` · call · `ModelAdminChecks._check_list_select_related` — `must_be( "a boolean, tuple or list", option="list_select_related", obj=obj, id="admin.E117", )`
31. `django/contrib/admin/checks.py:1071:20` · call · `ModelAdminChecks._check_list_per_page` — `must_be( "an integer", option="list_per_page", obj=obj, id="admin.E118" )`
32. `django/contrib/admin/checks.py:1081:20` · call · `ModelAdminChecks._check_list_max_show_all` — `must_be( "an integer", option="list_max_show_all", obj=obj, id="admin.E119" )`
33. `django/contrib/admin/checks.py:1092:20` · call · `ModelAdminChecks._check_list_editable` — `must_be( "a list or tuple", option="list_editable", obj=obj, id="admin.E120" )`
34. `django/contrib/admin/checks.py:1163:20` · call · `ModelAdminChecks._check_search_fields` — `must_be( "a list or tuple", option="search_fields", obj=obj, id="admin.E126" )`
35. `django/contrib/admin/checks.py:1286:13` · call · `InlineModelAdminChecks._check_relation` — `_get_foreign_key(parent_model, obj.model, fk_name=obj.fk_name)`
36. `django/contrib/admin/checks.py:1296:20` · call · `InlineModelAdminChecks._check_extra` — `must_be("an integer", option="extra", obj=obj, id="admin.E203")`
37. `django/contrib/admin/checks.py:1324:20` · call · `InlineModelAdminChecks._check_formset` — `must_inherit_from( parent="BaseModelFormSet", option="formset", obj=obj, id="admin.E206" )`
38. `django/contrib/admin/checks.py:104:17` · call · `check_dependencies` — `checks.Error( "'django.contrib.auth.context_processors.auth' must be " "enabled in DjangoTemplates (TEMPLATES) if using the default " "auth backend in order to use the admin application.", id="admin.E402", )`
39. `django/contrib/admin/checks.py:116:17` · call · `check_dependencies` — `checks.Error( "'django.contrib.messages.context_processors.messages' must " "be enabled in DjangoTemplates (TEMPLATES) in order to use " "the admin application.", id="admin.E404", )`
40. `django/contrib/admin/checks.py:130:17` · call · `check_dependencies` — `checks.Warning( "'django.template.context_processors.request' must be enabled " "in DjangoTemplates (TEMPLATES) in order to use the admin " "navigation sidebar.", id="admin.W411", )`
41. `django/contrib/admin/checks.py:227:20` · call · `BaseModelAdminChecks._check_autocomplete_fields_item` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E037" )`
42. `django/contrib/admin/checks.py:232:24` · call · `BaseModelAdminChecks._check_autocomplete_fields_item` — `must_be( "a foreign key or a many-to-many field", option=label, obj=obj, id="admin.E038", )`
43. `django/contrib/admin/checks.py:295:20` · call · `BaseModelAdminChecks._check_raw_id_fields_item` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E002" )`
44. `django/contrib/admin/checks.py:301:24` · call · `BaseModelAdminChecks._check_raw_id_fields_item` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E002", )`
45. `django/contrib/admin/checks.py:308:24` · call · `BaseModelAdminChecks._check_raw_id_fields_item` — `must_be( "a foreign key or a many-to-many field", option=label, obj=obj, id="admin.E003", )`
46. `django/contrib/admin/checks.py:325:20` · call · `BaseModelAdminChecks._check_fields` — `must_be("a list or tuple", option="fields", obj=obj, id="admin.E004")`
47. `django/contrib/admin/checks.py:358:20` · call · `BaseModelAdminChecks._check_fieldsets` — `must_be( "a list or tuple", option="fieldsets", obj=obj, id="admin.E007" )`
48. `django/contrib/admin/checks.py:379:20` · call · `BaseModelAdminChecks._check_fieldsets_item` — `must_be("of length 2", option=label, obj=obj, id="admin.E009")`
49. `django/contrib/admin/checks.py:469:20` · call · `BaseModelAdminChecks._check_exclude` — `must_be( "a list or tuple", option="exclude", obj=obj, id="admin.E014" )`
50. `django/contrib/admin/checks.py:531:20` · call · `BaseModelAdminChecks._check_filter_item` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E019" )`
51. `django/contrib/admin/checks.py:536:24` · call · `BaseModelAdminChecks._check_filter_item` — `must_be( "a many-to-many field", option=label, obj=obj, id="admin.E020" )`
52. `django/contrib/admin/checks.py:576:20` · call · `BaseModelAdminChecks._check_radio_fields_key` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E022" )`
53. `django/contrib/admin/checks.py:651:20` · call · `BaseModelAdminChecks._check_prepopulated_fields_key` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E027" )`
54. `django/contrib/admin/checks.py:693:20` · call · `BaseModelAdminChecks._check_prepopulated_fields_value_item` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E030" )`
55. `django/contrib/admin/checks.py:706:20` · call · `BaseModelAdminChecks._check_ordering` — `must_be( "a list or tuple", option="ordering", obj=obj, id="admin.E031" )`
56. `django/contrib/admin/checks.py:761:20` · call · `BaseModelAdminChecks._check_readonly_fields` — `must_be( "a list or tuple", option="readonly_fields", obj=obj, id="admin.E034" )`
57. `django/contrib/admin/checks.py:951:20` · call · `ModelAdminChecks._check_list_display_links` — `must_be( "a list, a tuple, or None", option="list_display_links", obj=obj, id="admin.E110", )`
58. `django/contrib/admin/checks.py:1008:24` · call · `ModelAdminChecks._check_list_filter_item` — `must_inherit_from( parent="ListFilter", option=label, obj=obj, id="admin.E113" )`
59. `django/contrib/admin/checks.py:1109:20` · call · `ModelAdminChecks._check_list_editable_item` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E121" )`
60. `django/contrib/admin/checks.py:1306:20` · call · `InlineModelAdminChecks._check_max_num` — `must_be("an integer", option="max_num", obj=obj, id="admin.E204")`
61. `django/contrib/admin/checks.py:1316:20` · call · `InlineModelAdminChecks._check_min_num` — `must_be("an integer", option="min_num", obj=obj, id="admin.E205")`
62. `django/contrib/admin/checks.py:1188:28` · call · `ModelAdminChecks._check_date_hierarchy` — `must_be( "a DateField or DateTimeField", option="date_hierarchy", obj=obj, id="admin.E128", )`
63. `django/contrib/admin/checks.py:749:24` · call · `BaseModelAdminChecks._check_ordering_item` — `refer_to_missing_field( field=field_name, option=label, obj=obj, id="admin.E033" )`
64. `django/contrib/admin/decorators.py:107:9` · call · `register._model_admin_wrapper` — `admin_site.register(models, admin_class=admin_class)`
65. `django/contrib/admin/filters.py:273:16` · call · `RelatedFieldListFilter.field_choices` — `field.get_choices(include_blank=False, ordering=ordering)`
66. `django/contrib/admin/filters.py:649:16` · call · `RelatedOnlyFieldListFilter.field_choices` — `field.get_choices( include_blank=False, limit_choices_to={"pk__in": pk_qs}, ordering=ordering )`
67. `django/contrib/admin/filters.py:675:16` · call · `EmptyFieldListFilter.get_lookup_condition` — `models.Q.create(lookup_conditions, connector=models.Q.OR)`
68. `django/contrib/admin/filters.py:478:21` · call · `DateFieldListFilter.__init__` — `now.replace(hour=0, minute=0, second=0, microsecond=0)`
69. `django/contrib/admin/filters.py:481:28` · call · `DateFieldListFilter.__init__` — `datetime.timedelta(days=1)`
70. `django/contrib/admin/filters.py:694:25` · call · `EmptyFieldListFilter.get_facet_counts` — `models.Count(pk_attname, filter=lookup_condition)`
71. `django/contrib/admin/filters.py:153:29` · call · `SimpleListFilter.choices` — `changelist.get_query_string(remove=[self.parameter_name])`
72. `django/contrib/admin/filters.py:217:24` · call · `FieldListFilter.create` — `list_filter_class( field, request, params, model, model_admin, field_path=field_path )`
73. `django/contrib/admin/filters.py:293:29` · call · `RelatedFieldListFilter.choices` — `changelist.get_query_string( remove=[self.lookup_kwarg, self.lookup_kwarg_isnull] )`
74. `django/contrib/admin/filters.py:430:29` · call · `ChoicesFieldListFilter.choices` — `changelist.get_query_string( remove=[self.lookup_kwarg, self.lookup_kwarg_isnull] )`
75. `django/contrib/admin/filters.py:605:29` · call · `AllValuesFieldListFilter.choices` — `changelist.get_query_string( remove=[self.lookup_kwarg, self.lookup_kwarg_isnull] )`
76. `django/contrib/admin/filters.py:509:46` · call · `DateFieldListFilter.__init__` — `today.replace(day=1)`
77. `django/contrib/admin/filters.py:516:46` · call · `DateFieldListFilter.__init__` — `today.replace(month=1, day=1)`
78. `django/contrib/admin/filters.py:537:56` · call · `DateFieldListFilter.get_facet_counts` — `models.Q(**param_dict)`
79. `django/contrib/admin/filters.py:143:28` · call · `SimpleListFilter.get_facet_counts` — `models.Q(pk__in=lookup_qs)`
80. `django/contrib/admin/filters.py:502:54` · call · `DateFieldListFilter.__init__` — `datetime.timedelta(days=7)`
81. `django/contrib/admin/helpers.py:68:19` · call · `AdminForm.__iter__` — `Fieldset( self.form, name, readonly_fields=self.readonly_fields, model_admin=self.model_admin, **options, )`
82. `django/contrib/admin/helpers.py:130:19` · call · `Fieldset.__iter__` — `Fieldline( self.form, field, self.readonly_fields, model_admin=self.model_admin )`
83. `django/contrib/admin/helpers.py:353:19` · call · `InlineAdminFormSet.__iter__` — `InlineAdminForm( self.formset, form, self.fieldsets, self.prepopulated_fields, original, readonly_fields_for_editing, model_admin=self.opts, view_on_site_url=view_on_site_url, )`
84. `django/contrib/admin/helpers.py:364:19` · call · `InlineAdminFormSet.__iter__` — `InlineAdminForm( self.formset, form, self.fieldsets, self.prepopulated_fields, None, self.readonly_fields, model_admin=self.opts, )`
85. `django/contrib/admin/helpers.py:498:19` · call · `InlineAdminForm.__iter__` — `InlineFieldset( self.formset, self.form, name, self.readonly_fields, model_admin=self.model_admin, **options, )`
86. `django/contrib/admin/helpers.py:552:23` · call · `InlineFieldset.__iter__` — `Fieldline( self.form, field, self.readonly_fields, model_admin=self.model_admin )`
87. `django/contrib/admin/migrations/0001_initial.py:18:21` · call · `Migration` — `models.AutoField( verbose_name="ID", serialize=False, auto_created=True, primary_key=True, )`
88. `django/contrib/admin/migrations/0001_initial.py:27:21` · call · `Migration` — `models.DateTimeField(auto_now=True, verbose_name="action time")`
89. `django/contrib/admin/migrations/0001_initial.py:31:21` · call · `Migration` — `models.TextField(null=True, verbose_name="object id", blank=True)`
90. `django/contrib/admin/migrations/0001_initial.py:35:21` · call · `Migration` — `models.CharField(max_length=200, verbose_name="object repr")`
91. `django/contrib/admin/migrations/0001_initial.py:39:21` · call · `Migration` — `models.PositiveSmallIntegerField(verbose_name="action flag")`
92. `django/contrib/admin/migrations/0001_initial.py:43:21` · call · `Migration` — `models.TextField(verbose_name="change message", blank=True)`
93. `django/contrib/admin/migrations/0001_initial.py:47:21` · call · `Migration` — `models.ForeignKey( on_delete=models.SET_NULL, blank=True, null=True, to="contenttypes.ContentType", verbose_name="content type", )`
94. `django/contrib/admin/migrations/0001_initial.py:57:21` · call · `Migration` — `models.ForeignKey( to=settings.AUTH_USER_MODEL, on_delete=models.CASCADE, verbose_name="user", )`
95. `django/contrib/admin/migrations/0002_logentry_remove_auto_add.py:15:19` · call · `Migration` — `models.DateTimeField( verbose_name="action time", default=timezone.now, editable=False, )`
96. `django/contrib/admin/migrations/0003_logentry_add_action_flag_choices.py:14:19` · call · `Migration` — `models.PositiveSmallIntegerField( choices=[(1, "Addition"), (2, "Change"), (3, "Deletion")], verbose_name="action flag", )`
97. `django/contrib/admin/models.py:38:9` · call · `LogEntryManager.log_action` — `warnings.warn( "LogEntryManager.log_action() is deprecated. Use log_actions() instead.", RemovedInDjango60Warning, stacklevel=2, )`
98. `django/contrib/admin/models.py:233:16` · call · `LogEntry.get_edited_object` — `self.content_type.get_object_for_this_type(pk=self.object_id)`
99. `django/contrib/admin/models.py:59:13` · call · `LogEntryManager.log_actions` — `warnings.warn( "The usage of log_action() is deprecated. Implement log_actions() " "instead.", RemovedInDjango60Warning, stacklevel=2, )`
100. `django/contrib/admin/models.py:85:33` · call · `LogEntryManager.log_actions` — `ContentType.objects.get_for_model( obj, for_concrete_model=False )`
101. `django/contrib/admin/models.py:68:37` · call · `LogEntryManager.log_actions` — `ContentType.objects.get_for_model( obj, for_concrete_model=False )`
102. `django/contrib/admin/options.py:95:12` · call · `get_content_type_for_model` — `ContentType.objects.get_for_model(obj, for_concrete_model=False)`
103. `django/contrib/admin/options.py:232:16` · call · `BaseModelAdmin.formfield_for_dbfield` — `db_field.formfield(**kwargs)`
104. `django/contrib/admin/options.py:251:16` · call · `BaseModelAdmin.formfield_for_choice_field` — `db_field.formfield(**kwargs)`
105. `django/contrib/admin/options.py:301:16` · call · `BaseModelAdmin.formfield_for_foreignkey` — `db_field.formfield(**kwargs)`
106. `django/contrib/admin/options.py:336:22` · call · `BaseModelAdmin.formfield_for_manytomany` — `db_field.formfield(**kwargs)`
107. `django/contrib/admin/options.py:790:16` · call · `ModelAdmin._get_form_for_get_fields` — `self.get_form(request, obj, fields=None)`
108. `django/contrib/admin/options.py:915:16` · call · `ModelAdmin.get_changelist_form` — `modelform_factory(self.model, **defaults)`
109. `django/contrib/admin/options.py:954:16` · call · `ModelAdmin.log_addition` — `LogEntry.objects.log_actions( user_id=request.user.pk, queryset=[obj], action_flag=ADDITION, change_message=message, single_object=True, )`
110. `django/contrib/admin/options.py:970:16` · call · `ModelAdmin.log_change` — `LogEntry.objects.log_actions( user_id=request.user.pk, queryset=[obj], action_flag=CHANGE, change_message=message, single_object=True, )`
111. `django/contrib/admin/options.py:985:9` · call · `ModelAdmin.log_deletion` — `warnings.warn( "ModelAdmin.log_deletion() is deprecated. Use log_deletions() instead.", RemovedInDjango60Warning, stacklevel=2, )`
112. `django/contrib/admin/options.py:1019:16` · call · `ModelAdmin.log_deletions` — `LogEntry.objects.log_actions( user_id=request.user.pk, queryset=queryset, action_flag=DELETION, )`
113. `django/contrib/admin/options.py:1300:9` · call · `ModelAdmin.message_user` — `messages.add_message( request, level, message, extra_tags=extra_tags, fail_silently=fail_silently )`
114. `django/contrib/admin/options.py:1309:16` · call · `ModelAdmin.save_form` — `form.save(commit=False)`
115. `django/contrib/admin/options.py:1661:23` · call · `ModelAdmin.response_action` — `self.action_form(data, auto_id=None)`
116. `django/contrib/admin/options.py:1753:9` · call · `ModelAdmin.render_delete_form` — `context.update( to_field_var=TO_FIELD_VAR, is_popup_var=IS_POPUP_VAR, media=self.media, )`
117. `django/contrib/admin/options.py:1835:15` · call · `ModelAdmin._get_obj_does_not_exist_redirect` — `reverse("admin:index", current_app=self.admin_site.name)`
118. `django/contrib/admin/options.py:2011:16` · call · `ModelAdmin._get_list_editable_queryset` — `queryset.filter(pk__in=object_pks)`
119. `django/contrib/admin/options.py:2361:32` · call · `ModelAdmin._create_formsets` — `self.get_formsets_with_inlines(*get_formsets_args)`
120. `django/contrib/admin/options.py:2538:16` · call · `InlineModelAdmin.get_formset` — `inlineformset_factory(self.parent_model, self.model, **defaults)`
121. `django/contrib/admin/options.py:172:20` · call · `BaseModelAdmin.formfield_for_dbfield` — `self.formfield_for_choice_field(db_field, request, **kwargs)`
122. `django/contrib/admin/options.py:441:18` · call · `BaseModelAdmin.get_queryset` — `qs.order_by(*ordering)`
123. `django/contrib/admin/options.py:831:35` · call · `ModelAdmin.get_form` — `partial(self.formfield_for_dbfield, request=request)`
124. `django/contrib/admin/options.py:841:20` · call · `ModelAdmin.get_form` — `modelform_factory(self.model, **defaults)`
125. `django/contrib/admin/options.py:907:35` · call · `ModelAdmin.get_changelist_form` — `partial(self.formfield_for_dbfield, request=request)`
126. `django/contrib/admin/options.py:923:35` · call · `ModelAdmin.get_changelist_formset` — `partial(self.formfield_for_dbfield, request=request)`
127. `django/contrib/admin/options.py:1011:13` · call · `ModelAdmin.log_deletions` — `warnings.warn( "The usage of log_deletion() is deprecated. Implement log_deletions() " "instead.", RemovedInDjango60Warning, stacklevel=2, )`
128. `django/contrib/admin/options.py:1343:13` · call · `ModelAdmin.save_related` — `self.save_formset(request, form, formset, change=change)`
129. `django/contrib/admin/options.py:1615:24` · call · `ModelAdmin._response_post_save` — `reverse("admin:index", current_app=self.admin_site.name)`
130. `django/contrib/admin/options.py:1746:24` · call · `ModelAdmin.response_delete` — `reverse("admin:index", current_app=self.admin_site.name)`
131. `django/contrib/admin/options.py:1795:36` · call · `ModelAdmin.get_inline_formsets` — `helpers.InlineAdminFormSet( inline, formset, fieldsets, prepopulated, readonly, model_admin=self, has_add_permission=has_add_permission, has_change_permission=has_change_permission, has_delete_permission=has_delete_permission, has_view_permission=has_view_permission, )`
132. `django/contrib/admin/options.py:1883:20` · call · `ModelAdmin._changeform_view` — `ModelForm(request.POST, request.FILES, instance=obj)`
133. `django/contrib/admin/options.py:2109:36` · call · `ModelAdmin.changelist_view` — `FormSet( request.POST, request.FILES, queryset=modified_objects )`
134. `django/contrib/admin/options.py:2153:27` · call · `ModelAdmin.changelist_view` — `self.action_form(auto_id=None)`
135. `django/contrib/admin/options.py:2367:23` · call · `ModelAdmin._create_formsets` — `FormSet(**formset_params)`
136. `django/contrib/admin/options.py:2469:35` · call · `InlineModelAdmin.get_formset` — `partial(self.formfield_for_dbfield, request=request)`
137. `django/contrib/admin/options.py:2470:22` · call · `InlineModelAdmin.get_formset` — `self.get_extra(request, obj, **kwargs)`
138. `django/contrib/admin/options.py:2471:24` · call · `InlineModelAdmin.get_formset` — `self.get_min_num(request, obj, **kwargs)`
139. `django/contrib/admin/options.py:2472:24` · call · `InlineModelAdmin.get_formset` — `self.get_max_num(request, obj, **kwargs)`
140. `django/contrib/admin/options.py:2541:16` · call · `InlineModelAdmin._get_form_for_get_fields` — `self.get_formset(request, obj, fields=None)`
141. `django/contrib/admin/options.py:185:29` · call · `BaseModelAdmin.formfield_for_dbfield` — `self.formfield_for_foreignkey(db_field, request, **kwargs)`
142. `django/contrib/admin/options.py:215:36` · call · `BaseModelAdmin.formfield_for_dbfield` — `widgets.RelatedFieldWidgetWrapper( formfield.widget, db_field.remote_field, self.admin_site, **wrapper_kwargs, )`
143. `django/contrib/admin/options.py:229:24` · call · `BaseModelAdmin.formfield_for_dbfield` — `db_field.formfield(**kwargs)`
144. `django/contrib/admin/options.py:279:36` · call · `BaseModelAdmin.formfield_for_foreignkey` — `AutocompleteSelect( db_field, self.admin_site, using=db )`
145. `django/contrib/admin/options.py:316:36` · call · `BaseModelAdmin.formfield_for_manytomany` — `AutocompleteSelectMultiple( db_field, self.admin_site, using=db, )`
146. `django/contrib/admin/options.py:554:22` · call · `BaseModelAdmin.to_field_allowed` — `self.opts.get_fields(include_hidden=True)`
147. `django/contrib/admin/options.py:1232:28` · call · `ModelAdmin.get_search_results` — `queryset.alias(**str_aliases)`
148. `django/contrib/admin/options.py:1685:28` · call · `ModelAdmin.response_action` — `queryset.filter(pk__in=selected)`
149. `django/contrib/admin/options.py:1911:24` · call · `ModelAdmin._changeform_view` — `ModelForm(initial=initial)`
150. `django/contrib/admin/options.py:1912:46` · call · `ModelAdmin._changeform_view` — `self._create_formsets( request, form.instance, change=False )`
151. `django/contrib/admin/options.py:1916:24` · call · `ModelAdmin._changeform_view` — `ModelForm(instance=obj)`
152. `django/contrib/admin/options.py:1917:46` · call · `ModelAdmin._changeform_view` — `self._create_formsets( request, obj, change=True )`
153. `django/contrib/admin/options.py:2143:36` · call · `ModelAdmin.changelist_view` — `FormSet(queryset=cl.result_list)`
154. `django/contrib/admin/options.py:187:29` · call · `BaseModelAdmin.formfield_for_dbfield` — `self.formfield_for_manytomany(db_field, request, **kwargs)`
155. `django/contrib/admin/options.py:283:36` · call · `BaseModelAdmin.formfield_for_foreignkey` — `widgets.ForeignKeyRawIdWidget( db_field.remote_field, self.admin_site, using=db )`
156. `django/contrib/admin/options.py:322:36` · call · `BaseModelAdmin.formfield_for_manytomany` — `widgets.ManyToManyRawIdWidget( db_field.remote_field, self.admin_site, using=db, )`
157. `django/contrib/admin/options.py:1473:40` · call · `ModelAdmin.response_add` — `format_html(msg, **msg_dict)`
158. `django/contrib/admin/options.py:2490:33` · call · `InlineModelAdmin.get_formset.DeleteProtectedModelForm.hand_clean_DELETE` — `NestedObjects(using=using)`
159. `django/contrib/admin/options.py:2514:31` · call · `InlineModelAdmin.get_formset.DeleteProtectedModelForm.hand_clean_DELETE` — `ValidationError( msg, code="deleting_protected", params=params )`
160. `django/contrib/admin/options.py:2117:35` · call · `ModelAdmin.changelist_view` — `self.save_form(request, form, change=True)`
161. `django/contrib/admin/options.py:2120:29` · call · `ModelAdmin.changelist_view` — `self.save_model(request, obj, form, change=True)`
162. `django/contrib/admin/options.py:2121:29` · call · `ModelAdmin.changelist_view` — `self.save_related(request, form, formsets=[], change=True)`
163. `django/contrib/admin/sites.py:356:15` · call · `AdminSite.password_change` — `reverse("admin:password_change_done", current_app=self.name)`
164. `django/contrib/admin/sites.py:246:20` · call · `AdminSite.admin_view.inner` — `view(request, *args, **kwargs)`
165. `django/contrib/admin/sites.py:269:33` · call · `AdminSite.get_urls.wrap` — `reverse_lazy("admin:login", current_app=self.name)`
166. `django/contrib/admin/sites.py:275:13` · call · `AdminSite.get_urls` — `path("login/", self.login, name="login")`
167. `django/contrib/admin/sites.py:365:16` · call · `AdminSite.password_change` — `PasswordChangeView.as_view(**defaults)`
168. `django/contrib/admin/sites.py:379:16` · call · `AdminSite.password_change_done` — `PasswordChangeDoneView.as_view(**defaults)`
169. `django/contrib/admin/sites.py:388:16` · call · `AdminSite.i18n_javascript` — `JavaScriptCatalog.as_view(packages=["django.contrib.admin"])`
170. `django/contrib/admin/sites.py:410:16` · call · `AdminSite.logout` — `LogoutView.as_view(**defaults)`
171. `django/contrib/admin/sites.py:420:26` · call · `AdminSite.login` — `reverse("admin:index", current_app=self.name)`
172. `django/contrib/admin/sites.py:440:44` · call · `AdminSite.login` — `reverse("admin:index", current_app=self.name)`
173. `django/contrib/admin/sites.py:449:16` · call · `AdminSite.login` — `LoginView.as_view(**defaults)`
174. `django/contrib/admin/sites.py:452:16` · call · `AdminSite.autocomplete_view` — `AutocompleteJsonView.as_view(admin_site=self)`
175. `django/contrib/admin/sites.py:279:17` · call · `AdminSite.get_urls` — `wrap(self.password_change, cacheable=True)`
176. `django/contrib/admin/sites.py:284:17` · call · `AdminSite.get_urls` — `wrap(self.password_change_done, cacheable=True)`
177. `django/contrib/admin/sites.py:288:29` · call · `AdminSite.get_urls` — `wrap(self.i18n_javascript, cacheable=True)`
178. `django/contrib/admin/sites.py:235:36` · call · `AdminSite.admin_view.inner` — `reverse("admin:logout", current_app=self.name)`
179. `django/contrib/admin/sites.py:236:34` · call · `AdminSite.admin_view.inner` — `reverse("admin:index", current_app=self.name)`
180. `django/contrib/admin/sites.py:244:21` · call · `AdminSite.admin_view.inner` — `reverse("admin:login", current_app=self.name)`
181. `django/contrib/admin/sites.py:530:32` · call · `AdminSite._build_app_dict` — `reverse( "admin:app_list", kwargs={"app_label": app_label}, current_app=self.name, )`
182. `django/contrib/admin/sites.py:465:25` · call · `AdminSite.catch_all_view` — `request.get_full_path(force_append_slash=True)`
183. `django/contrib/admin/templatetags/admin_list.py:74:2` · call · `pagination_tag` — `register.tag(name="pagination")`
184. `django/contrib/admin/templatetags/admin_list.py:358:2` · call · `result_list_tag` — `register.tag(name="result_list")`
185. `django/contrib/admin/templatetags/admin_list.py:473:2` · call · `date_hierarchy_tag` — `register.tag(name="date_hierarchy")`
186. `django/contrib/admin/templatetags/admin_list.py:497:2` · call · `search_form_tag` — `register.tag(name="search_form")`
187. `django/contrib/admin/templatetags/admin_list.py:529:2` · call · `admin_actions_tag` — `register.tag(name="admin_actions")`
188. `django/contrib/admin/templatetags/admin_list.py:536:2` · call · `change_list_object_tools_tag` — `register.tag(name="change_list_object_tools")`
189. `django/contrib/admin/templatetags/admin_list.py:76:12` · call · `pagination_tag` — `InclusionAdminNode( parser, token, func=pagination, template_name="pagination.html", takes_context=False, )`
190. `django/contrib/admin/templatetags/admin_list.py:360:12` · call · `result_list_tag` — `InclusionAdminNode( parser, token, func=result_list, template_name="change_list_results.html", takes_context=False, )`
191. `django/contrib/admin/templatetags/admin_list.py:475:12` · call · `date_hierarchy_tag` — `InclusionAdminNode( parser, token, func=date_hierarchy, template_name="date_hierarchy.html", takes_context=False, )`
192. `django/contrib/admin/templatetags/admin_list.py:499:12` · call · `search_form_tag` — `InclusionAdminNode( parser, token, func=search_form, template_name="search_form.html", takes_context=False, )`
193. `django/contrib/admin/templatetags/admin_list.py:531:12` · call · `admin_actions_tag` — `InclusionAdminNode( parser, token, func=admin_actions, template_name="actions.html" )`
194. `django/contrib/admin/templatetags/admin_list.py:91:22` · call · `result_headers` — `label_for_field( field_name, cl.model, model_admin=cl.model_admin, return_attr=True )`
195. `django/contrib/admin/templatetags/admin_list.py:246:35` · call · `items_for_result` — `display_for_field( value, f, empty_value_display, avoid_link=link_to_changelist, )`
196. `django/contrib/admin/templatetags/admin_modify.py:51:2` · call · `prepopulated_fields_js_tag` — `register.tag(name="prepopulated_fields_js")`
197. `django/contrib/admin/templatetags/admin_modify.py:115:2` · call · `submit_row_tag` — `register.tag(name="submit_row")`
198. `django/contrib/admin/templatetags/admin_modify.py:122:2` · call · `change_form_object_tools_tag` — `register.tag(name="change_form_object_tools")`
199. `django/contrib/admin/templatetags/admin_modify.py:53:12` · call · `prepopulated_fields_js_tag` — `InclusionAdminNode( parser, token, func=prepopulated_fields_js, template_name="prepopulated_fields_js.html", )`
200. `django/contrib/admin/templatetags/admin_modify.py:117:12` · call · `submit_row_tag` — `InclusionAdminNode( parser, token, func=submit_row, template_name="submit_line.html" )`
201. `django/contrib/admin/templatetags/admin_urls.py:21:2` · call · `add_preserved_filters` — `register.simple_tag(takes_context=True)`
202. `django/contrib/admin/templatetags/log.py:21:23` · call · `AdminLogNode.render` — `entries.filter(user__pk=user_id)`
203. `django/contrib/admin/tests.py:21:2` · call · `AdminSeleniumTestCase` — `modify_settings(MIDDLEWARE={"append": "django.contrib.admin.tests.CSPMiddleware"})`
204. `django/contrib/admin/tests.py:133:9` · call · `AdminSeleniumTestCase.wait_page_loaded` — `self.wait_page_ready(timeout=timeout)`
205. `django/contrib/admin/utils.py:137:17` · call · `get_deleted_objects` — `NestedObjects(using=using, origin=objs)`
206. `django/contrib/admin/utils.py:70:17` · call · `prepare_lookup_value` — `prepare_lookup_value(key, v, separator=separator)`
207. `django/contrib/admin/utils.py:461:20` · call · `display_for_field` — `json.dumps(value, ensure_ascii=False, cls=field.encoder)`
208. `django/contrib/admin/views/autocomplete.py:54:16` · call · `AutocompleteJsonView.get_paginator` — `self.model_admin.get_paginator(self.request, *args, **kwargs)`
209. `django/contrib/admin/views/autocomplete.py:123:16` · call · `AutocompleteJsonView.has_perm` — `self.model_admin.has_view_permission(request, obj=obj)`
210. `django/contrib/admin/views/main.py:138:34` · call · `ChangeList.__init__` — `self.get_query_string(remove=[IS_FACETS_VAR])`
211. `django/contrib/admin/views/main.py:580:14` · call · `ChangeList.get_queryset` — `qs.order_by(*ordering)`
212. `django/contrib/admin/views/main.py:64:25` · call · `ChangeListSearchForm.__init__` — `forms.CharField(required=False, strip=False)`
213. `django/contrib/admin/views/main.py:609:20` · call · `ChangeList.apply_select_related` — `qs.select_related(*self.list_select_related)`
214. `django/contrib/admin/views/main.py:216:24` · call · `ChangeList.get_filters` — `field_list_filter_class( field, request, lookup_params, self.model, self.model_admin, field_path=field_path, )`
215. `django/contrib/admin/views/main.py:193:24` · call · `ChangeList.get_filters` — `self.model_admin.lookup_allowed(*params)`
216. `django/contrib/admin/views/main.py:253:43` · call · `ChangeList.get_filters` — `timedelta(days=1)`
217. `django/contrib/admin/views/main.py:257:44` · call · `ChangeList.get_filters` — `timedelta(days=32)`
218. `django/contrib/admindocs/urls.py:7:9` · call · `(module)` — `views.BaseAdminDocsView.as_view(template_name="admin_doc/index.html")`
219. `django/contrib/auth/__init__.py:40:12` · call · `get_backends` — `_get_backends(return_tuples=False)`
220. `django/contrib/auth/__init__.py:44:34` · call · `_get_compatible_backends` — `_get_backends(return_tuples=True)`
221. `django/contrib/auth/__init__.py:112:34` · call · `authenticate` — `_get_compatible_backends(request, **credentials)`
222. `django/contrib/auth/__init__.py:134:34` · call · `aauthenticate` — `_get_compatible_backends(request, **credentials)`
223. `django/contrib/auth/__init__.py:189:15` · call · `login` — `_get_backend_from_user(user=user, backend=backend)`
224. `django/contrib/auth/__init__.py:232:15` · call · `alogin` — `_get_backend_from_user(user=user, backend=backend)`
225. `django/contrib/auth/__init__.py:165:9` · call · `login` — `warnings.warn( "Fallback to request.user when user is None will be removed.", RemovedInDjango61Warning, stacklevel=2, )`
226. `django/contrib/auth/__init__.py:207:9` · call · `alogin` — `warnings.warn( "Fallback to request.auser() when user is None will be removed.", RemovedInDjango61Warning, stacklevel=2, )`
227. `django/contrib/auth/__init__.py:283:16` · call · `get_user_model` — `django_apps.get_model(settings.AUTH_USER_MODEL, require_ready=False)`
228. `django/contrib/auth/__init__.py:47:13` · call · `_get_compatible_backends` — `backend_signature.bind(request, **credentials)`
229. `django/contrib/auth/__init__.py:59:20` · call · `_get_backend_from_user` — `_get_backends(return_tuples=True)`
230. `django/contrib/auth/__init__.py:114:20` · call · `authenticate` — `backend.authenticate(request, **credentials)`
231. `django/contrib/auth/__init__.py:136:26` · call · `aauthenticate` — `backend.aauthenticate(request, **credentials)`
232. `django/contrib/auth/apps.py:19:9` · call · `AuthConfig.ready` — `post_migrate.connect( create_permissions, dispatch_uid="django.contrib.auth.management.create_permissions", )`
233. `django/contrib/auth/apps.py:28:13` · call · `AuthConfig.ready` — `user_logged_in.connect(update_last_login, dispatch_uid="update_last_login")`
234. `django/contrib/auth/backends.py:292:16` · call · `RemoteUserBackend.authenticate` — `self.configure_user(request, user, created=created)`
235. `django/contrib/auth/backends.py:48:24` · call · `BaseBackend.has_perm` — `self.get_all_permissions(user_obj, obj=obj)`
236. `django/contrib/auth/backends.py:218:29` · call · `ModelBackend.with_perm` — `Q(pk=perm.pk)`
237. `django/contrib/auth/backends.py:220:29` · call · `ModelBackend.with_perm` — `Q(codename=codename, content_type__app_label=app_label)`
238. `django/contrib/auth/backends.py:224:23` · call · `ModelBackend.with_perm` — `Q(is_superuser=True)`
239. `django/contrib/auth/backends.py:226:23` · call · `ModelBackend.with_perm` — `Q(is_active=is_active)`
240. `django/contrib/auth/backends.py:232:20` · call · `ModelBackend.get_user` — `UserModel._default_manager.get(pk=user_id)`
241. `django/contrib/auth/backends.py:315:22` · call · `RemoteUserBackend.aauthenticate` — `self.aconfigure_user(request, user, created=created)`
242. `django/contrib/auth/backends.py:37:14` · call · `BaseBackend.get_all_permissions` — `self.get_user_permissions(user_obj, obj=obj)`
243. `django/contrib/auth/backends.py:38:14` · call · `BaseBackend.get_all_permissions` — `self.get_group_permissions(user_obj, obj=obj)`
244. `django/contrib/auth/backends.py:239:26` · call · `ModelBackend.aget_user` — `UserModel._default_manager.aget(pk=user_id)`
245. `django/contrib/auth/backends.py:43:20` · call · `BaseBackend.aget_all_permissions` — `self.aget_user_permissions(user_obj, obj=obj)`
246. `django/contrib/auth/backends.py:44:20` · call · `BaseBackend.aget_all_permissions` — `self.aget_group_permissions(user_obj, obj=obj)`
247. `django/contrib/auth/base_user.py:110:13` · call · `AbstractBaseUser.check_password.setter` — `self.save(update_fields=["password"])`
248. `django/contrib/auth/base_user.py:121:19` · call · `AbstractBaseUser.acheck_password.setter` — `self.asave(update_fields=["password"])`
249. `django/contrib/auth/base_user.py:143:19` · call · `AbstractBaseUser.get_session_auth_fallback_hash` — `self._get_session_auth_hash(secret=fallback_secret)`
250. `django/contrib/auth/base_user.py:147:16` · call · `AbstractBaseUser._get_session_auth_hash` — `salted_hmac( key_salt, self.password, secret=secret, algorithm="sha256", )`
251. `django/contrib/auth/checks.py:48:13` · call · `check_user_model` — `checks.Error( "'REQUIRED_FIELDS' must be a list or tuple.", obj=cls, id="auth.E001", )`
252. `django/contrib/auth/checks.py:255:17` · call · `check_middleware` — `checks.Error( "In order to use django.contrib.auth.middleware." "LoginRequiredMiddleware, django.contrib.auth.middleware." "AuthenticationMiddleware must be defined before it in MIDDLEWARE.", id="auth.E013", )`
253. `django/contrib/auth/decorators.py:133:16` · call · `permission_required.decorator` — `user_passes_test(check_perms, login_url=login_url)`
254. `django/contrib/auth/decorators.py:59:28` · call · `user_passes_test.decorator._view_wrapper` — `view_func(request, *args, **kwargs)`
255. `django/contrib/auth/decorators.py:47:34` · call · `user_passes_test.decorator._view_wrapper` — `view_func(request, *args, **kwargs)`
256. `django/contrib/auth/forms.py:265:16` · call · `BaseUserCreationForm.save` — `self.set_password_and_save(user, commit=commit)`
257. `django/contrib/auth/forms.py:528:16` · call · `SetPasswordForm.save` — `self.set_password_and_save(self.user, "new_password1", commit=commit)`
258. `django/contrib/auth/forms.py:599:16` · call · `AdminPasswordChangeForm.save` — `self.set_password_and_save(self.user, commit=commit)`
259. `django/contrib/auth/forms.py:328:37` · call · `AuthenticationForm` — `forms.TextInput(attrs={"autofocus": True})`
260. `django/contrib/auth/forms.py:332:16` · call · `AuthenticationForm` — `forms.PasswordInput(attrs={"autocomplete": "current-password"})`
261. `django/contrib/auth/forms.py:366:31` · call · `AuthenticationForm.clean` — `authenticate( self.request, username=username, password=password )`
262. `django/contrib/auth/forms.py:408:16` · call · `PasswordResetForm` — `forms.EmailInput(attrs={"autocomplete": "email"})`
263. `django/contrib/auth/forms.py:498:13` · call · `PasswordResetForm.save` — `self.send_mail( subject_template_name, email_template_name, context, from_email, user_email, html_email_template_name=html_email_template_name, )`
264. `django/contrib/auth/forms.py:546:16` · call · `PasswordChangeForm` — `forms.PasswordInput( attrs={"autocomplete": "current-password", "autofocus": True} )`
265. `django/contrib/auth/forms.py:114:20` · call · `SetPasswordMixin.create_password_fields` — `forms.PasswordInput(attrs={"autocomplete": "new-password"})`
266. `django/contrib/auth/forms.py:120:20` · call · `SetPasswordMixin.create_password_fields` — `forms.PasswordInput(attrs={"autocomplete": "new-password"})`
267. `django/contrib/auth/forms.py:178:20` · call · `SetUnusablePasswordMixin.create_usable_password_field` — `forms.RadioSelect(attrs={"class": "radiolist inline"})`
268. `django/contrib/auth/forms.py:277:17` · call · `UserCreationForm.clean_username` — `self._meta.model.objects.filter(username__iexact=username)`
269. `django/contrib/auth/hashers.py:80:31` · call · `check_password` — `verify_password(password, encoded, preferred=preferred)`
270. `django/contrib/auth/hashers.py:88:31` · call · `acheck_password` — `verify_password(password, encoded, preferred=preferred)`
271. `django/contrib/auth/hashers.py:244:16` · call · `BasePasswordHasher.salt` — `get_random_string(char_count, allowed_chars=RANDOM_STRING_CHARS)`
272. `django/contrib/auth/hashers.py:327:16` · call · `PBKDF2PasswordHasher.encode` — `pbkdf2(password, salt, iterations, digest=self.digest)`
273. `django/contrib/auth/hashers.py:470:16` · call · `Argon2PasswordHasher.params` — `argon2.Parameters( type=argon2.low_level.Type.ID, version=argon2.low_level.ARGON2_VERSION, salt_len=argon2.DEFAULT_RANDOM_SALT_LENGTH, hash_len=argon2.DEFAULT_HASH_LENGTH, time_cost=self.time_cost, memory_cost=self.memory_cost, parallelism=self.parallelism, )`
274. `django/contrib/auth/management/__init__.py:59:5` · call · `create_permissions` — `create_contenttypes( app_config, verbosity=verbosity, interactive=interactive, using=using, apps=apps, **kwargs, )`
275. `django/contrib/auth/management/commands/changepassword.py:18:13` · call · `Command._get_pass` — `getpass.getpass(prompt=prompt)`
276. `django/contrib/auth/management/commands/changepassword.py:24:9` · call · `Command.add_arguments` — `parser.add_argument( "username", nargs="?", help=( "Username to change password for; by default, it's the current " "username." ), )`
277. `django/contrib/auth/management/commands/createsuperuser.py:111:36` · call · `Command.handle` — `get_default_username(database=database)`
278. `django/contrib/auth/management/commands/createsuperuser.py:185:54` · call · `Command.handle` — `self.UserModel(**fake_user_data)`
279. `django/contrib/auth/middleware.py:167:16` · call · `RemoteUserMiddleware.process_request` — `auth.authenticate(request, remote_user=username)`
280. `django/contrib/auth/middleware.py:180:13` · call · `RemoteUserMiddleware.__acall__` — `warnings.warn( "Support for subclasses of RemoteUserMiddleware that override " "process_request() without overriding aprocess_request() is " "deprecated.", category=RemovedInDjango61Warning, stacklevel=2, )`
281. `django/contrib/auth/middleware.py:227:22` · call · `RemoteUserMiddleware.aprocess_request` — `auth.aauthenticate(request, remote_user=username)`
282. `django/contrib/auth/middleware.py:187:19` · call · `RemoteUserMiddleware.__acall__` — `sync_to_async(self.process_request, thread_sensitive=True)`
283. `django/contrib/auth/migrations/0001_initial.py:18:21` · call · `Migration` — `models.AutoField( verbose_name="ID", serialize=False, auto_created=True, primary_key=True, )`
284. `django/contrib/auth/migrations/0001_initial.py:25:26` · call · `Migration` — `models.CharField(max_length=50, verbose_name="name")`
285. `django/contrib/auth/migrations/0001_initial.py:28:21` · call · `Migration` — `models.ForeignKey( to="contenttypes.ContentType", on_delete=models.CASCADE, verbose_name="content type", )`
286. `django/contrib/auth/migrations/0001_initial.py:34:30` · call · `Migration` — `models.CharField(max_length=100, verbose_name="codename")`
287. `django/contrib/auth/migrations/0001_initial.py:55:21` · call · `Migration` — `models.AutoField( verbose_name="ID", serialize=False, auto_created=True, primary_key=True, )`
288. `django/contrib/auth/migrations/0001_initial.py:64:21` · call · `Migration` — `models.CharField(unique=True, max_length=80, verbose_name="name")`
289. `django/contrib/auth/migrations/0001_initial.py:68:21` · call · `Migration` — `models.ManyToManyField( to="auth.Permission", verbose_name="permissions", blank=True )`
290. `django/contrib/auth/migrations/0001_initial.py:86:21` · call · `Migration` — `models.AutoField( verbose_name="ID", serialize=False, auto_created=True, primary_key=True, )`
291. `django/contrib/auth/migrations/0001_initial.py:93:30` · call · `Migration` — `models.CharField(max_length=128, verbose_name="password")`
292. `django/contrib/auth/migrations/0001_initial.py:96:21` · call · `Migration` — `models.DateTimeField( default=timezone.now, verbose_name="last login" )`
293. `django/contrib/auth/migrations/0001_initial.py:102:21` · call · `Migration` — `models.BooleanField( default=False, help_text=( "Designates that this user has all permissions without " "explicitly assigning them." ), verbose_name="superuser status", )`
294. `django/contrib/auth/migrations/0001_initial.py:126:21` · call · `Migration` — `models.CharField( max_length=30, verbose_name="first name", blank=True )`
295. `django/contrib/auth/migrations/0001_initial.py:132:21` · call · `Migration` — `models.CharField( max_length=30, verbose_name="last name", blank=True )`
296. `django/contrib/auth/migrations/0001_initial.py:138:21` · call · `Migration` — `models.EmailField( max_length=75, verbose_name="email address", blank=True )`
297. `django/contrib/auth/migrations/0001_initial.py:144:21` · call · `Migration` — `models.BooleanField( default=False, help_text=( "Designates whether the user can log into this admin site." ), verbose_name="staff status", )`
298. `django/contrib/auth/migrations/0001_initial.py:154:21` · call · `Migration` — `models.BooleanField( default=True, verbose_name="active", help_text=( "Designates whether this user should be treated as active. " "Unselect this instead of deleting accounts." ), )`
299. `django/contrib/auth/migrations/0001_initial.py:165:21` · call · `Migration` — `models.DateTimeField( default=timezone.now, verbose_name="date joined" )`
300. `django/contrib/auth/migrations/0001_initial.py:171:21` · call · `Migration` — `models.ManyToManyField( to="auth.Group", verbose_name="groups", blank=True, related_name="user_set", related_query_name="user", help_text=( "The groups this user belongs to. A user will get all " "permissions granted to each of their groups." ), )`
301. `django/contrib/auth/migrations/0001_initial.py:185:21` · call · `Migration` — `models.ManyToManyField( to="auth.Permission", verbose_name="user permissions", blank=True, help_text="Specific permissions for this user.", related_name="user_set", related_query_name="user", )`
302. `django/contrib/auth/migrations/0002_alter_permission_name_max_length.py:13:19` · call · `Migration` — `models.CharField(max_length=255, verbose_name="name")`
303. `django/contrib/auth/migrations/0003_alter_user_email_max_length.py:13:19` · call · `Migration` — `models.EmailField( max_length=254, verbose_name="email address", blank=True )`
304. `django/contrib/auth/migrations/0005_alter_user_last_login_null.py:13:19` · call · `Migration` — `models.DateTimeField( null=True, verbose_name="last login", blank=True )`
305. `django/contrib/auth/migrations/0009_alter_user_last_name_max_length.py:13:19` · call · `Migration` — `models.CharField( blank=True, max_length=150, verbose_name="last name" )`
306. `django/contrib/auth/migrations/0010_alter_group_name_max_length.py:13:19` · call · `Migration` — `models.CharField(max_length=150, unique=True, verbose_name="name")`
307. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:64:5` · call · `revert_proxy_model_permissions` — `update_proxy_model_permissions(apps, schema_editor, reverse=True)`
308. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:33:29` · call · `update_proxy_model_permissions` — `Q(codename__in=proxy_default_permissions_codenames)`
309. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:37:33` · call · `update_proxy_model_permissions` — `content_type_manager.get_for_model( Model, for_concrete_model=True )`
310. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:40:30` · call · `update_proxy_model_permissions` — `content_type_manager.get_for_model( Model, for_concrete_model=False )`
311. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:35:34` · call · `update_proxy_model_permissions` — `Q(codename=codename, name=name)`
312. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:46:18` · call · `update_proxy_model_permissions` — `transaction.atomic(using=alias)`
313. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:55:31` · call · `update_proxy_model_permissions` — `WARNING.format(old=old, new=new, query=permissions_query)`
314. `django/contrib/auth/migrations/0012_alter_user_first_name_max_length.py:13:19` · call · `Migration` — `models.CharField( blank=True, max_length=150, verbose_name="first name" )`
315. `django/contrib/auth/models.py:24:5` · call · `update_last_login` — `user.save(update_fields=["last_login"])`
316. `django/contrib/auth/models.py:96:16` · call · `GroupManager.get_by_natural_key` — `self.get(name=name)`
317. `django/contrib/auth/models.py:154:16` · call · `UserManager._create_user_object` — `self.model(username=username, email=email, **extra_fields)`
318. `django/contrib/auth/models.py:162:16` · call · `UserManager._create_user` — `self._create_user_object(username, email, password, **extra_fields)`
319. `django/contrib/auth/models.py:163:9` · call · `UserManager._create_user` — `user.save(using=self._db)`
320. `django/contrib/auth/models.py:168:16` · call · `UserManager._acreate_user` — `self._create_user_object(username, email, password, **extra_fields)`
321. `django/contrib/auth/models.py:175:16` · call · `UserManager.create_user` — `self._create_user(username, email, password, **extra_fields)`
322. `django/contrib/auth/models.py:195:16` · call · `UserManager.create_superuser` — `self._create_user(username, email, password, **extra_fields)`
323. `django/contrib/auth/models.py:514:9` · call · `AbstractUser.email_user` — `send_mail(subject, message, from_email, [self.email], **kwargs)`
324. `django/contrib/auth/models.py:601:16` · call · `AnonymousUser.has_perm` — `_user_has_perm(self, perm, obj=obj)`
325. `django/contrib/auth/models.py:99:22` · call · `GroupManager.aget_by_natural_key` — `self.aget(name=name)`
326. `django/contrib/auth/models.py:169:15` · call · `UserManager._acreate_user` — `user.asave(using=self._db)`
327. `django/contrib/auth/models.py:182:22` · call · `UserManager.acreate_user` — `self._acreate_user(username, email, password, **extra_fields)`
328. `django/contrib/auth/models.py:210:22` · call · `UserManager.acreate_superuser` — `self._acreate_user(username, email, password, **extra_fields)`
329. `django/contrib/auth/models.py:218:24` · call · `UserManager.with_perm` — `auth._get_backends(return_tuples=True)`
330. `django/contrib/auth/models.py:233:20` · call · `UserManager.with_perm` — `backend.with_perm( perm, is_active=is_active, include_superusers=include_superusers, obj=obj, )`
331. `django/contrib/auth/models.py:604:22` · call · `AnonymousUser.ahas_perm` — `_auser_has_perm(self, perm, obj=obj)`
332. `django/contrib/auth/password_validation.py:243:18` · call · `CommonPasswordValidator.__init__` — `gzip.open(password_list_path, "rt", encoding="utf-8")`
333. `django/contrib/auth/password_validation.py:200:21` · call · `UserAttributeSimilarityValidator.validate` — `SequenceMatcher(a=password, b=value_part)`
334. `django/contrib/auth/tokens.py:118:18` · call · `PasswordResetTokenGenerator._make_hash_value` — `user.last_login.replace(microsecond=0, tzinfo=None)`
335. `django/contrib/auth/views.py:65:2` · call · `LoginView` — `method_decorator(login_not_required, name="dispatch")`
336. `django/contrib/auth/views.py:214:2` · call · `PasswordResetView` — `method_decorator(login_not_required, name="dispatch")`
337. `django/contrib/auth/views.py:249:2` · call · `PasswordResetDoneView` — `method_decorator(login_not_required, name="dispatch")`
338. `django/contrib/auth/views.py:255:2` · call · `PasswordResetConfirmView` — `method_decorator(login_not_required, name="dispatch")`
339. `django/contrib/auth/views.py:343:2` · call · `PasswordResetCompleteView` — `method_decorator(login_not_required, name="dispatch")`
340. `django/contrib/auth/views.py:177:12` · call · `logout_then_login` — `LogoutView.as_view(next_page=login_url)`
341. `django/contrib/auth/views.py:190:30` · call · `redirect_to_login` — `querystring.urlencode(safe="/")`
342. `django/contrib/auth/views.py:242:9` · call · `PasswordResetView.form_valid` — `form.save(**opts)`
343. `django/contrib/auth/views.py:305:20` · call · `PasswordResetConfirmView.get_user` — `UserModel._default_manager.get(pk=pk)`
344. `django/contrib/contenttypes/admin.py:150:16` · call · `GenericInlineModelAdmin.get_formset` — `generic_inlineformset_factory(self.model, **defaults)`
345. `django/contrib/contenttypes/admin.py:118:35` · call · `GenericInlineModelAdmin.get_formset` — `partial(self.formfield_for_dbfield, request=request)`
346. `django/contrib/contenttypes/apps.py:19:9` · call · `ContentTypesConfig.ready` — `pre_migrate.connect(inject_rename_contenttypes_operations, sender=self)`
347. `django/contrib/contenttypes/fields.py:163:9` · call · `GenericForeignKey.get_prefetch_queryset` — `warnings.warn( "get_prefetch_queryset() is deprecated. Use get_prefetch_querysets() " "instead.", RemovedInDjango60Warning, stacklevel=2, )`
348. `django/contrib/contenttypes/fields.py:247:19` · call · `GenericForeignKey.__get__` — `self.get_cached_value(instance, default=None)`
349. `django/contrib/contenttypes/fields.py:538:16` · call · `GenericRelation.get_content_type` — `ContentType.objects.get_for_model( self.model, for_concrete_model=self.for_concrete_model )`
350. `django/contrib/contenttypes/fields.py:546:16` · call · `GenericRelation.get_extra_restriction` — `WhereNode([lookup], connector=AND)`
351. `django/contrib/contenttypes/fields.py:260:18` · call · `GenericForeignKey.__get__` — `self.get_content_type(id=ct_id, using=instance._state.db)`
352. `django/contrib/contenttypes/fields.py:274:18` · call · `GenericForeignKey.__set__` — `self.get_content_type(obj=value)`
353. `django/contrib/contenttypes/fields.py:437:13` · call · `GenericRelation._get_path_info_with_parent` — `PathInfo( from_opts=self.model._meta, to_opts=parent_opts, target_fields=(target,), join_field=self.remote_field, m2m=True, direct=False, filtered_relation=filtered_relation, )`
354. `django/contrib/contenttypes/fields.py:616:20` · call · `create_generic_related_manager.GenericRelatedObjectManager.__call__` — `manager_class(instance=self.instance)`
355. `django/contrib/contenttypes/fields.py:644:13` · call · `create_generic_related_manager.GenericRelatedObjectManager.get_prefetch_queryset` — `warnings.warn( "get_prefetch_queryset() is deprecated. Use get_prefetch_querysets() " "instead.", RemovedInDjango60Warning, stacklevel=2, )`
356. `django/contrib/contenttypes/fields.py:676:21` · call · `create_generic_related_manager.GenericRelatedObjectManager.get_prefetch_querysets` — `models.Q.create(content_type_queries, connector=models.Q.OR)`
357. `django/contrib/contenttypes/fields.py:695:18` · call · `create_generic_related_manager.GenericRelatedObjectManager.add` — `router.db_for_write(self.model, instance=self.instance)`
358. `django/contrib/contenttypes/fields.py:760:18` · call · `create_generic_related_manager.GenericRelatedObjectManager._clear` — `router.db_for_write(self.model, instance=self.instance)`
359. `django/contrib/contenttypes/fields.py:778:18` · call · `create_generic_related_manager.GenericRelatedObjectManager.set` — `router.db_for_write(self.model, instance=self.instance)`
360. `django/contrib/contenttypes/fields.py:806:18` · call · `create_generic_related_manager.GenericRelatedObjectManager.create` — `router.db_for_write(self.model, instance=self.instance)`
361. `django/contrib/contenttypes/fields.py:819:18` · call · `create_generic_related_manager.GenericRelatedObjectManager.get_or_create` — `router.db_for_write(self.model, instance=self.instance)`
362. `django/contrib/contenttypes/fields.py:832:18` · call · `create_generic_related_manager.GenericRelatedObjectManager.update_or_create` — `router.db_for_write(self.model, instance=self.instance)`
363. `django/contrib/contenttypes/fields.py:208:22` · call · `GenericForeignKey.get_prefetch_querysets` — `self.get_content_type(id=ct_id, using=instance._state.db)`
364. `django/contrib/contenttypes/fields.py:262:27` · call · `GenericForeignKey.__get__` — `ct.get_object_for_this_type( using=instance._state.db, pk=pk_val )`
365. `django/contrib/contenttypes/fields.py:469:17` · call · `GenericRelation.get_path_info` — `PathInfo( from_opts=self.model._meta, to_opts=opts, target_fields=(target,), join_field=self.remote_field, m2m=True, direct=False, filtered_relation=filtered_relation, )`
366. `django/contrib/contenttypes/fields.py:627:30` · call · `create_generic_related_manager.GenericRelatedObjectManager._apply_rel_filters` — `router.db_for_read(self.model, instance=self.instance)`
367. `django/contrib/contenttypes/fields.py:779:18` · call · `create_generic_related_manager.GenericRelatedObjectManager.set` — `transaction.atomic(using=db, savepoint=False)`
368. `django/contrib/contenttypes/fields.py:177:25` · call · `GenericForeignKey.get_prefetch_querysets` — `self.get_content_type( model=queryset.query.model, using=queryset.db )`
369. `django/contrib/contenttypes/fields.py:209:32` · call · `GenericForeignKey.get_prefetch_querysets` — `ct.get_all_objects_for_this_type(pk__in=fkeys)`
370. `django/contrib/contenttypes/fields.py:252:26` · call · `GenericForeignKey.__get__` — `self.get_content_type(obj=rel_obj, using=instance._state.db)`
371. `django/contrib/contenttypes/fields.py:724:22` · call · `create_generic_related_manager.GenericRelatedObjectManager.add` — `transaction.atomic(using=db, savepoint=False)`
372. `django/contrib/contenttypes/fields.py:767:22` · call · `create_generic_related_manager.GenericRelatedObjectManager._clear` — `transaction.atomic(using=db, savepoint=False)`
373. `django/contrib/contenttypes/fields.py:782:21` · call · `create_generic_related_manager.GenericRelatedObjectManager.set` — `self.add(*objs, bulk=bulk)`
374. `django/contrib/contenttypes/fields.py:792:21` · call · `create_generic_related_manager.GenericRelatedObjectManager.set` — `self.remove(*old_objs)`
375. `django/contrib/contenttypes/fields.py:793:21` · call · `create_generic_related_manager.GenericRelatedObjectManager.set` — `self.add(*new_objs, bulk=bulk)`
376. `django/contrib/contenttypes/fields.py:218:25` · call · `GenericForeignKey.get_prefetch_querysets.gfk_key` — `self.get_content_type( id=ct_id, using=obj._state.db )`
377. `django/contrib/contenttypes/forms.py:113:15` · call · `generic_inlineformset_factory` — `modelformset_factory( model, form=form, formfield_callback=formfield_callback, formset=formset, extra=extra, can_delete=can_delete, can_order=can_order, fields=fields, exclude=exclude, max_num=max_num, validate_max=validate_max, min_num=min_num, validate_min=validate_min, absolute_max=absolute_max, can_delete_extra=can_delete_extra, )`
378. `django/contrib/contenttypes/forms.py:74:16` · call · `BaseGenericInlineFormSet.save_new` — `form.save(commit=commit)`
379. `django/contrib/contenttypes/forms.py:41:41` · call · `BaseGenericInlineFormSet.__init__` — `ContentType.objects.get_for_model( self.instance, for_concrete_model=self.for_concrete_model )`
380. `django/contrib/contenttypes/management/__init__.py:135:9` · call · `create_contenttypes` — `ContentType( app_label=app_label, model=model_name, )`
381. `django/contrib/contenttypes/management/__init__.py:27:22` · call · `RenameContentType._rename` — `transaction.atomic(using=db)`
382. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:14:9` · call · `Command.add_arguments` — `parser.add_argument( "--noinput", "--no-input", action="store_false", dest="interactive", help="Tells Django to NOT prompt the user for input of any kind.", )`
383. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:27:9` · call · `Command.add_arguments` — `parser.add_argument( "--include-stale-apps", action="store_true", default=False, help=( "Deletes stale content types including ones from previously " "installed apps that have been removed from INSTALLED_APPS." ), )`
384. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:64:37` · call · `Command.handle` — `NoFastDeleteCollector(using=using, origin=ct)`
385. `django/contrib/contenttypes/migrations/0001_initial.py:14:21` · call · `Migration` — `models.AutoField( verbose_name="ID", serialize=False, auto_created=True, primary_key=True, )`
386. `django/contrib/contenttypes/migrations/0001_initial.py:21:26` · call · `Migration` — `models.CharField(max_length=100)`
387. `django/contrib/contenttypes/migrations/0001_initial.py:22:31` · call · `Migration` — `models.CharField(max_length=100)`
388. `django/contrib/contenttypes/migrations/0001_initial.py:25:21` · call · `Migration` — `models.CharField( max_length=100, verbose_name="python model class name" )`
389. `django/contrib/contenttypes/migrations/0002_remove_content_type_name.py:21:9` · call · `Migration` — `migrations.AlterModelOptions( name="contenttype", options={ "verbose_name": "content type", "verbose_name_plural": "content types", }, )`
390. `django/contrib/contenttypes/migrations/0002_remove_content_type_name.py:38:9` · call · `Migration` — `migrations.RemoveField( model_name="contenttype", name="name", )`
391. `django/contrib/contenttypes/migrations/0002_remove_content_type_name.py:31:19` · call · `Migration` — `models.CharField(max_length=100, null=True)`
392. `django/contrib/contenttypes/models.py:135:17` · call · `ContentType` — `models.CharField(max_length=100)`
393. `django/contrib/contenttypes/models.py:52:18` · call · `ContentTypeManager.get_for_model` — `self.get(app_label=opts.app_label, model=opts.model_name)`
394. `django/contrib/contenttypes/models.py:98:18` · call · `ContentTypeManager.get_for_models` — `self.create(app_label=app_label, model=model_name)`
395. `django/contrib/contenttypes/models.py:22:18` · call · `ContentTypeManager.get_by_natural_key` — `self.get(app_label=app_label, model=model)`
396. `django/contrib/contenttypes/models.py:56:27` · call · `ContentTypeManager.get_for_model` — `self.get_or_create( app_label=opts.app_label, model=opts.model_name, )`
397. `django/contrib/contenttypes/models.py:114:18` · call · `ContentTypeManager.get_for_id` — `self.get(pk=id)`
398. `django/contrib/contenttypes/views.py:15:24` · call · `shortcut` — `ContentType.objects.get(pk=content_type_id)`
399. `django/contrib/contenttypes/views.py:21:15` · call · `shortcut` — `content_type.get_object_for_this_type(pk=object_id)`
400. `django/contrib/contenttypes/views.py:59:38` · call · `shortcut` — `site_qs.filter(domain=object_domain)`
401. `django/contrib/flatpages/forms.py:61:20` · call · `FlatpageForm.clean` — `FlatPage.objects.filter(url=url)`
402. `django/contrib/flatpages/forms.py:63:24` · call · `FlatpageForm.clean` — `same_url.exclude(pk=self.instance.pk)`
403. `django/contrib/flatpages/forms.py:65:22` · call · `FlatpageForm.clean` — `same_url.filter(sites__in=sites)`
404. `django/contrib/flatpages/forms.py:67:20` · call · `FlatpageForm.clean` — `same_url.filter(sites=site)`
405. `django/contrib/flatpages/migrations/0001_initial.py:15:21` · call · `Migration` — `models.AutoField( verbose_name="ID", serialize=False, auto_created=True, primary_key=True, )`
406. `django/contrib/flatpages/migrations/0001_initial.py:24:21` · call · `Migration` — `models.CharField(max_length=100, verbose_name="URL", db_index=True)`
407. `django/contrib/flatpages/migrations/0001_initial.py:26:27` · call · `Migration` — `models.CharField(max_length=200, verbose_name="title")`
408. `django/contrib/flatpages/migrations/0001_initial.py:27:29` · call · `Migration` — `models.TextField(verbose_name="content", blank=True)`
409. `django/contrib/flatpages/migrations/0001_initial.py:30:21` · call · `Migration` — `models.BooleanField(default=False, verbose_name="enable comments")`
410. `django/contrib/flatpages/migrations/0001_initial.py:34:21` · call · `Migration` — `models.CharField( help_text=( "Example: “flatpages/contact_page.html”. If this isn’t " "provided, the system will use “flatpages/default.html”." ), max_length=70, verbose_name="template name", blank=True, )`
411. `django/contrib/flatpages/migrations/0001_initial.py:46:21` · call · `Migration` — `models.BooleanField( default=False, help_text=( "If this is checked, only logged-in users will be able to " "view the page." ), verbose_name="registration required", )`
412. `django/contrib/flatpages/migrations/0001_initial.py:57:21` · call · `Migration` — `models.ManyToManyField(to="sites.Site", verbose_name="sites")`
413. `django/contrib/flatpages/models.py:45:24` · call · `FlatPage.get_absolute_url` — `reverse(flatpage, kwargs={"url": url})`
414. `django/contrib/flatpages/sitemaps.py:14:16` · call · `FlatPageSitemap.items` — `current_site.flatpage_set.filter(registration_required=False)`
415. `django/contrib/flatpages/templatetags/flatpages.py:26:21` · call · `FlatpageNode.render` — `FlatPage.objects.filter(sites__id=site_pk)`
416. `django/contrib/flatpages/templatetags/flatpages.py:99:16` · call · `get_flatpages` — `FlatpageNode(context_name, starts_with=prefix, user=user)`
417. `django/contrib/flatpages/templatetags/flatpages.py:40:25` · call · `FlatpageNode.render` — `flatpages.filter(registration_required=False)`
418. `django/contrib/flatpages/templatetags/flatpages.py:38:29` · call · `FlatpageNode.render` — `flatpages.filter(registration_required=False)`
419. `django/contrib/flatpages/urls.py:5:5` · call · `(module)` — `path("<path:url>", views.flatpage, name="django.contrib.flatpages.views.flatpage")`
420. `django/contrib/flatpages/views.py:37:13` · call · `flatpage` — `get_object_or_404(FlatPage, url=url, sites=site_id)`
421. `django/contrib/flatpages/views.py:41:17` · call · `flatpage` — `get_object_or_404(FlatPage, url=url, sites=site_id)`
422. `django/contrib/gis/admin/options.py:14:32` · call · `GeoModelAdminMixin.formfield_for_dbfield` — `self.gis_widget(**self.gis_widget_kwargs)`
423. `django/contrib/gis/admin/options.py:15:20` · call · `GeoModelAdminMixin.formfield_for_dbfield` — `db_field.formfield(**kwargs)`
424. `django/contrib/gis/db/backends/mysql/operations.py:42:27` · call · `MySQLOperations.gis_operators` — `SpatialOperator( func="MBRContains" )`
425. `django/contrib/gis/db/backends/mysql/operations.py:45:27` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="MBROverlaps")`
426. `django/contrib/gis/db/backends/mysql/operations.py:46:26` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="MBRWithin")`
427. `django/contrib/gis/db/backends/mysql/operations.py:47:25` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Contains")`
428. `django/contrib/gis/db/backends/mysql/operations.py:48:24` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Crosses")`
429. `django/contrib/gis/db/backends/mysql/operations.py:49:25` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Disjoint")`
430. `django/contrib/gis/db/backends/mysql/operations.py:50:23` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Equals")`
431. `django/contrib/gis/db/backends/mysql/operations.py:51:22` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Equals")`
432. `django/contrib/gis/db/backends/mysql/operations.py:52:27` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Intersects")`
433. `django/contrib/gis/db/backends/mysql/operations.py:53:25` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Overlaps")`
434. `django/contrib/gis/db/backends/mysql/operations.py:54:24` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Equals")`
435. `django/contrib/gis/db/backends/mysql/operations.py:55:24` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Touches")`
436. `django/contrib/gis/db/backends/mysql/operations.py:56:23` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Within")`
437. `django/contrib/gis/db/backends/mysql/operations.py:59:35` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="ST_Relate")`
438. `django/contrib/gis/db/backends/mysql/operations.py:61:35` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="MBRCovers")`
439. `django/contrib/gis/db/backends/mysql/operations.py:62:38` · call · `MySQLOperations.gis_operators` — `SpatialOperator(func="MBRCoveredBy")`
440. `django/contrib/gis/db/backends/oracle/adapter.py:60:27` · call · `OracleSpatialAdapter._fix_geometry_collection` — `cls._fix_polygon(geom, clone=False)`
441. `django/contrib/gis/db/backends/oracle/models.py:18:18` · call · `OracleGeometryColumns` — `models.CharField(max_length=32)`
442. `django/contrib/gis/db/backends/oracle/models.py:19:19` · call · `OracleGeometryColumns` — `models.CharField(max_length=1024)`
443. `django/contrib/gis/db/backends/oracle/models.py:20:12` · call · `OracleGeometryColumns` — `models.IntegerField(primary_key=True)`
444. `django/contrib/gis/db/backends/oracle/models.py:51:15` · call · `OracleSpatialRefSys` — `models.CharField(max_length=68)`
445. `django/contrib/gis/db/backends/oracle/models.py:52:12` · call · `OracleSpatialRefSys` — `models.IntegerField(primary_key=True)`
446. `django/contrib/gis/db/backends/oracle/models.py:54:17` · call · `OracleSpatialRefSys` — `models.CharField(max_length=256)`
447. `django/contrib/gis/db/backends/oracle/models.py:55:14` · call · `OracleSpatialRefSys` — `models.CharField(max_length=2046)`
448. `django/contrib/gis/db/backends/oracle/models.py:58:17` · call · `OracleSpatialRefSys` — `models.PolygonField(null=True)`
449. `django/contrib/gis/db/backends/oracle/operations.py:102:21` · call · `OracleOperations` — `SDOOperator(func="SDO_CONTAINS")`
450. `django/contrib/gis/db/backends/oracle/operations.py:103:22` · call · `OracleOperations` — `SDOOperator(func="SDO_COVEREDBY")`
451. `django/contrib/gis/db/backends/oracle/operations.py:104:19` · call · `OracleOperations` — `SDOOperator(func="SDO_COVERS")`
452. `django/contrib/gis/db/backends/oracle/operations.py:106:23` · call · `OracleOperations` — `SDOOperator( func="SDO_OVERLAPBDYINTERSECT" )`
453. `django/contrib/gis/db/backends/oracle/operations.py:109:19` · call · `OracleOperations` — `SDOOperator(func="SDO_EQUAL")`
454. `django/contrib/gis/db/backends/oracle/operations.py:110:18` · call · `OracleOperations` — `SDOOperator(func="SDO_EQUAL")`
455. `django/contrib/gis/db/backends/oracle/operations.py:111:21` · call · `OracleOperations` — `SDOOperator(func="SDO_OVERLAPS")`
456. `django/contrib/gis/db/backends/oracle/operations.py:112:20` · call · `OracleOperations` — `SDOOperator(func="SDO_EQUAL")`
457. `django/contrib/gis/db/backends/oracle/operations.py:115:20` · call · `OracleOperations` — `SDOOperator(func="SDO_TOUCH")`
458. `django/contrib/gis/db/backends/oracle/operations.py:116:19` · call · `OracleOperations` — `SDOOperator(func="SDO_INSIDE")`
459. `django/contrib/gis/db/backends/postgis/models.py:15:23` · call · `PostGISGeometryColumns` — `models.CharField(max_length=256)`
460. `django/contrib/gis/db/backends/postgis/models.py:16:22` · call · `PostGISGeometryColumns` — `models.CharField(max_length=256)`
461. `django/contrib/gis/db/backends/postgis/models.py:17:20` · call · `PostGISGeometryColumns` — `models.CharField(max_length=256)`
462. `django/contrib/gis/db/backends/postgis/models.py:18:25` · call · `PostGISGeometryColumns` — `models.CharField(max_length=256)`
463. `django/contrib/gis/db/backends/postgis/models.py:20:12` · call · `PostGISGeometryColumns` — `models.IntegerField(primary_key=True)`
464. `django/contrib/gis/db/backends/postgis/models.py:21:12` · call · `PostGISGeometryColumns` — `models.CharField(max_length=30)`
465. `django/contrib/gis/db/backends/postgis/models.py:60:12` · call · `PostGISSpatialRefSys` — `models.IntegerField(primary_key=True)`
466. `django/contrib/gis/db/backends/postgis/models.py:61:17` · call · `PostGISSpatialRefSys` — `models.CharField(max_length=256)`
467. `django/contrib/gis/db/backends/postgis/models.py:63:14` · call · `PostGISSpatialRefSys` — `models.CharField(max_length=2048)`
468. `django/contrib/gis/db/backends/postgis/models.py:64:17` · call · `PostGISSpatialRefSys` — `models.CharField(max_length=2048)`
469. `django/contrib/gis/db/backends/postgis/operations.py:137:23` · call · `PostGISOperations` — `PostGISOperator(op="~", raster=True)`
470. `django/contrib/gis/db/backends/postgis/operations.py:138:23` · call · `PostGISOperations` — `PostGISOperator(op="&&", geography=True, raster=True)`
471. `django/contrib/gis/db/backends/postgis/operations.py:139:22` · call · `PostGISOperations` — `PostGISOperator(op="@", raster=True)`
472. `django/contrib/gis/db/backends/postgis/operations.py:140:26` · call · `PostGISOperations` — `PostGISOperator(op="&<", raster=BILATERAL)`
473. `django/contrib/gis/db/backends/postgis/operations.py:141:27` · call · `PostGISOperations` — `PostGISOperator(op="&>", raster=BILATERAL)`
474. `django/contrib/gis/db/backends/postgis/operations.py:142:27` · call · `PostGISOperations` — `PostGISOperator(op="&<|")`
475. `django/contrib/gis/db/backends/postgis/operations.py:143:27` · call · `PostGISOperations` — `PostGISOperator(op="|&>")`
476. `django/contrib/gis/db/backends/postgis/operations.py:144:17` · call · `PostGISOperations` — `PostGISOperator(op="<<")`
477. `django/contrib/gis/db/backends/postgis/operations.py:145:18` · call · `PostGISOperations` — `PostGISOperator(op=">>")`
478. `django/contrib/gis/db/backends/postgis/operations.py:146:27` · call · `PostGISOperations` — `PostGISOperator(op="<<|")`
479. `django/contrib/gis/db/backends/postgis/operations.py:147:27` · call · `PostGISOperations` — `PostGISOperator(op="|>>")`
480. `django/contrib/gis/db/backends/postgis/operations.py:148:20` · call · `PostGISOperations` — `PostGISOperator(op="~=", raster=BILATERAL)`
481. `django/contrib/gis/db/backends/postgis/operations.py:149:18` · call · `PostGISOperations` — `PostGISOperator(op="~=", raster=BILATERAL)`
482. `django/contrib/gis/db/backends/postgis/operations.py:150:21` · call · `PostGISOperations` — `PostGISOperator(func="ST_Contains", raster=BILATERAL)`
483. `django/contrib/gis/db/backends/postgis/operations.py:151:30` · call · `PostGISOperations` — `PostGISOperator( func="ST_ContainsProperly", raster=BILATERAL )`
484. `django/contrib/gis/db/backends/postgis/operations.py:154:22` · call · `PostGISOperations` — `PostGISOperator( func="ST_CoveredBy", geography=True, raster=BILATERAL )`
485. `django/contrib/gis/db/backends/postgis/operations.py:157:19` · call · `PostGISOperations` — `PostGISOperator(func="ST_Covers", geography=True, raster=BILATERAL)`
486. `django/contrib/gis/db/backends/postgis/operations.py:158:20` · call · `PostGISOperations` — `PostGISOperator(func="ST_Crosses")`
487. `django/contrib/gis/db/backends/postgis/operations.py:159:21` · call · `PostGISOperations` — `PostGISOperator(func="ST_Disjoint", raster=BILATERAL)`
488. `django/contrib/gis/db/backends/postgis/operations.py:160:19` · call · `PostGISOperations` — `PostGISOperator(func="ST_Equals")`
489. `django/contrib/gis/db/backends/postgis/operations.py:161:23` · call · `PostGISOperations` — `PostGISOperator( func="ST_Intersects", geography=True, raster=BILATERAL )`
490. `django/contrib/gis/db/backends/postgis/operations.py:164:21` · call · `PostGISOperations` — `PostGISOperator(func="ST_Overlaps", raster=BILATERAL)`
491. `django/contrib/gis/db/backends/postgis/operations.py:165:19` · call · `PostGISOperations` — `PostGISOperator(func="ST_Relate")`
492. `django/contrib/gis/db/backends/postgis/operations.py:166:20` · call · `PostGISOperations` — `PostGISOperator(func="ST_Touches", raster=BILATERAL)`
493. `django/contrib/gis/db/backends/postgis/operations.py:167:19` · call · `PostGISOperations` — `PostGISOperator(func="ST_Within", raster=BILATERAL)`
494. `django/contrib/gis/db/backends/postgis/operations.py:168:20` · call · `PostGISOperations` — `PostGISOperator(func="ST_DWithin", geography=True, raster=BILATERAL)`
495. `django/contrib/gis/db/backends/postgis/operations.py:113:42` · call · `ST_Polygon.__init__` — `RasterField(srid=expr.value.srid)`
496. `django/contrib/gis/db/backends/postgis/pgraster.py:150:32` · call · `to_pgraster` — `band.data(as_memoryview=True)`
497. `django/contrib/gis/db/backends/spatialite/models.py:14:20` · call · `SpatialiteGeometryColumns` — `models.CharField(max_length=256)`
498. `django/contrib/gis/db/backends/spatialite/models.py:15:25` · call · `SpatialiteGeometryColumns` — `models.CharField(max_length=256)`
499. `django/contrib/gis/db/backends/spatialite/models.py:17:12` · call · `SpatialiteGeometryColumns` — `models.IntegerField(primary_key=True)`
500. `django/contrib/gis/db/backends/spatialite/models.py:19:12` · call · `SpatialiteGeometryColumns` — `models.IntegerField(db_column="geometry_type")`
501. `django/contrib/gis/db/backends/spatialite/models.py:57:12` · call · `SpatialiteSpatialRefSys` — `models.IntegerField(primary_key=True)`
502. `django/contrib/gis/db/backends/spatialite/models.py:58:17` · call · `SpatialiteSpatialRefSys` — `models.CharField(max_length=256)`
503. `django/contrib/gis/db/backends/spatialite/models.py:60:20` · call · `SpatialiteSpatialRefSys` — `models.CharField(max_length=256)`
504. `django/contrib/gis/db/backends/spatialite/models.py:61:17` · call · `SpatialiteSpatialRefSys` — `models.CharField(max_length=2048)`
505. `django/contrib/gis/db/backends/spatialite/models.py:62:14` · call · `SpatialiteSpatialRefSys` — `models.CharField(max_length=2048)`
506. `django/contrib/gis/db/backends/spatialite/operations.py:40:19` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Equals")`
507. `django/contrib/gis/db/backends/spatialite/operations.py:41:21` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Disjoint")`
508. `django/contrib/gis/db/backends/spatialite/operations.py:42:20` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Touches")`
509. `django/contrib/gis/db/backends/spatialite/operations.py:43:20` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Crosses")`
510. `django/contrib/gis/db/backends/spatialite/operations.py:44:19` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Within")`
511. `django/contrib/gis/db/backends/spatialite/operations.py:45:21` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Overlaps")`
512. `django/contrib/gis/db/backends/spatialite/operations.py:46:21` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Contains")`
513. `django/contrib/gis/db/backends/spatialite/operations.py:47:23` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Intersects")`
514. `django/contrib/gis/db/backends/spatialite/operations.py:48:19` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Relate")`
515. `django/contrib/gis/db/backends/spatialite/operations.py:49:22` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="CoveredBy")`
516. `django/contrib/gis/db/backends/spatialite/operations.py:50:19` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Covers")`
517. `django/contrib/gis/db/backends/spatialite/operations.py:52:22` · call · `SpatiaLiteOperations` — `SpatialOperator(func="MbrWithin")`
518. `django/contrib/gis/db/backends/spatialite/operations.py:54:23` · call · `SpatiaLiteOperations` — `SpatialOperator(func="MbrContains")`
519. `django/contrib/gis/db/backends/spatialite/operations.py:56:23` · call · `SpatiaLiteOperations` — `SpatialOperator(func="MbrOverlaps")`
520. `django/contrib/gis/db/backends/spatialite/operations.py:58:20` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Equals")`
521. `django/contrib/gis/db/backends/spatialite/operations.py:59:18` · call · `SpatiaLiteOperations` — `SpatialiteNullCheckOperator(func="Equals")`
522. `django/contrib/gis/db/backends/spatialite/operations.py:61:20` · call · `SpatiaLiteOperations` — `SpatialOperator(func="PtDistWithin")`
523. `django/contrib/gis/db/backends/spatialite/schema.py:133:13` · call · `SpatialiteSchemaEditor.remove_field` — `self._remake_table(model, delete_field=field)`
524. `django/contrib/gis/db/models/aggregates.py:47:16` · call · `GeoAggregate.as_oracle` — `self.as_sql(compiler, connection, **extra_context)`
525. `django/contrib/gis/db/models/aggregates.py:46:20` · call · `GeoAggregate.as_oracle` — `clone.as_sql(compiler, connection, **extra_context)`
526. `django/contrib/gis/db/models/functions.py:117:16` · call · `GeomOutputGeoFunc.output_field` — `GeometryField(srid=self.geo_field.srid)`
527. `django/contrib/gis/db/models/functions.py:138:16` · call · `SQLiteDecimalToFloatMixin.as_sqlite` — `copy.as_sql(compiler, connection, **extra_context)`
528. `django/contrib/gis/db/models/functions.py:154:16` · call · `OracleToleranceMixin.as_oracle` — `clone.as_sql(compiler, connection, **extra_context)`
529. `django/contrib/gis/db/models/functions.py:177:16` · call · `Area.as_sqlite` — `self.as_sql(compiler, connection, **extra_context)`
530. `django/contrib/gis/db/models/functions.py:408:16` · call · `GeoHash.as_mysql` — `clone.as_sql(compiler, connection, **extra_context)`
531. `django/contrib/gis/db/models/functions.py:379:37` · call · `FromWKB.__init__` — `GeometryField(srid=srid)`
532. `django/contrib/gis/db/models/functions.py:575:37` · call · `Transform.__init__` — `GeometryField(srid=srid)`
533. `django/contrib/gis/db/models/functions.py:331:21` · call · `Distance.as_postgresql` — `GeometryField(srid=expr2.output_field.srid, geography=geography)`
534. `django/contrib/gis/db/models/functions.py:54:40` · call · `GeoFuncMixin.__init__` — `GeometryField(srid=geom.srid)`
535. `django/contrib/gis/db/models/lookups.py:363:25` · call · `DistanceLookupFromFunction.as_sql` — `connection.ops.distance_expr_for_lookup( self.lhs, self.rhs, spheroid=spheroid )`
536. `django/contrib/gis/db/models/lookups.py:35:13` · call · `GISLookup.process_rhs_params` — `self.process_band_indices(only_lhs=True)`
537. `django/contrib/gis/feeds.py:129:9` · call · `W3CGeoFeed.add_item_elements` — `self.add_georss_element(handler, item, w3c_geo=True)`
538. `django/contrib/gis/feeds.py:133:9` · call · `W3CGeoFeed.add_root_elements` — `self.add_georss_element(handler, self.feed, w3c_geo=True)`
539. `django/contrib/gis/feeds.py:69:21` · call · `GeoFeedMixin.add_georss_element` — `self.add_georss_point(handler, geom.coords, w3c_geo=w3c_geo)`
540. `django/contrib/gis/feeds.py:50:25` · call · `GeoFeedMixin.add_georss_element` — `self.add_georss_point(handler, geom, w3c_geo=w3c_geo)`
541. `django/contrib/gis/gdal/datasource.py:129:16` · call · `DataSource.name` — `force_str(name, self.encoding, strings_only=True)`
542. `django/contrib/gis/gdal/feature.py:74:16` · call · `Feature.layer_name` — `force_str(name, self.encoding, strings_only=True)`
543. `django/contrib/gis/gdal/field.py:70:16` · call · `Field.as_string` — `force_str(string, encoding=self._feat.encoding, strings_only=True)`
544. `django/contrib/gis/gdal/field.py:105:16` · call · `Field.name` — `force_str(name, encoding=self._feat.encoding, strings_only=True)`
545. `django/contrib/gis/gdal/geometries.py:223:9` · call · `OGRGeometry.coord_dim` — `warnings.warn(msg, RemovedInDjango60Warning, stacklevel=2)`
546. `django/contrib/gis/gdal/layer.py:109:16` · call · `Layer.name` — `force_str(name, self._ds.encoding, strings_only=True)`
547. `django/contrib/gis/gdal/prototypes/ds.py:33:16` · call · `(module)` — `void_output(lgdal.GDALAllRegister, [], errcheck=False)`
548. `django/contrib/gis/gdal/prototypes/ds.py:34:15` · call · `(module)` — `void_output(lgdal.GDALDestroyDriverManager, [], errcheck=False)`
549. `django/contrib/gis/gdal/prototypes/ds.py:36:22` · call · `(module)` — `voidptr_output( lgdal.GDALGetDriverByName, [c_char_p], errcheck=False )`
550. `django/contrib/gis/gdal/prototypes/ds.py:47:14` · call · `(module)` — `void_output(lgdal.GDALClose, [c_void_p], errcheck=False)`
551. `django/contrib/gis/gdal/prototypes/ds.py:63:17` · call · `(module)` — `void_output(lgdal.OGR_L_ResetReading, [c_void_p], errcheck=False)`
552. `django/contrib/gis/gdal/prototypes/ds.py:66:22` · call · `(module)` — `void_output( lgdal.OGR_L_SetSpatialFilter, [c_void_p, c_void_p], errcheck=False )`
553. `django/contrib/gis/gdal/prototypes/ds.py:69:27` · call · `(module)` — `void_output( lgdal.OGR_L_SetSpatialFilterRect, [c_void_p, c_double, c_double, c_double, c_double], errcheck=False, )`
554. `django/contrib/gis/gdal/prototypes/ds.py:84:19` · call · `(module)` — `void_output(lgdal.OGR_F_Destroy, [c_void_p], errcheck=False)`
555. `django/contrib/gis/gdal/prototypes/errcheck.py:92:12` · call · `check_geom_offset` — `ptr_byref(cargs, offset=offset)`
556. `django/contrib/gis/gdal/prototypes/errcheck.py:121:5` · call · `check_errcode` — `check_err(result, cpl=cpl)`
557. `django/contrib/gis/gdal/prototypes/errcheck.py:30:9` · call · `check_const_string` — `check_err(result, cpl=cpl)`
558. `django/contrib/gis/gdal/prototypes/generation.py:40:25` · call · `double_output` — `partial(check_arg_errcode, cpl=cpl)`
559. `django/contrib/gis/gdal/prototypes/generation.py:106:15` · call · `const_string_output._check_const` — `check_const_string(result, func, cargs, offset=offset, cpl=cpl)`
560. `django/contrib/gis/gdal/prototypes/generation.py:136:15` · call · `string_output._check_str` — `check_string(result, func, cargs, offset=offset, str_result=str_result)`
561. `django/contrib/gis/gdal/prototypes/generation.py:156:25` · call · `void_output` — `partial(check_errcode, cpl=cpl)`
562. `django/contrib/gis/gdal/prototypes/geom.py:43:11` · call · `(module)` — `string_output( lgdal.OGR_G_ExportToJson, [c_void_p], str_result=True, decoding="ascii" )`
563. `django/contrib/gis/gdal/prototypes/geom.py:46:10` · call · `(module)` — `string_output( lgdal.OGR_G_ExportToKML, [c_void_p, c_char_p], str_result=True, decoding="ascii" )`
564. `django/contrib/gis/gdal/prototypes/geom.py:85:10` · call · `(module)` — `void_output(lgdal.OGR_G_Set3D, [c_void_p, c_int], errcheck=False)`
565. `django/contrib/gis/gdal/prototypes/geom.py:87:16` · call · `(module)` — `void_output(lgdal.OGR_G_SetMeasured, [c_void_p, c_int], errcheck=False)`
566. `django/contrib/gis/gdal/prototypes/geom.py:101:16` · call · `(module)` — `void_output(lgdal.OGR_G_DestroyGeometry, [c_void_p], errcheck=False)`
567. `django/contrib/gis/gdal/prototypes/geom.py:104:10` · call · `(module)` — `void_output( lgdal.OGR_G_ExportToWkb, None, errcheck=True )`
568. `django/contrib/gis/gdal/prototypes/geom.py:107:14` · call · `(module)` — `void_output(lgdal.OGR_G_ExportToIsoWkb, None, errcheck=True)`
569. `django/contrib/gis/gdal/prototypes/geom.py:114:10` · call · `(module)` — `string_output( lgdal.OGR_G_ExportToGML, [c_void_p], str_result=True, decoding="ascii" )`
570. `django/contrib/gis/gdal/prototypes/geom.py:123:14` · call · `(module)` — `void_output( lgdal.OGR_G_AssignSpatialReference, [c_void_p, c_void_p], errcheck=False )`
571. `django/contrib/gis/gdal/prototypes/geom.py:133:17` · call · `(module)` — `void_output( lgdal.OGR_G_SetCoordinateDimension, [c_void_p, c_int], errcheck=False )`
572. `django/contrib/gis/gdal/prototypes/geom.py:141:17` · call · `(module)` — `const_string_output( lgdal.OGR_G_GetGeometryName, [c_void_p], decoding="ascii" )`
573. `django/contrib/gis/gdal/prototypes/geom.py:158:20` · call · `(module)` — `void_output(lgdal.OGR_G_CloseRings, [c_void_p], errcheck=False)`
574. `django/contrib/gis/gdal/prototypes/raster.py:25:15` · call · `(module)` — `partial(void_output, cpl=True)`
575. `django/contrib/gis/gdal/prototypes/raster.py:26:23` · call · `(module)` — `partial(const_string_output, cpl=True)`
576. `django/contrib/gis/gdal/prototypes/raster.py:27:17` · call · `(module)` — `partial(double_output, cpl=True)`
577. `django/contrib/gis/gdal/prototypes/srs.py:34:15` · call · `(module)` — `void_output(lgdal.OSRRelease, [c_void_p], errcheck=False)`
578. `django/contrib/gis/gdal/prototypes/srs.py:39:21` · call · `(module)` — `void_output( lgdal.OSRSetAxisMappingStrategy, [c_void_p, c_int], errcheck=False )`
579. `django/contrib/gis/gdal/prototypes/srs.py:91:17` · call · `(module)` — `const_string_output( lgdal.OSRGetAuthorityName, [c_void_p, c_char_p], decoding="ascii" )`
580. `django/contrib/gis/gdal/prototypes/srs.py:94:17` · call · `(module)` — `const_string_output( lgdal.OSRGetAuthorityCode, [c_void_p, c_char_p], decoding="ascii" )`
581. `django/contrib/gis/gdal/raster/band.py:107:13` · call · `GDALBand.statistics` — `func(*stats_args)`
582. `django/contrib/gis/gdal/raster/band.py:224:30` · call · `GDALBand.data` — `ctypes_array(*data)`
583. `django/contrib/gis/gdal/raster/source.py:437:18` · call · `GDALRaster.warp` — `GDALRaster(ds_input, write=True)`
584. `django/contrib/gis/gdal/raster/source.py:533:16` · call · `GDALRaster.transform` — `self.warp(data, resampling=resampling, max_error=max_error)`
585. `django/contrib/gis/gdal/raster/source.py:303:20` · call · `GDALRaster.srs` — `SpatialReference(wkt, srs_type="wkt")`
586. `django/contrib/gis/gdal/raster/source.py:185:25` · call · `GDALRaster.__init__` — `band.data(data=(band.nodata_value,), shape=(1, 1))`
587. `django/contrib/gis/gdal/srs.py:138:20` · call · `SpatialReference.__getitem__` — `self.attr_value(*target)`
588. `django/contrib/gis/gdal/srs.py:208:24` · call · `SpatialReference.srid` — `self.auth_code(target=None)`
589. `django/contrib/gis/geoip2.py:172:20` · call · `GeoIP2.city` — `self._query(query, require_city=True)`
590. `django/contrib/gis/geoip2.py:208:20` · call · `GeoIP2.country` — `self._query(query, require_city=False)`
591. `django/contrib/gis/geoip2.py:218:9` · call · `GeoIP2.coords` — `warnings.warn( "GeoIP2.coords() is deprecated. Use GeoIP2.lon_lat() instead.", RemovedInDjango60Warning, stacklevel=2, )`
592. `django/contrib/gis/geoip2.py:245:9` · call · `GeoIP2.open` — `warnings.warn( "GeoIP2.open() is deprecated. Use GeoIP2() instead.", RemovedInDjango60Warning, stacklevel=2, )`
593. `django/contrib/gis/geoip2.py:113:32` · call · `GeoIP2.__init__` — `geoip2.database.Reader(path, mode=cache)`
594. `django/contrib/gis/geos/factory.py:33:12` · call · `fromstr` — `GEOSGeometry(string, **kwargs)`
595. `django/contrib/gis/geos/geometry.py:525:16` · call · `GEOSGeometryBase._topology` — `GEOSGeometry(gptr, srid=self.srid)`
596. `django/contrib/gis/geos/geometry.py:511:20` · call · `GEOSGeometryBase.transform` — `GEOSGeometry(ptr, srid=g.srid)`
597. `django/contrib/gis/geos/libgeos.py:154:16` · call · `GEOSFuncFactory.__call__` — `self.func(*args)`
598. `django/contrib/gis/geos/prototypes/coordseq.py:73:12` · call · `(module)` — `CsOutput("GEOSCoordSeq_clone", argtypes=[CS_PTR])`
599. `django/contrib/gis/geos/prototypes/coordseq.py:74:13` · call · `(module)` — `CsOutput("GEOSCoordSeq_create", argtypes=[c_uint, c_uint])`
600. `django/contrib/gis/geos/prototypes/coordseq.py:75:10` · call · `(module)` — `CsOutput("GEOSGeom_getCoordSeq", argtypes=[GEOM_PTR])`
601. `django/contrib/gis/geos/prototypes/coordseq.py:78:18` · call · `(module)` — `CsOperation("GEOSCoordSeq_getOrdinate", ordinate=True, get=True)`
602. `django/contrib/gis/geos/prototypes/coordseq.py:79:18` · call · `(module)` — `CsOperation("GEOSCoordSeq_setOrdinate", ordinate=True)`
603. `django/contrib/gis/geos/prototypes/coordseq.py:82:11` · call · `(module)` — `CsOperation("GEOSCoordSeq_getX", get=True)`
604. `django/contrib/gis/geos/prototypes/coordseq.py:83:11` · call · `(module)` — `CsOperation("GEOSCoordSeq_getY", get=True)`
605. `django/contrib/gis/geos/prototypes/coordseq.py:84:11` · call · `(module)` — `CsOperation("GEOSCoordSeq_getZ", get=True)`
606. `django/contrib/gis/geos/prototypes/geom.py:52:18` · call · `(module)` — `GeomOutput("GEOSMakeValid", argtypes=[GEOM_PTR])`
607. `django/contrib/gis/geos/prototypes/geom.py:56:12` · call · `(module)` — `GEOSFuncFactory("GEOSGeom_getDimensions", argtypes=[GEOM_PTR], restype=c_int)`
608. `django/contrib/gis/geos/prototypes/geom.py:61:16` · call · `(module)` — `GeomOutput("GEOSGeom_createPoint", argtypes=[CS_PTR])`
609. `django/contrib/gis/geos/prototypes/geom.py:62:21` · call · `(module)` — `GeomOutput("GEOSGeom_createLineString", argtypes=[CS_PTR])`
610. `django/contrib/gis/geos/prototypes/geom.py:63:21` · call · `(module)` — `GeomOutput("GEOSGeom_createLinearRing", argtypes=[CS_PTR])`
611. `django/contrib/gis/geos/prototypes/geom.py:72:24` · call · `(module)` — `GeomOutput("GEOSGeom_createEmptyPolygon", argtypes=[])`
612. `django/contrib/gis/geos/prototypes/geom.py:79:15` · call · `(module)` — `GeomOutput("GEOSGetExteriorRing", argtypes=[GEOM_PTR])`
613. `django/contrib/gis/geos/prototypes/geom.py:80:15` · call · `(module)` — `GeomOutput("GEOSGetInteriorRingN", argtypes=[GEOM_PTR, c_int])`
614. `django/contrib/gis/geos/prototypes/geom.py:84:13` · call · `(module)` — `GeomOutput("GEOSGetGeometryN", argtypes=[GEOM_PTR, c_int])`
615. `django/contrib/gis/geos/prototypes/geom.py:87:14` · call · `(module)` — `GEOSFuncFactory("GEOSGeom_clone", argtypes=[GEOM_PTR], restype=GEOM_PTR)`
616. `django/contrib/gis/geos/prototypes/geom.py:90:16` · call · `(module)` — `GEOSFuncFactory("GEOSGeom_destroy", argtypes=[GEOM_PTR])`
617. `django/contrib/gis/geos/prototypes/geom.py:93:17` · call · `(module)` — `GEOSFuncFactory("GEOSGetSRID", argtypes=[GEOM_PTR], restype=c_int)`
618. `django/contrib/gis/geos/prototypes/geom.py:94:17` · call · `(module)` — `GEOSFuncFactory("GEOSSetSRID", argtypes=[GEOM_PTR, c_int])`
619. `django/contrib/gis/geos/prototypes/io.py:43:21` · call · `(module)` — `GEOSFuncFactory("GEOSWKTReader_create", restype=WKT_READ_PTR)`
620. `django/contrib/gis/geos/prototypes/io.py:44:22` · call · `(module)` — `GEOSFuncFactory("GEOSWKTReader_destroy", argtypes=[WKT_READ_PTR])`
621. `django/contrib/gis/geos/prototypes/io.py:46:19` · call · `(module)` — `GEOSFuncFactory( "GEOSWKTReader_read", argtypes=[WKT_READ_PTR, c_char_p], restype=GEOM_PTR, errcheck=check_geom, )`
622. `django/contrib/gis/geos/prototypes/io.py:53:21` · call · `(module)` — `GEOSFuncFactory("GEOSWKTWriter_create", restype=WKT_WRITE_PTR)`
623. `django/contrib/gis/geos/prototypes/io.py:54:22` · call · `(module)` — `GEOSFuncFactory("GEOSWKTWriter_destroy", argtypes=[WKT_WRITE_PTR])`
624. `django/contrib/gis/geos/prototypes/io.py:56:20` · call · `(module)` — `GEOSFuncFactory( "GEOSWKTWriter_write", argtypes=[WKT_WRITE_PTR, GEOM_PTR], restype=geos_char_p, errcheck=check_string, )`
625. `django/contrib/gis/geos/prototypes/io.py:63:25` · call · `(module)` — `GEOSFuncFactory( "GEOSWKTWriter_getOutputDimension", argtypes=[WKT_WRITE_PTR], restype=c_int )`
626. `django/contrib/gis/geos/prototypes/io.py:66:25` · call · `(module)` — `GEOSFuncFactory( "GEOSWKTWriter_setOutputDimension", argtypes=[WKT_WRITE_PTR, c_int] )`
627. `django/contrib/gis/geos/prototypes/io.py:70:23` · call · `(module)` — `GEOSFuncFactory( "GEOSWKTWriter_setTrim", argtypes=[WKT_WRITE_PTR, c_byte] )`
628. `django/contrib/gis/geos/prototypes/io.py:73:28` · call · `(module)` — `GEOSFuncFactory( "GEOSWKTWriter_setRoundingPrecision", argtypes=[WKT_WRITE_PTR, c_int] )`
629. `django/contrib/gis/geos/prototypes/io.py:78:21` · call · `(module)` — `GEOSFuncFactory("GEOSWKBReader_create", restype=WKB_READ_PTR)`
630. `django/contrib/gis/geos/prototypes/io.py:79:22` · call · `(module)` — `GEOSFuncFactory("GEOSWKBReader_destroy", argtypes=[WKB_READ_PTR])`
631. `django/contrib/gis/geos/prototypes/io.py:97:21` · call · `(module)` — `GEOSFuncFactory("GEOSWKBWriter_create", restype=WKB_WRITE_PTR)`
632. `django/contrib/gis/geos/prototypes/io.py:98:22` · call · `(module)` — `GEOSFuncFactory("GEOSWKBWriter_destroy", argtypes=[WKB_WRITE_PTR])`
633. `django/contrib/gis/geos/prototypes/io.py:126:31` · call · `(module)` — `WKBWriterGet( "GEOSWKBWriter_getIncludeSRID", restype=c_byte )`
634. `django/contrib/gis/geos/prototypes/io.py:129:31` · call · `(module)` — `WKBWriterSet( "GEOSWKBWriter_setIncludeSRID", argtypes=[WKB_WRITE_PTR, c_byte] )`
635. `django/contrib/gis/geos/prototypes/io.py:342:32` · call · `wkt_w` — `WKTWriter(dim=dim, trim=trim, precision=precision)`
636. `django/contrib/gis/geos/prototypes/io.py:357:32` · call · `wkb_w` — `WKBWriter(dim=dim)`
637. `django/contrib/gis/geos/prototypes/io.py:365:33` · call · `ewkb_w` — `WKBWriter(dim=dim)`
638. `django/contrib/gis/geos/prototypes/misc.py:33:22` · call · `(module)` — `GEOSFuncFactory( "GEOSisValidReason", restype=geos_char_p, errcheck=check_string, argtypes=[GEOM_PTR] )`
639. `django/contrib/gis/geos/prototypes/predicates.py:41:20` · call · `(module)` — `BinaryPredicate( "GEOSEqualsExact", argtypes=[GEOM_PTR, GEOM_PTR, c_double] )`
640. `django/contrib/gis/geos/prototypes/predicates.py:47:22` · call · `(module)` — `BinaryPredicate( "GEOSRelatePattern", argtypes=[GEOM_PTR, GEOM_PTR, c_char_p] )`
641. `django/contrib/gis/geos/prototypes/prepared.py:7:16` · call · `(module)` — `GEOSFuncFactory("GEOSPrepare", argtypes=[GEOM_PTR], restype=PREPGEOM_PTR)`
642. `django/contrib/gis/geos/prototypes/prepared.py:8:20` · call · `(module)` — `GEOSFuncFactory("GEOSPreparedGeom_destroy", argtypes=[PREPGEOM_PTR])`
643. `django/contrib/gis/geos/prototypes/threadsafe.py:47:16` · call · `GEOSFunc.__call__` — `self.cfunc(self.thread_context.handle.ptr, *args)`
644. `django/contrib/gis/geos/prototypes/topology.py:27:15` · call · `(module)` — `Topology("GEOSBuffer", argtypes=[GEOM_PTR, c_double, c_int])`
645. `django/contrib/gis/geos/prototypes/topology.py:28:24` · call · `(module)` — `Topology( "GEOSBufferWithStyle", argtypes=[GEOM_PTR, c_double, c_int, c_int, c_int, c_double] )`
646. `django/contrib/gis/geos/prototypes/topology.py:33:19` · call · `(module)` — `Topology("GEOSDifference", argtypes=[GEOM_PTR, GEOM_PTR])`
647. `django/contrib/gis/geos/prototypes/topology.py:35:21` · call · `(module)` — `Topology("GEOSIntersection", argtypes=[GEOM_PTR, GEOM_PTR])`
648. `django/contrib/gis/geos/prototypes/topology.py:38:25` · call · `(module)` — `Topology( "GEOSTopologyPreserveSimplify", argtypes=[GEOM_PTR, c_double] )`
649. `django/contrib/gis/geos/prototypes/topology.py:41:17` · call · `(module)` — `Topology("GEOSSimplify", argtypes=[GEOM_PTR, c_double])`
650. `django/contrib/gis/geos/prototypes/topology.py:42:22` · call · `(module)` — `Topology("GEOSSymDifference", argtypes=[GEOM_PTR, GEOM_PTR])`
651. `django/contrib/gis/geos/prototypes/topology.py:43:14` · call · `(module)` — `Topology("GEOSUnion", argtypes=[GEOM_PTR, GEOM_PTR])`
652. `django/contrib/gis/geos/prototypes/topology.py:45:20` · call · `(module)` — `GEOSFuncFactory( "GEOSUnaryUnion", argtypes=[GEOM_PTR], restype=GEOM_PTR )`
653. `django/contrib/gis/geos/prototypes/topology.py:50:15` · call · `(module)` — `GEOSFuncFactory( "GEOSRelate", argtypes=[GEOM_PTR, GEOM_PTR], restype=geos_char_p, errcheck=check_string, )`
654. `django/contrib/gis/geos/prototypes/topology.py:58:16` · call · `(module)` — `GEOSFuncFactory( "GEOSProject", argtypes=[GEOM_PTR, GEOM_PTR], restype=c_double, errcheck=check_minus_one, )`
655. `django/contrib/gis/geos/prototypes/topology.py:64:20` · call · `(module)` — `Topology("GEOSInterpolate", argtypes=[GEOM_PTR, c_double])`
656. `django/contrib/gis/geos/prototypes/topology.py:66:27` · call · `(module)` — `GEOSFuncFactory( "GEOSProjectNormalized", argtypes=[GEOM_PTR, GEOM_PTR], restype=c_double, errcheck=check_minus_one, )`
657. `django/contrib/gis/geos/prototypes/topology.py:72:31` · call · `(module)` — `Topology( "GEOSInterpolateNormalized", argtypes=[GEOM_PTR, c_double] )`
658. `django/contrib/gis/management/commands/ogrinspect.py:45:9` · call · `Command.add_arguments` — `parser.add_argument("data_source", help="Path to the data source.")`
659. `django/contrib/gis/management/commands/ogrinspect.py:46:9` · call · `Command.add_arguments` — `parser.add_argument("model_name", help="Name of the model to create.")`
660. `django/contrib/gis/management/commands/ogrinspect.py:47:9` · call · `Command.add_arguments` — `parser.add_argument( "--blank", action=ListOptionAction, default=False, help="Use a comma separated list of OGR field names to add " "the `blank=True` option to the field definition. Set to `true` " "to apply to all applicable fields.", )`
661. `django/contrib/gis/management/commands/ogrinspect.py:55:9` · call · `Command.add_arguments` — `parser.add_argument( "--decimal", action=ListOptionAction, default=False, help="Use a comma separated list of OGR float fields to " "generate `DecimalField` instead of the default " "`FloatField`. Set to `true` to apply to all OGR float fields.", )`
662. `django/contrib/gis/management/commands/ogrinspect.py:63:9` · call · `Command.add_arguments` — `parser.add_argument( "--geom-name", default="geom", help="Specifies the model name for the Geometry Field (defaults to `geom`)", )`
663. `django/contrib/gis/management/commands/ogrinspect.py:68:9` · call · `Command.add_arguments` — `parser.add_argument( "--layer", dest="layer_key", action=LayerOptionAction, default=0, help="The key for specifying which layer in the OGR data " "source to use. Defaults to 0 (the first layer). May be " "an integer or a string identifier for the layer.", )`
664. `django/contrib/gis/management/commands/ogrinspect.py:77:9` · call · `Command.add_arguments` — `parser.add_argument( "--multi-geom", action="store_true", help="Treat the geometry in the data source as a geometry collection.", )`
665. `django/contrib/gis/management/commands/ogrinspect.py:82:9` · call · `Command.add_arguments` — `parser.add_argument( "--name-field", help="Specifies a field name to return for the __str__() method.", )`
666. `django/contrib/gis/management/commands/ogrinspect.py:86:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-imports", action="store_false", dest="imports", help="Do not include `from django.contrib.gis.db import models` statement.", )`
667. `django/contrib/gis/management/commands/ogrinspect.py:92:9` · call · `Command.add_arguments` — `parser.add_argument( "--null", action=ListOptionAction, default=False, help="Use a comma separated list of OGR field names to add " "the `null=True` option to the field definition. Set to `true` " "to apply to all applicable fields.", )`
668. `django/contrib/gis/management/commands/ogrinspect.py:100:9` · call · `Command.add_arguments` — `parser.add_argument( "--srid", help="The SRID to use for the Geometry Field. If it can be " "determined, the SRID of the data source is used.", )`
669. `django/contrib/gis/management/commands/ogrinspect.py:105:9` · call · `Command.add_arguments` — `parser.add_argument( "--mapping", action="store_true", help="Generate mapping dictionary for use with `LayerMapping`.", )`
670. `django/contrib/gis/management/commands/ogrinspect.py:140:28` · call · `Command.handle` — `mapping(ds, **kwargs)`
671. `django/contrib/gis/management/commands/ogrinspect.py:130:30` · call · `Command.handle` — `_ogrinspect(ds, model_name, **ogr_options)`
672. `django/contrib/gis/shortcuts.py:27:9` · call · `render_to_kml` — `loader.render_to_string(*args, **kwargs)`
673. `django/contrib/gis/shortcuts.py:38:22` · call · `render_to_kmz` — `loader.render_to_string(*args, **kwargs)`
674. `django/contrib/gis/sitemaps/kml.py:58:16` · call · `KMLSitemap.get_urls` — `Sitemap.get_urls(self, page=page, site=site, protocol=protocol)`
675. `django/contrib/gis/sitemaps/views.py:65:12` · call · `kmz` — `kml(request, label, model, field_name, compress=True, using=using)`
676. `django/contrib/gis/utils/layermapping.py:118:23` · call · `LayerMapping.__init__` — `DataSource(data, encoding=encoding)`
677. `django/contrib/gis/utils/layermapping.py:661:29` · call · `LayerMapping.save._save` — `self.model(**kwargs)`
678. `django/contrib/gis/utils/layermapping.py:665:25` · call · `LayerMapping.save._save` — `m.save(using=self.using)`
679. `django/contrib/gis/utils/layermapping.py:659:33` · call · `LayerMapping.save._save` — `self.model(**kwargs)`
680. `django/contrib/gis/utils/ogrinspect.py:127:22` · call · `ogrinspect` — `_ogrinspect(*args, **kwargs)`
681. `django/contrib/humanize/templatetags/humanize.py:23:2` · call · `ordinal` — `register.filter(is_safe=True)`
682. `django/contrib/humanize/templatetags/humanize.py:66:2` · call · `intcomma` — `register.filter(is_safe=True)`
683. `django/contrib/humanize/templatetags/humanize.py:123:2` · call · `intword` — `register.filter(is_safe=False)`
684. `django/contrib/humanize/templatetags/humanize.py:150:2` · call · `apnumber` — `register.filter(is_safe=True)`
685. `django/contrib/humanize/templatetags/humanize.py:177:2` · call · `naturalday` — `register.filter(expects_localtime=True)`
686. `django/contrib/humanize/templatetags/humanize.py:79:20` · call · `intcomma` — `number_format(value, use_l10n=True, force_grouping=True)`
687. `django/contrib/humanize/templatetags/humanize.py:305:30` · call · `NaturalTimeFormatter.string_for` — `defaultfilters.timesince( value, now, time_strings=cls.past_substrings )`
688. `django/contrib/humanize/templatetags/humanize.py:323:30` · call · `NaturalTimeFormatter.string_for` — `defaultfilters.timeuntil( value, now, time_strings=cls.future_substrings )`
689. `django/contrib/messages/api.py:77:5` · call · `debug` — `add_message( request, constants.DEBUG, message, extra_tags=extra_tags, fail_silently=fail_silently, )`
690. `django/contrib/messages/api.py:88:5` · call · `info` — `add_message( request, constants.INFO, message, extra_tags=extra_tags, fail_silently=fail_silently, )`
691. `django/contrib/messages/api.py:99:5` · call · `success` — `add_message( request, constants.SUCCESS, message, extra_tags=extra_tags, fail_silently=fail_silently, )`
692. `django/contrib/messages/api.py:110:5` · call · `warning` — `add_message( request, constants.WARNING, message, extra_tags=extra_tags, fail_silently=fail_silently, )`
693. `django/contrib/messages/api.py:121:5` · call · `error` — `add_message( request, constants.ERROR, message, extra_tags=extra_tags, fail_silently=fail_silently, )`
694. `django/contrib/messages/storage/base.py:157:19` · call · `BaseStorage.add` — `Message(level, message, extra_tags=extra_tags)`
695. `django/contrib/messages/storage/cookie.py:92:23` · call · `CookieStorage.__init__` — `signing.get_cookie_signer(salt=self.key_salt)`
696. `django/contrib/messages/storage/cookie.py:196:16` · call · `CookieStorage._encode` — `self._encode_parts(serialized_messages, encode_empty=encode_empty)`
697. `django/contrib/messages/storage/cookie.py:53:13` · call · `MessagePartSerializer.dumps` — `json.dumps( o, separators=(",", ":"), cls=MessageEncoder, )`
698. `django/contrib/messages/storage/cookie.py:124:13` · call · `CookieStorage._update_cookie` — `response.delete_cookie( self.cookie_name, domain=settings.SESSION_COOKIE_DOMAIN, samesite=settings.SESSION_COOKIE_SAMESITE, )`
699. `django/contrib/messages/storage/cookie.py:184:20` · call · `CookieStorage._encode_parts` — `self.signer.sign_object( messages, serializer=MessagePartGatherSerializer, compress=True )`
700. `django/contrib/messages/storage/cookie.py:208:20` · call · `CookieStorage._decode` — `self.signer.unsign_object(data, serializer=MessageSerializer)`
701. `django/contrib/messages/storage/fallback.py:17:13` · call · `FallbackStorage.__init__` — `storage_class(*args, **kwargs)`
702. `django/contrib/messages/storage/fallback.py:50:28` · call · `FallbackStorage._store` — `storage._store(messages, response, remove_oldest=False)`
703. `django/contrib/messages/storage/session.py:51:20` · call · `SessionStorage.deserialize_messages` — `json.loads(data, cls=MessageDecoder)`
704. `django/contrib/postgres/aggregates/mixins.py:14:13` · call · `OrderableAggMixin.__init__` — `warnings.warn( "The ordering argument is deprecated. Use order_by instead.", category=RemovedInDjango61Warning, stacklevel=2, )`
705. `django/contrib/postgres/aggregates/mixins.py:25:29` · call · `OrderableAggMixin.__init__` — `OrderByList(*order_by)`
706. `django/contrib/postgres/apps.py:59:21` · call · `PostgresConfig.ready` — `connections.all(initialized_only=True)`
707. `django/contrib/postgres/constraints.py:95:17` · call · `ExclusionConstraint.constraint_sql` — `Query(model, alias_cols=False)`
708. `django/contrib/postgres/constraints.py:96:20` · call · `ExclusionConstraint.constraint_sql` — `query.get_compiler(connection=schema_editor.connection)`
709. `django/contrib/postgres/constraints.py:181:27` · call · `ExclusionConstraint.validate` — `instance._get_field_expression_map( meta=model._meta, exclude=exclude )`
710. `django/contrib/postgres/constraints.py:199:20` · call · `ExclusionConstraint.validate` — `queryset.filter(*lookups)`
711. `django/contrib/postgres/constraints.py:74:26` · call · `ExclusionConstraint._get_expressions` — `ExclusionConstraintExpression(expression, operator=operator)`
712. `django/contrib/postgres/constraints.py:196:22` · call · `ExclusionConstraint.validate` — `PostgresOperatorLookup(lhs=expression, rhs=rhs_expression)`
713. `django/contrib/postgres/constraints.py:202:24` · call · `ExclusionConstraint.validate` — `queryset.exclude(pk=model_class_pk)`
714. `django/contrib/postgres/constraints.py:77:16` · call · `ExclusionConstraint._get_expressions` — `ExpressionList(*expressions)`
715. `django/contrib/postgres/fields/array.py:171:16` · call · `ArrayField.value_to_string` — `json.dumps(values, ensure_ascii=False)`
716. `django/contrib/postgres/fields/array.py:348:16` · call · `IndexTransformFactory.__call__` — `IndexTransform(self.index, self.base_field, *args, **kwargs)`
717. `django/contrib/postgres/fields/array.py:372:16` · call · `SliceTransformFactory.__call__` — `SliceTransform(self.start, self.end, *args, **kwargs)`
718. `django/contrib/postgres/fields/array.py:254:19` · call · `ArrayRHSMixin.__init__` — `Func( *expressions, function="ARRAY", template="%(function)s[%(expressions)s]", )`
719. `django/contrib/postgres/fields/array.py:63:17` · call · `ArrayField.check` — `checks.Error( "Base field for array cannot be a related field.", obj=self, id="postgres.E002", )`
720. `django/contrib/postgres/fields/array.py:128:17` · call · `ArrayField.get_db_prep_value` — `self.base_field.get_db_prep_value(i, connection, prepared=False)`
721. `django/contrib/postgres/fields/hstore.py:98:16` · call · `KeyTransformFactory.__call__` — `KeyTransform(self.key_name, *args, **kwargs)`
722. `django/contrib/postgres/fields/ranges.py:105:21` · call · `RangeField.to_python` — `self.range_type(**vals)`
723. `django/contrib/postgres/forms/array.py:192:18` · call · `SplitArrayField.__init__` — `SplitArrayWidget(widget=base_field.widget, size=size)`
724. `django/contrib/postgres/forms/hstore.py:23:20` · call · `HStoreField.prepare_value` — `json.dumps(value, ensure_ascii=False)`
725. `django/contrib/postgres/forms/ranges.py:88:27` · call · `BaseRangeField.compress` — `self.range_type(lower, upper, **self.range_kwargs)`
726. `django/contrib/postgres/forms/ranges.py:54:17` · call · `BaseRangeField.__init__` — `self.base_field(required=False)`
727. `django/contrib/postgres/forms/ranges.py:55:17` · call · `BaseRangeField.__init__` — `self.base_field(required=False)`
728. `django/contrib/postgres/lookups.py:61:24` · call · `SearchLookup.process_lhs` — `SearchVector(self.lhs, config=config)`
729. `django/contrib/postgres/operations.py:137:13` · call · `AddIndexConcurrently.database_forwards` — `schema_editor.add_index(model, self.index, concurrently=True)`
730. `django/contrib/postgres/operations.py:143:13` · call · `AddIndexConcurrently.database_backwards` — `schema_editor.remove_index(model, self.index, concurrently=True)`
731. `django/contrib/postgres/operations.py:161:13` · call · `RemoveIndexConcurrently.database_forwards` — `schema_editor.remove_index(model, index, concurrently=True)`
732. `django/contrib/postgres/operations.py:169:13` · call · `RemoveIndexConcurrently.database_backwards` — `schema_editor.add_index(model, index, concurrently=True)`
733. `django/contrib/postgres/search.py:21:24` · call · `SearchVectorExact.process_rhs` — `SearchQuery(self.rhs, config=config)`
734. `django/contrib/postgres/signals.py:68:13` · call · `register_type_handlers` — `register_hstore( connection.connection, globally=True, oid=oids, array_oid=array_oids )`
735. `django/contrib/redirects/middleware.py:33:17` · call · `RedirectFallbackMiddleware.process_response` — `Redirect.objects.get(site=current_site, old_path=full_path)`
736. `django/contrib/redirects/middleware.py:40:30` · call · `RedirectFallbackMiddleware.process_response` — `request.get_full_path(force_append_slash=True)`
737. `django/contrib/redirects/migrations/0001_initial.py:15:21` · call · `Migration` — `models.AutoField( verbose_name="ID", serialize=False, auto_created=True, primary_key=True, )`
738. `django/contrib/redirects/migrations/0001_initial.py:24:21` · call · `Migration` — `models.ForeignKey( to="sites.Site", on_delete=models.CASCADE, verbose_name="site", )`
739. `django/contrib/redirects/migrations/0001_initial.py:32:21` · call · `Migration` — `models.CharField( help_text=( "This should be an absolute path, excluding the domain " "name. Example: “/events/search/”." ), max_length=200, verbose_name="redirect from", db_index=True, )`
740. `django/contrib/redirects/migrations/0001_initial.py:44:21` · call · `Migration` — `models.CharField( help_text=( "This can be either an absolute path (as above) or a full " "URL starting with “http://”." ), max_length=200, verbose_name="redirect to", blank=True, )`
741. `django/contrib/redirects/migrations/0002_alter_redirect_new_path_help_text.py:13:19` · call · `Migration` — `models.CharField( blank=True, help_text=( "This can be either an absolute path (as above) or a full " "URL starting with a scheme such as “https://”." ), max_length=200, verbose_name="redirect to", )`
742. `django/contrib/sessions/backends/base.py:82:16` · call · `SessionBase.pop` — `self._session.pop(key, *args)`
743. `django/contrib/sessions/backends/base.py:124:16` · call · `SessionBase.encode` — `signing.dumps( session_dict, salt=self.key_salt, serializer=self.serializer, compress=True, )`
744. `django/contrib/sessions/backends/base.py:133:20` · call · `SessionBase.decode` — `signing.loads( session_data, salt=self.key_salt, serializer=self.serializer )`
745. `django/contrib/sessions/backends/base.py:335:31` · call · `SessionBase.get_expiry_date` — `timedelta(seconds=expiry)`
746. `django/contrib/sessions/backends/base.py:352:31` · call · `SessionBase.aget_expiry_date` — `timedelta(seconds=expiry)`
747. `django/contrib/sessions/backends/cache.py:92:13` · call · `SessionStore.save` — `self._get_session(no_load=must_create)`
748. `django/contrib/sessions/backends/cache.py:57:17` · call · `SessionStore.create` — `self.save(must_create=True)`
749. `django/contrib/sessions/backends/cache.py:71:23` · call · `SessionStore.acreate` — `self.asave(must_create=True)`
750. `django/contrib/sessions/backends/cache.py:109:19` · call · `SessionStore.asave` — `self._aget_session(no_load=must_create)`
751. `django/contrib/sessions/backends/cached_db.py:47:43` · call · `SessionStore.load` — `self.get_expiry_age(expiry=s.expire_date)`
752. `django/contrib/sessions/backends/cached_db.py:68:27` · call · `SessionStore.aload` — `self.aget_expiry_age(expiry=s.expire_date)`
753. `django/contrib/sessions/backends/db.py:122:16` · call · `SessionStore.save` — `self._get_session(no_load=must_create)`
754. `django/contrib/sessions/backends/db.py:124:17` · call · `SessionStore.save` — `router.db_for_write(self.model, instance=obj)`
755. `django/contrib/sessions/backends/db.py:145:17` · call · `SessionStore.asave` — `router.db_for_write(self.model, instance=obj)`
756. `django/contrib/sessions/backends/db.py:143:22` · call · `SessionStore.asave` — `self._aget_session(no_load=must_create)`
757. `django/contrib/sessions/backends/db.py:63:16` · call · `SessionStore.exists` — `self.model.objects.filter(session_key=session_key)`
758. `django/contrib/sessions/backends/db.py:74:17` · call · `SessionStore.create` — `self.save(must_create=True)`
759. `django/contrib/sessions/backends/db.py:126:18` · call · `SessionStore.save` — `transaction.atomic(using=using)`
760. `django/contrib/sessions/backends/db.py:185:25` · call · `SessionStore.adelete` — `self.model.objects.aget(session_key=session_key)`
761. `django/contrib/sessions/backends/db.py:66:22` · call · `SessionStore.aexists` — `self.model.objects.filter(session_key=session_key)`
762. `django/contrib/sessions/backends/db.py:87:23` · call · `SessionStore.acreate` — `self.asave(must_create=True)`
763. `django/contrib/sessions/backends/db.py:152:22` · call · `SessionStore.asave.sync_transaction` — `transaction.atomic(using=using)`
764. `django/contrib/sessions/backends/db.py:175:13` · call · `SessionStore.delete` — `self.model.objects.get(session_key=session_key)`
765. `django/contrib/sessions/backends/file.py:68:16` · call · `SessionStore._last_modification` — `datetime.datetime.fromtimestamp(modification, tz=tz)`
766. `django/contrib/sessions/backends/file.py:128:24` · call · `SessionStore.save` — `self._get_session(no_load=must_create)`
767. `django/contrib/sessions/backends/file.py:187:16` · call · `SessionStore.asave` — `self.save(must_create=must_create)`
768. `django/contrib/sessions/backends/file.py:206:16` · call · `SessionStore.adelete` — `self.delete(session_key=session_key)`
769. `django/contrib/sessions/backends/file.py:114:17` · call · `SessionStore.create` — `self.save(must_create=True)`
770. `django/contrib/sessions/backends/signed_cookies.py:49:16` · call · `SessionStore.asave` — `self.save(must_create=must_create)`
771. `django/contrib/sessions/backends/signed_cookies.py:60:16` · call · `SessionStore.aexists` — `self.exists(session_key=session_key)`
772. `django/contrib/sessions/backends/signed_cookies.py:73:16` · call · `SessionStore.adelete` — `self.delete(session_key=session_key)`
773. `django/contrib/sessions/backends/signed_cookies.py:90:16` · call · `SessionStore._get_session_key` — `signing.dumps( self._session, compress=True, salt="django.contrib.sessions.backends.signed_cookies", serializer=self.serializer, )`
774. `django/contrib/sessions/middleware.py:37:13` · call · `SessionMiddleware.process_response` — `response.delete_cookie( settings.SESSION_COOKIE_NAME, path=settings.SESSION_COOKIE_PATH, domain=settings.SESSION_COOKIE_DOMAIN, samesite=settings.SESSION_COOKIE_SAMESITE, )`
775. `django/contrib/sessions/migrations/0001_initial.py:14:21` · call · `Migration` — `models.CharField( max_length=40, serialize=False, verbose_name="session key", primary_key=True, )`
776. `django/contrib/sessions/migrations/0001_initial.py:21:34` · call · `Migration` — `models.TextField(verbose_name="session data")`
777. `django/contrib/sessions/migrations/0001_initial.py:24:21` · call · `Migration` — `models.DateTimeField(verbose_name="expire date", db_index=True)`
778. `django/contrib/sitemaps/views.py:82:12` · call · `index` — `TemplateResponse( request, template_name, {"sitemaps": sites}, content_type=content_type, headers=headers, )`
779. `django/contrib/sitemaps/views.py:134:12` · call · `sitemap` — `TemplateResponse( request, template_name, {"urlset": urls}, content_type=content_type, headers=headers, )`
780. `django/contrib/sitemaps/views.py:23:20` · call · `x_robots_tag.inner` — `func(request, *args, **kwargs)`
781. `django/contrib/sitemaps/views.py:62:23` · call · `index` — `reverse(sitemap_url_name, kwargs={"section": section})`
782. `django/contrib/sitemaps/views.py:117:25` · call · `sitemap` — `site.get_urls(page=page, site=req_site, protocol=req_protocol)`
783. `django/contrib/sites/apps.py:16:9` · call · `SitesConfig.ready` — `post_migrate.connect(create_default_site, sender=self)`
784. `django/contrib/sites/checks.py:12:13` · call · `check_site_id` — `Error("The SITE_ID setting must be an integer", id="sites.E101")`
785. `django/contrib/sites/migrations/0001_initial.py:15:21` · call · `Migration` — `models.AutoField( verbose_name="ID", serialize=False, auto_created=True, primary_key=True, )`
786. `django/contrib/sites/migrations/0001_initial.py:24:21` · call · `Migration` — `models.CharField( max_length=100, verbose_name="domain name", validators=[_simple_domain_name_validator], )`
787. `django/contrib/sites/migrations/0001_initial.py:30:26` · call · `Migration` — `models.CharField(max_length=50, verbose_name="display name")`
788. `django/contrib/sites/migrations/0002_alter_domain_unique.py:14:19` · call · `Migration` — `models.CharField( max_length=100, unique=True, validators=[django.contrib.sites.models._simple_domain_name_validator], verbose_name="domain name", )`
789. `django/contrib/sites/models.py:119:1` · call · `(module)` — `pre_save.connect(clear_site_cache, sender=Site)`
790. `django/contrib/sites/models.py:120:1` · call · `(module)` — `pre_delete.connect(clear_site_cache, sender=Site)`
791. `django/contrib/sites/models.py:76:16` · call · `SiteManager.get_by_natural_key` — `self.get(domain=domain)`
792. `django/contrib/sites/models.py:30:20` · call · `SiteManager._get_site_by_id` — `self.get(pk=site_id)`
793. `django/contrib/sites/models.py:39:36` · call · `SiteManager._get_site_by_request` — `self.get(domain__iexact=host)`
794. `django/contrib/sites/models.py:45:38` · call · `SiteManager._get_site_by_request` — `self.get(domain__iexact=domain)`
795. `django/contrib/staticfiles/finders.py:29:9` · call · `_check_deprecated_find_param` — `warnings.warn(msg, RemovedInDjango61Warning, stacklevel=stacklevel)`
796. `django/contrib/staticfiles/finders.py:350:20` · call · `find` — `_check_deprecated_find_param(find_all=find_all, **kwargs)`
797. `django/contrib/staticfiles/finders.py:354:18` · call · `find` — `finder.find(path, find_all=find_all)`
798. `django/contrib/staticfiles/finders.py:105:34` · call · `FileSystemFinder.__init__` — `FileSystemStorage(location=root)`
799. `django/contrib/staticfiles/finders.py:160:24` · call · `FileSystemFinder.find` — `self._check_deprecated_find_param(find_all=find_all, **kwargs)`
800. `django/contrib/staticfiles/finders.py:243:24` · call · `AppDirectoriesFinder.find` — `self._check_deprecated_find_param(find_all=find_all, **kwargs)`
801. `django/contrib/staticfiles/finders.py:298:24` · call · `BaseStorageFinder.find` — `self._check_deprecated_find_param(find_all=find_all, **kwargs)`
802. `django/contrib/staticfiles/finders.py:114:17` · call · `FileSystemFinder.check` — `Error( "The STATICFILES_DIRS setting is not a tuple or list.", hint="Perhaps you forgot a trailing comma?", id="staticfiles.E001", )`
803. `django/contrib/staticfiles/finders.py:136:21` · call · `FileSystemFinder.check` — `Error( "The STATICFILES_DIRS setting should not contain the " "STATIC_ROOT setting.", id="staticfiles.E002", )`
804. `django/contrib/staticfiles/handlers.py:60:26` · call · `StaticFilesHandlerMixin.get_response_async` — `sync_to_async(self.serve, thread_sensitive=False)`
805. `django/contrib/staticfiles/handlers.py:62:26` · call · `StaticFilesHandlerMixin.get_response_async` — `sync_to_async(response_for_exception, thread_sensitive=False)`
806. `django/contrib/staticfiles/management/commands/collectstatic.py:40:9` · call · `Command.add_arguments` — `parser.add_argument( "--noinput", "--no-input", action="store_false", dest="interactive", help="Do NOT prompt the user for input of any kind.", )`
807. `django/contrib/staticfiles/management/commands/collectstatic.py:47:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-post-process", action="store_false", dest="post_process", help="Do NOT post process collected files.", )`
808. `django/contrib/staticfiles/management/commands/collectstatic.py:53:9` · call · `Command.add_arguments` — `parser.add_argument( "-i", "--ignore", action="append", default=[], dest="ignore_patterns", metavar="PATTERN", help="Ignore files or directories matching this glob-style " "pattern. Use multiple times to ignore more.", )`
809. `django/contrib/staticfiles/management/commands/collectstatic.py:63:9` · call · `Command.add_arguments` — `parser.add_argument( "-n", "--dry-run", action="store_true", help="Do everything except modify the filesystem.", )`
810. `django/contrib/staticfiles/management/commands/collectstatic.py:69:9` · call · `Command.add_arguments` — `parser.add_argument( "-c", "--clear", action="store_true", help="Clear the existing files using the storage " "before trying to copy or link the original file.", )`
811. `django/contrib/staticfiles/management/commands/collectstatic.py:76:9` · call · `Command.add_arguments` — `parser.add_argument( "-l", "--link", action="store_true", help="Create a symbolic link to each file instead of copying.", )`
812. `django/contrib/staticfiles/management/commands/collectstatic.py:82:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-default-ignore", action="store_false", dest="use_default_ignore_patterns", help=( "Don't ignore the common private glob-style patterns (defaults to " "'CVS', '.*' and '*~')." ), )`
813. `django/contrib/staticfiles/management/commands/collectstatic.py:171:9` · call · `Command.handle` — `self.set_options(**options)`
814. `django/contrib/staticfiles/management/commands/collectstatic.py:147:25` · call · `Command.collect` — `self.storage.post_process(found_files, dry_run=self.dry_run)`
815. `django/contrib/staticfiles/management/commands/collectstatic.py:309:42` · call · `Command.delete_file` — `target_last_modified.replace( microsecond=0 )`
816. `django/contrib/staticfiles/management/commands/collectstatic.py:311:26` · call · `Command.delete_file` — `source_last_modified.replace(microsecond=0)`
817. `django/contrib/staticfiles/management/commands/findstatic.py:13:9` · call · `Command.add_arguments` — `parser.add_argument( "--first", action="store_false", dest="all", help="Only return the first match for each static file.", )`
818. `django/contrib/staticfiles/management/commands/runserver.py:13:9` · call · `Command.add_arguments` — `parser.add_argument( "--nostatic", action="store_false", dest="use_static_handler", help="Tells Django to NOT automatically serve static files at STATIC_URL.", )`
819. `django/contrib/staticfiles/management/commands/runserver.py:19:9` · call · `Command.add_arguments` — `parser.add_argument( "--insecure", action="store_true", dest="insecure_serving", help="Allows serving static files even if DEBUG is False.", )`
820. `django/contrib/staticfiles/storage.py:130:18` · call · `HashedFilesMixin.file_hash` — `md5(usedforsecurity=False)`
821. `django/contrib/staticfiles/storage.py:183:31` · call · `HashedFilesMixin._url` — `hashed_name_func(*args)`
822. `django/contrib/staticfiles/storage.py:440:17` · call · `HashedFilesMixin.stored_name` — `self.hashed_name(name, content=None, filename=intermediate_name)`
823. `django/contrib/staticfiles/urls.py:14:12` · call · `staticfiles_urlpatterns` — `static(prefix, view=serve)`
824. `django/contrib/staticfiles/views.py:40:12` · call · `serve` — `static.serve(request, path, document_root=document_root, **kwargs)`
825. `django/contrib/syndication/views.py:41:20` · call · `Feed.__call__` — `HttpResponse(content_type=feedgen.content_type)`
826. `django/contrib/syndication/views.py:37:19` · call · `Feed.__call__` — `self.get_object(request, *args, **kwargs)`
827. `django/contrib/syndication/views.py:182:23` · call · `Feed.get_feed` — `self.get_context_data( item=item, site=current_site, obj=obj, request=request )`
828. `django/core/asgi.py:12:5` · call · `get_asgi_application` — `django.setup(set_prefix=False)`
829. `django/core/cache/backends/base.py:123:15` · call · `BaseCache.make_and_validate_key` — `self.make_key(key, version=version)`
830. `django/core/cache/backends/base.py:227:15` · call · `BaseCache.get_or_set` — `self.get(key, self._missing_key, version=version)`
831. `django/core/cache/backends/base.py:268:17` · call · `BaseCache.incr` — `self.get(key, self._missing_key, version=version)`
832. `django/core/cache/backends/base.py:272:9` · call · `BaseCache.incr` — `self.set(key, new_value, version=version)`
833. `django/core/cache/backends/base.py:354:17` · call · `BaseCache.incr_version` — `self.get(key, self._missing_key, version=version)`
834. `django/core/cache/backends/base.py:359:9` · call · `BaseCache.incr_version` — `self.delete(key, version=version)`
835. `django/core/cache/backends/base.py:204:19` · call · `BaseCache.get_many` — `self.get(k, self._missing_key, version=version)`
836. `django/core/cache/backends/base.py:231:13` · call · `BaseCache.get_or_set` — `self.add(key, default, timeout=timeout, version=version)`
837. `django/core/cache/backends/base.py:234:20` · call · `BaseCache.get_or_set` — `self.get(key, default, version=version)`
838. `django/core/cache/backends/base.py:239:21` · call · `BaseCache.aget_or_set` — `self.aget(key, self._missing_key, version=version)`
839. `django/core/cache/backends/base.py:254:13` · call · `BaseCache.has_key` — `self.get(key, self._missing_key, version=version)`
840. `django/core/cache/backends/base.py:277:23` · call · `BaseCache.aincr` — `self.aget(key, self._missing_key, version=version)`
841. `django/core/cache/backends/base.py:281:15` · call · `BaseCache.aincr` — `self.aset(key, new_value, version=version)`
842. `django/core/cache/backends/base.py:316:13` · call · `BaseCache.set_many` — `self.set(key, value, timeout=timeout, version=version)`
843. `django/core/cache/backends/base.py:331:13` · call · `BaseCache.delete_many` — `self.delete(key, version=version)`
844. `django/core/cache/backends/base.py:367:23` · call · `BaseCache.aincr_version` — `self.aget(key, self._missing_key, version=version)`
845. `django/core/cache/backends/base.py:372:15` · call · `BaseCache.aincr_version` — `self.adelete(key, version=version)`
846. `django/core/cache/backends/base.py:140:22` · call · `BaseCache.aadd` — `sync_to_async(self.add, thread_sensitive=True)`
847. `django/core/cache/backends/base.py:152:22` · call · `BaseCache.aget` — `sync_to_async(self.get, thread_sensitive=True)`
848. `django/core/cache/backends/base.py:164:22` · call · `BaseCache.aset` — `sync_to_async(self.set, thread_sensitive=True)`
849. `django/core/cache/backends/base.py:178:22` · call · `BaseCache.atouch` — `sync_to_async(self.touch, thread_sensitive=True)`
850. `django/core/cache/backends/base.py:192:22` · call · `BaseCache.adelete` — `sync_to_async(self.delete, thread_sensitive=True)`
851. `django/core/cache/backends/base.py:213:25` · call · `BaseCache.aget_many` — `self.aget(k, self._missing_key, version=version)`
852. `django/core/cache/backends/base.py:243:19` · call · `BaseCache.aget_or_set` — `self.aadd(key, default, timeout=timeout, version=version)`
853. `django/core/cache/backends/base.py:246:26` · call · `BaseCache.aget_or_set` — `self.aget(key, default, version=version)`
854. `django/core/cache/backends/base.py:259:19` · call · `BaseCache.ahas_key` — `self.aget(key, self._missing_key, version=version)`
855. `django/core/cache/backends/base.py:321:19` · call · `BaseCache.aset_many` — `self.aset(key, value, timeout=timeout, version=version)`
856. `django/core/cache/backends/base.py:335:19` · call · `BaseCache.adelete_many` — `self.adelete(key, version=version)`
857. `django/core/cache/backends/base.py:344:22` · call · `BaseCache.aclear` — `sync_to_async(self.clear, thread_sensitive=True)`
858. `django/core/cache/backends/db.py:102:15` · call · `DatabaseCache.set` — `self.make_and_validate_key(key, version=version)`
859. `django/core/cache/backends/db.py:106:15` · call · `DatabaseCache.add` — `self.make_and_validate_key(key, version=version)`
860. `django/core/cache/backends/db.py:110:15` · call · `DatabaseCache.touch` — `self.make_and_validate_key(key, version=version)`
861. `django/core/cache/backends/db.py:207:15` · call · `DatabaseCache.delete` — `self.make_and_validate_key(key, version=version)`
862. `django/core/cache/backends/db.py:236:15` · call · `DatabaseCache.has_key` — `self.make_and_validate_key(key, version=version)`
863. `django/core/cache/backends/db.py:60:13` · call · `DatabaseCache.get_many` — `self.make_and_validate_key(key, version=version)`
864. `django/core/cache/backends/db.py:124:19` · call · `DatabaseCache._base_set` — `now.replace(microsecond=0)`
865. `django/core/cache/backends/db.py:130:19` · call · `DatabaseCache._base_set` — `exp.replace(microsecond=0)`
866. `django/core/cache/backends/db.py:211:17` · call · `DatabaseCache.delete_many` — `self.make_and_validate_key(key, version=version)`
867. `django/core/cache/backends/db.py:129:23` · call · `DatabaseCache._base_set` — `datetime.fromtimestamp(timeout, tz=tz)`
868. `django/core/cache/backends/db.py:142:22` · call · `DatabaseCache._base_set` — `transaction.atomic(using=db)`
869. `django/core/cache/backends/dummy.py:11:9` · call · `DummyCache.add` — `self.make_and_validate_key(key, version=version)`
870. `django/core/cache/backends/dummy.py:15:9` · call · `DummyCache.get` — `self.make_and_validate_key(key, version=version)`
871. `django/core/cache/backends/dummy.py:19:9` · call · `DummyCache.set` — `self.make_and_validate_key(key, version=version)`
872. `django/core/cache/backends/dummy.py:22:9` · call · `DummyCache.touch` — `self.make_and_validate_key(key, version=version)`
873. `django/core/cache/backends/dummy.py:26:9` · call · `DummyCache.delete` — `self.make_and_validate_key(key, version=version)`
874. `django/core/cache/backends/dummy.py:30:9` · call · `DummyCache.has_key` — `self.make_and_validate_key(key, version=version)`
875. `django/core/cache/backends/filebased.py:52:24` · call · `FileBasedCache.set` — `tempfile.mkstemp(dir=self._dir)`
876. `django/core/cache/backends/filebased.py:122:9` · call · `FileBasedCache._createdir` — `safe_makedirs(self._dir, mode=0o700, exist_ok=True)`
877. `django/core/cache/backends/filebased.py:129:15` · call · `FileBasedCache._key_to_file` — `self.make_and_validate_key(key, version=version)`
878. `django/core/cache/backends/filebased.py:57:13` · call · `FileBasedCache.set` — `file_move_safe(tmp_path, fname, allow_overwrite=True)`
879. `django/core/cache/backends/locmem.py:27:15` · call · `LocMemCache.add` — `self.make_and_validate_key(key, version=version)`
880. `django/core/cache/backends/locmem.py:36:15` · call · `LocMemCache.get` — `self.make_and_validate_key(key, version=version)`
881. `django/core/cache/backends/locmem.py:49:9` · call · `LocMemCache._set` — `self._cache.move_to_end(key, last=False)`
882. `django/core/cache/backends/locmem.py:53:15` · call · `LocMemCache.set` — `self.make_and_validate_key(key, version=version)`
883. `django/core/cache/backends/locmem.py:59:15` · call · `LocMemCache.touch` — `self.make_and_validate_key(key, version=version)`
884. `django/core/cache/backends/locmem.py:67:15` · call · `LocMemCache.incr` — `self.make_and_validate_key(key, version=version)`
885. `django/core/cache/backends/locmem.py:81:15` · call · `LocMemCache.has_key` — `self.make_and_validate_key(key, version=version)`
886. `django/core/cache/backends/locmem.py:111:15` · call · `LocMemCache.delete` — `self.make_and_validate_key(key, version=version)`
887. `django/core/cache/backends/locmem.py:42:13` · call · `LocMemCache.get` — `self._cache.move_to_end(key, last=False)`
888. `django/core/cache/backends/locmem.py:77:13` · call · `LocMemCache.incr` — `self._cache.move_to_end(key, last=False)`
889. `django/core/cache/backends/memcached.py:40:16` · call · `BaseMemcachedCache._cache` — `self._class(self.client_servers, **self._options)`
890. `django/core/cache/backends/memcached.py:70:15` · call · `BaseMemcachedCache.add` — `self.make_and_validate_key(key, version=version)`
891. `django/core/cache/backends/memcached.py:74:15` · call · `BaseMemcachedCache.get` — `self.make_and_validate_key(key, version=version)`
892. `django/core/cache/backends/memcached.py:78:15` · call · `BaseMemcachedCache.set` — `self.make_and_validate_key(key, version=version)`
893. `django/core/cache/backends/memcached.py:85:15` · call · `BaseMemcachedCache.touch` — `self.make_and_validate_key(key, version=version)`
894. `django/core/cache/backends/memcached.py:89:15` · call · `BaseMemcachedCache.delete` — `self.make_and_validate_key(key, version=version)`
895. `django/core/cache/backends/memcached.py:104:15` · call · `BaseMemcachedCache.incr` — `self.make_and_validate_key(key, version=version)`
896. `django/core/cache/backends/memcached.py:162:15` · call · `PyLibMCCache.touch` — `self.make_and_validate_key(key, version=version)`
897. `django/core/cache/backends/memcached.py:94:13` · call · `BaseMemcachedCache.get_many` — `self.make_and_validate_key(key, version=version)`
898. `django/core/cache/backends/memcached.py:124:24` · call · `BaseMemcachedCache.set_many` — `self.make_and_validate_key(key, version=version)`
899. `django/core/cache/backends/memcached.py:133:17` · call · `BaseMemcachedCache.delete_many` — `self.make_and_validate_key(key, version=version)`
900. `django/core/cache/backends/redis.py:85:16` · call · `RedisCacheClient.get_client` — `self._client(connection_pool=pool)`
901. `django/core/cache/backends/redis.py:88:18` · call · `RedisCacheClient.add` — `self.get_client(key, write=True)`
902. `django/core/cache/backends/redis.py:104:18` · call · `RedisCacheClient.set` — `self.get_client(key, write=True)`
903. `django/core/cache/backends/redis.py:112:18` · call · `RedisCacheClient.touch` — `self.get_client(key, write=True)`
904. `django/core/cache/backends/redis.py:119:18` · call · `RedisCacheClient.delete` — `self.get_client(key, write=True)`
905. `django/core/cache/backends/redis.py:134:18` · call · `RedisCacheClient.incr` — `self.get_client(key, write=True)`
906. `django/core/cache/backends/redis.py:140:18` · call · `RedisCacheClient.set_many` — `self.get_client(None, write=True)`
907. `django/core/cache/backends/redis.py:152:18` · call · `RedisCacheClient.delete_many` — `self.get_client(None, write=True)`
908. `django/core/cache/backends/redis.py:153:9` · call · `RedisCacheClient.delete_many` — `client.delete(*keys)`
909. `django/core/cache/backends/redis.py:156:18` · call · `RedisCacheClient.clear` — `self.get_client(None, write=True)`
910. `django/core/cache/backends/redis.py:173:16` · call · `RedisCache._cache` — `self._class(self._servers, **self._options)`
911. `django/core/cache/backends/redis.py:183:15` · call · `RedisCache.add` — `self.make_and_validate_key(key, version=version)`
912. `django/core/cache/backends/redis.py:187:15` · call · `RedisCache.get` — `self.make_and_validate_key(key, version=version)`
913. `django/core/cache/backends/redis.py:191:15` · call · `RedisCache.set` — `self.make_and_validate_key(key, version=version)`
914. `django/core/cache/backends/redis.py:195:15` · call · `RedisCache.touch` — `self.make_and_validate_key(key, version=version)`
915. `django/core/cache/backends/redis.py:199:15` · call · `RedisCache.delete` — `self.make_and_validate_key(key, version=version)`
916. `django/core/cache/backends/redis.py:210:15` · call · `RedisCache.has_key` — `self.make_and_validate_key(key, version=version)`
917. `django/core/cache/backends/redis.py:214:15` · call · `RedisCache.incr` — `self.make_and_validate_key(key, version=version)`
918. `django/core/cache/backends/redis.py:109:13` · call · `RedisCacheClient.set` — `client.set(key, value, ex=timeout)`
919. `django/core/cache/backends/redis.py:204:13` · call · `RedisCache.get_many` — `self.make_and_validate_key(key, version=version)`
920. `django/core/cache/backends/redis.py:222:19` · call · `RedisCache.set_many` — `self.make_and_validate_key(key, version=version)`
921. `django/core/cache/backends/redis.py:230:22` · call · `RedisCache.delete_many` — `self.make_and_validate_key(key, version=version)`
922. `django/core/cache/backends/redis.py:96:25` · call · `RedisCacheClient.add` — `client.set(key, value, ex=timeout, nx=True)`
923. `django/core/cache/backends/redis.py:92:28` · call · `RedisCacheClient.add` — `client.set(key, value, nx=True)`
924. `django/core/cache/utils.py:7:14` · call · `make_template_fragment_key` — `md5(usedforsecurity=False)`
925. `django/core/checks/async_checks.py:5:8` · call · `(module)` — `Error( "You should not set the DJANGO_ALLOW_ASYNC_UNSAFE environment variable in " "deployment. This disables async safety protection.", id="async.E001", )`
926. `django/core/checks/async_checks.py:12:2` · call · `check_async_unsafe` — `register(Tags.async_support, deploy=True)`
927. `django/core/checks/caches.py:22:2` · call · `check_cache_location_not_exposed` — `register(Tags.caches, deploy=True)`
928. `django/core/checks/database.py:13:23` · call · `check_database_backends` — `conn.validation.check(**kwargs)`
929. `django/core/checks/model_checks.py:36:27` · call · `check_all_models` — `model.check(**kwargs)`
930. `django/core/checks/registry.py:89:26` · call · `CheckRegistry.run_checks` — `check(app_configs=app_configs, databases=databases)`
931. `django/core/checks/security/base.py:155:2` · call · `check_security_middleware` — `register(Tags.security, deploy=True)`
932. `django/core/checks/security/base.py:161:2` · call · `check_xframe_options_middleware` — `register(Tags.security, deploy=True)`
933. `django/core/checks/security/base.py:167:2` · call · `check_sts` — `register(Tags.security, deploy=True)`
934. `django/core/checks/security/base.py:173:2` · call · `check_sts_include_subdomains` — `register(Tags.security, deploy=True)`
935. `django/core/checks/security/base.py:183:2` · call · `check_sts_preload` — `register(Tags.security, deploy=True)`
936. `django/core/checks/security/base.py:193:2` · call · `check_content_type_nosniff` — `register(Tags.security, deploy=True)`
937. `django/core/checks/security/base.py:201:2` · call · `check_ssl_redirect` — `register(Tags.security, deploy=True)`
938. `django/core/checks/security/base.py:215:2` · call · `check_secret_key` — `register(Tags.security, deploy=True)`
939. `django/core/checks/security/base.py:226:2` · call · `check_secret_key_fallbacks` — `register(Tags.security, deploy=True)`
940. `django/core/checks/security/base.py:242:2` · call · `check_debug` — `register(Tags.security, deploy=True)`
941. `django/core/checks/security/base.py:248:2` · call · `check_xframe_deny` — `register(Tags.security, deploy=True)`
942. `django/core/checks/security/base.py:254:2` · call · `check_allowed_hosts` — `register(Tags.security, deploy=True)`
943. `django/core/checks/security/base.py:259:2` · call · `check_referrer_policy` — `register(Tags.security, deploy=True)`
944. `django/core/checks/security/base.py:274:2` · call · `check_cross_origin_opener_policy` — `register(Tags.security, deploy=True)`
945. `django/core/checks/security/csrf.py:28:2` · call · `check_csrf_middleware` — `register(Tags.security, deploy=True)`
946. `django/core/checks/security/csrf.py:34:2` · call · `check_csrf_cookie_secure` — `register(Tags.security, deploy=True)`
947. `django/core/checks/security/csrf.py:56:23` · call · `check_csrf_failure_view` — `Error(msg, id="security.E102")`
948. `django/core/checks/security/csrf.py:65:27` · call · `check_csrf_failure_view` — `Error(msg, id="security.E101")`
949. `django/core/checks/security/sessions.py:66:2` · call · `check_session_cookie_secure` — `register(Tags.security, deploy=True)`
950. `django/core/checks/security/sessions.py:80:2` · call · `check_session_cookie_httponly` — `register(Tags.security, deploy=True)`
951. `django/core/checks/translation.py:7:8` · call · `(module)` — `Error( "You have provided an invalid value for the LANGUAGE_CODE setting: {!r}.", id="translation.E001", )`
952. `django/core/checks/translation.py:12:8` · call · `(module)` — `Error( "You have provided an invalid language code in the LANGUAGES setting: {!r}.", id="translation.E002", )`
953. `django/core/checks/translation.py:17:8` · call · `(module)` — `Error( "You have provided an invalid language code in the LANGUAGES_BIDI setting: {!r}.", id="translation.E003", )`
954. `django/core/checks/translation.py:22:8` · call · `(module)` — `Error( "You have provided a value for the LANGUAGE_CODE setting that is not in " "the LANGUAGES setting.", id="translation.E004", )`
955. `django/core/checks/urls.py:157:27` · call · `check_custom_error_handlers` — `Error(msg, id="urls.E007")`
956. `django/core/files/images.py:31:38` · call · `ImageFile._get_image_dimensions` — `get_image_dimensions(self, close=close)`
957. `django/core/files/storage/base.py:41:9` · call · `Storage.save` — `validate_file_name(name, allow_relative_path=True)`
958. `django/core/files/storage/base.py:44:16` · call · `Storage.save` — `self.get_available_name(name, max_length=max_length)`
959. `django/core/files/storage/base.py:46:9` · call · `Storage.save` — `validate_file_name(name, allow_relative_path=True)`
960. `django/core/files/storage/base.py:51:9` · call · `Storage.save` — `validate_file_name(name, allow_relative_path=True)`
961. `django/core/files/storage/base.py:93:19` · call · `Storage.get_available_name` — `self.is_name_available(name, max_length=max_length)`
962. `django/core/files/storage/filesystem.py:20:2` · call · `FileSystemStorage` — `deconstructible(path="django.core.files.storage.FileSystemStorage")`
963. `django/core/files/storage/filesystem.py:234:16` · call · `FileSystemStorage._datetime_from_timestamp` — `datetime.fromtimestamp(ts, tz=tz)`
964. `django/core/files/storage/filesystem.py:47:13` · call · `FileSystemStorage.__init__` — `warnings.warn( "Overriding OS_OPEN_FLAGS is deprecated. Use " "the allow_overwrite parameter instead.", RemovedInDjango60Warning, stacklevel=2, )`
965. `django/core/files/storage/filesystem.py:93:17` · call · `FileSystemStorage._save` — `safe_makedirs(directory, self.directory_permissions_mode, exist_ok=True)`
966. `django/core/files/storage/filesystem.py:95:17` · call · `FileSystemStorage._save` — `os.makedirs(directory, exist_ok=True)`
967. `django/core/files/storage/handler.py:46:16` · call · `StorageHandler.create_storage` — `storage_cls(**options)`
968. `django/core/files/storage/memory.py:167:2` · call · `InMemoryStorage` — `deconstructible(path="django.core.files.storage.InMemoryStorage")`
969. `django/core/files/storage/memory.py:183:9` · call · `InMemoryStorage.__init__` — `self._resolve( self.base_location, create_if_missing=True, leaf_cls=InMemoryDirNode )`
970. `django/core/files/storage/memory.py:233:21` · call · `InMemoryStorage._open` — `self._resolve( name, create_if_missing=create_if_missing, leaf_cls=InMemoryFileNode )`
971. `django/core/files/storage/memory.py:239:21` · call · `InMemoryStorage._save` — `self._resolve( name, create_if_missing=True, leaf_cls=InMemoryFileNode )`
972. `django/core/files/storage/memory.py:260:20` · call · `InMemoryStorage.delete` — `self._resolve(path, check_exists=False)`
973. `django/core/files/storage/memory.py:269:16` · call · `InMemoryStorage.listdir` — `self._resolve(path, leaf_cls=InMemoryDirNode)`
974. `django/core/files/storage/memory.py:221:20` · call · `InMemoryStorage._resolve` — `self._root.resolve( relative_path, create_if_missing=create_if_missing, leaf_cls=leaf_cls, check_exists=check_exists, )`
975. `django/core/files/storage/memory.py:266:16` · call · `InMemoryStorage.exists` — `self._resolve(name, check_exists=False)`
976. `django/core/files/storage/memory.py:145:25` · call · `InMemoryDirNode._resolve_child` — `child_cls(name=path_segment)`
977. `django/core/files/temp.py:43:24` · call · `TemporaryFile.__init__` — `tempfile.mkstemp(suffix=suffix, prefix=prefix, dir=dir)`
978. `django/core/files/uploadhandler.py:243:16` · call · `MemoryFileUploadHandler.file_complete` — `InMemoryUploadedFile( file=self.file, field_name=self.field_name, name=self.file_name, content_type=self.content_type, size=file_size, charset=self.charset, content_type_extra=self.content_type_extra, )`
979. `django/core/handlers/asgi.py:152:9` · call · `ASGIHandler.__init__` — `self.load_middleware(is_async=True)`
980. `django/core/handlers/asgi.py:259:21` · call · `ASGIHandler.read_body` — `tempfile.SpooledTemporaryFile( max_size=settings.FILE_UPLOAD_MAX_MEMORY_SIZE, mode="w+b" )`
981. `django/core/handlers/asgi.py:207:15` · call · `ASGIHandler.handle` — `asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)`
982. `django/core/handlers/asgi.py:292:26` · call · `ASGIHandler.create_request` — `HttpResponse("413 Payload too large", status=413)`
983. `django/core/handlers/asgi.py:319:33` · call · `ASGIHandler.send_response` — `c.output(header="")`
984. `django/core/handlers/base.py:129:24` · call · `BaseHandler.adapt_method_mode` — `sync_to_async(method, thread_sensitive=True)`
985. `django/core/handlers/base.py:197:28` · call · `BaseHandler._get_response` — `wrapped_callback(request, *callback_args, **callback_kwargs)`
986. `django/core/handlers/base.py:249:36` · call · `BaseHandler._get_response_async` — `sync_to_async( wrapped_callback, thread_sensitive=True )`
987. `django/core/handlers/base.py:165:19` · call · `BaseHandler.get_response_async` — `sync_to_async(log_response, thread_sensitive=False)`
988. `django/core/handlers/base.py:253:34` · call · `BaseHandler._get_response_async` — `wrapped_callback( request, *callback_args, **callback_kwargs )`
989. `django/core/handlers/base.py:353:24` · call · `BaseHandler.make_view_atomic` — `transaction.atomic(using=alias)`
990. `django/core/handlers/base.py:257:34` · call · `BaseHandler._get_response_async` — `sync_to_async( self.process_exception_by_middleware, thread_sensitive=True, )`
991. `django/core/handlers/base.py:284:38` · call · `BaseHandler._get_response_async` — `sync_to_async( response.render, thread_sensitive=True )`
992. `django/core/handlers/base.py:288:34` · call · `BaseHandler._get_response_async` — `sync_to_async( self.process_exception_by_middleware, thread_sensitive=True, )`
993. `django/core/handlers/exception.py:165:20` · call · `get_exception_response` — `callback(request, exception=exception)`
994. `django/core/handlers/exception.py:182:16` · call · `handle_uncaught_exception` — `debug.technical_500_response(request, *exc_info)`
995. `django/core/handlers/exception.py:167:9` · call · `get_exception_response` — `signals.got_request_exception.send(sender=None, request=request)`
996. `django/core/handlers/exception.py:140:9` · call · `response_for_exception` — `signals.got_request_exception.send(sender=None, request=request)`
997. `django/core/handlers/exception.py:44:34` · call · `convert_exception_to_response.inner` — `sync_to_async( response_for_exception, thread_sensitive=False )`
998. `django/core/handlers/wsgi.py:207:12` · call · `get_str_from_wsgi` — `value.decode(errors="replace")`
999. `django/core/handlers/wsgi.py:89:16` · call · `WSGIRequest.GET` — `QueryDict(raw_query_string, encoding=self._encoding)`
1000. `django/core/handlers/wsgi.py:131:30` · call · `WSGIHandler.__call__` — `c.output(header="")`
1001. `django/core/mail/__init__.py:56:12` · call · `get_connection` — `klass(fail_silently=fail_silently, **kwds)`
1002. `django/core/mail/__init__.py:86:12` · call · `send_mail` — `EmailMultiAlternatives( subject, message, from_email, recipient_list, connection=connection )`
1003. `django/core/mail/__init__.py:139:5` · call · `mail_admins` — `mail.send(fail_silently=fail_silently)`
1004. `django/core/mail/__init__.py:159:5` · call · `mail_managers` — `mail.send(fail_silently=fail_silently)`
1005. `django/core/mail/__init__.py:81:32` · call · `send_mail` — `get_connection( username=auth_user, password=auth_password, fail_silently=fail_silently, )`
1006. `django/core/mail/__init__.py:110:32` · call · `send_mass_mail` — `get_connection( username=auth_user, password=auth_password, fail_silently=fail_silently, )`
1007. `django/core/mail/__init__.py:116:9` · call · `send_mass_mail` — `EmailMessage(subject, message, sender, recipient, connection=connection)`
1008. `django/core/mail/backends/filebased.py:20:13` · call · `EmailBackend.__init__` — `os.makedirs(self.file_path, exist_ok=True)`
1009. `django/core/mail/backends/smtp.py:63:27` · call · `EmailBackend.ssl_context` — `ssl.SSLContext(protocol=ssl.PROTOCOL_TLS_CLIENT)`
1010. `django/core/mail/backends/smtp.py:92:40` · call · `EmailBackend.open` — `self.connection_class( self.host, self.port, **connection_params )`
1011. `django/core/mail/backends/smtp.py:99:17` · call · `EmailBackend.open` — `self._partial_connection.starttls(context=self.ssl_context)`
1012. `django/core/mail/backends/smtp.py:174:41` · call · `EmailBackend._send` — `message.as_bytes(linesep="\r\n")`
1013. `django/core/mail/message.py:121:22` · call · `sanitize_address` — `Address(username=localpart, domain=domain)`
1014. `django/core/mail/message.py:135:13` · call · `MIMEMixin.as_string` — `generator.Generator(fp, mangle_from_=False)`
1015. `django/core/mail/message.py:136:9` · call · `MIMEMixin.as_string` — `g.flatten(self, unixfrom=unixfrom, linesep=linesep)`
1016. `django/core/mail/message.py:148:13` · call · `MIMEMixin.as_bytes` — `generator.BytesGenerator(fp, mangle_from_=False)`
1017. `django/core/mail/message.py:149:9` · call · `MIMEMixin.as_bytes` — `g.flatten(self, unixfrom=unixfrom, linesep=linesep)`
1018. `django/core/mail/message.py:179:9` · call · `SafeMIMEText.set_payload` — `MIMEText.set_payload(self, payload, charset=charset)`
1019. `django/core/mail/message.py:263:31` · call · `EmailMessage.get_connection` — `get_connection(fail_silently=fail_silently)`
1020. `django/core/mail/message.py:284:27` · call · `EmailMessage.message` — `formatdate(localtime=settings.EMAIL_USE_LOCALTIME)`
1021. `django/core/mail/message.py:287:33` · call · `EmailMessage.message` — `make_msgid(domain=DNS_NAME)`
1022. `django/core/mail/message.py:372:19` · call · `EmailMessage._create_attachments` — `SafeMIMEMultipart(_subtype=self.mixed_subtype, encoding=encoding)`
1023. `django/core/mail/message.py:423:13` · call · `EmailMessage._create_attachment` — `attachment.add_header( "Content-Disposition", "attachment", filename=filename )`
1024. `django/core/mail/message.py:480:13` · call · `EmailMultiAlternatives.__init__` — `EmailAlternative(*alternative)`
1025. `django/core/mail/message.py:496:19` · call · `EmailMultiAlternatives._create_alternatives` — `SafeMIMEMultipart( _subtype=self.alternative_subtype, encoding=encoding )`
1026. `django/core/mail/message.py:255:21` · call · `EmailMessage.__init__` — `self.attach(*attachment)`
1027. `django/core/mail/message.py:379:32` · call · `EmailMessage._create_attachments` — `self._create_attachment(*attachment)`
1028. `django/core/mail/message.py:172:21` · call · `SafeMIMEText.set_payload` — `line.encode(errors="surrogateescape")`
1029. `django/core/management/__init__.py:172:16` · call · `call_command` — `parser.parse_args(args=parse_args)`
1030. `django/core/management/__init__.py:194:12` · call · `call_command` — `command.execute(*args, **defaults)`
1031. `django/core/management/__init__.py:366:18` · call · `ManagementUtility.execute` — `CommandParser( prog=self.prog_name, usage="%(prog)s subcommand [options] [args]", add_help=False, allow_abbrev=False, )`
1032. `django/core/management/__init__.py:374:9` · call · `ManagementUtility.execute` — `parser.add_argument("args", nargs="*")`
1033. `django/core/management/__init__.py:422:34` · call · `ManagementUtility.execute` — `self.main_help_text(commands_only=True)`
1034. `django/core/management/base.py:322:9` · call · `BaseCommand.create_parser` — `self.add_base_argument( parser, "-v", "--verbosity", default=1, type=int, choices=[0, 1, 2, 3], help=( "Verbosity level; 0=minimal output, 1=normal output, 2=verbose output, " "3=very verbose output" ), )`
1035. `django/core/management/base.py:334:9` · call · `BaseCommand.create_parser` — `self.add_base_argument( parser, "--settings", help=( "The Python path to a settings module, e.g. " '"myproject.settings.main". If this isn\'t provided, the ' "DJANGO_SETTINGS_MODULE environment variable will be used." ), )`
1036. `django/core/management/base.py:343:9` · call · `BaseCommand.create_parser` — `self.add_base_argument( parser, "--pythonpath", help=( "A directory to add to the Python path, e.g. " '"/home/djangoprojects/myproject".' ), )`
1037. `django/core/management/base.py:351:9` · call · `BaseCommand.create_parser` — `self.add_base_argument( parser, "--traceback", action="store_true", help="Display a full stack trace on CommandError exceptions.", )`
1038. `django/core/management/base.py:357:9` · call · `BaseCommand.create_parser` — `self.add_base_argument( parser, "--no-color", action="store_true", help="Don't colorize the command output.", )`
1039. `django/core/management/base.py:363:9` · call · `BaseCommand.create_parser` — `self.add_base_argument( parser, "--force-color", action="store_true", help="Force colorization of the command output.", )`
1040. `django/core/management/base.py:393:9` · call · `BaseCommand.add_base_argument` — `parser.add_argument(*args, **kwargs)`
1041. `django/core/management/base.py:464:18` · call · `BaseCommand.execute` — `self.handle(*args, **options)`
1042. `django/core/management/base.py:496:22` · call · `BaseCommand.check` — `checks.run_checks( app_configs=app_configs, tags=tags, include_deployment_checks=include_deployment_checks, databases=databases, )`
1043. `django/core/management/base.py:638:9` · call · `AppCommand.add_arguments` — `parser.add_argument( "args", metavar="app_label", nargs="+", help="One or more application label.", )`
1044. `django/core/management/base.py:694:9` · call · `LabelCommand.add_arguments` — `parser.add_argument("args", metavar=self.label, nargs="+")`
1045. `django/core/management/base.py:83:38` · call · `CommandParser.add_subparsers` — `partial( parser_class, called_from_command_line=self.called_from_command_line, )`
1046. `django/core/management/base.py:111:19` · call · `no_translations.wrapper` — `handle_func(*args, **kwargs)`
1047. `django/core/management/base.py:370:13` · call · `BaseCommand.create_parser` — `parser.add_argument( "--skip-checks", action="store_true", help="Skip system checks.", )`
1048. `django/core/management/base.py:420:13` · call · `BaseCommand.run_from_argv` — `self.execute(*args, **cmd_options)`
1049. `django/core/management/base.py:450:26` · call · `BaseCommand.execute` — `color_style(force_color=True)`
1050. `django/core/management/base.py:461:13` · call · `BaseCommand.execute` — `self.check(**check_kwargs)`
1051. `django/core/management/base.py:656:26` · call · `AppCommand.handle` — `self.handle_app_config(app_config, **options)`
1052. `django/core/management/base.py:699:28` · call · `LabelCommand.handle` — `self.handle_label(label, **options)`
1053. `django/core/management/color.py:91:26` · call · `make_style` — `termcolors.make_style(**format)`
1054. `django/core/management/commands/check.py:14:9` · call · `Command.add_arguments` — `parser.add_argument("args", metavar="app_label", nargs="*")`
1055. `django/core/management/commands/check.py:15:9` · call · `Command.add_arguments` — `parser.add_argument( "--tag", "-t", action="append", dest="tags", help="Run only checks labeled with given tag.", )`
1056. `django/core/management/commands/check.py:22:9` · call · `Command.add_arguments` — `parser.add_argument( "--list-tags", action="store_true", help=( "List available tags. Specify --deploy to include available deployment " "tags." ), )`
1057. `django/core/management/commands/check.py:30:9` · call · `Command.add_arguments` — `parser.add_argument( "--deploy", action="store_true", help="Check deployment settings.", )`
1058. `django/core/management/commands/check.py:35:9` · call · `Command.add_arguments` — `parser.add_argument( "--fail-level", default="ERROR", choices=["CRITICAL", "ERROR", "WARNING", "INFO", "DEBUG"], help=( "Message level that will cause the command to exit with a " "non-zero status. Default is ERROR." ), )`
1059. `django/core/management/commands/compilemessages.py:38:9` · call · `Command.add_arguments` — `parser.add_argument( "--locale", "-l", action="append", default=[], help="Locale(s) to process (e.g. de_AT). Default is to process all. " "Can be used multiple times.", )`
1060. `django/core/management/commands/compilemessages.py:46:9` · call · `Command.add_arguments` — `parser.add_argument( "--exclude", "-x", action="append", default=[], help="Locales to exclude. Default is none. Can be used multiple times.", )`
1061. `django/core/management/commands/compilemessages.py:53:9` · call · `Command.add_arguments` — `parser.add_argument( "--use-fuzzy", "-f", dest="fuzzy", action="store_true", help="Use fuzzy translations.", )`
1062. `django/core/management/commands/compilemessages.py:60:9` · call · `Command.add_arguments` — `parser.add_argument( "--ignore", "-i", action="append", dest="ignore_patterns", default=[], metavar="PATTERN", help="Ignore directories matching this glob-style pattern. " "Use multiple times to ignore more.", )`
1063. `django/core/management/commands/compilemessages.py:92:45` · call · `Command.handle` — `os.walk(".", topdown=True)`
1064. `django/core/management/commands/compilemessages.py:22:14` · call · `is_dir_writable` — `tempfile.NamedTemporaryFile(dir=path)`
1065. `django/core/management/commands/createcachetable.py:21:9` · call · `Command.add_arguments` — `parser.add_argument( "args", metavar="table_name", nargs="*", help=( "Optional table names. Otherwise, settings.CACHES is used to find " "cache tables." ), )`
1066. `django/core/management/commands/createcachetable.py:37:9` · call · `Command.add_arguments` — `parser.add_argument( "--dry-run", action="store_true", help="Does not create the table, just prints the SQL that would be run.", )`
1067. `django/core/management/commands/createcachetable.py:70:13` · call · `Command.create_table` — `models.CharField( name="cache_key", max_length=255, unique=True, primary_key=True )`
1068. `django/core/management/commands/createcachetable.py:73:13` · call · `Command.create_table` — `models.TextField(name="value")`
1069. `django/core/management/commands/createcachetable.py:74:13` · call · `Command.create_table` — `models.DateTimeField(name="expires", db_index=True)`
1070. `django/core/management/commands/createcachetable.py:116:14` · call · `Command.create_table` — `transaction.atomic( using=database, savepoint=connection.features.can_rollback_ddl )`
1071. `django/core/management/commands/createcachetable.py:82:17` · call · `Command.create_table` — `f.db_type(connection=connection)`
1072. `django/core/management/commands/dbshell.py:26:9` · call · `Command.add_arguments` — `parameters.add_argument("parameters", nargs="*")`
1073. `django/core/management/commands/diffsettings.py:16:9` · call · `Command.add_arguments` — `parser.add_argument( "--all", action="store_true", help=( 'Display all settings, regardless of their value. In "hash" ' 'mode, default values are prefixed by "###".' ), )`
1074. `django/core/management/commands/diffsettings.py:24:9` · call · `Command.add_arguments` — `parser.add_argument( "--default", metavar="MODULE", help=( "The settings module to compare the current settings against. Leave " "empty to compare against Django's default settings." ), )`
1075. `django/core/management/commands/diffsettings.py:32:9` · call · `Command.add_arguments` — `parser.add_argument( "--output", default="hash", choices=("hash", "unified"), help=( "Selects the output format. 'hash' mode displays each changed " "setting, with the settings that don't appear in the defaults " "followed by ###. 'unified' mode prefixes the default setting " "with a minus sign, followed by the changed setting prefixed " "with a plus sign." ), )`
1076. `django/core/management/commands/diffsettings.py:61:26` · call · `Command.handle` — `output_func(user_settings, default_settings, **options)`
1077. `django/core/management/commands/dumpdata.py:37:9` · call · `Command.add_arguments` — `parser.add_argument( "args", metavar="app_label[.ModelName]", nargs="*", help=( "Restricts dumped data to the specified app_label or " "app_label.ModelName." ), )`
1078. `django/core/management/commands/dumpdata.py:46:9` · call · `Command.add_arguments` — `parser.add_argument( "--format", default="json", help="Specifies the output serialization format for fixtures.", )`
1079. `django/core/management/commands/dumpdata.py:51:9` · call · `Command.add_arguments` — `parser.add_argument( "--indent", type=int, help="Specifies the indent level to use when pretty-printing output.", )`
1080. `django/core/management/commands/dumpdata.py:63:9` · call · `Command.add_arguments` — `parser.add_argument( "-e", "--exclude", action="append", default=[], help="An app_label or app_label.ModelName to exclude " "(use multiple --exclude to exclude multiple apps/models).", )`
1081. `django/core/management/commands/dumpdata.py:71:9` · call · `Command.add_arguments` — `parser.add_argument( "--natural-foreign", action="store_true", dest="use_natural_foreign_keys", help="Use natural foreign keys if they are available.", )`
1082. `django/core/management/commands/dumpdata.py:77:9` · call · `Command.add_arguments` — `parser.add_argument( "--natural-primary", action="store_true", dest="use_natural_primary_keys", help="Use natural primary keys if they are available.", )`
1083. `django/core/management/commands/dumpdata.py:83:9` · call · `Command.add_arguments` — `parser.add_argument( "-a", "--all", action="store_true", dest="use_base_manager", help=( "Use Django's base manager to dump all models stored in the database, " "including those that would otherwise be filtered or modified by a " "custom manager." ), )`
1084. `django/core/management/commands/dumpdata.py:94:9` · call · `Command.add_arguments` — `parser.add_argument( "--pks", dest="primary_keys", help="Only dump objects with given primary keys. Accepts a comma-separated " "list of keys. This option only works when you specify one model.", )`
1085. `django/core/management/commands/dumpdata.py:100:9` · call · `Command.add_arguments` — `parser.add_argument( "-o", "--output", help="Specifies file to which the output is written." )`
1086. `django/core/management/commands/dumpdata.py:265:26` · call · `Command.handle` — `open_method(file_path, "wt", **kwargs)`
1087. `django/core/management/commands/dumpdata.py:235:36` · call · `Command.handle` — `get_objects(count_only=True)`
1088. `django/core/management/commands/dumpdata.py:219:36` · call · `Command.handle.get_objects` — `queryset.filter(pk__in=primary_keys)`
1089. `django/core/management/commands/dumpdata.py:226:36` · call · `Command.handle.get_objects` — `queryset.iterator(chunk_size=chunk_size)`
1090. `django/core/management/commands/flush.py:18:9` · call · `Command.add_arguments` — `parser.add_argument( "--noinput", "--no-input", action="store_false", dest="interactive", help="Tells Django to NOT prompt the user for input of any kind.", )`
1091. `django/core/management/commands/flush.py:52:20` · call · `Command.handle` — `sql_flush( self.style, connection, reset_sequences=reset_sequences, allow_cascade=allow_cascade, )`
1092. `django/core/management/commands/inspectdb.py:34:9` · call · `Command.add_arguments` — `parser.add_argument( "--include-partitions", action="store_true", help="Also output models for partition tables.", )`
1093. `django/core/management/commands/inspectdb.py:39:9` · call · `Command.add_arguments` — `parser.add_argument( "--include-views", action="store_true", help="Also output models for database views.", )`
1094. `django/core/management/commands/loaddata.py:52:9` · call · `Command.add_arguments` — `parser.add_argument( "args", metavar="fixture", nargs="+", help="Fixture labels." )`
1095. `django/core/management/commands/loaddata.py:64:9` · call · `Command.add_arguments` — `parser.add_argument( "--app", dest="app_label", help="Only look for fixtures in the specified app.", )`
1096. `django/core/management/commands/loaddata.py:69:9` · call · `Command.add_arguments` — `parser.add_argument( "--ignorenonexistent", "-i", action="store_true", dest="ignore", help="Ignores entries in the serialized data for fields that do not " "currently exist on the model.", )`
1097. `django/core/management/commands/loaddata.py:77:9` · call · `Command.add_arguments` — `parser.add_argument( "-e", "--exclude", action="append", default=[], help=( "An app_label or app_label.ModelName to exclude. Can be used multiple " "times." ), )`
1098. `django/core/management/commands/loaddata.py:87:9` · call · `Command.add_arguments` — `parser.add_argument( "--format", help="Format of serialized data when reading from stdin.", )`
1099. `django/core/management/commands/loaddata.py:102:14` · call · `Command.handle` — `transaction.atomic(using=self.using)`
1100. `django/core/management/commands/loaddata.py:172:13` · call · `Command.loaddata` — `connection.check_constraints(table_names=table_names)`
1101. `django/core/management/commands/loaddata.py:166:17` · call · `Command.loaddata` — `obj.save_deferred_fields(using=self.using)`
1102. `django/core/management/commands/loaddata.py:210:17` · call · `Command.save_obj` — `obj.save(using=self.using)`
1103. `django/core/management/commands/loaddata.py:244:27` · call · `Command.load_label` — `serializers.deserialize( ser_fmt, fixture, using=self.using, ignorenonexistent=self.ignore, handle_forward_references=True, )`
1104. `django/core/management/commands/makemessages.py:219:9` · call · `Command.add_arguments` — `parser.add_argument( "--locale", "-l", default=[], action="append", help=( "Creates or updates the message files for the given locale(s) (e.g. " "pt_BR). Can be used multiple times." ), )`
1105. `django/core/management/commands/makemessages.py:229:9` · call · `Command.add_arguments` — `parser.add_argument( "--exclude", "-x", default=[], action="append", help="Locales to exclude. Default is none. Can be used multiple times.", )`
1106. `django/core/management/commands/makemessages.py:236:9` · call · `Command.add_arguments` — `parser.add_argument( "--domain", "-d", default="django", help='The domain of the message files (default: "django").', )`
1107. `django/core/management/commands/makemessages.py:242:9` · call · `Command.add_arguments` — `parser.add_argument( "--all", "-a", action="store_true", help="Updates the message files for all existing locales.", )`
1108. `django/core/management/commands/makemessages.py:248:9` · call · `Command.add_arguments` — `parser.add_argument( "--extension", "-e", dest="extensions", action="append", help='The file extension(s) to examine (default: "html,txt,py", or "js" ' 'if the domain is "djangojs"). Separate multiple extensions with ' "commas, or use -e multiple times.", )`
1109. `django/core/management/commands/makemessages.py:257:9` · call · `Command.add_arguments` — `parser.add_argument( "--symlinks", "-s", action="store_true", help="Follows symlinks to directories when examining source code " "and templates for translation strings.", )`
1110. `django/core/management/commands/makemessages.py:264:9` · call · `Command.add_arguments` — `parser.add_argument( "--ignore", "-i", action="append", dest="ignore_patterns", default=[], metavar="PATTERN", help="Ignore files or directories matching this glob-style pattern. " "Use multiple times to ignore more.", )`
1111. `django/core/management/commands/makemessages.py:274:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-default-ignore", action="store_false", dest="use_default_ignore_patterns", help=( "Don't ignore the common glob-style patterns 'CVS', '.*', '*~' and " "'*.pyc'." ), )`
1112. `django/core/management/commands/makemessages.py:283:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-wrap", action="store_true", help="Don't break long message lines into several lines.", )`
1113. `django/core/management/commands/makemessages.py:288:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-location", action="store_true", help="Don't write '#: filename:line' lines.", )`
1114. `django/core/management/commands/makemessages.py:293:9` · call · `Command.add_arguments` — `parser.add_argument( "--add-location", choices=("full", "file", "never"), const="full", nargs="?", help=( "Controls '#: filename:line' lines. If the option is 'full' " "(the default if not given), the lines include both file name " "and line number. If it's 'file', the line number is omitted. If " "it's 'never', the lines are suppressed (same as --no-location). " "--add-location requires gettext 0.19 or newer." ), )`
1115. `django/core/management/commands/makemessages.py:306:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-obsolete", action="store_true", help="Remove obsolete message strings.", )`
1116. `django/core/management/commands/makemessages.py:311:9` · call · `Command.add_arguments` — `parser.add_argument( "--keep-pot", action="store_true", help="Keep .pot file after making messages. Useful when debugging.", )`
1117. `django/core/management/commands/makemessages.py:469:28` · call · `Command.gettext_version` — `popen_wrapper( ["xgettext", "--version"], stdout_encoding=DEFAULT_LOCALE_ENCODING, )`
1118. `django/core/management/commands/makemessages.py:535:45` · call · `Command.find_files` — `os.walk( root, topdown=True, followlinks=self.symlinks )`
1119. `django/core/management/commands/makemessages.py:701:9` · call · `Command.write_po_file` — `os.makedirs(basedir, exist_ok=True)`
1120. `django/core/management/commands/makemessages.py:656:14` · call · `Command.process_locale_dir` — `NamedTemporaryFile(mode="w+")`
1121. `django/core/management/commands/makemessages.py:391:17` · call · `Command.handle` — `os.makedirs(self.default_locale_path, exist_ok=True)`
1122. `django/core/management/commands/makemigrations.py:31:9` · call · `Command.add_arguments` — `parser.add_argument( "args", metavar="app_label", nargs="*", help="Specify the app label(s) to create migrations for.", )`
1123. `django/core/management/commands/makemigrations.py:37:9` · call · `Command.add_arguments` — `parser.add_argument( "--dry-run", action="store_true", help="Just show what migrations would be made; don't actually write them.", )`
1124. `django/core/management/commands/makemigrations.py:42:9` · call · `Command.add_arguments` — `parser.add_argument( "--merge", action="store_true", help="Enable fixing of migration conflicts.", )`
1125. `django/core/management/commands/makemigrations.py:47:9` · call · `Command.add_arguments` — `parser.add_argument( "--empty", action="store_true", help="Create an empty migration.", )`
1126. `django/core/management/commands/makemigrations.py:52:9` · call · `Command.add_arguments` — `parser.add_argument( "--noinput", "--no-input", action="store_false", dest="interactive", help="Tells Django to NOT prompt the user for input of any kind.", )`
1127. `django/core/management/commands/makemigrations.py:59:9` · call · `Command.add_arguments` — `parser.add_argument( "-n", "--name", help="Use this name for migration file(s).", )`
1128. `django/core/management/commands/makemigrations.py:64:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-header", action="store_false", dest="include_header", help="Do not add header comments to new migration file(s).", )`
1129. `django/core/management/commands/makemigrations.py:70:9` · call · `Command.add_arguments` — `parser.add_argument( "--check", action="store_true", dest="check_changes", help=( "Exit with a non-zero status if model changes are missing migrations " "and don't actually write them. Implies --dry-run." ), )`
1130. `django/core/management/commands/makemigrations.py:79:9` · call · `Command.add_arguments` — `parser.add_argument( "--scriptable", action="store_true", dest="scriptable", help=( "Divert log output and input prompts to stderr, writing only " "paths of generated migration files to stdout." ), )`
1131. `django/core/management/commands/makemigrations.py:88:9` · call · `Command.add_arguments` — `parser.add_argument( "--update", action="store_true", dest="update", help=( "Merge model changes into the latest migration and optimize the " "resulting operations." ), )`
1132. `django/core/management/commands/makemigrations.py:140:18` · call · `Command.handle` — `MigrationLoader(None, ignore_no_migrations=True)`
1133. `django/core/management/commands/makemigrations.py:395:9` · call · `Command.write_migration_files` — `run_formatters(self.written_files, stderr=self.stderr)`
1134. `django/core/management/commands/makemigrations.py:200:26` · call · `Command.handle` — `InteractiveMigrationQuestioner( specified_apps=app_labels, dry_run=self.dry_run, prompt_output=self.log_output, )`
1135. `django/core/management/commands/makemigrations.py:206:26` · call · `Command.handle` — `NonInteractiveMigrationQuestioner( specified_apps=app_labels, dry_run=self.dry_run, verbosity=self.verbosity, log=self.log, )`
1136. `django/core/management/commands/makemigrations.py:227:23` · call · `Command.handle` — `autodetector.arrange_for_graph( changes=changes, graph=loader.graph, migration_name=self.migration_name, )`
1137. `django/core/management/commands/makemigrations.py:270:36` · call · `Command.write_to_last_migration_files` — `loader.graph.leaf_nodes(app=app_label)`
1138. `django/core/management/commands/makemigrations.py:413:26` · call · `Command.handle_merge` — `InteractiveMigrationQuestioner(prompt_output=self.log_output)`
1139. `django/core/management/commands/makemigrations.py:415:26` · call · `Command.handle_merge` — `MigrationQuestioner(defaults={"ask_merge": True})`
1140. `django/core/management/commands/makemigrations.py:502:21` · call · `Command.handle_merge` — `run_formatters([writer.path], stderr=self.stderr)`
1141. `django/core/management/commands/makemigrations.py:152:17` · call · `Command.handle` — `router.allow_migrate( connection.alias, app_label, model_name=model._meta.object_name )`
1142. `django/core/management/commands/makemigrations.py:359:25` · call · `Command.write_migration_files` — `os.makedirs(migrations_directory, exist_ok=True)`
1143. `django/core/management/commands/migrate.py:24:9` · call · `Command.add_arguments` — `parser.add_argument( "app_label", nargs="?", help="App label of an application to synchronize the state.", )`
1144. `django/core/management/commands/migrate.py:29:9` · call · `Command.add_arguments` — `parser.add_argument( "migration_name", nargs="?", help="Database state will be brought to the state after that " 'migration. Use the name "zero" to unapply all migrations.', )`
1145. `django/core/management/commands/migrate.py:35:9` · call · `Command.add_arguments` — `parser.add_argument( "--noinput", "--no-input", action="store_false", dest="interactive", help="Tells Django to NOT prompt the user for input of any kind.", )`
1146. `django/core/management/commands/migrate.py:51:9` · call · `Command.add_arguments` — `parser.add_argument( "--fake", action="store_true", help="Mark migrations as run without actually running them.", )`
1147. `django/core/management/commands/migrate.py:56:9` · call · `Command.add_arguments` — `parser.add_argument( "--fake-initial", action="store_true", help=( "Detect if tables already exist and fake-apply initial migrations if " "so. Make sure that the current database schema matches your initial " "migration before using this flag. Django will only check for an " "existing table name." ), )`
1148. `django/core/management/commands/migrate.py:66:9` · call · `Command.add_arguments` — `parser.add_argument( "--plan", action="store_true", help="Shows a list of the migration actions that will be performed.", )`
1149. `django/core/management/commands/migrate.py:71:9` · call · `Command.add_arguments` — `parser.add_argument( "--run-syncdb", action="store_true", help="Creates tables for apps without migrations.", )`
1150. `django/core/management/commands/migrate.py:76:9` · call · `Command.add_arguments` — `parser.add_argument( "--check", action="store_true", dest="check_unapplied", help=( "Exits with a non-zero status if unapplied migrations exist and does " "not actually apply migrations." ), )`
1151. `django/core/management/commands/migrate.py:85:9` · call · `Command.add_arguments` — `parser.add_argument( "--prune", action="store_true", dest="prune", help="Delete nonexistent migrations from the django_migrations table.", )`
1152. `django/core/management/commands/migrate.py:298:29` · call · `Command.handle` — `executor._create_project_state(with_applied_migrations=True)`
1153. `django/core/management/commands/migrate.py:300:9` · call · `Command.handle` — `emit_pre_migrate_signal( self.verbosity, self.interactive, connection.alias, stdout=self.stdout, apps=pre_migrate_apps, plan=plan, )`
1154. `django/core/management/commands/migrate.py:380:9` · call · `Command.handle` — `emit_post_migrate_signal( self.verbosity, self.interactive, connection.alias, stdout=self.stdout, apps=post_migrate_apps, plan=plan, )`
1155. `django/core/management/commands/migrate.py:332:27` · call · `Command.handle` — `autodetector.changes(graph=executor.loader.graph)`
1156. `django/core/management/commands/migrate.py:373:17` · call · `Command.handle` — `post_migrate_apps.unregister_model(*model_key)`
1157. `django/core/management/commands/migrate.py:438:17` · call · `Command.sync_apps` — `router.get_migratable_models( app_config, connection.alias, include_auto_created=False )`
1158. `django/core/management/commands/migrate.py:375:36` · call · `Command.handle` — `apps.get_model(*model)`
1159. `django/core/management/commands/migrate.py:421:17` · call · `Command.migration_progress_callback` — `self.stdout.write(" Rendering model states...", ending="")`
1160. `django/core/management/commands/optimizemigration.py:19:9` · call · `Command.add_arguments` — `parser.add_argument( "app_label", help="App label of the application to optimize the migration for.", )`
1161. `django/core/management/commands/optimizemigration.py:23:9` · call · `Command.add_arguments` — `parser.add_argument( "migration_name", help="Migration name to optimize the operations for." )`
1162. `django/core/management/commands/optimizemigration.py:26:9` · call · `Command.add_arguments` — `parser.add_argument( "--check", action="store_true", help="Exit with a non-zero status if the migration can be optimized.", )`
1163. `django/core/management/commands/optimizemigration.py:124:9` · call · `Command.handle` — `run_formatters([writer.path], stderr=self.stderr)`
1164. `django/core/management/commands/runserver.py:40:9` · call · `Command.add_arguments` — `parser.add_argument( "addrport", nargs="?", help="Optional port number, or ipaddr:port" )`
1165. `django/core/management/commands/runserver.py:43:9` · call · `Command.add_arguments` — `parser.add_argument( "--ipv6", "-6", action="store_true", dest="use_ipv6", help="Tells Django to use an IPv6 address.", )`
1166. `django/core/management/commands/runserver.py:50:9` · call · `Command.add_arguments` — `parser.add_argument( "--nothreading", action="store_false", dest="use_threading", help="Tells Django to NOT use threading.", )`
1167. `django/core/management/commands/runserver.py:56:9` · call · `Command.add_arguments` — `parser.add_argument( "--noreload", action="store_false", dest="use_reloader", help="Tells Django to NOT use the auto-reloader.", )`
1168. `django/core/management/commands/runserver.py:110:9` · call · `Command.handle` — `self.run(**options)`
1169. `django/core/management/commands/runserver.py:139:21` · call · `Command.inner_run` — `connections.all(initialized_only=True)`
1170. `django/core/management/commands/runserver.py:117:13` · call · `Command.run` — `autoreload.run_with_reloader(self.inner_run, **options)`
1171. `django/core/management/commands/runserver.py:119:13` · call · `Command.run` — `self.inner_run(None, **options)`
1172. `django/core/management/commands/runserver.py:134:13` · call · `Command.inner_run` — `self.check(**check_kwargs)`
1173. `django/core/management/commands/runserver.py:143:23` · call · `Command.inner_run` — `self.get_handler(*args, **options)`
1174. `django/core/management/commands/sendtestemail.py:16:9` · call · `Command.add_arguments` — `parser.add_argument( "email", nargs="*", help="One or more email addresses to send a test email to.", )`
1175. `django/core/management/commands/sendtestemail.py:21:9` · call · `Command.add_arguments` — `parser.add_argument( "--managers", action="store_true", help="Send a test email to the addresses specified in settings.MANAGERS.", )`
1176. `django/core/management/commands/sendtestemail.py:26:9` · call · `Command.add_arguments` — `parser.add_argument( "--admins", action="store_true", help="Send a test email to the addresses specified in settings.ADMINS.", )`
1177. `django/core/management/commands/shell.py:26:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-startup", action="store_true", help=( "When using plain Python, ignore the PYTHONSTARTUP environment " "variable and ~/.pythonrc.py script." ), )`
1178. `django/core/management/commands/shell.py:34:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-imports", action="store_true", help="Disable automatic imports of models.", )`
1179. `django/core/management/commands/shell.py:39:9` · call · `Command.add_arguments` — `parser.add_argument( "-i", "--interface", choices=self.shells, help=( "Specify an interactive interpreter interface. Available options: " '"ipython", "bpython", and "python"' ), )`
1180. `django/core/management/commands/shell.py:48:9` · call · `Command.add_arguments` — `parser.add_argument( "-c", "--command", help=( "Instead of opening an interactive shell, run a command as Django and " "exit." ), )`
1181. `django/core/management/commands/shell.py:71:28` · call · `Command.python` — `self.get_namespace(**options)`
1182. `django/core/management/commands/shell.py:122:9` · call · `Command.python` — `code.interact(local=imported_objects)`
1183. `django/core/management/commands/shell.py:240:9` · call · `Command.get_namespace` — `self.stdout.write(msg, self.style.SUCCESS, ending="\n\n")`
1184. `django/core/management/commands/shell.py:65:23` · call · `Command.bpython` — `self.get_namespace(**options)`
1185. `django/core/management/commands/shell.py:60:40` · call · `Command.ipython` — `self.get_namespace(**options)`
1186. `django/core/management/commands/shell.py:247:54` · call · `Command.handle` — `self.get_namespace(**options)`
1187. `django/core/management/commands/shell.py:257:52` · call · `Command.handle` — `self.get_namespace(**options)`
1188. `django/core/management/commands/showmigrations.py:14:9` · call · `Command.add_arguments` — `parser.add_argument( "app_label", nargs="*", help="App labels of applications to limit the output to.", )`
1189. `django/core/management/commands/showmigrations.py:30:9` · call · `Command.add_arguments` — `formats.add_argument( "--list", "-l", action="store_const", dest="format", const="list", help=( "Shows a list of all migrations and which are applied. " "With a verbosity level of 2 or above, the applied datetimes " "will be included." ), )`
1190. `django/core/management/commands/showmigrations.py:42:9` · call · `Command.add_arguments` — `formats.add_argument( "--plan", "-p", action="store_const", dest="format", const="plan", help=( "Shows all migrations in the order they will be applied. With a " "verbosity level of 2 or above all direct migration dependencies and " "reverse dependencies (run_before) will be included." ), )`
1191. `django/core/management/commands/showmigrations.py:55:9` · call · `Command.add_arguments` — `parser.set_defaults(format="list")`
1192. `django/core/management/commands/showmigrations.py:86:18` · call · `Command.show_list` — `MigrationLoader(connection, ignore_no_migrations=True)`
1193. `django/core/management/commands/sqlmigrate.py:13:9` · call · `Command.add_arguments` — `parser.add_argument( "app_label", help="App label of the application containing the migration." )`
1194. `django/core/management/commands/sqlmigrate.py:16:9` · call · `Command.add_arguments` — `parser.add_argument( "migration_name", help="Migration name to print the SQL for." )`
1195. `django/core/management/commands/sqlmigrate.py:28:9` · call · `Command.add_arguments` — `parser.add_argument( "--backwards", action="store_true", help="Creates SQL to unapply the migration, rather than to apply it", )`
1196. `django/core/management/commands/sqlmigrate.py:46:18` · call · `Command.handle` — `MigrationLoader(connection, replace_migrations=False)`
1197. `django/core/management/commands/sqlsequencereset.py:28:18` · call · `Command.handle_app_config` — `app_config.get_models(include_auto_created=True)`
1198. `django/core/management/commands/squashmigrations.py:23:9` · call · `Command.add_arguments` — `parser.add_argument( "app_label", help="App label of the application to squash migrations for.", )`
1199. `django/core/management/commands/squashmigrations.py:27:9` · call · `Command.add_arguments` — `parser.add_argument( "start_migration_name", nargs="?", help=( "Migrations will be squashed starting from and including this " "migration." ), )`
1200. `django/core/management/commands/squashmigrations.py:35:9` · call · `Command.add_arguments` — `parser.add_argument( "migration_name", help="Migrations will be squashed until and including this migration.", )`
1201. `django/core/management/commands/squashmigrations.py:39:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-optimize", action="store_true", help="Do not try to optimize the squashed operations.", )`
1202. `django/core/management/commands/squashmigrations.py:44:9` · call · `Command.add_arguments` — `parser.add_argument( "--noinput", "--no-input", action="store_false", dest="interactive", help="Tells Django to NOT prompt the user for input of any kind.", )`
1203. `django/core/management/commands/squashmigrations.py:51:9` · call · `Command.add_arguments` — `parser.add_argument( "--squashed-name", help="Sets the name of the new squashed migration.", )`
1204. `django/core/management/commands/squashmigrations.py:55:9` · call · `Command.add_arguments` — `parser.add_argument( "--no-header", action="store_false", dest="include_header", help="Do not add a header comment to the new squashed migration.", )`
1205. `django/core/management/commands/squashmigrations.py:224:9` · call · `Command.handle` — `run_formatters([writer.path], stderr=self.stderr)`
1206. `django/core/management/commands/test.py:27:9` · call · `Command.add_arguments` — `parser.add_argument( "args", metavar="test_label", nargs="*", help=( "Module paths to test; can be modulename, modulename.TestCase or " "modulename.TestCase.test_method" ), )`
1207. `django/core/management/commands/test.py:36:9` · call · `Command.add_arguments` — `parser.add_argument( "--noinput", "--no-input", action="store_false", dest="interactive", help="Tells Django to NOT prompt the user for input of any kind.", )`
1208. `django/core/management/commands/test.py:43:9` · call · `Command.add_arguments` — `parser.add_argument( "--testrunner", help="Tells Django to use specified test runner class instead of " "the one specified by the TEST_RUNNER setting.", )`
1209. `django/core/management/commands/test.py:61:23` · call · `Command.handle` — `TestRunner(**options)`
1210. `django/core/management/commands/testserver.py:12:9` · call · `Command.add_arguments` — `parser.add_argument( "args", metavar="fixture", nargs="*", help="Path(s) to fixtures to load before running the server.", )`
1211. `django/core/management/commands/testserver.py:18:9` · call · `Command.add_arguments` — `parser.add_argument( "--noinput", "--no-input", action="store_false", dest="interactive", help="Tells Django to NOT prompt the user for input of any kind.", )`
1212. `django/core/management/commands/testserver.py:25:9` · call · `Command.add_arguments` — `parser.add_argument( "--addrport", default="", help="Port number or ipaddr:port to run the server on.", )`
1213. `django/core/management/commands/testserver.py:30:9` · call · `Command.add_arguments` — `parser.add_argument( "--ipv6", "-6", action="store_true", dest="use_ipv6", help="Tells Django to use an IPv6 address.", )`
1214. `django/core/management/commands/testserver.py:48:9` · call · `Command.handle` — `call_command("loaddata", *fixture_labels, verbosity=verbosity)`
1215. `django/core/management/sql.py:11:14` · call · `sql_flush` — `connection.introspection.django_table_names( only_existing=True, include_views=False )`
1216. `django/core/management/sql.py:14:12` · call · `sql_flush` — `connection.ops.sql_flush( style, tables, reset_sequences=reset_sequences, allow_cascade=allow_cascade, )`
1217. `django/core/management/sql.py:32:9` · call · `emit_pre_migrate_signal` — `models.signals.pre_migrate.send( sender=app_config, app_config=app_config, verbosity=verbosity, interactive=interactive, using=db, **kwargs, )`
1218. `django/core/management/sql.py:52:9` · call · `emit_post_migrate_signal` — `models.signals.post_migrate.send( sender=app_config, app_config=app_config, verbosity=verbosity, interactive=interactive, using=db, **kwargs, )`
1219. `django/core/management/templates.py:47:9` · call · `TemplateCommand.add_arguments` — `parser.add_argument("name", help="Name of the application or project.")`
1220. `django/core/management/templates.py:48:9` · call · `TemplateCommand.add_arguments` — `parser.add_argument( "directory", nargs="?", help="Optional destination directory" )`
1221. `django/core/management/templates.py:51:9` · call · `TemplateCommand.add_arguments` — `parser.add_argument( "--template", help="The path or URL to load the template from." )`
1222. `django/core/management/templates.py:54:9` · call · `TemplateCommand.add_arguments` — `parser.add_argument( "--extension", "-e", dest="extensions", action="append", default=["py"], help='The file extension(s) to render (default: "py"). ' "Separate multiple extensions with commas, or use " "-e multiple times.", )`
1223. `django/core/management/templates.py:64:9` · call · `TemplateCommand.add_arguments` — `parser.add_argument( "--name", "-n", dest="files", action="append", default=[], help="The file name(s) to render. Separate multiple file names " "with commas, or use -n multiple times.", )`
1224. `django/core/management/templates.py:73:9` · call · `TemplateCommand.add_arguments` — `parser.add_argument( "--exclude", "-x", action="append", default=argparse.SUPPRESS, nargs="?", const="", help=( "The directory name(s) to exclude, in addition to .git and " "__pycache__. Can be used multiple times." ), )`
1225. `django/core/management/templates.py:232:9` · call · `TemplateCommand.handle` — `run_formatters([top_dir], **formatter_paths, stderr=self.stderr)`
1226. `django/core/management/templates.py:306:19` · call · `TemplateCommand.download` — `tempfile.mkdtemp(prefix=prefix, suffix="_download")`
1227. `django/core/management/templates.py:369:19` · call · `TemplateCommand.extract` — `tempfile.mkdtemp(prefix=prefix, suffix="_extract")`
1228. `django/core/management/templates.py:165:17` · call · `TemplateCommand.handle` — `os.makedirs(target_dir, exist_ok=True)`
1229. `django/core/management/utils.py:122:14` · call · `get_command_line_option` — `CommandParser(add_help=False, allow_abbrev=False)`
1230. `django/core/management/utils.py:123:5` · call · `get_command_line_option` — `parser.add_argument(option, dest="value")`
1231. `django/core/management/utils.py:29:9` · call · `popen_wrapper` — `p.stderr.decode(DEFAULT_LOCALE_ENCODING, errors="replace")`
1232. `django/core/management/utils.py:181:13` · call · `run_formatters` — `traceback.print_exc(file=stderr)`
1233. `django/core/paginator.py:103:16` · call · `Paginator._get_page` — `Page(*args, **kwargs)`
1234. `django/core/serializers/__init__.py:134:5` · call · `serialize` — `s.serialize(queryset, **options)`
1235. `django/core/serializers/__init__.py:146:12` · call · `deserialize` — `d(stream_or_string, **options)`
1236. `django/core/serializers/base.py:325:12` · call · `build_instance` — `Model(**data)`
1237. `django/core/serializers/base.py:265:9` · call · `DeserializedObject.save` — `models.Model.save_base(self.object, using=using, raw=True, **kwargs)`
1238. `django/core/serializers/base.py:316:15` · call · `build_instance` — `Model(**data)`
1239. `django/core/serializers/base.py:281:30` · call · `DeserializedObject.save_deferred_fields` — `deserialize_m2m_values( field, field_value, using, handle_forward_references=False )`
1240. `django/core/serializers/base.py:291:29` · call · `DeserializedObject.save_deferred_fields` — `deserialize_fk_value( field, field_value, using, handle_forward_references=False )`
1241. `django/core/serializers/python.py:91:28` · call · `Serializer.handle_m2m_field.queryset_iterator` — `query_set.iterator(chunk_size=chunk_size)`
1242. `django/core/serializers/pyyaml.py:61:9` · call · `Serializer.end_serialization` — `yaml.dump(self.objects, self.stream, Dumper=DjangoSafeDumper, **self.options)`
1243. `django/core/serializers/pyyaml.py:76:23` · call · `Deserializer.__init__` — `yaml.load(stream, Loader=SafeLoader)`
1244. `django/core/serializers/xml_serializer.py:110:25` · call · `Serializer.handle_field` — `json.dumps(value, cls=field.encoder)`
1245. `django/core/serializers/xml_serializer.py:185:28` · call · `Serializer.handle_m2m_field.queryset_iterator` — `query_set.iterator(chunk_size=chunk_size)`
1246. `django/core/serializers/xml_serializer.py:307:33` · call · `Deserializer._handle_object` — `json.loads(value, cls=field.decoder)`
1247. `django/core/servers/basehttp.py:270:13` · call · `run` — `httpd_cls(server_address, WSGIRequestHandler, ipv6=ipv6)`
1248. `django/core/servers/basehttp.py:213:9` · call · `WSGIRequestHandler.log_message` — `level(format, *args, extra=extra)`
1249. `django/core/servers/basehttp.py:163:17` · call · `ServerHandler.finish_response` — `deque(self.result, maxlen=0)`
1250. `django/core/servers/basehttp.py:193:17` · call · `WSGIRequestHandler.log_message` — `logger.error( "You're accessing the development server over HTTPS, but " "it only supports HTTP.", extra=extra, )`
1251. `django/core/signing.py:174:12` · call · `dumps` — `TimestampSigner(key=key, salt=salt)`
1252. `django/core/signing.py:192:12` · call · `loads` — `TimestampSigner( key=key, salt=salt, fallback_keys=fallback_keys )`
1253. `django/core/signing.py:149:16` · call · `JSONSerializer.dumps` — `json.dumps(obj, separators=(",", ":"))`
1254. `django/core/signing.py:267:19` · call · `Signer.unsign_object` — `self.unsign(signed_obj, **kwargs)`
1255. `django/core/signing.py:100:9` · call · `base64_hmac` — `salted_hmac(salt, value, key, algorithm=algorithm)`
1256. `django/core/validators.py:371:12` · call · `int_list_validator` — `RegexValidator(regexp, message=message, code=code)`
1257. `django/core/validators.py:55:19` · call · `RegexValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1258. `django/core/validators.py:120:19` · call · `DomainNameValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1259. `django/core/validators.py:122:19` · call · `DomainNameValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1260. `django/core/validators.py:165:19` · call · `URLValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1261. `django/core/validators.py:167:19` · call · `URLValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1262. `django/core/validators.py:171:19` · call · `URLValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1263. `django/core/validators.py:195:19` · call · `URLValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1264. `django/core/validators.py:248:19` · call · `EmailValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1265. `django/core/validators.py:253:19` · call · `EmailValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1266. `django/core/validators.py:258:19` · call · `EmailValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1267. `django/core/validators.py:396:19` · call · `BaseValidator.__call__` — `ValidationError(self.message, code=self.code, params=params)`
1268. `django/core/validators.py:670:19` · call · `ProhibitNullCharactersValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1269. `django/core/validators.py:177:19` · call · `URLValidator.__call__` — `ValidationError(self.message, code=self.code, params={"value": value})`
1270. `django/core/validators.py:463:23` · call · `StepValueValidator.__call__` — `ValidationError(self.message, code=self.code, params=params)`
1271. `django/core/validators.py:186:23` · call · `URLValidator.__call__` — `ValidationError( self.message, code=self.code, params={"value": value} )`
1272. `django/core/wsgi.py:12:5` · call · `get_wsgi_application` — `django.setup(set_prefix=False)`
1273. `django/db/__init__.py:48:17` · call · `reset_queries` — `connections.all(initialized_only=True)`
1274. `django/db/__init__.py:58:17` · call · `close_old_connections` — `connections.all(initialized_only=True)`
1275. `django/db/backends/base/base.py:63:28` · call · `BaseDatabaseWrapper.__init__` — `deque(maxlen=self.queries_limit)`
1276. `django/db/backends/base/client.py:28:9` · call · `BaseDatabaseClient.runshell` — `subprocess.run(args, env=env, check=True)`
1277. `django/db/backends/base/creation.py:96:9` · call · `BaseDatabaseCreation.create_test_db` — `call_command("createcachetable", database=self.connection.alias)`
1278. `django/db/backends/base/creation.py:156:14` · call · `BaseDatabaseCreation.deserialize_db_from_string` — `atomic(using=self.connection.alias)`
1279. `django/db/backends/base/creation.py:167:13` · call · `BaseDatabaseCreation.deserialize_db_from_string` — `self.connection.check_constraints(table_names=table_names)`
1280. `django/db/backends/base/creation.py:160:28` · call · `BaseDatabaseCreation.deserialize_db_from_string` — `serializers.deserialize( "json", data, using=self.connection.alias )`
1281. `django/db/backends/base/creation.py:141:40` · call · `BaseDatabaseCreation.serialize_db_to_string.get_objects` — `queryset.iterator(chunk_size=chunk_size)`
1282. `django/db/backends/base/introspection.py:110:35` · call · `BaseDatabaseIntrospection.django_table_names` — `self.table_names(include_views=include_views)`
1283. `django/db/backends/base/operations.py:224:9` · call · `BaseDatabaseOperations.field_cast_sql` — `warnings.warn( ( "DatabaseOperations.field_cast_sql() is deprecated use " "DatabaseOperations.lookup_cast() instead." ), RemovedInDjango60Warning, stacklevel=2, )`
1284. `django/db/backends/base/operations.py:598:16` · call · `BaseDatabaseOperations.adapt_json_value` — `json.dumps(value, cls=encoder)`
1285. `django/db/backends/base/operations.py:297:20` · call · `BaseDatabaseOperations.last_executed_query.to_string` — `force_str(s, strings_only=True, errors="replace")`
1286. `django/db/backends/base/operations.py:365:13` · call · `BaseDatabaseOperations.prepare_sql_script` — `sqlparse.format(statement, strip_comments=True)`
1287. `django/db/backends/base/operations.py:467:14` · call · `BaseDatabaseOperations.execute_sql_flush` — `transaction.atomic( using=self.connection.alias, savepoint=self.connection.features.can_rollback_ddl, )`
1288. `django/db/backends/base/operations.py:613:17` · call · `BaseDatabaseOperations.year_lookup_bounds_for_date_field` — `datetime.timedelta(days=1)`
1289. `django/db/backends/base/operations.py:634:17` · call · `BaseDatabaseOperations.year_lookup_bounds_for_datetime_field` — `datetime.timedelta(microseconds=1)`
1290. `django/db/backends/base/schema.py:44:9` · call · `_all_related_fields` — `model._meta._get_fields( forward=False, reverse=True, include_hidden=True, include_parents=False, )`
1291. `django/db/backends/base/schema.py:191:9` · call · `BaseDatabaseSchemaEditor.execute` — `logger.debug( "%s; (params %r)", sql, params, extra={"params": params, "sql": sql} )`
1292. `django/db/backends/base/schema.py:383:27` · call · `BaseDatabaseSchemaEditor.column_sql` — `field.db_parameters(connection=self.connection)`
1293. `django/db/backends/base/schema.py:442:17` · call · `BaseDatabaseSchemaEditor.db_default_sql` — `Query(model=field.model)`
1294. `django/db/backends/base/schema.py:443:20` · call · `BaseDatabaseSchemaEditor.db_default_sql` — `query.get_compiler(connection=self.connection)`
1295. `django/db/backends/base/schema.py:729:30` · call · `BaseDatabaseSchemaEditor.add_field` — `self.column_sql(model, field, include_default=True)`
1296. `django/db/backends/base/schema.py:736:21` · call · `BaseDatabaseSchemaEditor.add_field` — `field.db_parameters(connection=self.connection)`
1297. `django/db/backends/base/schema.py:851:25` · call · `BaseDatabaseSchemaEditor.alter_field` — `old_field.db_parameters(connection=self.connection)`
1298. `django/db/backends/base/schema.py:853:25` · call · `BaseDatabaseSchemaEditor.alter_field` — `new_field.db_parameters(connection=self.connection)`
1299. `django/db/backends/base/schema.py:1093:27` · call · `BaseDatabaseSchemaEditor._alter_field` — `old_field.db_type_suffix(connection=self.connection)`
1300. `django/db/backends/base/schema.py:1094:27` · call · `BaseDatabaseSchemaEditor._alter_field` — `new_field.db_type_suffix(connection=self.connection)`
1301. `django/db/backends/base/schema.py:1351:25` · call · `BaseDatabaseSchemaEditor._alter_column_default_sql` — `new_field.db_parameters(connection=self.connection)`
1302. `django/db/backends/base/schema.py:1386:25` · call · `BaseDatabaseSchemaEditor._alter_column_database_default_sql` — `new_field.db_parameters(connection=self.connection)`
1303. `django/db/backends/base/schema.py:1572:26` · call · `BaseDatabaseSchemaEditor._create_index_sql` — `self._get_index_tablespace_sql( model, fields, db_tablespace=db_tablespace )`
1304. `django/db/backends/base/schema.py:1627:16` · call · `BaseDatabaseSchemaEditor._index_columns` — `Columns(table, columns, self.quote_name, col_suffixes=col_suffixes)`
1305. `django/db/backends/base/schema.py:1726:16` · call · `BaseDatabaseSchemaEditor._create_fk_sql` — `Statement( self.sql_create_fk, table=table, name=name, column=column, to_table=to_table, to_column=to_column, deferrable=deferrable, )`
1306. `django/db/backends/base/schema.py:2011:28` · call · `BaseDatabaseSchemaEditor._delete_primary_key` — `self._constraint_names(model, primary_key=True)`
1307. `django/db/backends/base/schema.py:225:25` · call · `BaseDatabaseSchemaEditor.table_sql` — `field.db_parameters(connection=self.connection)`
1308. `django/db/backends/base/schema.py:229:31` · call · `BaseDatabaseSchemaEditor.table_sql` — `field.db_type_suffix(connection=self.connection)`
1309. `django/db/backends/base/schema.py:596:13` · call · `BaseDatabaseSchemaEditor.add_constraint` — `self.execute(sql, params=None)`
1310. `django/db/backends/base/schema.py:733:31` · call · `BaseDatabaseSchemaEditor.add_field` — `field.db_type_suffix(connection=self.connection)`
1311. `django/db/backends/base/schema.py:782:35` · call · `BaseDatabaseSchemaEditor.add_field` — `self._alter_column_default_sql( model, None, field, drop=True )`
1312. `django/db/backends/base/schema.py:821:24` · call · `BaseDatabaseSchemaEditor.remove_field` — `self._constraint_names(model, [field.column], foreign_key=True)`
1313. `django/db/backends/base/schema.py:958:24` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._constraint_names( model, [old_field.column], foreign_key=True )`
1314. `django/db/backends/base/schema.py:981:32` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._constraint_names( model, [old_field.column], unique=True, primary_key=False, exclude=meta_constraint_names, )`
1315. `django/db/backends/base/schema.py:1039:27` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._constraint_names( model, [old_field.column], index=True, type_=Index.suffix, exclude=meta_index_names, )`
1316. `django/db/backends/base/schema.py:1058:32` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._constraint_names( model, [old_field.column], check=True, exclude=meta_constraint_names, )`
1317. `django/db/backends/base/schema.py:1237:29` · call · `BaseDatabaseSchemaEditor._alter_field` — `new_rel.field.db_parameters(connection=self.connection)`
1318. `django/db/backends/base/schema.py:1240:33` · call · `BaseDatabaseSchemaEditor._alter_field` — `old_rel.field.db_parameters(connection=self.connection)`
1319. `django/db/backends/base/schema.py:1281:31` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._create_index_name( model._meta.db_table, [new_field.column], suffix="_check" )`
1320. `django/db/backends/base/schema.py:1290:35` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._alter_column_default_sql( model, old_field, new_field, drop=True )`
1321. `django/db/backends/base/schema.py:1316:29` · call · `BaseDatabaseSchemaEditor._alter_column_null_sql` — `new_field.db_parameters(connection=self.connection)`
1322. `django/db/backends/base/schema.py:1803:16` · call · `BaseDatabaseSchemaEditor._unique_sql` — `self._unique_supported( condition=condition, deferrable=deferrable, include=include, expressions=expressions, nulls_distinct=nulls_distinct, )`
1323. `django/db/backends/base/schema.py:1821:19` · call · `BaseDatabaseSchemaEditor._unique_sql` — `self._create_unique_sql( model, fields, name=name, condition=condition, include=include, opclasses=opclasses, expressions=expressions, nulls_distinct=nulls_distinct, )`
1324. `django/db/backends/base/schema.py:1855:16` · call · `BaseDatabaseSchemaEditor._create_unique_sql` — `self._unique_supported( condition=condition, deferrable=deferrable, include=include, expressions=expressions, nulls_distinct=nulls_distinct, )`
1325. `django/db/backends/base/schema.py:1870:20` · call · `BaseDatabaseSchemaEditor._create_unique_sql` — `self._unique_constraint_name(table, columns, quote=True)`
1326. `django/db/backends/base/schema.py:1878:23` · call · `BaseDatabaseSchemaEditor._create_unique_sql` — `self._index_columns( table, columns, col_suffixes=(), opclasses=opclasses )`
1327. `django/db/backends/base/schema.py:1916:16` · call · `BaseDatabaseSchemaEditor._delete_unique_sql` — `self._unique_supported( condition=condition, deferrable=deferrable, include=include, expressions=expressions, nulls_distinct=nulls_distinct, )`
1328. `django/db/backends/base/schema.py:375:19` · call · `BaseDatabaseSchemaEditor._iter_column_sql` — `self.connection.ops.tablespace_sql(tablespace, inline=True)`
1329. `django/db/backends/base/schema.py:644:26` · call · `BaseDatabaseSchemaEditor.alter_index_together` — `self._create_index_sql(model, fields=fields, suffix="_idx")`
1330. `django/db/backends/base/schema.py:665:17` · call · `BaseDatabaseSchemaEditor._delete_composed_index` — `self._unique_constraint_name(model._meta.db_table, columns, quote=False)`
1331. `django/db/backends/base/schema.py:817:12` · call · `BaseDatabaseSchemaEditor.remove_field` — `field.db_parameters(connection=self.connection)`
1332. `django/db/backends/base/schema.py:1015:32` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._constraint_names( new_rel.related_model, [new_rel.field.column], foreign_key=True )`
1333. `django/db/backends/base/schema.py:1223:26` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._create_index_sql(model, fields=[new_field])`
1334. `django/db/backends/base/schema.py:1498:13` · call · `BaseDatabaseSchemaEditor._create_index_name` — `names_digest(table_name, *column_names, length=8)`
1335. `django/db/backends/base/schema.py:1569:20` · call · `BaseDatabaseSchemaEditor._create_index_sql` — `Query(model, alias_cols=False)`
1336. `django/db/backends/base/schema.py:1582:24` · call · `BaseDatabaseSchemaEditor._create_index_sql.create_index_name` — `self._create_index_name(*args, **kwargs)`
1337. `django/db/backends/base/schema.py:1654:27` · call · `BaseDatabaseSchemaEditor._field_indexes_sql` — `self._create_index_sql(model, fields=[field])`
1338. `django/db/backends/base/schema.py:1738:36` · call · `BaseDatabaseSchemaEditor._fk_constraint_name.create_fk_name` — `self._create_index_name(*args, **kwargs)`
1339. `django/db/backends/base/schema.py:1864:20` · call · `BaseDatabaseSchemaEditor._create_unique_sql` — `Query(model, alias_cols=False)`
1340. `django/db/backends/base/schema.py:1121:17` · call · `BaseDatabaseSchemaEditor._alter_field` — `self._alter_column_database_default_sql( model, old_field, new_field, drop=True )`
1341. `django/db/backends/base/schema.py:1898:40` · call · `BaseDatabaseSchemaEditor._unique_constraint_name.create_unique_name` — `self._create_index_name(*args, **kwargs)`
1342. `django/db/backends/base/schema.py:2028:17` · call · `BaseDatabaseSchemaEditor._create_primary_key_sql` — `self._create_index_name( model._meta.db_table, [field.column], suffix="_pk" )`
1343. `django/db/backends/base/schema.py:522:43` · call · `BaseDatabaseSchemaEditor.create_model` — `field.db_parameters( connection=self.connection )`
1344. `django/db/backends/mysql/base.py:256:22` · call · `DatabaseWrapper.get_new_connection` — `Database.connect(**conn_params)`
1345. `django/db/backends/mysql/creation.py:77:14` · call · `DatabaseCreation._clone_db` — `subprocess.Popen( dump_cmd, stdout=subprocess.PIPE, env=dump_env )`
1346. `django/db/backends/mysql/creation.py:80:18` · call · `DatabaseCreation._clone_db` — `subprocess.Popen( load_cmd, stdin=dump_proc.stdout, stdout=subprocess.DEVNULL, env=load_env, )`
1347. `django/db/backends/mysql/introspection.py:150:32` · call · `DatabaseIntrospection.get_table_description` — `InfoLine(*line)`
1348. `django/db/backends/mysql/operations.py:282:16` · call · `DatabaseOperations.adapt_timefield_value` — `value.isoformat(timespec="microseconds")`
1349. `django/db/backends/mysql/schema.py:217:9` · call · `DatabaseSchemaEditor._delete_composed_index` — `self._create_missing_fk_index(model, fields=fields)`
1350. `django/db/backends/mysql/schema.py:272:25` · call · `DatabaseSchemaEditor._alter_column_null_sql` — `new_field.db_parameters(connection=self.connection)`
1351. `django/db/backends/mysql/schema.py:133:13` · call · `DatabaseSchemaEditor.remove_constraint` — `self._create_missing_fk_index( model, fields=constraint.fields, expressions=constraint.expressions, )`
1352. `django/db/backends/mysql/schema.py:213:21` · call · `DatabaseSchemaEditor._create_missing_fk_index` — `self._create_index_sql(model, fields=[first_field], suffix="")`
1353. `django/db/backends/mysql/validation.py:9:23` · call · `DatabaseValidation.check` — `self._check_sql_mode(**kwargs)`
1354. `django/db/backends/oracle/base.py:510:19` · call · `FormatStylePlaceholderCursor._get_decimal_converter` — `decimal.Context(prec=precision)`
1355. `django/db/backends/oracle/base.py:630:25` · call · `FormatStylePlaceholderCursor.execute` — `self._fix_for_params(query, params, unify_by_values=True)`
1356. `django/db/backends/oracle/base.py:281:13` · call · `DatabaseWrapper.close_pool` — `self.pool.close(force=True)`
1357. `django/db/backends/oracle/base.py:542:20` · call · `FormatStylePlaceholderCursor._output_type_handler` — `cursor.var( Database.STRING, size=255, arraysize=cursor.arraysize, outconverter=outconverter, )`
1358. `django/db/backends/oracle/base.py:659:32` · call · `FormatStylePlaceholderCursor.var` — `self.cursor.var(*args)`
1359. `django/db/backends/oracle/base.py:662:32` · call · `FormatStylePlaceholderCursor.arrayvar` — `self.cursor.arrayvar(*args)`
1360. `django/db/backends/oracle/base.py:551:20` · call · `FormatStylePlaceholderCursor._output_type_handler` — `cursor.var(Database.DB_TYPE_NCLOB, arraysize=cursor.arraysize)`
1361. `django/db/backends/oracle/base.py:568:17` · call · `FormatStylePlaceholderCursor._guess_input_sizes` — `self.setinputsizes(**sizes)`
1362. `django/db/backends/oracle/base.py:577:17` · call · `FormatStylePlaceholderCursor._guess_input_sizes` — `self.setinputsizes(*sizes)`
1363. `django/db/backends/oracle/creation.py:27:16` · call · `DatabaseCreation._maindb_connection` — `DatabaseWrapper(settings_dict, alias=self.connection.alias)`
1364. `django/db/backends/oracle/creation.py:395:16` · call · `DatabaseCreation._test_database_name` — `self._test_settings_get("NAME", prefixed="NAME")`
1365. `django/db/backends/oracle/creation.py:398:16` · call · `DatabaseCreation._test_database_create` — `self._test_settings_get("CREATE_DB", default=True)`
1366. `django/db/backends/oracle/creation.py:401:16` · call · `DatabaseCreation._test_user_create` — `self._test_settings_get("CREATE_USER", default=True)`
1367. `django/db/backends/oracle/creation.py:404:16` · call · `DatabaseCreation._test_database_user` — `self._test_settings_get("USER", prefixed="USER")`
1368. `django/db/backends/oracle/creation.py:414:16` · call · `DatabaseCreation._test_database_tblspace` — `self._test_settings_get("TBLSPACE", prefixed="USER")`
1369. `django/db/backends/oracle/creation.py:424:16` · call · `DatabaseCreation._test_database_tblspace_datafile` — `self._test_settings_get("DATAFILE", default=tblspace)`
1370. `django/db/backends/oracle/creation.py:428:16` · call · `DatabaseCreation._test_database_tblspace_tmp_datafile` — `self._test_settings_get("DATAFILE_TMP", default=tblspace)`
1371. `django/db/backends/oracle/creation.py:431:16` · call · `DatabaseCreation._test_database_tblspace_maxsize` — `self._test_settings_get("DATAFILE_MAXSIZE", default="500M")`
1372. `django/db/backends/oracle/creation.py:434:16` · call · `DatabaseCreation._test_database_tblspace_tmp_maxsize` — `self._test_settings_get("DATAFILE_TMP_MAXSIZE", default="500M")`
1373. `django/db/backends/oracle/creation.py:437:16` · call · `DatabaseCreation._test_database_tblspace_size` — `self._test_settings_get("DATAFILE_SIZE", default="50M")`
1374. `django/db/backends/oracle/creation.py:440:16` · call · `DatabaseCreation._test_database_tblspace_tmp_size` — `self._test_settings_get("DATAFILE_TMP_SIZE", default="50M")`
1375. `django/db/backends/oracle/creation.py:443:16` · call · `DatabaseCreation._test_database_tblspace_extsize` — `self._test_settings_get("DATAFILE_EXTSIZE", default="25M")`
1376. `django/db/backends/oracle/creation.py:446:16` · call · `DatabaseCreation._test_database_tblspace_tmp_extsize` — `self._test_settings_get("DATAFILE_TMP_EXTSIZE", default="25M")`
1377. `django/db/backends/oracle/creation.py:449:16` · call · `DatabaseCreation._test_database_oracle_managed_files` — `self._test_settings_get("ORACLE_MANAGED_FILES", default=False)`
1378. `django/db/backends/oracle/creation.py:352:13` · call · `DatabaseCreation._execute_allow_fail_statements` — `self._execute_statements( cursor, statements, parameters, verbosity, allow_quiet_fail=allow_quiet_fail, )`
1379. `django/db/backends/oracle/operations.py:468:16` · call · `DatabaseOperations._foreign_key_constraints` — `lru_cache(maxsize=512)`
1380. `django/db/backends/oracle/operations.py:481:46` · call · `DatabaseOperations.sql_flush` — `self._foreign_key_constraints( table, recursive=allow_cascade )`
1381. `django/db/backends/oracle/oracledb_any.py:13:9` · call · `(module)` — `warnings.warn( "cx_Oracle is deprecated. Use oracledb instead.", RemovedInDjango60Warning, stacklevel=2, )`
1382. `django/db/backends/oracle/schema.py:90:17` · call · `DatabaseSchemaEditor.alter_field` — `self._delete_primary_key(model, strict=True)`
1383. `django/db/backends/oracle/schema.py:95:17` · call · `DatabaseSchemaEditor.alter_field` — `self._delete_primary_key(model, strict=True)`
1384. `django/db/backends/postgresql/base.py:332:26` · call · `DatabaseWrapper.get_new_connection` — `self.Database.connect(**conn_params)`
1385. `django/db/backends/postgresql/base.py:425:26` · call · `DatabaseWrapper.create_cursor` — `self.connection.cursor( name, scrollable=False, withhold=self.connection.autocommit )`
1386. `django/db/backends/postgresql/base.py:607:24` · call · `CursorDebugWrapper.copy_expert` — `self.cursor.copy_expert(sql, file, *args)`
1387. `django/db/backends/postgresql/base.py:611:24` · call · `CursorDebugWrapper.copy_to` — `self.cursor.copy_to(file, table, *args, **kwargs)`
1388. `django/db/backends/postgresql/creation.py:67:23` · call · `DatabaseCreation._clone_test_db` — `self._get_database_create_suffix(template=source_database_name)`
1389. `django/db/backends/postgresql/introspection.py:74:13` · call · `DatabaseIntrospection.get_table_list` — `TableInfo(*row)`
1390. `django/db/backends/postgresql/operations.py:24:12` · call · `get_json_dumps` — `partial(json.dumps, cls=encoder)`
1391. `django/db/backends/postgresql/psycopg_any.py:35:20` · call · `BaseTzLoader.load` — `res.replace(tzinfo=self.timezone)`
1392. `django/db/backends/postgresql/schema.py:88:19` · call · `DatabaseSchemaEditor._create_like_index_sql` — `field.db_type(connection=self.connection)`
1393. `django/db/backends/postgresql/schema.py:157:25` · call · `DatabaseSchemaEditor._alter_column_type_sql` — `old_field.db_parameters(connection=self.connection)`
1394. `django/db/backends/postgresql/schema.py:160:26` · call · `DatabaseSchemaEditor._alter_column_type_sql` — `self._create_index_name( model._meta.db_table, [old_field.column], suffix="_like" )`
1395. `django/db/backends/postgresql/schema.py:300:31` · call · `DatabaseSchemaEditor._alter_field` — `self._create_index_name( model._meta.db_table, [old_field.column], suffix="_like" )`
1396. `django/db/backends/postgresql/schema.py:307:20` · call · `DatabaseSchemaEditor._index_columns` — `IndexColumns( table, columns, self.quote_name, col_suffixes=col_suffixes, opclasses=opclasses, )`
1397. `django/db/backends/postgresql/schema.py:318:13` · call · `DatabaseSchemaEditor.add_index` — `index.create_sql(model, self, concurrently=concurrently)`
1398. `django/db/backends/postgresql/schema.py:322:22` · call · `DatabaseSchemaEditor.remove_index` — `index.remove_sql(model, self, concurrently=concurrently)`
1399. `django/db/backends/postgresql/schema.py:107:24` · call · `DatabaseSchemaEditor._create_like_index_sql` — `self._create_index_sql( model, fields=[field], suffix="_like", opclasses=["varchar_pattern_ops"], )`
1400. `django/db/backends/postgresql/schema.py:114:24` · call · `DatabaseSchemaEditor._create_like_index_sql` — `self._create_index_sql( model, fields=[field], suffix="_like", opclasses=["text_pattern_ops"], )`
1401. `django/db/backends/sqlite3/_functions.py:41:37` · call · `register` — `functools.partial( connection.create_function, deterministic=True, )`
1402. `django/db/backends/sqlite3/base.py:206:16` · call · `DatabaseWrapper.get_new_connection` — `Database.connect(**conn_params)`
1403. `django/db/backends/sqlite3/base.py:219:16` · call · `DatabaseWrapper.create_cursor` — `self.connection.cursor(factory=SQLiteCursorWrapper)`
1404. `django/db/backends/sqlite3/base.py:359:17` · call · `SQLiteCursorWrapper.execute` — `self.convert_query(query, param_names=param_names)`
1405. `django/db/backends/sqlite3/base.py:370:17` · call · `SQLiteCursorWrapper.executemany` — `self.convert_query(query, param_names=param_names)`
1406. `django/db/backends/sqlite3/creation.py:105:25` · call · `DatabaseCreation._clone_test_db` — `sqlite3.connect(target_database_name, uri=True)`
1407. `django/db/backends/sqlite3/creation.py:148:25` · call · `DatabaseCreation.setup_worker_connection` — `sqlite3.connect(connection_str, uri=True)`
1408. `django/db/backends/sqlite3/operations.py:230:16` · call · `DatabaseOperations._references_graph` — `lru_cache(maxsize=512)`
1409. `django/db/backends/sqlite3/operations.py:338:26` · call · `DatabaseOperations.get_decimalfield_converter` — `decimal.Context(prec=15)`
1410. `django/db/backends/sqlite3/schema.py:264:9` · call · `DatabaseSchemaEditor._remake_table` — `self.delete_model(model, handle_autom2m=False)`
1411. `django/db/backends/sqlite3/schema.py:388:9` · call · `DatabaseSchemaEditor._alter_field` — `self._remake_table(model, alter_fields=[(old_field, new_field)])`
1412. `django/db/backends/sqlite3/schema.py:356:13` · call · `DatabaseSchemaEditor.remove_field` — `self._remake_table(model, delete_field=field)`
1413. `django/db/backends/sqlite3/schema.py:326:13` · call · `DatabaseSchemaEditor.add_field` — `self._remake_table(model, create_field=field)`
1414. `django/db/backends/sqlite3/schema.py:354:16` · call · `DatabaseSchemaEditor.remove_field` — `field.db_parameters(connection=self.connection)`
1415. `django/db/backends/utils.py:296:14` · call · `truncate_name` — `names_digest(name, length=hash_len)`
1416. `django/db/backends/utils.py:309:9` · call · `names_digest` — `md5(usedforsecurity=False)`
1417. `django/db/backends/utils.py:79:16` · call · `CursorWrapper.execute` — `self._execute_with_wrappers( sql, params, many=False, executor=self._execute )`
1418. `django/db/backends/utils.py:84:16` · call · `CursorWrapper.executemany` — `self._execute_with_wrappers( sql, param_list, many=True, executor=self._executemany )`
1419. `django/db/backends/utils.py:67:13` · call · `CursorWrapper.callproc` — `warnings.warn(self.APPS_NOT_READY_WARNING_MSG, category=RuntimeWarning)`
1420. `django/db/backends/utils.py:98:13` · call · `CursorWrapper._execute` — `warnings.warn(self.APPS_NOT_READY_WARNING_MSG, category=RuntimeWarning)`
1421. `django/db/backends/utils.py:111:13` · call · `CursorWrapper._executemany` — `warnings.warn(self.APPS_NOT_READY_WARNING_MSG, category=RuntimeWarning)`
1422. `django/db/backends/utils.py:121:14` · call · `CursorDebugWrapper.execute` — `self.debug_sql(sql, params, use_last_executed_query=True)`
1423. `django/db/backends/utils.py:125:14` · call · `CursorDebugWrapper.executemany` — `self.debug_sql(sql, param_list, many=True)`
1424. `django/db/backends/utils.py:151:13` · call · `CursorDebugWrapper.debug_sql` — `logger.debug( "(%.3f) %s; args=%s; alias=%s", duration, sql, params, self.db.alias, extra={ "duration": duration, "sql": sql, "params": params, "alias": self.db.alias, }, )`
1425. `django/db/backends/utils.py:181:13` · call · `debug_transaction` — `logger.debug( "(%.3f) %s; args=%s; alias=%s", duration, sql, None, connection.alias, extra={ "duration": duration, "sql": sql, "alias": connection.alias, }, )`
1426. `django/db/migrations/autodetector.py:1159:13` · call · `MigrationAutodetector._generate_added_field` — `operations.AddField( model_name=model_name, name=field_name, field=field, preserve_default=preserve_default, )`
1427. `django/db/migrations/autodetector.py:1178:13` · call · `MigrationAutodetector._generate_removed_field` — `operations.RemoveField( model_name=model_name, name=field_name, )`
1428. `django/db/migrations/autodetector.py:887:17` · call · `MigrationAutodetector.generate_created_proxies` — `operations.CreateModel( name=model_state.name, fields=[], options=model_state.options, bases=model_state.bases, managers=model_state.managers, )`
1429. `django/db/migrations/autodetector.py:987:17` · call · `MigrationAutodetector.generate_deleted_models` — `operations.DeleteModel( name=model_state.name, )`
1430. `django/db/migrations/autodetector.py:1001:17` · call · `MigrationAutodetector.generate_deleted_proxies` — `operations.DeleteModel( name=model_state.name, )`
1431. `django/db/migrations/autodetector.py:1096:17` · call · `MigrationAutodetector.generate_renamed_fields` — `operations.RenameField( model_name=model_name, old_name=rem_field_name, new_name=field_name, )`
1432. `django/db/migrations/autodetector.py:765:21` · call · `MigrationAutodetector.generate_created_models` — `operations.AddField( model_name=model_name, name=name, field=field, )`
1433. `django/db/migrations/autodetector.py:776:21` · call · `MigrationAutodetector.generate_created_models` — `operations.AlterOrderWithRespectTo( name=model_name, order_with_respect_to=order_with_respect_to, )`
1434. `django/db/migrations/autodetector.py:806:21` · call · `MigrationAutodetector.generate_created_models` — `operations.AddIndex( model_name=model_name, index=index, )`
1435. `django/db/migrations/autodetector.py:815:21` · call · `MigrationAutodetector.generate_created_models` — `operations.AddConstraint( model_name=model_name, constraint=constraint, )`
1436. `django/db/migrations/autodetector.py:824:21` · call · `MigrationAutodetector.generate_created_models` — `operations.AlterUniqueTogether( name=model_name, unique_together=unique_together, )`
1437. `django/db/migrations/autodetector.py:929:21` · call · `MigrationAutodetector.generate_deleted_models` — `operations.AlterUniqueTogether( name=model_name, unique_together=None, )`
1438. `django/db/migrations/autodetector.py:938:21` · call · `MigrationAutodetector.generate_deleted_models` — `operations.RemoveField( model_name=model_name, name=name, )`
1439. `django/db/migrations/autodetector.py:1088:21` · call · `MigrationAutodetector.generate_renamed_fields` — `operations.AlterField( model_name=model_name, name=rem_field_name, field=altered_field, )`
1440. `django/db/migrations/autodetector.py:1419:21` · call · `MigrationAutodetector.generate_added_indexes` — `operations.AddIndex( model_name=model_name, index=index, )`
1441. `django/db/migrations/autodetector.py:1431:21` · call · `MigrationAutodetector.generate_removed_indexes` — `operations.RemoveIndex( model_name=model_name, name=index.name, )`
1442. `django/db/migrations/autodetector.py:1444:21` · call · `MigrationAutodetector.generate_renamed_indexes` — `operations.RenameIndex( model_name=model_name, new_name=new_index_name, old_name=old_index_name, old_fields=old_fields, )`
1443. `django/db/migrations/autodetector.py:1524:21` · call · `MigrationAutodetector.generate_added_constraints` — `operations.AddConstraint( model_name=model_name, constraint=constraint, )`
1444. `django/db/migrations/autodetector.py:1539:21` · call · `MigrationAutodetector.generate_removed_constraints` — `operations.RemoveConstraint( model_name=model_name, name=constraint.name, )`
1445. `django/db/migrations/autodetector.py:1754:21` · call · `MigrationAutodetector.generate_altered_db_table` — `operations.AlterModelTable( name=model_name, table=new_db_table_name, )`
1446. `django/db/migrations/autodetector.py:1776:21` · call · `MigrationAutodetector.generate_altered_db_table_comment` — `operations.AlterModelTableComment( name=model_name, table_comment=new_db_table_comment, )`
1447. `django/db/migrations/autodetector.py:1816:21` · call · `MigrationAutodetector.generate_altered_options` — `operations.AlterModelOptions( name=model_name, options=new_options, )`
1448. `django/db/migrations/autodetector.py:1866:21` · call · `MigrationAutodetector.generate_altered_managers` — `operations.AlterModelManagers( name=model_name, managers=new_model_state.managers, )`
1449. `django/db/migrations/autodetector.py:1311:25` · call · `MigrationAutodetector.generate_altered_fields` — `operations.AlterField( model_name=model_name, name=field_name, field=field, preserve_default=preserve_default, )`
1450. `django/db/migrations/autodetector.py:841:29` · call · `MigrationAutodetector.generate_created_models` — `operations.AlterField( model_name=related_model_state.name, name=related_field_name, field=related_field, )`
1451. `django/db/migrations/autodetector.py:613:33` · call · `MigrationAutodetector.generate_renamed_models` — `operations.RenameModel( old_name=rem_model_state.name, new_name=model_state.name, )`
1452. `django/db/migrations/executor.py:78:17` · call · `MigrationExecutor._create_project_state` — `ProjectState(real_apps=self.loader.unmigrated_apps)`
1453. `django/db/migrations/executor.py:341:27` · call · `MigrationExecutor.detect_soft_applied` — `self.loader.project_state( (migration.app_label, migration.name), at_end=True )`
1454. `django/db/migrations/executor.py:105:24` · call · `MigrationExecutor.migrate` — `self._create_project_state(with_applied_migrations=False)`
1455. `django/db/migrations/executor.py:122:25` · call · `MigrationExecutor.migrate` — `self._create_project_state(with_applied_migrations=True)`
1456. `django/db/migrations/executor.py:167:25` · call · `MigrationExecutor._migrate_all_forwards` — `self.apply_migration( state, migration, fake=fake, fake_initial=fake_initial )`
1457. `django/db/migrations/executor.py:208:25` · call · `MigrationExecutor._migrate_all_backwards` — `migration.mutate_state(state, preserve=True)`
1458. `django/db/migrations/executor.py:279:18` · call · `MigrationExecutor.unapply_migration` — `self.connection.schema_editor( atomic=migration.atomic )`
1459. `django/db/migrations/executor.py:308:17` · call · `MigrationExecutor.check_replacements` — `self.recorder.record_applied(*key)`
1460. `django/db/migrations/executor.py:91:21` · call · `MigrationExecutor._create_project_state` — `migration.mutate_state(state, preserve=False)`
1461. `django/db/migrations/executor.py:135:21` · call · `MigrationExecutor.migrate` — `self._migrate_all_forwards( state, plan, full_plan, fake=fake, fake_initial=fake_initial )`
1462. `django/db/migrations/executor.py:141:21` · call · `MigrationExecutor.migrate` — `self._migrate_all_backwards(plan, full_plan, fake=fake)`
1463. `django/db/migrations/executor.py:214:17` · call · `MigrationExecutor._migrate_all_backwards` — `migration.mutate_state(state, preserve=False)`
1464. `django/db/migrations/executor.py:252:22` · call · `MigrationExecutor.apply_migration` — `self.connection.schema_editor( atomic=migration.atomic )`
1465. `django/db/migrations/executor.py:325:24` · call · `MigrationExecutor.detect_soft_applied.should_skip_detecting_model` — `router.allow_migrate( self.connection.alias, migration.app_label, model_name=model._meta.model_name, )`
1466. `django/db/migrations/executor.py:51:28` · call · `MigrationExecutor.migration_plan` — `self.migration_plan(targets, clean_start=clean_start)`
1467. `django/db/migrations/executor.py:134:25` · call · `MigrationExecutor.migrate` — `self._create_project_state(with_applied_migrations=True)`
1468. `django/db/migrations/executor.py:234:25` · call · `MigrationExecutor._migrate_all_backwards` — `migration.mutate_state(state, preserve=False)`
1469. `django/db/migrations/graph.py:60:15` · call · `DummyNode.raise_error` — `NodeNotFoundError(self.error_message, self.key, origin=self.origin)`
1470. `django/db/migrations/graph.py:327:25` · call · `MigrationGraph.make_state` — `ProjectState(real_apps=real_apps)`
1471. `django/db/migrations/loader.py:361:16` · call · `MigrationLoader.project_state` — `self.graph.make_state( nodes=nodes, at_end=at_end, real_apps=self.unmigrated_apps )`
1472. `django/db/migrations/loader.py:207:17` · call · `MigrationLoader.add_internal_dependencies` — `self.graph.add_dependency(migration, key, parent, skip_validation=True)`
1473. `django/db/migrations/loader.py:216:17` · call · `MigrationLoader.add_external_dependencies` — `self.graph.add_dependency(migration, key, parent, skip_validation=True)`
1474. `django/db/migrations/loader.py:220:17` · call · `MigrationLoader.add_external_dependencies` — `self.graph.add_dependency(migration, child, key, skip_validation=True)`
1475. `django/db/migrations/loader.py:373:18` · call · `MigrationLoader.collect_sql` — `self.connection.schema_editor( collect_sql=True, atomic=migration.atomic )`
1476. `django/db/migrations/loader.py:377:29` · call · `MigrationLoader.collect_sql` — `self.project_state( (migration.app_label, migration.name), at_end=False )`
1477. `django/db/migrations/loader.py:381:29` · call · `MigrationLoader.collect_sql` — `migration.apply(state, schema_editor, collect_sql=True)`
1478. `django/db/migrations/loader.py:383:29` · call · `MigrationLoader.collect_sql` — `migration.unapply(state, schema_editor, collect_sql=True)`
1479. `django/db/migrations/operations/fields.py:137:21` · call · `AddField.reduce` — `AddField( model_name=self.model_name, name=operation.name, field=operation.field, )`
1480. `django/db/migrations/operations/fields.py:267:17` · call · `AlterField.reduce` — `AlterField( model_name=self.model_name, name=operation.new_name, field=self.field, )`
1481. `django/db/migrations/operations/fields.py:147:21` · call · `AddField.reduce` — `AddField( model_name=self.model_name, name=operation.new_name, field=self.field, )`
1482. `django/db/migrations/operations/models.py:1110:35` · call · `RenameIndex.database_forwards` — `schema_editor._constraint_names( from_model, column_names=columns, index=True, unique=False, )`
1483. `django/db/migrations/operations/models.py:531:17` · call · `RenameModel.database_forwards` — `schema_editor._alter_many_to_many( new_model, old_field, new_field, strict=False, )`
1484. `django/db/migrations/operations/models.py:1087:17` · call · `RenameIndex.state_forwards` — `models.Index(fields=self.old_fields, name=self.new_name)`
1485. `django/db/migrations/operations/models.py:1187:17` · call · `RenameIndex.reduce` — `RenameIndex( self.model_name, new_name=operation.new_name, old_name=self.old_name, old_fields=self.old_fields, )`
1486. `django/db/migrations/operations/models.py:160:17` · call · `CreateModel.reduce` — `CreateModel( operation.new_name, fields=self.fields, options=self.options, bases=self.bases, managers=self.managers, )`
1487. `django/db/migrations/operations/models.py:510:29` · call · `RenameModel.database_forwards` — `to_state.apps.get_model(*related_key)`
1488. `django/db/migrations/operations/models.py:177:17` · call · `CreateModel.reduce` — `CreateModel( self.name, fields=self.fields, options=options, bases=self.bases, managers=self.managers, )`
1489. `django/db/migrations/operations/models.py:190:17` · call · `CreateModel.reduce` — `CreateModel( self.name, fields=self.fields, options=self.options, bases=self.bases, managers=operation.managers, )`
1490. `django/db/migrations/operations/models.py:511:28` · call · `RenameModel.database_forwards` — `to_state.apps.get_model(*related_key)`
1491. `django/db/migrations/operations/special.py:105:12` · call · `RunSQL.database_forwards` — `router.allow_migrate( schema_editor.connection.alias, app_label, **self.hints )`
1492. `django/db/migrations/operations/special.py:113:12` · call · `RunSQL.database_backwards` — `router.allow_migrate( schema_editor.connection.alias, app_label, **self.hints )`
1493. `django/db/migrations/operations/special.py:189:12` · call · `RunPython.database_forwards` — `router.allow_migrate( schema_editor.connection.alias, app_label, **self.hints )`
1494. `django/db/migrations/operations/special.py:201:12` · call · `RunPython.database_backwards` — `router.allow_migrate( schema_editor.connection.alias, app_label, **self.hints )`
1495. `django/db/migrations/operations/special.py:131:17` · call · `RunSQL._run_sql` — `schema_editor.execute(sql, params=params)`
1496. `django/db/migrations/operations/special.py:135:17` · call · `RunSQL._run_sql` — `schema_editor.execute(statement, params=None)`
1497. `django/db/migrations/questioner.py:113:9` · call · `InteractiveMigrationQuestioner._choice_input` — `self.prompt_output.write("Select an option: ", ending="")`
1498. `django/db/migrations/questioner.py:105:13` · call · `InteractiveMigrationQuestioner._boolean_input` — `self.prompt_output.write("Please answer yes or no: ", ending="")`
1499. `django/db/migrations/questioner.py:126:13` · call · `InteractiveMigrationQuestioner._choice_input` — `self.prompt_output.write("Please select a valid option: ", ending="")`
1500. `django/db/migrations/questioner.py:152:13` · call · `InteractiveMigrationQuestioner._ask_default` — `self.prompt_output.write(prompt, ending="")`
1501. `django/db/migrations/questioner.py:272:24` · call · `InteractiveMigrationQuestioner.ask_auto_now_add_addition` — `self._ask_default(default="timezone.now")`
1502. `django/db/migrations/recorder.py:102:9` · call · `MigrationRecorder.record_applied` — `self.migration_qs.create(app=app, name=name)`
1503. `django/db/migrations/recorder.py:33:23` · call · `MigrationRecorder.Migration.Migration` — `models.CharField(max_length=255)`
1504. `django/db/migrations/recorder.py:34:24` · call · `MigrationRecorder.Migration.Migration` — `models.CharField(max_length=255)`
1505. `django/db/migrations/recorder.py:35:27` · call · `MigrationRecorder.Migration.Migration` — `models.DateTimeField(default=now)`
1506. `django/db/migrations/recorder.py:107:9` · call · `MigrationRecorder.record_unapplied` — `self.migration_qs.filter(app=app, name=name)`
1507. `django/db/migrations/serializer.py:257:27` · call · `OperationSerializer.serialize` — `OperationWriter(self.value, indentation=0)`
1508. `django/db/migrations/state.py:41:14` · call · `_get_related_models` — `m._meta.get_fields(include_parents=True, include_hidden=True)`
1509. `django/db/migrations/state.py:176:9` · call · `ProjectState.rename_model` — `self.reload_models(to_reload, delay=True)`
1510. `django/db/migrations/state.py:179:9` · call · `ProjectState.rename_model` — `self.reload_model(app_label, new_name_lower, delay=True)`
1511. `django/db/migrations/state.py:188:9` · call · `ProjectState.alter_model_options` — `self.reload_model(app_label, model_name, delay=True)`
1512. `django/db/migrations/state.py:196:9` · call · `ProjectState.remove_model_options` — `self.reload_model(app_label, model_name, delay=True)`
1513. `django/db/migrations/state.py:201:9` · call · `ProjectState.alter_model_managers` — `self.reload_model(app_label, model_name, delay=True)`
1514. `django/db/migrations/state.py:206:9` · call · `ProjectState._append_option` — `self.reload_model(app_label, model_name, delay=True)`
1515. `django/db/migrations/state.py:212:9` · call · `ProjectState._remove_option` — `self.reload_model(app_label, model_name, delay=True)`
1516. `django/db/migrations/state.py:220:9` · call · `ProjectState._alter_option` — `self.reload_model(app_label, model_name, delay=True)`
1517. `django/db/migrations/state.py:240:9` · call · `ProjectState.rename_index` — `self.reload_model(app_label, model_name, delay=True)`
1518. `django/db/migrations/state.py:266:9` · call · `ProjectState.add_field` — `self.reload_model(*model_key, delay=delay)`
1519. `django/db/migrations/state.py:276:9` · call · `ProjectState.remove_field` — `self.reload_model(*model_key, delay=delay)`
1520. `django/db/migrations/state.py:302:9` · call · `ProjectState.alter_field` — `self.reload_model(*model_key, delay=delay)`
1521. `django/db/migrations/state.py:368:9` · call · `ProjectState.rename_field` — `self.reload_model(*model_key, delay=delay)`
1522. `django/db/migrations/state.py:468:28` · call · `ProjectState.update_model_field_relation` — `resolve_relation(model, *model_key)`
1523. `django/db/migrations/state.py:595:22` · call · `ProjectState.from_apps` — `apps.get_models(include_swapped=True)`
1524. `django/db/migrations/state.py:658:18` · call · `StateApps.__init__` — `_check_lazy_references(self, ignore=ignore)`
1525. `django/db/migrations/state.py:124:13` · call · `ProjectState.add_model` — `self.reload_model(*model_key)`
1526. `django/db/migrations/state.py:137:13` · call · `ProjectState.remove_model` — `self.apps.unregister_model(*model_key)`
1527. `django/db/migrations/state.py:636:41` · call · `StateApps.__init__` — `ModelState.from_model(model, exclude_rels=True)`
1528. `django/db/migrations/state.py:942:33` · call · `ModelState.construct_managers` — `manager_class(*args, **kwargs)`
1529. `django/db/migrations/utils.py:74:8` · call · `field_references` — `resolve_relation(remote_field.model, *model_tuple)`
1530. `django/db/migrations/utils.py:93:20` · call · `field_references` — `resolve_relation(through, *model_tuple)`
1531. `django/db/migrations/utils.py:120:25` · call · `get_references` — `field_references( state_model_tuple, field, model_tuple, *field_tuple )`
1532. `django/db/migrations/writer.py:268:21` · call · `MigrationWriter.basedir` — `os.path.join(base_dir, *missing_dirs)`
1533. `django/db/migrations/writer.py:269:9` · call · `MigrationWriter.basedir` — `os.makedirs(final_dir, exist_ok=True)`
1534. `django/db/models/base.py:122:21` · call · `ModelBase.__new__` — `super_new(cls, name, bases, new_attrs, **kwargs)`
1535. `django/db/models/base.py:430:9` · call · `ModelBase._prepare` — `class_prepared.send(sender=cls)`
1536. `django/db/models/base.py:471:9` · call · `Model.__init__` — `pre_init.send(sender=cls, args=args, kwargs=kwargs)`
1537. `django/db/models/base.py:574:9` · call · `Model.__init__` — `post_init.send(sender=cls, instance=self)`
1538. `django/db/models/base.py:584:15` · call · `Model.from_db` — `cls(*values)`
1539. `django/db/models/base.py:722:26` · call · `Model.refresh_from_db` — `from_queryset.filter(pk=self.pk)`
1540. `django/db/models/base.py:857:9` · call · `Model.save` — `self._prepare_related_fields_for_save(operation_name="save")`
1541. `django/db/models/base.py:902:9` · call · `Model.save` — `self.save_base( using=using, force_insert=force_insert, force_update=force_update, update_fields=update_fields, )`
1542. `django/db/models/base.py:1182:20` · call · `Model._do_update` — `base_qs.filter(pk=pk_val)`
1543. `django/db/models/base.py:1210:16` · call · `Model._do_insert` — `manager._insert( [self], fields=fields, returning_fields=returning_fields, using=using, raw=raw, )`
1544. `django/db/models/base.py:1279:21` · call · `Model.delete` — `Collector(using=using, origin=self)`
1545. `django/db/models/base.py:1280:9` · call · `Model.delete` — `collector.collect([self], keep_parents=keep_parents)`
1546. `django/db/models/base.py:1399:38` · call · `Model.validate_unique` — `self._get_unique_checks(exclude=exclude)`
1547. `django/db/models/base.py:2256:22` · call · `Model._check_local_fields` — `cls._meta._get_fields(reverse=False)`
1548. `django/db/models/base.py:2575:17` · call · `model_unpickle` — `apps.get_model(*model_id)`
1549. `django/db/models/base.py:383:37` · call · `ModelBase._prepare` — `partialmethod( cls._get_next_or_previous_in_order, is_next=True )`
1550. `django/db/models/base.py:386:41` · call · `ModelBase._prepare` — `partialmethod( cls._get_next_or_previous_in_order, is_next=False )`
1551. `django/db/models/base.py:645:13` · call · `Model.__setstate__` — `warnings.warn( "Pickled model instance's Django version is not specified.", RuntimeWarning, stacklevel=2, )`
1552. `django/db/models/base.py:727:30` · call · `Model.refresh_from_db` — `db_instance_qs.only(*fields)`
1553. `django/db/models/base.py:848:64` · call · `Model.save` — `self._parse_save_params( *args, method_name="save", force_insert=force_insert, force_update=force_update, using=using, update_fields=update_fields, )`
1554. `django/db/models/base.py:925:64` · call · `Model.asave` — `self._parse_save_params( *args, method_name="asave", force_insert=force_insert, force_update=force_update, using=using, update_fields=update_fields, )`
1555. `django/db/models/base.py:988:13` · call · `Model.save_base` — `pre_save.send( sender=origin, instance=self, raw=raw, using=using, update_fields=update_fields, )`
1556. `django/db/models/base.py:997:31` · call · `Model.save_base` — `transaction.atomic(using=using, savepoint=False)`
1557. `django/db/models/base.py:999:31` · call · `Model.save_base` — `transaction.mark_for_rollback_on_error(using=using)`
1558. `django/db/models/base.py:1505:18` · call · `Model._perform_unique_checks` — `model_class._default_manager.filter(**lookup_kwargs)`
1559. `django/db/models/base.py:1546:18` · call · `Model._perform_date_checks` — `model_class._default_manager.filter(**lookup_kwargs)`
1560. `django/db/models/base.py:1647:13` · call · `Model.full_clean` — `self.clean_fields(exclude=exclude)`
1561. `django/db/models/base.py:2542:10` · call · `method_set_order` — `ordered_obj(pk=pk, _order=order)`
1562. `django/db/models/base.py:2551:12` · call · `method_get_order` — `ordered_obj.objects.filter(**filter_args)`
1563. `django/db/models/base.py:1051:35` · call · `Model._save_parents` — `self._save_parents( cls=parent, using=using, update_fields=update_fields, force_insert=force_insert, updated_parents=updated_parents, )`
1564. `django/db/models/base.py:1265:23` · call · `Model._prepare_related_fields_for_save` — `field.get_cached_value(self, default=None)`
1565. `django/db/models/base.py:1515:22` · call · `Model._perform_unique_checks` — `qs.exclude(pk=model_class_pk)`
1566. `django/db/models/base.py:1550:22` · call · `Model._perform_date_checks` — `qs.exclude(pk=self.pk)`
1567. `django/db/models/base.py:1664:17` · call · `Model.full_clean` — `self.validate_unique(exclude=exclude)`
1568. `django/db/models/base.py:1674:17` · call · `Model.full_clean` — `self.validate_constraints(exclude=exclude)`
1569. `django/db/models/base.py:1714:14` · call · `Model.check` — `cls._check_managers(**kwargs)`
1570. `django/db/models/base.py:1906:27` · call · `Model._check_managers` — `manager.check(**kwargs)`
1571. `django/db/models/base.py:1914:27` · call · `Model._check_fields` — `field.check(**kwargs)`
1572. `django/db/models/base.py:1916:27` · call · `Model._check_fields` — `field.check(from_model=cls, **kwargs)`
1573. `django/db/models/base.py:1964:17` · call · `Model._check_id_field` — `checks.Error( "'id' can only be used as a field name if the field also " "sets 'primary_key=True'.", obj=cls, id="models.E004", )`
1574. `django/db/models/base.py:2099:22` · call · `Model._check_property_name_related_field_accessor_clashes` — `cls._meta._get_fields(reverse=False)`
1575. `django/db/models/base.py:2119:17` · call · `Model._check_single_primary_key` — `checks.Error( "The model cannot have more than one field with " "'primary_key=True'.", obj=cls, id="models.E026", )`
1576. `django/db/models/base.py:2133:17` · call · `Model._check_unique_together` — `checks.Error( "'unique_together' must be a list or tuple.", obj=cls, id="models.E010", )`
1577. `django/db/models/base.py:2322:17` · call · `Model._check_ordering` — `checks.Error( "'ordering' and 'order_with_respect_to' cannot be used together.", obj=cls, id="models.E021", )`
1578. `django/db/models/base.py:2334:17` · call · `Model._check_ordering` — `checks.Error( "'ordering' must be a tuple or list (even if you want to order by " "only one field).", obj=cls, id="models.E014", )`
1579. `django/db/models/base.py:1622:21` · call · `Model.validate_constraints` — `constraint.validate(model_class, self, exclude=exclude, using=using)`
1580. `django/db/models/base.py:1719:18` · call · `Model.check` — `cls._check_fields(**kwargs)`
1581. `django/db/models/base.py:2145:17` · call · `Model._check_unique_together` — `checks.Error( "All 'unique_together' elements must be lists or tuples.", obj=cls, id="models.E011", )`
1582. `django/db/models/base.py:284:29` · call · `ModelBase.__new__` — `OneToOneField( base, on_delete=CASCADE, name=attr_name, auto_created=True, parent_link=True, )`
1583. `django/db/models/constraints.py:186:9` · call · `CheckConstraint._get_check` — `warnings.warn( "CheckConstraint.check is deprecated in favor of `.condition`.", RemovedInDjango60Warning, stacklevel=2, )`
1584. `django/db/models/constraints.py:194:9` · call · `CheckConstraint._set_check` — `warnings.warn( "CheckConstraint.check is deprecated in favor of `.condition`.", RemovedInDjango60Warning, stacklevel=2, )`
1585. `django/db/models/constraints.py:243:17` · call · `CheckConstraint._get_check_sql` — `Query(model=model, alias_cols=False)`
1586. `django/db/models/constraints.py:245:20` · call · `CheckConstraint._get_check_sql` — `query.get_compiler(connection=schema_editor.connection)`
1587. `django/db/models/constraints.py:261:19` · call · `CheckConstraint.validate` — `instance._get_field_expression_map(meta=model._meta, exclude=exclude)`
1588. `django/db/models/constraints.py:489:17` · call · `UniqueConstraint._get_condition_sql` — `Query(model=model, alias_cols=False)`
1589. `django/db/models/constraints.py:491:20` · call · `UniqueConstraint._get_condition_sql` — `query.get_compiler(connection=schema_editor.connection)`
1590. `django/db/models/constraints.py:514:16` · call · `UniqueConstraint.constraint_sql` — `schema_editor._unique_sql( model, fields, self.name, condition=condition, deferrable=self.deferrable, include=include, opclasses=self.opclasses, expressions=expressions, nulls_distinct=self.nulls_distinct, )`
1591. `django/db/models/constraints.py:533:16` · call · `UniqueConstraint.create_sql` — `schema_editor._create_unique_sql( model, fields, self.name, condition=condition, deferrable=self.deferrable, include=include, opclasses=self.opclasses, expressions=expressions, nulls_distinct=self.nulls_distinct, )`
1592. `django/db/models/constraints.py:551:16` · call · `UniqueConstraint.remove_sql` — `schema_editor._delete_unique_sql( model, self.name, condition=condition, deferrable=self.deferrable, include=include, opclasses=self.opclasses, expressions=expressions, nulls_distinct=self.nulls_distinct, )`
1593. `django/db/models/constraints.py:168:13` · call · `CheckConstraint.__init__` — `warnings.warn( "CheckConstraint.check is deprecated in favor of `.condition`.", RemovedInDjango60Warning, stacklevel=2, )`
1594. `django/db/models/constraints.py:504:13` · call · `UniqueConstraint._get_index_expressions` — `Query(model, alias_cols=False)`
1595. `django/db/models/constraints.py:668:24` · call · `UniqueConstraint.validate` — `queryset.filter(*lookup_args, **lookup_kwargs)`
1596. `django/db/models/constraints.py:691:24` · call · `UniqueConstraint.validate` — `queryset.filter(*filters)`
1597. `django/db/models/constraints.py:694:24` · call · `UniqueConstraint.validate` — `queryset.exclude(pk=model_class_pk)`
1598. `django/db/models/constraints.py:716:23` · call · `UniqueConstraint.validate` — `instance._get_field_expression_map( meta=model._meta, exclude=exclude )`
1599. `django/db/models/constraints.py:503:16` · call · `UniqueConstraint._get_index_expressions` — `ExpressionList(*index_expressions)`
1600. `django/db/models/constraints.py:655:40` · call · `UniqueConstraint.validate` — `instance._get_field_expression_map( meta=model._meta, exclude=exclude )`
1601. `django/db/models/constraints.py:678:37` · call · `UniqueConstraint.validate` — `instance._get_field_expression_map( meta=model._meta, exclude=exclude )`
1602. `django/db/models/deletion.py:23:5` · call · `CASCADE` — `collector.collect( sub_objs, source=field.remote_field.model, source_attr=field.name, nullable=field.null, fail_on_restricted=False, )`
1603. `django/db/models/deletion.py:281:20` · call · `Collector.collect` — `self.add( objs, source, nullable, reverse_dependency=reverse_dependency )`
1604. `django/db/models/deletion.py:89:18` · call · `get_candidate_relations_to_delete` — `opts.get_fields(include_hidden=True)`
1605. `django/db/models/deletion.py:137:13` · call · `Collector.add` — `self.add_dependency(source, model, reverse_dependency=reverse_dependency)`
1606. `django/db/models/deletion.py:318:16` · call · `Collector.collect` — `self.can_fast_delete(related_model, from_field=field)`
1607. `django/db/models/deletion.py:454:14` · call · `Collector.delete` — `transaction.atomic(using=self.using, savepoint=False)`
1608. `django/db/models/deletion.py:368:17` · call · `Collector.collect` — `self.collect( sub_objs, source=model, nullable=True, fail_on_restricted=False )`
1609. `django/db/models/deletion.py:467:25` · call · `Collector.delete` — `qs._raw_delete(using=self.using)`
1610. `django/db/models/deletion.py:296:21` · call · `Collector.collect` — `self.collect( parent_objs, source=model, source_attr=ptr.remote_field.related_name, collect_related=False, reverse_dependency=True, fail_on_restricted=False, )`
1611. `django/db/models/deletion.py:458:21` · call · `Collector.delete` — `signals.pre_delete.send( sender=model, instance=obj, using=self.using, origin=self.origin, )`
1612. `django/db/models/deletion.py:507:25` · call · `Collector.delete` — `signals.post_delete.send( sender=model, instance=obj, using=self.using, origin=self.origin, )`
1613. `django/db/models/enums.py:117:9` · call · `__getattr__` — `warnings.warn( "ChoicesMeta is deprecated in favor of ChoicesType.", RemovedInDjango60Warning, stacklevel=2, )`
1614. `django/db/models/expressions.py:712:2` · call · `_resolve_combined_type` — `functools.lru_cache(maxsize=128)`
1615. `django/db/models/expressions.py:875:2` · call · `F` — `deconstructible(path="django.db.models.F")`
1616. `django/db/models/expressions.py:1047:2` · call · `Func` — `deconstructible(path="django.db.models.Func")`
1617. `django/db/models/expressions.py:1141:2` · call · `Value` — `deconstructible(path="django.db.models.Value")`
1618. `django/db/models/expressions.py:1485:2` · call · `ExpressionWrapper` — `deconstructible(path="django.db.models.ExpressionWrapper")`
1619. `django/db/models/expressions.py:1573:2` · call · `When` — `deconstructible(path="django.db.models.When")`
1620. `django/db/models/expressions.py:1650:2` · call · `Case` — `deconstructible(path="django.db.models.Case")`
1621. `django/db/models/expressions.py:1820:2` · call · `OrderBy` — `deconstructible(path="django.db.models.OrderBy")`
1622. `django/db/models/expressions.py:522:6` · call · `Expression._constructor_signature` — `functools.lru_cache(maxsize=128)`
1623. `django/db/models/expressions.py:29:23` · call · `SQLiteNumericMixin.as_sqlite` — `self.as_sql(compiler, connection, **extra_context)`
1624. `django/db/models/expressions.py:472:16` · call · `BaseExpression.asc` — `OrderBy(self, **kwargs)`
1625. `django/db/models/expressions.py:475:16` · call · `BaseExpression.desc` — `OrderBy(self, descending=True, **kwargs)`
1626. `django/db/models/expressions.py:839:23` · call · `DurationExpression.as_sqlite` — `self.as_sql(compiler, connection, **extra_context)`
1627. `django/db/models/expressions.py:925:16` · call · `F.asc` — `OrderBy(self, **kwargs)`
1628. `django/db/models/expressions.py:928:16` · call · `F.desc` — `OrderBy(self, descending=True, **kwargs)`
1629. `django/db/models/expressions.py:1068:35` · call · `Func.__init__` — `self._parse_expressions(*expressions)`
1630. `django/db/models/expressions.py:1283:31` · call · `DatabaseDefault.resolve_expression` — `self.expression.resolve_expression( query=query, allow_joins=allow_joins, reuse=reuse, summarize=summarize, for_save=for_save, )`
1631. `django/db/models/expressions.py:1294:16` · call · `DatabaseDefault.resolve_expression` — `DatabaseDefault( resolved_expression, output_field=self._output_field_or_none )`
1632. `django/db/models/expressions.py:1460:16` · call · `ExpressionList.as_sqlite` — `self.as_sql(compiler, connection, **extra_context)`
1633. `django/db/models/expressions.py:1614:27` · call · `When.resolve_expression` — `self.condition.resolve_expression( query, allow_joins, reuse, summarize, for_save=False )`
1634. `django/db/models/expressions.py:1955:33` · call · `Window.__init__` — `ExpressionList(*self.partition_by)`
1635. `django/db/models/expressions.py:1987:36` · call · `Window.as_sql` — `self.partition_by.as_sql( compiler=compiler, connection=connection, template="PARTITION BY %(expressions)s", )`
1636. `django/db/models/expressions.py:1171:23` · call · `Value.as_sql` — `output_field.get_db_prep_save(val, connection=connection)`
1637. `django/db/models/expressions.py:1173:23` · call · `Value.as_sql` — `output_field.get_db_prep_value(val, connection=connection)`
1638. `django/db/models/expressions.py:1897:17` · call · `OrderBy.as_oracle` — `When(self.expression, then=True)`
1639. `django/db/models/expressions.py:1959:33` · call · `Window.__init__` — `OrderByList(*self.order_by)`
1640. `django/db/models/expressions.py:1582:38` · call · `When.__init__` — `Q(**lookups)`
1641. `django/db/models/expressions.py:1584:38` · call · `When.__init__` — `Q(condition, **lookups)`
1642. `django/db/models/fields/__init__.py:955:9` · call · `Field.contribute_to_class` — `cls._meta.add_field(self, private=private_only)`
1643. `django/db/models/fields/__init__.py:1012:16` · call · `Field.get_db_prep_save` — `self.get_db_prep_value(value, connection=connection, prepared=False)`
1644. `django/db/models/fields/__init__.py:1148:16` · call · `Field.formfield` — `form_class(**defaults)`
1645. `django/db/models/fields/__init__.py:1397:18` · call · `DateTimeCheckMixin._check_if_value_fixed` — `datetime.timedelta(seconds=10)`
1646. `django/db/models/fields/__init__.py:1797:16` · call · `DecimalField.context` — `decimal.Context(prec=self.max_digits)`
1647. `django/db/models/fields/__init__.py:2565:16` · call · `TimeField._check_fix_default_value` — `self._check_if_value_fixed(value, now=now)`
1648. `django/db/models/fields/__init__.py:382:13` · call · `Field._check_choices` — `checks.Error( "'choices' must be a mapping of actual values to human readable names " "or an iterable containing (actual value, human readable name) tuples.", obj=self, id="fields.E005", )`
1649. `django/db/models/fields/__init__.py:1081:18` · call · `Field.get_choices` — `qs.order_by(*ordering)`
1650. `django/db/models/fields/__init__.py:1119:35` · call · `Field.formfield` — `self.get_choices(include_blank=include_blank)`
1651. `django/db/models/fields/__init__.py:270:14` · call · `Field.check` — `self._check_db_default(**kwargs)`
1652. `django/db/models/fields/__init__.py:272:14` · call · `Field.check` — `self._check_db_comment(**kwargs)`
1653. `django/db/models/fields/__init__.py:274:14` · call · `Field.check` — `self._check_backend_specific_checks(**kwargs)`
1654. `django/db/models/fields/__init__.py:288:17` · call · `Field._check_field_name` — `checks.Error( "Field names must not end with an underscore.", obj=self, id="fields.E001", )`
1655. `django/db/models/fields/__init__.py:323:17` · call · `Field._check_choices` — `checks.Error( "'choices' must be a mapping (e.g. a dictionary) or an iterable " "(e.g. a list or tuple).", obj=self, id="fields.E004", )`
1656. `django/db/models/fields/__init__.py:429:17` · call · `Field._check_db_index` — `checks.Error( "'db_index' must be None, True or False.", obj=self, id="fields.E006", )`
1657. `django/db/models/fields/__init__.py:470:17` · call · `Field._check_null_allowed_for_primary_keys` — `checks.Error( "Primary keys must not have null=True.", hint=( "Set null=False on the field, or " "remove primary_key=True argument." ), obj=self, id="fields.E007", )`
1658. `django/db/models/fields/__init__.py:1195:36` · call · `BooleanField.formfield` — `self.get_choices(include_blank=include_blank)`
1659. `django/db/models/fields/__init__.py:1224:14` · call · `CharField.check` — `self._check_max_length_attribute(**kwargs)`
1660. `django/db/models/fields/__init__.py:1236:17` · call · `CharField._check_max_length_attribute` — `checks.Error( "CharFields must define a 'max_length' attribute.", obj=self, id="fields.E120", )`
1661. `django/db/models/fields/__init__.py:1372:17` · call · `DateTimeCheckMixin._check_mutually_exclusive_options` — `checks.Error( "The options auto_now, auto_now_add, and default " "are mutually exclusive. Only one of these options " "may be present.", obj=self, id="fields.E160", )`
1662. `django/db/models/fields/__init__.py:1408:17` · call · `DateTimeCheckMixin._check_if_value_fixed` — `checks.Warning( "Fixed default value provided.", hint=( "It seems you set a fixed date / time / datetime " "value as default for this field. This may not be " "what you want. If you want to have the current date " "as default, use `django.utils.timezone.now`" ), obj=self, id="fields.W161", )`
1663. `django/db/models/fields/__init__.py:1523:17` · call · `DateField.contribute_to_class` — `partialmethod( cls._get_next_or_previous_by_FIELD, field=self, is_next=True )`
1664. `django/db/models/fields/__init__.py:1530:17` · call · `DateField.contribute_to_class` — `partialmethod( cls._get_next_or_previous_by_FIELD, field=self, is_next=False )`
1665. `django/db/models/fields/__init__.py:1725:27` · call · `DecimalField.check` — `self._check_decimal_places_and_max_digits(**kwargs)`
1666. `django/db/models/fields/__init__.py:1781:17` · call · `DecimalField._check_decimal_places_and_max_digits` — `checks.Error( "'max_digits' must be greater or equal to 'decimal_places'.", obj=self, id="fields.E134", )`
1667. `django/db/models/fields/__init__.py:1966:14` · call · `FilePathField.check` — `self._check_allowing_files_or_folders(**kwargs)`
1668. `django/db/models/fields/__init__.py:1972:17` · call · `FilePathField._check_allowing_files_or_folders` — `checks.Error( "FilePathFields must have either 'allow_files' or 'allow_folders' " "set to True.", obj=self, id="fields.E140", )`
1669. `django/db/models/fields/__init__.py:2242:14` · call · `GenericIPAddressField.check` — `self._check_blank_and_null_values(**kwargs)`
1670. `django/db/models/fields/__init__.py:2248:17` · call · `GenericIPAddressField._check_blank_and_null_values` — `checks.Error( "GenericIPAddressFields cannot have blank=True if null=False, " "as blank values are stored as nulls.", obj=self, id="fields.E150", )`
1671. `django/db/models/fields/__init__.py:2681:17` · call · `BinaryField._check_str_default_value` — `checks.Error( "BinaryField's default cannot be a string. Use bytes " "content instead.", obj=self, id="fields.E170", )`
1672. `django/db/models/fields/__init__.py:2800:17` · call · `AutoFieldMixin._check_primary_key` — `checks.Error( "AutoFields must set primary_key=True.", obj=self, id="fields.E100", )`
1673. `django/db/models/fields/__init__.py:412:31` · call · `Field._check_db_default` — `checks.Error(msg, obj=self, id="fields.E012")`
1674. `django/db/models/fields/__init__.py:423:31` · call · `Field._check_db_default` — `checks.Error(msg, obj=self, id="fields.E011")`
1675. `django/db/models/fields/__init__.py:967:21` · call · `Field.contribute_to_class` — `partialmethod(cls._get_FIELD_display, field=self)`
1676. `django/db/models/fields/__init__.py:1248:17` · call · `CharField._check_max_length_attribute` — `checks.Error( "'max_length' must be a positive integer.", obj=self, id="fields.E121", )`
1677. `django/db/models/fields/__init__.py:1737:17` · call · `DecimalField._check_decimal_places` — `checks.Error( "DecimalFields must define a 'decimal_places' attribute.", obj=self, id="fields.E130", )`
1678. `django/db/models/fields/__init__.py:1745:17` · call · `DecimalField._check_decimal_places` — `checks.Error( "'decimal_places' must be a non-negative integer.", obj=self, id="fields.E131", )`
1679. `django/db/models/fields/__init__.py:1761:17` · call · `DecimalField._check_max_digits` — `checks.Error( "DecimalFields must define a 'max_digits' attribute.", obj=self, id="fields.E132", )`
1680. `django/db/models/fields/__init__.py:1769:17` · call · `DecimalField._check_max_digits` — `checks.Error( "'max_digits' must be a positive integer.", obj=self, id="fields.E133", )`
1681. `django/db/models/fields/__init__.py:304:17` · call · `Field._check_field_name` — `checks.Error( "'pk' is a reserved word that cannot be used as a field name.", obj=self, id="fields.E003", )`
1682. `django/db/models/fields/composite.py:146:16` · call · `CompositePrimaryKey.value_to_string` — `json.dumps(values, ensure_ascii=False)`
1683. `django/db/models/fields/composite.py:133:13` · call · `CompositePrimaryKey._check_field_name` — `checks.Error( "'CompositePrimaryKey' must be named 'pk'.", obj=self, id="fields.E013", )`
1684. `django/db/models/fields/files.py:99:21` · call · `FieldFile.save` — `self.storage.save(name, content, max_length=self.field.max_length)`
1685. `django/db/models/fields/files.py:357:20` · call · `FileField.generate_filename` — `validate_file_name(filename, allow_relative_path=True)`
1686. `django/db/models/fields/files.py:338:13` · call · `FileField.pre_save` — `file.save(file.name, file.file, save=False)`
1687. `django/db/models/fields/files.py:400:13` · call · `ImageFileDescriptor.__set__` — `self.field.update_dimension_fields(instance, force=True)`
1688. `django/db/models/fields/files.py:473:13` · call · `ImageField.contribute_to_class` — `signals.post_init.connect(self.update_dimension_fields, sender=cls)`
1689. `django/db/models/fields/files.py:444:17` · call · `ImageField._check_image_library_installed` — `checks.Error( "Cannot use ImageField because Pillow is not installed.", hint=( "Get Pillow at https://pypi.org/project/Pillow/ " 'or run command "python -m pip install Pillow".' ), obj=self, id="fields.E210", )`
1690. `django/db/models/fields/generated.py:49:23` · call · `GeneratedField.contribute_to_class` — `Query(model=self.model, alias_cols=False)`
1691. `django/db/models/fields/generated.py:58:31` · call · `GeneratedField.generated_sql` — `self.expression.resolve_expression( self._query, allow_joins=False )`
1692. `django/db/models/fields/generated.py:78:31` · call · `GeneratedField.check` — `output_field_clone.check(databases=databases)`
1693. `django/db/models/fields/generated.py:52:13` · call · `GeneratedField.contribute_to_class` — `self.register_lookup(lookup, lookup_name=lookup_name)`
1694. `django/db/models/fields/json.py:242:16` · call · `HasKeyLookup.as_mysql` — `self.as_sql( compiler, connection, template="JSON_CONTAINS_PATH(%s, 'one', %s)" )`
1695. `django/db/models/fields/json.py:272:16` · call · `HasKeyLookup.as_sqlite` — `self.as_sql( compiler, connection, template="JSON_TYPE(%s, %s) IS NOT NULL" )`
1696. `django/db/models/fields/json.py:300:16` · call · `HasKeyOrArrayIndex.compile_json_path_final_key` — `compile_json_path([key_transform], include_root=False)`
1697. `django/db/models/fields/json.py:474:30` · call · `KeyTransformTextLookupMixin.__init__` — `KeyTextTransform( key_transform.key_name, *key_transform.source_expressions, **key_transform.extra, )`
1698. `django/db/models/fields/json.py:664:16` · call · `KeyTransformFactory.__call__` — `KeyTransform(self.key_name, *args, **kwargs)`
1699. `django/db/models/fields/json.py:92:20` · call · `JSONField.from_db_value` — `json.loads(value, cls=self.decoder)`
1700. `django/db/models/fields/json.py:129:13` · call · `JSONField.validate` — `json.dumps(value, cls=self.encoder)`
1701. `django/db/models/fields/json.py:221:29` · call · `HasKeyLookup._as_sql_parts` — `compile_json_path(rhs_key_transforms, include_root=False)`
1702. `django/db/models/fields/related.py:88:38` · call · `lazy_related_operation` — `partial(function, **kwargs)`
1703. `django/db/models/fields/related.py:822:9` · call · `ForeignObject.get_joining_columns` — `warnings.warn( "ForeignObject.get_joining_columns() is deprecated. Use " "get_joining_fields() instead.", RemovedInDjango60Warning, stacklevel=2, )`
1704. `django/db/models/fields/related.py:834:9` · call · `ForeignObject.get_reverse_joining_columns` — `warnings.warn( "ForeignObject.get_reverse_joining_columns() is deprecated. Use " "get_reverse_joining_fields() instead.", RemovedInDjango60Warning, stacklevel=2, )`
1705. `django/db/models/fields/related.py:840:16` · call · `ForeignObject.get_reverse_joining_columns` — `self.get_joining_columns(reverse_join=True)`
1706. `django/db/models/fields/related.py:848:16` · call · `ForeignObject.get_reverse_joining_fields` — `self.get_joining_fields(reverse_join=True)`
1707. `django/db/models/fields/related.py:1129:17` · call · `ForeignKey.validate` — `router.db_for_read(self.remote_field.model, instance=model_instance)`
1708. `django/db/models/fields/related.py:1224:16` · call · `ForeignKey.db_type` — `self.target_field.rel_db_type(connection=connection)`
1709. `django/db/models/fields/related.py:1227:16` · call · `ForeignKey.cast_db_type` — `self.target_field.cast_db_type(connection=connection)`
1710. `django/db/models/fields/related.py:1880:16` · call · `ManyToManyField.get_path_info` — `self._get_path_info(direct=True, filtered_relation=filtered_relation)`
1711. `django/db/models/fields/related.py:1887:16` · call · `ManyToManyField.get_reverse_path_info` — `self._get_path_info(direct=False, filtered_relation=filtered_relation)`
1712. `django/db/models/fields/related.py:190:57` · call · `RelatedField._check_relation_model_exists` — `self.opts.apps.get_models( include_auto_created=True )`
1713. `django/db/models/fields/related.py:1190:20` · call · `ForeignKey.get_db_prep_save` — `self.target_field.get_db_prep_save(value, connection=connection)`
1714. `django/db/models/fields/related.py:1517:45` · call · `ManyToManyField._check_relationship_model` — `self.opts.apps.get_models( include_auto_created=True )`
1715. `django/db/models/fields/related.py:2001:33` · call · `ManyToManyField.contribute_to_class` — `ManyToManyDescriptor(self.remote_field, reverse=False)`
1716. `django/db/models/fields/related.py:422:29` · call · `RelatedField.get_reverse_related_filter` — `Q(**descriptor_filter)`
1717. `django/db/models/fields/related.py:1055:17` · call · `ForeignKey._check_on_delete` — `checks.Error( "Field specifies on_delete=SET_NULL, but cannot be null.", hint=( "Set null=True argument on the field, or change the on_delete " "rule." ), obj=self, id="fields.E320", )`
1718. `django/db/models/fields/related.py:1080:17` · call · `ForeignKey._check_unique` — `checks.Warning( "Setting unique=True on a ForeignKey has the same effect as using " "a OneToOneField.", hint=( "ForeignKey(unique=True) is usually better served by a " "OneToOneField." ), obj=self, id="fields.W342", )`
1719. `django/db/models/fields/related.py:1447:14` · call · `ManyToManyField.check` — `self._check_unique(**kwargs)`
1720. `django/db/models/fields/related.py:1448:14` · call · `ManyToManyField.check` — `self._check_relationship_model(**kwargs)`
1721. `django/db/models/fields/related.py:1449:14` · call · `ManyToManyField.check` — `self._check_ignored_options(**kwargs)`
1722. `django/db/models/fields/related.py:1450:14` · call · `ManyToManyField.check` — `self._check_table_uniqueness(**kwargs)`
1723. `django/db/models/fields/related.py:1456:17` · call · `ManyToManyField._check_unique` — `checks.Error( "ManyToManyFields cannot be unique.", obj=self, id="fields.E330", )`
1724. `django/db/models/fields/related.py:1469:17` · call · `ManyToManyField._check_ignored_options` — `checks.Warning( "null has no effect on ManyToManyField.", obj=self, id="fields.W340", )`
1725. `django/db/models/fields/related.py:1478:17` · call · `ManyToManyField._check_ignored_options` — `checks.Warning( "ManyToManyField does not support validators.", obj=self, id="fields.W341", )`
1726. `django/db/models/fields/related.py:1486:17` · call · `ManyToManyField._check_ignored_options` — `checks.Warning( "related_name has no effect on ManyToManyField " 'with a symmetrical relationship, e.g. to "self".', obj=self, id="fields.W345", )`
1727. `django/db/models/fields/related.py:1495:17` · call · `ManyToManyField._check_ignored_options` — `checks.Warning( "db_comment has no effect on ManyToManyField.", obj=self, id="fields.W346", )`
1728. `django/db/models/fields/related.py:1762:26` · call · `ManyToManyField._check_table_uniqueness` — `self.opts.apps.get_models(include_auto_created=True)`
1729. `django/db/models/fields/related.py:2013:17` · call · `ManyToManyField.contribute_to_related_class` — `ManyToManyDescriptor(self.remote_field, reverse=True)`
1730. `django/db/models/fields/related.py:1067:17` · call · `ForeignKey._check_on_delete` — `checks.Error( "Field specifies on_delete=SET_DEFAULT, but has no default value.", hint="Set a default value, or change the on_delete rule.", obj=self, id="fields.E321", )`
1731. `django/db/models/fields/related_descriptors.py:119:5` · call · `_filter_prefetch_queryset` — `queryset.query.add_q(predicate, reuse_all=True)`
1732. `django/db/models/fields/related_descriptors.py:164:9` · call · `ForwardManyToOneDescriptor.get_prefetch_queryset` — `warnings.warn( "get_prefetch_queryset() is deprecated. Use get_prefetch_querysets() " "instead.", RemovedInDjango60Warning, stacklevel=2, )`
1733. `django/db/models/fields/related_descriptors.py:222:14` · call · `ForwardManyToOneDescriptor.get_object` — `self.get_queryset(instance=instance)`
1734. `django/db/models/fields/related_descriptors.py:455:9` · call · `ReverseOneToOneDescriptor.get_prefetch_queryset` — `warnings.warn( "get_prefetch_queryset() is deprecated. Use get_prefetch_querysets() " "instead.", RemovedInDjango60Warning, stacklevel=2, )`
1735. `django/db/models/fields/related_descriptors.py:478:20` · call · `ReverseOneToOneDescriptor.get_prefetch_querysets` — `queryset.filter(**query)`
1736. `django/db/models/fields/related_descriptors.py:327:23` · call · `ForwardManyToOneDescriptor.__set__` — `self.field.get_cached_value(instance, default=None)`
1737. `django/db/models/fields/related_descriptors.py:561:23` · call · `ReverseOneToOneDescriptor.__set__` — `self.related.get_cached_value(instance, default=None)`
1738. `django/db/models/fields/related_descriptors.py:715:13` · call · `create_reverse_many_to_one_manager.RelatedManager._apply_rel_filters` — `queryset._add_hints(instance=self.instance)`
1739. `django/db/models/fields/related_descriptors.py:719:24` · call · `create_reverse_many_to_one_manager.RelatedManager._apply_rel_filters` — `queryset.filter(**self.core_filters)`
1740. `django/db/models/fields/related_descriptors.py:773:13` · call · `create_reverse_many_to_one_manager.RelatedManager.get_prefetch_queryset` — `warnings.warn( "get_prefetch_queryset() is deprecated. Use get_prefetch_querysets() " "instead.", RemovedInDjango60Warning, stacklevel=2, )`
1741. `django/db/models/fields/related_descriptors.py:810:18` · call · `create_reverse_many_to_one_manager.RelatedManager.add` — `router.db_for_write(self.model, instance=self.instance)`
1742. `django/db/models/fields/related_descriptors.py:855:18` · call · `create_reverse_many_to_one_manager.RelatedManager.create` — `router.db_for_write(self.model, instance=self.instance)`
1743. `django/db/models/fields/related_descriptors.py:868:18` · call · `create_reverse_many_to_one_manager.RelatedManager.get_or_create` — `router.db_for_write(self.model, instance=self.instance)`
1744. `django/db/models/fields/related_descriptors.py:881:18` · call · `create_reverse_many_to_one_manager.RelatedManager.update_or_create` — `router.db_for_write(self.model, instance=self.instance)`
1745. `django/db/models/fields/related_descriptors.py:1099:20` · call · `create_forward_many_to_many_manager.ManyRelatedManager.__call__` — `manager_class(instance=self.instance)`
1746. `django/db/models/fields/related_descriptors.py:1127:13` · call · `create_forward_many_to_many_manager.ManyRelatedManager._apply_rel_filters` — `queryset._add_hints(instance=self.instance)`
1747. `django/db/models/fields/related_descriptors.py:1153:13` · call · `create_forward_many_to_many_manager.ManyRelatedManager.get_prefetch_queryset` — `warnings.warn( "get_prefetch_queryset() is deprecated. Use get_prefetch_querysets() " "instead.", RemovedInDjango60Warning, stacklevel=2, )`
1748. `django/db/models/fields/related_descriptors.py:1220:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager.constrained_target` — `router.db_for_read(self.through, instance=self.instance)`
1749. `django/db/models/fields/related_descriptors.py:1224:23` · call · `create_forward_many_to_many_manager.ManyRelatedManager.constrained_target` — `self.through._base_manager.db_manager(db, hints=hints)`
1750. `django/db/models/fields/related_descriptors.py:1230:20` · call · `create_forward_many_to_many_manager.ManyRelatedManager.constrained_target` — `manager.filter(**filters)`
1751. `django/db/models/fields/related_descriptors.py:1254:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager.add` — `router.db_for_write(self.through, instance=self.instance)`
1752. `django/db/models/fields/related_descriptors.py:1283:13` · call · `create_forward_many_to_many_manager.ManyRelatedManager.remove` — `self._remove_items(self.source_field_name, self.target_field_name, *objs)`
1753. `django/db/models/fields/related_descriptors.py:1293:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager.clear` — `router.db_for_write(self.through, instance=self.instance)`
1754. `django/db/models/fields/related_descriptors.py:1330:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager.set` — `router.db_for_write(self.through, instance=self.instance)`
1755. `django/db/models/fields/related_descriptors.py:1369:13` · call · `create_forward_many_to_many_manager.ManyRelatedManager.create` — `self.add(new_obj, through_defaults=through_defaults)`
1756. `django/db/models/fields/related_descriptors.py:1517:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager._add_items` — `router.db_for_write(self.through, instance=self.instance)`
1757. `django/db/models/fields/related_descriptors.py:1593:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager._remove_items` — `router.db_for_write(self.through, instance=self.instance)`
1758. `django/db/models/fields/related_descriptors.py:161:16` · call · `ForwardManyToOneDescriptor.get_queryset` — `self.field.remote_field.model._base_manager.db_manager(hints=hints)`
1759. `django/db/models/fields/related_descriptors.py:387:23` · call · `ForwardOneToOneDescriptor.get_object` — `rel_model(**kwargs)`
1760. `django/db/models/fields/related_descriptors.py:452:16` · call · `ReverseOneToOneDescriptor.get_queryset` — `self.related.related_model._base_manager.db_manager(hints=hints)`
1761. `django/db/models/fields/related_descriptors.py:711:30` · call · `create_reverse_many_to_one_manager.RelatedManager._apply_rel_filters` — `router.db_for_read(self.model, instance=self.instance)`
1762. `django/db/models/fields/related_descriptors.py:939:22` · call · `create_reverse_many_to_one_manager.RelatedManager._clear` — `router.db_for_write(self.model, instance=self.instance)`
1763. `django/db/models/fields/related_descriptors.py:959:22` · call · `create_reverse_many_to_one_manager.RelatedManager.set` — `router.db_for_write(self.model, instance=self.instance)`
1764. `django/db/models/fields/related_descriptors.py:976:17` · call · `create_reverse_many_to_one_manager.RelatedManager.set` — `self.add(*objs, bulk=bulk)`
1765. `django/db/models/fields/related_descriptors.py:1255:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager.add` — `transaction.atomic(using=db, savepoint=False)`
1766. `django/db/models/fields/related_descriptors.py:1256:17` · call · `create_forward_many_to_many_manager.ManyRelatedManager.add` — `self._add_items( self.source_field_name, self.target_field_name, *objs, through_defaults=through_defaults, )`
1767. `django/db/models/fields/related_descriptors.py:1294:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager.clear` — `transaction.atomic(using=db, savepoint=False)`
1768. `django/db/models/fields/related_descriptors.py:1295:17` · call · `create_forward_many_to_many_manager.ManyRelatedManager.clear` — `signals.m2m_changed.send( sender=self.through, action="pre_clear", instance=self.instance, reverse=self.reverse, model=self.model, pk_set=None, using=db, )`
1769. `django/db/models/fields/related_descriptors.py:1308:17` · call · `create_forward_many_to_many_manager.ManyRelatedManager.clear` — `signals.m2m_changed.send( sender=self.through, action="post_clear", instance=self.instance, reverse=self.reverse, model=self.model, pk_set=None, using=db, )`
1770. `django/db/models/fields/related_descriptors.py:1331:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager.set` — `transaction.atomic(using=db, savepoint=False)`
1771. `django/db/models/fields/related_descriptors.py:1389:17` · call · `create_forward_many_to_many_manager.ManyRelatedManager.get_or_create` — `self.add(obj, through_defaults=through_defaults)`
1772. `django/db/models/fields/related_descriptors.py:1409:17` · call · `create_forward_many_to_many_manager.ManyRelatedManager.update_or_create` — `self.add(obj, through_defaults=through_defaults)`
1773. `django/db/models/fields/related_descriptors.py:1539:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager._add_items` — `transaction.atomic(using=db, savepoint=False)`
1774. `django/db/models/fields/related_descriptors.py:1594:18` · call · `create_forward_many_to_many_manager.ManyRelatedManager._remove_items` — `transaction.atomic(using=db, savepoint=False)`
1775. `django/db/models/fields/related_descriptors.py:1596:17` · call · `create_forward_many_to_many_manager.ManyRelatedManager._remove_items` — `signals.m2m_changed.send( sender=self.through, action="pre_remove", instance=self.instance, reverse=self.reverse, model=self.model, pk_set=old_ids, using=db, )`
1776. `django/db/models/fields/related_descriptors.py:1615:17` · call · `create_forward_many_to_many_manager.ManyRelatedManager._remove_items` — `signals.m2m_changed.send( sender=self.through, action="post_remove", instance=self.instance, reverse=self.reverse, model=self.model, pk_set=old_ids, using=db, )`
1777. `django/db/models/fields/related_descriptors.py:257:27` · call · `ForwardManyToOneDescriptor.__get__` — `self.field.get_cached_value(ancestor, default=None)`
1778. `django/db/models/fields/related_descriptors.py:839:22` · call · `create_reverse_many_to_one_manager.RelatedManager.add` — `transaction.atomic(using=db, savepoint=False)`
1779. `django/db/models/fields/related_descriptors.py:917:29` · call · `create_reverse_many_to_one_manager.RelatedManager.remove` — `self.filter(pk__in=old_ids)`
1780. `django/db/models/fields/related_descriptors.py:960:22` · call · `create_reverse_many_to_one_manager.RelatedManager.set` — `transaction.atomic(using=db, savepoint=False)`
1781. `django/db/models/fields/related_descriptors.py:1265:21` · call · `create_forward_many_to_many_manager.ManyRelatedManager.add` — `self._add_items( self.target_field_name, self.source_field_name, *objs, through_defaults=through_defaults, )`
1782. `django/db/models/fields/related_descriptors.py:1334:21` · call · `create_forward_many_to_many_manager.ManyRelatedManager.set` — `self.add(*objs, through_defaults=through_defaults)`
1783. `django/db/models/fields/related_descriptors.py:1354:21` · call · `create_forward_many_to_many_manager.ManyRelatedManager.set` — `self.remove(*old_ids)`
1784. `django/db/models/fields/related_descriptors.py:1355:21` · call · `create_forward_many_to_many_manager.ManyRelatedManager.set` — `self.add(*new_objs, through_defaults=through_defaults)`
1785. `django/db/models/fields/related_descriptors.py:1541:21` · call · `create_forward_many_to_many_manager.ManyRelatedManager._add_items` — `signals.m2m_changed.send( sender=self.through, action="pre_add", instance=self.instance, reverse=self.reverse, model=self.model, pk_set=missing_target_ids, using=db, )`
1786. `django/db/models/fields/related_descriptors.py:1566:21` · call · `create_forward_many_to_many_manager.ManyRelatedManager._add_items` — `signals.m2m_changed.send( sender=self.through, action="post_add", instance=self.instance, reverse=self.reverse, model=self.model, pk_set=missing_target_ids, using=db, )`
1787. `django/db/models/fields/related_descriptors.py:110:33` · call · `_filter_prefetch_queryset` — `queryset.query.get_compiler(using=db)`
1788. `django/db/models/fields/related_descriptors.py:945:26` · call · `create_reverse_many_to_one_manager.RelatedManager._clear` — `transaction.atomic(using=db, savepoint=False)`
1789. `django/db/models/fields/related_descriptors.py:962:25` · call · `create_reverse_many_to_one_manager.RelatedManager.set` — `self.clear(bulk=bulk)`
1790. `django/db/models/fields/related_descriptors.py:963:25` · call · `create_reverse_many_to_one_manager.RelatedManager.set` — `self.add(*objs, bulk=bulk)`
1791. `django/db/models/fields/related_descriptors.py:973:25` · call · `create_reverse_many_to_one_manager.RelatedManager.set` — `self.remove(*old_objs, bulk=bulk)`
1792. `django/db/models/fields/related_descriptors.py:974:25` · call · `create_reverse_many_to_one_manager.RelatedManager.set` — `self.add(*new_objs, bulk=bulk)`
1793. `django/db/models/fields/related_descriptors.py:948:29` · call · `create_reverse_many_to_one_manager.RelatedManager._clear` — `obj.save(update_fields=[self.field.name])`
1794. `django/db/models/fields/related_descriptors.py:523:31` · call · `ReverseOneToOneDescriptor.__get__` — `self.get_queryset(instance=instance)`
1795. `django/db/models/fields/reverse_related.py:196:9` · call · `ForeignObjectRel.get_joining_columns` — `warnings.warn( "ForeignObjectRel.get_joining_columns() is deprecated. Use " "get_joining_fields() instead.", RemovedInDjango60Warning, stacklevel=2, )`
1796. `django/db/models/fields/reverse_related.py:192:18` · call · `ForeignObjectRel.get_choices` — `qs.order_by(*ordering)`
1797. `django/db/models/fields/tuple_lookups.py:135:16` · call · `TupleExact.get_fallback_sql` — `WhereNode(lookups, connector=AND)`
1798. `django/db/models/fields/tuple_lookups.py:371:16` · call · `TupleIn.get_fallback_sql` — `WhereNode([], connector=OR)`
1799. `django/db/models/fields/tuple_lookups.py:83:20` · call · `TupleLookupMixin.get_prep_lhs` — `Tuple(*self.lhs)`
1800. `django/db/models/fields/tuple_lookups.py:346:33` · call · `TupleIn.process_rhs` — `Tuple(*result)`
1801. `django/db/models/fields/tuple_lookups.py:102:37` · call · `TupleLookupMixin.process_rhs` — `Tuple(*args)`
1802. `django/db/models/fields/tuple_lookups.py:380:34` · call · `TupleIn.get_fallback_sql` — `WhereNode(lookups, connector=AND)`
1803. `django/db/models/fields/tuple_lookups.py:98:26` · call · `TupleLookupMixin.process_rhs` — `Value(val, output_field=col.output_field)`
1804. `django/db/models/fields/tuple_lookups.py:336:34` · call · `TupleIn.process_rhs` — `Value(val, output_field=col.output_field)`
1805. `django/db/models/fields/tuple_lookups.py:359:31` · call · `TupleIn.get_fallback_sql` — `rhs.get_compiler(connection=connection)`
1806. `django/db/models/functions/comparison.py:36:16` · call · `Cast.as_sqlite` — `self.as_sql(compiler, connection, **extra_context)`
1807. `django/db/models/functions/comparison.py:47:16` · call · `Cast.as_mysql` — `self.as_sql(compiler, connection, template=template, **extra_context)`
1808. `django/db/models/functions/comparison.py:53:16` · call · `Cast.as_postgresql` — `self.as_sql( compiler, connection, template="(%(expressions)s)::%(db_type)s", **extra_context, )`
1809. `django/db/models/functions/comparison.py:67:16` · call · `Cast.as_oracle` — `self.as_sql(compiler, connection, **extra_context)`
1810. `django/db/models/functions/comparison.py:100:16` · call · `Coalesce.as_oracle` — `self.as_sql(compiler, connection, **extra_context)`
1811. `django/db/models/functions/comparison.py:95:21` · call · `Coalesce.as_oracle` — `Func(expression, function="TO_NCLOB")`
1812. `django/db/models/functions/datetime.py:222:16` · call · `Now.as_postgresql` — `self.as_sql( compiler, connection, template="STATEMENT_TIMESTAMP()", **extra_context )`
1813. `django/db/models/functions/datetime.py:227:16` · call · `Now.as_mysql` — `self.as_sql( compiler, connection, template="CURRENT_TIMESTAMP(6)", **extra_context )`
1814. `django/db/models/functions/datetime.py:232:16` · call · `Now.as_sqlite` — `self.as_sql( compiler, connection, template="STRFTIME('%%%%Y-%%%%m-%%%%d %%%%H:%%%%M:%%%%f', 'NOW')", **extra_context, )`
1815. `django/db/models/functions/datetime.py:240:16` · call · `Now.as_oracle` — `self.as_sql( compiler, connection, template="LOCALTIMESTAMP", **extra_context )`
1816. `django/db/models/functions/datetime.py:350:25` · call · `TruncBase.convert_value` — `value.replace(tzinfo=None)`
1817. `django/db/models/functions/json.py:57:16` · call · `JSONArray.as_postgresql` — `casted_obj.as_sql( compiler, connection, function="JSONB_BUILD_ARRAY", **extra_context, )`
1818. `django/db/models/functions/json.py:65:16` · call · `JSONArray.as_oracle` — `self.as_native(compiler, connection, returning="CLOB", **extra_context)`
1819. `django/db/models/functions/json.py:124:16` · call · `JSONObject.as_oracle` — `self.as_native(compiler, connection, returning="CLOB", **extra_context)`
1820. `django/db/models/functions/json.py:53:20` · call · `JSONArray.as_postgresql` — `casted_obj.as_native( compiler, connection, returning="JSONB", **extra_context )`
1821. `django/db/models/functions/json.py:112:20` · call · `JSONObject.as_postgresql` — `copy.as_native( compiler, connection, returning="JSONB", **extra_context )`
1822. `django/db/models/functions/math.py:58:16` · call · `ATan2.as_sqlite` — `clone.as_sql(compiler, connection, **extra_context)`
1823. `django/db/models/functions/math.py:123:16` · call · `Log.as_sqlite` — `clone.as_sql(compiler, connection, **extra_context)`
1824. `django/db/models/functions/mixins.py:13:24` · call · `FixDecimalInputMixin.as_postgresql` — `DecimalField(decimal_places=sys.float_info.dig, max_digits=1000)`
1825. `django/db/models/functions/mixins.py:25:16` · call · `FixDecimalInputMixin.as_postgresql` — `clone.as_sql(compiler, connection, **extra_context)`
1826. `django/db/models/functions/text.py:100:16` · call · `ConcatPair.as_postgresql` — `c.pipes_concat_sql(compiler, connection, **extra_context)`
1827. `django/db/models/functions/text.py:249:16` · call · `Repeat.as_oracle` — `rpad.as_sql(compiler, connection, **extra_context)`
1828. `django/db/models/functions/text.py:145:20` · call · `Concat._paired` — `ConcatPair(*expressions, output_field=output_field)`
1829. `django/db/models/indexes.py:88:17` · call · `Index._get_condition_sql` — `Query(model=model, alias_cols=False)`
1830. `django/db/models/indexes.py:90:20` · call · `Index._get_condition_sql` — `query.get_compiler(connection=schema_editor.connection)`
1831. `django/db/models/indexes.py:120:16` · call · `Index.create_sql` — `schema_editor._create_index_sql( model, fields=fields, name=self.name, using=using, db_tablespace=self.db_tablespace, col_suffixes=col_suffixes, opclasses=self.opclasses, condition=condition, include=include, expressions=expressions, **kwargs, )`
1832. `django/db/models/indexes.py:135:16` · call · `Index.remove_sql` — `schema_editor._delete_index_sql(model, self.name, **kwargs)`
1833. `django/db/models/indexes.py:299:16` · call · `IndexExpression.as_sqlite` — `self.as_sql(compiler, connection, **extra_context)`
1834. `django/db/models/indexes.py:276:31` · call · `IndexExpression.resolve_expression` — `Func(root_expression, template="(%(expressions)s)")`
1835. `django/db/models/indexes.py:106:17` · call · `Index.create_sql` — `Query(model, alias_cols=False)`
1836. `django/db/models/indexes.py:105:27` · call · `Index.create_sql` — `ExpressionList(*index_expressions)`
1837. `django/db/models/indexes.py:183:24` · call · `Index.set_name_with_model` — `names_digest(*hash_data, length=6)`
1838. `django/db/models/lookups.py:247:23` · call · `BuiltinLookup.process_lhs` — `self.lhs.output_field.db_type(connection=connection)`
1839. `django/db/models/lookups.py:532:13` · call · `In.get_prep_lookup` — `self.rhs.clear_ordering(clear_default=True)`
1840. `django/db/models/lookups.py:724:22` · call · `YearLookup.year_lookup_bounds` — `connection.ops.year_lookup_bounds_for_datetime_field( year, iso_year=iso_year, )`
1841. `django/db/models/lookups.py:729:22` · call · `YearLookup.year_lookup_bounds` — `connection.ops.year_lookup_bounds_for_date_field( year, iso_year=iso_year, )`
1842. `django/db/models/lookups.py:69:25` · call · `Lookup.batch_process_rhs` — `Value(p, output_field=self.lhs.output_field)`
1843. `django/db/models/lookups.py:125:25` · call · `Lookup.process_rhs` — `Value(value, output_field=self.lhs.output_field)`
1844. `django/db/models/lookups.py:159:29` · call · `Lookup.as_oracle` — `When(expr, then=True)`
1845. `django/db/models/lookups.py:291:26` · call · `FieldGetDbPrepValueMixin.get_db_prep_lookup` — `get_db_prep_value(v, connection, prepared=True)`
1846. `django/db/models/manager.py:92:29` · call · `BaseManager._get_queryset_methods` — `inspect.getmembers( queryset_class, predicate=inspect.isfunction )`
1847. `django/db/models/manager.py:155:16` · call · `BaseManager.get_queryset` — `self._queryset_class(model=self.model, using=self._db, hints=self._hints)`
1848. `django/db/models/manager.py:144:28` · call · `BaseManager.db` — `router.db_for_read(self.model, **self._hints)`
1849. `django/db/models/options.py:620:30` · call · `Options.related_objects` — `self._get_fields( forward=False, reverse=True, include_hidden=True )`
1850. `django/db/models/options.py:635:18` · call · `Options._forward_fields_map` — `self._get_fields(reverse=False)`
1851. `django/db/models/options.py:650:18` · call · `Options.fields_map` — `self._get_fields(forward=False, include_hidden=True)`
1852. `django/db/models/options.py:808:22` · call · `Options._populate_directed_relation_graph` — `self.apps.get_models(include_auto_created=True)`
1853. `django/db/models/options.py:868:16` · call · `Options.get_fields` — `self._get_fields( include_parents=include_parents, include_hidden=include_hidden )`
1854. `django/db/models/options.py:365:13` · call · `Options.add_field` — `self._expire_cache(reverse=False)`
1855. `django/db/models/options.py:326:24` · call · `Options._prepare` — `pk_class(verbose_name="ID", primary_key=True, auto_created=True)`
1856. `django/db/models/options.py:360:17` · call · `Options.add_field` — `field.remote_field.model._meta._expire_cache(forward=False)`
1857. `django/db/models/options.py:923:28` · call · `Options._get_fields` — `parent._meta._get_fields( forward=forward, reverse=reverse, include_parents=include_parents, include_hidden=include_hidden, topmost_call=False, )`
1858. `django/db/models/options.py:1039:26` · call · `Options.db_returning_fields` — `self._get_fields( forward=True, reverse=False, include_parents=PROXY_PARENTS )`
1859. `django/db/models/options.py:558:26` · call · `Options.fields` — `self._get_fields(reverse=False)`
1860. `django/db/models/options.py:604:26` · call · `Options.many_to_many` — `self._get_fields(reverse=False)`
1861. `django/db/models/options.py:817:26` · call · `Options._populate_directed_relation_graph` — `opts._get_fields(reverse=False, include_parents=False)`
1862. `django/db/models/options.py:293:30` · call · `Options._prepare` — `self._get_fields(reverse=False)`
1863. `django/db/models/query.py:90:20` · call · `ModelIterable.__iter__` — `queryset.query.get_compiler(using=db)`
1864. `django/db/models/query.py:93:19` · call · `ModelIterable.__iter__` — `compiler.execute_sql( chunked_fetch=self.chunked_fetch, chunk_size=self.chunk_size )`
1865. `django/db/models/query.py:218:20` · call · `ValuesIterable.__iter__` — `compiler.results_iter( chunked_fetch=self.chunked_fetch, chunk_size=self.chunk_size )`
1866. `django/db/models/query.py:234:16` · call · `ValuesListIterable.__iter__` — `compiler.results_iter( tuple_expected=True, chunked_fetch=self.chunked_fetch, chunk_size=self.chunk_size, )`
1867. `django/db/models/query.py:258:23` · call · `NamedValuesListIterable.__iter__` — `create_namedtuple_class(*names)`
1868. `django/db/models/query.py:273:20` · call · `FlatValuesListIterable.__iter__` — `compiler.results_iter( chunked_fetch=self.chunked_fetch, chunk_size=self.chunk_size )`
1869. `django/db/models/query.py:606:16` · call · `QuerySet.count` — `self.query.get_count(using=self.db)`
1870. `django/db/models/query.py:663:15` · call · `QuerySet.create` — `self.model(**kwargs)`
1871. `django/db/models/query.py:665:9` · call · `QuerySet.create` — `obj.save(force_insert=True, using=self.db)`
1872. `django/db/models/query.py:1074:9` · call · `QuerySet._earliest` — `obj.query.set_limits(high=1)`
1873. `django/db/models/query.py:1075:9` · call · `QuerySet._earliest` — `obj.query.clear_ordering(force=True)`
1874. `django/db/models/query.py:1076:9` · call · `QuerySet._earliest` — `obj.query.add_ordering(*order_by)`
1875. `django/db/models/query.py:1082:16` · call · `QuerySet.earliest` — `self._earliest(*fields)`
1876. `django/db/models/query.py:1197:9` · call · `QuerySet.delete` — `del_query.query.clear_ordering(force=True)`
1877. `django/db/models/query.py:1199:21` · call · `QuerySet.delete` — `Collector(using=del_query.db, origin=self)`
1878. `django/db/models/query.py:1330:9` · call · `QuerySet._prefetch_related_objects` — `prefetch_related_objects(self._result_cache, *self._prefetch_related_lookups)`
1879. `django/db/models/query.py:1338:16` · call · `QuerySet.explain` — `self.query.explain(using=self.db, format=format, **options)`
1880. `django/db/models/query.py:1350:14` · call · `QuerySet.raw` — `RawQuerySet( raw_query, model=self.model, params=params, translations=translations, using=using, )`
1881. `django/db/models/query.py:1370:17` · call · `QuerySet.values` — `self._values(*fields, **expressions)`
1882. `django/db/models/query.py:1411:17` · call · `QuerySet.values_list` — `self._values(*_fields, **expressions)`
1883. `django/db/models/query.py:1546:9` · call · `QuerySet._combinator_query` — `clone.query.clear_ordering(force=True)`
1884. `django/db/models/query.py:1566:16` · call · `QuerySet.union` — `self._combinator_query("union", *other_qs, all=all)`
1885. `django/db/models/query.py:1575:16` · call · `QuerySet.intersection` — `self._combinator_query("intersection", *other_qs)`
1886. `django/db/models/query.py:1581:16` · call · `QuerySet.difference` — `self._combinator_query("difference", *other_qs)`
1887. `django/db/models/query.py:1654:16` · call · `QuerySet.annotate` — `self._annotate(args, kwargs, select=True)`
1888. `django/db/models/query.py:1661:16` · call · `QuerySet.alias` — `self._annotate(args, kwargs, select=False)`
1889. `django/db/models/query.py:1726:9` · call · `QuerySet.order_by` — `obj.query.clear_ordering(force=True, clear_default=False)`
1890. `django/db/models/query.py:1727:9` · call · `QuerySet.order_by` — `obj.query.add_ordering(*field_names)`
1891. `django/db/models/query.py:1740:9` · call · `QuerySet.distinct` — `obj.query.add_distinct_fields(*field_names)`
1892. `django/db/models/query.py:1866:17` · call · `QuerySet._insert` — `sql.InsertQuery( self.model, on_conflict=on_conflict, update_fields=update_fields, unique_fields=unique_fields, )`
1893. `django/db/models/query.py:1872:9` · call · `QuerySet._insert` — `query.insert_values(fields, objs, raw=raw)`
1894. `django/db/models/query.py:1992:17` · call · `QuerySet.resolve_expression` — `self.query.resolve_expression(*args, **kwargs)`
1895. `django/db/models/query.py:2123:9` · call · `RawQuerySet._prefetch_related_objects` — `prefetch_related_objects(self._result_cache, *self._prefetch_related_lookups)`
1896. `django/db/models/query.py:2269:9` · call · `Prefetch.get_current_queryset` — `warnings.warn( "Prefetch.get_current_queryset() is deprecated. Use " "get_current_querysets() instead.", RemovedInDjango60Warning, stacklevel=2, )`
1897. `django/db/models/query.py:2576:9` · call · `prefetch_one_level` — `warnings.warn( "The usage of get_prefetch_queryset() in prefetch_related_objects() is " "deprecated. Implement get_prefetch_querysets() instead.", RemovedInDjango60Warning, stacklevel=2, )`
1898. `django/db/models/query.py:354:13` · call · `QuerySet.__setstate__` — `warnings.warn( "Pickled queryset instance's Django version is not specified.", RuntimeWarning, stacklevel=2, )`
1899. `django/db/models/query.py:509:13` · call · `QuerySet._iterator` — `prefetch_related_objects(results, *self._prefetch_related_lookups)`
1900. `django/db/models/query.py:621:61` · call · `QuerySet.get` — `self.filter(*args, **kwargs)`
1901. `django/db/models/query.py:630:13` · call · `QuerySet.get` — `clone.query.set_limits(high=limit)`
1902. `django/db/models/query.py:691:13` · call · `QuerySet._prepare_for_bulk_create` — `obj._prepare_related_fields_for_save(operation_name="bulk_create")`
1903. `django/db/models/query.py:805:14` · call · `QuerySet.bulk_create` — `transaction.atomic(using=self.db, savepoint=False)`
1904. `django/db/models/query.py:892:13` · call · `QuerySet.bulk_update` — `obj._prepare_related_fields_for_save( operation_name="bulk_update", fields=fields )`
1905. `django/db/models/query.py:922:14` · call · `QuerySet.bulk_update` — `transaction.atomic(using=self.db, savepoint=False)`
1906. `django/db/models/query.py:987:14` · call · `QuerySet.update_or_create` — `transaction.atomic(using=self.db)`
1907. `django/db/models/query.py:1104:13` · call · `QuerySet.first` — `self._check_ordering_first_last_queryset_aggregation(method="first")`
1908. `django/db/models/query.py:1117:13` · call · `QuerySet.last` — `self._check_ordering_first_last_queryset_aggregation(method="last")`
1909. `django/db/models/query.py:1262:14` · call · `QuerySet.update` — `transaction.mark_for_rollback_on_error(using=self.db)`
1910. `django/db/models/query.py:1298:20` · call · `QuerySet.exists` — `self.query.has_results(using=self.db)`
1911. `django/db/models/query.py:1363:21` · call · `QuerySet._values` — `clone.annotate(**expressions)`
1912. `django/db/models/query.py:1540:20` · call · `QuerySet.complex_filter` — `self._filter_or_exclude(False, args=(), kwargs=filter_obj)`
1913. `django/db/models/query.py:1842:28` · call · `QuerySet.db` — `router.db_for_read(self.model, **self._hints)`
1914. `django/db/models/query.py:2089:31` · call · `RawQuerySet.__init__` — `sql.RawQuery(sql=raw_query, using=self.db, params=params)`
1915. `django/db/models/query.py:2180:28` · call · `RawQuerySet.db` — `router.db_for_read(self.model, **self._hints)`
1916. `django/db/models/query.py:808:36` · call · `QuerySet.bulk_create` — `self._batched_insert( objs_with_pk, fields, batch_size, on_conflict=on_conflict, update_fields=update_fields, unique_fields=unique_fields, )`
1917. `django/db/models/query.py:825:36` · call · `QuerySet.bulk_create` — `self._batched_insert( objs_without_pk, fields, batch_size, on_conflict=on_conflict, update_fields=update_fields, unique_fields=unique_fields, )`
1918. `django/db/models/query.py:915:34` · call · `QuerySet.bulk_update` — `Case(*when_statements, output_field=field)`
1919. `django/db/models/query.py:948:20` · call · `QuerySet.get_or_create` — `self.get(**kwargs)`
1920. `django/db/models/query.py:950:22` · call · `QuerySet.get_or_create` — `self._extract_model_params(defaults, **kwargs)`
1921. `django/db/models/query.py:1014:17` · call · `QuerySet.update_or_create` — `obj.save(using=self.db, update_fields=update_fields)`
1922. `django/db/models/query.py:1016:17` · call · `QuerySet.update_or_create` — `obj.save(using=self.db)`
1923. `django/db/models/query.py:1323:16` · call · `QuerySet.contains` — `self.filter(pk=obj.pk)`
1924. `django/db/models/query.py:1523:31` · call · `QuerySet._filter_or_exclude_inplace` — `Q(*args, **kwargs)`
1925. `django/db/models/query.py:1706:17` · call · `QuerySet._annotate` — `clone.query.add_annotation( annotation, alias, select=select, )`
1926. `django/db/models/query.py:1841:32` · call · `QuerySet.db` — `router.db_for_write(self.model, **self._hints)`
1927. `django/db/models/query.py:1873:16` · call · `QuerySet._insert` — `query.get_compiler(using=using)`
1928. `django/db/models/query.py:1912:17` · call · `QuerySet._batched_insert` — `self._insert( item, fields=fields, using=self.db, on_conflict=on_conflict, update_fields=update_fields, unique_fields=unique_fields, )`
1929. `django/db/models/query.py:2187:19` · call · `RawQuerySet.using` — `self.query.chain(using=alias)`
1930. `django/db/models/query.py:558:23` · call · `QuerySet.aiterator` — `aprefetch_related_objects( results, *self._prefetch_related_lookups )`
1931. `django/db/models/query.py:917:38` · call · `QuerySet.bulk_update` — `Cast(case_statement, output_field=field)`
1932. `django/db/models/query.py:1521:32` · call · `QuerySet._filter_or_exclude_inplace` — `Q(*args, **kwargs)`
1933. `django/db/models/query.py:1901:21` · call · `QuerySet._batched_insert` — `self._insert( item, fields=fields, using=self.db, on_conflict=on_conflict, update_fields=update_fields, unique_fields=unique_fields, returning_fields=self.model._meta.db_returning_fields, )`
1934. `django/db/models/query.py:550:27` · call · `QuerySet.aiterator` — `aprefetch_related_objects( results, *self._prefetch_related_lookups )`
1935. `django/db/models/query.py:913:32` · call · `QuerySet.bulk_update` — `Value(attr, output_field=field)`
1936. `django/db/models/query.py:914:44` · call · `QuerySet.bulk_update` — `When(pk=obj.pk, then=attr)`
1937. `django/db/models/query.py:924:33` · call · `QuerySet.bulk_update` — `queryset.filter(pk__in=pks)`
1938. `django/db/models/query.py:953:22` · call · `QuerySet.get_or_create` — `transaction.atomic(using=self.db)`
1939. `django/db/models/query.py:955:28` · call · `QuerySet.get_or_create` — `self.create(**params)`
1940. `django/db/models/query.py:958:28` · call · `QuerySet.get_or_create` — `self.get(**kwargs)`
1941. `django/db/models/query_utils.py:71:15` · call · `Q._combine` — `self.create(connector=conn)`
1942. `django/db/models/query_utils.py:95:25` · call · `Q.resolve_expression` — `query._add_q( self, reuse, allow_joins=allow_joins, split_subq=False, check_filterable=False, summarize=summarize, )`
1943. `django/db/models/query_utils.py:109:17` · call · `Q.replace_expressions` — `self.create(connector=self.connector, negated=self.negated)`
1944. `django/db/models/query_utils.py:183:20` · call · `Q.check` — `query.get_compiler(using=using)`
1945. `django/db/models/query_utils.py:513:17` · call · `FilteredRelation.clone` — `FilteredRelation(self.relation_name, condition=self.condition)`
1946. `django/db/models/query_utils.py:175:13` · call · `Q.check` — `query.add_annotation(value, name, select=False)`
1947. `django/db/models/query_utils.py:185:13` · call · `Q.check` — `transaction.atomic(using=using)`
1948. `django/db/models/query_utils.py:527:36` · call · `FilteredRelation.resolve_expression` — `query.build_filter( self.condition, can_reuse=reuse, allow_joins=True, split_subq=False, update_join_types=False, )`
1949. `django/db/models/query_utils.py:270:17` · call · `DeferredAttribute.__get__` — `instance.refresh_from_db(fields=[field_name])`
1950. `django/db/models/signals.py:42:12` · call · `(module)` — `ModelSignal(use_caching=True)`
1951. `django/db/models/signals.py:43:13` · call · `(module)` — `ModelSignal(use_caching=True)`
1952. `django/db/models/signals.py:45:12` · call · `(module)` — `ModelSignal(use_caching=True)`
1953. `django/db/models/signals.py:46:13` · call · `(module)` — `ModelSignal(use_caching=True)`
1954. `django/db/models/signals.py:48:14` · call · `(module)` — `ModelSignal(use_caching=True)`
1955. `django/db/models/signals.py:49:15` · call · `(module)` — `ModelSignal(use_caching=True)`
1956. `django/db/models/signals.py:51:15` · call · `(module)` — `ModelSignal(use_caching=True)`
1957. `django/db/models/signals.py:19:26` · call · `ModelSignal._lazy_method` — `partial(method, receiver, **kwargs)`
1958. `django/db/models/sql/compiler.py:74:65` · call · `SQLCompiler.setup_query` — `self.get_select( with_col_aliases=with_col_aliases, )`
1959. `django/db/models/sql/compiler.py:85:9` · call · `SQLCompiler.pre_sql_setup` — `self.setup_query(with_col_aliases=with_col_aliases)`
1960. `django/db/models/sql/compiler.py:642:31` · call · `SQLCompiler._get_combinator_part_sql` — `compiler.as_sql(with_col_aliases=True)`
1961. `django/db/models/sql/compiler.py:710:32` · call · `SQLCompiler.get_qualify_sql` — `inner_query.get_compiler( self.using, connection=self.connection, elide_empty=self.elide_empty )`
1962. `django/db/models/sql/compiler.py:713:35` · call · `SQLCompiler.get_qualify_sql` — `inner_query_compiler.as_sql( # The limits must be applied to the outer query to avoid pruning # results too eagerly. with_limits=False, # Force unique aliasing of selected columns to avoid collisions # and make rhs predicates referencing easier. with_col_aliases=True, )`
1963. `django/db/models/sql/compiler.py:1741:16` · call · `SQLInsertCompiler.prepare_value` — `field.get_db_prep_save(value, connection=self.connection)`
1964. `django/db/models/sql/compiler.py:1750:16` · call · `SQLInsertCompiler.pre_save_val` — `field.pre_save(obj, add=True)`
1965. `django/db/models/sql/compiler.py:1796:28` · call · `SQLInsertCompiler.as_sql` — `self.connection.ops.insert_statement( on_conflict=self.query.on_conflict, )`
1966. `django/db/models/sql/compiler.py:2089:17` · call · `SQLUpdateCompiler.pre_sql_setup` — `self.query.chain(klass=Query)`
1967. `django/db/models/sql/compiler.py:2091:9` · call · `SQLUpdateCompiler.pre_sql_setup` — `query.clear_ordering(force=True)`
1968. `django/db/models/sql/compiler.py:491:24` · call · `SQLCompiler.get_order_by` — `expr.resolve_expression(self.query, allow_joins=True, reuse=None)`
1969. `django/db/models/sql/compiler.py:1258:23` · call · `SQLCompiler.get_related_selections` — `self.get_default_columns( related_select_mask, start_alias=alias, opts=f.remote_field.model._meta )`
1970. `django/db/models/sql/compiler.py:1572:23` · call · `SQLCompiler.results_iter` — `self.execute_sql( MULTI, chunked_fetch=chunked_fetch, chunk_size=chunk_size )`
1971. `django/db/models/sql/compiler.py:1720:21` · call · `SQLInsertCompiler.prepare_value` — `value.resolve_expression( self.query, allow_joins=False, for_save=True )`
1972. `django/db/models/sql/compiler.py:2023:19` · call · `SQLUpdateCompiler.as_sql` — `field.get_db_prep_save(val, connection=self.connection)`
1973. `django/db/models/sql/compiler.py:1310:27` · call · `SQLCompiler.get_related_selections` — `self.get_default_columns( related_select_mask, start_alias=alias, opts=model._meta, from_parent=opts.model, )`
1974. `django/db/models/sql/compiler.py:1996:23` · call · `SQLUpdateCompiler.as_sql` — `val.resolve_expression( self.query, allow_joins=False, for_save=True )`
1975. `django/db/models/sql/compiler.py:2156:47` · call · `SQLAggregateCompiler.as_sql` — `self.query.inner_query.get_compiler( self.using, elide_empty=self.elide_empty, )`
1976. `django/db/models/sql/compiler.py:673:47` · call · `SQLCompiler.get_qualify_sql` — `self.get_select(with_col_aliases=True)`
1977. `django/db/models/sql/compiler.py:918:21` · call · `SQLCompiler.as_sql` — `self.connection.ops.explain_query_prefix( self.query.explain_info.format, **self.query.explain_info.options, )`
1978. `django/db/models/sql/compiler.py:1372:31` · call · `SQLCompiler.get_related_selections` — `self.get_default_columns( field_select_mask, start_alias=alias, opts=model._meta, from_parent=opts.model, )`
1979. `django/db/models/sql/compiler.py:1977:27` · call · `SQLDeleteCompiler.as_sql` — `innerq.get_compiler(connection=self.connection)`
1980. `django/db/models/sql/compiler.py:403:21` · call · `SQLCompiler._order_by_pairs` — `OrderBy( select_ref, descending=descending, )`
1981. `django/db/models/sql/compiler.py:433:23` · call · `SQLCompiler._order_by_pairs` — `OrderBy(expr, descending=descending)`
1982. `django/db/models/sql/compiler.py:264:29` · call · `SQLCompiler.get_select` — `RawSQL(*args)`
1983. `django/db/models/sql/query.py:165:16` · call · `RawQuery.clone` — `RawQuery(self.sql, using, params=self.params)`
1984. `django/db/models/sql/query.py:623:9` · call · `Query.get_aggregation` — `outer_query.clear_ordering(force=True)`
1985. `django/db/models/sql/query.py:627:20` · call · `Query.get_aggregation` — `outer_query.get_compiler(using, elide_empty=elide_empty)`
1986. `django/db/models/sql/query.py:667:9` · call · `Query.exists` — `q.clear_ordering(force=True)`
1987. `django/db/models/sql/query.py:675:20` · call · `Query.has_results` — `q.get_compiler(using=using)`
1988. `django/db/models/sql/query.py:687:20` · call · `Query.explain` — `q.get_compiler(using=using)`
1989. `django/db/models/sql/query.py:1152:20` · call · `Query.join` — `self.table_alias( join.table_name, create=True, filtered_relation=join.filtered_relation )`
1990. `django/db/models/sql/query.py:1220:22` · call · `Query.add_annotation` — `annotation.resolve_expression(self, allow_joins=True, reuse=None)`
1991. `django/db/models/sql/query.py:1243:9` · call · `Query.resolve_expression` — `clone.where.resolve_expression(query, *args, **kwargs)`
1992. `django/db/models/sql/query.py:1592:18` · call · `Query.build_filter` — `WhereNode([condition], connector=AND)`
1993. `django/db/models/sql/query.py:1675:25` · call · `Query._add_q` — `WhereNode(connector=connector, negated=q_object.negated)`
1994. `django/db/models/sql/query.py:2106:9` · call · `Query.split_exclude` — `query.clear_ordering(force=True)`
1995. `django/db/models/sql/query.py:462:25` · call · `Query.get_aggregation` — `aggregate_expr.resolve_expression( self, allow_joins=True, reuse=None, summarize=True )`
1996. `django/db/models/sql/query.py:533:13` · call · `Query.get_aggregation` — `inner_query.clear_ordering(force=False)`
1997. `django/db/models/sql/query.py:669:13` · call · `Query.exists` — `q.set_limits(high=1)`
1998. `django/db/models/sql/query.py:748:25` · call · `Query.combine` — `self.join(join, reuse=reuse)`
1999. `django/db/models/sql/query.py:1168:38` · call · `Query.join` — `filtered_relation.resolve_expression( self, reuse=resolve_reuse )`
2000. `django/db/models/sql/query.py:1253:24` · call · `Query.resolve_expression` — `value.resolve_expression(query, *args, **kwargs)`
2001. `django/db/models/sql/query.py:1292:13` · call · `Query.as_sql` — `self.clear_ordering(force=False)`
2002. `django/db/models/sql/query.py:1302:21` · call · `Query.resolve_lookup_value` — `value.resolve_expression( self, reuse=can_reuse, allow_joins=allow_joins, summarize=summarize, )`
2003. `django/db/models/sql/query.py:1505:20` · call · `Query.build_filter` — `self._add_q( filter_expr, branch_negated=branch_negated, current_negated=current_negated, used_aliases=can_reuse, allow_joins=allow_joins, split_subq=split_subq, check_filterable=check_filterable, summarize=summarize, update_join_types=update_join_types, )`
2004. `django/db/models/sql/query.py:1519:25` · call · `Query.build_filter` — `filter_expr.resolve_expression( self, allow_joins=allow_joins, reuse=can_reuse, summarize=summarize )`
2005. `django/db/models/sql/query.py:1554:25` · call · `Query.build_filter` — `self.setup_joins( parts, opts, alias, can_reuse=can_reuse, allow_many=allow_many, )`
2006. `django/db/models/sql/query.py:1654:16` · call · `Query.build_where` — `self.build_filter(filter_expr, allow_joins=False)`
2007. `django/db/models/sql/query.py:1680:42` · call · `Query._add_q` — `self.build_filter( child, can_reuse=used_aliases, branch_negated=branch_negated, current_negated=current_negated, allow_joins=allow_joins, split_subq=split_subq, check_filterable=check_filterable, summarize=summarize, update_join_types=update_join_types, )`
2008. `django/db/models/sql/query.py:1939:33` · call · `Query.setup_joins` — `functools.partial( transform, name=name, previous=final_transformer )`
2009. `django/db/models/sql/query.py:1958:26` · call · `Query.setup_joins` — `self.join_class( opts.db_table, alias, table_alias, INNER, join.join_field, nullable, filtered_relation=filtered_relation, )`
2010. `django/db/models/sql/query.py:1968:21` · call · `Query.setup_joins` — `self.join(connection, reuse=reuse)`
2011. `django/db/models/sql/query.py:2571:13` · call · `Query.set_values` — `self.set_group_by(allow_aliases=False)`
2012. `django/db/models/sql/query.py:574:28` · call · `Query.get_aggregation` — `self._gen_cols([aggregate], resolve_refs=False)`
2013. `django/db/models/sql/query.py:660:17` · call · `Query.exists` — `q.set_group_by(allow_aliases=False)`
2014. `django/db/models/sql/query.py:1068:26` · call · `Query.bump_prefix.prefix_gen` — `product(seq, repeat=n)`
2015. `django/db/models/sql/query.py:1271:24` · call · `Query.get_external_cols` — `self._gen_cols(exprs, include_external=True)`
2016. `django/db/models/sql/query.py:1294:17` · call · `Query.as_sql` — `query.clear_ordering(force=False)`
2017. `django/db/models/sql/query.py:1295:23` · call · `Query.as_sql` — `self.get_compiler(connection=connection)`
2018. `django/db/models/sql/query.py:1524:20` · call · `Query.build_filter` — `WhereNode([condition], connector=AND)`
2019. `django/db/models/sql/query.py:1547:20` · call · `Query.build_filter` — `WhereNode([condition], connector=AND)`
2020. `django/db/models/sql/query.py:664:17` · call · `Query.exists` — `combined_query.exists(limit=False)`
2021. `django/db/models/sql/query.py:1248:21` · call · `Query.resolve_expression` — `combined_query.resolve_expression(query, *args, **kwargs)`
2022. `django/db/models/sql/query.py:1317:24` · call · `Query.resolve_lookup_value` — `type_(*values)`
2023. `django/db/models/sql/query.py:2541:39` · call · `Query.set_values` — `RawSQL(*extra)`
2024. `django/db/models/sql/subqueries.py:120:23` · call · `UpdateQuery.add_update_fields` — `val.resolve_expression(self, allow_joins=False, for_save=True)`
2025. `django/db/models/sql/where.py:218:17` · call · `WhereNode.clone` — `self.create(connector=self.connector, negated=self.negated)`
2026. `django/db/models/sql/where.py:235:17` · call · `WhereNode.replace_expressions` — `self.create(connector=self.connector, negated=self.negated)`
2027. `django/db/models/sql/where.py:273:20` · call · `WhereNode._resolve_leaf` — `expr.resolve_expression(query, *args, **kwargs)`
2028. `django/db/models/sql/where.py:282:24` · call · `WhereNode._resolve_node` — `cls._resolve_leaf(node.lhs, query, *args, **kwargs)`
2029. `django/db/models/sql/where.py:284:24` · call · `WhereNode._resolve_node` — `cls._resolve_leaf(node.rhs, query, *args, **kwargs)`
2030. `django/db/models/sql/where.py:280:17` · call · `WhereNode._resolve_node` — `cls._resolve_node(child, query, *args, **kwargs)`
2031. `django/db/models/sql/where.py:140:23` · call · `WhereNode.as_sql` — `When(c, then=1)`
2032. `django/db/models/utils.py:38:12` · call · `unpickle_named_row` — `create_namedtuple_class(*names)`
2033. `django/db/transaction.py:216:13` · call · `Atomic.__enter__` — `connection.set_autocommit( False, force_begin_transaction_with_broken_autocommit=True )`
2034. `django/db/utils.py:277:18` · call · `ConnectionRouter.get_migratable_models` — `app_config.get_models(include_auto_created=include_auto_created)`
2035. `django/db/utils.py:261:21` · call · `ConnectionRouter.allow_migrate` — `method(db, app_label, **hints)`
2036. `django/db/utils.py:86:32` · call · `DatabaseErrorWrapper.__exit__` — `dj_exc_type(*exc_value.args)`
2037. `django/db/utils.py:98:24` · call · `DatabaseErrorWrapper.__call__.inner` — `func(*args, **kwargs)`
2038. `django/db/utils.py:248:25` · call · `ConnectionRouter.allow_relation` — `method(obj1, obj2, **hints)`
2039. `django/db/utils.py:227:33` · call · `ConnectionRouter._router_func._route_db` — `method(model, **hints)`
2040. `django/dispatch/dispatcher.py:189:24` · call · `Signal.send` — `receiver(signal=self, sender=sender, **named)`
2041. `django/dispatch/dispatcher.py:491:13` · call · `receiver._decorator` — `signal.connect(func, **kwargs)`
2042. `django/dispatch/dispatcher.py:306:28` · call · `Signal.send_robust` — `receiver(signal=self, sender=sender, **named)`
2043. `django/dispatch/dispatcher.py:489:17` · call · `receiver._decorator` — `s.connect(func, **kwargs)`
2044. `django/dispatch/dispatcher.py:242:32` · call · `Signal.asend.sync_send` — `receiver(signal=self, sender=sender, **named)`
2045. `django/dispatch/dispatcher.py:391:34` · call · `Signal.asend_robust.asend_and_wrap_exception` — `receiver(signal=self, sender=sender, **named)`
2046. `django/dispatch/dispatcher.py:316:38` · call · `Signal.send_robust.asend_and_wrap_exception` — `receiver(signal=self, sender=sender, **named)`
2047. `django/dispatch/dispatcher.py:376:36` · call · `Signal.asend_robust.sync_send` — `receiver(signal=self, sender=sender, **named)`
2048. `django/dispatch/dispatcher.py:255:21` · call · `Signal.asend` — `receiver(signal=self, sender=sender, **named)`
2049. `django/dispatch/dispatcher.py:196:25` · call · `Signal.send.asend` — `receiver(signal=self, sender=sender, **named)`
2050. `django/forms/boundfield.py:218:16` · call · `BoundField.legend_tag` — `self.label_tag(contents, attrs, label_suffix, tag="legend")`
2051. `django/forms/boundfield.py:347:16` · call · `BoundWidget.__str__` — `self.tag(wrap_label=True)`
2052. `django/forms/boundfield.py:75:24` · call · `BoundField.errors` — `self.form.error_class(renderer=self.form.renderer)`
2053. `django/forms/fields.py:619:33` · call · `RegexField._set_regex` — `validators.RegexValidator(regex=regex)`
2054. `django/forms/fields.py:1401:16` · call · `JSONField.prepare_value` — `json.dumps(value, ensure_ascii=False, cls=self.encoder)`
2055. `django/forms/fields.py:1292:22` · call · `SplitDateTimeField.compress` — `datetime.datetime.combine(*data_list)`
2056. `django/forms/fields.py:1311:20` · call · `GenericIPAddressField.to_python` — `clean_ipv6_address( value, self.unpack_ipv4, max_length=self.max_length )`
2057. `django/forms/fields.py:1376:25` · call · `JSONField.to_python` — `json.loads(value, cls=self.decoder)`
2058. `django/forms/fields.py:1394:20` · call · `JSONField.bound_data` — `json.loads(data, cls=self.decoder)`
2059. `django/forms/fields.py:1408:16` · call · `JSONField.has_changed` — `json.dumps(initial, sort_keys=True, cls=self.encoder)`
2060. `django/forms/fields.py:331:17` · call · `IntegerField.__init__` — `validators.StepValueValidator(step_size, offset=min_value)`
2061. `django/forms/fields.py:783:17` · call · `URLField.__init__` — `warnings.warn( "The default scheme will be changed from 'http' to 'https' in " "Django 6.0. Pass the forms.URLField.assume_scheme argument to " "silence this warning, or set the FORMS_URLFIELD_ASSUME_HTTPS " "transitional setting to True to opt into using 'https' as the new " "default scheme.", RemovedInDjango60Warning, stacklevel=2, )`
2062. `django/forms/forms.py:328:24` · call · `BaseForm.full_clean` — `ErrorDict(renderer=self.renderer)`
2063. `django/forms/forms.py:261:13` · call · `BaseForm.non_field_errors` — `self.error_class(error_class="nonfield", renderer=self.renderer)`
2064. `django/forms/forms.py:428:21` · call · `BaseForm.get_initial_for_field` — `value.replace(microsecond=0)`
2065. `django/forms/forms.py:306:43` · call · `BaseForm.add_error` — `self.error_class( error_class="nonfield", renderer=self.renderer )`
2066. `django/forms/formsets.py:35:19` · call · `ManagementForm` — `IntegerField(widget=HiddenInput)`
2067. `django/forms/formsets.py:36:21` · call · `ManagementForm` — `IntegerField(widget=HiddenInput)`
2068. `django/forms/formsets.py:40:21` · call · `ManagementForm` — `IntegerField(required=False, widget=HiddenInput)`
2069. `django/forms/formsets.py:41:21` · call · `ManagementForm` — `IntegerField(required=False, widget=HiddenInput)`
2070. `django/forms/formsets.py:244:16` · call · `BaseFormSet._construct_form` — `self.form(**defaults)`
2071. `django/forms/formsets.py:268:16` · call · `BaseFormSet.empty_form` — `self.form(**form_kwargs)`
2072. `django/forms/formsets.py:402:33` · call · `BaseFormSet.full_clean` — `self.error_class( error_class="nonform", renderer=self.renderer )`
2073. `django/forms/formsets.py:150:20` · call · `BaseFormSet.management_form` — `ManagementForm( self.data, auto_id=self.auto_id, prefix=self.prefix, renderer=self.renderer, )`
2074. `django/forms/formsets.py:335:13` · call · `BaseFormSet.ordered_forms` — `self._ordering.sort(key=compare_ordering_key)`
2075. `django/forms/formsets.py:458:37` · call · `BaseFormSet.full_clean` — `self.error_class( e.error_list, error_class="nonform", renderer=self.renderer, )`
2076. `django/forms/models.py:1051:12` · call · `modelformset_factory` — `modelform_factory( model, form=form, fields=fields, exclude=exclude, formfield_callback=formfield_callback, widgets=widgets, localized_fields=localized_fields, labels=labels, help_texts=help_texts, error_messages=error_messages, field_classes=field_classes, )`
2077. `django/forms/models.py:1064:15` · call · `modelformset_factory` — `formset_factory( form, formset, extra=extra, min_num=min_num, max_num=max_num, can_order=can_order, can_delete=can_delete, validate_min=validate_min, validate_max=validate_max, absolute_max=absolute_max, can_delete_extra=can_delete_extra, renderer=renderer, )`
2078. `django/forms/models.py:1315:10` · call · `inlineformset_factory` — `_get_foreign_key(parent_model, model, fk_name=fk_name)`
2079. `django/forms/models.py:1343:15` · call · `inlineformset_factory` — `modelformset_factory(model, **kwargs)`
2080. `django/forms/models.py:769:16` · call · `BaseModelFormSet.save_new` — `form.save(commit=commit)`
2081. `django/forms/models.py:773:16` · call · `BaseModelFormSet.save_existing` — `form.save(commit=commit)`
2082. `django/forms/models.py:1196:29` · call · `BaseInlineFormSet.add_fields` — `InlineForeignKeyField(self.instance, **kwargs)`
2083. `django/forms/models.py:237:25` · call · `fields_for_model` — `f.formfield(**kwargs)`
2084. `django/forms/models.py:312:22` · call · `ModelFormMetaclass.__new__` — `fields_for_model( opts.model, opts.fields, opts.exclude, opts.widgets, opts.formfield_callback, opts.localized_fields, opts.labels, opts.help_texts, opts.error_messages, opts.field_classes, # limit_choices_to will be applied during ModelForm.__init__(). apply_limit_choices_to=False, form_declared_fields=new_class.declared_fields, )`
2085. `django/forms/models.py:498:13` · call · `BaseModelForm._post_clean` — `self.instance.full_clean(exclude=exclude, validate_unique=False)`
2086. `django/forms/models.py:513:13` · call · `BaseModelForm.validate_unique` — `self.instance.validate_unique(exclude=exclude)`
2087. `django/forms/models.py:815:42` · call · `BaseModelFormSet.validate_unique` — `form.instance._get_unique_checks( exclude=exclude, include_meta_constraints=True, )`
2088. `django/forms/models.py:1009:48` · call · `BaseModelFormSet.add_fields` — `ModelChoiceField( qs, initial=pk_value, required=False, widget=widget )`
2089. `django/forms/models.py:132:34` · call · `apply_limit_choices_to_to_formfield` — `Q(**limit_choices_to)`
2090. `django/forms/models.py:241:25` · call · `fields_for_model` — `formfield_callback(f, **kwargs)`
2091. `django/forms/models.py:942:17` · call · `BaseModelFormSet.save_existing_objects` — `self.delete_existing(obj, commit=commit)`
2092. `django/forms/models.py:959:37` · call · `BaseModelFormSet.save_new_objects` — `self.save_new(form, commit=commit)`
2093. `django/forms/models.py:1150:16` · call · `BaseInlineFormSet.get_default_prefix` — `cls.fk.remote_field.get_accessor_name(model=cls.model)`
2094. `django/forms/models.py:945:40` · call · `BaseModelFormSet.save_existing_objects` — `self.save_existing(form, obj, commit=commit)`
2095. `django/forms/renderers.py:81:9` · call · `DjangoDivFormRenderer.__init__` — `warnings.warn( "The DjangoDivFormRenderer transitional form renderer is deprecated. Use " "DjangoTemplates instead.", RemovedInDjango60Warning, stacklevel=2, )`
2096. `django/forms/renderers.py:98:9` · call · `Jinja2DivFormRenderer.__init__` — `warnings.warn( "The Jinja2DivFormRenderer transitional form renderer is deprecated. Use " "Jinja2 instead.", RemovedInDjango60Warning, stacklevel=2, )`
2097. `django/forms/renderers.py:31:16` · call · `BaseRenderer.render` — `template.render(context, request=request)`
2098. `django/forms/utils.py:78:39` · call · `RenderableFieldMixin.__str__` — `self.as_hidden(only_initial=True)`
2099. `django/forms/widgets.py:142:16` · call · `Media._js` — `self.merge(*self._js_lists)`
2100. `django/forms/widgets.py:138:25` · call · `Media._css` — `self.merge(*lists)`
2101. `django/forms/widgets.py:1170:32` · call · `SelectDateWidget.get_context` — `self.select_widget( attrs, choices=year_choices )`
2102. `django/forms/widgets.py:1181:33` · call · `SelectDateWidget.get_context` — `self.select_widget( attrs, choices=month_choices )`
2103. `django/forms/widgets.py:1192:31` · call · `SelectDateWidget.get_context` — `self.select_widget( attrs, choices=day_choices, )`
2104. `django/forms/widgets.py:742:21` · call · `ChoiceWidget.optgroups` — `self.create_option( name, subvalue, sublabel, selected, index, subindex=subindex, attrs=attrs, )`
2105. `django/http/multipartparser.py:683:5` · call · `exhaust` — `collections.deque(iterator, maxlen=0)`
2106. `django/http/multipartparser.py:165:22` · call · `MultiPartParser._parse` — `QueryDict(mutable=True)`
2107. `django/http/multipartparser.py:148:20` · call · `MultiPartParser._parse` — `QueryDict(encoding=self._encoding)`
2108. `django/http/multipartparser.py:219:30` · call · `MultiPartParser._parse` — `force_str(field_name, encoding, errors="replace")`
2109. `django/http/multipartparser.py:379:21` · call · `MultiPartParser.handle_file_complete` — `force_str(old_field_name, self._encoding, errors="replace")`
2110. `django/http/multipartparser.py:230:36` · call · `MultiPartParser._parse` — `field_stream.read(size=read_size)`
2111. `django/http/multipartparser.py:237:32` · call · `MultiPartParser._parse` — `field_stream.read(size=read_size)`
2112. `django/http/multipartparser.py:253:37` · call · `MultiPartParser._parse` — `force_str(data, encoding, errors="replace")`
2113. `django/http/multipartparser.py:269:37` · call · `MultiPartParser._parse` — `force_str(file_name, encoding, errors="replace")`
2114. `django/http/request.py:66:20` · call · `HttpRequest.__init__` — `QueryDict(mutable=True)`
2115. `django/http/request.py:67:21` · call · `HttpRequest.__init__` — `QueryDict(mutable=True)`
2116. `django/http/request.py:366:32` · call · `HttpRequest.parse_file_upload` — `ImmutableList( self.upload_handlers, warning=( "You cannot alter upload handlers after the upload has been " "processed." ), )`
2117. `django/http/request.py:616:13` · call · `QueryDict.fromkeys` — `cls("", mutable=True, encoding=encoding)`
2118. `django/http/request.py:836:24` · call · `split_domain_port` — `match.groups(default="")`
2119. `django/http/request.py:246:21` · call · `HttpRequest.get_signed_cookie` — `signing._unsign_cookie( cookie_value, cookie_name=key, salt=salt, max_age=max_age )`
2120. `django/http/request.py:491:20` · call · `HttpRequest.read` — `self._stream.read(*args, **kwargs)`
2121. `django/http/request.py:498:20` · call · `HttpRequest.readline` — `self._stream.readline(*args, **kwargs)`
2122. `django/http/request.py:597:31` · call · `QueryDict.__init__` — `parse_qsl(query_string, **parse_qsl_kwargs)`
2123. `django/http/request.py:435:17` · call · `HttpRequest._load_post_and_files` — `QueryDict(encoding=self._encoding)`
2124. `django/http/request.py:467:26` · call · `HttpRequest._load_post_and_files` — `QueryDict(self.body, encoding="utf-8")`
2125. `django/http/request.py:493:19` · call · `HttpRequest.read` — `UnreadablePostError(*e.args)`
2126. `django/http/request.py:500:19` · call · `HttpRequest.readline` — `UnreadablePostError(*e.args)`
2127. `django/http/request.py:409:23` · call · `HttpRequest.body` — `UnreadablePostError(*e.args)`
2128. `django/http/request.py:471:17` · call · `HttpRequest._load_post_and_files` — `QueryDict(encoding=self._encoding)`
2129. `django/http/response.py:92:17` · call · `ResponseHeaders.__setitem__` — `self._convert_to_charset(value, "latin-1", mime_encode=True)`
2130. `django/http/response.py:290:16` · call · `HttpResponseBase.set_signed_cookie` — `self.set_cookie(key, value, **kwargs)`
2131. `django/http/response.py:300:9` · call · `HttpResponseBase.delete_cookie` — `self.set_cookie( key, max_age=0, path=path, domain=domain, secure=secure, expires="Thu, 01 Jan 1970 00:00:00 GMT", samesite=samesite, )`
2132. `django/http/response.py:342:9` · call · `HttpResponseBase.close` — `signals.request_finished.send(sender=self._handler_class)`
2133. `django/http/response.py:762:16` · call · `JsonResponse.__init__` — `json.dumps(data, cls=encoder, **json_dumps_params)`
2134. `django/http/response.py:252:26` · call · `HttpResponseBase.set_cookie` — `datetime.timedelta(seconds=1)`
2135. `django/http/response.py:515:13` · call · `StreamingHttpResponse.__iter__` — `warnings.warn( "StreamingHttpResponse must consume asynchronous iterators in order to " "serve them synchronously. Use a synchronous iterator instead.", Warning, stacklevel=2, )`
2136. `django/http/response.py:536:13` · call · `StreamingHttpResponse.__aiter__` — `warnings.warn( "StreamingHttpResponse must consume synchronous iterators in order to " "serve them asynchronously. Use an asynchronous iterator instead.", Warning, stacklevel=2, )`
2137. `django/http/response.py:248:35` · call · `HttpResponseBase.set_cookie` — `datetime.datetime.now(tz=datetime.timezone.utc)`
2138. `django/http/response.py:81:25` · call · `ResponseHeaders._convert_to_charset` — `Header(value, "utf-8", maxlinelen=sys.maxsize)`
2139. `django/middleware/cache.py:183:21` · call · `FetchFromCacheMiddleware.process_request` — `get_cache_key(request, self.key_prefix, "GET", cache=self.cache)`
2140. `django/middleware/cache.py:143:25` · call · `UpdateCacheMiddleware.process_response` — `learn_cache_key( request, response, timeout, self.key_prefix, cache=self.cache )`
2141. `django/middleware/cache.py:190:25` · call · `FetchFromCacheMiddleware.process_request` — `get_cache_key( request, self.key_prefix, "HEAD", cache=self.cache )`
2142. `django/middleware/common.py:83:20` · call · `CommonMiddleware.get_full_path_with_slash` — `request.get_full_path(force_append_slash=True)`
2143. `django/middleware/csrf.py:56:12` · call · `_get_new_csrf_string` — `get_random_string(CSRF_SECRET_LENGTH, allowed_chars=CSRF_ALLOWED_CHARS)`
2144. `django/middleware/gzip.py:57:34` · call · `GZipMiddleware.process_response` — `compress_string( response.content, max_random_bytes=self.max_random_bytes, )`
2145. `django/middleware/gzip.py:48:46` · call · `GZipMiddleware.process_response` — `compress_sequence( response.streaming_content, max_random_bytes=self.max_random_bytes, )`
2146. `django/middleware/gzip.py:41:31` · call · `GZipMiddleware.process_response.gzip_wrapper` — `compress_string( chunk, max_random_bytes=self.max_random_bytes, )`
2147. `django/middleware/http.py:28:20` · call · `ConditionalGetMiddleware.process_response` — `get_conditional_response( request, etag=etag, last_modified=last_modified, response=response, )`
2148. `django/middleware/locale.py:25:20` · call · `LocaleMiddleware.process_request` — `translation.get_language_from_request( request, check_path=i18n_patterns_used )`
2149. `django/middleware/locale.py:67:32` · call · `LocaleMiddleware.process_response` — `request.get_full_path( force_append_slash=path_needs_slash )`
2150. `django/shortcuts.py:25:15` · call · `render` — `loader.render_to_string(template_name, context, request, using=using)`
2151. `django/shortcuts.py:51:9` · call · `redirect` — `resolve_url(to, *args, **kwargs)`
2152. `django/shortcuts.py:90:16` · call · `get_object_or_404` — `queryset.get(*args, **kwargs)`
2153. `django/shortcuts.py:131:21` · call · `get_list_or_404` — `queryset.filter(*args, **kwargs)`
2154. `django/shortcuts.py:184:16` · call · `resolve_url` — `reverse(to, args=args, kwargs=kwargs)`
2155. `django/shortcuts.py:109:22` · call · `aget_object_or_404` — `queryset.aget(*args, **kwargs)`
2156. `django/shortcuts.py:150:38` · call · `aget_list_or_404` — `queryset.filter(*args, **kwargs)`
2157. `django/template/autoreload.py:48:2` · call · `watch_for_template_changes` — `receiver(autoreload_started, dispatch_uid="template_loaders_watch_changes")`
2158. `django/template/autoreload.py:54:2` · call · `template_changed` — `receiver(file_changed, dispatch_uid="template_loaders_file_changed")`
2159. `django/template/backends/django.py:28:23` · call · `DjangoTemplates.__init__` — `Engine(self.dirs, self.app_dirs, **options)`
2160. `django/template/backends/django.py:103:19` · call · `Template.render` — `make_context( context, request, autoescape=self.backend.engine.autoescape )`
2161. `django/template/backends/dummy.py:39:15` · call · `TemplateStrings.get_template` — `TemplateDoesNotExist(template_name, tried=tried, backend=self)`
2162. `django/template/backends/jinja2.py:35:20` · call · `Jinja2.__init__` — `environment_cls(**options)`
2163. `django/template/backends/jinja2.py:59:23` · call · `Template.__init__` — `Origin( name=template.filename, template_name=template.name, )`
2164. `django/template/backends/jinja2.py:44:19` · call · `Jinja2.get_template` — `TemplateDoesNotExist(exc.name, backend=self)`
2165. `django/template/base.py:1056:13` · call · `render_value_in_context` — `template_localtime(value, use_tz=context.use_tz)`
2166. `django/template/base.py:1057:13` · call · `render_value_in_context` — `localize(value, use_l10n=context.use_l10n)`
2167. `django/template/base.py:748:27` · call · `FilterExpression.resolve` — `func(obj, autoescape=context.autoescape, *arg_vals)`
2168. `django/template/base.py:750:27` · call · `FilterExpression.resolve` — `func(obj, *arg_vals)`
2169. `django/template/base.py:943:13` · call · `Variable._resolve_lookup` — `logger.debug( "Exception while resolving variable '%s' in template '%s'.", bit, template_name, exc_info=True, )`
2170. `django/template/context.py:60:16` · call · `BaseContext.push` — `ContextDict(self, *dicts, **kwargs)`
2171. `django/template/context.py:295:19` · call · `make_context` — `Context(context, **kwargs)`
2172. `django/template/context.py:300:19` · call · `make_context` — `RequestContext(request, **kwargs)`
2173. `django/template/defaultfilters.py:60:2` · call · `addslashes` — `register.filter(is_safe=True)`
2174. `django/template/defaultfilters.py:71:2` · call · `capfirst` — `register.filter(is_safe=True)`
2175. `django/template/defaultfilters.py:85:2` · call · `json_script` — `register.filter(is_safe=True)`
2176. `django/template/defaultfilters.py:94:2` · call · `floatformat` — `register.filter(is_safe=True)`
2177. `django/template/defaultfilters.py:222:2` · call · `iriencode` — `register.filter(is_safe=True)`
2178. `django/template/defaultfilters.py:229:2` · call · `linenumbers` — `register.filter(is_safe=True, needs_autoescape=True)`
2179. `django/template/defaultfilters.py:246:2` · call · `lower` — `register.filter(is_safe=True)`
2180. `django/template/defaultfilters.py:253:2` · call · `make_list` — `register.filter(is_safe=False)`
2181. `django/template/defaultfilters.py:265:2` · call · `slugify` — `register.filter(is_safe=True)`
2182. `django/template/defaultfilters.py:276:2` · call · `stringformat` — `register.filter(is_safe=True)`
2183. `django/template/defaultfilters.py:295:2` · call · `title` — `register.filter(is_safe=True)`
2184. `django/template/defaultfilters.py:303:2` · call · `truncatechars` — `register.filter(is_safe=True)`
2185. `django/template/defaultfilters.py:314:2` · call · `truncatechars_html` — `register.filter(is_safe=True)`
2186. `django/template/defaultfilters.py:328:2` · call · `truncatewords` — `register.filter(is_safe=True)`
2187. `django/template/defaultfilters.py:342:2` · call · `truncatewords_html` — `register.filter(is_safe=True)`
2188. `django/template/defaultfilters.py:356:2` · call · `upper` — `register.filter(is_safe=False)`
2189. `django/template/defaultfilters.py:363:2` · call · `urlencode` — `register.filter(is_safe=False)`
2190. `django/template/defaultfilters.py:380:2` · call · `urlize` — `register.filter(is_safe=True, needs_autoescape=True)`
2191. `django/template/defaultfilters.py:387:2` · call · `urlizetrunc` — `register.filter(is_safe=True, needs_autoescape=True)`
2192. `django/template/defaultfilters.py:401:2` · call · `wordcount` — `register.filter(is_safe=False)`
2193. `django/template/defaultfilters.py:408:2` · call · `wordwrap` — `register.filter(is_safe=True)`
2194. `django/template/defaultfilters.py:415:2` · call · `ljust` — `register.filter(is_safe=True)`
2195. `django/template/defaultfilters.py:422:2` · call · `rjust` — `register.filter(is_safe=True)`
2196. `django/template/defaultfilters.py:429:2` · call · `center` — `register.filter(is_safe=True)`
2197. `django/template/defaultfilters.py:452:2` · call · `escape_filter` — `register.filter("escape", is_safe=True)`
2198. `django/template/defaultfilters.py:459:2` · call · `escapeseq` — `register.filter(is_safe=True)`
2199. `django/template/defaultfilters.py:469:2` · call · `force_escape` — `register.filter(is_safe=True)`
2200. `django/template/defaultfilters.py:480:2` · call · `linebreaks_filter` — `register.filter("linebreaks", is_safe=True, needs_autoescape=True)`
2201. `django/template/defaultfilters.py:492:2` · call · `linebreaksbr` — `register.filter(is_safe=True, needs_autoescape=True)`
2202. `django/template/defaultfilters.py:506:2` · call · `safe` — `register.filter(is_safe=True)`
2203. `django/template/defaultfilters.py:513:2` · call · `safeseq` — `register.filter(is_safe=True)`
2204. `django/template/defaultfilters.py:523:2` · call · `striptags` — `register.filter(is_safe=True)`
2205. `django/template/defaultfilters.py:573:2` · call · `dictsort` — `register.filter(is_safe=False)`
2206. `django/template/defaultfilters.py:585:2` · call · `dictsortreversed` — `register.filter(is_safe=False)`
2207. `django/template/defaultfilters.py:597:2` · call · `first` — `register.filter(is_safe=False)`
2208. `django/template/defaultfilters.py:606:2` · call · `join` — `register.filter(is_safe=True, needs_autoescape=True)`
2209. `django/template/defaultfilters.py:619:2` · call · `last` — `register.filter(is_safe=True)`
2210. `django/template/defaultfilters.py:628:2` · call · `length` — `register.filter(is_safe=False)`
2211. `django/template/defaultfilters.py:637:2` · call · `random` — `register.filter(is_safe=True)`
2212. `django/template/defaultfilters.py:646:2` · call · `slice_filter` — `register.filter("slice", is_safe=True)`
2213. `django/template/defaultfilters.py:664:2` · call · `unordered_list` — `register.filter(is_safe=True, needs_autoescape=True)`
2214. `django/template/defaultfilters.py:740:2` · call · `add` — `register.filter(is_safe=False)`
2215. `django/template/defaultfilters.py:752:2` · call · `get_digit` — `register.filter(is_safe=False)`
2216. `django/template/defaultfilters.py:778:2` · call · `date` — `register.filter(expects_localtime=True, is_safe=False)`
2217. `django/template/defaultfilters.py:792:2` · call · `time` — `register.filter(expects_localtime=True, is_safe=False)`
2218. `django/template/defaultfilters.py:806:2` · call · `timesince_filter` — `register.filter("timesince", is_safe=False)`
2219. `django/template/defaultfilters.py:819:2` · call · `timeuntil_filter` — `register.filter("timeuntil", is_safe=False)`
2220. `django/template/defaultfilters.py:835:2` · call · `default` — `register.filter(is_safe=False)`
2221. `django/template/defaultfilters.py:841:2` · call · `default_if_none` — `register.filter(is_safe=False)`
2222. `django/template/defaultfilters.py:849:2` · call · `divisibleby` — `register.filter(is_safe=False)`
2223. `django/template/defaultfilters.py:855:2` · call · `yesno` — `register.filter(is_safe=False)`
2224. `django/template/defaultfilters.py:894:2` · call · `filesizeformat` — `register.filter(is_safe=True)`
2225. `django/template/defaultfilters.py:937:2` · call · `pluralize` — `register.filter(is_safe=False)`
2226. `django/template/defaultfilters.py:979:2` · call · `phone2numeric_filter` — `register.filter("phone2numeric", is_safe=True)`
2227. `django/template/defaultfilters.py:985:2` · call · `pprint` — `register.filter(is_safe=True)`
2228. `django/template/defaultfilters.py:377:12` · call · `urlencode` — `quote(value, **kwargs)`
2229. `django/template/defaultfilters.py:47:18` · call · `stringfilter._dec` — `func(first, *args, **kwargs)`
2230. `django/template/defaultfilters.py:203:48` · call · `floatformat` — `Context(prec=prec)`
2231. `django/template/defaultfilters.py:384:22` · call · `urlize` — `_urlize(value, nofollow=True, autoescape=autoescape)`
2232. `django/template/defaulttags.py:1172:2` · call · `querystring` — `register.simple_tag(name="querystring", takes_context=True)`
2233. `django/template/defaulttags.py:1030:12` · call · `ifchanged` — `IfChangedNode(nodelist_true, nodelist_false, *values)`
2234. `django/template/defaulttags.py:1531:21` · call · `do_with` — `token_kwargs(remaining_bits, parser, support_legacy=True)`
2235. `django/template/defaulttags.py:1542:12` · call · `do_with` — `WithNode(None, None, nodelist, extra_context=extra_context)`
2236. `django/template/defaulttags.py:365:16` · call · `RegroupNode.resolve_expression` — `self.expression.resolve(context, ignore_failures=True)`
2237. `django/template/defaulttags.py:368:20` · call · `RegroupNode.render` — `self.target.resolve(context, ignore_failures=True)`
2238. `django/template/defaulttags.py:662:16` · call · `cycle` — `CycleNode(values, name, silent=silent)`
2239. `django/template/defaulttags.py:886:16` · call · `TemplateLiteral.eval` — `self.value.resolve(context, ignore_failures=True)`
2240. `django/template/defaulttags.py:141:14` · call · `FilterNode.render` — `context.push(var=output)`
2241. `django/template/defaulttags.py:153:21` · call · `FirstOfNode.render` — `var.resolve(context, ignore_failures=True)`
2242. `django/template/defaulttags.py:194:22` · call · `ForNode.render` — `self.sequence.resolve(context, ignore_failures=True)`
2243. `django/template/defaulttags.py:344:20` · call · `LoremNode.render` — `words(count, common=self.common)`
2244. `django/template/defaulttags.py:346:21` · call · `LoremNode.render` — `paragraphs(count, common=self.common)`
2245. `django/template/defaulttags.py:398:26` · call · `NowNode.render` — `datetime.now(tz=tzinfo)`
2246. `django/template/defaulttags.py:480:19` · call · `URLNode.render` — `reverse(view_name, args=args, kwargs=kwargs, current_app=current_app)`
2247. `django/template/defaulttags.py:549:14` · call · `WithNode.render` — `context.push(**values)`
2248. `django/template/defaulttags.py:271:17` · call · `IfChangedNode.render` — `var.resolve(context, ignore_failures=True)`
2249. `django/template/engine.py:163:15` · call · `Engine.find_template` — `TemplateDoesNotExist(name, tried=tried)`
2250. `django/template/engine.py:170:16` · call · `Engine.from_string` — `Template(template_code, engine=self)`
2251. `django/template/engine.py:149:20` · call · `Engine.find_template_loader` — `loader_class(self, *args)`
2252. `django/template/engine.py:180:24` · call · `Engine.get_template` — `Template(template, origin, template_name, engine=self)`
2253. `django/template/engine.py:159:28` · call · `Engine.find_template` — `loader.get_template(name, skip=skip)`
2254. `django/template/engine.py:197:29` · call · `Engine.render_to_string` — `Context(context, autoescape=self.autoescape)`
2255. `django/template/library.py:324:18` · call · `SimpleNode.render` — `self.func(*resolved_args, **resolved_kwargs)`
2256. `django/template/library.py:362:17` · call · `InclusionNode.render` — `self.func(*resolved_args, **resolved_kwargs)`
2257. `django/template/library.py:68:24` · call · `Library.filter.dec` — `self.filter_function(func, **flags)`
2258. `django/template/library.py:74:24` · call · `Library.filter` — `self.filter_function(name, **flags)`
2259. `django/template/library.py:78:28` · call · `Library.filter.dec` — `self.filter(name, func, **flags)`
2260. `django/template/loader.py:19:11` · call · `get_template` — `TemplateDoesNotExist(template_name, chain=chain)`
2261. `django/template/loader.py:59:20` · call · `render_to_string` — `select_template(template_name, using=using)`
2262. `django/template/loader.py:61:20` · call · `render_to_string` — `get_template(template_name, using=using)`
2263. `django/template/loader_tags.py:109:28` · call · `ExtendsNode.find_template` — `context.template.engine.find_template( template_name, skip=history, )`
2264. `django/template/loader_tags.py:158:14` · call · `ExtendsNode.render` — `context.render_context.push_state(compiled_parent, isolated_context=False)`
2265. `django/template/loader_tags.py:209:14` · call · `IncludeNode.render` — `context.push(**values)`
2266. `django/template/loader_tags.py:339:21` · call · `do_include` — `token_kwargs(remaining_bits, parser, support_legacy=False)`
2267. `django/template/loaders/base.py:35:15` · call · `Loader.get_template` — `TemplateDoesNotExist(template_name, tried=tried)`
2268. `django/template/loaders/filesystem.py:41:19` · call · `Loader.get_template_sources` — `Origin( name=name, template_name=template_name, loader=self, )`
2269. `django/template/loaders/locmem.py:22:15` · call · `Loader.get_template_sources` — `Origin( name=template_name, template_name=template_name, loader=self, )`
2270. `django/template/response.py:72:20` · call · `SimpleTemplateResponse.resolve_template` — `select_template(template, using=self.using)`
2271. `django/template/response.py:74:20` · call · `SimpleTemplateResponse.resolve_template` — `get_template(template, using=self.using)`
2272. `django/templatetags/i18n.py:511:21` · call · `do_block_translate` — `token_kwargs(remaining_bits, parser, support_legacy=True)`
2273. `django/templatetags/i18n.py:517:21` · call · `do_block_translate` — `token_kwargs(remaining_bits, parser, support_legacy=True)`
2274. `django/templatetags/i18n.py:199:26` · call · `BlockTranslateNode.render` — `self.render(context, nested=True)`
2275. `django/templatetags/l10n.py:7:2` · call · `localize` — `register.filter(is_safe=False)`
2276. `django/templatetags/l10n.py:15:2` · call · `unlocalize` — `register.filter(is_safe=False)`
2277. `django/templatetags/l10n.py:12:16` · call · `localize` — `formats.localize(value, use_l10n=True)`
2278. `django/templatetags/l10n.py:20:16` · call · `unlocalize` — `formats.localize(value, use_l10n=False)`
2279. `django/test/client.py:475:16` · call · `RequestFactory.get` — `self.generic( "GET", path, secure=secure, headers=headers, query_params=query_params, **extra, )`
2280. `django/test/client.py:499:16` · call · `RequestFactory.post` — `self.generic( "POST", path, post_data, content_type, secure=secure, headers=headers, query_params=query_params, **extra, )`
2281. `django/test/client.py:518:16` · call · `RequestFactory.head` — `self.generic( "HEAD", path, secure=secure, headers=headers, query_params=query_params, **extra, )`
2282. `django/test/client.py:529:16` · call · `RequestFactory.trace` — `self.generic( "TRACE", path, secure=secure, headers=headers, query_params=query_params, **extra, )`
2283. `django/test/client.py:550:16` · call · `RequestFactory.options` — `self.generic( "OPTIONS", path, data, content_type, secure=secure, headers=headers, query_params=query_params, **extra, )`
2284. `django/test/client.py:574:16` · call · `RequestFactory.put` — `self.generic( "PUT", path, data, content_type, secure=secure, headers=headers, query_params=query_params, **extra, )`
2285. `django/test/client.py:598:16` · call · `RequestFactory.patch` — `self.generic( "PATCH", path, data, content_type, secure=secure, headers=headers, query_params=query_params, **extra, )`
2286. `django/test/client.py:622:16` · call · `RequestFactory.delete` — `self.generic( "DELETE", path, data, content_type, secure=secure, headers=headers, query_params=query_params, **extra, )`
2287. `django/test/client.py:671:16` · call · `RequestFactory.generic` — `self.request(**r)`
2288. `django/test/client.py:782:16` · call · `AsyncRequestFactory.generic` — `self.request(**s)`
2289. `django/test/client.py:838:16` · call · `ClientMixin.login` — `authenticate(**credentials)`
2290. `django/test/client.py:1005:16` · call · `ClientMixin._follow_redirect` — `request_method( path, data=data, content_type=content_type, follow=False, headers=headers, query_params=query_params, **extra, )`
2291. `django/test/client.py:1073:19` · call · `Client.request` — `self._base_environ(**request)`
2292. `django/test/client.py:1080:9` · call · `Client.request` — `signals.template_rendered.connect(on_template_render, dispatch_uid=signal_uid)`
2293. `django/test/client.py:1083:9` · call · `Client.request` — `got_request_exception.connect(self.store_exc_info, dispatch_uid=exception_uid)`
2294. `django/test/client.py:1431:17` · call · `AsyncClient.request` — `self._base_scope(**request)`
2295. `django/test/client.py:1437:9` · call · `AsyncClient.request` — `signals.template_rendered.connect(on_template_render, dispatch_uid=signal_uid)`
2296. `django/test/client.py:1440:9` · call · `AsyncClient.request` — `got_request_exception.connect(self.store_exc_info, dispatch_uid=exception_uid)`
2297. `django/test/client.py:224:13` · call · `AsyncClientHandler.__call__` — `self.load_middleware(is_async=True)`
2298. `django/test/client.py:399:45` · call · `RequestFactory.__init__` — `urlencode(query_params, doseq=True)`
2299. `django/test/client.py:436:28` · call · `RequestFactory.request` — `self._base_environ(**request)`
2300. `django/test/client.py:448:20` · call · `RequestFactory._encode_data` — `force_bytes(data, encoding=charset)`
2301. `django/test/client.py:458:16` · call · `RequestFactory._encode_json` — `json.dumps(data, cls=self.json_encoder)`
2302. `django/test/client.py:665:37` · call · `RequestFactory.generic` — `urlencode(query_params, doseq=True)`
2303. `django/test/client.py:730:13` · call · `AsyncRequestFactory.request` — `self._base_scope(**request)`
2304. `django/test/client.py:766:33` · call · `AsyncRequestFactory.generic` — `urlencode(query_params, doseq=True)`
2305. `django/test/client.py:848:22` · call · `ClientMixin.alogin` — `aauthenticate(**credentials)`
2306. `django/test/client.py:955:30` · call · `ClientMixin._parse_json` — `json.loads(response.text, **extra)`
2307. `django/test/client.py:1023:19` · call · `ClientMixin._ensure_redirects_not_cyclic` — `RedirectCycleError("Redirect loop detected.", last_response=response)`
2308. `django/test/client.py:1028:19` · call · `ClientMixin._ensure_redirects_not_cyclic` — `RedirectCycleError("Too many redirects.", last_response=response)`
2309. `django/test/client.py:1087:13` · call · `Client.request` — `signals.template_rendered.disconnect(dispatch_uid=signal_uid)`
2310. `django/test/client.py:1088:13` · call · `Client.request` — `got_request_exception.disconnect(dispatch_uid=exception_uid)`
2311. `django/test/client.py:1136:24` · call · `Client.get` — `self._handle_redirects( response, data=data, headers=headers, query_params=query_params, **extra )`
2312. `django/test/client.py:1166:24` · call · `Client.post` — `self._handle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2313. `django/test/client.py:1199:24` · call · `Client.head` — `self._handle_redirects( response, data=data, headers=headers, query_params=query_params, **extra )`
2314. `django/test/client.py:1229:24` · call · `Client.options` — `self._handle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2315. `django/test/client.py:1264:24` · call · `Client.put` — `self._handle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2316. `django/test/client.py:1299:24` · call · `Client.patch` — `self._handle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2317. `django/test/client.py:1334:24` · call · `Client.delete` — `self._handle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2318. `django/test/client.py:1367:24` · call · `Client.trace` — `self._handle_redirects( response, data=data, headers=headers, query_params=query_params, **extra )`
2319. `django/test/client.py:1387:24` · call · `Client._handle_redirects` — `self._follow_redirect( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2320. `django/test/client.py:1444:13` · call · `AsyncClient.request` — `signals.template_rendered.disconnect(dispatch_uid=signal_uid)`
2321. `django/test/client.py:1445:13` · call · `AsyncClient.request` — `got_request_exception.disconnect(dispatch_uid=exception_uid)`
2322. `django/test/client.py:1493:30` · call · `AsyncClient.get` — `self._ahandle_redirects( response, data=data, headers=headers, query_params=query_params, **extra )`
2323. `django/test/client.py:1523:30` · call · `AsyncClient.post` — `self._ahandle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2324. `django/test/client.py:1556:30` · call · `AsyncClient.head` — `self._ahandle_redirects( response, data=data, headers=headers, query_params=query_params, **extra )`
2325. `django/test/client.py:1586:30` · call · `AsyncClient.options` — `self._ahandle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2326. `django/test/client.py:1621:30` · call · `AsyncClient.put` — `self._ahandle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2327. `django/test/client.py:1656:30` · call · `AsyncClient.patch` — `self._ahandle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2328. `django/test/client.py:1691:30` · call · `AsyncClient.delete` — `self._ahandle_redirects( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2329. `django/test/client.py:1724:30` · call · `AsyncClient.trace` — `self._ahandle_redirects( response, data=data, headers=headers, query_params=query_params, **extra )`
2330. `django/test/client.py:1744:30` · call · `AsyncClient._ahandle_redirects` — `self._follow_redirect( response, data=data, content_type=content_type, headers=headers, query_params=query_params, **extra, )`
2331. `django/test/client.py:260:19` · call · `AsyncClientHandler.__call__` — `sync_to_async(response.close, thread_sensitive=False)`
2332. `django/test/html.py:161:16` · call · `Element.count` — `self._count(element, count=True)`
2333. `django/test/html.py:158:16` · call · `Element.__contains__` — `self._count(element, count=False)`
2334. `django/test/html.py:136:22` · call · `Element._count` — `child._count(element, count=count)`
2335. `django/test/runner.py:453:14` · call · `_run_subsuite` — `runner_class(failfast=failfast, buffer=buffer)`
2336. `django/test/runner.py:1161:15` · call · `shuffle_tests` — `shuffler.shuffle(tests_by_type, key=_class_shuffle_key)`
2337. `django/test/runner.py:432:9` · call · `_init_worker` — `setup_test_environment(debug=debug_mode)`
2338. `django/test/runner.py:574:9` · call · `ParallelTestSuite.handle_event` — `handler(test, *args)`
2339. `django/test/runner.py:606:13` · call · `Shuffler._hash_text` — `hashlib.new(cls.hash_algorithm, usedforsecurity=False)`
2340. `django/test/runner.py:723:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--failfast", action="store_true", help="Stops the test suite after the first failure.", )`
2341. `django/test/runner.py:728:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "-t", "--top-level-directory", dest="top_level", help="Top level of project for unittest discovery.", )`
2342. `django/test/runner.py:734:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "-p", "--pattern", default="test*.py", help="The test matching pattern. Defaults to test*.py.", )`
2343. `django/test/runner.py:740:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--keepdb", action="store_true", help="Preserves the test DB between runs." )`
2344. `django/test/runner.py:743:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--shuffle", nargs="?", default=False, type=int, metavar="SEED", help="Shuffles test case order.", )`
2345. `django/test/runner.py:751:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "-r", "--reverse", action="store_true", help="Reverses test case order.", )`
2346. `django/test/runner.py:757:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--debug-mode", action="store_true", help="Sets settings.DEBUG to True.", )`
2347. `django/test/runner.py:762:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "-d", "--debug-sql", action="store_true", help="Prints logged SQL queries on failure.", )`
2348. `django/test/runner.py:768:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--parallel", nargs="?", const="auto", default=0, type=parallel_type, metavar="N", help=( "Run tests using up to N parallel processes. Use the value " '"auto" to run one test process for each processor core.' ), )`
2349. `django/test/runner.py:780:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--tag", action="append", dest="tags", help="Run only tests with the specified tag. Can be used multiple times.", )`
2350. `django/test/runner.py:786:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--exclude-tag", action="append", dest="exclude_tags", help="Do not run tests with the specified tag. Can be used multiple times.", )`
2351. `django/test/runner.py:792:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--pdb", action="store_true", help="Runs a debugger (pdb, or ipdb if installed) on error or failure.", )`
2352. `django/test/runner.py:797:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "-b", "--buffer", action="store_true", help="Discard output from passing tests.", )`
2353. `django/test/runner.py:803:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--no-faulthandler", action="store_false", dest="enable_faulthandler", help="Disables the Python faulthandler module during tests.", )`
2354. `django/test/runner.py:809:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--timing", action="store_true", help=("Output timings, including database set up and total run time."), )`
2355. `django/test/runner.py:814:9` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "-k", action="append", dest="test_name_patterns", help=( "Only run test methods and classes that match the pattern " "or substring. Can be used multiple times. Same as " "unittest -k option." ), )`
2356. `django/test/runner.py:859:9` · call · `DiscoverRunner.setup_test_environment` — `setup_test_environment(debug=self.debug_mode)`
2357. `django/test/runner.py:865:20` · call · `DiscoverRunner.setup_shuffler` — `Shuffler(seed=self.shuffle)`
2358. `django/test/runner.py:978:16` · call · `DiscoverRunner.setup_databases` — `_setup_databases( self.verbosity, self.interactive, time_keeper=self.time_keeper, keepdb=self.keepdb, debug_sql=self.debug_sql, parallel=self.parallel, **kwargs, )`
2359. `django/test/runner.py:1008:9` · call · `DiscoverRunner.run_checks` — `call_command("check", verbosity=self.verbosity, databases=databases)`
2360. `django/test/runner.py:1012:18` · call · `DiscoverRunner.run_suite` — `self.test_runner(**kwargs)`
2361. `django/test/runner.py:1022:9` · call · `DiscoverRunner.teardown_databases` — `_teardown_databases( old_config, verbosity=self.verbosity, parallel=self.parallel, keepdb=self.keepdb, )`
2362. `django/test/runner.py:430:13` · call · `_init_worker` — `process_setup(*process_setup_args)`
2363. `django/test/runner.py:825:13` · call · `DiscoverRunner.add_arguments` — `parser.add_argument( "--durations", dest="durations", type=int, default=None, metavar="N", help="Show the N slowest test cases (N=0 for all).", )`
2364. `django/test/runner.py:909:21` · call · `DiscoverRunner.load_tests_for_label` — `self.test_loader.discover(start_dir=label, **kwargs)`
2365. `django/test/runner.py:949:13` · call · `DiscoverRunner.build_suite` — `reorder_tests( all_tests, test_types, shuffler=self._shuffler, reverse=self.reverse, )`
2366. `django/test/runner.py:1080:26` · call · `DiscoverRunner.run_tests` — `self.setup_databases( aliases=databases, serialized_aliases=suite.serialized_aliases, )`
2367. `django/test/runner.py:1222:20` · call · `reorder_tests` — `reorder_test_bin(tests, shuffler=shuffler, reverse=reverse)`
2368. `django/test/runner.py:101:17` · call · `DebugSQLTextTestResult.printErrorList` — `sqlparse.format(sql_debug, reindent=True, keyword_case="upper")`
2369. `django/test/runner.py:218:32` · call · `RemoteTestResult.check_picklable` — `textwrap.fill( original_exc_txt, 75, initial_indent=" ", subsequent_indent=" " )`
2370. `django/test/runner.py:222:30` · call · `RemoteTestResult.check_picklable` — `textwrap.fill( pickle_exc_txt, 75, initial_indent=" ", subsequent_indent=" " )`
2371. `django/test/selenium.py:111:9` · call · `ChangeWindowSize.__enter__` — `self.selenium.set_window_size(*self.new_size)`
2372. `django/test/selenium.py:211:9` · call · `SeleniumTestCase.set_emulated_media` — `self.selenium.execute( driver_command="executeCdpCommand", params={"cmd": "Emulation.setEmulatedMedia", "params": params}, )`
2373. `django/test/selenium.py:218:9` · call · `SeleniumTestCase.high_contrast` — `self.set_emulated_media(features=[{"name": "forced-colors", "value": "active"}])`
2374. `django/test/selenium.py:233:9` · call · `SeleniumTestCase.take_screenshot` — `path.parent.mkdir(exist_ok=True, parents=True)`
2375. `django/test/selenium.py:100:20` · call · `SeleniumTestCaseBase.create_webdriver` — `webdriver.Remote(command_executor=self.selenium_hub, options=options)`
2376. `django/test/selenium.py:223:17` · call · `SeleniumTestCase.high_contrast` — `self.set_emulated_media( features=[{"name": "forced-colors", "value": "none"}] )`
2377. `django/test/selenium.py:141:32` · call · `SeleniumTestCase.__init_subclass__.test` — `_func(self, *args, **kwargs)`
2378. `django/test/signals.py:73:21` · call · `update_connections_time_zone` — `connections.all(initialized_only=True)`
2379. `django/test/testcases.py:343:9` · call · `SimpleTestCase.debug` — `self._setup_and_call(debug_result, debug=True)`
2380. `django/test/testcases.py:416:16` · call · `SimpleTestCase.settings` — `override_settings(**kwargs)`
2381. `django/test/testcases.py:423:16` · call · `SimpleTestCase.modify_settings` — `modify_settings(**kwargs)`
2382. `django/test/testcases.py:869:16` · call · `SimpleTestCase.assertRaisesMessage` — `self._assertFooMessage( self.assertRaises, "exception", expected_exception, expected_message, *args, **kwargs, )`
2383. `django/test/testcases.py:883:16` · call · `SimpleTestCase.assertWarnsMessage` — `self._assertFooMessage( self.assertWarns, "warning", expected_warning, expected_message, *args, **kwargs, )`
2384. `django/test/testcases.py:918:20` · call · `SimpleTestCase.assertFieldOutput` — `fieldclass(*field_args, **field_kwargs)`
2385. `django/test/testcases.py:1015:9` · call · `SimpleTestCase.assertNotInHTML` — `self.assertInHTML(needle, haystack, count=0, msg_prefix=msg_prefix)`
2386. `django/test/testcases.py:1032:9` · call · `SimpleTestCase.assertJSONEqual` — `self.assertEqual(data, expected_data, msg=msg)`
2387. `django/test/testcases.py:1049:9` · call · `SimpleTestCase.assertJSONNotEqual` — `self.assertNotEqual(data, expected_data, msg=msg)`
2388. `django/test/testcases.py:1169:24` · call · `TransactionTestCase._pre_setup` — `cls._databases_names(include_mirrors=False)`
2389. `django/test/testcases.py:1200:24` · call · `TransactionTestCase._fixture_setup` — `cls._databases_names(include_mirrors=False)`
2390. `django/test/testcases.py:1256:24` · call · `TransactionTestCase._fixture_teardown` — `self._databases_names(include_mirrors=False)`
2391. `django/test/testcases.py:1772:16` · call · `LiveServerThread._create_server` — `self.server_class( (self.host, self.port), QuietWSGIRequestHandler, allow_reuse_address=False, connections_override=connections_override, )`
2392. `django/test/testcases.py:1849:16` · call · `LiveServerTestCase._create_server_thread` — `cls.server_thread_class( cls.host, cls.static_handler, connections_override=connections_override, port=cls.port, )`
2393. `django/test/testcases.py:311:13` · call · `SimpleTestCase.ensure_connection_patch_method.patched_ensure_connection` — `real_ensure_connection(self, *args, **kwargs)`
2394. `django/test/testcases.py:854:13` · call · `SimpleTestCase._assertFooMessage` — `callable_obj(*args, **kwargs)`
2395. `django/test/testcases.py:1152:28` · call · `TransactionTestCase._pre_setup` — `cls._databases_names(include_mirrors=False)`
2396. `django/test/testcases.py:1300:13` · call · `TransactionTestCase.assertNumQueries` — `func(*args, **kwargs)`
2397. `django/test/testcases.py:1385:22` · call · `TestCase._enter_atomics` — `transaction.atomic(using=db_name)`
2398. `django/test/testcases.py:1395:13` · call · `TestCase._rollback_atomics` — `transaction.set_rollback(True, using=db_name)`
2399. `django/test/testcases.py:1417:28` · call · `TestCase.setUpClass` — `cls._databases_names(include_mirrors=False)`
2400. `django/test/testcases.py:1445:25` · call · `TestCase.tearDownClass` — `connections.all(initialized_only=True)`
2401. `django/test/testcases.py:1756:26` · call · `LiveServerThread.run` — `self._create_server( connections_override=self.connections_override, )`
2402. `django/test/testcases.py:1826:13` · call · `LiveServerTestCase.setUpClass` — `modify_settings(ALLOWED_HOSTS={"append": cls.allowed_host})`
2403. `django/test/testcases.py:231:35` · call · `SimpleTestCase.setUpClass` — `override_settings(**cls._overridden_settings)`
2404. `django/test/testcases.py:943:35` · call · `SimpleTestCase.assertFieldOutput` — `fieldclass(*field_args, **field_kwargs)`
2405. `django/test/testcases.py:1153:17` · call · `TransactionTestCase._pre_setup` — `emit_post_migrate_signal(verbosity=0, interactive=False, db=db_name)`
2406. `django/test/testcases.py:1218:17` · call · `TransactionTestCase._fixture_setup` — `call_command("loaddata", *cls.fixtures, verbosity=0, database=db_name)`
2407. `django/test/testcases.py:1240:29` · call · `TransactionTestCase._post_teardown` — `connections.all(initialized_only=True)`
2408. `django/test/testcases.py:1472:32` · call · `TestCase._fixture_setup` — `cls._databases_names(include_mirrors=False)`
2409. `django/test/testcases.py:1579:24` · call · `_deferredSkip.decorator.skip_wrapper` — `test_func(*args, **kwargs)`
2410. `django/test/testcases.py:1193:22` · call · `TransactionTestCase._reset_sequences` — `transaction.atomic(using=db_name)`
2411. `django/test/testcases.py:1419:21` · call · `TestCase.setUpClass` — `call_command( "loaddata", *cls.fixtures, verbosity=0, database=db_name, )`
2412. `django/test/utils.py:113:5` · call · `instrumented_test_render` — `template_rendered.send(sender=self, template=self, context=context)`
2413. `django/test/utils.py:755:9` · call · `ignore_warnings.enable` — `self.filter_func("ignore", **self.ignore_kwargs)`
2414. `django/test/utils.py:865:12` · call · `require_jinja2` — `override_settings( TEMPLATES=[ { "BACKEND": "django.template.backends.django.DjangoTemplates", "APP_DIRS": True, }, { "BACKEND": "django.template.backends.jinja2.Jinja2", "APP_DIRS": True, "OPTIONS": {"keep_trailing_newline": True}, }, ] )`
2415. `django/test/utils.py:456:28` · call · `TestContextDecorator.decorate_callable.inner` — `func(*args, **kwargs)`
2416. `django/test/utils.py:447:34` · call · `TestContextDecorator.decorate_callable.inner` — `func(*args, **kwargs)`
2417. `django/urls/base.py:98:20` · call · `reverse` — `resolver._reverse_with_prefix(view, prefix, *args, **kwargs)`
2418. `django/urls/base.py:103:28` · call · `reverse` — `urlencode(query, doseq=True)`
2419. `django/urls/base.py:201:23` · call · `translate_url` — `reverse(to_be_reversed, args=match.args, kwargs=match.kwargs)`
2420. `django/urls/conf.py:95:8` · call · `(module)` — `partial(_path, Pattern=RoutePattern)`
2421. `django/urls/conf.py:96:11` · call · `(module)` — `partial(_path, Pattern=RegexPattern)`
2422. `django/urls/conf.py:71:19` · call · `_path` — `Pattern(route, is_endpoint=False)`
2423. `django/urls/conf.py:73:16` · call · `_path` — `URLResolver( pattern, urlconf_module, kwargs, app_name=app_name, namespace=namespace, )`
2424. `django/urls/conf.py:81:19` · call · `_path` — `Pattern(route, name=name, is_endpoint=True)`
2425. `django/urls/resolvers.py:268:36` · call · `_route_to_regex` — `match_.groups(default="str")`
2426. `django/urls/resolvers.py:742:16` · call · `URLResolver.reverse` — `self._reverse_with_prefix(lookup_view, "", *args, **kwargs)`
2427. `django/urls/resolvers.py:728:40` · call · `URLResolver.url_patterns` — `msg.format(name=self.urlconf_name)`
2428. `django/utils/_os.py:62:5` · call · `safe_makedirs` — `makedirs(name=name, mode=mode, exist_ok=exist_ok, parent_mode=mode)`
2429. `django/utils/_os.py:73:26` · call · `safe_join` — `join(base, *paths)`
2430. `django/utils/_os.py:32:17` · call · `makedirs` — `makedirs( head, mode=parent_mode, exist_ok=exist_ok, parent_mode=parent_mode )`
2431. `django/utils/_os.py:36:17` · call · `makedirs` — `makedirs(head, exist_ok=exist_ok)`
2432. `django/utils/archive.py:172:9` · call · `TarArchive.list` — `self._archive.list(*args, **kwargs)`
2433. `django/utils/archive.py:215:9` · call · `ZipArchive.list` — `self._archive.printdir(*args, **kwargs)`
2434. `django/utils/archive.py:230:17` · call · `ZipArchive.extract` — `os.makedirs(filename, exist_ok=True)`
2435. `django/utils/archive.py:184:21` · call · `TarArchive.extract` — `os.makedirs(filename, exist_ok=True)`
2436. `django/utils/archive.py:234:21` · call · `ZipArchive.extract` — `os.makedirs(dirname, exist_ok=True)`
2437. `django/utils/archive.py:198:25` · call · `TarArchive.extract` — `os.makedirs(dirname, exist_ok=True)`
2438. `django/utils/asyncio.py:26:20` · call · `async_unsafe.decorator.inner` — `func(*args, **kwargs)`
2439. `django/utils/autoreload.py:122:2` · call · `iter_modules_and_files` — `lru_cache(maxsize=1)`
2440. `django/utils/autoreload.py:172:2` · call · `common_roots` — `lru_cache(maxsize=1)`
2441. `django/utils/autoreload.py:652:26` · call · `start_django` — `threading.Thread( target=main_func, args=args, kwargs=kwargs, name="django-main-thread" )`
2442. `django/utils/autoreload.py:273:13` · call · `restart_with_reloader` — `subprocess.run(args, env=new_environ, close_fds=False)`
2443. `django/utils/autoreload.py:342:9` · call · `BaseReloader.run` — `autoreload_started.send(sender=self)`
2444. `django/utils/autoreload.py:369:19` · call · `BaseReloader.notify_file_changed` — `file_changed.send(sender=self, file_path=path)`
2445. `django/utils/autoreload.py:439:16` · call · `WatchmanReloader.client` — `pywatchman.client(timeout=self.client_timeout)`
2446. `django/utils/autoreload.py:64:13` · call · `check_errors.wrapper` — `fn(*args, **kwargs)`
2447. `django/utils/autoreload.py:544:30` · call · `WatchmanReloader._update_watches` — `self.watched_files(include_globs=False)`
2448. `django/utils/autoreload.py:670:13` · call · `run_with_reloader` — `start_django(reloader, main_func, *args, **kwargs)`
2449. `django/utils/autoreload.py:198:19` · call · `common_roots._walk` — `Path(*path)`
2450. `django/utils/autoreload.py:289:13` · call · `BaseReloader.watch_dir` — `logger.debug( "Unable to watch directory %s as it cannot be resolved.", path, exc_info=True, )`
2451. `django/utils/cache.py:128:16` · call · `_precondition_failed` — `HttpResponse(status=412)`
2452. `django/utils/cache.py:286:5` · call · `patch_response_headers` — `patch_cache_control(response, max_age=cache_timeout)`
2453. `django/utils/cache.py:294:5` · call · `add_never_cache_headers` — `patch_cache_control( response, no_cache=True, no_store=True, must_revalidate=True, private=True )`
2454. `django/utils/cache.py:352:11` · call · `_generate_cache_key` — `md5(usedforsecurity=False)`
2455. `django/utils/cache.py:122:13` · call · `set_response_etag` — `md5(response.content, usedforsecurity=False)`
2456. `django/utils/connection.py:84:21` · call · `BaseConnectionHandler.close_all` — `self.all(initialized_only=True)`
2457. `django/utils/datastructures.py:152:16` · call · `MultiValueDict.getlist` — `self._getlist(key, default, force_list=True)`
2458. `django/utils/dateformat.py:271:21` · call · `DateFormat.r` — `make_aware(value, timezone=self.timezone)`
2459. `django/utils/dateparse.py:78:20` · call · `parse_date` — `datetime.date(**kw)`
2460. `django/utils/dateparse.py:101:20` · call · `parse_time` — `datetime.time(**kw)`
2461. `django/utils/dateparse.py:129:20` · call · `parse_datetime` — `datetime.datetime(**kw, tzinfo=tzinfo)`
2462. `django/utils/dateparse.py:154:30` · call · `parse_duration` — `datetime.timedelta(**kw)`
2463. `django/utils/deconstruct.py:61:12` · call · `deconstructible` — `decorator(*args)`
2464. `django/utils/decorators.py:48:16` · call · `_multi_decorate._wrapper` — `bound_method(*args, **kwargs)`
2465. `django/utils/decorators.py:127:26` · call · `make_middleware_decorator._make_decorator._decorator` — `middleware_class(view_func, *m_args, **m_kwargs)`
2466. `django/utils/decorators.py:169:30` · call · `make_middleware_decorator._make_decorator._decorator._view_wrapper` — `_pre_process_request(request, *args, **kwargs)`
2467. `django/utils/decorators.py:185:30` · call · `make_middleware_decorator._make_decorator._decorator._view_wrapper` — `_pre_process_request(request, *args, **kwargs)`
2468. `django/utils/decorators.py:190:36` · call · `make_middleware_decorator._make_decorator._decorator._view_wrapper` — `view_func(request, *args, **kwargs)`
2469. `django/utils/decorators.py:174:42` · call · `make_middleware_decorator._make_decorator._decorator._view_wrapper` — `view_func(request, *args, **kwargs)`
2470. `django/utils/deprecation.py:36:20` · call · `warn_about_renamed_method.__call__.wrapper` — `f(*args, **kwargs)`
2471. `django/utils/deprecation.py:66:27` · call · `RenameMethodsBase.__new__` — `warn_about_renamed_method(class_name, *renamed_method)`
2472. `django/utils/deprecation.py:132:30` · call · `MiddlewareMixin.__acall__` — `sync_to_async( self.process_request, thread_sensitive=True, )`
2473. `django/utils/deprecation.py:138:30` · call · `MiddlewareMixin.__acall__` — `sync_to_async( self.process_response, thread_sensitive=True, )`
2474. `django/utils/encoding.py:135:12` · call · `iri_to_uri` — `quote(iri, safe="/#%[]=:;$&()+,!?*@'~")`
2475. `django/utils/encoding.py:205:12` · call · `escape_uri_path` — `quote(path, safe="/:@&+$,-_.!~*'()")`
2476. `django/utils/encoding.py:71:15` · call · `force_str` — `DjangoUnicodeDecodeError(*e.args)`
2477. `django/utils/feedgenerator.py:297:19` · call · `RssFeed.write` — `SimplerXMLGenerator(outfile, encoding, short_empty_elements=True)`
2478. `django/utils/feedgenerator.py:423:19` · call · `Atom1Feed.write` — `SimplerXMLGenerator(outfile, encoding, short_empty_elements=True)`
2479. `django/utils/feedgenerator.py:281:31` · call · `SyndicationFeed.latest_post_date` — `datetime.datetime.now(tz=datetime.timezone.utc)`
2480. `django/utils/formats.py:184:9` · call · `number_format` — `get_format("DECIMAL_SEPARATOR", lang, use_l10n=use_l10n)`
2481. `django/utils/formats.py:186:9` · call · `number_format` — `get_format("NUMBER_GROUPING", lang, use_l10n=use_l10n)`
2482. `django/utils/formats.py:187:9` · call · `number_format` — `get_format("THOUSAND_SEPARATOR", lang, use_l10n=use_l10n)`
2483. `django/utils/formats.py:208:16` · call · `localize` — `number_format(value, use_l10n=use_l10n)`
2484. `django/utils/formats.py:210:16` · call · `localize` — `date_format(value, "DATETIME_FORMAT", use_l10n=use_l10n)`
2485. `django/utils/formats.py:212:16` · call · `localize` — `date_format(value, use_l10n=use_l10n)`
2486. `django/utils/formats.py:214:16` · call · `localize` — `time_format(value, use_l10n=use_l10n)`
2487. `django/utils/functional.py:201:12` · call · `_lazy_proxy_unpickle` — `lazy(func, *resultclasses)`
2488. `django/utils/functional.py:222:21` · call · `keep_lazy.decorator` — `lazy(func, *resultclasses)`
2489. `django/utils/functional.py:253:16` · call · `new_method_proxy.inner` — `func(_wrapped, *args)`
2490. `django/utils/functional.py:110:20` · call · `lazy.__proxy__.__cast` — `func(*self._args, **self._kw)`
2491. `django/utils/functional.py:231:20` · call · `keep_lazy.decorator.wrapper` — `func(*args, **kwargs)`
2492. `django/utils/functional.py:230:24` · call · `keep_lazy.decorator.wrapper` — `lazy_func(*args, **kwargs)`
2493. `django/utils/functional.py:187:30` · call · `lazy.__wrapper__` — `func(*self._args, **self._kw)`
2494. `django/utils/html.py:111:12` · call · `json_script` — `format_html(template, *args)`
2495. `django/utils/html.py:480:12` · call · `urlize` — `urlizer( text, trim_url_limit=trim_url_limit, nofollow=nofollow, autoescape=autoescape )`
2496. `django/utils/html.py:138:9` · call · `format_html` — `warnings.warn( "Calling format_html() without passing args or kwargs is deprecated.", RemovedInDjango60Warning, stacklevel=2, )`
2497. `django/utils/html.py:145:22` · call · `format_html` — `format_string.format(*args_safe, **kwargs_safe)`
2498. `django/utils/html.py:420:18` · call · `Urlizer.trim_punctuation` — `CountsDict(word=middle)`
2499. `django/utils/html.py:268:22` · call · `smart_urlquote` — `parse_qsl(query, keep_blank_values=True)`
2500. `django/utils/html.py:328:32` · call · `Urlizer.__call__` — `self.handle_word( word, safe_input=safe_input, trim_url_limit=trim_url_limit, nofollow=nofollow, autoescape=autoescape, )`
2501. `django/utils/html.py:370:27` · call · `Urlizer.handle_word` — `self.trim_url(middle, limit=trim_url_limit)`
2502. `django/utils/html.py:469:13` · call · `Urlizer.is_email_simple` — `EmailValidator(allowlist=[])`
2503. `django/utils/html.py:165:17` · call · `format_html_join` — `format_html(format_string, **args)`
2504. `django/utils/html.py:167:22` · call · `format_html_join` — `format_html(format_string, *args)`
2505. `django/utils/html.py:364:25` · call · `Urlizer.handle_word` — `quote(local, safe="")`
2506. `django/utils/html.py:365:26` · call · `Urlizer.handle_word` — `quote(domain, safe="")`
2507. `django/utils/html.py:366:23` · call · `Urlizer.handle_word` — `self.mailto_template.format(local=local, domain=domain)`
2508. `django/utils/http.py:96:12` · call · `http_date` — `formatdate(epoch_seconds, usegmt=True)`
2509. `django/utils/http.py:133:18` · call · `parse_http_date` — `datetime(year, month, day, hour, min, sec, tzinfo=timezone.utc)`
2510. `django/utils/http.py:267:12` · call · `url_has_allowed_host_and_scheme` — `_url_has_allowed_host_and_scheme( url, allowed_hosts, require_https=require_https )`
2511. `django/utils/http.py:120:28` · call · `parse_http_date` — `datetime.now(tz=timezone.utc)`
2512. `django/utils/http.py:356:25` · call · `parse_header_parameters` — `unquote(value, encoding=encoding)`
2513. `django/utils/inspect.py:18:2` · call · `_get_func_parameters` — `functools.lru_cache(maxsize=512)`
2514. `django/utils/inspect.py:12:36` · call · `(module)` — `functools.partial( inspect._signature_from_callable, annotation_format=annotationlib.Format.FORWARDREF, )`
2515. `django/utils/inspect.py:29:12` · call · `_get_callable_parameters` — `_get_func_parameters(func, remove_first=is_method)`
2516. `django/utils/inspect.py:122:16` · call · `signature` — `inspect.signature(obj, annotation_format=annotationlib.Format.FORWARDREF)`
2517. `django/utils/itercompat.py:10:5` · call · `is_iterable` — `warnings.warn( "django.utils.itercompat.is_iterable() is deprecated. " "Use isinstance(..., collections.abc.Iterable) instead.", RemovedInDjango60Warning, stacklevel=2, )`
2518. `django/utils/log.py:129:20` · call · `AdminEmailHandler.emit` — `self.reporter_class(request, is_email=True, *exc_info)`
2519. `django/utils/log.py:135:9` · call · `AdminEmailHandler.emit` — `self.send_mail(subject, message, fail_silently=True, html_message=html_message)`
2520. `django/utils/log.py:143:16` · call · `AdminEmailHandler.connection` — `get_connection(backend=self.email_backend, fail_silently=True)`
2521. `django/utils/safestring.py:59:30` · call · `_safety_decorator.wrapper` — `func(*args, **kwargs)`
2522. `django/utils/termcolors.py:74:25` · call · `make_style` — `colorize(text, opts, **kwargs)`
2523. `django/utils/text.py:53:15` · call · `wrap` — `textwrap.TextWrapper( width=width, break_long_words=False, break_on_hyphens=False, replace_whitespace=False, )`
2524. `django/utils/text.py:352:23` · call · `compress_string` — `gzip_compress(s, compresslevel=6, mtime=0)`
2525. `django/utils/text.py:480:12` · call · `_format_lazy` — `format_string.format(*args, **kwargs)`
2526. `django/utils/text.py:378:10` · call · `compress_sequence` — `GzipFile( filename=filename, mode="wb", compresslevel=6, fileobj=buf, mtime=0 )`
2527. `django/utils/text.py:208:22` · call · `Truncator.chars` — `TruncateCharsHTMLParser(length=length, replacement=truncate)`
2528. `django/utils/text.py:245:22` · call · `Truncator.words` — `TruncateWordsHTMLParser(length=length, replacement=truncate)`
2529. `django/utils/timesince.py:142:12` · call · `timeuntil` — `timesince(d, now, reversed=True, time_strings=time_strings, depth=depth)`
2530. `django/utils/timezone.py:245:12` · call · `make_aware` — `value.replace(tzinfo=timezone)`
2531. `django/utils/timezone.py:40:21` · call · `get_fixed_timezone` — `timedelta(minutes=offset)`
2532. `django/utils/translation/__init__.py:168:12` · call · `_lazy_number_unpickle` — `lazy_number(func, resultclass, number=number, **kwargs)`
2533. `django/utils/translation/__init__.py:262:12` · call · `templatize` — `templatize(src, **kwargs)`
2534. `django/utils/translation/__init__.py:73:13` · call · `Trans.__getattr__` — `autoreload_started.connect( watch_for_translation_changes, dispatch_uid="translation_file_changed" )`
2535. `django/utils/translation/__init__.py:76:13` · call · `Trans.__getattr__` — `file_changed.connect( translation_file_changed, dispatch_uid="translation_file_changed" )`
2536. `django/utils/translation/__init__.py:138:24` · call · `lazy_number.NumberAwareString._translate` — `func(**kwargs)`
2537. `django/utils/translation/trans_real.py:461:2` · call · `check_for_language` — `functools.lru_cache(maxsize=1000)`
2538. `django/utils/translation/trans_real.py:490:2` · call · `get_supported_language_variant` — `functools.lru_cache(maxsize=1000)`
2539. `django/utils/translation/trans_real.py:606:2` · call · `_parse_accept_lang_header` — `functools.lru_cache(maxsize=1000)`
2540. `django/utils/translation/trans_real.py:439:14` · call · `npgettext` — `ngettext(*msgs_with_ctxt)`
2541. `django/utils/translation/trans_real.py:554:16` · call · `get_language_from_path` — `get_supported_language_variant(lang_code, strict=strict)`
2542. `django/utils/translation/trans_real.py:246:35` · call · `DjangoTranslation._add_fallback` — `DjangoTranslation( settings.LANGUAGE_CODE, domain=self.domain, localedirs=localedirs )`
2543. `django/utils/tree.py:48:15` · call · `Node.__copy__` — `self.create(connector=self.connector, negated=self.negated)`
2544. `django/utils/tree.py:55:15` · call · `Node.__deepcopy__` — `self.create(connector=self.connector, negated=self.negated)`
2545. `django/utils/version.py:91:15` · call · `get_git_changeset` — `subprocess.run( "git log --pretty=format:%ct --quiet -1 HEAD", capture_output=True, shell=True, cwd=repo_dir, text=True, )`
2546. `django/views/csrf.py:70:16` · call · `csrf_failure` — `t.render(request=request)`
2547. `django/views/debug.py:27:16` · call · `(module)` — `Engine( debug=True, libraries={"i18n": "django.templatetags.i18n"}, )`
2548. `django/views/debug.py:115:23` · call · `SafeExceptionReporterFilter` — `_lazy_re_compile( "API|AUTH|TOKEN|KEY|SECRET|PASS|SIGNATURE|HTTP_COOKIE", flags=re.I )`
2549. `django/views/debug.py:70:16` · call · `technical_500_response` — `HttpResponse(html, status=status_code)`
2550. `django/views/debug.py:73:16` · call · `technical_500_response` — `HttpResponse( text, status=status_code, content_type="text/plain; charset=utf-8" )`
2551. `django/views/debug.py:426:14` · call · `ExceptionReporter.get_traceback_html` — `self.html_template_path.open(encoding="utf-8")`
2552. `django/views/debug.py:433:14` · call · `ExceptionReporter.get_traceback_text` — `self.text_template_path.open(encoding="utf-8")`
2553. `django/views/decorators/cache.py:80:24` · call · `never_cache._view_wrapper` — `view_func(request, *args, **kwargs)`
2554. `django/views/decorators/cache.py:47:17` · call · `cache_control._cache_controller._view_wrapper` — `patch_cache_control(response, **kwargs)`
2555. `django/views/decorators/cache.py:54:28` · call · `cache_control._cache_controller._view_wrapper` — `viewfunc(request, *args, **kw)`
2556. `django/views/decorators/cache.py:55:17` · call · `cache_control._cache_controller._view_wrapper` — `patch_cache_control(response, **kwargs)`
2557. `django/views/decorators/cache.py:72:30` · call · `never_cache._view_wrapper` — `view_func(request, *args, **kwargs)`
2558. `django/views/decorators/cache.py:46:34` · call · `cache_control._cache_controller._view_wrapper` — `viewfunc(request, *args, **kw)`
2559. `django/views/decorators/clickjacking.py:28:24` · call · `xframe_options_deny._view_wrapper` — `view_func(*args, **kwargs)`
2560. `django/views/decorators/clickjacking.py:58:24` · call · `xframe_options_sameorigin._view_wrapper` — `view_func(*args, **kwargs)`
2561. `django/views/decorators/clickjacking.py:86:24` · call · `xframe_options_exempt._view_wrapper` — `view_func(*args, **kwargs)`
2562. `django/views/decorators/clickjacking.py:20:30` · call · `xframe_options_deny._view_wrapper` — `view_func(*args, **kwargs)`
2563. `django/views/decorators/clickjacking.py:50:30` · call · `xframe_options_sameorigin._view_wrapper` — `view_func(*args, **kwargs)`
2564. `django/views/decorators/clickjacking.py:79:30` · call · `xframe_options_exempt._view_wrapper` — `view_func(*args, **kwargs)`
2565. `django/views/decorators/common.py:23:20` · call · `no_append_slash._view_wrapper` — `view_func(request, *args, **kwargs)`
2566. `django/views/decorators/common.py:18:26` · call · `no_append_slash._view_wrapper` — `view_func(request, *args, **kwargs)`
2567. `django/views/decorators/csrf.py:65:20` · call · `csrf_exempt._view_wrapper` — `view_func(request, *args, **kwargs)`
2568. `django/views/decorators/csrf.py:60:26` · call · `csrf_exempt._view_wrapper` — `view_func(request, *args, **kwargs)`
2569. `django/views/decorators/debug.py:75:24` · call · `sensitive_variables.decorator.sensitive_variables_wrapper` — `func(*func_args, **func_kwargs)`
2570. `django/views/decorators/debug.py:143:24` · call · `sensitive_post_parameters.decorator.sensitive_post_parameters_wrapper` — `view(request, *args, **kwargs)`
2571. `django/views/decorators/debug.py:127:30` · call · `sensitive_post_parameters.decorator.sensitive_post_parameters_wrapper` — `view(request, *args, **kwargs)`
2572. `django/views/decorators/http.py:165:12` · call · `etag` — `condition(etag_func=etag_func)`
2573. `django/views/decorators/http.py:169:12` · call · `last_modified` — `condition(last_modified_func=last_modified_func)`
2574. `django/views/decorators/http.py:118:24` · call · `condition.decorator._pre_process_request` — `get_conditional_response( request, etag=res_etag, last_modified=res_last_modified, )`
2575. `django/views/decorators/http.py:64:24` · call · `require_http_methods.decorator.inner` — `func(request, *args, **kwargs)`
2576. `django/views/decorators/http.py:116:24` · call · `condition.decorator._pre_process_request` — `etag_func(request, *args, **kwargs)`
2577. `django/views/decorators/http.py:138:57` · call · `condition.decorator.inner` — `_pre_process_request( request, *args, **kwargs )`
2578. `django/views/decorators/http.py:150:57` · call · `condition.decorator.inner` — `_pre_process_request( request, *args, **kwargs )`
2579. `django/views/decorators/http.py:48:30` · call · `require_http_methods.decorator.inner` — `func(request, *args, **kwargs)`
2580. `django/views/decorators/http.py:111:26` · call · `condition.decorator._pre_process_request` — `last_modified_func(request, *args, **kwargs)`
2581. `django/views/decorators/http.py:154:32` · call · `condition.decorator.inner` — `func(request, *args, **kwargs)`
2582. `django/views/decorators/http.py:142:38` · call · `condition.decorator.inner` — `func(request, *args, **kwargs)`
2583. `django/views/decorators/vary.py:31:28` · call · `vary_on_headers.decorator._view_wrapper` — `func(request, *args, **kwargs)`
2584. `django/views/decorators/vary.py:24:34` · call · `vary_on_headers.decorator._view_wrapper` — `func(request, *args, **kwargs)`
2585. `django/views/defaults.py:112:16` · call · `bad_request` — `template.render(request=request)`
2586. `django/views/generic/base.py:144:16` · call · `View.dispatch` — `handler(request, *args, **kwargs)`
2587. `django/views/generic/base.py:228:19` · call · `TemplateView.get` — `self.get_context_data(**kwargs)`
2588. `django/views/generic/base.py:259:15` · call · `RedirectView.get` — `self.get_redirect_url(*args, **kwargs)`
2589. `django/views/generic/base.py:271:16` · call · `RedirectView.head` — `self.get(request, *args, **kwargs)`
2590. `django/views/generic/base.py:274:16` · call · `RedirectView.post` — `self.get(request, *args, **kwargs)`
2591. `django/views/generic/base.py:277:16` · call · `RedirectView.options` — `self.get(request, *args, **kwargs)`
2592. `django/views/generic/base.py:280:16` · call · `RedirectView.delete` — `self.get(request, *args, **kwargs)`
2593. `django/views/generic/base.py:283:16` · call · `RedirectView.put` — `self.get(request, *args, **kwargs)`
2594. `django/views/generic/base.py:286:16` · call · `RedirectView.patch` — `self.get(request, *args, **kwargs)`
2595. `django/views/generic/base.py:98:20` · call · `View.as_view.view` — `cls(**initkwargs)`
2596. `django/views/generic/base.py:99:13` · call · `View.as_view.view` — `self.setup(request, *args, **kwargs)`
2597. `django/views/generic/base.py:105:20` · call · `View.as_view.view` — `self.dispatch(request, *args, **kwargs)`
2598. `django/views/generic/base.py:249:19` · call · `RedirectView.get_redirect_url` — `reverse(self.pattern_name, args=args, kwargs=kwargs)`
2599. `django/views/generic/dates.py:49:16` · call · `YearMixin.get_next_year` — `_get_next_prev(self, date, is_previous=False, period="year")`
2600. `django/views/generic/dates.py:53:16` · call · `YearMixin.get_previous_year` — `_get_next_prev(self, date, is_previous=True, period="year")`
2601. `django/views/generic/dates.py:68:16` · call · `YearMixin._get_current_year` — `date.replace(month=1, day=1)`
2602. `django/views/generic/dates.py:99:16` · call · `MonthMixin.get_next_month` — `_get_next_prev(self, date, is_previous=False, period="month")`
2603. `django/views/generic/dates.py:103:16` · call · `MonthMixin.get_previous_month` — `_get_next_prev(self, date, is_previous=True, period="month")`
2604. `django/views/generic/dates.py:121:16` · call · `MonthMixin._get_current_month` — `date.replace(day=1)`
2605. `django/views/generic/dates.py:152:16` · call · `DayMixin.get_next_day` — `_get_next_prev(self, date, is_previous=False, period="day")`
2606. `django/views/generic/dates.py:156:16` · call · `DayMixin.get_previous_day` — `_get_next_prev(self, date, is_previous=True, period="day")`
2607. `django/views/generic/dates.py:199:16` · call · `WeekMixin.get_next_week` — `_get_next_prev(self, date, is_previous=False, period="week")`
2608. `django/views/generic/dates.py:203:16` · call · `WeekMixin.get_previous_week` — `_get_next_prev(self, date, is_previous=True, period="week")`
2609. `django/views/generic/dates.py:314:19` · call · `BaseDateListView.get` — `self.get_context_data( object_list=self.object_list, date_list=self.date_list, **extra_context )`
2610. `django/views/generic/dates.py:405:21` · call · `BaseArchiveIndexView.get_dated_items` — `self.get_date_list(qs, ordering="DESC")`
2611. `django/views/generic/dates.py:443:14` · call · `BaseYearArchiveView.get_dated_items` — `self.get_dated_queryset(**lookup_kwargs)`
2612. `django/views/generic/dates.py:501:14` · call · `BaseMonthArchiveView.get_dated_items` — `self.get_dated_queryset(**lookup_kwargs)`
2613. `django/views/generic/dates.py:564:14` · call · `BaseWeekArchiveView.get_dated_items` — `self.get_dated_queryset(**lookup_kwargs)`
2614. `django/views/generic/dates.py:613:14` · call · `BaseDayArchiveView._get_dated_items` — `self.get_dated_queryset(**lookup_kwargs)`
2615. `django/views/generic/dates.py:693:14` · call · `BaseDateDetailView.get_object` — `qs.filter(**lookup_kwargs)`
2616. `django/views/generic/dates.py:164:23` · call · `DayMixin._get_next_day` — `datetime.timedelta(days=1)`
2617. `django/views/generic/dates.py:292:55` · call · `DateMixin._make_single_date_lookup` — `datetime.timedelta(days=1)`
2618. `django/views/generic/dates.py:767:42` · call · `_get_next_prev` — `datetime.timedelta(days=1)`
2619. `django/views/generic/detail.py:113:19` · call · `BaseDetailView.get` — `self.get_context_data(object=self.object)`
2620. `django/views/generic/detail.py:37:24` · call · `SingleObjectMixin.get_object` — `queryset.filter(pk=pk)`
2621. `django/views/generic/edit.py:158:16` · call · `ProcessFormView.put` — `self.post(*args, **kwargs)`
2622. `django/views/generic/edit.py:232:16` · call · `DeletionMixin.post` — `self.delete(request, *args, **kwargs)`
2623. `django/views/generic/edit.py:67:40` · call · `FormMixin.form_invalid` — `self.get_context_data(form=form)`
2624. `django/views/generic/edit.py:108:20` · call · `ModelFormMixin.get_form_class` — `model_forms.modelform_factory(model, fields=self.fields)`
2625. `django/views/generic/list.py:91:16` · call · `MultipleObjectMixin.get_paginator` — `self.paginator_class( queryset, per_page, orphans=orphans, allow_empty_first_page=allow_empty_first_page, **kwargs, )`
2626. `django/views/generic/list.py:45:24` · call · `MultipleObjectMixin.get_queryset` — `queryset.order_by(*ordering)`
2627. `django/views/i18n.py:56:64` · call · `set_language` — `HttpResponse(status=204)`
2628. `django/views/i18n.py:122:28` · call · `JavaScriptCatalog.get` — `DjangoTranslation(locale, domain=domain, localedirs=paths)`
2629. `django/views/i18n.py:123:19` · call · `JavaScriptCatalog.get` — `self.get_context_data(**kwargs)`
2630. `django/views/i18n.py:64:13` · call · `set_language` — `response.set_cookie( settings.LANGUAGE_COOKIE_NAME, lang_code, max_age=settings.LANGUAGE_COOKIE_AGE, path=settings.LANGUAGE_COOKIE_PATH, domain=settings.LANGUAGE_COOKIE_DOMAIN, secure=settings.LANGUAGE_COOKIE_SECURE, httponly=settings.LANGUAGE_COOKIE_HTTPONLY, samesite=settings.LANGUAGE_COOKIE_SAMESITE, )`
2631. `django/views/static.py:81:17` · call · `directory_index` — `Engine(libraries={"i18n": "django.templatetags.i18n"})`
2632. `django/apps/registry.py:387:5` · signature · `Apps.lazy_model_operation` — `def lazy_model_operation(self, function, *model_keys)`
2633. `django/conf/urls/i18n.py:8:1` · signature · `i18n_patterns` — `def i18n_patterns(*urls, prefix_default_language=True)`
2634. `django/contrib/admin/checks.py:47:1` · signature · `check_admin_app` — `def check_admin_app(app_configs, **kwargs)`
2635. `django/contrib/admin/checks.py:56:1` · signature · `check_dependencies` — `def check_dependencies(**kwargs)`
2636. `django/contrib/admin/checks.py:178:5` · signature · `BaseModelAdminChecks.check` — `def check(self, admin_obj, **kwargs)`
2637. `django/contrib/admin/checks.py:804:5` · signature · `ModelAdminChecks.check` — `def check(self, admin_obj, **kwargs)`
2638. `django/contrib/admin/checks.py:1241:5` · signature · `InlineModelAdminChecks.check` — `def check(self, inline_obj, **kwargs)`
2639. `django/contrib/admin/decorators.py:1:1` · signature · `action` — `def action(function=None, *, permissions=None, description=None)`
2640. `django/contrib/admin/decorators.py:34:1` · signature · `display` — `def display(function=None, *, boolean=None, ordering=None, description=None, empty_value=None)`
2641. `django/contrib/admin/decorators.py:80:1` · signature · `register` — `def register(*models, site=None)`
2642. `django/contrib/admin/helpers.py:544:5` · signature · `InlineFieldset.__init__` — `def __init__(self, formset, *args, **kwargs)`
2643. `django/contrib/admin/models.py:54:5` · signature · `LogEntryManager.log_actions` — `def log_actions(self, user_id, queryset, action_flag, change_message='', *, single_object=False)`
2644. `django/contrib/admin/options.py:151:5` · signature · `BaseModelAdmin.check` — `def check(self, **kwargs)`
2645. `django/contrib/admin/options.py:162:5` · signature · `BaseModelAdmin.formfield_for_dbfield` — `def formfield_for_dbfield(self, db_field, request, **kwargs)`
2646. `django/contrib/admin/options.py:234:5` · signature · `BaseModelAdmin.formfield_for_choice_field` — `def formfield_for_choice_field(self, db_field, request, **kwargs)`
2647. `django/contrib/admin/options.py:271:5` · signature · `BaseModelAdmin.formfield_for_foreignkey` — `def formfield_for_foreignkey(self, db_field, request, **kwargs)`
2648. `django/contrib/admin/options.py:303:5` · signature · `BaseModelAdmin.formfield_for_manytomany` — `def formfield_for_manytomany(self, db_field, request, **kwargs)`
2649. `django/contrib/admin/options.py:792:5` · signature · `ModelAdmin.get_form` — `def get_form(self, request, obj=None, change=False, **kwargs)`
2650. `django/contrib/admin/options.py:848:5` · signature · `ModelAdmin.get_changelist` — `def get_changelist(self, request, **kwargs)`
2651. `django/contrib/admin/options.py:902:5` · signature · `ModelAdmin.get_changelist_form` — `def get_changelist_form(self, request, **kwargs)`
2652. `django/contrib/admin/options.py:917:5` · signature · `ModelAdmin.get_changelist_formset` — `def get_changelist_formset(self, request, **kwargs)`
2653. `django/contrib/admin/options.py:2434:5` · signature · `InlineModelAdmin.get_extra` — `def get_extra(self, request, obj=None, **kwargs)`
2654. `django/contrib/admin/options.py:2438:5` · signature · `InlineModelAdmin.get_min_num` — `def get_min_num(self, request, obj=None, **kwargs)`
2655. `django/contrib/admin/options.py:2442:5` · signature · `InlineModelAdmin.get_max_num` — `def get_max_num(self, request, obj=None, **kwargs)`
2656. `django/contrib/admin/options.py:2446:5` · signature · `InlineModelAdmin.get_formset` — `def get_formset(self, request, obj=None, **kwargs)`
2657. `django/contrib/admin/options.py:719:13` · signature · `ModelAdmin.get_urls.wrap.wrapper` — `def wrapper(*args, **kwargs)`
2658. `django/contrib/admin/sites.py:93:5` · signature · `AdminSite.register` — `def register(self, model_or_iterable, admin_class=None, **options)`
2659. `django/contrib/admin/sites.py:233:9` · signature · `AdminSite.admin_view.inner` — `def inner(request, *args, **kwargs)`
2660. `django/contrib/admin/sites.py:264:13` · signature · `AdminSite.get_urls.wrap.wrapper` — `def wrapper(*args, **kwargs)`
2661. `django/contrib/admin/templatetags/admin_list.py:319:5` · signature · `ResultList.__init__` — `def __init__(self, form, *items)`
2662. `django/contrib/admin/utils.py:184:5` · signature · `NestedObjects.__init__` — `def __init__(self, *args, **kwargs)`
2663. `django/contrib/admin/utils.py:193:5` · signature · `NestedObjects.collect` — `def collect(self, objs, source=None, source_attr=None, **kwargs)`
2664. `django/contrib/admin/utils.py:242:5` · signature · `NestedObjects.can_fast_delete` — `def can_fast_delete(self, *args, **kwargs)`
2665. `django/contrib/admin/views/autocomplete.py:14:5` · signature · `AutocompleteJsonView.get` — `def get(self, request, *args, **kwargs)`
2666. `django/contrib/admin/views/autocomplete.py:52:5` · signature · `AutocompleteJsonView.get_paginator` — `def get_paginator(self, *args, **kwargs)`
2667. `django/contrib/admin/views/main.py:60:5` · signature · `ChangeListSearchForm.__init__` — `def __init__(self, *args, **kwargs)`
2668. `django/contrib/admin/widgets.py:308:5` · signature · `RelatedFieldWidgetWrapper.get_related_url` — `def get_related_url(self, info, action, *args)`
2669. `django/contrib/admindocs/views.py:50:5` · signature · `BaseAdminDocsView.dispatch` — `def dispatch(self, request, *args, **kwargs)`
2670. `django/contrib/admindocs/views.py:57:5` · signature · `BaseAdminDocsView.get_context_data` — `def get_context_data(self, **kwargs)`
2671. `django/contrib/admindocs/views.py:73:5` · signature · `TemplateTagIndexView.get_context_data` — `def get_context_data(self, **kwargs)`
2672. `django/contrib/admindocs/views.py:110:5` · signature · `TemplateFilterIndexView.get_context_data` — `def get_context_data(self, **kwargs)`
2673. `django/contrib/admindocs/views.py:149:5` · signature · `ViewIndexView.get_context_data` — `def get_context_data(self, **kwargs)`
2674. `django/contrib/admindocs/views.py:189:5` · signature · `ViewDetailView.get_context_data` — `def get_context_data(self, **kwargs)`
2675. `django/contrib/admindocs/views.py:222:5` · signature · `ModelIndexView.get_context_data` — `def get_context_data(self, **kwargs)`
2676. `django/contrib/admindocs/views.py:234:5` · signature · `ModelDetailView.get_context_data` — `def get_context_data(self, **kwargs)`
2677. `django/contrib/admindocs/views.py:418:5` · signature · `TemplateDetailView.get_context_data` — `def get_context_data(self, **kwargs)`
2678. `django/contrib/auth/__init__.py:43:1` · signature · `_get_compatible_backends` — `def _get_compatible_backends(request, **credentials)`
2679. `django/contrib/auth/__init__.py:108:1` · signature · `authenticate` — `def authenticate(request=None, **credentials)`
2680. `django/contrib/auth/admin.py:34:5` · signature · `GroupAdmin.formfield_for_manytomany` — `def formfield_for_manytomany(self, db_field, request=None, **kwargs)`
2681. `django/contrib/auth/admin.py:90:5` · signature · `UserAdmin.get_form` — `def get_form(self, request, obj=None, **kwargs)`
2682. `django/contrib/auth/backends.py:11:5` · signature · `BaseBackend.authenticate` — `def authenticate(self, request, **kwargs)`
2683. `django/contrib/auth/backends.py:59:5` · signature · `ModelBackend.authenticate` — `def authenticate(self, request, username=None, password=None, **kwargs)`
2684. `django/contrib/auth/base_user.py:64:5` · signature · `AbstractBaseUser.save` — `def save(self, *args, **kwargs)`
2685. `django/contrib/auth/checks.py:28:1` · signature · `check_user_model` — `def check_user_model(app_configs=None, **kwargs)`
2686. `django/contrib/auth/checks.py:124:1` · signature · `check_models_permissions` — `def check_models_permissions(app_configs=None, **kwargs)`
2687. `django/contrib/auth/checks.py:240:1` · signature · `check_middleware` — `def check_middleware(app_configs, **kwargs)`
2688. `django/contrib/auth/decorators.py:52:13` · signature · `user_passes_test.decorator._view_wrapper` — `def _view_wrapper(request, *args, **kwargs)`
2689. `django/contrib/auth/forms.py:73:5` · signature · `ReadOnlyPasswordHashField.__init__` — `def __init__(self, *args, **kwargs)`
2690. `django/contrib/auth/forms.py:216:5` · signature · `SetUnusablePasswordMixin.validate_password_for_user` — `def validate_password_for_user(self, user, **kwargs)`
2691. `django/contrib/auth/forms.py:220:5` · signature · `SetUnusablePasswordMixin.set_password_and_save` — `def set_password_and_save(self, user, commit=True, **kwargs)`
2692. `django/contrib/auth/forms.py:246:5` · signature · `BaseUserCreationForm.__init__` — `def __init__(self, *args, **kwargs)`
2693. `django/contrib/auth/forms.py:306:5` · signature · `UserChangeForm.__init__` — `def __init__(self, *args, **kwargs)`
2694. `django/contrib/auth/forms.py:343:5` · signature · `AuthenticationForm.__init__` — `def __init__(self, request=None, *args, **kwargs)`
2695. `django/contrib/auth/forms.py:518:5` · signature · `SetPasswordForm.__init__` — `def __init__(self, user, *args, **kwargs)`
2696. `django/contrib/auth/forms.py:579:5` · signature · `AdminPasswordChangeForm.__init__` — `def __init__(self, user, *args, **kwargs)`
2697. `django/contrib/auth/forms.py:613:5` · signature · `AdminUserCreationForm.__init__` — `def __init__(self, *args, **kwargs)`
2698. `django/contrib/auth/hashers.py:136:1` · signature · `reset_hashers` — `def reset_hashers(*, setting, **kwargs)`
2699. `django/contrib/auth/management/commands/changepassword.py:39:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
2700. `django/contrib/auth/management/commands/createsuperuser.py:31:5` · signature · `Command.__init__` — `def __init__(self, *args, **kwargs)`
2701. `django/contrib/auth/management/commands/createsuperuser.py:88:5` · signature · `Command.execute` — `def execute(self, *args, **options)`
2702. `django/contrib/auth/management/commands/createsuperuser.py:92:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
2703. `django/contrib/auth/mixins.py:70:5` · signature · `LoginRequiredMixin.dispatch` — `def dispatch(self, request, *args, **kwargs)`
2704. `django/contrib/auth/mixins.py:106:5` · signature · `PermissionRequiredMixin.dispatch` — `def dispatch(self, request, *args, **kwargs)`
2705. `django/contrib/auth/mixins.py:131:5` · signature · `UserPassesTestMixin.dispatch` — `def dispatch(self, request, *args, **kwargs)`
2706. `django/contrib/auth/models.py:18:1` · signature · `update_last_login` — `def update_last_login(sender, user, **kwargs)`
2707. `django/contrib/auth/models.py:143:5` · signature · `UserManager._create_user_object` — `def _create_user_object(self, username, email, password, **extra_fields)`
2708. `django/contrib/auth/models.py:158:5` · signature · `UserManager._create_user` — `def _create_user(self, username, email, password, **extra_fields)`
2709. `django/contrib/auth/models.py:172:5` · signature · `UserManager.create_user` — `def create_user(self, username, email=None, password=None, **extra_fields)`
2710. `django/contrib/auth/models.py:186:5` · signature · `UserManager.create_superuser` — `def create_superuser(self, username, email=None, password=None, **extra_fields)`
2711. `django/contrib/auth/models.py:512:5` · signature · `AbstractUser.email_user` — `def email_user(self, subject, message, from_email=None, **kwargs)`
2712. `django/contrib/auth/views.py:80:5` · signature · `LoginView.dispatch` — `def dispatch(self, request, *args, **kwargs)`
2713. `django/contrib/auth/views.py:111:5` · signature · `LoginView.get_context_data` — `def get_context_data(self, **kwargs)`
2714. `django/contrib/auth/views.py:136:5` · signature · `LogoutView.dispatch` — `def dispatch(self, request, *args, **kwargs)`
2715. `django/contrib/auth/views.py:139:5` · signature · `LogoutView.post` — `def post(self, request, *args, **kwargs)`
2716. `django/contrib/auth/views.py:157:5` · signature · `LogoutView.get_context_data` — `def get_context_data(self, **kwargs)`
2717. `django/contrib/auth/views.py:206:5` · signature · `PasswordContextMixin.get_context_data` — `def get_context_data(self, **kwargs)`
2718. `django/contrib/auth/views.py:228:5` · signature · `PasswordResetView.dispatch` — `def dispatch(self, *args, **kwargs)`
2719. `django/contrib/auth/views.py:268:5` · signature · `PasswordResetConfirmView.dispatch` — `def dispatch(self, *args, **kwargs)`
2720. `django/contrib/auth/views.py:328:5` · signature · `PasswordResetConfirmView.get_context_data` — `def get_context_data(self, **kwargs)`
2721. `django/contrib/auth/views.py:348:5` · signature · `PasswordResetCompleteView.get_context_data` — `def get_context_data(self, **kwargs)`
2722. `django/contrib/auth/views.py:363:5` · signature · `PasswordChangeView.dispatch` — `def dispatch(self, *args, **kwargs)`
2723. `django/contrib/auth/views.py:384:5` · signature · `PasswordChangeDoneView.dispatch` — `def dispatch(self, *args, **kwargs)`
2724. `django/contrib/contenttypes/admin.py:98:5` · signature · `GenericInlineModelAdmin.get_formset` — `def get_formset(self, request, obj=None, **kwargs)`
2725. `django/contrib/contenttypes/checks.py:7:1` · signature · `check_generic_foreign_keys` — `def check_generic_foreign_keys(app_configs=None, **kwargs)`
2726. `django/contrib/contenttypes/checks.py:28:1` · signature · `check_model_name_lengths` — `def check_model_name_lengths(app_configs=None, **kwargs)`
2727. `django/contrib/contenttypes/fields.py:51:5` · signature · `GenericForeignKey.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
2728. `django/contrib/contenttypes/fields.py:74:5` · signature · `GenericForeignKey.check` — `def check(self, **kwargs)`
2729. `django/contrib/contenttypes/fields.py:323:5` · signature · `GenericRelation.__init__` — `def __init__(self, to, object_id_field='object_id', content_type_field='content_type', for_concrete_model=True, related_query_name=None, limit_choices_to=None, **kwargs)`
2730. `django/contrib/contenttypes/fields.py:359:5` · signature · `GenericRelation.check` — `def check(self, **kwargs)`
2731. `django/contrib/contenttypes/fields.py:499:5` · signature · `GenericRelation.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
2732. `django/contrib/contenttypes/fields.py:613:9` · signature · `create_generic_related_manager.GenericRelatedObjectManager.__call__` — `def __call__(self, *, manager)`
2733. `django/contrib/contenttypes/fields.py:693:9` · signature · `create_generic_related_manager.GenericRelatedObjectManager.add` — `def add(self, *objs, bulk=True)`
2734. `django/contrib/contenttypes/fields.py:736:9` · signature · `create_generic_related_manager.GenericRelatedObjectManager.remove` — `def remove(self, *objs, bulk=True)`
2735. `django/contrib/contenttypes/fields.py:748:9` · signature · `create_generic_related_manager.GenericRelatedObjectManager.clear` — `def clear(self, *, bulk=True)`
2736. `django/contrib/contenttypes/fields.py:773:9` · signature · `create_generic_related_manager.GenericRelatedObjectManager.set` — `def set(self, objs, *, bulk=True, clear=False)`
2737. `django/contrib/contenttypes/fields.py:802:9` · signature · `create_generic_related_manager.GenericRelatedObjectManager.create` — `def create(self, **kwargs)`
2738. `django/contrib/contenttypes/fields.py:816:9` · signature · `create_generic_related_manager.GenericRelatedObjectManager.get_or_create` — `def get_or_create(self, **kwargs)`
2739. `django/contrib/contenttypes/fields.py:829:9` · signature · `create_generic_related_manager.GenericRelatedObjectManager.update_or_create` — `def update_or_create(self, **kwargs)`
2740. `django/contrib/contenttypes/forms.py:12:5` · signature · `BaseGenericInlineFormSet.__init__` — `def __init__(self, data=None, files=None, instance=None, save_as_new=False, prefix=None, queryset=None, **kwargs)`
2741. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:37:5` · signature · `Command.handle` — `def handle(self, **options)`
2742. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:109:5` · signature · `NoFastDeleteCollector.can_fast_delete` — `def can_fast_delete(self, *args, **kwargs)`
2743. `django/contrib/contenttypes/models.py:12:5` · signature · `ContentTypeManager.__init__` — `def __init__(self, *args, **kwargs)`
2744. `django/contrib/contenttypes/models.py:63:5` · signature · `ContentTypeManager.get_for_models` — `def get_for_models(self, *models, for_concrete_models=True)`
2745. `django/contrib/contenttypes/models.py:172:5` · signature · `ContentType.get_object_for_this_type` — `def get_object_for_this_type(self, using=None, **kwargs)`
2746. `django/contrib/contenttypes/models.py:181:5` · signature · `ContentType.get_all_objects_for_this_type` — `def get_all_objects_for_this_type(self, **kwargs)`
2747. `django/contrib/flatpages/forms.py:30:5` · signature · `FlatpageForm.__init__` — `def __init__(self, *args, **kwargs)`
2748. `django/contrib/gis/admin/options.py:10:5` · signature · `GeoModelAdminMixin.formfield_for_dbfield` — `def formfield_for_dbfield(self, db_field, request, **kwargs)`
2749. `django/contrib/gis/db/backends/oracle/schema.py:31:5` · signature · `OracleGISSchemaEditor.__init__` — `def __init__(self, *args, **kwargs)`
2750. `django/contrib/gis/db/backends/postgis/base.py:103:5` · signature · `DatabaseWrapper.__init__` — `def __init__(self, *args, **kwargs)`
2751. `django/contrib/gis/db/backends/postgis/operations.py:28:5` · signature · `PostGISOperator.__init__` — `def __init__(self, geography=False, raster=False, **kwargs)`
2752. `django/contrib/gis/db/backends/postgis/operations.py:40:5` · signature · `PostGISOperator.as_sql` — `def as_sql(self, connection, lookup, template_params, *args)`
2753. `django/contrib/gis/db/backends/postgis/operations.py:401:5` · signature · `PostGISOperations.distance_expr_for_lookup` — `def distance_expr_for_lookup(self, lhs, rhs, **kwargs)`
2754. `django/contrib/gis/db/backends/postgis/schema.py:26:5` · signature · `PostGISSchemaEditor._create_index_sql` — `def _create_index_sql(self, model, *, fields=None, **kwargs)`
2755. `django/contrib/gis/db/backends/postgis/schema.py:98:5` · signature · `PostGISSchemaEditor._create_spatial_index_sql` — `def _create_spatial_index_sql(self, model, field, **kwargs)`
2756. `django/contrib/gis/db/backends/spatialite/base.py:22:5` · signature · `DatabaseWrapper.__init__` — `def __init__(self, *args, **kwargs)`
2757. `django/contrib/gis/db/backends/spatialite/schema.py:32:5` · signature · `SpatialiteSchemaEditor.__init__` — `def __init__(self, *args, **kwargs)`
2758. `django/contrib/gis/db/backends/spatialite/schema.py:91:5` · signature · `SpatialiteSchemaEditor.delete_model` — `def delete_model(self, model, **kwargs)`
2759. `django/contrib/gis/db/models/aggregates.py:21:5` · signature · `GeoAggregate.as_sql` — `def as_sql(self, compiler, connection, function=None, **extra_context)`
2760. `django/contrib/gis/db/models/aggregates.py:32:5` · signature · `GeoAggregate.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
2761. `django/contrib/gis/db/models/aggregates.py:70:5` · signature · `Extent.__init__` — `def __init__(self, expression, **extra)`
2762. `django/contrib/gis/db/models/aggregates.py:81:5` · signature · `Extent3D.__init__` — `def __init__(self, expression, **extra)`
2763. `django/contrib/gis/db/models/fields.py:82:5` · signature · `BaseSpatialField.__init__` — `def __init__(self, verbose_name=None, srid=4326, spatial_index=True, **kwargs)`
2764. `django/contrib/gis/db/models/fields.py:158:5` · signature · `BaseSpatialField.get_db_prep_value` — `def get_db_prep_value(self, value, connection, *args, **kwargs)`
2765. `django/contrib/gis/db/models/fields.py:291:5` · signature · `GeometryField.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
2766. `django/contrib/gis/db/models/fields.py:301:5` · signature · `GeometryField.formfield` — `def formfield(self, **kwargs)`
2767. `django/contrib/gis/db/models/fields.py:414:5` · signature · `RasterField.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
2768. `django/contrib/gis/db/models/functions.py:28:5` · signature · `GeoFuncMixin.__init__` — `def __init__(self, *expressions, **extra)`
2769. `django/contrib/gis/db/models/functions.py:65:5` · signature · `GeoFuncMixin.as_sql` — `def as_sql(self, compiler, connection, function=None, **extra_context)`
2770. `django/contrib/gis/db/models/functions.py:70:5` · signature · `GeoFuncMixin.resolve_expression` — `def resolve_expression(self, *args, **kwargs)`
2771. `django/contrib/gis/db/models/functions.py:126:5` · signature · `SQLiteDecimalToFloatMixin.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
2772. `django/contrib/gis/db/models/functions.py:144:5` · signature · `OracleToleranceMixin.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
2773. `django/contrib/gis/db/models/functions.py:164:5` · signature · `Area.as_sql` — `def as_sql(self, compiler, connection, **extra_context)`
2774. `django/contrib/gis/db/models/functions.py:173:5` · signature · `Area.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
2775. `django/contrib/gis/db/models/functions.py:189:5` · signature · `AsGeoJSON.__init__` — `def __init__(self, expression, bbox=False, crs=False, precision=8, **extra)`
2776. `django/contrib/gis/db/models/functions.py:203:5` · signature · `AsGeoJSON.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
2777. `django/contrib/gis/db/models/functions.py:214:5` · signature · `AsGML.__init__` — `def __init__(self, expression, version=2, precision=8, **extra)`
2778. `django/contrib/gis/db/models/functions.py:220:5` · signature · `AsGML.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
2779. `django/contrib/gis/db/models/functions.py:236:5` · signature · `AsKML.__init__` — `def __init__(self, expression, precision=8, **extra)`
2780. `django/contrib/gis/db/models/functions.py:246:5` · signature · `AsSVG.__init__` — `def __init__(self, expression, relative=False, precision=8, **extra)`
2781. `django/contrib/gis/db/models/functions.py:269:5` · signature · `BoundingCircle.__init__` — `def __init__(self, expression, num_seg=48, **extra)`
2782. `django/contrib/gis/db/models/functions.py:272:5` · signature · `BoundingCircle.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
2783. `django/contrib/gis/db/models/functions.py:279:5` · signature · `BoundingCircle.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
2784. `django/contrib/gis/db/models/functions.py:314:5` · signature · `Distance.__init__` — `def __init__(self, expr1, expr2, spheroid=None, **extra)`
2785. `django/contrib/gis/db/models/functions.py:320:5` · signature · `Distance.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
2786. `django/contrib/gis/db/models/functions.py:351:5` · signature · `Distance.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
2787. `django/contrib/gis/db/models/functions.py:373:5` · signature · `FromWKB.__init__` — `def __init__(self, expression, srid=0, **extra)`
2788. `django/contrib/gis/db/models/functions.py:382:5` · signature · `FromWKB.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
2789. `django/contrib/gis/db/models/functions.py:397:5` · signature · `GeoHash.__init__` — `def __init__(self, expression, precision=None, **extra)`
2790. `django/contrib/gis/db/models/functions.py:403:5` · signature · `GeoHash.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
2791. `django/contrib/gis/db/models/functions.py:435:5` · signature · `IsValid.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
2792. `django/contrib/gis/db/models/functions.py:441:5` · signature · `Length.__init__` — `def __init__(self, expr1, spheroid=True, **extra)`
2793. `django/contrib/gis/db/models/functions.py:445:5` · signature · `Length.as_sql` — `def as_sql(self, compiler, connection, **extra_context)`
2794. `django/contrib/gis/db/models/functions.py:455:5` · signature · `Length.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
2795. `django/contrib/gis/db/models/functions.py:472:5` · signature · `Length.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
2796. `django/contrib/gis/db/models/functions.py:507:5` · signature · `Perimeter.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
2797. `django/contrib/gis/db/models/functions.py:518:5` · signature · `Perimeter.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
2798. `django/contrib/gis/db/models/functions.py:545:5` · signature · `SnapToGrid.__init__` — `def __init__(self, expression, *args, **extra)`
2799. `django/contrib/gis/db/models/functions.py:569:5` · signature · `Transform.__init__` — `def __init__(self, expression, srid, **extra)`
2800. `django/contrib/gis/db/models/functions.py:580:5` · signature · `Translate.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
2801. `django/contrib/gis/forms/fields.py:30:5` · signature · `GeometryField.__init__` — `def __init__(self, *, srid=None, geom_type=None, **kwargs)`
2802. `django/contrib/gis/gdal/envelope.py:40:5` · signature · `Envelope.__init__` — `def __init__(self, *args)`
2803. `django/contrib/gis/gdal/envelope.py:107:5` · signature · `Envelope.expand_to_include` — `def expand_to_include(self, *args)`
2804. `django/contrib/gis/geoip2.py:146:5` · signature · `GeoIP2._query` — `def _query(self, query, *, require_city=False)`
2805. `django/contrib/gis/geos/collections.py:17:5` · signature · `GeometryCollection.__init__` — `def __init__(self, *args, **kwargs)`
2806. `django/contrib/gis/geos/factory.py:31:1` · signature · `fromstr` — `def fromstr(string, **kwargs)`
2807. `django/contrib/gis/geos/libgeos.py:144:5` · signature · `GEOSFuncFactory.__init__` — `def __init__(self, func_name, *, restype=None, errcheck=None, argtypes=None)`
2808. `django/contrib/gis/geos/libgeos.py:153:5` · signature · `GEOSFuncFactory.__call__` — `def __call__(self, *args)`
2809. `django/contrib/gis/geos/linestring.py:14:5` · signature · `LineString.__init__` — `def __init__(self, *args, **kwargs)`
2810. `django/contrib/gis/geos/mutable_list.py:63:5` · signature · `ListMixin.__init__` — `def __init__(self, *args, **kwargs)`
2811. `django/contrib/gis/geos/polygon.py:10:5` · signature · `Polygon.__init__` — `def __init__(self, *args, **kwargs)`
2812. `django/contrib/gis/geos/prototypes/coordseq.py:37:5` · signature · `CsOperation.__init__` — `def __init__(self, *args, ordinate=False, get=False, **kwargs)`
2813. `django/contrib/gis/geos/prototypes/threadsafe.py:42:5` · signature · `GEOSFunc.__call__` — `def __call__(self, *args)`
2814. `django/contrib/gis/management/commands/ogrinspect.py:111:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
2815. `django/contrib/gis/measure.py:59:5` · signature · `MeasureBase.__init__` — `def __init__(self, default_unit=None, **kwargs)`
2816. `django/contrib/gis/serializers/geojson.py:76:5` · signature · `Deserializer.__init__` — `def __init__(self, *args, **kwargs)`
2817. `django/contrib/gis/shortcuts.py:24:1` · signature · `render_to_kml` — `def render_to_kml(*args, **kwargs)`
2818. `django/contrib/gis/shortcuts.py:32:1` · signature · `render_to_kmz` — `def render_to_kmz(*args, **kwargs)`
2819. `django/contrib/gis/utils/ogrinspect.py:59:1` · signature · `ogrinspect` — `def ogrinspect(*args, **kwargs)`
2820. `django/contrib/messages/apps.py:9:1` · signature · `update_level_tags` — `def update_level_tags(setting, **kwargs)`
2821. `django/contrib/messages/storage/base.py:57:5` · signature · `BaseStorage.__init__` — `def __init__(self, request, *args, **kwargs)`
2822. `django/contrib/messages/storage/base.py:91:5` · signature · `BaseStorage._get` — `def _get(self, *args, **kwargs)`
2823. `django/contrib/messages/storage/base.py:108:5` · signature · `BaseStorage._store` — `def _store(self, messages, response, *args, **kwargs)`
2824. `django/contrib/messages/storage/cookie.py:45:5` · signature · `MessageDecoder.decode` — `def decode(self, s, **kwargs)`
2825. `django/contrib/messages/storage/cookie.py:90:5` · signature · `CookieStorage.__init__` — `def __init__(self, *args, **kwargs)`
2826. `django/contrib/messages/storage/cookie.py:94:5` · signature · `CookieStorage._get` — `def _get(self, *args, **kwargs)`
2827. `django/contrib/messages/storage/cookie.py:130:5` · signature · `CookieStorage._store` — `def _store(self, messages, response, remove_oldest=True, *args, **kwargs)`
2828. `django/contrib/messages/storage/fallback.py:14:5` · signature · `FallbackStorage.__init__` — `def __init__(self, *args, **kwargs)`
2829. `django/contrib/messages/storage/fallback.py:21:5` · signature · `FallbackStorage._get` — `def _get(self, *args, **kwargs)`
2830. `django/contrib/messages/storage/fallback.py:40:5` · signature · `FallbackStorage._store` — `def _store(self, messages, response, *args, **kwargs)`
2831. `django/contrib/messages/storage/session.py:15:5` · signature · `SessionStorage.__init__` — `def __init__(self, request, *args, **kwargs)`
2832. `django/contrib/messages/storage/session.py:24:5` · signature · `SessionStorage._get` — `def _get(self, *args, **kwargs)`
2833. `django/contrib/messages/storage/session.py:35:5` · signature · `SessionStorage._store` — `def _store(self, messages, response, *args, **kwargs)`
2834. `django/contrib/messages/test.py:8:5` · signature · `MessagesTestMixin.assertMessages` — `def assertMessages(self, response, expected_messages, *, ordered=True)`
2835. `django/contrib/postgres/aggregates/general.py:63:5` · signature · `StringAgg.__init__` — `def __init__(self, expression, delimiter, **extra)`
2836. `django/contrib/postgres/apps.py:24:1` · signature · `uninstall_if_needed` — `def uninstall_if_needed(setting, value, enter, **kwargs)`
2837. `django/contrib/postgres/constraints.py:25:5` · signature · `ExclusionConstraint.__init__` — `def __init__(self, *, name, expressions, index_type=None, condition=None, deferrable=None, include=None, violation_error_code=None, violation_error_message=None)`
2838. `django/contrib/postgres/expressions.py:9:5` · signature · `ArraySubquery.__init__` — `def __init__(self, queryset, **kwargs)`
2839. `django/contrib/postgres/fields/array.py:26:5` · signature · `ArrayField.__init__` — `def __init__(self, base_field, size=None, **kwargs)`
2840. `django/contrib/postgres/fields/array.py:59:5` · signature · `ArrayField.check` — `def check(self, **kwargs)`
2841. `django/contrib/postgres/fields/array.py:226:5` · signature · `ArrayField.formfield` — `def formfield(self, **kwargs)`
2842. `django/contrib/postgres/fields/array.py:326:5` · signature · `IndexTransform.__init__` — `def __init__(self, index, base_field, *args, **kwargs)`
2843. `django/contrib/postgres/fields/array.py:347:5` · signature · `IndexTransformFactory.__call__` — `def __call__(self, *args, **kwargs)`
2844. `django/contrib/postgres/fields/array.py:352:5` · signature · `SliceTransform.__init__` — `def __init__(self, start, end, *args, **kwargs)`
2845. `django/contrib/postgres/fields/array.py:371:5` · signature · `SliceTransformFactory.__call__` — `def __call__(self, *args, **kwargs)`
2846. `django/contrib/postgres/fields/hstore.py:48:5` · signature · `HStoreField.formfield` — `def formfield(self, **kwargs)`
2847. `django/contrib/postgres/fields/hstore.py:84:5` · signature · `KeyTransform.__init__` — `def __init__(self, key_name, *args, **kwargs)`
2848. `django/contrib/postgres/fields/hstore.py:97:5` · signature · `KeyTransformFactory.__call__` — `def __call__(self, *args, **kwargs)`
2849. `django/contrib/postgres/fields/ranges.py:57:5` · signature · `RangeField.__init__` — `def __init__(self, *args, **kwargs)`
2850. `django/contrib/postgres/fields/ranges.py:131:5` · signature · `RangeField.formfield` — `def formfield(self, **kwargs)`
2851. `django/contrib/postgres/fields/ranges.py:156:5` · signature · `ContinuousRangeField.formfield` — `def formfield(self, **kwargs)`
2852. `django/contrib/postgres/forms/array.py:20:5` · signature · `SimpleArrayField.__init__` — `def __init__(self, base_field, *, delimiter=',', max_length=None, min_length=None, **kwargs)`
2853. `django/contrib/postgres/forms/array.py:119:5` · signature · `SplitArrayWidget.__init__` — `def __init__(self, widget, size, **kwargs)`
2854. `django/contrib/postgres/forms/array.py:188:5` · signature · `SplitArrayField.__init__` — `def __init__(self, base_field, size, *, remove_trailing_nulls=False, **kwargs)`
2855. `django/contrib/postgres/forms/ranges.py:49:5` · signature · `BaseRangeField.__init__` — `def __init__(self, **kwargs)`
2856. `django/contrib/postgres/indexes.py:24:5` · signature · `PostgresIndex.create_sql` — `def create_sql(self, model, schema_editor, using='', **kwargs)`
2857. `django/contrib/postgres/indexes.py:88:5` · signature · `BrinIndex.__init__` — `def __init__(self, *expressions, autosummarize=None, pages_per_range=None, **kwargs)`
2858. `django/contrib/postgres/indexes.py:119:5` · signature · `BTreeIndex.__init__` — `def __init__(self, *expressions, fillfactor=None, deduplicate_items=None, **kwargs)`
2859. `django/contrib/postgres/indexes.py:146:5` · signature · `GinIndex.__init__` — `def __init__(self, *expressions, fastupdate=None, gin_pending_list_limit=None, **kwargs)`
2860. `django/contrib/postgres/indexes.py:175:5` · signature · `GistIndex.__init__` — `def __init__(self, *expressions, buffering=None, fillfactor=None, **kwargs)`
2861. `django/contrib/postgres/indexes.py:200:5` · signature · `HashIndex.__init__` — `def __init__(self, *expressions, fillfactor=None, **kwargs)`
2862. `django/contrib/postgres/indexes.py:220:5` · signature · `SpGistIndex.__init__` — `def __init__(self, *expressions, fillfactor=None, **kwargs)`
2863. `django/contrib/postgres/operations.py:173:5` · signature · `CollationOperation.__init__` — `def __init__(self, name, locale, *, provider='libc', deterministic=True)`
2864. `django/contrib/postgres/search.py:95:5` · signature · `SearchVector.__init__` — `def __init__(self, *expressions, config=None, weight=None)`
2865. `django/contrib/postgres/search.py:197:5` · signature · `SearchQuery.__init__` — `def __init__(self, value, output_field=None, *, config=None, invert=False, search_type='plain')`
2866. `django/contrib/postgres/search.py:281:5` · signature · `SearchHeadline.__init__` — `def __init__(self, expression, query, *, config=None, start_sel=None, stop_sel=None, max_words=None, min_words=None, short_word=None, highlight_all=None, max_fragments=None, fragment_delimiter=None)`
2867. `django/contrib/postgres/search.py:344:5` · signature · `TrigramBase.__init__` — `def __init__(self, expression, string, **extra)`
2868. `django/contrib/postgres/search.py:353:5` · signature · `TrigramWordBase.__init__` — `def __init__(self, string, expression, **extra)`
2869. `django/contrib/postgres/signals.py:36:5` · signature · `register_type_handlers` — `def register_type_handlers(connection, **kwargs)`
2870. `django/contrib/postgres/signals.py:54:5` · signature · `register_type_handlers` — `def register_type_handlers(connection, **kwargs)`
2871. `django/contrib/sessions/backends/base.py:268:5` · signature · `SessionBase.get_expiry_age` — `def get_expiry_age(self, **kwargs)`
2872. `django/contrib/sessions/backends/base.py:314:5` · signature · `SessionBase.get_expiry_date` — `def get_expiry_date(self, **kwargs)`
2873. `django/contrib/sessions/management/commands/clearsessions.py:13:5` · signature · `Command.handle` — `def handle(self, **options)`
2874. `django/contrib/sitemaps/views.py:22:5` · signature · `x_robots_tag.inner` — `def inner(request, *args, **kwargs)`
2875. `django/contrib/sites/checks.py:7:1` · signature · `check_site_id` — `def check_site_id(app_configs, **kwargs)`
2876. `django/contrib/sites/managers.py:16:5` · signature · `CurrentSiteManager.check` — `def check(self, **kwargs)`
2877. `django/contrib/sites/models.py:103:1` · signature · `clear_site_cache` — `def clear_site_cache(sender, **kwargs)`
2878. `django/contrib/staticfiles/checks.py:11:1` · signature · `check_finders` — `def check_finders(app_configs=None, **kwargs)`
2879. `django/contrib/staticfiles/checks.py:24:1` · signature · `check_storages` — `def check_storages(app_configs=None, **kwargs)`
2880. `django/contrib/staticfiles/finders.py:21:1` · signature · `_check_deprecated_find_param` — `def _check_deprecated_find_param(class_name='', find_all=False, stacklevel=3, **kwargs)`
2881. `django/contrib/staticfiles/finders.py:341:1` · signature · `find` — `def find(path, find_all=False, **kwargs)`
2882. `django/contrib/staticfiles/finders.py:51:5` · signature · `BaseFinder.check` — `def check(self, **kwargs)`
2883. `django/contrib/staticfiles/finders.py:58:5` · signature · `BaseFinder._check_deprecated_find_param` — `def _check_deprecated_find_param(self, **kwargs)`
2884. `django/contrib/staticfiles/finders.py:65:5` · signature · `BaseFinder.find` — `def find(self, path, find_all=False, **kwargs)`
2885. `django/contrib/staticfiles/finders.py:92:5` · signature · `FileSystemFinder.__init__` — `def __init__(self, app_names=None, *args, **kwargs)`
2886. `django/contrib/staticfiles/finders.py:110:5` · signature · `FileSystemFinder.check` — `def check(self, **kwargs)`
2887. `django/contrib/staticfiles/finders.py:154:5` · signature · `FileSystemFinder.find` — `def find(self, path, find_all=False, **kwargs)`
2888. `django/contrib/staticfiles/finders.py:207:5` · signature · `AppDirectoriesFinder.__init__` — `def __init__(self, app_names=None, *args, **kwargs)`
2889. `django/contrib/staticfiles/finders.py:237:5` · signature · `AppDirectoriesFinder.find` — `def find(self, path, find_all=False, **kwargs)`
2890. `django/contrib/staticfiles/finders.py:276:5` · signature · `BaseStorageFinder.__init__` — `def __init__(self, storage=None, *args, **kwargs)`
2891. `django/contrib/staticfiles/finders.py:292:5` · signature · `BaseStorageFinder.find` — `def find(self, path, find_all=False, **kwargs)`
2892. `django/contrib/staticfiles/finders.py:328:5` · signature · `DefaultStorageFinder.__init__` — `def __init__(self, *args, **kwargs)`
2893. `django/contrib/staticfiles/management/commands/collectstatic.py:22:5` · signature · `Command.__init__` — `def __init__(self, *args, **kwargs)`
2894. `django/contrib/staticfiles/management/commands/collectstatic.py:92:5` · signature · `Command.set_options` — `def set_options(self, **options)`
2895. `django/contrib/staticfiles/management/commands/collectstatic.py:170:5` · signature · `Command.handle` — `def handle(self, **options)`
2896. `django/contrib/staticfiles/management/commands/findstatic.py:20:5` · signature · `Command.handle_label` — `def handle_label(self, path, **options)`
2897. `django/contrib/staticfiles/management/commands/runserver.py:26:5` · signature · `Command.get_handler` — `def get_handler(self, *args, **options)`
2898. `django/contrib/staticfiles/storage.py:24:5` · signature · `StaticFilesStorage.__init__` — `def __init__(self, location=None, base_url=None, *args, **kwargs)`
2899. `django/contrib/staticfiles/storage.py:109:5` · signature · `HashedFilesMixin.__init__` — `def __init__(self, *args, **kwargs)`
2900. `django/contrib/staticfiles/storage.py:271:5` · signature · `HashedFilesMixin.post_process` — `def post_process(self, paths, dry_run=False, **options)`
2901. `django/contrib/staticfiles/storage.py:460:5` · signature · `ManifestFilesMixin.__init__` — `def __init__(self, *args, manifest_storage=None, **kwargs)`
2902. `django/contrib/staticfiles/storage.py:491:5` · signature · `ManifestFilesMixin.post_process` — `def post_process(self, *args, **kwargs)`
2903. `django/contrib/staticfiles/views.py:16:1` · signature · `serve` — `def serve(request, path, insecure=False, **kwargs)`
2904. `django/contrib/syndication/views.py:35:5` · signature · `Feed.__call__` — `def __call__(self, request, *args, **kwargs)`
2905. `django/contrib/syndication/views.py:122:5` · signature · `Feed.get_object` — `def get_object(self, request, *args, **kwargs)`
2906. `django/contrib/syndication/views.py:125:5` · signature · `Feed.get_context_data` — `def get_context_data(self, **kwargs)`
2907. `django/core/cache/__init__.py:61:1` · signature · `close_caches` — `def close_caches(**kwargs)`
2908. `django/core/cache/backends/base.py:385:5` · signature · `BaseCache.close` — `def close(self, **kwargs)`
2909. `django/core/cache/backends/dummy.py:7:5` · signature · `DummyCache.__init__` — `def __init__(self, host, *args, **kwargs)`
2910. `django/core/cache/backends/memcached.py:99:5` · signature · `BaseMemcachedCache.close` — `def close(self, **kwargs)`
2911. `django/core/cache/backends/memcached.py:167:5` · signature · `PyLibMCCache.close` — `def close(self, **kwargs)`
2912. `django/core/cache/backends/redis.py:32:5` · signature · `RedisCacheClient.__init__` — `def __init__(self, servers, serializer=None, pool_class=None, parser_class=None, **options)`
2913. `django/core/cache/backends/redis.py:80:5` · signature · `RedisCacheClient.get_client` — `def get_client(self, key=None, *, write=False)`
2914. `django/core/checks/async_checks.py:13:1` · signature · `check_async_unsafe` — `def check_async_unsafe(app_configs, **kwargs)`
2915. `django/core/checks/caches.py:16:1` · signature · `check_default_cache_is_configured` — `def check_default_cache_is_configured(app_configs, **kwargs)`
2916. `django/core/checks/caches.py:23:1` · signature · `check_cache_location_not_exposed` — `def check_cache_location_not_exposed(app_configs, **kwargs)`
2917. `django/core/checks/caches.py:62:1` · signature · `check_file_based_cache_is_absolute` — `def check_file_based_cache_is_absolute(app_configs, **kwargs)`
2918. `django/core/checks/commands.py:5:1` · signature · `migrate_and_makemigrations_autodetector` — `def migrate_and_makemigrations_autodetector(**kwargs)`
2919. `django/core/checks/compatibility/django_4_0.py:7:1` · signature · `check_csrf_trusted_origins` — `def check_csrf_trusted_origins(app_configs, **kwargs)`
2920. `django/core/checks/database.py:7:1` · signature · `check_database_backends` — `def check_database_backends(databases=None, **kwargs)`
2921. `django/core/checks/files.py:9:1` · signature · `check_setting_file_upload_temp_dir` — `def check_setting_file_upload_temp_dir(app_configs, **kwargs)`
2922. `django/core/checks/messages.py:60:5` · signature · `Debug.__init__` — `def __init__(self, *args, **kwargs)`
2923. `django/core/checks/messages.py:65:5` · signature · `Info.__init__` — `def __init__(self, *args, **kwargs)`
2924. `django/core/checks/messages.py:70:5` · signature · `Warning.__init__` — `def __init__(self, *args, **kwargs)`
2925. `django/core/checks/messages.py:75:5` · signature · `Error.__init__` — `def __init__(self, *args, **kwargs)`
2926. `django/core/checks/messages.py:80:5` · signature · `Critical.__init__` — `def __init__(self, *args, **kwargs)`
2927. `django/core/checks/model_checks.py:12:1` · signature · `check_all_models` — `def check_all_models(app_configs=None, **kwargs)`
2928. `django/core/checks/model_checks.py:226:1` · signature · `check_lazy_references` — `def check_lazy_references(app_configs=None, **kwargs)`
2929. `django/core/checks/registry.py:34:5` · signature · `CheckRegistry.register` — `def register(self, check=None, *tags, **kwargs)`
2930. `django/core/checks/security/base.py:156:1` · signature · `check_security_middleware` — `def check_security_middleware(app_configs, **kwargs)`
2931. `django/core/checks/security/base.py:162:1` · signature · `check_xframe_options_middleware` — `def check_xframe_options_middleware(app_configs, **kwargs)`
2932. `django/core/checks/security/base.py:168:1` · signature · `check_sts` — `def check_sts(app_configs, **kwargs)`
2933. `django/core/checks/security/base.py:174:1` · signature · `check_sts_include_subdomains` — `def check_sts_include_subdomains(app_configs, **kwargs)`
2934. `django/core/checks/security/base.py:184:1` · signature · `check_sts_preload` — `def check_sts_preload(app_configs, **kwargs)`
2935. `django/core/checks/security/base.py:194:1` · signature · `check_content_type_nosniff` — `def check_content_type_nosniff(app_configs, **kwargs)`
2936. `django/core/checks/security/base.py:202:1` · signature · `check_ssl_redirect` — `def check_ssl_redirect(app_configs, **kwargs)`
2937. `django/core/checks/security/base.py:216:1` · signature · `check_secret_key` — `def check_secret_key(app_configs, **kwargs)`
2938. `django/core/checks/security/base.py:227:1` · signature · `check_secret_key_fallbacks` — `def check_secret_key_fallbacks(app_configs, **kwargs)`
2939. `django/core/checks/security/base.py:243:1` · signature · `check_debug` — `def check_debug(app_configs, **kwargs)`
2940. `django/core/checks/security/base.py:249:1` · signature · `check_xframe_deny` — `def check_xframe_deny(app_configs, **kwargs)`
2941. `django/core/checks/security/base.py:255:1` · signature · `check_allowed_hosts` — `def check_allowed_hosts(app_configs, **kwargs)`
2942. `django/core/checks/security/base.py:260:1` · signature · `check_referrer_policy` — `def check_referrer_policy(app_configs, **kwargs)`
2943. `django/core/checks/security/base.py:275:1` · signature · `check_cross_origin_opener_policy` — `def check_cross_origin_opener_policy(app_configs, **kwargs)`
2944. `django/core/checks/security/csrf.py:29:1` · signature · `check_csrf_middleware` — `def check_csrf_middleware(app_configs, **kwargs)`
2945. `django/core/checks/security/csrf.py:35:1` · signature · `check_csrf_cookie_secure` — `def check_csrf_cookie_secure(app_configs, **kwargs)`
2946. `django/core/checks/security/csrf.py:45:1` · signature · `check_csrf_failure_view` — `def check_csrf_failure_view(app_configs, **kwargs)`
2947. `django/core/checks/security/sessions.py:67:1` · signature · `check_session_cookie_secure` — `def check_session_cookie_secure(app_configs, **kwargs)`
2948. `django/core/checks/security/sessions.py:81:1` · signature · `check_session_cookie_httponly` — `def check_session_cookie_httponly(app_configs, **kwargs)`
2949. `django/core/checks/templates.py:5:1` · signature · `check_templates` — `def check_templates(app_configs, **kwargs)`
2950. `django/core/checks/translation.py:30:1` · signature · `check_setting_language_code` — `def check_setting_language_code(app_configs, **kwargs)`
2951. `django/core/checks/translation.py:39:1` · signature · `check_setting_languages` — `def check_setting_languages(app_configs, **kwargs)`
2952. `django/core/checks/translation.py:49:1` · signature · `check_setting_languages_bidi` — `def check_setting_languages_bidi(app_configs, **kwargs)`
2953. `django/core/checks/translation.py:59:1` · signature · `check_language_settings_consistent` — `def check_language_settings_consistent(app_configs, **kwargs)`
2954. `django/core/checks/urls.py:11:1` · signature · `check_url_config` — `def check_url_config(app_configs, **kwargs)`
2955. `django/core/checks/urls.py:34:1` · signature · `check_url_namespaces_unique` — `def check_url_namespaces_unique(app_configs, **kwargs)`
2956. `django/core/checks/urls.py:106:1` · signature · `check_url_settings` — `def check_url_settings(app_configs, **kwargs)`
2957. `django/core/checks/urls.py:123:1` · signature · `check_custom_error_handlers` — `def check_custom_error_handlers(app_configs, **kwargs)`
2958. `django/core/files/base.py:108:5` · signature · `File.open` — `def open(self, mode=None, *args, **kwargs)`
2959. `django/core/files/storage/mixins.py:2:5` · signature · `StorageSettingsMixin._clear_cached_properties` — `def _clear_cached_properties(self, setting, **kwargs)`
2960. `django/core/files/uploadhandler.py:254:1` · signature · `load_handler` — `def load_handler(path, *args, **kwargs)`
2961. `django/core/files/uploadhandler.py:166:5` · signature · `TemporaryFileUploadHandler.new_file` — `def new_file(self, *args, **kwargs)`
2962. `django/core/files/uploadhandler.py:224:5` · signature · `MemoryFileUploadHandler.new_file` — `def new_file(self, *args, **kwargs)`
2963. `django/core/handlers/base.py:368:1` · signature · `reset_urlconf` — `def reset_urlconf(sender, **kwargs)`
2964. `django/core/handlers/wsgi.py:116:5` · signature · `WSGIHandler.__init__` — `def __init__(self, *args, **kwargs)`
2965. `django/core/mail/__init__.py:47:1` · signature · `get_connection` — `def get_connection(backend=None, fail_silently=False, **kwds)`
2966. `django/core/mail/backends/base.py:18:5` · signature · `BaseEmailBackend.__init__` — `def __init__(self, fail_silently=False, **kwargs)`
2967. `django/core/mail/backends/console.py:12:5` · signature · `EmailBackend.__init__` — `def __init__(self, *args, **kwargs)`
2968. `django/core/mail/backends/filebased.py:12:5` · signature · `EmailBackend.__init__` — `def __init__(self, *args, file_path=None, **kwargs)`
2969. `django/core/mail/backends/locmem.py:21:5` · signature · `EmailBackend.__init__` — `def __init__(self, *args, **kwargs)`
2970. `django/core/mail/backends/smtp.py:19:5` · signature · `EmailBackend.__init__` — `def __init__(self, host=None, port=None, username=None, password=None, use_tls=None, fail_silently=False, use_ssl=None, timeout=None, ssl_keyfile=None, ssl_certfile=None, **kwargs)`
2971. `django/core/mail/message.py:183:5` · signature · `SafeMIMEMultipart.__init__` — `def __init__(self, _subtype='mixed', boundary=None, _subparts=None, encoding=None, **_params)`
2972. `django/core/management/__init__.py:83:1` · signature · `call_command` — `def call_command(command_name, *args, **options)`
2973. `django/core/management/base.py:36:5` · signature · `CommandError.__init__` — `def __init__(self, *args, returncode=1, **kwargs)`
2974. `django/core/management/base.py:56:5` · signature · `CommandParser.__init__` — `def __init__(self, *, missing_args_message=None, called_from_command_line=None, **kwargs)`
2975. `django/core/management/base.py:80:5` · signature · `CommandParser.add_subparsers` — `def add_subparsers(self, **kwargs)`
2976. `django/core/management/base.py:105:5` · signature · `no_translations.wrapper` — `def wrapper(*args, **kwargs)`
2977. `django/core/management/base.py:142:5` · signature · `DjangoHelpFormatter.add_usage` — `def add_usage(self, usage, actions, *args, **kwargs)`
2978. `django/core/management/base.py:302:5` · signature · `BaseCommand.create_parser` — `def create_parser(self, prog_name, subcommand, **kwargs)`
2979. `django/core/management/base.py:384:5` · signature · `BaseCommand.add_base_argument` — `def add_base_argument(self, parser, *args, **kwargs)`
2980. `django/core/management/base.py:439:5` · signature · `BaseCommand.execute` — `def execute(self, *args, **options)`
2981. `django/core/management/base.py:616:5` · signature · `BaseCommand.handle` — `def handle(self, *args, **options)`
2982. `django/core/management/base.py:645:5` · signature · `AppCommand.handle` — `def handle(self, *app_labels, **options)`
2983. `django/core/management/base.py:661:5` · signature · `AppCommand.handle_app_config` — `def handle_app_config(self, app_config, **options)`
2984. `django/core/management/base.py:687:5` · signature · `LabelCommand.__init__` — `def __init__(self, *args, **kwargs)`
2985. `django/core/management/base.py:696:5` · signature · `LabelCommand.handle` — `def handle(self, *labels, **options)`
2986. `django/core/management/base.py:704:5` · signature · `LabelCommand.handle_label` — `def handle_label(self, label, **options)`
2987. `django/core/management/commands/check.py:52:5` · signature · `Command.handle` — `def handle(self, *app_labels, **options)`
2988. `django/core/management/commands/compilemessages.py:71:5` · signature · `Command.handle` — `def handle(self, **options)`
2989. `django/core/management/commands/createcachetable.py:43:5` · signature · `Command.handle` — `def handle(self, *tablenames, **options)`
2990. `django/core/management/commands/dbshell.py:28:5` · signature · `Command.handle` — `def handle(self, **options)`
2991. `django/core/management/commands/diffsettings.py:45:5` · signature · `Command.handle` — `def handle(self, **options)`
2992. `django/core/management/commands/diffsettings.py:63:5` · signature · `Command.output_hash` — `def output_hash(self, user_settings, default_settings, **options)`
2993. `django/core/management/commands/diffsettings.py:75:5` · signature · `Command.output_unified` — `def output_unified(self, user_settings, default_settings, **options)`
2994. `django/core/management/commands/dumpdata.py:104:5` · signature · `Command.handle` — `def handle(self, *app_labels, **options)`
2995. `django/core/management/commands/flush.py:32:5` · signature · `Command.handle` — `def handle(self, **options)`
2996. `django/core/management/commands/inspectdb.py:45:5` · signature · `Command.handle` — `def handle(self, **options)`
2997. `django/core/management/commands/loaddata.py:92:5` · signature · `Command.handle` — `def handle(self, *fixture_labels, **options)`
2998. `django/core/management/commands/loaddata.py:423:5` · signature · `SingleZipReader.__init__` — `def __init__(self, *args, **kwargs)`
2999. `django/core/management/commands/makemessages.py:33:1` · signature · `check_programs` — `def check_programs(*programs)`
3000. `django/core/management/commands/makemessages.py:317:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
3001. `django/core/management/commands/makemigrations.py:106:5` · signature · `Command.handle` — `def handle(self, *app_labels, **options)`
3002. `django/core/management/commands/migrate.py:97:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
3003. `django/core/management/commands/optimizemigration.py:32:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
3004. `django/core/management/commands/runserver.py:63:5` · signature · `Command.execute` — `def execute(self, *args, **options)`
3005. `django/core/management/commands/runserver.py:71:5` · signature · `Command.get_handler` — `def get_handler(self, *args, **options)`
3006. `django/core/management/commands/runserver.py:79:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
3007. `django/core/management/commands/runserver.py:112:5` · signature · `Command.run` — `def run(self, **options)`
3008. `django/core/management/commands/runserver.py:121:5` · signature · `Command.inner_run` — `def inner_run(self, *args, **options)`
3009. `django/core/management/commands/sendtestemail.py:32:5` · signature · `Command.handle` — `def handle(self, *args, **kwargs)`
3010. `django/core/management/commands/shell.py:150:5` · signature · `Command.get_namespace` — `def get_namespace(self, **options)`
3011. `django/core/management/commands/shell.py:244:5` · signature · `Command.handle` — `def handle(self, **options)`
3012. `django/core/management/commands/showmigrations.py:57:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
3013. `django/core/management/commands/sqlflush.py:26:5` · signature · `Command.handle` — `def handle(self, **options)`
3014. `django/core/management/commands/sqlmigrate.py:34:5` · signature · `Command.execute` — `def execute(self, *args, **options)`
3015. `django/core/management/commands/sqlmigrate.py:40:5` · signature · `Command.handle` — `def handle(self, *args, **options)`
3016. `django/core/management/commands/sqlsequencereset.py:24:5` · signature · `Command.handle_app_config` — `def handle_app_config(self, app_config, **options)`
3017. `django/core/management/commands/squashmigrations.py:62:5` · signature · `Command.handle` — `def handle(self, **options)`
3018. `django/core/management/commands/startapp.py:11:5` · signature · `Command.handle` — `def handle(self, **options)`
3019. `django/core/management/commands/startproject.py:14:5` · signature · `Command.handle` — `def handle(self, **options)`
3020. `django/core/management/commands/test.py:54:5` · signature · `Command.handle` — `def handle(self, *test_labels, **options)`
3021. `django/core/management/commands/testserver.py:38:5` · signature · `Command.handle` — `def handle(self, *fixture_labels, **options)`
3022. `django/core/management/sql.py:22:1` · signature · `emit_pre_migrate_signal` — `def emit_pre_migrate_signal(verbosity, interactive, db, **kwargs)`
3023. `django/core/management/sql.py:42:1` · signature · `emit_post_migrate_signal` — `def emit_post_migrate_signal(verbosity, interactive, db, **kwargs)`
3024. `django/core/management/templates.py:86:5` · signature · `TemplateCommand.handle` — `def handle(self, app_or_project, name, target=None, **options)`
3025. `django/core/paginator.py:96:5` · signature · `Paginator._get_page` — `def _get_page(self, *args, **kwargs)`
3026. `django/core/paginator.py:149:5` · signature · `Paginator.get_elided_page_range` — `def get_elided_page_range(self, number=1, *, on_each_side=3, on_ends=2)`
3027. `django/core/serializers/__init__.py:128:1` · signature · `serialize` — `def serialize(format, queryset, **options)`
3028. `django/core/serializers/__init__.py:138:1` · signature · `deserialize` — `def deserialize(format, stream_or_string, **options)`
3029. `django/core/serializers/__init__.py:51:5` · signature · `BadSerializer.__call__` — `def __call__(self, *args, **kwargs)`
3030. `django/core/serializers/base.py:84:5` · signature · `Serializer.serialize` — `def serialize(self, queryset, *, stream=None, fields=None, use_natural_foreign_keys=False, use_natural_primary_keys=False, progress_output=None, object_count=0, **options)`
3031. `django/core/serializers/base.py:217:5` · signature · `Deserializer.__init__` — `def __init__(self, stream_or_string, **options)`
3032. `django/core/serializers/base.py:261:5` · signature · `DeserializedObject.save` — `def save(self, save_m2m=True, using=None, **kwargs)`
3033. `django/core/serializers/json.py:65:5` · signature · `Deserializer.__init__` — `def __init__(self, stream_or_string, **options)`
3034. `django/core/serializers/jsonl.py:45:5` · signature · `Deserializer.__init__` — `def __init__(self, stream_or_string, **options)`
3035. `django/core/serializers/pyyaml.py:71:5` · signature · `Deserializer.__init__` — `def __init__(self, stream_or_string, **options)`
3036. `django/core/serializers/xml_serializer.py:449:5` · signature · `DefusedExpatParser.__init__` — `def __init__(self, *args, **kwargs)`
3037. `django/core/servers/basehttp.py:73:5` · signature · `WSGIServer.__init__` — `def __init__(self, *args, ipv6=False, allow_reuse_address=True, **kwargs)`
3038. `django/core/servers/basehttp.py:91:5` · signature · `ThreadedWSGIServer.__init__` — `def __init__(self, *args, connections_override=None, **kwargs)`
3039. `django/core/servers/basehttp.py:117:5` · signature · `ServerHandler.__init__` — `def __init__(self, stdin, stdout, stderr, environ, **kwargs)`
3040. `django/core/servers/basehttp.py:184:5` · signature · `WSGIRequestHandler.log_message` — `def log_message(self, format, *args)`
3041. `django/core/signing.py:118:1` · signature · `_unsign_cookie` — `def _unsign_cookie(signed_value, *, cookie_name, salt='', max_age=None)`
3042. `django/core/signing.py:202:5` · signature · `Signer.__init__` — `def __init__(self, *, key=None, sep=':', salt=None, algorithm=None, fallback_keys=None)`
3043. `django/core/validators.py:99:5` · signature · `DomainNameValidator.__init__` — `def __init__(self, **kwargs)`
3044. `django/core/validators.py:158:5` · signature · `URLValidator.__init__` — `def __init__(self, schemes=None, **kwargs)`
3045. `django/db/__init__.py:47:1` · signature · `reset_queries` — `def reset_queries(**kwargs)`
3046. `django/db/__init__.py:57:1` · signature · `close_old_connections` — `def close_old_connections(**kwargs)`
3047. `django/db/backends/base/base.py:717:5` · signature · `BaseDatabaseWrapper.schema_editor` — `def schema_editor(self, *args, **kwargs)`
3048. `django/db/backends/base/operations.py:445:5` · signature · `BaseDatabaseOperations.sql_flush` — `def sql_flush(self, style, tables, *, reset_sequences=False, allow_cascade=False)`
3049. `django/db/backends/base/operations.py:775:5` · signature · `BaseDatabaseOperations.explain_query_prefix` — `def explain_query_prefix(self, format=None, **options)`
3050. `django/db/backends/base/schema.py:1579:9` · signature · `BaseDatabaseSchemaEditor._create_index_sql.create_index_name` — `def create_index_name(*args, **kwargs)`
3051. `django/db/backends/base/schema.py:1737:9` · signature · `BaseDatabaseSchemaEditor._fk_constraint_name.create_fk_name` — `def create_fk_name(*args, **kwargs)`
3052. `django/db/backends/base/schema.py:1897:13` · signature · `BaseDatabaseSchemaEditor._unique_constraint_name.create_unique_name` — `def create_unique_name(*args, **kwargs)`
3053. `django/db/backends/base/validation.py:7:5` · signature · `BaseDatabaseValidation.check` — `def check(self, **kwargs)`
3054. `django/db/backends/base/validation.py:10:5` · signature · `BaseDatabaseValidation.check_field` — `def check_field(self, field, **kwargs)`
3055. `django/db/backends/ddl_references.py:203:5` · signature · `Statement.__init__` — `def __init__(self, template, **parts)`
3056. `django/db/backends/dummy/base.py:19:1` · signature · `complain` — `def complain(*args, **kwargs)`
3057. `django/db/backends/dummy/base.py:27:1` · signature · `ignore` — `def ignore(*args, **kwargs)`
3058. `django/db/backends/mysql/operations.py:199:5` · signature · `DatabaseOperations.sql_flush` — `def sql_flush(self, style, tables, *, reset_sequences=False, allow_cascade=False)`
3059. `django/db/backends/mysql/operations.py:361:5` · signature · `DatabaseOperations.explain_query_prefix` — `def explain_query_prefix(self, format=None, **options)`
3060. `django/db/backends/mysql/schema.py:166:5` · signature · `DatabaseSchemaEditor._create_missing_fk_index` — `def _create_missing_fk_index(self, model, *, fields, expressions=None)`
3061. `django/db/backends/mysql/schema.py:216:5` · signature · `DatabaseSchemaEditor._delete_composed_index` — `def _delete_composed_index(self, model, fields, *args)`
3062. `django/db/backends/mysql/validation.py:7:5` · signature · `DatabaseValidation.check` — `def check(self, **kwargs)`
3063. `django/db/backends/mysql/validation.py:12:5` · signature · `DatabaseValidation._check_sql_mode` — `def _check_sql_mode(self, **kwargs)`
3064. `django/db/backends/oracle/base.py:241:5` · signature · `DatabaseWrapper.__init__` — `def __init__(self, *args, **kwargs)`
3065. `django/db/backends/oracle/base.py:658:5` · signature · `FormatStylePlaceholderCursor.var` — `def var(self, *args)`
3066. `django/db/backends/oracle/base.py:661:5` · signature · `FormatStylePlaceholderCursor.arrayvar` — `def arrayvar(self, *args)`
3067. `django/db/backends/oracle/functions.py:13:5` · signature · `IntervalToSeconds.__init__` — `def __init__(self, expression, *, output_field=None, **extra)`
3068. `django/db/backends/oracle/functions.py:23:5` · signature · `SecondsToInterval.__init__` — `def __init__(self, expression, *, output_field=None, **extra)`
3069. `django/db/backends/oracle/operations.py:470:5` · signature · `DatabaseOperations.sql_flush` — `def sql_flush(self, style, tables, *, reset_sequences=False, allow_cascade=False)`
3070. `django/db/backends/postgresql/base.py:605:9` · signature · `CursorDebugWrapper.copy_expert` — `def copy_expert(self, sql, file, *args)`
3071. `django/db/backends/postgresql/base.py:609:9` · signature · `CursorDebugWrapper.copy_to` — `def copy_to(self, file, table, *args, **kwargs)`
3072. `django/db/backends/postgresql/operations.py:207:5` · signature · `DatabaseOperations.sql_flush` — `def sql_flush(self, style, tables, *, reset_sequences=False, allow_cascade=False)`
3073. `django/db/backends/postgresql/operations.py:372:5` · signature · `DatabaseOperations.explain_query_prefix` — `def explain_query_prefix(self, format=None, **options)`
3074. `django/db/backends/sqlite3/base.py:373:5` · signature · `SQLiteCursorWrapper.convert_query` — `def convert_query(self, query, *, param_names=None)`
3075. `django/db/backends/sqlite3/operations.py:232:5` · signature · `DatabaseOperations.sql_flush` — `def sql_flush(self, style, tables, *, reset_sequences=False, allow_cascade=False)`
3076. `django/db/backends/utils.py:304:1` · signature · `names_digest` — `def names_digest(*args, length)`
3077. `django/db/backends/utils.py:94:5` · signature · `CursorWrapper._execute` — `def _execute(self, sql, params, *ignored_wrapper_args)`
3078. `django/db/backends/utils.py:107:5` · signature · `CursorWrapper._executemany` — `def _executemany(self, sql, param_list, *ignored_wrapper_args)`
3079. `django/db/migrations/operations/base.py:49:5` · signature · `Operation.__new__` — `def __new__(cls, *args, **kwargs)`
3080. `django/db/models/aggregates.py:35:5` · signature · `Aggregate.__init__` — `def __init__(self, *expressions, distinct=False, filter=None, default=None, **extra)`
3081. `django/db/models/aggregates.py:112:5` · signature · `Aggregate.as_sql` — `def as_sql(self, compiler, connection, **extra_context)`
3082. `django/db/models/aggregates.py:168:5` · signature · `Count.__init__` — `def __init__(self, expression, filter=None, **extra)`
3083. `django/db/models/aggregates.py:175:5` · signature · `Count.resolve_expression` — `def resolve_expression(self, *args, **kwargs)`
3084. `django/db/models/aggregates.py:208:5` · signature · `StdDev.__init__` — `def __init__(self, expression, sample=False, **extra)`
3085. `django/db/models/aggregates.py:227:5` · signature · `Variance.__init__` — `def __init__(self, expression, sample=False, **extra)`
3086. `django/db/models/base.py:97:5` · signature · `ModelBase.__new__` — `def __new__(cls, name, bases, attrs, **kwargs)`
3087. `django/db/models/base.py:462:5` · signature · `Model.__init__` — `def __init__(self, *args, **kwargs)`
3088. `django/db/models/base.py:790:5` · signature · `Model._parse_save_params` — `def _parse_save_params(self, *args, method_name, **kwargs)`
3089. `django/db/models/base.py:830:5` · signature · `Model.save` — `def save(self, *args, force_insert=False, force_update=False, using=None, update_fields=None)`
3090. `django/db/models/base.py:1301:5` · signature · `Model._get_next_or_previous_by_FIELD` — `def _get_next_or_previous_by_FIELD(self, field, is_next, **kwargs)`
3091. `django/db/models/base.py:1710:5` · signature · `Model.check` — `def check(cls, **kwargs)`
3092. `django/db/models/base.py:1902:5` · signature · `Model._check_managers` — `def _check_managers(cls, **kwargs)`
3093. `django/db/models/base.py:1910:5` · signature · `Model._check_fields` — `def _check_fields(cls, **kwargs)`
3094. `django/db/models/constraints.py:32:5` · signature · `BaseConstraint.__init__` — `def __init__(self, *args, name=None, violation_error_code=None, violation_error_message=None)`
3095. `django/db/models/constraints.py:158:5` · signature · `CheckConstraint.__init__` — `def __init__(self, *, name, condition=None, check=None, violation_error_code=None, violation_error_message=None)`
3096. `django/db/models/enums.py:32:5` · signature · `ChoicesType.__new__` — `def __new__(metacls, classname, bases, classdict, **kwds)`
3097. `django/db/models/expressions.py:28:5` · signature · `SQLiteNumericMixin.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3098. `django/db/models/expressions.py:215:5` · signature · `BaseExpression._parse_expressions` — `def _parse_expressions(self, *expressions)`
3099. `django/db/models/expressions.py:471:5` · signature · `BaseExpression.asc` — `def asc(self, **kwargs)`
3100. `django/db/models/expressions.py:474:5` · signature · `BaseExpression.desc` — `def desc(self, **kwargs)`
3101. `django/db/models/expressions.py:838:5` · signature · `DurationExpression.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3102. `django/db/models/expressions.py:924:5` · signature · `F.asc` — `def asc(self, **kwargs)`
3103. `django/db/models/expressions.py:927:5` · signature · `F.desc` — `def desc(self, **kwargs)`
3104. `django/db/models/expressions.py:951:5` · signature · `ResolvedOuterRef.as_sql` — `def as_sql(self, *args, **kwargs)`
3105. `django/db/models/expressions.py:957:5` · signature · `ResolvedOuterRef.resolve_expression` — `def resolve_expression(self, *args, **kwargs)`
3106. `django/db/models/expressions.py:981:5` · signature · `OuterRef.resolve_expression` — `def resolve_expression(self, *args, **kwargs)`
3107. `django/db/models/expressions.py:1056:5` · signature · `Func.__init__` — `def __init__(self, *expressions, output_field=None, **extra)`
3108. `django/db/models/expressions.py:1091:5` · signature · `Func.as_sql` — `def as_sql(self, compiler, connection, function=None, template=None, arg_joiner=None, **extra_context)`
3109. `django/db/models/expressions.py:1393:5` · signature · `ColPairs.resolve_expression` — `def resolve_expression(self, *args, **kwargs)`
3110. `django/db/models/expressions.py:1453:5` · signature · `ExpressionList.as_sql` — `def as_sql(self, *args, **kwargs)`
3111. `django/db/models/expressions.py:1458:5` · signature · `ExpressionList.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3112. `django/db/models/expressions.py:1473:5` · signature · `OrderByList.__init__` — `def __init__(self, *expressions, **extra)`
3113. `django/db/models/expressions.py:1579:5` · signature · `When.__init__` — `def __init__(self, condition=None, then=None, **lookups)`
3114. `django/db/models/expressions.py:1623:5` · signature · `When.as_sql` — `def as_sql(self, compiler, connection, template=None, **extra_context)`
3115. `django/db/models/expressions.py:1667:5` · signature · `Case.__init__` — `def __init__(self, *cases, default=None, output_field=None, **extra)`
3116. `django/db/models/expressions.py:1695:5` · signature · `Case.as_sql` — `def as_sql(self, compiler, connection, template=None, case_joiner=None, **extra_context)`
3117. `django/db/models/expressions.py:1751:5` · signature · `Subquery.__init__` — `def __init__(self, queryset, output_field=None, **extra)`
3118. `django/db/models/expressions.py:1779:5` · signature · `Subquery.as_sql` — `def as_sql(self, compiler, connection, template=None, **extra_context)`
3119. `django/db/models/expressions.py:1798:5` · signature · `Exists.__init__` — `def __init__(self, queryset, **kwargs)`
3120. `django/db/models/expressions.py:1810:5` · signature · `Exists.as_sql` — `def as_sql(self, compiler, *args, **kwargs)`
3121. `django/db/models/expressions.py:1850:5` · signature · `OrderBy.as_sql` — `def as_sql(self, compiler, connection, template=None, **extra_context)`
3122. `django/db/models/fields/__init__.py:266:5` · signature · `Field.check` — `def check(self, **kwargs)`
3123. `django/db/models/fields/__init__.py:390:5` · signature · `Field._check_db_default` — `def _check_db_default(self, databases=None, **kwargs)`
3124. `django/db/models/fields/__init__.py:438:5` · signature · `Field._check_db_comment` — `def _check_db_comment(self, databases=None, **kwargs)`
3125. `django/db/models/fields/__init__.py:483:5` · signature · `Field._check_backend_specific_checks` — `def _check_backend_specific_checks(self, databases=None, **kwargs)`
3126. `django/db/models/fields/__init__.py:1101:5` · signature · `Field.formfield` — `def formfield(self, form_class=None, choices_form_class=None, **kwargs)`
3127. `django/db/models/fields/__init__.py:1192:5` · signature · `BooleanField.formfield` — `def formfield(self, **kwargs)`
3128. `django/db/models/fields/__init__.py:1206:5` · signature · `CharField.__init__` — `def __init__(self, *args, db_collation=None, **kwargs)`
3129. `django/db/models/fields/__init__.py:1219:5` · signature · `CharField.check` — `def check(self, **kwargs)`
3130. `django/db/models/fields/__init__.py:1227:5` · signature · `CharField._check_max_length_attribute` — `def _check_max_length_attribute(self, **kwargs)`
3131. `django/db/models/fields/__init__.py:1301:5` · signature · `CharField.formfield` — `def formfield(self, **kwargs)`
3132. `django/db/models/fields/__init__.py:1351:5` · signature · `DateTimeCheckMixin.check` — `def check(self, **kwargs)`
3133. `django/db/models/fields/__init__.py:1437:5` · signature · `DateField.__init__` — `def __init__(self, verbose_name=None, name=None, auto_now=False, auto_now_add=False, **kwargs)`
3134. `django/db/models/fields/__init__.py:1517:5` · signature · `DateField.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
3135. `django/db/models/fields/__init__.py:1549:5` · signature · `DateField.formfield` — `def formfield(self, **kwargs)`
3136. `django/db/models/fields/__init__.py:1690:5` · signature · `DateTimeField.formfield` — `def formfield(self, **kwargs)`
3137. `django/db/models/fields/__init__.py:1706:5` · signature · `DecimalField.__init__` — `def __init__(self, verbose_name=None, name=None, max_digits=None, decimal_places=None, **kwargs)`
3138. `django/db/models/fields/__init__.py:1717:5` · signature · `DecimalField.check` — `def check(self, **kwargs)`
3139. `django/db/models/fields/__init__.py:1778:5` · signature · `DecimalField._check_decimal_places_and_max_digits` — `def _check_decimal_places_and_max_digits(self, **kwargs)`
3140. `django/db/models/fields/__init__.py:1842:5` · signature · `DecimalField.formfield` — `def formfield(self, **kwargs)`
3141. `django/db/models/fields/__init__.py:1909:5` · signature · `DurationField.formfield` — `def formfield(self, **kwargs)`
3142. `django/db/models/fields/__init__.py:1922:5` · signature · `EmailField.__init__` — `def __init__(self, *args, **kwargs)`
3143. `django/db/models/fields/__init__.py:1933:5` · signature · `EmailField.formfield` — `def formfield(self, **kwargs)`
3144. `django/db/models/fields/__init__.py:1947:5` · signature · `FilePathField.__init__` — `def __init__(self, verbose_name=None, name=None, path='', match=None, recursive=False, allow_files=True, allow_folders=False, **kwargs)`
3145. `django/db/models/fields/__init__.py:1963:5` · signature · `FilePathField.check` — `def check(self, **kwargs)`
3146. `django/db/models/fields/__init__.py:1969:5` · signature · `FilePathField._check_allowing_files_or_folders` — `def _check_allowing_files_or_folders(self, **kwargs)`
3147. `django/db/models/fields/__init__.py:2003:5` · signature · `FilePathField.formfield` — `def formfield(self, **kwargs)`
3148. `django/db/models/fields/__init__.py:2053:5` · signature · `FloatField.formfield` — `def formfield(self, **kwargs)`
3149. `django/db/models/fields/__init__.py:2069:5` · signature · `IntegerField.check` — `def check(self, **kwargs)`
3150. `django/db/models/fields/__init__.py:2153:5` · signature · `IntegerField.formfield` — `def formfield(self, **kwargs)`
3151. `django/db/models/fields/__init__.py:2169:5` · signature · `BigIntegerField.formfield` — `def formfield(self, **kwargs)`
3152. `django/db/models/fields/__init__.py:2198:5` · signature · `IPAddressField.__init__` — `def __init__(self, *args, **kwargs)`
3153. `django/db/models/fields/__init__.py:2222:5` · signature · `GenericIPAddressField.__init__` — `def __init__(self, verbose_name=None, name=None, protocol='both', unpack_ipv4=False, *args, **kwargs)`
3154. `django/db/models/fields/__init__.py:2239:5` · signature · `GenericIPAddressField.check` — `def check(self, **kwargs)`
3155. `django/db/models/fields/__init__.py:2245:5` · signature · `GenericIPAddressField._check_blank_and_null_values` — `def _check_blank_and_null_values(self, **kwargs)`
3156. `django/db/models/fields/__init__.py:2298:5` · signature · `GenericIPAddressField.formfield` — `def formfield(self, **kwargs)`
3157. `django/db/models/fields/__init__.py:2323:5` · signature · `NullBooleanField.__init__` — `def __init__(self, *args, **kwargs)`
3158. `django/db/models/fields/__init__.py:2336:5` · signature · `PositiveIntegerRelDbTypeMixin.__init_subclass__` — `def __init_subclass__(cls, **kwargs)`
3159. `django/db/models/fields/__init__.py:2369:5` · signature · `PositiveBigIntegerField.formfield` — `def formfield(self, **kwargs)`
3160. `django/db/models/fields/__init__.py:2384:5` · signature · `PositiveIntegerField.formfield` — `def formfield(self, **kwargs)`
3161. `django/db/models/fields/__init__.py:2399:5` · signature · `PositiveSmallIntegerField.formfield` — `def formfield(self, **kwargs)`
3162. `django/db/models/fields/__init__.py:2412:5` · signature · `SlugField.__init__` — `def __init__(self, *args, max_length=50, db_index=True, allow_unicode=False, **kwargs)`
3163. `django/db/models/fields/__init__.py:2435:5` · signature · `SlugField.formfield` — `def formfield(self, **kwargs)`
3164. `django/db/models/fields/__init__.py:2448:5` · signature · `TextField.__init__` — `def __init__(self, *args, db_collation=None, **kwargs)`
3165. `django/db/models/fields/__init__.py:2452:5` · signature · `TextField.check` — `def check(self, **kwargs)`
3166. `django/db/models/fields/__init__.py:2498:5` · signature · `TextField.formfield` — `def formfield(self, **kwargs)`
3167. `django/db/models/fields/__init__.py:2536:5` · signature · `TimeField.__init__` — `def __init__(self, verbose_name=None, name=None, auto_now=False, auto_now_add=False, **kwargs)`
3168. `django/db/models/fields/__init__.py:2631:5` · signature · `TimeField.formfield` — `def formfield(self, **kwargs)`
3169. `django/db/models/fields/__init__.py:2644:5` · signature · `URLField.__init__` — `def __init__(self, verbose_name=None, name=None, **kwargs)`
3170. `django/db/models/fields/__init__.py:2654:5` · signature · `URLField.formfield` — `def formfield(self, **kwargs)`
3171. `django/db/models/fields/__init__.py:2669:5` · signature · `BinaryField.__init__` — `def __init__(self, *args, **kwargs)`
3172. `django/db/models/fields/__init__.py:2675:5` · signature · `BinaryField.check` — `def check(self, **kwargs)`
3173. `django/db/models/fields/__init__.py:2736:5` · signature · `UUIDField.__init__` — `def __init__(self, verbose_name=None, **kwargs)`
3174. `django/db/models/fields/__init__.py:2775:5` · signature · `UUIDField.formfield` — `def formfield(self, **kwargs)`
3175. `django/db/models/fields/__init__.py:2787:5` · signature · `AutoFieldMixin.__init__` — `def __init__(self, *args, **kwargs)`
3176. `django/db/models/fields/__init__.py:2791:5` · signature · `AutoFieldMixin.check` — `def check(self, **kwargs)`
3177. `django/db/models/fields/__init__.py:2824:5` · signature · `AutoFieldMixin.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
3178. `django/db/models/fields/__init__.py:2833:5` · signature · `AutoFieldMixin.formfield` — `def formfield(self, **kwargs)`
3179. `django/db/models/fields/composite.py:53:5` · signature · `CompositePrimaryKey.__init__` — `def __init__(self, *args, **kwargs)`
3180. `django/db/models/fields/files.py:246:5` · signature · `FileField.__init__` — `def __init__(self, verbose_name=None, name=None, upload_to='', storage=None, **kwargs)`
3181. `django/db/models/fields/files.py:270:5` · signature · `FileField.check` — `def check(self, **kwargs)`
3182. `django/db/models/fields/files.py:341:5` · signature · `FileField.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
3183. `django/db/models/fields/files.py:370:5` · signature · `FileField.formfield` — `def formfield(self, **kwargs)`
3184. `django/db/models/fields/files.py:422:5` · signature · `ImageField.__init__` — `def __init__(self, verbose_name=None, name=None, width_field=None, height_field=None, **kwargs)`
3185. `django/db/models/fields/files.py:433:5` · signature · `ImageField.check` — `def check(self, **kwargs)`
3186. `django/db/models/fields/files.py:465:5` · signature · `ImageField.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
3187. `django/db/models/fields/files.py:475:5` · signature · `ImageField.update_dimension_fields` — `def update_dimension_fields(self, instance, force=False, *args, **kwargs)`
3188. `django/db/models/fields/files.py:532:5` · signature · `ImageField.formfield` — `def formfield(self, **kwargs)`
3189. `django/db/models/fields/generated.py:18:5` · signature · `GeneratedField.__init__` — `def __init__(self, *, expression, output_field, db_persist=None, **kwargs)`
3190. `django/db/models/fields/generated.py:46:5` · signature · `GeneratedField.contribute_to_class` — `def contribute_to_class(self, *args, **kwargs)`
3191. `django/db/models/fields/generated.py:69:5` · signature · `GeneratedField.check` — `def check(self, **kwargs)`
3192. `django/db/models/fields/json.py:30:5` · signature · `JSONField.__init__` — `def __init__(self, verbose_name=None, name=None, encoder=None, decoder=None, **kwargs)`
3193. `django/db/models/fields/json.py:46:5` · signature · `JSONField.check` — `def check(self, **kwargs)`
3194. `django/db/models/fields/json.py:140:5` · signature · `JSONField.formfield` — `def formfield(self, **kwargs)`
3195. `django/db/models/fields/json.py:363:5` · signature · `KeyTransform.__init__` — `def __init__(self, key_name, *args, **kwargs)`
3196. `django/db/models/fields/json.py:468:5` · signature · `KeyTransformTextLookupMixin.__init__` — `def __init__(self, key_transform, *args, **kwargs)`
3197. `django/db/models/fields/json.py:663:5` · signature · `KeyTransformFactory.__call__` — `def __call__(self, *args, **kwargs)`
3198. `django/db/models/fields/mixins.py:78:5` · signature · `CheckFieldDefaultMixin.check` — `def check(self, **kwargs)`
3199. `django/db/models/fields/proxy.py:15:5` · signature · `OrderWrt.__init__` — `def __init__(self, *args, **kwargs)`
3200. `django/db/models/fields/related.py:70:1` · signature · `lazy_related_operation` — `def lazy_related_operation(function, model, *related_models, **kwargs)`
3201. `django/db/models/fields/related.py:100:5` · signature · `RelatedField.__init__` — `def __init__(self, related_name=None, related_query_name=None, limit_choices_to=None, **kwargs)`
3202. `django/db/models/fields/related.py:118:5` · signature · `RelatedField.check` — `def check(self, **kwargs)`
3203. `django/db/models/fields/related.py:351:5` · signature · `RelatedField.contribute_to_class` — `def contribute_to_class(self, cls, name, private_only=False, **kwargs)`
3204. `django/db/models/fields/related.py:467:5` · signature · `RelatedField.formfield` — `def formfield(self, **kwargs)`
3205. `django/db/models/fields/related.py:535:5` · signature · `ForeignObject.__init__` — `def __init__(self, to, on_delete, from_fields, to_fields, rel=None, related_name=None, related_query_name=None, limit_choices_to=None, parent_link=False, swappable=True, **kwargs)`
3206. `django/db/models/fields/related.py:579:5` · signature · `ForeignObject.check` — `def check(self, **kwargs)`
3207. `django/db/models/fields/related.py:927:5` · signature · `ForeignObject.contribute_to_class` — `def contribute_to_class(self, cls, name, private_only=False, **kwargs)`
3208. `django/db/models/fields/related.py:984:5` · signature · `ForeignKey.__init__` — `def __init__(self, to, on_delete, related_name=None, related_query_name=None, limit_choices_to=None, parent_link=False, to_field=None, db_constraint=True, **kwargs)`
3209. `django/db/models/fields/related.py:1041:5` · signature · `ForeignKey.__class_getitem__` — `def __class_getitem__(cls, *args, **kwargs)`
3210. `django/db/models/fields/related.py:1044:5` · signature · `ForeignKey.check` — `def check(self, **kwargs)`
3211. `django/db/models/fields/related.py:1077:5` · signature · `ForeignKey._check_unique` — `def _check_unique(self, **kwargs)`
3212. `django/db/models/fields/related.py:1203:5` · signature · `ForeignKey.formfield` — `def formfield(self, *, using=None, **kwargs)`
3213. `django/db/models/fields/related.py:1278:5` · signature · `OneToOneField.__init__` — `def __init__(self, to, on_delete, to_field=None, **kwargs)`
3214. `django/db/models/fields/related.py:1288:5` · signature · `OneToOneField.formfield` — `def formfield(self, **kwargs)`
3215. `django/db/models/fields/related.py:1303:5` · signature · `OneToOneField._check_unique` — `def _check_unique(self, **kwargs)`
3216. `django/db/models/fields/related.py:1385:5` · signature · `ManyToManyField.__init__` — `def __init__(self, to, related_name=None, related_query_name=None, limit_choices_to=None, symmetrical=None, through=None, through_fields=None, db_constraint=True, db_table=None, swappable=True, **kwargs)`
3217. `django/db/models/fields/related.py:1444:5` · signature · `ManyToManyField.check` — `def check(self, **kwargs)`
3218. `django/db/models/fields/related.py:1453:5` · signature · `ManyToManyField._check_unique` — `def _check_unique(self, **kwargs)`
3219. `django/db/models/fields/related.py:1464:5` · signature · `ManyToManyField._check_ignored_options` — `def _check_ignored_options(self, **kwargs)`
3220. `django/db/models/fields/related.py:1504:5` · signature · `ManyToManyField._check_relationship_model` — `def _check_relationship_model(self, from_model=None, **kwargs)`
3221. `django/db/models/fields/related.py:1754:5` · signature · `ManyToManyField._check_table_uniqueness` — `def _check_table_uniqueness(self, **kwargs)`
3222. `django/db/models/fields/related.py:1957:5` · signature · `ManyToManyField.contribute_to_class` — `def contribute_to_class(self, cls, name, **kwargs)`
3223. `django/db/models/fields/related.py:2041:5` · signature · `ManyToManyField.formfield` — `def formfield(self, *, using=None, **kwargs)`
3224. `django/db/models/fields/related_descriptors.py:160:5` · signature · `ForwardManyToOneDescriptor.get_queryset` — `def get_queryset(self, **hints)`
3225. `django/db/models/fields/related_descriptors.py:451:5` · signature · `ReverseOneToOneDescriptor.get_queryset` — `def get_queryset(self, **hints)`
3226. `django/db/models/fields/related_descriptors.py:692:9` · signature · `create_reverse_many_to_one_manager.RelatedManager.__call__` — `def __call__(self, *, manager)`
3227. `django/db/models/fields/related_descriptors.py:807:9` · signature · `create_reverse_many_to_one_manager.RelatedManager.add` — `def add(self, *objs, bulk=True)`
3228. `django/db/models/fields/related_descriptors.py:851:9` · signature · `create_reverse_many_to_one_manager.RelatedManager.create` — `def create(self, **kwargs)`
3229. `django/db/models/fields/related_descriptors.py:865:9` · signature · `create_reverse_many_to_one_manager.RelatedManager.get_or_create` — `def get_or_create(self, **kwargs)`
3230. `django/db/models/fields/related_descriptors.py:878:9` · signature · `create_reverse_many_to_one_manager.RelatedManager.update_or_create` — `def update_or_create(self, **kwargs)`
3231. `django/db/models/fields/related_descriptors.py:952:9` · signature · `create_reverse_many_to_one_manager.RelatedManager.set` — `def set(self, objs, *, bulk=True, clear=False)`
3232. `django/db/models/fields/related_descriptors.py:1094:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager.__call__` — `def __call__(self, *, manager)`
3233. `django/db/models/fields/related_descriptors.py:1252:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager.add` — `def add(self, *objs, through_defaults=None)`
3234. `django/db/models/fields/related_descriptors.py:1281:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager.remove` — `def remove(self, *objs)`
3235. `django/db/models/fields/related_descriptors.py:1325:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager.set` — `def set(self, objs, *, clear=False, through_defaults=None)`
3236. `django/db/models/fields/related_descriptors.py:1366:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager.create` — `def create(self, *, through_defaults=None, **kwargs)`
3237. `django/db/models/fields/related_descriptors.py:1381:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager.get_or_create` — `def get_or_create(self, *, through_defaults=None, **kwargs)`
3238. `django/db/models/fields/related_descriptors.py:1401:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager.update_or_create` — `def update_or_create(self, *, through_defaults=None, **kwargs)`
3239. `django/db/models/fields/related_descriptors.py:1505:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager._add_items` — `def _add_items(self, source_field_name, target_field_name, *objs, through_defaults=None)`
3240. `django/db/models/fields/related_descriptors.py:1576:9` · signature · `create_forward_many_to_many_manager.ManyRelatedManager._remove_items` — `def _remove_items(self, source_field_name, target_field_name, *objs)`
3241. `django/db/models/fields/related_descriptors.py:895:13` · signature · `create_reverse_many_to_one_manager.RelatedManager.remove` — `def remove(self, *objs, bulk=True)`
3242. `django/db/models/fields/related_descriptors.py:926:13` · signature · `create_reverse_many_to_one_manager.RelatedManager.clear` — `def clear(self, *, bulk=True)`
3243. `django/db/models/functions/comparison.py:16:5` · signature · `Cast.as_sql` — `def as_sql(self, compiler, connection, **extra_context)`
3244. `django/db/models/functions/comparison.py:20:5` · signature · `Cast.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3245. `django/db/models/functions/comparison.py:38:5` · signature · `Cast.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3246. `django/db/models/functions/comparison.py:49:5` · signature · `Cast.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
3247. `django/db/models/functions/comparison.py:60:5` · signature · `Cast.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3248. `django/db/models/functions/comparison.py:75:5` · signature · `Coalesce.__init__` — `def __init__(self, *expressions, **extra)`
3249. `django/db/models/functions/comparison.py:88:5` · signature · `Coalesce.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3250. `django/db/models/functions/comparison.py:117:5` · signature · `Collate.as_sql` — `def as_sql(self, compiler, connection, **extra_context)`
3251. `django/db/models/functions/comparison.py:133:5` · signature · `Greatest.__init__` — `def __init__(self, *expressions, **extra)`
3252. `django/db/models/functions/comparison.py:138:5` · signature · `Greatest.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3253. `django/db/models/functions/comparison.py:154:5` · signature · `Least.__init__` — `def __init__(self, *expressions, **extra)`
3254. `django/db/models/functions/comparison.py:159:5` · signature · `Least.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3255. `django/db/models/functions/comparison.py:168:5` · signature · `NullIf.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3256. `django/db/models/functions/datetime.py:45:5` · signature · `Extract.__init__` — `def __init__(self, expression, lookup_name=None, tzinfo=None, **extra)`
3257. `django/db/models/functions/datetime.py:218:5` · signature · `Now.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
3258. `django/db/models/functions/datetime.py:226:5` · signature · `Now.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3259. `django/db/models/functions/datetime.py:231:5` · signature · `Now.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3260. `django/db/models/functions/datetime.py:239:5` · signature · `Now.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3261. `django/db/models/functions/datetime.py:249:5` · signature · `TruncBase.__init__` — `def __init__(self, expression, output_field=None, tzinfo=None, **extra)`
3262. `django/db/models/functions/datetime.py:368:5` · signature · `Trunc.__init__` — `def __init__(self, expression, kind, output_field=None, tzinfo=None, **extra)`
3263. `django/db/models/functions/json.py:12:5` · signature · `JSONArray.as_sql` — `def as_sql(self, compiler, connection, **extra_context)`
3264. `django/db/models/functions/json.py:19:5` · signature · `JSONArray.as_native` — `def as_native(self, compiler, connection, *, returning, **extra_context)`
3265. `django/db/models/functions/json.py:35:5` · signature · `JSONArray.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
3266. `django/db/models/functions/json.py:64:5` · signature · `JSONArray.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3267. `django/db/models/functions/json.py:72:5` · signature · `JSONObject.__init__` — `def __init__(self, **fields)`
3268. `django/db/models/functions/json.py:78:5` · signature · `JSONObject.as_sql` — `def as_sql(self, compiler, connection, **extra_context)`
3269. `django/db/models/functions/json.py:90:5` · signature · `JSONObject.as_native` — `def as_native(self, compiler, connection, *, returning, **extra_context)`
3270. `django/db/models/functions/json.py:99:5` · signature · `JSONObject.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
3271. `django/db/models/functions/json.py:123:5` · signature · `JSONObject.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3272. `django/db/models/functions/math.py:37:5` · signature · `ATan2.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3273. `django/db/models/functions/math.py:65:5` · signature · `Ceil.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3274. `django/db/models/functions/math.py:78:5` · signature · `Cot.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3275. `django/db/models/functions/math.py:88:5` · signature · `Degrees.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3276. `django/db/models/functions/math.py:116:5` · signature · `Log.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3277. `django/db/models/functions/math.py:135:5` · signature · `Pi.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3278. `django/db/models/functions/math.py:150:5` · signature · `Radians.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3279. `django/db/models/functions/math.py:163:5` · signature · `Random.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3280. `django/db/models/functions/math.py:166:5` · signature · `Random.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3281. `django/db/models/functions/math.py:171:5` · signature · `Random.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3282. `django/db/models/functions/math.py:183:5` · signature · `Round.__init__` — `def __init__(self, expression, precision=0, **extra)`
3283. `django/db/models/functions/math.py:186:5` · signature · `Round.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3284. `django/db/models/functions/mixins.py:8:5` · signature · `FixDecimalInputMixin.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
3285. `django/db/models/functions/mixins.py:29:5` · signature · `FixDurationInputMixin.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3286. `django/db/models/functions/mixins.py:35:5` · signature · `FixDurationInputMixin.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3287. `django/db/models/functions/text.py:9:5` · signature · `MySQLSHA2Mixin.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3288. `django/db/models/functions/text.py:19:5` · signature · `OracleHashMixin.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3289. `django/db/models/functions/text.py:32:5` · signature · `PostgreSQLSHAMixin.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
3290. `django/db/models/functions/text.py:47:5` · signature · `Chr.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3291. `django/db/models/functions/text.py:56:5` · signature · `Chr.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3292. `django/db/models/functions/text.py:64:5` · signature · `Chr.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3293. `django/db/models/functions/text.py:76:5` · signature · `ConcatPair.pipes_concat_sql` — `def pipes_concat_sql(self, compiler, connection, **extra_context)`
3294. `django/db/models/functions/text.py:88:5` · signature · `ConcatPair.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
3295. `django/db/models/functions/text.py:102:5` · signature · `ConcatPair.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3296. `django/db/models/functions/text.py:134:5` · signature · `Concat.__init__` — `def __init__(self, *expressions, **extra)`
3297. `django/db/models/functions/text.py:158:5` · signature · `Left.__init__` — `def __init__(self, expression, length, **extra)`
3298. `django/db/models/functions/text.py:171:5` · signature · `Left.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3299. `django/db/models/functions/text.py:174:5` · signature · `Left.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3300. `django/db/models/functions/text.py:185:5` · signature · `Length.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3301. `django/db/models/functions/text.py:225:5` · signature · `Ord.as_mysql` — `def as_mysql(self, compiler, connection, **extra_context)`
3302. `django/db/models/functions/text.py:228:5` · signature · `Ord.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3303. `django/db/models/functions/text.py:236:5` · signature · `Repeat.__init__` — `def __init__(self, expression, number, **extra)`
3304. `django/db/models/functions/text.py:245:5` · signature · `Repeat.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3305. `django/db/models/functions/text.py:263:5` · signature · `Reverse.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3306. `django/db/models/functions/text.py:310:5` · signature · `SHA224.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3307. `django/db/models/functions/text.py:340:5` · signature · `StrIndex.as_postgresql` — `def as_postgresql(self, compiler, connection, **extra_context)`
3308. `django/db/models/functions/text.py:348:5` · signature · `Substr.__init__` — `def __init__(self, expression, pos, length=None, **extra)`
3309. `django/db/models/functions/text.py:362:5` · signature · `Substr.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3310. `django/db/models/functions/text.py:365:5` · signature · `Substr.as_oracle` — `def as_oracle(self, compiler, connection, **extra_context)`
3311. `django/db/models/functions/window.py:40:5` · signature · `LagLeadFunction.__init__` — `def __init__(self, expression, offset=1, default=None, **extra)`
3312. `django/db/models/functions/window.py:78:5` · signature · `NthValue.__init__` — `def __init__(self, expression, nth=1, **extra)`
3313. `django/db/models/functions/window.py:99:5` · signature · `Ntile.__init__` — `def __init__(self, num_buckets=1, **extra)`
3314. `django/db/models/indexes.py:94:5` · signature · `Index.create_sql` — `def create_sql(self, model, schema_editor, using='', **kwargs)`
3315. `django/db/models/indexes.py:134:5` · signature · `Index.remove_sql` — `def remove_sql(self, model, schema_editor, **kwargs)`
3316. `django/db/models/indexes.py:233:5` · signature · `IndexExpression.register_wrappers` — `def register_wrappers(cls, *wrapper_classes)`
3317. `django/db/models/indexes.py:297:5` · signature · `IndexExpression.as_sqlite` — `def as_sqlite(self, compiler, connection, **extra_context)`
3318. `django/db/models/manager.py:21:5` · signature · `BaseManager.__new__` — `def __new__(cls, *args, **kwargs)`
3319. `django/db/models/manager.py:39:5` · signature · `BaseManager.__class_getitem__` — `def __class_getitem__(cls, *args, **kwargs)`
3320. `django/db/models/manager.py:79:5` · signature · `BaseManager.check` — `def check(self, **kwargs)`
3321. `django/db/models/manager.py:86:13` · signature · `BaseManager._get_queryset_methods.create_method.manager_method` — `def manager_method(self, *args, **kwargs)`
3322. `django/db/models/options.py:441:5` · signature · `Options.setting_changed` — `def setting_changed(self, *, setting, **kwargs)`
3323. `django/db/models/query.py:2307:1` · signature · `prefetch_related_objects` — `def prefetch_related_objects(model_instances, *related_lookups)`
3324. `django/db/models/query.py:440:5` · signature · `QuerySet.__class_getitem__` — `def __class_getitem__(cls, *args, **kwargs)`
3325. `django/db/models/query.py:567:5` · signature · `QuerySet.aggregate` — `def aggregate(self, *args, **kwargs)`
3326. `django/db/models/query.py:611:5` · signature · `QuerySet.get` — `def get(self, *args, **kwargs)`
3327. `django/db/models/query.py:649:5` · signature · `QuerySet.create` — `def create(self, **kwargs)`
3328. `django/db/models/query.py:938:5` · signature · `QuerySet.get_or_create` — `def get_or_create(self, defaults=None, **kwargs)`
3329. `django/db/models/query.py:973:5` · signature · `QuerySet.update_or_create` — `def update_or_create(self, defaults=None, create_defaults=None, **kwargs)`
3330. `django/db/models/query.py:1030:5` · signature · `QuerySet._extract_model_params` — `def _extract_model_params(self, defaults, **kwargs)`
3331. `django/db/models/query.py:1057:5` · signature · `QuerySet._earliest` — `def _earliest(self, *fields)`
3332. `django/db/models/query.py:1079:5` · signature · `QuerySet.earliest` — `def earliest(self, *fields)`
3333. `django/db/models/query.py:1087:5` · signature · `QuerySet.latest` — `def latest(self, *fields)`
3334. `django/db/models/query.py:1125:5` · signature · `QuerySet.in_bulk` — `def in_bulk(self, id_list=None, *, field_name='pk')`
3335. `django/db/models/query.py:1227:5` · signature · `QuerySet.update` — `def update(self, **kwargs)`
3336. `django/db/models/query.py:1333:5` · signature · `QuerySet.explain` — `def explain(self, *, format=None, **options)`
3337. `django/db/models/query.py:1360:5` · signature · `QuerySet._values` — `def _values(self, *fields, **expressions)`
3338. `django/db/models/query.py:1368:5` · signature · `QuerySet.values` — `def values(self, *fields, **expressions)`
3339. `django/db/models/query.py:1374:5` · signature · `QuerySet.values_list` — `def values_list(self, *fields, flat=False, named=False)`
3340. `django/db/models/query.py:1489:5` · signature · `QuerySet.filter` — `def filter(self, *args, **kwargs)`
3341. `django/db/models/query.py:1497:5` · signature · `QuerySet.exclude` — `def exclude(self, *args, **kwargs)`
3342. `django/db/models/query.py:1542:5` · signature · `QuerySet._combinator_query` — `def _combinator_query(self, combinator, *other_qs, all=False)`
3343. `django/db/models/query.py:1555:5` · signature · `QuerySet.union` — `def union(self, *other_qs, all=False)`
3344. `django/db/models/query.py:1568:5` · signature · `QuerySet.intersection` — `def intersection(self, *other_qs)`
3345. `django/db/models/query.py:1577:5` · signature · `QuerySet.difference` — `def difference(self, *other_qs)`
3346. `django/db/models/query.py:1599:5` · signature · `QuerySet.select_related` — `def select_related(self, *fields)`
3347. `django/db/models/query.py:1623:5` · signature · `QuerySet.prefetch_related` — `def prefetch_related(self, *lookups)`
3348. `django/db/models/query.py:1648:5` · signature · `QuerySet.annotate` — `def annotate(self, *args, **kwargs)`
3349. `django/db/models/query.py:1656:5` · signature · `QuerySet.alias` — `def alias(self, *args, **kwargs)`
3350. `django/db/models/query.py:1721:5` · signature · `QuerySet.order_by` — `def order_by(self, *field_names)`
3351. `django/db/models/query.py:1730:5` · signature · `QuerySet.distinct` — `def distinct(self, *field_names)`
3352. `django/db/models/query.py:1768:5` · signature · `QuerySet.defer` — `def defer(self, *fields)`
3353. `django/db/models/query.py:1785:5` · signature · `QuerySet.only` — `def only(self, *fields)`
3354. `django/db/models/query.py:1991:5` · signature · `QuerySet.resolve_expression` — `def resolve_expression(self, *args, **kwargs)`
3355. `django/db/models/query.py:1998:5` · signature · `QuerySet._add_hints` — `def _add_hints(self, **hints)`
3356. `django/db/models/query.py:2065:5` · signature · `EmptyQuerySet.__init__` — `def __init__(self, *args, **kwargs)`
3357. `django/db/models/query.py:2113:5` · signature · `RawQuerySet.prefetch_related` — `def prefetch_related(self, *lookups)`
3358. `django/db/models/query_utils.py:53:5` · signature · `Q.__init__` — `def __init__(self, *args, _connector=None, _negated=False, **kwargs)`
3359. `django/db/models/query_utils.py:525:5` · signature · `FilteredRelation.resolve_expression` — `def resolve_expression(self, query, reuse, *args, **kwargs)`
3360. `django/db/models/signals.py:15:5` · signature · `ModelSignal._lazy_method` — `def _lazy_method(self, method, apps, receiver, sender, **kwargs)`
3361. `django/db/models/sql/query.py:678:5` · signature · `Query.explain` — `def explain(self, using, format=None, **options)`
3362. `django/db/models/sql/query.py:1238:5` · signature · `Query.resolve_expression` — `def resolve_expression(self, query, *args, **kwargs)`
3363. `django/db/models/sql/query.py:2225:5` · signature · `Query.add_distinct_fields` — `def add_distinct_fields(self, *field_names)`
3364. `django/db/models/sql/query.py:2291:5` · signature · `Query.add_ordering` — `def add_ordering(self, *ordering)`
3365. `django/db/models/sql/query.py:1928:13` · signature · `Query.setup_joins.transform` — `def transform(field, alias, *, name, previous)`
3366. `django/db/models/sql/subqueries.py:53:5` · signature · `UpdateQuery.__init__` — `def __init__(self, *args, **kwargs)`
3367. `django/db/models/sql/subqueries.py:152:5` · signature · `InsertQuery.__init__` — `def __init__(self, *args, on_conflict=None, update_fields=None, unique_fields=None, **kwargs)`
3368. `django/db/models/sql/where.py:271:5` · signature · `WhereNode._resolve_leaf` — `def _resolve_leaf(expr, query, *args, **kwargs)`
3369. `django/db/models/sql/where.py:277:5` · signature · `WhereNode._resolve_node` — `def _resolve_node(cls, node, query, *args, **kwargs)`
3370. `django/db/models/sql/where.py:286:5` · signature · `WhereNode.resolve_expression` — `def resolve_expression(self, *args, **kwargs)`
3371. `django/db/models/utils.py:42:1` · signature · `create_namedtuple_class` — `def create_namedtuple_class(*names)`
3372. `django/db/models/utils.py:60:5` · signature · `AltersData.__init_subclass__` — `def __init_subclass__(cls, **kwargs)`
3373. `django/db/utils.py:240:5` · signature · `ConnectionRouter.allow_relation` — `def allow_relation(self, obj1, obj2, **hints)`
3374. `django/db/utils.py:253:5` · signature · `ConnectionRouter.allow_migrate` — `def allow_migrate(self, db, app_label, **hints)`
3375. `django/db/utils.py:96:9` · signature · `DatabaseErrorWrapper.__call__.inner` — `def inner(*args, **kwargs)`
3376. `django/db/utils.py:218:9` · signature · `ConnectionRouter._router_func._route_db` — `def _route_db(self, model, **hints)`
3377. `django/dispatch/dispatcher.py:472:1` · signature · `receiver` — `def receiver(signal, **kwargs)`
3378. `django/dispatch/dispatcher.py:159:5` · signature · `Signal.send` — `def send(self, sender, **named)`
3379. `django/dispatch/dispatcher.py:271:5` · signature · `Signal.send_robust` — `def send_robust(self, sender, **named)`
3380. `django/forms/boundfield.py:115:5` · signature · `BoundField.as_text` — `def as_text(self, attrs=None, **kwargs)`
3381. `django/forms/boundfield.py:121:5` · signature · `BoundField.as_textarea` — `def as_textarea(self, attrs=None, **kwargs)`
3382. `django/forms/boundfield.py:125:5` · signature · `BoundField.as_hidden` — `def as_hidden(self, attrs=None, **kwargs)`
3383. `django/forms/fields.py:276:5` · signature · `CharField.__init__` — `def __init__(self, *, max_length=None, min_length=None, strip=True, empty_value='', **kwargs)`
3384. `django/forms/fields.py:318:5` · signature · `IntegerField.__init__` — `def __init__(self, *, max_value=None, min_value=None, step_size=None, **kwargs)`
3385. `django/forms/fields.py:407:5` · signature · `DecimalField.__init__` — `def __init__(self, *, max_value=None, min_value=None, max_digits=None, decimal_places=None, **kwargs)`
3386. `django/forms/fields.py:462:5` · signature · `BaseTemporalField.__init__` — `def __init__(self, *, input_formats=None, **kwargs)`
3387. `django/forms/fields.py:599:5` · signature · `RegexField.__init__` — `def __init__(self, regex, **kwargs)`
3388. `django/forms/fields.py:629:5` · signature · `EmailField.__init__` — `def __init__(self, **kwargs)`
3389. `django/forms/fields.py:652:5` · signature · `FileField.__init__` — `def __init__(self, *, max_length=None, allow_empty_file=False, **kwargs)`
3390. `django/forms/fields.py:778:5` · signature · `URLField.__init__` — `def __init__(self, *, assume_scheme=None, **kwargs)`
3391. `django/forms/fields.py:1047:5` · signature · `ComboField.__init__` — `def __init__(self, fields, **kwargs)`
3392. `django/forms/fields.py:1090:5` · signature · `MultiValueField.__init__` — `def __init__(self, fields, *, require_all_fields=True, **kwargs)`
3393. `django/forms/fields.py:1200:5` · signature · `FilePathField.__init__` — `def __init__(self, path, *, match=None, recursive=False, allow_files=True, allow_folders=False, **kwargs)`
3394. `django/forms/fields.py:1261:5` · signature · `SplitDateTimeField.__init__` — `def __init__(self, *, input_date_formats=None, input_time_formats=None, **kwargs)`
3395. `django/forms/fields.py:1298:5` · signature · `GenericIPAddressField.__init__` — `def __init__(self, *, protocol='both', unpack_ipv4=False, **kwargs)`
3396. `django/forms/fields.py:1320:5` · signature · `SlugField.__init__` — `def __init__(self, *, allow_unicode=False, **kwargs)`
3397. `django/forms/fields.py:1363:5` · signature · `JSONField.__init__` — `def __init__(self, encoder=None, decoder=None, **kwargs)`
3398. `django/forms/formsets.py:219:5` · signature · `BaseFormSet._construct_form` — `def _construct_form(self, i, **kwargs)`
3399. `django/forms/models.py:140:1` · signature · `fields_for_model` — `def fields_for_model(model, fields=None, exclude=None, widgets=None, formfield_callback=None, localized_fields=None, labels=None, help_texts=None, error_messages=None, field_classes=None, *, apply_limit_choices_to=True, form_declared_fields=None)`
3400. `django/forms/models.py:671:5` · signature · `BaseModelFormSet.__init__` — `def __init__(self, data=None, files=None, auto_id='id_%s', prefix=None, queryset=None, *, initial=None, **kwargs)`
3401. `django/forms/models.py:714:5` · signature · `BaseModelFormSet._construct_form` — `def _construct_form(self, i, **kwargs)`
3402. `django/forms/models.py:1089:5` · signature · `BaseInlineFormSet.__init__` — `def __init__(self, data=None, files=None, instance=None, save_as_new=False, prefix=None, queryset=None, **kwargs)`
3403. `django/forms/models.py:1125:5` · signature · `BaseInlineFormSet._construct_form` — `def _construct_form(self, i, **kwargs)`
3404. `django/forms/models.py:1362:5` · signature · `InlineForeignKeyField.__init__` — `def __init__(self, parent_instance, *args, pk_field=False, to_field=None, **kwargs)`
3405. `django/forms/models.py:1455:5` · signature · `ModelChoiceField.__init__` — `def __init__(self, queryset, *, empty_label='---------', required=True, widget=None, label=None, initial=None, help_text='', to_field_name=None, limit_choices_to=None, blank=False, **kwargs)`
3406. `django/forms/models.py:1597:5` · signature · `ModelMultipleChoiceField.__init__` — `def __init__(self, queryset, **kwargs)`
3407. `django/forms/renderers.py:80:5` · signature · `DjangoDivFormRenderer.__init__` — `def __init__(self, *args, **kwargs)`
3408. `django/forms/renderers.py:97:5` · signature · `Jinja2DivFormRenderer.__init__` — `def __init__(self, *args, **kwargs)`
3409. `django/forms/utils.py:124:5` · signature · `ErrorDict.__init__` — `def __init__(self, *args, renderer=None, **kwargs)`
3410. `django/forms/utils.py:202:5` · signature · `ErrorList.__reduce_ex__` — `def __reduce_ex__(self, *args, **kwargs)`
3411. `django/forms/widgets.py:69:5` · signature · `MediaAsset.__init__` — `def __init__(self, path, **attributes)`
3412. `django/forms/widgets.py:107:5` · signature · `Script.__init__` — `def __init__(self, src, **attributes)`
3413. `django/forms/widgets.py:200:5` · signature · `Media.merge` — `def merge(*lists)`
3414. `django/http/request.py:488:5` · signature · `HttpRequest.read` — `def read(self, *args, **kwargs)`
3415. `django/http/request.py:495:5` · signature · `HttpRequest.readline` — `def readline(self, *args, **kwargs)`
3416. `django/http/request.py:676:5` · signature · `QueryDict.pop` — `def pop(self, key, *args)`
3417. `django/http/response.py:286:5` · signature · `HttpResponseBase.set_signed_cookie` — `def set_signed_cookie(self, key, value, salt='', **kwargs)`
3418. `django/http/response.py:558:5` · signature · `FileResponse.__init__` — `def __init__(self, *args, as_attachment=False, filename='', **kwargs)`
3419. `django/http/response.py:636:5` · signature · `HttpResponseRedirectBase.__init__` — `def __init__(self, redirect_to, preserve_request=False, *args, **kwargs)`
3420. `django/http/response.py:679:5` · signature · `HttpResponseNotModified.__init__` — `def __init__(self, *args, **kwargs)`
3421. `django/http/response.py:707:5` · signature · `HttpResponseNotAllowed.__init__` — `def __init__(self, permitted_methods, *args, **kwargs)`
3422. `django/middleware/cache.py:221:5` · signature · `CacheMiddleware.__init__` — `def __init__(self, get_response, cache_timeout=None, page_timeout=None, **kwargs)`
3423. `django/shortcuts.py:29:1` · signature · `redirect` — `def redirect(to, *args, permanent=False, preserve_request=False, **kwargs)`
3424. `django/shortcuts.py:69:1` · signature · `get_object_or_404` — `def get_object_or_404(klass, *args, **kwargs)`
3425. `django/shortcuts.py:114:1` · signature · `get_list_or_404` — `def get_list_or_404(klass, *args, **kwargs)`
3426. `django/shortcuts.py:156:1` · signature · `resolve_url` — `def resolve_url(to, *args, **kwargs)`
3427. `django/template/autoreload.py:49:1` · signature · `watch_for_template_changes` — `def watch_for_template_changes(sender, **kwargs)`
3428. `django/template/autoreload.py:55:1` · signature · `template_changed` — `def template_changed(sender, file_path, **kwargs)`
3429. `django/template/backends/base.py:26:5` · signature · `BaseEngine.check` — `def check(self, **kwargs)`
3430. `django/template/backends/django.py:30:5` · signature · `DjangoTemplates.check` — `def check(self, **kwargs)`
3431. `django/template/context.py:286:1` · signature · `make_context` — `def make_context(context, request=None, **kwargs)`
3432. `django/template/context.py:15:5` · signature · `ContextDict.__init__` — `def __init__(self, context, *args, **kwargs)`
3433. `django/template/context.py:24:5` · signature · `ContextDict.__exit__` — `def __exit__(self, *args, **kwargs)`
3434. `django/template/context.py:53:5` · signature · `BaseContext.push` — `def push(self, *args, **kwargs)`
3435. `django/template/defaultfilters.py:45:5` · signature · `stringfilter._dec` — `def _dec(first, *args, **kwargs)`
3436. `django/template/defaulttags.py:1173:1` · signature · `querystring` — `def querystring(context, query_dict=None, **kwargs)`
3437. `django/template/defaulttags.py:256:5` · signature · `IfChangedNode.__init__` — `def __init__(self, nodelist_true, nodelist_false, *varlist)`
3438. `django/template/defaulttags.py:892:5` · signature · `TemplateIfParser.__init__` — `def __init__(self, parser, *args, **kwargs)`
3439. `django/template/library.py:57:5` · signature · `Library.filter` — `def filter(self, name=None, filter_func=None, **flags)`
3440. `django/template/library.py:100:5` · signature · `Library.filter_function` — `def filter_function(self, func, **flags)`
3441. `django/template/library.py:334:5` · signature · `SimpleBlockNode.__init__` — `def __init__(self, nodelist, *args, **kwargs)`
3442. `django/template/loader_tags.py:165:5` · signature · `IncludeNode.__init__` — `def __init__(self, template, *args, extra_context=None, isolated_context=False, **kwargs)`
3443. `django/test/client.py:265:1` · signature · `store_rendered_templates` — `def store_rendered_templates(store, signal, sender, template, context, **kwargs)`
3444. `django/test/client.py:165:5` · signature · `ClientHandler.__init__` — `def __init__(self, enforce_csrf_checks=True, *args, **kwargs)`
3445. `django/test/client.py:216:5` · signature · `AsyncClientHandler.__init__` — `def __init__(self, enforce_csrf_checks=True, *args, **kwargs)`
3446. `django/test/client.py:401:5` · signature · `RequestFactory._base_environ` — `def _base_environ(self, **request)`
3447. `django/test/client.py:434:5` · signature · `RequestFactory.request` — `def request(self, **request)`
3448. `django/test/client.py:467:5` · signature · `RequestFactory.get` — `def get(self, path, data=None, secure=False, *, headers=None, query_params=None, **extra)`
3449. `django/test/client.py:510:5` · signature · `RequestFactory.head` — `def head(self, path, data=None, secure=False, *, headers=None, query_params=None, **extra)`
3450. `django/test/client.py:527:5` · signature · `RequestFactory.trace` — `def trace(self, path, secure=False, *, headers=None, query_params=None, **extra)`
3451. `django/test/client.py:538:5` · signature · `RequestFactory.options` — `def options(self, path, data='', content_type='application/octet-stream', secure=False, *, headers=None, query_params=None, **extra)`
3452. `django/test/client.py:561:5` · signature · `RequestFactory.put` — `def put(self, path, data='', content_type='application/octet-stream', secure=False, *, headers=None, query_params=None, **extra)`
3453. `django/test/client.py:585:5` · signature · `RequestFactory.patch` — `def patch(self, path, data='', content_type='application/octet-stream', secure=False, *, headers=None, query_params=None, **extra)`
3454. `django/test/client.py:609:5` · signature · `RequestFactory.delete` — `def delete(self, path, data='', content_type='application/octet-stream', secure=False, *, headers=None, query_params=None, **extra)`
3455. `django/test/client.py:633:5` · signature · `RequestFactory.generic` — `def generic(self, method, path, data='', content_type='application/octet-stream', secure=False, *, headers=None, query_params=None, **extra)`
3456. `django/test/client.py:689:5` · signature · `AsyncRequestFactory._base_scope` — `def _base_scope(self, **request)`
3457. `django/test/client.py:719:5` · signature · `AsyncRequestFactory.request` — `def request(self, **request)`
3458. `django/test/client.py:733:5` · signature · `AsyncRequestFactory.generic` — `def generic(self, method, path, data='', content_type='application/octet-stream', secure=False, *, headers=None, query_params=None, **extra)`
3459. `django/test/client.py:790:5` · signature · `ClientMixin.store_exc_info` — `def store_exc_info(self, **kwargs)`
3460. `django/test/client.py:829:5` · signature · `ClientMixin.login` — `def login(self, **credentials)`
3461. `django/test/client.py:948:5` · signature · `ClientMixin._parse_json` — `def _parse_json(self, response, **extra)`
3462. `django/test/client.py:958:5` · signature · `ClientMixin._follow_redirect` — `def _follow_redirect(self, response, *, data='', content_type='', headers=None, query_params=None, **extra)`
3463. `django/test/client.py:1050:5` · signature · `Client.__init__` — `def __init__(self, enforce_csrf_checks=False, raise_request_exception=True, *, headers=None, query_params=None, **defaults)`
3464. `django/test/client.py:1066:5` · signature · `Client.request` — `def request(self, **request)`
3465. `django/test/client.py:1113:5` · signature · `Client.get` — `def get(self, path, data=None, follow=False, secure=False, *, headers=None, query_params=None, **extra)`
3466. `django/test/client.py:1176:5` · signature · `Client.head` — `def head(self, path, data=None, follow=False, secure=False, *, headers=None, query_params=None, **extra)`
3467. `django/test/client.py:1204:5` · signature · `Client.options` — `def options(self, path, data='', content_type='application/octet-stream', follow=False, secure=False, *, headers=None, query_params=None, **extra)`
3468. `django/test/client.py:1239:5` · signature · `Client.put` — `def put(self, path, data='', content_type='application/octet-stream', follow=False, secure=False, *, headers=None, query_params=None, **extra)`
3469. `django/test/client.py:1274:5` · signature · `Client.patch` — `def patch(self, path, data='', content_type='application/octet-stream', follow=False, secure=False, *, headers=None, query_params=None, **extra)`
3470. `django/test/client.py:1309:5` · signature · `Client.delete` — `def delete(self, path, data='', content_type='application/octet-stream', follow=False, secure=False, *, headers=None, query_params=None, **extra)`
3471. `django/test/client.py:1344:5` · signature · `Client.trace` — `def trace(self, path, data='', follow=False, secure=False, *, headers=None, query_params=None, **extra)`
3472. `django/test/client.py:1372:5` · signature · `Client._handle_redirects` — `def _handle_redirects(self, response, data='', content_type='', headers=None, query_params=None, **extra)`
3473. `django/test/client.py:1408:5` · signature · `AsyncClient.__init__` — `def __init__(self, enforce_csrf_checks=False, raise_request_exception=True, *, headers=None, query_params=None, **defaults)`
3474. `django/test/runner.py:458:1` · signature · `_process_setup_stub` — `def _process_setup_stub(*args)`
3475. `django/test/runner.py:153:5` · signature · `RemoteTestResult.__init__` — `def __init__(self, *args, **kwargs)`
3476. `django/test/runner.py:660:5` · signature · `DiscoverRunner.__init__` — `def __init__(self, pattern=None, top_level=None, verbosity=1, interactive=True, failfast=False, keepdb=False, reverse=False, debug_mode=False, debug_sql=False, parallel=0, tags=None, exclude_tags=None, test_name_patterns=None, pdb=False, buffer=False, enable_faulthandler=True, timing=False, shuffle=False, logger=None, durations=None, **kwargs)`
3477. `django/test/runner.py:858:5` · signature · `DiscoverRunner.setup_test_environment` — `def setup_test_environment(self, **kwargs)`
3478. `django/test/runner.py:916:5` · signature · `DiscoverRunner.build_suite` — `def build_suite(self, test_labels=None, **kwargs)`
3479. `django/test/runner.py:977:5` · signature · `DiscoverRunner.setup_databases` — `def setup_databases(self, **kwargs)`
3480. `django/test/runner.py:1010:5` · signature · `DiscoverRunner.run_suite` — `def run_suite(self, suite, **kwargs)`
3481. `django/test/runner.py:1020:5` · signature · `DiscoverRunner.teardown_databases` — `def teardown_databases(self, old_config, **kwargs)`
3482. `django/test/runner.py:1029:5` · signature · `DiscoverRunner.teardown_test_environment` — `def teardown_test_environment(self, **kwargs)`
3483. `django/test/runner.py:1033:5` · signature · `DiscoverRunner.suite_result` — `def suite_result(self, suite, result, **kwargs)`
3484. `django/test/runner.py:1063:5` · signature · `DiscoverRunner.run_tests` — `def run_tests(self, test_labels, **kwargs)`
3485. `django/test/selenium.py:125:5` · signature · `SeleniumTestCase.__init_subclass__` — `def __init_subclass__(cls, **kwargs)`
3486. `django/test/selenium.py:196:5` · signature · `SeleniumTestCase.set_emulated_media` — `def set_emulated_media(self, *, media=None, features=None)`
3487. `django/test/signals.py:27:1` · signature · `clear_cache_handlers` — `def clear_cache_handlers(*, setting, **kwargs)`
3488. `django/test/signals.py:37:1` · signature · `update_installed_apps` — `def update_installed_apps(*, setting, **kwargs)`
3489. `django/test/signals.py:58:1` · signature · `update_connections_time_zone` — `def update_connections_time_zone(*, setting, **kwargs)`
3490. `django/test/signals.py:86:1` · signature · `clear_routers_cache` — `def clear_routers_cache(*, setting, **kwargs)`
3491. `django/test/signals.py:92:1` · signature · `reset_template_engines` — `def reset_template_engines(*, setting, **kwargs)`
3492. `django/test/signals.py:115:1` · signature · `storages_changed` — `def storages_changed(*, setting, **kwargs)`
3493. `django/test/signals.py:136:1` · signature · `clear_serializers_cache` — `def clear_serializers_cache(*, setting, **kwargs)`
3494. `django/test/signals.py:144:1` · signature · `language_changed` — `def language_changed(*, setting, **kwargs)`
3495. `django/test/signals.py:158:1` · signature · `localize_settings_changed` — `def localize_settings_changed(*, setting, **kwargs)`
3496. `django/test/signals.py:164:1` · signature · `complex_setting_changed` — `def complex_setting_changed(*, enter, setting, **kwargs)`
3497. `django/test/signals.py:175:1` · signature · `root_urlconf_changed` — `def root_urlconf_changed(*, setting, **kwargs)`
3498. `django/test/signals.py:184:1` · signature · `static_storage_changed` — `def static_storage_changed(*, setting, **kwargs)`
3499. `django/test/signals.py:195:1` · signature · `static_finders_changed` — `def static_finders_changed(*, setting, **kwargs)`
3500. `django/test/signals.py:206:1` · signature · `form_renderer_changed` — `def form_renderer_changed(*, setting, **kwargs)`
3501. `django/test/signals.py:214:1` · signature · `auth_password_validators_changed` — `def auth_password_validators_changed(*, setting, **kwargs)`
3502. `django/test/signals.py:224:1` · signature · `user_model_swapped` — `def user_model_swapped(*, setting, **kwargs)`
3503. `django/test/testcases.py:1611:1` · signature · `skipIfDBFeature` — `def skipIfDBFeature(*features)`
3504. `django/test/testcases.py:1622:1` · signature · `skipUnlessDBFeature` — `def skipUnlessDBFeature(*features)`
3505. `django/test/testcases.py:1633:1` · signature · `skipUnlessAnyDBFeature` — `def skipUnlessAnyDBFeature(*features)`
3506. `django/test/testcases.py:156:5` · signature · `_AssertTemplateUsedContext.on_template_render` — `def on_template_render(self, sender, signal, template, context, **kwargs)`
3507. `django/test/testcases.py:411:5` · signature · `SimpleTestCase.settings` — `def settings(self, **kwargs)`
3508. `django/test/testcases.py:418:5` · signature · `SimpleTestCase.modify_settings` — `def modify_settings(self, **kwargs)`
3509. `django/test/testcases.py:840:5` · signature · `SimpleTestCase._assertFooMessage` — `def _assertFooMessage(self, func, cm_attr, expected_exception, expected_message, *args, **kwargs)`
3510. `django/test/testcases.py:856:5` · signature · `SimpleTestCase.assertRaisesMessage` — `def assertRaisesMessage(self, expected_exception, expected_message, *args, **kwargs)`
3511. `django/test/testcases.py:878:5` · signature · `SimpleTestCase.assertWarnsMessage` — `def assertWarnsMessage(self, expected_warning, expected_message, *args, **kwargs)`
3512. `django/test/testcases.py:1534:5` · signature · `CheckCondition.__init__` — `def __init__(self, *conditions)`
3513. `django/test/testcases.py:1650:5` · signature · `QuietWSGIRequestHandler.log_message` — `def log_message(*args)`
3514. `django/test/testcases.py:1877:5` · signature · `SerializeMixin.__init_subclass__` — `def __init_subclass__(cls, /, **kwargs)`
3515. `django/test/testcases.py:295:9` · signature · `SimpleTestCase.ensure_connection_patch_method.patched_ensure_connection` — `def patched_ensure_connection(self, *args, **kwargs)`
3516. `django/test/testcases.py:1561:13` · signature · `_deferredSkip.decorator.skip_wrapper` — `def skip_wrapper(*args, **kwargs)`
3517. `django/test/utils.py:173:1` · signature · `setup_databases` — `def setup_databases(verbosity, interactive, *, time_keeper=None, keepdb=False, debug_sql=False, parallel=0, aliases=None, serialized_aliases=None, **kwargs)`
3518. `django/test/utils.py:774:1` · signature · `extend_sys_path` — `def extend_sys_path(*paths)`
3519. `django/test/utils.py:972:1` · signature · `tag` — `def tag(*tags)`
3520. `django/test/utils.py:986:1` · signature · `register_lookup` — `def register_lookup(field, *lookups, lookup_name=None)`
3521. `django/test/utils.py:478:5` · signature · `override_settings.__init__` — `def __init__(self, **kwargs)`
3522. `django/test/utils.py:559:5` · signature · `modify_settings.__init__` — `def __init__(self, *args, **kwargs)`
3523. `django/test/utils.py:744:5` · signature · `ignore_warnings.__init__` — `def __init__(self, **kwargs)`
3524. `django/test/utils.py:928:5` · signature · `isolate_apps.__init__` — `def __init__(self, *installed_apps, **kwargs)`
3525. `django/test/utils.py:452:13` · signature · `TestContextDecorator.decorate_callable.inner` — `def inner(*args, **kwargs)`
3526. `django/urls/base.py:28:1` · signature · `reverse` — `def reverse(viewname, urlconf=None, args=None, kwargs=None, current_app=None, *, query=None, fragment=None)`
3527. `django/urls/resolvers.py:741:5` · signature · `URLResolver.reverse` — `def reverse(self, lookup_view, *args, **kwargs)`
3528. `django/urls/resolvers.py:744:5` · signature · `URLResolver._reverse_with_prefix` — `def _reverse_with_prefix(self, lookup_view, _prefix, *args, **kwargs)`
3529. `django/utils/_os.py:13:1` · signature · `makedirs` — `def makedirs(name, mode=511, exist_ok=False, *, parent_mode=None)`
3530. `django/utils/_os.py:65:1` · signature · `safe_join` — `def safe_join(base, *paths)`
3531. `django/utils/archive.py:171:5` · signature · `TarArchive.list` — `def list(self, *args, **kwargs)`
3532. `django/utils/archive.py:214:5` · signature · `ZipArchive.list` — `def list(self, *args, **kwargs)`
3533. `django/utils/asyncio.py:16:9` · signature · `async_unsafe.decorator.inner` — `def inner(*args, **kwargs)`
3534. `django/utils/autoreload.py:648:1` · signature · `start_django` — `def start_django(reloader, main_func, *args, **kwargs)`
3535. `django/utils/autoreload.py:662:1` · signature · `run_with_reloader` — `def run_with_reloader(main_func, *args, **kwargs)`
3536. `django/utils/autoreload.py:61:5` · signature · `check_errors.wrapper` — `def wrapper(*args, **kwargs)`
3537. `django/utils/autoreload.py:584:5` · signature · `WatchmanReloader.request_processed` — `def request_processed(self, **kwargs)`
3538. `django/utils/cache.py:34:1` · signature · `patch_cache_control` — `def patch_cache_control(response, **kwargs)`
3539. `django/utils/cache.py:54:5` · signature · `patch_cache_control.dictvalue` — `def dictvalue(*t)`
3540. `django/utils/choices.py:72:1` · signature · `normalize_choices` — `def normalize_choices(value, *, depth=0)`
3541. `django/utils/crypto.py:19:1` · signature · `salted_hmac` — `def salted_hmac(key_salt, value, secret=None, *, algorithm='sha1')`
3542. `django/utils/datastructures.py:198:5` · signature · `MultiValueDict.update` — `def update(self, *args, **kwargs)`
3543. `django/utils/datastructures.py:233:5` · signature · `ImmutableList.__new__` — `def __new__(cls, *args, warning='ImmutableList object is immutable.', **kwargs)`
3544. `django/utils/datastructures.py:238:5` · signature · `ImmutableList.complain` — `def complain(self, *args, **kwargs)`
3545. `django/utils/deconstruct.py:6:1` · signature · `deconstructible` — `def deconstructible(*args, path=None)`
3546. `django/utils/deconstruct.py:15:9` · signature · `deconstructible.decorator.__new__` — `def __new__(cls, *args, **kwargs)`
3547. `django/utils/decorators.py:21:5` · signature · `_update_method_wrapper.dummy` — `def dummy(*args, **kwargs)`
3548. `django/utils/decorators.py:40:5` · signature · `_multi_decorate._wrapper` — `def _wrapper(self, *args, **kwargs)`
3549. `django/utils/decorators.py:125:5` · signature · `make_middleware_decorator._make_decorator` — `def _make_decorator(*m_args, **m_kwargs)`
3550. `django/utils/decorators.py:129:13` · signature · `make_middleware_decorator._make_decorator._decorator._pre_process_request` — `def _pre_process_request(request, *args, **kwargs)`
3551. `django/utils/decorators.py:184:17` · signature · `make_middleware_decorator._make_decorator._decorator._view_wrapper` — `def _view_wrapper(request, *args, **kwargs)`
3552. `django/utils/deprecation.py:29:9` · signature · `warn_about_renamed_method.__call__.wrapper` — `def wrapper(*args, **kwargs)`
3553. `django/utils/feedgenerator.py:112:5` · signature · `SyndicationFeed.__init__` — `def __init__(self, title, link, description, language=None, author_email=None, author_name=None, author_link=None, subtitle=None, categories=None, feed_url=None, feed_copyright=None, feed_guid=None, ttl=None, stylesheets=None, **kwargs)`
3554. `django/utils/functional.py:77:1` · signature · `lazy` — `def lazy(func, *resultclasses)`
3555. `django/utils/functional.py:200:1` · signature · `_lazy_proxy_unpickle` — `def _lazy_proxy_unpickle(func, args, kwargs, *resultclasses)`
3556. `django/utils/functional.py:211:1` · signature · `keep_lazy` — `def keep_lazy(*resultclasses)`
3557. `django/utils/functional.py:193:5` · signature · `lazy.__wrapper__` — `def __wrapper__(*args, **kw)`
3558. `django/utils/functional.py:249:5` · signature · `new_method_proxy.inner` — `def inner(self, *args)`
3559. `django/utils/functional.py:225:9` · signature · `keep_lazy.decorator.wrapper` — `def wrapper(*args, **kwargs)`
3560. `django/utils/html.py:129:1` · signature · `format_html` — `def format_html(format_string, *args, **kwargs)`
3561. `django/utils/html.py:280:5` · signature · `CountsDict.__init__` — `def __init__(self, *args, word, **kwargs)`
3562. `django/utils/html.py:339:5` · signature · `Urlizer.handle_word` — `def handle_word(self, word, *, safe_input, trim_url_limit=None, nofollow=False, autoescape=False)`
3563. `django/utils/html.py:391:5` · signature · `Urlizer.trim_url` — `def trim_url(self, x, *, limit)`
3564. `django/utils/log.py:137:5` · signature · `AdminEmailHandler.send_mail` — `def send_mail(self, subject, message, *args, **kwargs)`
3565. `django/utils/log.py:181:5` · signature · `ServerFormatter.__init__` — `def __init__(self, *args, **kwargs)`
3566. `django/utils/module_loading.py:38:1` · signature · `autodiscover_modules` — `def autodiscover_modules(*args, **kwargs)`
3567. `django/utils/safestring.py:58:5` · signature · `_safety_decorator.wrapper` — `def wrapper(*args, **kwargs)`
3568. `django/utils/text.py:351:1` · signature · `compress_string` — `def compress_string(s, *, max_random_bytes=None)`
3569. `django/utils/text.py:375:1` · signature · `compress_sequence` — `def compress_sequence(sequence, *, max_random_bytes=None)`
3570. `django/utils/text.py:475:1` · signature · `_format_lazy` — `def _format_lazy(format_string, *args, **kwargs)`
3571. `django/utils/text.py:103:5` · signature · `TruncateHTMLParser.__init__` — `def __init__(self, *, length, replacement, convert_charrefs=True)`
3572. `django/utils/text.py:158:5` · signature · `TruncateCharsHTMLParser.__init__` — `def __init__(self, *, length, replacement, convert_charrefs=True)`
3573. `django/utils/translation/__init__.py:115:1` · signature · `lazy_number` — `def lazy_number(func, resultclass, number=None, **kwargs)`
3574. `django/utils/translation/__init__.py:255:1` · signature · `get_supported_language_variant` — `def get_supported_language_variant(lang_code, *, strict=False)`
3575. `django/utils/translation/__init__.py:259:1` · signature · `templatize` — `def templatize(src, **kwargs)`
3576. `django/utils/translation/__init__.py:140:13` · signature · `lazy_number.NumberAwareString.format` — `def format(self, *args, **kwargs)`
3577. `django/utils/translation/reloader.py:9:1` · signature · `watch_for_translation_changes` — `def watch_for_translation_changes(sender, **kwargs)`
3578. `django/utils/translation/reloader.py:25:1` · signature · `translation_file_changed` — `def translation_file_changed(sender, file_path, **kwargs)`
3579. `django/utils/translation/trans_real.py:62:1` · signature · `reset_cache` — `def reset_cache(*, setting, **kwargs)`
3580. `django/views/decorators/cache.py:10:1` · signature · `cache_page` — `def cache_page(timeout, *, cache=None, key_prefix=None)`
3581. `django/views/decorators/cache.py:40:1` · signature · `cache_control` — `def cache_control(**kwargs)`
3582. `django/views/decorators/cache.py:78:9` · signature · `never_cache._view_wrapper` — `def _view_wrapper(request, *args, **kwargs)`
3583. `django/views/decorators/cache.py:52:13` · signature · `cache_control._cache_controller._view_wrapper` — `def _view_wrapper(request, *args, **kw)`
3584. `django/views/decorators/clickjacking.py:27:9` · signature · `xframe_options_deny._view_wrapper` — `def _view_wrapper(*args, **kwargs)`
3585. `django/views/decorators/clickjacking.py:57:9` · signature · `xframe_options_sameorigin._view_wrapper` — `def _view_wrapper(*args, **kwargs)`
3586. `django/views/decorators/clickjacking.py:85:9` · signature · `xframe_options_exempt._view_wrapper` — `def _view_wrapper(*args, **kwargs)`
3587. `django/views/decorators/common.py:22:9` · signature · `no_append_slash._view_wrapper` — `def _view_wrapper(request, *args, **kwargs)`
3588. `django/views/decorators/csrf.py:64:9` · signature · `csrf_exempt._view_wrapper` — `def _view_wrapper(request, *args, **kwargs)`
3589. `django/views/decorators/debug.py:11:1` · signature · `sensitive_variables` — `def sensitive_variables(*variables)`
3590. `django/views/decorators/debug.py:82:1` · signature · `sensitive_post_parameters` — `def sensitive_post_parameters(*parameters)`
3591. `django/views/decorators/debug.py:70:13` · signature · `sensitive_variables.decorator.sensitive_variables_wrapper` — `def sensitive_variables_wrapper(*func_args, **func_kwargs)`
3592. `django/views/decorators/debug.py:132:13` · signature · `sensitive_post_parameters.decorator.sensitive_post_parameters_wrapper` — `def sensitive_post_parameters_wrapper(request, *args, **kwargs)`
3593. `django/views/decorators/http.py:107:9` · signature · `condition.decorator._pre_process_request` — `def _pre_process_request(request, *args, **kwargs)`
3594. `django/views/decorators/http.py:53:13` · signature · `require_http_methods.decorator.inner` — `def inner(request, *args, **kwargs)`
3595. `django/views/decorators/http.py:149:13` · signature · `condition.decorator.inner` — `def inner(request, *args, **kwargs)`
3596. `django/views/decorators/vary.py:8:1` · signature · `vary_on_headers` — `def vary_on_headers(*headers)`
3597. `django/views/decorators/vary.py:30:13` · signature · `vary_on_headers.decorator._view_wrapper` — `def _view_wrapper(request, *args, **kwargs)`
3598. `django/views/generic/base.py:30:5` · signature · `ContextMixin.get_context_data` — `def get_context_data(self, **kwargs)`
3599. `django/views/generic/base.py:54:5` · signature · `View.__init__` — `def __init__(self, **kwargs)`
3600. `django/views/generic/base.py:82:5` · signature · `View.as_view` — `def as_view(cls, **initkwargs)`
3601. `django/views/generic/base.py:126:5` · signature · `View.setup` — `def setup(self, request, *args, **kwargs)`
3602. `django/views/generic/base.py:134:5` · signature · `View.dispatch` — `def dispatch(self, request, *args, **kwargs)`
3603. `django/views/generic/base.py:146:5` · signature · `View.http_method_not_allowed` — `def http_method_not_allowed(self, request, *args, **kwargs)`
3604. `django/views/generic/base.py:165:5` · signature · `View.options` — `def options(self, request, *args, **kwargs)`
3605. `django/views/generic/base.py:192:5` · signature · `TemplateResponseMixin.render_to_response` — `def render_to_response(self, context, **response_kwargs)`
3606. `django/views/generic/base.py:227:5` · signature · `TemplateView.get` — `def get(self, request, *args, **kwargs)`
3607. `django/views/generic/base.py:240:5` · signature · `RedirectView.get_redirect_url` — `def get_redirect_url(self, *args, **kwargs)`
3608. `django/views/generic/base.py:258:5` · signature · `RedirectView.get` — `def get(self, request, *args, **kwargs)`
3609. `django/views/generic/base.py:270:5` · signature · `RedirectView.head` — `def head(self, request, *args, **kwargs)`
3610. `django/views/generic/base.py:273:5` · signature · `RedirectView.post` — `def post(self, request, *args, **kwargs)`
3611. `django/views/generic/base.py:276:5` · signature · `RedirectView.options` — `def options(self, request, *args, **kwargs)`
3612. `django/views/generic/base.py:279:5` · signature · `RedirectView.delete` — `def delete(self, request, *args, **kwargs)`
3613. `django/views/generic/base.py:282:5` · signature · `RedirectView.put` — `def put(self, request, *args, **kwargs)`
3614. `django/views/generic/base.py:285:5` · signature · `RedirectView.patch` — `def patch(self, request, *args, **kwargs)`
3615. `django/views/generic/base.py:97:9` · signature · `View.as_view.view` — `def view(request, *args, **kwargs)`
3616. `django/views/generic/dates.py:312:5` · signature · `BaseDateListView.get` — `def get(self, request, *args, **kwargs)`
3617. `django/views/generic/dates.py:332:5` · signature · `BaseDateListView.get_dated_queryset` — `def get_dated_queryset(self, **lookup)`
3618. `django/views/generic/detail.py:92:5` · signature · `SingleObjectMixin.get_context_data` — `def get_context_data(self, **kwargs)`
3619. `django/views/generic/detail.py:111:5` · signature · `BaseDetailView.get` — `def get(self, request, *args, **kwargs)`
3620. `django/views/generic/edit.py:69:5` · signature · `FormMixin.get_context_data` — `def get_context_data(self, **kwargs)`
3621. `django/views/generic/edit.py:140:5` · signature · `ProcessFormView.get` — `def get(self, request, *args, **kwargs)`
3622. `django/views/generic/edit.py:144:5` · signature · `ProcessFormView.post` — `def post(self, request, *args, **kwargs)`
3623. `django/views/generic/edit.py:157:5` · signature · `ProcessFormView.put` — `def put(self, *args, **kwargs)`
3624. `django/views/generic/edit.py:176:5` · signature · `BaseCreateView.get` — `def get(self, request, *args, **kwargs)`
3625. `django/views/generic/edit.py:180:5` · signature · `BaseCreateView.post` — `def post(self, request, *args, **kwargs)`
3626. `django/views/generic/edit.py:200:5` · signature · `BaseUpdateView.get` — `def get(self, request, *args, **kwargs)`
3627. `django/views/generic/edit.py:204:5` · signature · `BaseUpdateView.post` — `def post(self, request, *args, **kwargs)`
3628. `django/views/generic/edit.py:220:5` · signature · `DeletionMixin.delete` — `def delete(self, request, *args, **kwargs)`
3629. `django/views/generic/edit.py:231:5` · signature · `DeletionMixin.post` — `def post(self, request, *args, **kwargs)`
3630. `django/views/generic/edit.py:250:5` · signature · `BaseDeleteView.post` — `def post(self, request, *args, **kwargs)`
3631. `django/views/generic/list.py:87:5` · signature · `MultipleObjectMixin.get_paginator` — `def get_paginator(self, queryset, per_page, orphans=0, allow_empty_first_page=True, **kwargs)`
3632. `django/views/generic/list.py:122:5` · signature · `MultipleObjectMixin.get_context_data` — `def get_context_data(self, *, object_list=None, **kwargs)`
3633. `django/views/generic/list.py:157:5` · signature · `BaseListView.get` — `def get(self, request, *args, **kwargs)`
3634. `django/views/i18n.py:114:5` · signature · `JavaScriptCatalog.get` — `def get(self, request, *args, **kwargs)`
3635. `django/views/i18n.py:205:5` · signature · `JavaScriptCatalog.get_context_data` — `def get_context_data(self, **kwargs)`
3636. `django/views/i18n.py:212:5` · signature · `JavaScriptCatalog.render_to_response` — `def render_to_response(self, context, **response_kwargs)`
3637. `django/views/i18n.py:250:5` · signature · `JSONCatalog.render_to_response` — `def render_to_response(self, context, **response_kwargs)`
3638. `django/apps/config.py:265:23` · attribute · `AppConfig.import_models` — `self.apps.all_models`
3639. `django/apps/registry.py:219:22` · attribute · `Apps.register_model` — `model._meta.model_name`
3640. `django/conf/__init__.py:195:39` · attribute · `Settings.__init__` — `self.TIME_ZONE`
3641. `django/contrib/admin/actions.py:29:12` · attribute · `delete_selected` — `modeladmin.model._meta`
3642. `django/contrib/admin/checks.py:1242:24` · attribute · `InlineModelAdminChecks.check` — `inline_obj.parent_model`
3643. `django/contrib/admin/filters.py:149:22` · attribute · `SimpleListFilter.choices` — `changelist.add_facets`
3644. `django/contrib/admin/forms.py:22:16` · attribute · `AdminAuthenticationForm.confirm_login_allowed` — `user.is_staff`
3645. `django/contrib/admin/helpers.py:183:12` · attribute · `AdminField.label_tag` — `self.field.field.required`
3646. `django/contrib/admin/models.py:143:20` · attribute · `LogEntry.__repr__` — `self.action_time`
3647. `django/contrib/admin/options.py:358:16` · attribute · `BaseModelAdmin.get_autocomplete_fields` — `self.autocomplete_fields`
3648. `django/contrib/admin/sites.py:317:12` · attribute · `AdminSite.get_urls` — `self.final_catch_all_view`
3649. `django/contrib/admin/templatetags/admin_list.py:213:10` · attribute · `items_for_result` — `cl.lookup_opts.pk.attname`
3650. `django/contrib/admin/templatetags/admin_modify.py:147:8` · attribute · `cell_count` — `inline_admin_form.formset.can_delete`
3651. `django/contrib/admin/templatetags/admin_urls.py:13:32` · attribute · `admin_urlname` — `value.app_label`
3652. `django/contrib/admin/templatetags/base.py:40:9` · attribute · `InclusionAdminNode.render` — `context.render_context`
3653. `django/contrib/admin/tests.py:17:9` · attribute · `CSPMiddleware.process_response` — `response.headers`
3654. `django/contrib/admin/utils.py:288:12` · attribute · `lookup_field` — `obj._meta`
3655. `django/contrib/admin/views/autocomplete.py:54:47` · attribute · `AutocompleteJsonView.get_paginator` — `self.request`
3656. `django/contrib/admin/views/main.py:89:21` · attribute · `ChangeList.__init__` — `model._meta`
3657. `django/contrib/admin/widgets.py:148:18` · attribute · `ForeignKeyRawIdWidget.get_context` — `self.rel.model`
3658. `django/contrib/admindocs/middleware.py:27:12` · attribute · `XViewMiddleware.process_view` — `request.method`
3659. `django/contrib/admindocs/utils.py:152:15` · attribute · `default_reference_role` — `inliner.document.settings.default_reference_context`
3660. `django/contrib/admindocs/views.py:477:12` · attribute · `get_readable_field_data_type` — `field.description`
3661. `django/contrib/auth/__init__.py:175:23` · attribute · `login` — `request.session`
3662. `django/contrib/auth/admin.py:233:31` · attribute · `UserAdmin.user_change_password` — `self.admin_site.name`
3663. `django/contrib/auth/backends.py:283:12` · attribute · `RemoteUserBackend.authenticate` — `self.create_unknown_user`
3664. `django/contrib/auth/base_user.py:72:30` · attribute · `AbstractBaseUser.get_username` — `self.USERNAME_FIELD`
3665. `django/contrib/auth/decorators.py:54:58` · attribute · `user_passes_test.decorator._view_wrapper` — `request.user`
3666. `django/contrib/auth/forms.py:374:16` · attribute · `AuthenticationForm.clean` — `self.cleaned_data`
3667. `django/contrib/auth/hashers.py:58:42` · attribute · `verify_password` — `preferred.algorithm`
3668. `django/contrib/auth/management/__init__.py:28:19` · attribute · `_get_builtin_permissions` — `opts.default_permissions`
3669. `django/contrib/auth/management/commands/createsuperuser.py:62:27` · attribute · `Command.add_arguments` — `self.UserModel.REQUIRED_FIELDS`
3670. `django/contrib/auth/middleware.py:54:12` · attribute · `LoginRequiredMiddleware.process_view` — `request.user.is_authenticated`
3671. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:25:13` · attribute · `update_proxy_model_permissions` — `schema_editor.connection.alias`
3672. `django/contrib/auth/mixins.py:38:16` · attribute · `AccessMixin.get_permission_denied_message` — `self.permission_denied_message`
3673. `django/contrib/auth/models.py:134:16` · attribute · `Group.__str__` — `self.name`
3674. `django/contrib/auth/tokens.py:48:13` · attribute · `PasswordResetTokenGenerator.make_token` — `self.secret`
3675. `django/contrib/auth/views.py:60:12` · attribute · `RedirectURLMixin.get_default_redirect_url` — `self.next_page`
3676. `django/contrib/contenttypes/admin.py:107:17` · attribute · `GenericInlineModelAdmin.get_formset` — `self.form._meta.exclude`
3677. `django/contrib/contenttypes/fields.py:145:16` · attribute · `GenericForeignKey.cache_name` — `self.name`
3678. `django/contrib/contenttypes/forms.py:103:12` · attribute · `generic_inlineformset_factory` — `model._meta`
3679. `django/contrib/contenttypes/management/__init__.py:120:17` · attribute · `create_contenttypes` — `app_config.label`
3680. `django/contrib/contenttypes/migrations/0002_remove_content_type_name.py:5:13` · attribute · `add_legacy_name` — `schema_editor.connection.alias`
3681. `django/contrib/contenttypes/models.py:29:16` · attribute · `ContentTypeManager._get_opts` — `model._meta`
3682. `django/contrib/contenttypes/prefetch.py:34:51` · attribute · `GenericPrefetch.get_current_querysets` — `self.prefetch_to`
3683. `django/contrib/contenttypes/views.py:85:20` · attribute · `shortcut` — `request.scheme`
3684. `django/contrib/flatpages/forms.py:62:12` · attribute · `FlatpageForm.clean` — `self.instance.pk`
3685. `django/contrib/flatpages/middleware.py:9:12` · attribute · `FlatpageFallbackMiddleware.process_response` — `response.status_code`
3686. `django/contrib/flatpages/models.py:43:43` · attribute · `FlatPage.get_absolute_url` — `self.url`
3687. `django/contrib/flatpages/views.py:59:8` · attribute · `render_flatpage` — `f.template_name`
3688. `django/contrib/gis/admin/options.py:12:33` · attribute · `GeoModelAdminMixin.formfield_for_dbfield` — `self.gis_widget.supports_3d`
3689. `django/contrib/gis/db/backends/base/features.py:75:16` · attribute · `BaseSpatialFeatures.supports_distances_lookups` — `self.has_Distance_function`
3690. `django/contrib/gis/db/backends/base/models.py:24:51` · attribute · `SpatialRefSysMixin.srs` — `self.wkt`
3691. `django/contrib/gis/db/backends/base/operations.py:24:16` · attribute · `BaseSpatialOperations.select_extent` — `self.select`
3692. `django/contrib/gis/db/backends/mysql/features.py:21:16` · attribute · `DatabaseFeatures.supports_geometry_field_unique_index` — `self.connection.mysql_is_mariadb`
3693. `django/contrib/gis/db/backends/mysql/introspection.py:21:30` · attribute · `MySQLIntrospection.get_geometry_type` — `description.name`
3694. `django/contrib/gis/db/backends/mysql/operations.py:20:16` · attribute · `MySQLOperations.mariadb` — `self.connection.mysql_is_mariadb`
3695. `django/contrib/gis/db/backends/mysql/schema.py:103:14` · attribute · `MySQLGISSchemaEditor._create_spatial_index_sql` — `self.connection.ops.quote_name`
3696. `django/contrib/gis/db/backends/oracle/adapter.py:42:16` · attribute · `OracleSpatialAdapter._fix_polygon` — `poly.exterior_ring.is_counterclockwise`
3697. `django/contrib/gis/db/backends/oracle/introspection.py:30:65` · attribute · `OracleIntrospection.get_geometry_type` — `description.name`
3698. `django/contrib/gis/db/backends/oracle/models.py:67:16` · attribute · `OracleSpatialRefSys.wkt` — `self.wktext`
3699. `django/contrib/gis/db/backends/oracle/operations.py:232:16` · attribute · `OracleOperations.get_geometry_converter` — `expression.output_field.srid`
3700. `django/contrib/gis/db/backends/oracle/schema.py:39:30` · attribute · `OracleGISSchemaEditor.quote_value` — `self.connection.ops.Adapter`
3701. `django/contrib/gis/db/backends/postgis/base.py:46:20` · attribute · `BaseBinaryDumper.dump` — `obj.ewkb`
3702. `django/contrib/gis/db/backends/postgis/introspection.py:51:30` · attribute · `PostGISIntrospection.get_geometry_type` — `description.name`
3703. `django/contrib/gis/db/backends/postgis/models.py:73:16` · attribute · `PostGISSpatialRefSys.wkt` — `self.srtext`
3704. `django/contrib/gis/db/backends/postgis/operations.py:419:22` · attribute · `PostGISOperations.get_geometry_converter` — `expression.output_field.geom_class`
3705. `django/contrib/gis/db/backends/postgis/pgraster.py:125:17` · attribute · `to_pgraster` — `rast.bands`
3706. `django/contrib/gis/db/backends/postgis/schema.py:44:25` · attribute · `PostGISSchemaEditor._alter_column_type_sql` — `self.sql_alter_column_to_3d`
3707. `django/contrib/gis/db/backends/spatialite/base.py:76:20` · attribute · `DatabaseWrapper.prepare_database` — `self.ops.spatial_version`
3708. `django/contrib/gis/db/backends/spatialite/introspection.py:36:30` · attribute · `SpatiaLiteIntrospection.get_geometry_type` — `description.name`
3709. `django/contrib/gis/db/backends/spatialite/models.py:71:16` · attribute · `SpatialiteSpatialRefSys.wkt` — `self.srtext`
3710. `django/contrib/gis/db/backends/spatialite/operations.py:225:22` · attribute · `SpatiaLiteOperations.get_geometry_converter` — `expression.output_field.geom_class`
3711. `django/contrib/gis/db/backends/spatialite/schema.py:58:12` · attribute · `SpatialiteSchemaEditor.column_sql` — `field.spatial_index`
3712. `django/contrib/gis/db/backends/utils.py:26:24` · attribute · `SpatialOperator.as_sql` — `self.sql_template`
3713. `django/contrib/gis/db/models/aggregates.py:33:16` · attribute · `GeoAggregate.as_oracle` — `self.is_extent`
3714. `django/contrib/gis/db/models/fields.py:384:18` · attribute · `ExtentField.select_format` — `compiler.connection.ops.select_extent`
3715. `django/contrib/gis/db/models/functions.py:32:20` · attribute · `GeoFuncMixin.__init__` — `self.geom_param_pos`
3716. `django/contrib/gis/db/models/lookups.py:11:33` · attribute · `RasterBandTransform.as_sql` — `self.lhs`
3717. `django/contrib/gis/db/models/proxy.py:59:17` · attribute · `SpatialProxy.__set__` — `self.field.geom_type`
3718. `django/contrib/gis/feeds.py:103:42` · attribute · `GeoRSSFeed.add_root_elements` — `self.feed`
3719. `django/contrib/gis/forms/fields.py:35:9` · attribute · `GeometryField.__init__` — `self.widget.attrs`
3720. `django/contrib/gis/forms/widgets.py:34:16` · attribute · `BaseGeometryWidget.serialize` — `value.wkt`
3721. `django/contrib/gis/gdal/datasource.py:123:37` · attribute · `DataSource.layer_count` — `self._ptr`
3722. `django/contrib/gis/gdal/driver.py:45:36` · attribute · `Driver.__init__` — `self._alias`
3723. `django/contrib/gis/gdal/feature.py:63:16` · attribute · `Feature.encoding` — `self._layer._ds.encoding`
3724. `django/contrib/gis/gdal/field.py:141:28` · attribute · `OFTInteger.value` — `self._bit64`
3725. `django/contrib/gis/gdal/geometries.py:377:12` · attribute · `OGRGeometry.geos` — `self.geos_support`
3726. `django/contrib/gis/gdal/geomtype.py:126:16` · attribute · `OGRGeomType.name` — `self._types`
3727. `django/contrib/gis/gdal/layer.py:38:43` · attribute · `Layer.__init__` — `self._ptr`
3728. `django/contrib/gis/gdal/raster/base.py:22:54` · attribute · `GDALRasterBase.metadata` — `self._ptr`
3729. `django/contrib/gis/gdal/raster/source.py:43:33` · attribute · `TransformPoint.__init__` — `self.indices`
3730. `django/contrib/gis/gdal/srs.py:357:32` · attribute · `CoordTransform.__init__` — `source._ptr`
3731. `django/contrib/gis/geoip2.py:120:25` · attribute · `GeoIP2.__init__` — `self._metadata.database_type`
3732. `django/contrib/gis/geos/collections.py:45:16` · attribute · `GeometryCollection.__len__` — `self.num_geom`
3733. `django/contrib/gis/geos/coordseq.py:81:29` · attribute · `GEOSCoordSeq._get_x` — `self.ptr`
3734. `django/contrib/gis/geos/geometry.py:376:6` · attribute · `GEOSGeometryBase.srid` — `srid.setter`
3735. `django/contrib/gis/geos/linestring.py:114:16` · attribute · `LineString._set_list` — `self._cs.dims`
3736. `django/contrib/gis/geos/mutable_list.py:65:41` · attribute · `ListMixin.__init__` — `self._get_single_external`
3737. `django/contrib/gis/geos/point.py:101:12` · attribute · `Point.__len__` — `self.empty`
3738. `django/contrib/gis/geos/prototypes/io.py:236:6` · attribute · `WKTWriter.precision` — `precision.setter`
3739. `django/contrib/gis/management/commands/ogrinspect.py:16:32` · attribute · `LayerOptionAction.__call__` — `self.dest`
3740. `django/contrib/gis/measure.py:207:24` · attribute · `MeasureBase.default_units` — `self.STANDARD_UNIT`
3741. `django/contrib/gis/ptr.py:25:6` · attribute · `CPointerBase.ptr` — `ptr.setter`
3742. `django/contrib/gis/serializers/geojson.py:38:26` · attribute · `Serializer.start_object` — `obj._meta.fields`
3743. `django/contrib/gis/sitemaps/kml.py:60:33` · attribute · `KMLSitemap.get_urls` — `self.geo_format`
3744. `django/contrib/gis/utils/layermapping.py:207:27` · attribute · `LayerMapping.check_layer` — `self.layer.field_types`
3745. `django/contrib/gis/utils/ogrinfo.py:28:36` · attribute · `ogrinfo` — `data_source.name`
3746. `django/contrib/gis/utils/srs.py:50:8` · attribute · `add_srs_entry` — `srs.srid`
3747. `django/contrib/gis/views.py:17:57` · attribute · `feed` — `request.path`
3748. `django/contrib/humanize/templatetags/humanize.py:304:24` · attribute · `NaturalTimeFormatter.string_for` — `cls.time_strings`
3749. `django/contrib/messages/api.py:27:20` · attribute · `add_message` — `request._messages`
3750. `django/contrib/messages/storage/cookie.py:142:12` · attribute · `CookieStorage._store` — `self.max_cookie_size`
3751. `django/contrib/messages/storage/fallback.py:17:65` · attribute · `FallbackStorage.__init__` — `self.storage_classes`
3752. `django/contrib/messages/storage/session.py:40:13` · attribute · `SessionStorage._store` — `self.request.session`
3753. `django/contrib/messages/test.py:10:21` · attribute · `MessagesTestMixin.assertMessages` — `self.assertEqual`
3754. `django/contrib/messages/views.py:13:52` · attribute · `SuccessMessageMixin.form_valid` — `form.cleaned_data`
3755. `django/contrib/postgres/aggregates/general.py:25:27` · attribute · `ArrayAgg.output_field` — `self.source_expressions`
3756. `django/contrib/postgres/constraints.py:98:17` · attribute · `ExclusionConstraint.constraint_sql` — `model._meta.db_table`
3757. `django/contrib/postgres/expressions.py:14:27` · attribute · `ArraySubquery.output_field` — `self.query.output_field`
3758. `django/contrib/postgres/fields/array.py:50:6` · attribute · `ArrayField.model` — `model.setter`
3759. `django/contrib/postgres/fields/hstore.py:89:40` · attribute · `KeyTransform.as_sql` — `self.lhs`
3760. `django/contrib/postgres/fields/ranges.py:77:6` · attribute · `RangeField.model` — `model.setter`
3761. `django/contrib/postgres/forms/array.py:215:31` · attribute · `SplitArrayField.clean` — `self.required`
3762. `django/contrib/postgres/forms/hstore.py:40:17` · attribute · `HStoreField.to_python` — `self.error_messages`
3763. `django/contrib/postgres/forms/ranges.py:65:34` · attribute · `BaseRangeField.prepare_value` — `self.fields`
3764. `django/contrib/postgres/indexes.py:22:64` · attribute · `PostgresIndex.max_name_length` — `self.suffix`
3765. `django/contrib/postgres/lookups.py:59:27` · attribute · `SearchLookup.process_lhs` — `self.lhs.output_field`
3766. `django/contrib/postgres/operations.py:113:12` · attribute · `NotInTransactionMixin._ensure_not_in_transaction` — `schema_editor.connection.in_atomic_block`
3767. `django/contrib/postgres/search.py:176:37` · attribute · `SearchQueryCombinable.__or__` — `self.BITOR`
3768. `django/contrib/postgres/serializers.py:10:35` · attribute · `RangeSerializer.serialize` — `self.value`
3769. `django/contrib/postgres/signals.py:40:44` · attribute · `register_type_handlers` — `connection.alias`
3770. `django/contrib/postgres/utils.py:11:8` · attribute · `prefix_validation_error` — `error.error_list`
3771. `django/contrib/postgres/validators.py:78:16` · attribute · `RangeMaxValueValidator.compare` — `a.upper`
3772. `django/contrib/redirects/middleware.py:25:12` · attribute · `RedirectFallbackMiddleware.process_response` — `response.status_code`
3773. `django/contrib/redirects/models.py:35:32` · attribute · `Redirect.__str__` — `self.old_path`
3774. `django/contrib/sessions/backends/base.py:105:39` · attribute · `SessionBase.set_test_cookie` — `self.TEST_COOKIE_VALUE`
3775. `django/contrib/sessions/backends/cache.py:21:16` · attribute · `SessionStore.cache_key` — `self.cache_key_prefix`
3776. `django/contrib/sessions/backends/cached_db.py:29:16` · attribute · `SessionStore.cache_key` — `self.cache_key_prefix`
3777. `django/contrib/sessions/backends/db.py:120:12` · attribute · `SessionStore.save` — `self.session_key`
3778. `django/contrib/sessions/backends/file.py:124:12` · attribute · `SessionStore.save` — `self.session_key`
3779. `django/contrib/sessions/backends/signed_cookies.py:91:13` · attribute · `SessionStore._get_session_key` — `self._session`
3780. `django/contrib/sessions/base_session.py:40:16` · attribute · `AbstractBaseSession.__str__` — `self.session_key`
3781. `django/contrib/sessions/middleware.py:29:24` · attribute · `SessionMiddleware.process_response` — `request.session.accessed`
3782. `django/contrib/sitemaps/__init__.py:52:12` · attribute · `Sitemap._items` — `self.i18n`
3783. `django/contrib/sitemaps/views.py:50:20` · attribute · `index` — `request.scheme`
3784. `django/contrib/sites/managers.py:40:24` · attribute · `CurrentSiteManager._check_field_name` — `self.model._meta.object_name`
3785. `django/contrib/sites/models.py:97:16` · attribute · `Site.__str__` — `self.domain`
3786. `django/contrib/staticfiles/finders.py:304:16` · attribute · `BaseStorageFinder.find` — `self.storage.location`
3787. `django/contrib/staticfiles/handlers.py:45:41` · attribute · `StaticFilesHandlerMixin.file_path` — `self.base_url.path`
3788. `django/contrib/staticfiles/management/commands/collectstatic.py:184:40` · attribute · `Command.handle` — `self.storage.location`
3789. `django/contrib/staticfiles/storage.py:110:12` · attribute · `HashedFilesMixin.__init__` — `self.support_js_module_import_aggregation`
3790. `django/contrib/syndication/views.py:168:12` · attribute · `Feed.get_feed` — `self.title_template`
3791. `django/core/cache/__init__.py:44:18` · attribute · `CacheHandler.create_connection` — `self.settings`
3792. `django/core/cache/backends/base.py:227:29` · attribute · `BaseCache.get_or_set` — `self._missing_key`
3793. `django/core/cache/backends/db.py:258:12` · attribute · `DatabaseCache._cull` — `self._cull_frequency`
3794. `django/core/cache/backends/filebased.py:109:26` · attribute · `FileBasedCache._cull` — `self._max_entries`
3795. `django/core/cache/backends/locmem.py:28:39` · attribute · `LocMemCache.add` — `self.pickle_protocol`
3796. `django/core/cache/backends/memcached.py:28:23` · attribute · `BaseMemcachedCache.__init__` — `library.Client`
3797. `django/core/cache/backends/redis.py:46:24` · attribute · `RedisCacheClient.__init__` — `self._lib.Redis`
3798. `django/core/checks/messages.py:33:19` · attribute · `CheckMessage.__str__` — `self.obj._meta.label`
3799. `django/core/checks/model_checks.py:104:26` · attribute · `_check_lazy_references` — `apps._pending_operations`
3800. `django/core/files/base.py:53:36` · attribute · `File.chunks` — `self.DEFAULT_CHUNK_SIZE`
3801. `django/core/files/images.py:29:21` · attribute · `ImageFile._get_image_dimensions` — `self.closed`
3802. `django/core/files/storage/base.py:32:20` · attribute · `Storage.save` — `content.name`
3803. `django/core/files/storage/filesystem.py:42:33` · attribute · `FileSystemStorage.__init__` — `self._clear_cached_properties`
3804. `django/core/files/storage/memory.py:186:33` · attribute · `InMemoryStorage.__init__` — `self._clear_cached_properties`
3805. `django/core/files/uploadedfile.py:84:16` · attribute · `TemporaryUploadedFile.temporary_file_path` — `self.file.name`
3806. `django/core/files/utils.py:53:33` · attribute · `FileProxyMixin.closed` — `self.file.closed`
3807. `django/core/handlers/asgi.py:129:16` · attribute · `ASGIRequest._get_files` — `self._files`
3808. `django/core/handlers/base.py:36:24` · attribute · `BaseHandler.load_middleware` — `self._get_response_async`
3809. `django/core/handlers/exception.py:78:13` · attribute · `response_for_exception` — `request.path`
3810. `django/core/handlers/wsgi.py:108:16` · attribute · `WSGIRequest.FILES` — `self._files`
3811. `django/core/mail/backends/console.py:43:24` · attribute · `EmailBackend.send_messages` — `self.fail_silently`
3812. `django/core/mail/backends/smtp.py:166:20` · attribute · `EmailBackend._send` — `email_message.encoding`
3813. `django/core/mail/message.py:268:39` · attribute · `EmailMessage.message` — `self.content_subtype`
3814. `django/core/management/__init__.py:138:20` · attribute · `call_command.get_actions` — `parser._actions`
3815. `django/core/management/base.py:96:8` · attribute · `handle_default_options` — `options.settings`
3816. `django/core/management/commands/compilemessages.py:79:25` · attribute · `Command.handle` — `self.program`
3817. `django/core/management/commands/dumpdata.py:234:35` · attribute · `Command.handle` — `self.stdout`
3818. `django/core/management/commands/inspectdb.py:345:42` · attribute · `Command.get_field_type` — `row.display_size`
3819. `django/core/management/commands/loaddata.py:222:12` · attribute · `Command.save_obj` — `obj.deferred_fields`
3820. `django/core/management/commands/makemigrations.py:100:16` · attribute · `Command.log_output` — `self.stderr`
3821. `django/core/management/commands/migrate.py:447:20` · attribute · `Command.sync_apps.model_installed` — `model._meta`
3822. `django/core/management/commands/optimizemigration.py:124:46` · attribute · `Command.handle` — `self.stderr`
3823. `django/core/management/commands/runserver.py:89:25` · attribute · `Command.handle` — `self.default_port`
3824. `django/core/management/commands/shell.py:240:32` · attribute · `Command.get_namespace` — `self.style.SUCCESS`
3825. `django/core/management/commands/showmigrations.py:99:41` · attribute · `Command.show_list` — `self.style.MIGRATE_LABEL`
3826. `django/core/management/commands/sqlflush.py:27:36` · attribute · `Command.handle` — `self.style`
3827. `django/core/management/commands/sqlsequencereset.py:25:12` · attribute · `Command.handle_app_config` — `app_config.models_module`
3828. `django/core/management/commands/squashmigrations.py:224:46` · attribute · `Command.handle` — `self.stderr`
3829. `django/core/management/templates.py:386:26` · attribute · `TemplateCommand.is_url` — `self.url_schemes`
3830. `django/core/paginator.py:51:13` · attribute · `Paginator.__init__` — `self.default_error_messages`
3831. `django/core/serializers/base.py:309:23` · attribute · `build_instance` — `Model._meta.default_manager`
3832. `django/core/serializers/json.py:48:16` · attribute · `Serializer.end_object` — `self.first`
3833. `django/core/serializers/jsonl.py:33:46` · attribute · `Serializer.end_object` — `self.stream`
3834. `django/core/serializers/python.py:68:12` · attribute · `Serializer.handle_m2m_field` — `field.remote_field.through._meta.auto_created`
3835. `django/core/serializers/pyyaml.py:61:19` · attribute · `Serializer.end_serialization` — `self.objects`
3836. `django/core/serializers/xml_serializer.py:426:18` · attribute · `getInnerTextList` — `node.childNodes`
3837. `django/core/servers/basehttp.py:220:18` · attribute · `WSGIRequestHandler.get_environ` — `self.headers`
3838. `django/core/validators.py:60:17` · attribute · `RegexValidator.__eq__` — `self.regex.pattern`
3839. `django/db/backends/base/base.py:175:37` · attribute · `BaseDatabaseWrapper.queries` — `self.queries_log.maxlen`
3840. `django/db/backends/base/client.py:25:13` · attribute · `BaseDatabaseClient.runshell` — `self.connection.settings_dict`
3841. `django/db/backends/base/creation.py:268:30` · attribute · `BaseDatabaseCreation.get_test_db_clone_settings` — `self.connection.settings_dict`
3842. `django/db/backends/base/features.py:419:16` · attribute · `BaseDatabaseFeatures.allows_group_by_selected_pks_on_model` — `model._meta.managed`
3843. `django/db/backends/base/introspection.py:30:16` · attribute · `BaseDatabaseIntrospection.get_field_type` — `self.data_types_reverse`
3844. `django/db/backends/base/operations.py:315:16` · attribute · `BaseDatabaseOperations.last_insert_id` — `cursor.lastrowid`
3845. `django/db/backends/base/schema.py:30:13` · attribute · `_is_relevant_relation` — `relation.field`
3846. `django/db/backends/base/validation.py:21:25` · attribute · `BaseDatabaseValidation.check_field` — `self.connection.features`
3847. `django/db/backends/mysql/base.py:141:12` · attribute · `DatabaseWrapper.data_types` — `self.features.has_native_uuid_field`
3848. `django/db/backends/mysql/client.py:11:17` · attribute · `DatabaseClient.settings_to_cmd_args_env` — `cls.executable_name`
3849. `django/db/backends/mysql/compiler.py:51:12` · attribute · `SQLUpdateCompiler.as_sql` — `self.query.order_by`
3850. `django/db/backends/mysql/creation.py:13:25` · attribute · `DatabaseCreation.sql_table_creation_suffix` — `self.connection.settings_dict`
3851. `django/db/backends/mysql/features.py:60:12` · attribute · `DatabaseFeatures.minimum_database_version` — `self.connection.mysql_is_mariadb`
3852. `django/db/backends/mysql/introspection.py:59:12` · attribute · `DatabaseIntrospection.get_field_type` — `description.is_unsigned`
3853. `django/db/backends/mysql/operations.py:384:12` · attribute · `DatabaseOperations.regex_lookup` — `self.connection.mysql_is_mariadb`
3854. `django/db/backends/mysql/schema.py:39:12` · attribute · `DatabaseSchemaEditor.sql_delete_check` — `self.connection.mysql_is_mariadb`
3855. `django/db/backends/mysql/validation.py:48:17` · attribute · `DatabaseValidation.check_field_type` — `field.unique`
3856. `django/db/backends/oracle/base.py:365:12` · attribute · `DatabaseWrapper._savepoint_commit` — `self.queries_logged`
3857. `django/db/backends/oracle/client.py:22:17` · attribute · `DatabaseClient.settings_to_cmd_args_env` — `cls.executable_name`
3858. `django/db/backends/oracle/creation.py:388:25` · attribute · `DatabaseCreation._test_settings_get` — `self.connection.settings_dict`
3859. `django/db/backends/oracle/features.py:136:12` · attribute · `DatabaseFeatures.django_test_skips` — `self.connection.is_pool`
3860. `django/db/backends/oracle/introspection.py:183:21` · attribute · `DatabaseIntrospection.get_table_description` — `cursor.description`
3861. `django/db/backends/oracle/operations.py:243:12` · attribute · `DatabaseOperations.get_db_converters` — `expression.output_field.empty_strings_allowed`
3862. `django/db/backends/oracle/schema.py:46:37` · attribute · `DatabaseSchemaEditor.remove_field` — `model._meta.db_table`
3863. `django/db/backends/oracle/validation.py:9:12` · attribute · `DatabaseValidation.check_field_type` — `field.db_index`
3864. `django/db/backends/postgresql/base.py:238:25` · attribute · `DatabaseWrapper.get_connection_params` — `self.settings_dict`
3865. `django/db/backends/postgresql/client.py:11:17` · attribute · `DatabaseClient.settings_to_cmd_args_env` — `cls.executable_name`
3866. `django/db/backends/postgresql/compiler.py:58:24` · attribute · `SQLInsertCompiler.assemble_as_sql` — `self.connection.data_types`
3867. `django/db/backends/postgresql/creation.py:22:25` · attribute · `DatabaseCreation.sql_table_creation_suffix` — `self.connection.settings_dict`
3868. `django/db/backends/postgresql/features.py:129:19` · attribute · `DatabaseFeatures.uses_server_side_binding` — `self.connection.settings_dict`
3869. `django/db/backends/postgresql/introspection.py:43:12` · attribute · `DatabaseIntrospection.get_field_type` — `description.is_autofield`
3870. `django/db/backends/postgresql/operations.py:202:37` · attribute · `DatabaseOperations.compose_sql` — `self.connection`
3871. `django/db/backends/postgresql/psycopg_any.py:35:39` · attribute · `BaseTzLoader.load` — `self.timezone`
3872. `django/db/backends/postgresql/schema.py:69:12` · attribute · `DatabaseSchemaEditor._field_data_type` — `field.is_relation`
3873. `django/db/backends/sqlite3/_functions.py:42:9` · attribute · `register` — `connection.create_function`
3874. `django/db/backends/sqlite3/base.py:156:25` · attribute · `DatabaseWrapper.get_connection_params` — `self.settings_dict`
3875. `django/db/backends/sqlite3/client.py:9:17` · attribute · `DatabaseClient.settings_to_cmd_args_env` — `cls.executable_name`
3876. `django/db/backends/sqlite3/creation.py:55:30` · attribute · `DatabaseCreation.get_test_db_clone_settings` — `self.connection.settings_dict`
3877. `django/db/backends/sqlite3/features.py:146:41` · attribute · `DatabaseFeatures.supports_json_field` — `self.connection.alias`
3878. `django/db/backends/sqlite3/introspection.py:72:12` · attribute · `DatabaseIntrospection.get_field_type` — `description.has_json_constraint`
3879. `django/db/backends/sqlite3/operations.py:76:17` · attribute · `DatabaseOperations.check_expression_support` — `expression.distinct`
3880. `django/db/backends/sqlite3/schema.py:110:14` · attribute · `DatabaseSchemaEditor._remake_table` — `model._meta.pk`
3881. `django/db/backends/utils.py:172:12` · attribute · `debug_transaction` — `connection.queries_logged`
3882. `django/db/migrations/autodetector.py:1458:21` · attribute · `MigrationAutodetector._constraint_should_be_dropped_and_recreated` — `old_constraint.non_db_attrs`
3883. `django/db/migrations/executor.py:268:12` · attribute · `MigrationExecutor.record_migration` — `migration.replaces`
3884. `django/db/migrations/loader.py:204:23` · attribute · `MigrationLoader.add_internal_dependencies` — `migration.dependencies`
3885. `django/db/migrations/migration.py:206:12` · attribute · `Migration.suggest_name` — `self.initial`
3886. `django/db/migrations/operations/base.py:155:12` · attribute · `Operation.reduce` — `self.elidable`
3887. `django/db/migrations/operations/fields.py:105:37` · attribute · `AddField.database_forwards` — `schema_editor.connection.alias`
3888. `django/db/migrations/operations/models.py:973:12` · attribute · `AddIndex.describe` — `self.index.expressions`
3889. `django/db/migrations/operations/special.py:106:13` · attribute · `RunSQL.database_forwards` — `schema_editor.connection.alias`
3890. `django/db/migrations/questioner.py:243:16` · attribute · `InteractiveMigrationQuestioner.ask_rename_model` — `old_model_state.app_label`
3891. `django/db/migrations/recorder.py:54:45` · attribute · `MigrationRecorder.migration_qs` — `self.connection.alias`
3892. `django/db/migrations/serializer.py:282:17` · attribute · `RegexSerializer.serialize` — `self.value.flags`
3893. `django/db/migrations/state.py:51:12` · attribute · `_get_related_models` — `m._meta`
3894. `django/db/migrations/utils.py:69:20` · attribute · `field_references` — `field.remote_field`
3895. `django/db/migrations/writer.py:140:26` · attribute · `MigrationWriter.as_string` — `self.migration.operations`
3896. `django/db/models/aggregates.py:115:16` · attribute · `Aggregate.as_sql` — `connection.features.supports_aggregate_filter_clause`
3897. `django/db/models/base.py:2539:17` · attribute · `method_set_order` — `ordered_obj._meta.order_with_respect_to`
3898. `django/db/models/constraints.py:75:21` · attribute · `BaseConstraint._expression_refs_exclude` — `model._meta.get_field`
3899. `django/db/models/deletion.py:30:8` · attribute · `CASCADE` — `field.null`
3900. `django/db/models/enums.py:34:20` · attribute · `ChoicesType.__new__` — `classdict._member_names`
3901. `django/db/models/expressions.py:540:24` · attribute · `Expression.identity` — `self._constructor_args`
3902. `django/db/models/fields/__init__.py:1893:12` · attribute · `DurationField.get_db_prep_value` — `connection.features.has_native_duration_field`
3903. `django/db/models/fields/composite.py:85:16` · attribute · `CompositePrimaryKey.fields` — `self.model._meta`
3904. `django/db/models/fields/files.py:95:32` · attribute · `FieldFile._set_instance_attribute` — `self.field.attname`
3905. `django/db/models/fields/generated.py:39:20` · attribute · `GeneratedField.cached_col` — `self.model._meta.db_table`
3906. `django/db/models/fields/json.py:227:12` · attribute · `HasKeyLookup._combine_sql_parts` — `self.logical_operator`
3907. `django/db/models/fields/mixins.py:44:35` · attribute · `FieldCacheMixin.is_cached` — `instance._state.fields_cache`
3908. `django/db/models/fields/related.py:87:12` · attribute · `lazy_related_operation` — `model._meta.apps`
3909. `django/db/models/fields/related_descriptors.py:102:8` · attribute · `_filter_prefetch_queryset` — `queryset.query.is_sliced`
3910. `django/db/models/fields/related_lookups.py:45:23` · attribute · `RelatedIn.get_prep_lookup` — `self.lhs`
3911. `django/db/models/fields/reverse_related.py:408:16` · attribute · `ManyToManyRel.get_related_field` — `self.through._meta`
3912. `django/db/models/fields/tuple_lookups.py:48:16` · attribute · `TupleLookupMixin.get_prep_lookup` — `self.rhs`
3913. `django/db/models/functions/comparison.py:45:45` · attribute · `Cast.as_mysql` — `connection.mysql_is_mariadb`
3914. `django/db/models/functions/datetime.py:55:28` · attribute · `Extract.as_sql` — `self.lhs.output_field`
3915. `django/db/models/functions/json.py:52:12` · attribute · `JSONArray.as_postgresql` — `connection.features.is_postgresql_16`
3916. `django/db/models/functions/math.py:40:14` · attribute · `ATan2.as_sqlite` — `connection.ops.spatial_version`
3917. `django/db/models/functions/mixins.py:38:21` · attribute · `FixDurationInputMixin.as_oracle` — `connection.features.supports_aggregation_over_interval_types`
3918. `django/db/models/functions/text.py:246:30` · attribute · `Repeat.as_oracle` — `self.source_expressions`
3919. `django/db/models/indexes.py:91:46` · attribute · `Index._get_condition_sql` — `schema_editor.connection`
3920. `django/db/models/lookups.py:226:12` · attribute · `Transform.get_bilateral_transforms` — `self.bilateral`
3921. `django/db/models/manager.py:49:20` · attribute · `BaseManager.deconstruct` — `self._queryset_class`
3922. `django/db/models/options.py:161:21` · attribute · `Options.__init__` — `self.default_apps`
3923. `django/db/models/query.py:308:12` · attribute · `QuerySet.query` — `value.values_select`
3924. `django/db/models/query_utils.py:110:22` · attribute · `Q.replace_expressions` — `self.children`
3925. `django/db/models/sql/compiler.py:178:13` · attribute · `SQLCompiler.get_group_by` — `self.connection.features.allows_group_by_select_index`
3926. `django/db/models/sql/datastructures.py:96:14` · attribute · `Join.as_sql` — `compiler.quote_name_unless_alias`
3927. `django/db/models/sql/query.py:84:18` · attribute · `get_children_from_q` — `q.children`
3928. `django/db/models/sql/where.py:181:12` · attribute · `WhereNode.as_sql` — `self.negated`
3929. `django/db/models/utils.py:18:27` · attribute · `make_model_tuple` — `model._meta.app_label`
3930. `django/db/utils.py:189:16` · attribute · `ConnectionHandler.databases` — `self.settings`
3931. `django/forms/boundfield.py:92:12` · attribute · `BoundField.as_widget` — `self.field.localize`
3932. `django/forms/fields.py:189:21` · attribute · `Field.run_validators` — `self.empty_values`
3933. `django/forms/forms.py:229:16` · attribute · `BaseForm.template_name` — `self.renderer.form_template_name`
3934. `django/forms/formsets.py:346:16` · attribute · `BaseFormSet.get_deletion_widget` — `cls.deletion_widget`
3935. `django/forms/models.py:59:20` · attribute · `construct_instance` — `form.cleaned_data`
3936. `django/forms/renderers.py:43:50` · attribute · `EngineMixin.engine` — `self.backend.app_dirname`
3937. `django/forms/utils.py:77:12` · attribute · `RenderableFieldMixin.__str__` — `self.field.show_hidden_initial`
3938. `django/forms/widgets.py:495:12` · attribute · `FileInput.__init__` — `self.allow_multiple_selected`
3939. `django/http/request.py:355:6` · attribute · `HttpRequest.upload_handlers` — `upload_handlers.setter`
3940. `django/http/response.py:646:32` · attribute · `HttpResponseRedirectBase.__init__` — `self.status_code_preserve_request`
3941. `django/middleware/cache.py:94:12` · attribute · `UpdateCacheMiddleware.process_response` — `response.streaming`
3942. `django/middleware/clickjacking.py:34:9` · attribute · `XFrameOptionsMiddleware.process_response` — `response.headers`
3943. `django/middleware/common.py:86:31` · attribute · `CommonMiddleware.get_full_path_with_slash` — `request.method`
3944. `django/middleware/csrf.py:106:25` · attribute · `get_token` — `request.META`
3945. `django/middleware/gzip.py:33:12` · attribute · `GZipMiddleware.process_response` — `response.streaming`
3946. `django/middleware/http.py:17:12` · attribute · `ConditionalGetMiddleware.process_response` — `request.method`
3947. `django/middleware/locale.py:28:65` · attribute · `LocaleMiddleware.process_request` — `request.path_info`
3948. `django/middleware/security.py:44:13` · attribute · `SecurityMiddleware.process_response` — `response.headers`
3949. `django/template/autoreload.py:56:8` · attribute · `template_changed` — `file_path.suffix`
3950. `django/template/backends/django.py:37:17` · attribute · `DjangoTemplates._check_string_if_invalid_is_string` — `self.engine.string_if_invalid`
3951. `django/template/backends/jinja2.py:98:14` · attribute · `get_exception_info` — `exception.lineno`
3952. `django/template/base.py:1058:8` · attribute · `render_value_in_context` — `context.autoescape`
3953. `django/template/context.py:256:22` · attribute · `RequestContext.bind_template` — `template.engine.template_context_processors`
3954. `django/template/defaulttags.py:869:8` · attribute · `do_for` — `token.contents`
3955. `django/template/engine.py:62:25` · attribute · `Engine.__init__` — `self.default_builtins`
3956. `django/template/library.py:328:12` · attribute · `SimpleNode.render` — `context.autoescape`
3957. `django/template/loader_tags.py:76:26` · attribute · `BlockNode.super` — `self.context.render_context`
3958. `django/template/loaders/cached.py:60:38` · attribute · `Loader.get_template` — `self.engine.debug`
3959. `django/template/loaders/filesystem.py:18:56` · attribute · `Loader.get_dirs` — `self.engine.dirs`
3960. `django/template/loaders/locmem.py:17:40` · attribute · `Loader.get_contents` — `origin.name`
3961. `django/template/response.py:63:21` · attribute · `SimpleTemplateResponse.__getstate__` — `self.rendering_attrs`
3962. `django/template/smartif.py:207:21` · attribute · `IfParser.expression` — `self.current_token.lbp`
3963. `django/templatetags/cache.py:21:61` · attribute · `CacheNode.render` — `self.expire_time_var.var`
3964. `django/templatetags/i18n.py:562:11` · attribute · `do_block_translate` — `parser.tokens`
3965. `django/templatetags/static.py:117:12` · attribute · `StaticNode.render` — `context.autoescape`
3966. `django/test/client.py:146:12` · attribute · `conditional_content_removal` — `response.streaming`
3967. `django/test/html.py:220:24` · attribute · `Parser.format_position` — `position.lineno`
3968. `django/test/runner.py:62:12` · attribute · `DebugSQLTextTestResult.stopTest` — `self.showAll`
3969. `django/test/selenium.py:84:12` · attribute · `SeleniumTestCaseBase.create_options` — `self.headless`
3970. `django/test/testcases.py:230:12` · attribute · `SimpleTestCase.setUpClass` — `cls._overridden_settings`
3971. `django/test/utils.py:383:46` · attribute · `get_runner` — `settings.TEST_RUNNER`
3972. `django/urls/resolvers.py:65:20` · attribute · `ResolverMatch.__init__` — `func.view_class`
3973. `django/utils/archive.py:70:28` · attribute · `Archive._archive_cls` — `file.name`
3974. `django/utils/autoreload.py:458:20` · attribute · `WatchmanReloader._watch_root` — `root.parent`
3975. `django/utils/cache.py:100:5` · attribute · `patch_cache_control` — `response.headers`
3976. `django/utils/connection.py:41:35` · attribute · `BaseConnectionHandler.__init__` — `self.thread_critical`
3977. `django/utils/decorators.py:148:61` · attribute · `make_middleware_decorator._make_decorator._decorator._post_process_request` — `response.render`
3978. `django/utils/deprecation.py:60:35` · attribute · `RenameMethodsBase.__new__` — `cls.renamed_methods`
3979. `django/utils/encoding.py:15:13` · attribute · `DjangoUnicodeDecodeError.__str__` — `self.object`
3980. `django/utils/feedgenerator.py:311:24` · attribute · `RssFeed.rss_attributes` — `self._version`
3981. `django/utils/functional.py:410:25` · attribute · `SimpleLazyObject.__repr__` — `self._setupfunc`
3982. `django/utils/html.py:406:23` · attribute · `Urlizer.trailing_punctuation_chars_has_semicolon` — `self.trailing_punctuation_chars`
3983. `django/utils/log.py:103:23` · attribute · `AdminEmailHandler.emit` — `record.request`
3984. `django/utils/text.py:141:19` · attribute · `TruncateHTMLParser.handle_data` — `self.TruncationCompleted`
3985. `django/utils/translation/reloader.py:27:8` · attribute · `translation_file_changed` — `file_path.suffix`
3986. `django/utils/translation/trans_real.py:262:12` · attribute · `DjangoTranslation.merge` — `other._fallback`
3987. `django/utils/tree.py:25:39` · attribute · `Node.__init__` — `self.default`
3988. `django/views/debug.py:99:22` · attribute · `get_caller` — `request.resolver_match`
3989. `django/views/decorators/http.py:128:16` · attribute · `condition.decorator._post_process_request` — `request.method`
3990. `django/views/defaults.py:59:31` · attribute · `page_not_found` — `request.path`
3991. `django/views/generic/base.py:246:12` · attribute · `RedirectView.get_redirect_url` — `self.url`
3992. `django/views/generic/dates.py:32:16` · attribute · `YearMixin.get_year_format` — `self.year_format`
3993. `django/views/generic/detail.py:81:16` · attribute · `SingleObjectMixin.get_slug_field` — `self.slug_field`
3994. `django/views/generic/edit.py:27:16` · attribute · `FormMixin.get_prefix` — `self.prefix`
3995. `django/views/generic/list.py:51:16` · attribute · `MultipleObjectMixin.get_ordering` — `self.ordering`
3996. `django/views/i18n.py:57:8` · attribute · `set_language` — `request.method`
3997. `django/apps/registry.py:432:15` · attribute · `Apps.do_pending_operations` — `model._meta.app_label`
3998. `django/conf/__init__.py:259:30` · attribute · `UserSettingsHolder.is_overridden` — `self._deleted`
3999. `django/contrib/admin/actions.py:81:27` · attribute · `delete_selected` — `modeladmin.admin_site.name`
4000. `django/contrib/admin/checks.py:322:12` · attribute · `BaseModelAdminChecks._check_fields` — `obj.fields`
4001. `django/contrib/admin/filters.py:215:40` · attribute · `FieldListFilter.create` — `cls._field_list_filters`
4002. `django/contrib/admin/forms.py:24:17` · attribute · `AdminAuthenticationForm.confirm_login_allowed` — `self.error_messages`
4003. `django/contrib/admin/helpers.py:363:21` · attribute · `InlineAdminFormSet.__iter__` — `self.formset.extra_forms`
4004. `django/contrib/admin/models.py:159:16` · attribute · `LogEntry.is_addition` — `self.action_flag`
4005. `django/contrib/admin/options.py:390:16` · attribute · `BaseModelAdmin.get_exclude` — `self.exclude`
4006. `django/contrib/admin/sites.py:207:16` · attribute · `AdminSite.has_permission` — `request.user.is_active`
4007. `django/contrib/admin/templatetags/admin_list.py:325:8` · attribute · `results` — `cl.formset`
4008. `django/contrib/admin/templatetags/admin_urls.py:13:49` · attribute · `admin_urlname` — `value.model_name`
4009. `django/contrib/admin/tests.py:182:40` · attribute · `AdminSeleniumTestCase.assertCountSeleniumElements` — `self.selenium`
4010. `django/contrib/admin/utils.py:560:20` · attribute · `construct_change_message` — `form.changed_data`
4011. `django/contrib/admin/views/autocomplete.py:80:25` · attribute · `AutocompleteJsonView.process_request` — `request.GET`
4012. `django/contrib/admin/views/main.py:154:27` · attribute · `ChangeList.__init__` — `self.lookup_opts.pk.attname`
4013. `django/contrib/admin/widgets.py:181:28` · attribute · `ForeignKeyRawIdWidget.base_url_parameters` — `self.rel.limit_choices_to`
4014. `django/contrib/admindocs/middleware.py:29:17` · attribute · `XViewMiddleware.process_view` — `request.user.is_active`
4015. `django/contrib/admindocs/utils.py:25:17` · attribute · `get_view_name` — `view_func.view_class`
4016. `django/contrib/admindocs/views.py:190:16` · attribute · `ViewDetailView.get_context_data` — `self.kwargs`
4017. `django/contrib/auth/__init__.py:384:31` · attribute · `get_permission_codename` — `opts.model_name`
4018. `django/contrib/auth/admin.py:35:12` · attribute · `GroupAdmin.formfield_for_manytomany` — `db_field.name`
4019. `django/contrib/auth/backends.py:110:38` · attribute · `ModelBackend._get_permissions` — `user_obj.is_anonymous`
4020. `django/contrib/auth/base_user.py:157:20` · attribute · `AbstractBaseUser.get_email_field_name` — `cls.EMAIL_FIELD`
4021. `django/contrib/auth/forms.py:248:12` · attribute · `BaseUserCreationForm.__init__` — `self._meta.model.USERNAME_FIELD`
4022. `django/contrib/auth/hashers.py:219:12` · attribute · `BasePasswordHasher._load_library` — `self.library`
4023. `django/contrib/auth/management/__init__.py:68:17` · attribute · `create_permissions` — `app_config.label`
4024. `django/contrib/auth/management/commands/createsuperuser.py:96:30` · attribute · `Command.handle` — `self.username_field.verbose_name`
4025. `django/contrib/auth/middleware.py:73:58` · attribute · `LoginRequiredMiddleware.get_redirect_field_name` — `self.redirect_field_name`
4026. `django/contrib/auth/mixins.py:44:16` · attribute · `AccessMixin.get_redirect_field_name` — `self.redirect_field_name`
4027. `django/contrib/auth/models.py:510:16` · attribute · `AbstractUser.get_short_name` — `self.first_name`
4028. `django/contrib/auth/tokens.py:69:38` · attribute · `PasswordResetTokenGenerator.check_token` — `self.secret_fallbacks`
4029. `django/contrib/auth/views.py:103:29` · attribute · `LoginView.get_form_kwargs` — `self.request`
4030. `django/contrib/contenttypes/admin.py:113:22` · attribute · `GenericInlineModelAdmin.get_formset` — `self.can_delete`
4031. `django/contrib/contenttypes/fields.py:378:18` · attribute · `GenericRelation._check_generic_foreign_key_existence` — `self.remote_field.model`
4032. `django/contrib/contenttypes/forms.py:22:16` · attribute · `BaseGenericInlineFormSet.__init__` — `self.model._meta`
4033. `django/contrib/contenttypes/management/__init__.py:14:14` · attribute · `RenameContentType._rename` — `schema_editor.connection.alias`
4034. `django/contrib/contenttypes/models.py:28:21` · attribute · `ContentTypeManager._get_opts` — `model._meta.concrete_model`
4035. `django/contrib/flatpages/forms.py:44:15` · attribute · `FlatpageForm.clean_url` — `self.cleaned_data`
4036. `django/contrib/flatpages/middleware.py:12:38` · attribute · `FlatpageFallbackMiddleware.process_response` — `request.path_info`
4037. `django/contrib/flatpages/models.py:38:40` · attribute · `FlatPage.__str__` — `self.title`
4038. `django/contrib/flatpages/views.py:55:8` · attribute · `render_flatpage` — `f.registration_required`
4039. `django/contrib/gis/admin/options.py:12:13` · attribute · `GeoModelAdminMixin.formfield_for_dbfield` — `db_field.dim`
4040. `django/contrib/gis/db/backends/base/features.py:87:16` · attribute · `BaseSpatialFeatures.supports_isvalid_lookup` — `self.has_IsValid_function`
4041. `django/contrib/gis/db/backends/base/models.py:30:51` · attribute · `SpatialRefSysMixin.srs` — `self.proj4text`
4042. `django/contrib/gis/db/backends/base/operations.py:136:14` · attribute · `BaseSpatialOperations.get_geom_placeholder` — `self.connection.features.has_spatialrefsys_table`
4043. `django/contrib/gis/db/backends/mysql/operations.py:36:12` · attribute · `MySQLOperations.collect` — `self.connection.features.supports_collect_aggr`
4044. `django/contrib/gis/db/backends/mysql/schema.py:24:30` · attribute · `MySQLGISSchemaEditor.quote_value` — `self.connection.ops.Adapter`
4045. `django/contrib/gis/db/backends/oracle/adapter.py:31:20` · attribute · `OracleSpatialAdapter._polygon_must_be_fixed` — `poly.empty`
4046. `django/contrib/gis/db/backends/oracle/models.py:29:40` · attribute · `OracleGeometryColumns.__str__` — `self.table_name`
4047. `django/contrib/gis/db/backends/oracle/operations.py:235:22` · attribute · `OracleOperations.get_geometry_converter` — `expression.output_field.geom_class`
4048. `django/contrib/gis/db/backends/oracle/schema.py:44:49` · attribute · `OracleGISSchemaEditor._field_indexes_sql` — `field.spatial_index`
4049. `django/contrib/gis/db/backends/postgis/base.py:65:20` · attribute · `postgis_adapters.BaseDumper.get_key` — `obj.is_geometry`
4050. `django/contrib/gis/db/backends/postgis/introspection.py:65:44` · attribute · `PostGISIntrospection.get_geometry_type` — `description.type_code`
4051. `django/contrib/gis/db/backends/postgis/models.py:30:13` · attribute · `PostGISGeometryColumns.__str__` — `self.f_table_name`
4052. `django/contrib/gis/db/backends/postgis/operations.py:46:20` · attribute · `PostGISOperator.check_raster` — `lookup.rhs_params`
4053. `django/contrib/gis/db/backends/postgis/pgraster.py:111:9` · attribute · `to_pgraster` — `rast.scale.x`
4054. `django/contrib/gis/db/backends/postgis/schema.py:85:54` · attribute · `PostGISSchemaEditor._alter_field` — `old_field.spatial_index`
4055. `django/contrib/gis/db/backends/spatialite/models.py:28:13` · attribute · `SpatialiteGeometryColumns.__str__` — `self.f_table_name`
4056. `django/contrib/gis/db/backends/spatialite/operations.py:134:27` · attribute · `SpatiaLiteOperations.get_distance` — `self.connection`
4057. `django/contrib/gis/db/backends/spatialite/schema.py:95:22` · attribute · `SpatialiteSchemaEditor.delete_model` — `model._meta.local_fields`
4058. `django/contrib/gis/db/backends/utils.py:26:45` · attribute · `SpatialOperator.as_sql` — `lookup.sql_template`
4059. `django/contrib/gis/db/models/aggregates.py:44:54` · attribute · `GeoAggregate.as_oracle` — `self.filter`
4060. `django/contrib/gis/db/models/fields.py:48:13` · attribute · `get_srid_info` — `connection.alias`
4061. `django/contrib/gis/db/models/functions.py:515:24` · attribute · `Perimeter.as_postgresql` — `connection.ops.perimeter3d`
4062. `django/contrib/gis/db/models/lookups.py:68:13` · attribute · `GISLookup.process_rhs` — `self.lhs.output_field`
4063. `django/contrib/gis/db/models/proxy.py:83:27` · attribute · `SpatialProxy.__set__` — `self.field.attname`
4064. `django/contrib/gis/forms/fields.py:39:21` · attribute · `GeometryField.to_python` — `self.empty_values`
4065. `django/contrib/gis/forms/widgets.py:100:16` · attribute · `OpenLayersWidget.serialize` — `value.json`
4066. `django/contrib/gis/gdal/datasource.py:78:35` · attribute · `DataSource.__init__` — `self.ptr_type`
4067. `django/contrib/gis/gdal/feature.py:73:35` · attribute · `Feature.layer_name` — `self._layer._ldefn`
4068. `django/contrib/gis/gdal/field.py:70:43` · attribute · `Field.as_string` — `self._feat.encoding`
4069. `django/contrib/gis/gdal/geometries.py:380:51` · attribute · `OGRGeometry.geos` — `self.srid`
4070. `django/contrib/gis/gdal/layer.py:109:32` · attribute · `Layer.name` — `self._ds.encoding`
4071. `django/contrib/gis/gdal/raster/source.py:541:33` · attribute · `GDALRaster.info` — `self.ptr`
4072. `django/contrib/gis/gdal/srs.py:357:45` · attribute · `CoordTransform.__init__` — `target._ptr`
4073. `django/contrib/gis/geoip2.py:95:25` · attribute · `GeoIP2.__init__` — `self.cache_options`
4074. `django/contrib/gis/geos/collections.py:58:39` · attribute · `GeometryCollection._create_collection` — `self._typeid`
4075. `django/contrib/gis/geos/geometry.py:191:12` · attribute · `GEOSGeometryBase.coord_seq` — `self.has_cs`
4076. `django/contrib/gis/geos/linestring.py:115:16` · attribute · `LineString._set_list` — `self._cs.hasz`
4077. `django/contrib/gis/geos/mutable_list.py:259:12` · attribute · `ListMixin._set_slice` — `index.step`
4078. `django/contrib/gis/geos/point.py:103:12` · attribute · `Point.__len__` — `self.hasz`
4079. `django/contrib/gis/geos/prototypes/io.py:143:9` · attribute · `IOBase.__init__` — `self.destructor.func`
4080. `django/contrib/gis/measure.py:74:20` · attribute · `MeasureBase.__getattr__` — `self.UNITS`
4081. `django/contrib/gis/ptr.py:37:12` · attribute · `CPointerBase.__del__` — `self.destructor`
4082. `django/contrib/gis/serializers/geojson.py:47:27` · attribute · `Serializer.get_dump_object` — `self._current`
4083. `django/contrib/gis/utils/layermapping.py:493:12` · attribute · `LayerMapping.verify_geom` — `geom.is_measured`
4084. `django/contrib/gis/utils/srs.py:62:22` · attribute · `add_srs_entry` — `srs.proj4`
4085. `django/contrib/humanize/templatetags/humanize.py:306:50` · attribute · `NaturalTimeFormatter.string_for` — `cls.past_substrings`
4086. `django/contrib/messages/storage/cookie.py:101:41` · attribute · `CookieStorage._get` — `self.cookie_name`
4087. `django/contrib/messages/storage/session.py:40:34` · attribute · `SessionStorage._store` — `self.session_key`
4088. `django/contrib/messages/test.py:10:54` · attribute · `MessagesTestMixin.assertMessages` — `self.assertCountEqual`
4089. `django/contrib/messages/views.py:19:16` · attribute · `SuccessMessageMixin.get_success_message` — `self.success_message`
4090. `django/contrib/postgres/constraints.py:91:46` · attribute · `ExclusionConstraint._get_condition_sql` — `schema_editor.connection`
4091. `django/contrib/postgres/fields/array.py:61:12` · attribute · `ArrayField.check` — `self.base_field.remote_field`
4092. `django/contrib/postgres/fields/hstore.py:35:21` · attribute · `HStoreField.validate` — `self.error_messages`
4093. `django/contrib/postgres/fields/ranges.py:338:16` · attribute · `RangeStartsWith.output_field` — `self.lhs.output_field.base_field`
4094. `django/contrib/postgres/forms/array.py:111:27` · attribute · `SimpleArrayField.has_changed` — `self.empty_values`
4095. `django/contrib/postgres/forms/ranges.py:66:30` · attribute · `BaseRangeField.prepare_value` — `self.range_type`
4096. `django/contrib/postgres/indexes.py:49:16` · attribute · `BloomIndex.__init__` — `self.fields`
4097. `django/contrib/postgres/operations.py:38:32` · attribute · `CreateExtension.database_forwards` — `schema_editor.connection`
4098. `django/contrib/postgres/search.py:182:37` · attribute · `SearchQueryCombinable.__and__` — `self.BITAND`
4099. `django/contrib/postgres/signals.py:37:12` · attribute · `register_type_handlers` — `connection.vendor`
4100. `django/contrib/postgres/utils.py:12:24` · attribute · `prefix_validation_error` — `error.params`
4101. `django/contrib/postgres/validators.py:87:16` · attribute · `RangeMinValueValidator.compare` — `a.lower`
4102. `django/contrib/redirects/models.py:35:47` · attribute · `Redirect.__str__` — `self.new_path`
4103. `django/contrib/sessions/backends/base.py:430:16` · attribute · `SessionBase.cycle_key` — `self._session`
4104. `django/contrib/sessions/backends/cache.py:82:12` · attribute · `SessionStore.save` — `self.session_key`
4105. `django/contrib/sessions/backends/cached_db.py:111:27` · attribute · `SessionStore.delete` — `self.session_key`
4106. `django/contrib/sessions/backends/db.py:176:16` · attribute · `SessionStore.delete` — `self.model.DoesNotExist`
4107. `django/contrib/sessions/backends/signed_cookies.py:14:17` · attribute · `SessionStore.load` — `self.session_key`
4108. `django/contrib/sessions/base_session.py:48:45` · attribute · `AbstractBaseSession.get_decoded` — `self.session_data`
4109. `django/contrib/sessions/middleware.py:30:24` · attribute · `SessionMiddleware.process_response` — `request.session.modified`
4110. `django/contrib/sitemaps/__init__.py:99:16` · attribute · `Sitemap.get_domain` — `site.domain`
4111. `django/contrib/staticfiles/finders.py:218:47` · attribute · `AppDirectoriesFinder.__init__` — `self.source_dir`
4112. `django/contrib/staticfiles/handlers.py:105:43` · attribute · `ASGIStaticFilesHandler.get_response_async` — `request.close`
4113. `django/contrib/staticfiles/storage.py:211:24` · attribute · `HashedFilesMixin.url_converter` — `self.default_template`
4114. `django/contrib/syndication/views.py:175:12` · attribute · `Feed.get_feed` — `self.description_template`
4115. `django/core/cache/backends/db.py:271:29` · attribute · `DatabaseCache._cull` — `cursor.rowcount`
4116. `django/core/cache/backends/filebased.py:111:12` · attribute · `FileBasedCache._cull` — `self._cull_frequency`
4117. `django/core/cache/backends/locmem.py:46:32` · attribute · `LocMemCache._set` — `self._max_entries`
4118. `django/core/cache/backends/memcached.py:182:23` · attribute · `PyMemcacheCache.__init__` — `self._lib.HashClient`
4119. `django/core/cache/backends/redis.py:50:42` · attribute · `RedisCacheClient.__init__` — `self._lib.ConnectionPool`
4120. `django/core/files/base.py:109:16` · attribute · `File.open` — `self.closed`
4121. `django/core/files/storage/filesystem.py:44:12` · attribute · `FileSystemStorage.__init__` — `self.OS_OPEN_FLAGS`
4122. `django/core/files/uploadedfile.py:46:60` · attribute · `UploadedFile.__repr__` — `self.name`
4123. `django/core/files/utils.py:58:20` · attribute · `FileProxyMixin.readable` — `self.file`
4124. `django/core/handlers/asgi.py:330:12` · attribute · `ASGIHandler.send_response` — `response.streaming`
4125. `django/core/handlers/base.py:141:43` · attribute · `BaseHandler.get_response` — `request.close`
4126. `django/core/handlers/wsgi.py:89:53` · attribute · `WSGIRequest.GET` — `self._encoding`
4127. `django/core/mail/backends/smtp.py:167:39` · attribute · `EmailBackend._send` — `email_message.from_email`
4128. `django/core/mail/message.py:363:25` · attribute · `EmailMessage.attach_file` — `path.name`
4129. `django/core/management/base.py:98:8` · attribute · `handle_default_options` — `options.pythonpath`
4130. `django/core/management/commands/inspectdb.py:349:57` · attribute · `Command.get_field_type` — `row.collation`
4131. `django/core/management/commands/loaddata.py:201:13` · attribute · `Command.save_obj` — `obj.object._meta.app_config`
4132. `django/core/management/commands/makemigrations.py:100:52` · attribute · `Command.log_output` — `self.stdout`
4133. `django/core/management/commands/migrate.py:242:54` · attribute · `Command.handle` — `self.style.MIGRATE_LABEL`
4134. `django/core/management/commands/runserver.py:108:25` · attribute · `Command.handle` — `self.default_addr_ipv6`
4135. `django/core/management/commands/shell.py:261:65` · attribute · `Command.handle` — `self.shells`
4136. `django/core/management/commands/showmigrations.py:162:34` · attribute · `Command.show_plan.print_deps` — `node.parents`
4137. `django/core/management/commands/sqlsequencereset.py:29:56` · attribute · `Command.handle_app_config` — `self.style`
4138. `django/core/management/templates.py:182:47` · attribute · `TemplateCommand.handle` — `self.rewrite_template_suffixes`
4139. `django/core/paginator.py:168:19` · attribute · `Paginator.get_elided_page_range` — `self.ELLIPSIS`
4140. `django/core/serializers/base.py:329:13` · attribute · `deserialize_m2m_values` — `field.remote_field.model`
4141. `django/core/serializers/json.py:54:46` · attribute · `Serializer.end_object` — `self.stream`
4142. `django/core/serializers/python.py:122:20` · attribute · `Deserializer.__iter__` — `self.stream`
4143. `django/core/serializers/pyyaml.py:61:33` · attribute · `Serializer.end_serialization` — `self.stream`
4144. `django/core/serializers/xml_serializer.py:154:12` · attribute · `Serializer.handle_m2m_field` — `field.remote_field.through._meta.auto_created`
4145. `django/core/servers/basehttp.py:182:16` · attribute · `WSGIRequestHandler.address_string` — `self.client_address`
4146. `django/core/validators.py:60:39` · attribute · `RegexValidator.__eq__` — `other.regex.pattern`
4147. `django/db/backends/base/base.py:379:16` · attribute · `BaseDatabaseWrapper._savepoint_allowed` — `self.features.uses_savepoints`
4148. `django/db/backends/base/creation.py:339:26` · attribute · `BaseDatabaseCreation.mark_expected_failures_and_skips` — `self.connection.features.django_test_expected_failures`
4149. `django/db/backends/base/features.py:400:16` · attribute · `BaseDatabaseFeatures.supports_explaining_query_execution` — `self.connection.ops.explain_prefix`
4150. `django/db/backends/base/introspection.py:87:67` · attribute · `BaseDatabaseIntrospection.get_migratable_models` — `self.connection.alias`
4151. `django/db/backends/base/operations.py:713:12` · attribute · `BaseDatabaseOperations.subtract_temporals` — `self.connection.features.supports_temporal_subtraction`
4152. `django/db/backends/base/schema.py:34:8` · attribute · `_is_relevant_relation` — `altered_field.primary_key`
4153. `django/db/backends/base/validation.py:22:32` · attribute · `BaseDatabaseValidation.check_field` — `field.model._meta.required_db_features`
4154. `django/db/backends/mysql/base.py:220:25` · attribute · `DatabaseWrapper.get_connection_params` — `self.settings_dict`
4155. `django/db/backends/mysql/compiler.py:26:12` · attribute · `SQLDeleteCompiler.as_sql` — `self.single_alias`
4156. `django/db/backends/mysql/features.py:120:36` · attribute · `DatabaseFeatures.django_test_skips` — `self.connection.sql_mode`
4157. `django/db/backends/mysql/introspection.py:70:12` · attribute · `DatabaseIntrospection.get_field_type` — `description.has_json_constraint`
4158. `django/db/backends/mysql/operations.py:372:24` · attribute · `DatabaseOperations.explain_query_prefix` — `self.connection.features.supports_explain_analyze`
4159. `django/db/backends/mysql/schema.py:229:12` · attribute · `DatabaseSchemaEditor._set_field_new_type` — `field.null`
4160. `django/db/backends/mysql/validation.py:64:12` · attribute · `DatabaseValidation.check_field_type` — `field.db_index`
4161. `django/db/backends/oracle/base.py:431:13` · attribute · `OracleParam.__init__` — `cursor.database.features.supports_boolean_expr_in_select_clause`
4162. `django/db/backends/oracle/client.py:23:37` · attribute · `DatabaseClient.settings_to_cmd_args_env` — `cls.wrapper_name`
4163. `django/db/backends/oracle/creation.py:22:44` · attribute · `DatabaseCreation._maindb_connection` — `self.connection.alias`
4164. `django/db/backends/oracle/features.py:127:12` · attribute · `DatabaseFeatures.django_test_skips` — `self.connection.oracle_version`
4165. `django/db/backends/oracle/introspection.py:54:46` · attribute · `DatabaseIntrospection.get_field_type` — `description.is_json`
4166. `django/db/backends/oracle/operations.py:334:21` · attribute · `DatabaseOperations.last_executed_query` — `cursor.statement`
4167. `django/db/backends/oracle/schema.py:129:38` · attribute · `DatabaseSchemaEditor._alter_field_type_workaround` — `self.connection`
4168. `django/db/backends/oracle/validation.py:9:53` · attribute · `DatabaseValidation.check_field_type` — `self.connection._limited_data_types`
4169. `django/db/backends/postgresql/base.py:353:25` · attribute · `DatabaseWrapper._configure_timezone` — `self.timezone_name`
4170. `django/db/backends/postgresql/compiler.py:67:35` · attribute · `SQLInsertCompiler.assemble_as_sql` — `self.connection`
4171. `django/db/backends/postgresql/features.py:150:16` · attribute · `DatabaseFeatures.is_postgresql_15` — `self.connection.pg_version`
4172. `django/db/backends/postgresql/introspection.py:45:13` · attribute · `DatabaseIntrospection.get_field_type` — `description.default`
4173. `django/db/backends/postgresql/operations.py:308:16` · attribute · `DatabaseOperations.last_executed_query` — `self.connection.features.uses_server_side_binding`
4174. `django/db/backends/postgresql/schema.py:123:12` · attribute · `DatabaseSchemaEditor._using_sql` — `new_field.generated`
4175. `django/db/backends/sqlite3/base.py:202:16` · attribute · `DatabaseWrapper.get_database_version` — `self.Database.sqlite_version_info`
4176. `django/db/backends/sqlite3/creation.py:22:66` · attribute · `DatabaseCreation._get_test_db_name` — `self.connection.alias`
4177. `django/db/backends/sqlite3/introspection.py:99:12` · attribute · `DatabaseIntrospection.get_table_description` — `self.connection.features.can_introspect_json_field`
4178. `django/db/backends/sqlite3/operations.py:424:17` · attribute · `DatabaseOperations.on_conflict_suffix_sql` — `self.connection.features.supports_update_conflicts_with_target`
4179. `django/db/backends/sqlite3/schema.py:195:19` · attribute · `DatabaseSchemaEditor._remake_table` — `model._meta.indexes`
4180. `django/db/backends/utils.py:38:14` · attribute · `CursorWrapper.__iter__` — `self.db.wrap_database_errors`
4181. `django/db/migrations/autodetector.py:1460:21` · attribute · `MigrationAutodetector._constraint_should_be_dropped_and_recreated` — `new_constraint.non_db_attrs`
4182. `django/db/migrations/executor.py:349:32` · attribute · `MigrationExecutor.detect_soft_applied` — `self.connection.features.ignores_table_name_case`
4183. `django/db/migrations/loader.py:217:22` · attribute · `MigrationLoader.add_external_dependencies` — `migration.run_before`
4184. `django/db/migrations/migration.py:115:44` · attribute · `Migration.apply` — `schema_editor.collected_sql`
4185. `django/db/migrations/operations/base.py:104:12` · attribute · `Operation.formatted_description` — `self.category`
4186. `django/db/migrations/operations/fields.py:263:17` · attribute · `AlterField.reduce` — `self.field.db_column`
4187. `django/db/migrations/operations/models.py:96:37` · attribute · `CreateModel.database_forwards` — `schema_editor.connection.alias`
4188. `django/db/migrations/operations/special.py:196:23` · attribute · `RunPython.database_forwards` — `from_state.apps`
4189. `django/db/migrations/questioner.py:243:43` · attribute · `InteractiveMigrationQuestioner.ask_rename_model` — `old_model_state.name`
4190. `django/db/migrations/recorder.py:66:27` · attribute · `MigrationRecorder.has_table` — `self.Migration._meta.db_table`
4191. `django/db/migrations/serializer.py:372:9` · attribute · `Serializer.register` — `cls._registry`
4192. `django/db/migrations/state.py:490:24` · attribute · `ProjectState.resolve_model_field_relations` — `field.remote_field`
4193. `django/db/migrations/utils.py:50:12` · attribute · `resolve_relation` — `model._meta.app_label`
4194. `django/db/migrations/writer.py:148:27` · attribute · `MigrationWriter.as_string` — `self.migration.dependencies`
4195. `django/db/models/aggregates.py:38:29` · attribute · `Aggregate.__init__` — `self.allow_distinct`
4196. `django/db/models/base.py:2550:15` · attribute · `method_get_order` — `ordered_obj._meta.pk.name`
4197. `django/db/models/constraints.py:390:32` · attribute · `UniqueConstraint._check` — `model._meta.required_db_features`
4198. `django/db/models/deletion.py:49:30` · attribute · `RESTRICT` — `field.remote_field.model`
4199. `django/db/models/enums.py:17:24` · attribute · `ReprEnum.__str__` — `self.value`
4200. `django/db/models/expressions.py:822:12` · attribute · `DurationExpression.as_sql` — `connection.features.has_native_duration_field`
4201. `django/db/models/fields/__init__.py:2357:12` · attribute · `PositiveIntegerRelDbTypeMixin.rel_db_type` — `connection.features.related_fields_match_type`
4202. `django/db/models/fields/composite.py:95:22` · attribute · `CompositePrimaryKey.contribute_to_class` — `self.attname`
4203. `django/db/models/fields/files.py:343:22` · attribute · `FileField.contribute_to_class` — `self.attname`
4204. `django/db/models/fields/generated.py:64:21` · attribute · `GeneratedField.generated_sql` — `connection.features.supports_boolean_expr_in_select_clause`
4205. `django/db/models/fields/json.py:340:12` · attribute · `JSONExact.as_oracle` — `connection.features.supports_primitives_in_json_field`
4206. `django/db/models/fields/mixins.py:59:17` · attribute · `CheckFieldDefaultMixin._check_default` — `self.default`
4207. `django/db/models/fields/related.py:1319:13` · attribute · `create_many_to_many_intermediary_model` — `klass._meta.model_name`
4208. `django/db/models/fields/related_descriptors.py:101:10` · attribute · `_filter_prefetch_queryset` — `queryset._db`
4209. `django/db/models/fields/related_lookups.py:108:16` · attribute · `RelatedLookupMixin.get_prep_lookup` — `self.prepare_rhs`
4210. `django/db/models/fields/reverse_related.py:231:16` · attribute · `ForeignObjectRel.get_accessor_name` — `model._meta`
4211. `django/db/models/fields/tuple_lookups.py:323:15` · attribute · `TupleIn.process_rhs` — `self.lhs`
4212. `django/db/models/functions/datetime.py:54:40` · attribute · `Extract.as_sql` — `self.lhs`
4213. `django/db/models/functions/json.py:13:16` · attribute · `JSONArray.as_sql` — `connection.features.supports_json_field`
4214. `django/db/models/functions/math.py:117:24` · attribute · `Log.as_sqlite` — `connection.ops`
4215. `django/db/models/functions/text.py:266:18` · attribute · `Reverse.as_oracle` — `connection.features.bare_select_suffix`
4216. `django/db/models/indexes.py:115:16` · attribute · `Index.create_sql` — `schema_editor.connection.features.supports_index_column_ordering`
4217. `django/db/models/lookups.py:199:16` · attribute · `Lookup.select_format` — `compiler.connection.features.supports_boolean_expr_in_select_clause`
4218. `django/db/models/manager.py:190:12` · attribute · `ManagerDescriptor.__get__` — `cls._meta.abstract`
4219. `django/db/models/options.py:260:32` · attribute · `Options._get_default_pk_class` — `self.app_config._is_default_auto_field_overridden`
4220. `django/db/models/query.py:575:12` · attribute · `QuerySet.aggregate` — `self.query.distinct_fields`
4221. `django/db/models/query_utils.py:204:12` · attribute · `Q.deconstruct` — `self.negated`
4222. `django/db/models/sql/compiler.py:202:12` · attribute · `SQLCompiler.collapse_group_by` — `self.connection.features.allows_group_by_selected_pks`
4223. `django/db/models/sql/datastructures.py:97:15` · attribute · `Join.as_sql` — `connection.ops.quote_name`
4224. `django/db/models/sql/query.py:1358:12` · attribute · `Query.check_related_objects` — `field.is_relation`
4225. `django/db/models/sql/where.py:125:12` · attribute · `WhereNode.as_sql` — `self.connector`
4226. `django/db/models/utils.py:18:50` · attribute · `make_model_tuple` — `model._meta.model_name`
4227. `django/db/utils.py:251:16` · attribute · `ConnectionRouter.allow_relation` — `obj1._state.db`
4228. `django/forms/boundfield.py:144:12` · attribute · `BoundField.value` — `self.form.is_bound`
4229. `django/forms/fields.py:271:50` · attribute · `Field._clean_bound_field` — `bf.data`
4230. `django/forms/forms.py:108:27` · attribute · `BaseForm.__init__` — `self.field_order`
4231. `django/forms/formsets.py:350:16` · attribute · `BaseFormSet.get_ordering_widget` — `cls.ordering_widget`
4232. `django/forms/models.py:439:16` · attribute · `BaseModelForm.clean` — `self.cleaned_data`
4233. `django/forms/utils.py:53:37` · attribute · `RenderableMixin.render` — `self.template_name`
4234. `django/forms/widgets.py:508:18` · attribute · `FileInput.value_from_datadict` — `files.get`
4235. `django/http/request.py:528:30` · attribute · `HttpHeaders.parse_header_name` — `cls.HTTP_PREFIX`
4236. `django/http/response.py:647:51` · attribute · `HttpResponseRedirectBase.__init__` — `self.allowed_schemes`
4237. `django/middleware/cache.py:101:17` · attribute · `UpdateCacheMiddleware.process_response` — `response.cookies`
4238. `django/middleware/common.py:107:12` · attribute · `CommonMiddleware.process_response` — `response.status_code`
4239. `django/middleware/csrf.py:214:13` · attribute · `CsrfViewMiddleware._reject` — `request.path`
4240. `django/middleware/gzip.py:34:16` · attribute · `GZipMiddleware.process_response` — `response.is_async`
4241. `django/middleware/locale.py:48:13` · attribute · `LocaleMiddleware.process_response` — `response.status_code`
4242. `django/template/autoreload.py:59:28` · attribute · `template_changed` — `file_path.parents`
4243. `django/template/backends/django.py:28:30` · attribute · `DjangoTemplates.__init__` — `self.dirs`
4244. `django/template/backends/jinja2.py:99:14` · attribute · `get_exception_info` — `exception.source`
4245. `django/template/base.py:183:12` · attribute · `Template.compile_nodelist` — `self.engine.debug`
4246. `django/template/defaulttags.py:1196:22` · attribute · `querystring` — `context.request.GET`
4247. `django/template/library.py:376:13` · attribute · `InclusionNode.render` — `context.render_context`
4248. `django/template/loader_tags.py:297:39` · attribute · `do_extends` — `parser.origin.template_name`
4249. `django/template/loaders/filesystem.py:22:23` · attribute · `Loader.get_contents` — `origin.name`
4250. `django/templatetags/cache.py:35:65` · attribute · `CacheNode.render` — `self.cache_name.var`
4251. `django/templatetags/i18n.py:178:25` · attribute · `BlockTranslateNode.render` — `context.template.engine.string_if_invalid`
4252. `django/test/client.py:150:8` · attribute · `conditional_content_removal` — `request.method`
4253. `django/test/html.py:220:41` · attribute · `Parser.format_position` — `position.offset`
4254. `django/test/runner.py:871:39` · attribute · `DiscoverRunner.load_with_patterns` — `self.test_loader.testNamePatterns`
4255. `django/test/selenium.py:94:12` · attribute · `SeleniumTestCaseBase.create_webdriver` — `self.selenium_hub`
4256. `django/test/testcases.py:232:12` · attribute · `SimpleTestCase.setUpClass` — `cls._modified_settings`
4257. `django/test/utils.py:678:21` · attribute · `compare_xml.first_node` — `document.childNodes`
4258. `django/utils/autoreload.py:504:25` · attribute · `WatchmanReloader._subscribe_dir` — `directory.parent`
4259. `django/utils/cache.py:120:35` · attribute · `set_response_etag` — `response.content`
4260. `django/utils/connection.py:15:42` · attribute · `ConnectionProxy.__getattr__` — `self._alias`
4261. `django/utils/deprecation.py:133:17` · attribute · `MiddlewareMixin.__acall__` — `self.process_request`
4262. `django/utils/feedgenerator.py:432:30` · attribute · `Atom1Feed.root_attributes` — `self.ns`
4263. `django/utils/html.py:424:37` · attribute · `Urlizer.trim_punctuation` — `self.wrapping_punctuation`
4264. `django/utils/log.py:241:12` · attribute · `log_response` — `response.status_code`
4265. `django/utils/text.py:205:45` · attribute · `Truncator.chars` — `self._wrapped`
4266. `django/utils/translation/trans_real.py:570:44` · attribute · `get_language_from_request` — `request.path_info`
4267. `django/utils/tree.py:36:43` · attribute · `Node.create` — `cls.default`
4268. `django/views/debug.py:133:24` · attribute · `SafeExceptionReporterFilter.cleanse_setting` — `self.cleansed_substitute`
4269. `django/views/decorators/http.py:43:25` · attribute · `require_http_methods.decorator.inner` — `request.path`
4270. `django/views/generic/base.py:32:12` · attribute · `ContextMixin.get_context_data` — `self.extra_context`
4271. `django/views/generic/dates.py:82:16` · attribute · `MonthMixin.get_month_format` — `self.month_format`
4272. `django/views/generic/detail.py:85:12` · attribute · `SingleObjectMixin.get_context_object_name` — `self.context_object_name`
4273. `django/views/generic/edit.py:31:16` · attribute · `FormMixin.get_form_class` — `self.form_class`
4274. `django/views/generic/list.py:61:22` · attribute · `MultipleObjectMixin.paginate_queryset` — `self.page_kwarg`
4275. `django/views/i18n.py:116:39` · attribute · `JavaScriptCatalog.get` — `self.domain`
4276. `django/contrib/admin/actions.py:78:18` · attribute · `delete_selected` — `modeladmin.media`
4277. `django/contrib/admin/checks.py:355:12` · attribute · `BaseModelAdminChecks._check_fieldsets` — `obj.fieldsets`
4278. `django/contrib/admin/filters.py:380:12` · attribute · `BooleanFieldListFilter.choices` — `self.field.null`
4279. `django/contrib/admin/forms.py:26:37` · attribute · `AdminAuthenticationForm.confirm_login_allowed` — `self.username_field.verbose_name`
4280. `django/contrib/admin/helpers.py:386:22` · attribute · `InlineAdminFormSet.fields` — `self.formset.empty_form`
4281. `django/contrib/admin/models.py:172:12` · attribute · `LogEntry.get_change_message` — `self.change_message`
4282. `django/contrib/admin/options.py:396:12` · attribute · `BaseModelAdmin.get_fields` — `self.fields`
4283. `django/contrib/admin/sites.py:207:43` · attribute · `AdminSite.has_permission` — `request.user.is_staff`
4284. `django/contrib/admin/templatetags/admin_list.py:42:13` · attribute · `paginator_number` — `cl.paginator.ELLIPSIS`
4285. `django/contrib/admin/tests.py:49:40` · attribute · `AdminSeleniumTestCase.wait_for_and_switch_to_popup` — `self.selenium.window_handles`
4286. `django/contrib/admin/utils.py:281:15` · attribute · `model_ngettext` — `obj.model`
4287. `django/contrib/admin/views/main.py:350:12` · attribute · `ChangeList._get_default_ordering` — `self.model_admin.ordering`
4288. `django/contrib/admin/widgets.py:318:20` · attribute · `RelatedFieldWidgetWrapper.get_context` — `self.rel.model._meta`
4289. `django/contrib/admindocs/middleware.py:29:44` · attribute · `XViewMiddleware.process_view` — `request.user.is_staff`
4290. `django/contrib/admindocs/utils.py:159:17` · attribute · `default_reference_role` — `inliner.document.settings.link_base`
4291. `django/contrib/admindocs/views.py:249:47` · attribute · `ModelDetailView.get_context_data` — `self.request.user`
4292. `django/contrib/auth/__init__.py:176:46` · attribute · `login` — `user.pk`
4293. `django/contrib/auth/admin.py:87:20` · attribute · `UserAdmin.get_fieldsets` — `self.add_fieldsets`
4294. `django/contrib/auth/backends.py:115:16` · attribute · `ModelBackend._get_permissions` — `user_obj.is_superuser`
4295. `django/contrib/auth/base_user.py:37:28` · attribute · `BaseUserManager.get_by_natural_key` — `self.model.USERNAME_FIELD`
4296. `django/contrib/auth/forms.py:248:47` · attribute · `BaseUserCreationForm.__init__` — `self.fields`
4297. `django/contrib/auth/hashers.py:326:36` · attribute · `PBKDF2PasswordHasher.encode` — `self.iterations`
4298. `django/contrib/auth/management/__init__.py:46:12` · attribute · `create_permissions` — `app_config.models_module`
4299. `django/contrib/auth/management/commands/createsuperuser.py:293:12` · attribute · `Command.username_is_unique` — `self.username_field.unique`
4300. `django/contrib/auth/middleware.py:239:23` · attribute · `RemoteUserMiddleware.clean_username` — `request.session`
4301. `django/contrib/auth/mixins.py:25:21` · attribute · `AccessMixin.get_login_url` — `self.login_url`
4302. `django/contrib/auth/models.py:576:16` · attribute · `AnonymousUser.groups` — `self._groups`
4303. `django/contrib/auth/tokens.py:117:16` · attribute · `PasswordResetTokenGenerator._make_hash_value` — `user.last_login`
4304. `django/contrib/auth/views.py:324:12` · attribute · `PasswordResetConfirmView.form_valid` — `self.post_reset_login`
4305. `django/contrib/contenttypes/admin.py:115:25` · attribute · `GenericInlineModelAdmin.get_formset` — `self.ct_field`
4306. `django/contrib/contenttypes/fields.py:433:16` · attribute · `GenericRelation._get_path_info_with_parent` — `self.remote_field.model._meta.concrete_model._meta`
4307. `django/contrib/contenttypes/forms.py:56:16` · attribute · `BaseGenericInlineFormSet.get_default_prefix` — `cls.model._meta`
4308. `django/contrib/contenttypes/management/__init__.py:117:12` · attribute · `create_contenttypes` — `app_config.models_module`
4309. `django/contrib/contenttypes/models.py:32:16` · attribute · `ContentTypeManager._get_from_cache` — `opts.app_label`
4310. `django/contrib/flatpages/forms.py:33:13` · attribute · `FlatpageForm.__init__` — `self.fields`
4311. `django/contrib/flatpages/views.py:55:40` · attribute · `render_flatpage` — `request.user.is_authenticated`
4312. `django/contrib/gis/admin/options.py:14:50` · attribute · `GeoModelAdminMixin.formfield_for_dbfield` — `self.gis_widget_kwargs`
4313. `django/contrib/gis/db/backends/base/features.py:63:32` · attribute · `BaseSpatialFeatures.supports_bbcontains_lookup` — `self.connection.ops.gis_operators`
4314. `django/contrib/gis/db/backends/base/operations.py:143:35` · attribute · `BaseSpatialOperations.check_expression_support` — `self.disallowed_aggregates`
4315. `django/contrib/gis/db/backends/mysql/operations.py:112:16` · attribute · `MySQLOperations.geo_db_type` — `f.geom_type`
4316. `django/contrib/gis/db/backends/mysql/schema.py:29:49` · attribute · `MySQLGISSchemaEditor._field_indexes_sql` — `field.spatial_index`
4317. `django/contrib/gis/db/backends/oracle/models.py:29:57` · attribute · `OracleGeometryColumns.__str__` — `self.column_name`
4318. `django/contrib/gis/db/backends/oracle/operations.py:183:27` · attribute · `OracleOperations.get_distance` — `self.connection`
4319. `django/contrib/gis/db/backends/oracle/schema.py:124:54` · attribute · `OracleGISSchemaEditor._alter_field` — `old_field.spatial_index`
4320. `django/contrib/gis/db/backends/postgis/base.py:134:24` · attribute · `DatabaseWrapper._register_type` — `self._type_infos`
4321. `django/contrib/gis/db/backends/postgis/models.py:31:13` · attribute · `PostGISGeometryColumns.__str__` — `self.f_geometry_column`
4322. `django/contrib/gis/db/backends/postgis/operations.py:49:25` · attribute · `PostGISOperator.check_raster` — `lookup.lhs.field.geom_type`
4323. `django/contrib/gis/db/backends/postgis/pgraster.py:112:9` · attribute · `to_pgraster` — `rast.scale.y`
4324. `django/contrib/gis/db/backends/postgis/schema.py:88:54` · attribute · `PostGISSchemaEditor._alter_field` — `new_field.spatial_index`
4325. `django/contrib/gis/db/backends/spatialite/models.py:29:13` · attribute · `SpatialiteGeometryColumns.__str__` — `self.f_geometry_column`
4326. `django/contrib/gis/db/backends/spatialite/operations.py:140:30` · attribute · `SpatiaLiteOperations.get_distance` — `value.m`
4327. `django/contrib/gis/db/backends/spatialite/schema.py:99:27` · attribute · `SpatialiteSchemaEditor.delete_model` — `self.geometry_tables`
4328. `django/contrib/gis/db/models/aggregates.py:19:40` · attribute · `GeoAggregate.output_field` — `self.source_expressions`
4329. `django/contrib/gis/db/models/fields.py:297:13` · attribute · `GeometryField.contribute_to_class` — `self.attname`
4330. `django/contrib/gis/db/models/functions.py:33:20` · attribute · `GeoFuncMixin.__init__` — `self.source_expressions`
4331. `django/contrib/gis/db/models/lookups.py:76:16` · attribute · `GISLookup.get_rhs_op` — `connection.ops.gis_operators`
4332. `django/contrib/gis/db/models/proxy.py:72:30` · attribute · `SpatialProxy.__set__` — `self.field.srid`
4333. `django/contrib/gis/forms/fields.py:43:24` · attribute · `GeometryField.to_python` — `self.widget`
4334. `django/contrib/gis/forms/widgets.py:106:25` · attribute · `OpenLayersWidget.deserialize` — `self.map_srid`
4335. `django/contrib/gis/gdal/feature.py:58:50` · attribute · `Feature.__eq__` — `other._ptr`
4336. `django/contrib/gis/gdal/geometries.py:130:42` · attribute · `OGRGeometry.__init__` — `self.geom_type.num`
4337. `django/contrib/gis/gdal/srs.py:83:36` · attribute · `SpatialReference.__init__` — `self.ptr_type`
4338. `django/contrib/gis/geos/linestring.py:145:16` · attribute · `LineString.tuple` — `self._cs.tuple`
4339. `django/contrib/gis/geos/mutable_list.py:222:32` · attribute · `ListMixin._rebuild` — `self._minlength`
4340. `django/contrib/gis/geos/point.py:154:16` · attribute · `Point.tuple` — `self._cs.tuple`
4341. `django/contrib/gis/geos/prototypes/io.py:260:40` · attribute · `WKBWriter._handle_empty_point` — `geom.empty`
4342. `django/contrib/gis/measure.py:239:24` · attribute · `MeasureBase.unit_attname` — `cls.UNITS`
4343. `django/contrib/gis/ptr.py:29:48` · attribute · `CPointerBase.ptr` — `self.ptr_type`
4344. `django/contrib/gis/serializers/geojson.py:69:12` · attribute · `Serializer.handle_field` — `field.name`
4345. `django/contrib/gis/utils/layermapping.py:540:16` · attribute · `LayerMapping.geometry_field` — `self.model._meta`
4346. `django/contrib/gis/utils/srs.py:67:28` · attribute · `add_srs_entry` — `srs.wkt`
4347. `django/contrib/humanize/templatetags/humanize.py:324:50` · attribute · `NaturalTimeFormatter.string_for` — `cls.future_substrings`
4348. `django/contrib/messages/storage/cookie.py:22:24` · attribute · `MessageEncoder.default` — `self.message_key`
4349. `django/contrib/messages/test.py:9:46` · attribute · `MessagesTestMixin.assertMessages` — `response.wsgi_request`
4350. `django/contrib/messages/views.py:15:30` · attribute · `SuccessMessageMixin.form_valid` — `self.request`
4351. `django/contrib/postgres/constraints.py:104:13` · attribute · `ExclusionConstraint.constraint_sql` — `self.template`
4352. `django/contrib/postgres/fields/array.py:300:40` · attribute · `ArrayLenTransform.as_sql` — `self.lhs`
4353. `django/contrib/postgres/fields/ranges.py:132:41` · attribute · `RangeField.formfield` — `self.form_field`
4354. `django/contrib/postgres/forms/array.py:200:29` · attribute · `SplitArrayField._remove_trailing_nulls` — `self.base_field.empty_values`
4355. `django/contrib/postgres/forms/ranges.py:29:21` · attribute · `RangeWidget.decompress` — `value.lower`
4356. `django/contrib/postgres/operations.py:136:37` · attribute · `AddIndexConcurrently.database_forwards` — `schema_editor.connection.alias`
4357. `django/contrib/postgres/search.py:20:30` · attribute · `SearchVectorExact.process_rhs` — `self.lhs`
4358. `django/contrib/postgres/signals.py:43:40` · attribute · `register_type_handlers` — `connection.connection`
4359. `django/contrib/postgres/utils.py:22:42` · attribute · `prefix_validation_error` — `error.message`
4360. `django/contrib/sessions/backends/base.py:431:15` · attribute · `SessionBase.cycle_key` — `self.session_key`
4361. `django/contrib/sessions/backends/cache.py:85:20` · attribute · `SessionStore.save` — `self._cache.add`
4362. `django/contrib/sessions/backends/cached_db.py:91:45` · attribute · `SessionStore.save` — `self._session`
4363. `django/contrib/sessions/backends/signed_cookies.py:94:24` · attribute · `SessionStore._get_session_key` — `self.serializer`
4364. `django/contrib/sessions/middleware.py:36:44` · attribute · `SessionMiddleware.process_response` — `request.COOKIES`
4365. `django/contrib/sitemaps/__init__.py:47:12` · attribute · `Sitemap._languages` — `self.languages`
4366. `django/contrib/staticfiles/handlers.py:39:60` · attribute · `StaticFilesHandlerMixin._should_handle` — `self.base_url.netloc`
4367. `django/contrib/staticfiles/storage.py:312:24` · attribute · `HashedFilesMixin.post_process` — `self.max_post_process_passes`
4368. `django/contrib/syndication/views.py:150:22` · attribute · `Feed.get_feed` — `self.language`
4369. `django/core/cache/backends/db.py:131:22` · attribute · `DatabaseCache._base_set` — `self._max_entries`
4370. `django/core/cache/backends/filebased.py:45:41` · attribute · `FileBasedCache._write_content` — `self.pickle_protocol`
4371. `django/core/cache/backends/locmem.py:93:12` · attribute · `LocMemCache._cull` — `self._cull_frequency`
4372. `django/core/cache/backends/memcached.py:48:23` · attribute · `BaseMemcachedCache.get_backend_timeout` — `self.default_timeout`
4373. `django/core/cache/backends/redis.py:60:40` · attribute · `RedisCacheClient.__init__` — `self._lib.connection.DefaultParser`
4374. `django/core/handlers/asgi.py:253:35` · attribute · `ASGIHandler.run_get_response` — `self.chunk_size`
4375. `django/core/handlers/base.py:307:23` · attribute · `BaseHandler.resolve_request` — `request.urlconf`
4376. `django/core/mail/backends/smtp.py:121:16` · attribute · `EmailBackend._close_connection` — `self.fail_silently`
4377. `django/core/mail/message.py:372:46` · attribute · `EmailMessage._create_attachments` — `self.mixed_subtype`
4378. `django/core/management/base.py:158:6` · attribute · `OutputWrapper.style_func` — `style_func.setter`
4379. `django/core/management/commands/inspectdb.py:339:66` · attribute · `Command.get_field_type` — `row.type_code`
4380. `django/core/management/commands/loaddata.py:202:21` · attribute · `Command.save_obj` — `obj.object`
4381. `django/core/management/commands/migrate.py:304:20` · attribute · `Command.handle` — `self.stdout`
4382. `django/core/management/commands/runserver.py:108:70` · attribute · `Command.handle` — `self.default_addr`
4383. `django/core/management/commands/shell.py:204:17` · attribute · `Command.get_namespace` — `self.style.ERROR`
4384. `django/core/management/commands/showmigrations.py:177:50` · attribute · `Command.show_plan` — `self.style.ERROR`
4385. `django/core/management/templates.py:232:61` · attribute · `TemplateCommand.handle` — `self.stderr`
4386. `django/core/paginator.py:137:21` · attribute · `Paginator._check_object_list_is_ordered` — `self.object_list.model`
4387. `django/core/serializers/base.py:368:18` · attribute · `deserialize_fk_value` — `field.remote_field.field_name`
4388. `django/core/serializers/python.py:52:23` · attribute · `Serializer.handle_field` — `field.name`
4389. `django/core/serializers/pyyaml.py:61:73` · attribute · `Serializer.end_serialization` — `self.options`
4390. `django/core/serializers/xml_serializer.py:360:17` · attribute · `Deserializer._handle_m2m_field_node` — `field.remote_field.model`
4391. `django/core/servers/basehttp.py:186:24` · attribute · `WSGIRequestHandler.log_message` — `self.request`
4392. `django/core/validators.py:119:55` · attribute · `DomainNameValidator.__call__` — `self.max_length`
4393. `django/db/backends/base/base.py:721:12` · attribute · `BaseDatabaseWrapper.schema_editor` — `self.SchemaEditorClass`
4394. `django/db/backends/base/creation.py:65:28` · attribute · `BaseDatabaseCreation.create_test_db` — `self.connection.alias`
4395. `django/db/backends/base/features.py:417:16` · attribute · `BaseDatabaseFeatures.allows_group_by_selected_pks_on_model` — `self.allows_group_by_selected_pks`
4396. `django/db/backends/base/operations.py:765:20` · attribute · `BaseDatabaseOperations.window_frame_range_start_end` — `self.connection.features`
4397. `django/db/backends/base/schema.py:38:12` · attribute · `_is_relevant_relation` — `altered_field.name`
4398. `django/db/backends/mysql/base.py:268:12` · attribute · `DatabaseWrapper.init_connection_state` — `self.features.is_sql_auto_is_null_enabled`
4399. `django/db/backends/mysql/compiler.py:24:27` · attribute · `SQLDeleteCompiler.as_sql` — `self.query.group_by`
4400. `django/db/backends/mysql/features.py:130:12` · attribute · `DatabaseFeatures.django_test_skips` — `self.connection.mysql_version`
4401. `django/db/backends/mysql/introspection.py:160:21` · attribute · `DatabaseIntrospection.get_table_description` — `cursor.description`
4402. `django/db/backends/mysql/operations.py:419:58` · attribute · `DatabaseOperations.conditional_expression_supported_in_where_clause` — `expression.conditional`
4403. `django/db/backends/mysql/schema.py:59:20` · attribute · `DatabaseSchemaEditor.quote_value` — `self.connection.connection.encoders`
4404. `django/db/backends/mysql/validation.py:14:13` · attribute · `DatabaseValidation._check_sql_mode` — `self.connection.sql_mode`
4405. `django/db/backends/oracle/base.py:262:21` · attribute · `DatabaseWrapper.pool` — `self.alias`
4406. `django/db/backends/oracle/creation.py:26:32` · attribute · `DatabaseCreation._maindb_connection` — `self.connection`
4407. `django/db/backends/oracle/features.py:155:28` · attribute · `DatabaseFeatures.django_test_skips` — `self.connection.oracledb_version`
4408. `django/db/backends/oracle/introspection.py:41:28` · attribute · `DatabaseIntrospection.get_field_type` — `description.is_autofield`
4409. `django/db/backends/oracle/operations.py:556:17` · attribute · `DatabaseOperations.sequence_reset_sql` — `self._sequence_reset_sql`
4410. `django/db/backends/oracle/schema.py:208:36` · attribute · `DatabaseSchemaEditor._field_should_be_indexed` — `self.connection._limited_data_types`
4411. `django/db/backends/postgresql/base.py:442:16` · attribute · `DatabaseWrapper.tzinfo_factory` — `self.timezone`
4412. `django/db/backends/postgresql/introspection.py:124:25` · attribute · `DatabaseIntrospection.get_table_description` — `cursor.description`
4413. `django/db/backends/postgresql/operations.py:383:33` · attribute · `DatabaseOperations.explain_query_prefix` — `self.explain_options`
4414. `django/db/backends/postgresql/schema.py:59:33` · attribute · `DatabaseSchemaEditor.quote_value` — `self.connection.connection`
4415. `django/db/backends/sqlite3/base.py:236:16` · attribute · `DatabaseWrapper._savepoint_allowed` — `self.in_atomic_block`
4416. `django/db/backends/sqlite3/introspection.py:56:16` · attribute · `FlexibleFieldLookupDict.__getitem__` — `self.base_data_types_reverse`
4417. `django/db/backends/sqlite3/operations.py:119:28` · attribute · `DatabaseOperations._convert_tznames_to_sql` — `self.connection.timezone_name`
4418. `django/db/backends/sqlite3/schema.py:336:12` · attribute · `DatabaseSchemaEditor.remove_field` — `field.many_to_many`
4419. `django/db/backends/utils.py:50:16` · attribute · `CursorWrapper.__exit__` — `self.db.Database.Error`
4420. `django/db/migrations/autodetector.py:280:12` · attribute · `MigrationAutodetector._resolve_dependency` — `dependency.app_label`
4421. `django/db/migrations/executor.py:359:26` · attribute · `MigrationExecutor.detect_soft_applied` — `migration.operations`
4422. `django/db/migrations/loader.py:143:16` · attribute · `MigrationLoader.get_migration` — `self.graph.nodes`
4423. `django/db/migrations/migration.py:121:17` · attribute · `Migration.apply` — `self.atomic`
4424. `django/db/migrations/operations/base.py:157:14` · attribute · `Operation.reduce` — `operation.elidable`
4425. `django/db/migrations/operations/fields.py:54:29` · attribute · `FieldOperation.references_field` — `self.field.from_fields`
4426. `django/db/migrations/operations/models.py:690:23` · attribute · `AlterTogetherOptionOperation.__init__` — `self.option_name`
4427. `django/db/migrations/questioner.py:243:65` · attribute · `InteractiveMigrationQuestioner.ask_rename_model` — `new_model_state.name`
4428. `django/db/migrations/recorder.py:43:53` · attribute · `MigrationRecorder.Migration.Migration.__str__` — `self.name`
4429. `django/db/migrations/serializer.py:305:32` · attribute · `SettingsReferenceSerializer.serialize` — `self.value.setting_name`
4430. `django/db/migrations/state.py:707:26` · attribute · `StateApps.clone` — `self.app_configs`
4431. `django/db/migrations/utils.py:50:35` · attribute · `resolve_relation` — `model._meta.model_name`
4432. `django/db/migrations/writer.py:193:12` · attribute · `MigrationWriter.as_string` — `self.migration.replaces`
4433. `django/db/models/aggregates.py:40:36` · attribute · `Aggregate.__init__` — `self.empty_result_set_value`
4434. `django/db/models/base.py:379:16` · attribute · `ModelBase._prepare` — `cls._meta`
4435. `django/db/models/constraints.py:47:44` · attribute · `BaseConstraint.__init__` — `self.default_violation_error_message`
4436. `django/db/models/deletion.py:49:56` · attribute · `RESTRICT` — `field.model`
4437. `django/db/models/enums.py:98:49` · attribute · `Choices.__repr__` — `self._name_`
4438. `django/db/models/expressions.py:1244:12` · attribute · `RawSQL.resolve_expression` — `query.model`
4439. `django/db/models/fields/__init__.py:2758:12` · attribute · `UUIDField.get_db_prep_value` — `connection.features.has_native_uuid_field`
4440. `django/db/models/fields/composite.py:108:25` · attribute · `CompositePrimaryKey.cached_col` — `self.model._meta.db_table`
4441. `django/db/models/fields/files.py:99:65` · attribute · `FieldFile.save` — `self.field.max_length`
4442. `django/db/models/fields/generated.py:118:17` · attribute · `GeneratedField._check_supported` — `self.model._meta.required_db_vendor`
4443. `django/db/models/fields/json.py:438:12` · attribute · `KeyTextTransform.as_mysql` — `connection.mysql_is_mariadb`
4444. `django/db/models/fields/mixins.py:69:35` · attribute · `CheckFieldDefaultMixin._check_default` — `self._default_hint`
4445. `django/db/models/fields/related.py:116:16` · attribute · `RelatedField.related_model` — `self.remote_field.model`
4446. `django/db/models/fields/related_descriptors.py:183:24` · attribute · `ForwardManyToOneDescriptor.get_prefetch_querysets` — `self.field.get_foreign_related_value`
4447. `django/db/models/fields/related_lookups.py:123:42` · attribute · `RelatedLookupMixin.as_sql` — `self.lookup_name`
4448. `django/db/models/fields/reverse_related.py:231:42` · attribute · `ForeignObjectRel.get_accessor_name` — `self.related_model._meta`
4449. `django/db/models/fields/tuple_lookups.py:32:20` · attribute · `Tuple.__len__` — `self.source_expressions`
4450. `django/db/models/functions/datetime.py:266:23` · attribute · `TruncBase.as_sql` — `self.output_field`
4451. `django/db/models/functions/json.py:79:16` · attribute · `JSONObject.as_sql` — `connection.features.has_json_object_function`
4452. `django/db/models/functions/text.py:13:53` · attribute · `MySQLSHA2Mixin.as_mysql` — `self.function`
4453. `django/db/models/indexes.py:166:42` · attribute · `Index.set_name_with_model` — `model._meta.db_table`
4454. `django/db/models/lookups.py:281:16` · attribute · `FieldGetDbPrepValueMixin.get_db_prep_lookup` — `self.lhs.output_field.get_db_prep_value`
4455. `django/db/models/manager.py:195:12` · attribute · `ManagerDescriptor.__get__` — `cls._meta.swapped`
4456. `django/db/models/options.py:355:13` · attribute · `Options.add_field` — `field.is_relation`
4457. `django/db/models/query.py:781:23` · attribute · `QuerySet.bulk_create` — `self.model._meta.all_parents`
4458. `django/db/models/query_utils.py:260:22` · attribute · `DeferredAttribute.__get__` — `self.field.attname`
4459. `django/db/models/sql/compiler.py:253:12` · attribute · `SQLCompiler.get_select` — `self.query.default_cols`
4460. `django/db/models/sql/query.py:1679:22` · attribute · `Query._add_q` — `q_object.children`
4461. `django/db/models/sql/where.py:306:16` · attribute · `WhereNode.select_format` — `compiler.connection.features.supports_boolean_expr_in_select_clause`
4462. `django/db/utils.py:251:34` · attribute · `ConnectionRouter.allow_relation` — `obj2._state.db`
4463. `django/forms/boundfield.py:187:18` · attribute · `BoundField.label_tag` — `self.field.widget`
4464. `django/forms/fields.py:663:25` · attribute · `FileField.to_python` — `data.name`
4465. `django/forms/forms.py:122:16` · attribute · `BaseForm.__init__` — `self.default_renderer`
4466. `django/forms/formsets.py:480:12` · attribute · `BaseFormSet.add_fields` — `self.can_order`
4467. `django/forms/models.py:544:12` · attribute · `BaseModelForm.save` — `self.errors`
4468. `django/forms/utils.py:87:28` · attribute · `RenderableFormMixin.as_p` — `self.template_name_p`
4469. `django/forms/widgets.py:796:18` · attribute · `ChoiceWidget.value_from_datadict` — `data.get`
4470. `django/http/request.py:537:22` · attribute · `HttpHeaders.to_wsgi_name` — `cls.UNPREFIXED_HEADERS`
4471. `django/http/response.py:661:24` · attribute · `HttpResponseRedirectBase.__repr__` — `self.url`
4472. `django/middleware/cache.py:178:12` · attribute · `FetchFromCacheMiddleware.process_request` — `request.method`
4473. `django/middleware/common.py:112:16` · attribute · `CommonMiddleware.process_response` — `response.streaming`
4474. `django/middleware/csrf.py:366:12` · attribute · `CsrfViewMiddleware._check_token` — `request.method`
4475. `django/middleware/gzip.py:72:9` · attribute · `GZipMiddleware.process_response` — `response.headers`
4476. `django/template/backends/django.py:28:41` · attribute · `DjangoTemplates.__init__` — `self.app_dirs`
4477. `django/template/backends/jinja2.py:115:17` · attribute · `get_exception_info` — `exception.filename`
4478. `django/template/base.py:1005:21` · attribute · `Node.get_nodes_by_type` — `self.child_nodelists`
4479. `django/template/defaulttags.py:102:24` · attribute · `CycleNode.render` — `context.render_context`
4480. `django/template/library.py:369:21` · attribute · `InclusionNode.render` — `self.filename.template`
4481. `django/template/loader_tags.py:106:13` · attribute · `ExtendsNode.find_template` — `self.context_key`
4482. `django/template/loaders/filesystem.py:22:45` · attribute · `Loader.get_contents` — `self.engine.file_charset`
4483. `django/templatetags/i18n.py:564:12` · attribute · `do_block_translate` — `token.token_type`
4484. `django/test/client.py:350:24` · attribute · `encode_file` — `file.content_type`
4485. `django/test/runner.py:181:16` · attribute · `RemoteTestResult.test_index` — `self.testsRun`
4486. `django/test/selenium.py:127:16` · attribute · `SeleniumTestCase.__init_subclass__` — `cls.screenshots`
4487. `django/test/testcases.py:588:12` · attribute · `SimpleTestCase._assert_contains` — `response.streaming`
4488. `django/test/utils.py:663:12` · attribute · `compare_xml.check_element` — `want_element.tagName`
4489. `django/utils/autoreload.py:404:24` · attribute · `StatReloader.tick` — `self.SLEEP_TIME`
4490. `django/utils/cache.py:131:9` · attribute · `_precondition_failed` — `request.path`
4491. `django/utils/connection.py:50:49` · attribute · `BaseConnectionHandler.configure_settings` — `self.settings_name`
4492. `django/utils/deprecation.py:139:17` · attribute · `MiddlewareMixin.__acall__` — `self.process_response`
4493. `django/utils/log.py:208:58` · attribute · `ServerFormatter.format` — `self.datefmt`
4494. `django/utils/text.py:170:49` · attribute · `TruncateCharsHTMLParser.process` — `self.rawdata`
4495. `django/utils/translation/trans_real.py:277:16` · attribute · `DjangoTranslation.ngettext` — `self._fallback`
4496. `django/views/debug.py:546:24` · attribute · `ExceptionReporter.get_exception_traceback_frames` — `tb.tb_frame.f_code.co_filename`
4497. `django/views/decorators/http.py:130:21` · attribute · `condition.decorator._post_process_request` — `response.headers`
4498. `django/views/generic/base.py:138:38` · attribute · `View.dispatch` — `self.http_method_names`
4499. `django/views/generic/dates.py:135:16` · attribute · `DayMixin.get_day_format` — `self.day_format`
4500. `django/views/generic/detail.py:34:30` · attribute · `SingleObjectMixin.get_object` — `self.pk_url_kwarg`
4501. `django/views/generic/edit.py:119:12` · attribute · `ModelFormMixin.get_success_url` — `self.success_url`
4502. `django/views/generic/list.py:85:16` · attribute · `MultipleObjectMixin.get_paginate_by` — `self.paginate_by`
4503. `django/views/i18n.py:120:57` · attribute · `JavaScriptCatalog.get` — `self.packages`
4504. `django/contrib/admin/actions.py:86:9` · attribute · `delete_selected` — `modeladmin.delete_selected_confirmation_template`
4505. `django/contrib/admin/checks.py:434:26` · attribute · `BaseModelAdminChecks._check_field_spec_item` — `obj.readonly_fields`
4506. `django/contrib/admin/filters.py:521:12` · attribute · `DateFieldListFilter.__init__` — `field.null`
4507. `django/contrib/admin/helpers.py:427:24` · attribute · `InlineAdminFormSet.inline_formset_data` — `self.opts.verbose_name`
4508. `django/contrib/admin/models.py:239:12` · attribute · `LogEntry.get_admin_url` — `self.content_type`
4509. `django/contrib/admin/options.py:406:12` · attribute · `BaseModelAdmin.get_fieldsets` — `self.fieldsets`
4510. `django/contrib/admin/sites.py:334:23` · attribute · `AdminSite.each_context` — `request.META`
4511. `django/contrib/admin/templatetags/admin_list.py:59:72` · attribute · `pagination` — `cl.multi_page`
4512. `django/contrib/admin/tests.py:141:37` · attribute · `AdminSeleniumTestCase.admin_login` — `self.live_server_url`
4513. `django/contrib/admin/utils.py:42:26` · attribute · `lookup_spawns_duplicates` — `opts.pk.name`
4514. `django/contrib/admin/views/main.py:109:47` · attribute · `ChangeList.__init__` — `request.GET`
4515. `django/contrib/admin/widgets.py:548:29` · attribute · `AutocompleteMixin.optgroups` — `self.field.remote_field.model._meta`
4516. `django/contrib/admindocs/views.py:214:37` · attribute · `user_has_model_view_permission` — `opts.app_label`
4517. `django/contrib/auth/admin.py:96:32` · attribute · `UserAdmin.get_form` — `self.add_form`
4518. `django/contrib/auth/backends.py:174:16` · attribute · `ModelBackend.has_perm` — `user_obj.is_active`
4519. `django/contrib/auth/forms.py:261:41` · attribute · `BaseUserCreationForm._post_clean` — `self.instance`
4520. `django/contrib/auth/hashers.py:333:29` · attribute · `PBKDF2PasswordHasher.decode` — `self.algorithm`
4521. `django/contrib/auth/management/__init__.py:19:47` · attribute · `_get_all_permissions` — `opts.permissions`
4522. `django/contrib/auth/management/commands/createsuperuser.py:35:13` · attribute · `Command.__init__` — `self.UserModel.USERNAME_FIELD`
4523. `django/contrib/auth/middleware.py:146:24` · attribute · `RemoteUserMiddleware.process_request` — `request.META`
4524. `django/contrib/auth/mixins.py:47:12` · attribute · `AccessMixin.handle_no_permission` — `self.raise_exception`
4525. `django/contrib/auth/models.py:580:16` · attribute · `AnonymousUser.user_permissions` — `self._user_permissions`
4526. `django/contrib/auth/tokens.py:122:19` · attribute · `PasswordResetTokenGenerator._make_hash_value` — `user.pk`
4527. `django/contrib/auth/views.py:368:26` · attribute · `PasswordChangeView.get_form_kwargs` — `self.request.user`
4528. `django/contrib/contenttypes/admin.py:116:25` · attribute · `GenericInlineModelAdmin.get_formset` — `self.ct_fk_field`
4529. `django/contrib/contenttypes/fields.py:462:16` · attribute · `GenericRelation.get_path_info` — `self.remote_field.model._meta`
4530. `django/contrib/contenttypes/forms.py:112:34` · attribute · `generic_inlineformset_factory` — `ct_field.name`
4531. `django/contrib/contenttypes/models.py:32:32` · attribute · `ContentTypeManager._get_from_cache` — `opts.model_name`
4532. `django/contrib/flatpages/views.py:58:34` · attribute · `render_flatpage` — `request.path`
4533. `django/contrib/gis/db/backends/base/features.py:92:38` · attribute · `BaseSpatialFeatures.supports_collect_aggr` — `self.connection.ops.disallowed_aggregates`
4534. `django/contrib/gis/db/backends/base/operations.py:156:25` · attribute · `BaseSpatialOperations.spatial_function_name` — `self.unsupported_functions`
4535. `django/contrib/gis/db/backends/mysql/operations.py:131:16` · attribute · `MySQLOperations.get_geometry_converter` — `expression.output_field.srid`
4536. `django/contrib/gis/db/backends/mysql/schema.py:85:17` · attribute · `MySQLGISSchemaEditor._alter_field` — `old_field.spatial_index`
4537. `django/contrib/gis/db/backends/oracle/models.py:29:75` · attribute · `OracleGeometryColumns.__str__` — `self.srid`
4538. `django/contrib/gis/db/backends/oracle/operations.py:184:30` · attribute · `OracleOperations.get_distance` — `value.m`
4539. `django/contrib/gis/db/backends/oracle/schema.py:127:54` · attribute · `OracleGISSchemaEditor._alter_field` — `new_field.spatial_index`
4540. `django/contrib/gis/db/backends/postgis/base.py:72:24` · attribute · `postgis_adapters.BaseDumper.upgrade` — `obj.geography`
4541. `django/contrib/gis/db/backends/postgis/models.py:32:13` · attribute · `PostGISGeometryColumns.__str__` — `self.coord_dimension`
4542. `django/contrib/gis/db/backends/postgis/operations.py:50:36` · attribute · `PostGISOperator.check_raster` — `lookup.rhs`
4543. `django/contrib/gis/db/backends/postgis/pgraster.py:113:9` · attribute · `to_pgraster` — `rast.origin.x`
4544. `django/contrib/gis/db/backends/postgis/schema.py:96:40` · attribute · `PostGISSchemaEditor._create_spatial_index_name` — `model._meta.db_table`
4545. `django/contrib/gis/db/backends/spatialite/models.py:30:13` · attribute · `SpatialiteGeometryColumns.__str__` — `self.coord_dimension`
4546. `django/contrib/gis/db/backends/spatialite/operations.py:101:20` · attribute · `SpatiaLiteOperations.spatial_version` — `self.connection.settings_dict`
4547. `django/contrib/gis/db/backends/spatialite/schema.py:47:13` · attribute · `SpatialiteSchemaEditor.column_sql` — `self.sql_add_geometry_column`
4548. `django/contrib/gis/db/models/aggregates.py:28:72` · attribute · `GeoAggregate.as_sql` — `self.name`
4549. `django/contrib/gis/db/models/fields.py:303:27` · attribute · `GeometryField.formfield` — `self.form_class`
4550. `django/contrib/gis/db/models/functions.py:66:12` · attribute · `GeoFuncMixin.as_sql` — `self.function`
4551. `django/contrib/gis/db/models/lookups.py:76:45` · attribute · `GISLookup.get_rhs_op` — `self.lookup_name`
4552. `django/contrib/gis/forms/fields.py:61:30` · attribute · `GeometryField.to_python` — `self.widget.map_srid`
4553. `django/contrib/gis/forms/widgets.py:54:27` · attribute · `BaseGeometryWidget.get_context` — `value.ogr`
4554. `django/contrib/gis/gdal/geometries.py:107:34` · attribute · `OGRGeometry.__init__` — `geom_input.num`
4555. `django/contrib/gis/geos/linestring.py:191:12` · attribute · `LinearRing.is_counterclockwise` — `self.empty`
4556. `django/contrib/gis/geos/mutable_list.py:224:12` · attribute · `ListMixin._rebuild` — `self._maxlength`
4557. `django/contrib/gis/geos/point.py:159:9` · attribute · `Point.tuple` — `self._cs`
4558. `django/contrib/gis/measure.py:214:26` · attribute · `MeasureBase.default_units` — `self.ALIAS`
4559. `django/contrib/gis/serializers/geojson.py:46:19` · attribute · `Serializer.get_dump_object` — `obj.pk`
4560. `django/contrib/gis/utils/layermapping.py:699:17` · attribute · `LayerMapping.save` — `self.layer.num_feat`
4561. `django/contrib/gis/utils/srs.py:70:50` · attribute · `add_srs_entry` — `srs.name`
4562. `django/contrib/messages/storage/cookie.py:22:55` · attribute · `MessageEncoder.default` — `obj.level`
4563. `django/contrib/postgres/constraints.py:125:13` · attribute · `ExclusionConstraint.remove_sql` — `schema_editor.sql_delete_check`
4564. `django/contrib/postgres/fields/array.py:209:21` · attribute · `ArrayField.validate` — `self.error_messages`
4565. `django/contrib/postgres/fields/ranges.py:246:17` · attribute · `DateTimeRangeContains.as_postgresql` — `self.rhs._output_field_or_none`
4566. `django/contrib/postgres/forms/array.py:216:35` · attribute · `SplitArrayField.clean` — `self.error_messages`
4567. `django/contrib/postgres/forms/ranges.py:29:34` · attribute · `RangeWidget.decompress` — `value.upper`
4568. `django/contrib/postgres/operations.py:23:12` · attribute · `CreateExtension.database_forwards` — `schema_editor.connection.vendor`
4569. `django/contrib/sessions/backends/base.py:105:14` · attribute · `SessionBase.set_test_cookie` — `self.TEST_COOKIE_NAME`
4570. `django/contrib/sessions/backends/cache.py:102:20` · attribute · `SessionStore.asave` — `self._cache.aadd`
4571. `django/contrib/sessions/middleware.py:58:20` · attribute · `SessionMiddleware.process_response` — `response.status_code`
4572. `django/contrib/sitemaps/__init__.py:73:51` · attribute · `Sitemap.paginator` — `self.limit`
4573. `django/contrib/staticfiles/handlers.py:50:46` · attribute · `StaticFilesHandlerMixin.serve` — `request.path`
4574. `django/contrib/staticfiles/storage.py:503:24` · attribute · `ManifestFilesMixin.save_manifest` — `self.manifest_version`
4575. `django/contrib/syndication/views.py:153:60` · attribute · `Feed.get_feed` — `request.path`
4576. `django/core/cache/backends/db.py:133:43` · attribute · `DatabaseCache._base_set` — `self.pickle_protocol`
4577. `django/core/cache/backends/filebased.py:157:26` · attribute · `FileBasedCache._is_expired` — `f.name`
4578. `django/core/cache/backends/redis.py:177:23` · attribute · `RedisCache.get_backend_timeout` — `self.default_timeout`
4579. `django/core/handlers/asgi.py:376:25` · attribute · `ASGIHandler.chunk_bytes` — `cls.chunk_size`
4580. `django/core/handlers/base.py:313:43` · attribute · `BaseHandler.resolve_request` — `request.path_info`
4581. `django/core/mail/message.py:497:26` · attribute · `EmailMultiAlternatives._create_alternatives` — `self.alternative_subtype`
4582. `django/core/management/base.py:369:12` · attribute · `BaseCommand.create_parser` — `self.requires_system_checks`
4583. `django/core/management/commands/inspectdb.py:365:46` · attribute · `Command.get_field_type` — `row.precision`
4584. `django/core/management/commands/loaddata.py:216:41` · attribute · `Command.save_obj` — `obj.object._meta.label`
4585. `django/core/management/commands/migrate.py:492:20` · attribute · `Command.describe_operation` — `operation.reverse_code`
4586. `django/core/management/commands/runserver.py:189:18` · attribute · `Command.on_bind` — `self.stdout`
4587. `django/core/management/templates.py:220:25` · attribute · `TemplateCommand.handle` — `self.style.NOTICE`
4588. `django/core/serializers/base.py:310:19` · attribute · `build_instance` — `Model._meta.pk.attname`
4589. `django/core/serializers/python.py:55:12` · attribute · `Serializer.handle_fk_field` — `self.use_natural_foreign_keys`
4590. `django/core/serializers/xml_serializer.py:471:18` · attribute · `DefusedExpatParser.reset` — `self._parser`
4591. `django/core/servers/basehttp.py:250:13` · attribute · `WSGIRequestHandler.handle_one_request` — `self.rfile`
4592. `django/core/validators.py:542:17` · attribute · `DecimalValidator.__call__` — `self.messages`
4593. `django/db/backends/base/base.py:63:41` · attribute · `BaseDatabaseWrapper.__init__` — `self.queries_limit`
4594. `django/db/backends/base/operations.py:794:16` · attribute · `BaseDatabaseOperations.explain_query_prefix` — `self.explain_prefix`
4595. `django/db/backends/base/schema.py:213:28` · attribute · `BaseDatabaseSchemaEditor.table_sql` — `model._meta.unique_together`
4596. `django/db/backends/mysql/base.py:393:12` · attribute · `DatabaseWrapper.data_type_check_constraints` — `self.features.supports_column_check_constraints`
4597. `django/db/backends/mysql/features.py:157:16` · attribute · `DatabaseFeatures._mysql_storage_engine` — `self.connection.mysql_server_data`
4598. `django/db/backends/mysql/introspection.py:284:12` · attribute · `DatabaseIntrospection.get_constraints` — `self.connection.features.can_introspect_check_constraints`
4599. `django/db/backends/mysql/operations.py:93:43` · attribute · `DatabaseOperations._convert_sql_to_tz` — `self.connection.timezone_name`
4600. `django/db/backends/mysql/schema.py:66:33` · attribute · `DatabaseSchemaEditor._is_limited_data_type` — `self.connection`
4601. `django/db/backends/mysql/validation.py:64:53` · attribute · `DatabaseValidation.check_field_type` — `self.connection._limited_data_types`
4602. `django/db/backends/oracle/base.py:263:28` · attribute · `DatabaseWrapper.pool` — `self._connection_pools`
4603. `django/db/backends/oracle/creation.py:208:16` · attribute · `DatabaseCreation._destroy_test_db` — `self.connection.is_pool`
4604. `django/db/backends/oracle/operations.py:146:12` · attribute · `DatabaseOperations._convert_sql_to_tz` — `self.connection.timezone_name`
4605. `django/db/backends/oracle/schema.py:161:14` · attribute · `DatabaseSchemaEditor._alter_field_type_workaround` — `old_field.primary_key`
4606. `django/db/backends/postgresql/base.py:190:12` · attribute · `DatabaseWrapper.pool` — `self.alias`
4607. `django/db/backends/postgresql/introspection.py:264:14` · attribute · `DatabaseIntrospection.get_constraints` — `self.index_default_access_method`
4608. `django/db/backends/postgresql/operations.py:323:16` · attribute · `DatabaseOperations.last_executed_query` — `cursor.query`
4609. `django/db/backends/postgresql/schema.py:174:30` · attribute · `DatabaseSchemaEditor._alter_column_type_sql` — `model._meta.db_table`
4610. `django/db/backends/sqlite3/base.py:247:14` · attribute · `DatabaseWrapper._set_autocommit` — `self.wrap_database_errors`
4611. `django/db/backends/sqlite3/introspection.py:64:12` · attribute · `DatabaseIntrospection.get_field_type` — `description.pk`
4612. `django/db/backends/sqlite3/operations.py:52:20` · attribute · `DatabaseOperations.bulk_batch_size` — `self.connection.features.max_query_params`
4613. `django/db/backends/sqlite3/schema.py:201:28` · attribute · `DatabaseSchemaEditor._remake_table` — `model._meta.constraints`
4614. `django/db/backends/utils.py:90:33` · attribute · `CursorWrapper._execute_with_wrappers` — `self.db.execute_wrappers`
4615. `django/db/migrations/autodetector.py:832:25` · attribute · `MigrationAutodetector.generate_created_models` — `self.to_state.relations`
4616. `django/db/migrations/executor.py:287:40` · attribute · `MigrationExecutor.unapply_migration` — `migration.app_label`
4617. `django/db/migrations/loader.py:318:27` · attribute · `MigrationLoader.check_consistent_history` — `self.graph.node_map`
4618. `django/db/migrations/migration.py:123:20` · attribute · `Migration.apply` — `schema_editor.atomic_migration`
4619. `django/db/migrations/operations/base.py:106:19` · attribute · `Operation.formatted_description` — `self.category.value`
4620. `django/db/migrations/operations/models.py:880:13` · attribute · `AlterModelOptions.state_forwards` — `self.ALTER_OPTION_KEYS`
4621. `django/db/migrations/recorder.py:43:64` · attribute · `MigrationRecorder.Migration.Migration.__str__` — `self.app`
4622. `django/db/migrations/serializer.py:204:56` · attribute · `FunctoolsPartialSerializer.serialize` — `self.value.func`
4623. `django/db/migrations/state.py:800:22` · attribute · `ModelState.from_model` — `model._meta.local_fields`
4624. `django/db/migrations/utils.py:85:49` · attribute · `field_references` — `reference_field.primary_key`
4625. `django/db/migrations/writer.py:206:12` · attribute · `MigrationWriter.as_string` — `self.migration.initial`
4626. `django/db/models/aggregates.py:67:20` · attribute · `Aggregate.resolve_expression` — `query.annotations`
4627. `django/db/models/base.py:426:22` · attribute · `ModelBase._prepare` — `cls._meta.indexes`
4628. `django/db/models/constraints.py:246:46` · attribute · `CheckConstraint._get_check_sql` — `schema_editor.connection`
4629. `django/db/models/deletion.py:26:21` · attribute · `CASCADE` — `field.name`
4630. `django/db/models/expressions.py:1539:15` · attribute · `NegatedExpression.as_sql` — `compiler.connection.ops`
4631. `django/db/models/fields/__init__.py:2760:16` · attribute · `UUIDField.get_db_prep_value` — `value.hex`
4632. `django/db/models/fields/composite.py:130:12` · attribute · `CompositePrimaryKey._check_field_name` — `self.name`
4633. `django/db/models/fields/files.py:472:16` · attribute · `ImageField.contribute_to_class` — `cls._meta.abstract`
4634. `django/db/models/fields/generated.py:125:20` · attribute · `GeneratedField._check_supported` — `self.model._meta.required_db_features`
4635. `django/db/models/fields/json.py:169:16` · attribute · `DataContains.as_sql` — `connection.features.supports_json_field_contains`
4636. `django/db/models/fields/related.py:131:24` · attribute · `RelatedField._check_related_name_is_valid` — `self.remote_field.related_name`
4637. `django/db/models/fields/related_descriptors.py:184:25` · attribute · `ForwardManyToOneDescriptor.get_prefetch_querysets` — `self.field.get_local_related_value`
4638. `django/db/models/fields/related_lookups.py:22:36` · attribute · `get_normalized_value` — `lhs.output_field.path_infos`
4639. `django/db/models/fields/reverse_related.py:246:20` · attribute · `ForeignObjectRel.get_path_info` — `self.field.reverse_path_infos`
4640. `django/db/models/fields/tuple_lookups.py:121:16` · attribute · `TupleLookupMixin.as_sql` — `connection.features.supports_tuple_lookups`
4641. `django/db/models/functions/datetime.py:352:22` · attribute · `TruncBase.convert_value` — `connection.features.has_zoneinfo_database`
4642. `django/db/models/indexes.py:185:29` · attribute · `Index.set_name_with_model` — `self.max_name_length`
4643. `django/db/models/lookups.py:283:16` · attribute · `FieldGetDbPrepValueMixin.get_db_prep_lookup` — `self.get_db_prep_lookup_value_is_iterable`
4644. `django/db/models/manager.py:204:16` · attribute · `ManagerDescriptor.__get__` — `cls._meta.managers_map`
4645. `django/db/models/options.py:357:17` · attribute · `Options.add_field` — `field.remote_field.model`
4646. `django/db/models/query.py:786:16` · attribute · `QuerySet.bulk_create` — `self.model._meta`
4647. `django/db/models/query_utils.py:281:16` · attribute · `DeferredAttribute._check_parent_chain` — `instance._meta`
4648. `django/db/models/sql/compiler.py:337:12` · attribute · `SQLCompiler._order_by_pairs` — `self.query.extra_order_by`
4649. `django/db/models/sql/query.py:376:20` · attribute · `Query.get_meta` — `self.model._meta`
4650. `django/db/models/sql/where.py:130:42` · attribute · `WhereNode.as_sql` — `connection.features.supports_logical_xor`
4651. `django/db/utils.py:270:13` · attribute · `ConnectionRouter.allow_migrate_model` — `model._meta.app_label`
4652. `django/forms/boundfield.py:236:16` · attribute · `BoundField.is_hidden` — `self.field.widget.is_hidden`
4653. `django/forms/fields.py:664:25` · attribute · `FileField.to_python` — `data.size`
4654. `django/forms/forms.py:294:25` · attribute · `BaseForm.add_error` — `error.error_dict`
4655. `django/forms/formsets.py:528:16` · attribute · `BaseFormSet.template_name` — `self.renderer.formset_template_name`
4656. `django/forms/models.py:807:27` · attribute · `BaseModelFormSet.validate_unique` — `self.deleted_forms`
4657. `django/forms/utils.py:91:28` · attribute · `RenderableFormMixin.as_table` — `self.template_name_table`
4658. `django/forms/widgets.py:85:13` · attribute · `MediaAsset.__str__` — `self.element_template`
4659. `django/http/response.py:574:44` · attribute · `FileResponse._set_streaming_content` — `self.block_size`
4660. `django/middleware/cache.py:94:34` · attribute · `UpdateCacheMiddleware.process_response` — `response.status_code`
4661. `django/middleware/common.py:113:13` · attribute · `CommonMiddleware.process_response` — `response.headers`
4662. `django/middleware/csrf.py:240:31` · attribute · `CsrfViewMiddleware._get_secret` — `request.COOKIES`
4663. `django/middleware/gzip.py:59:34` · attribute · `GZipMiddleware.process_response` — `self.max_random_bytes`
4664. `django/template/backends/django.py:119:42` · attribute · `copy_exception` — `exc.tried`
4665. `django/template/backends/jinja2.py:116:20` · attribute · `get_exception_info` — `exception.message`
4666. `django/template/base.py:191:13` · attribute · `Template.compile_nodelist` — `self.engine.template_libraries`
4667. `django/template/defaulttags.py:470:27` · attribute · `URLNode.render` — `context.request.current_app`
4668. `django/template/loader_tags.py:136:37` · attribute · `ExtendsNode.render` — `context.render_context`
4669. `django/templatetags/i18n.py:583:25` · attribute · `do_block_translate` — `token.contents`
4670. `django/test/client.py:909:40` · attribute · `ClientMixin._set_login_cookies` — `request.session.session_key`
4671. `django/test/runner.py:536:16` · attribute · `ParallelTestSuite.run` — `result.shouldStop`
4672. `django/test/selenium.py:160:38` · attribute · `SeleniumTestCase.setUpClass` — `cls.implicit_wait`
4673. `django/test/testcases.py:1416:12` · attribute · `TestCase.setUpClass` — `cls.fixtures`
4674. `django/test/utils.py:663:36` · attribute · `compare_xml.check_element` — `got_element.tagName`
4675. `django/utils/autoreload.py:502:42` · attribute · `WatchmanReloader._subscribe_dir` — `directory.name`
4676. `django/utils/cache.py:120:12` · attribute · `set_response_etag` — `response.streaming`
4677. `django/utils/log.py:105:17` · attribute · `AdminEmailHandler.emit` — `record.levelname`
4678. `django/views/debug.py:547:24` · attribute · `ExceptionReporter.get_exception_traceback_frames` — `tb.tb_frame.f_code.co_name`
4679. `django/views/generic/base.py:150:13` · attribute · `View.http_method_not_allowed` — `request.method`
4680. `django/views/generic/dates.py:182:16` · attribute · `WeekMixin.get_week_format` — `self.week_format`
4681. `django/views/generic/detail.py:35:32` · attribute · `SingleObjectMixin.get_object` — `self.slug_url_kwarg`
4682. `django/views/generic/edit.py:46:12` · attribute · `FormMixin.get_form_kwargs` — `self.request.method`
4683. `django/views/generic/list.py:104:16` · attribute · `MultipleObjectMixin.get_paginate_orphans` — `self.paginate_orphans`
4684. `django/views/i18n.py:159:18` · attribute · `JavaScriptCatalog._plural_string` — `self.translation._catalog`
4685. `django/contrib/admin/actions.py:53:56` · attribute · `delete_selected` — `modeladmin.opts`
4686. `django/contrib/admin/checks.py:466:12` · attribute · `BaseModelAdminChecks._check_exclude` — `obj.exclude`
4687. `django/contrib/admin/filters.py:671:12` · attribute · `EmptyFieldListFilter.get_lookup_condition` — `self.field.empty_strings_allowed`
4688. `django/contrib/admin/helpers.py:174:39` · attribute · `AdminField.__init__` — `self.field.field.widget`
4689. `django/contrib/admin/models.py:239:34` · attribute · `LogEntry.get_admin_url` — `self.object_id`
4690. `django/contrib/admin/options.py:412:16` · attribute · `BaseModelAdmin.get_inlines` — `self.inlines`
4691. `django/contrib/admin/sites.py:336:70` · attribute · `AdminSite.each_context` — `self.site_url`
4692. `django/contrib/admin/templatetags/admin_list.py:63:26` · attribute · `pagination` — `cl.can_show_all`
4693. `django/contrib/admin/utils.py:260:16` · attribute · `model_format_dict` — `obj.model._meta`
4694. `django/contrib/admin/views/main.py:123:35` · attribute · `ChangeList.__init__` — `model_admin.show_facets`
4695. `django/contrib/admin/widgets.py:550:13` · attribute · `AutocompleteMixin.optgroups` — `self.field.remote_field`
4696. `django/contrib/admindocs/views.py:61:43` · attribute · `BaseAdminDocsView.get_context_data` — `self.request`
4697. `django/contrib/auth/admin.py:120:12` · attribute · `UserAdmin.add_view` — `request.method`
4698. `django/contrib/auth/backends.py:218:34` · attribute · `ModelBackend.with_perm` — `perm.pk`
4699. `django/contrib/auth/forms.py:387:16` · attribute · `AuthenticationForm.confirm_login_allowed` — `user.is_active`
4700. `django/contrib/auth/hashers.py:357:57` · attribute · `PBKDF2PasswordHasher.must_update` — `self.salt_entropy`
4701. `django/contrib/auth/management/__init__.py:32:40` · attribute · `_get_builtin_permissions` — `opts.verbose_name_raw`
4702. `django/contrib/auth/management/commands/createsuperuser.py:308:20` · attribute · `Command._validate_username` — `self.UserModel.DoesNotExist`
4703. `django/contrib/auth/middleware.py:146:37` · attribute · `RemoteUserMiddleware.process_request` — `self.header`
4704. `django/contrib/auth/mixins.py:47:36` · attribute · `AccessMixin.handle_no_permission` — `self.request.user.is_authenticated`
4705. `django/contrib/auth/models.py:634:16` · attribute · `AnonymousUser.get_username` — `self.username`
4706. `django/contrib/auth/tokens.py:122:28` · attribute · `PasswordResetTokenGenerator._make_hash_value` — `user.password`
4707. `django/contrib/auth/views.py:46:13` · attribute · `RedirectURLMixin.get_redirect_url` — `self.redirect_field_name`
4708. `django/contrib/contenttypes/admin.py:117:21` · attribute · `GenericInlineModelAdmin.get_formset` — `self.form`
4709. `django/contrib/contenttypes/fields.py:481:16` · attribute · `GenericRelation.get_reverse_path_info` — `self.model._meta`
4710. `django/contrib/contenttypes/forms.py:112:49` · attribute · `generic_inlineformset_factory` — `fk_field.name`
4711. `django/contrib/contenttypes/models.py:53:16` · attribute · `ContentTypeManager.get_for_model` — `self.model.DoesNotExist`
4712. `django/contrib/gis/db/backends/base/features.py:110:37` · attribute · `BaseSpatialFeatures.__getattr__` — `self.connection.ops.unsupported_functions`
4713. `django/contrib/gis/db/backends/base/operations.py:179:23` · attribute · `BaseSpatialOperations.get_db_converters` — `expression.output_field`
4714. `django/contrib/gis/db/backends/mysql/operations.py:134:22` · attribute · `MySQLOperations.get_geometry_converter` — `expression.output_field.geom_class`
4715. `django/contrib/gis/db/backends/mysql/schema.py:90:17` · attribute · `MySQLGISSchemaEditor._alter_field` — `new_field.spatial_index`
4716. `django/contrib/gis/db/backends/oracle/schema.py:143:16` · attribute · `OracleGISSchemaEditor._create_spatial_index_sql` — `self.sql_add_spatial_index`
4717. `django/contrib/gis/db/backends/postgis/base.py:123:49` · attribute · `DatabaseWrapper.prepare_database` — `self.connection`
4718. `django/contrib/gis/db/backends/postgis/models.py:33:13` · attribute · `PostGISGeometryColumns.__str__` — `self.type`
4719. `django/contrib/gis/db/backends/postgis/operations.py:100:12` · attribute · `PostGISOperator.check_geography` — `lookup.lhs.output_field.geography`
4720. `django/contrib/gis/db/backends/postgis/pgraster.py:114:9` · attribute · `to_pgraster` — `rast.origin.y`
4721. `django/contrib/gis/db/backends/postgis/schema.py:102:12` · attribute · `PostGISSchemaEditor._create_spatial_index_sql` — `field.geom_type`
4722. `django/contrib/gis/db/backends/spatialite/models.py:31:13` · attribute · `SpatialiteGeometryColumns.__str__` — `self.type`
4723. `django/contrib/gis/db/backends/spatialite/schema.py:70:13` · attribute · `SpatialiteSchemaEditor.remove_geometry_metadata` — `self.sql_remove_geometry_metadata`
4724. `django/contrib/gis/db/models/fields.py:304:26` · attribute · `GeometryField.formfield` — `self.geom_type`
4725. `django/contrib/gis/db/models/functions.py:117:35` · attribute · `GeomOutputGeoFunc.output_field` — `self.geo_field.srid`
4726. `django/contrib/gis/db/models/lookups.py:46:29` · attribute · `GISLookup.process_band_indices` — `self.lhs.band_index`
4727. `django/contrib/gis/forms/fields.py:84:17` · attribute · `GeometryField.clean` — `self.error_messages`
4728. `django/contrib/gis/gdal/geometries.py:108:37` · attribute · `OGRGeometry.__init__` — `self.ptr_type`
4729. `django/contrib/gis/geos/linestring.py:193:16` · attribute · `LinearRing.is_counterclockwise` — `self._cs.is_counterclockwise`
4730. `django/contrib/gis/geos/mutable_list.py:242:42` · attribute · `ListMixin._check_allowed` — `self._allowed`
4731. `django/contrib/gis/geos/point.py:82:31` · attribute · `Point._set_list` — `self.ptr`
4732. `django/contrib/gis/measure.py:243:23` · attribute · `MeasureBase.unit_attname` — `cls.LALIAS`
4733. `django/contrib/gis/serializers/geojson.py:63:43` · attribute · `Serializer.get_dump_object` — `self._geometry.geojson`
4734. `django/contrib/gis/utils/layermapping.py:497:36` · attribute · `LayerMapping.verify_geom` — `geom.is_3d`
4735. `django/contrib/messages/storage/cookie.py:22:66` · attribute · `MessageEncoder.default` — `obj.message`
4736. `django/contrib/postgres/constraints.py:200:47` · attribute · `ExclusionConstraint.validate` — `model._meta`
4737. `django/contrib/postgres/fields/ranges.py:279:21` · attribute · `RangeContainedBy.process_rhs` — `self.type_mapping`
4738. `django/contrib/postgres/forms/ranges.py:51:44` · attribute · `BaseRangeField.__init__` — `self.base_field.widget`
4739. `django/contrib/postgres/operations.py:41:17` · attribute · `CreateExtension.database_forwards` — `schema_editor.connection.connection`
4740. `django/contrib/sessions/backends/cache.py:87:20` · attribute · `SessionStore.save` — `self._cache.set`
4741. `django/contrib/sessions/middleware.py:69:25` · attribute · `SessionMiddleware.process_response` — `request.session.session_key`
4742. `django/contrib/sitemaps/__init__.py:144:30` · attribute · `Sitemap._urls` — `self.alternates`
4743. `django/contrib/staticfiles/storage.py:506:41` · attribute · `ManifestFilesMixin.save_manifest` — `self.manifest_name`
4744. `django/core/cache/backends/filebased.py:135:21` · attribute · `FileBasedCache._key_to_file` — `self.cache_suffix`
4745. `django/core/handlers/asgi.py:352:49` · attribute · `ASGIHandler.send_response` — `response.content`
4746. `django/core/handlers/base.py:146:17` · attribute · `BaseHandler.get_response` — `request.path`
4747. `django/core/management/base.py:462:12` · attribute · `BaseCommand.execute` — `self.requires_migrations_checks`
4748. `django/core/management/commands/inspectdb.py:366:50` · attribute · `Command.get_field_type` — `row.scale`
4749. `django/core/management/commands/loaddata.py:217:31` · attribute · `Command.save_obj` — `obj.object.pk`
4750. `django/core/management/commands/migrate.py:492:61` · attribute · `Command.describe_operation` — `operation.code`
4751. `django/core/management/commands/runserver.py:151:28` · attribute · `Command.inner_run` — `self.server_cls`
4752. `django/core/serializers/base.py:68:20` · attribute · `ProgressBar.update` — `self.progress_width`
4753. `django/core/serializers/python.py:36:30` · attribute · `Serializer.get_dump_object` — `obj._meta`
4754. `django/core/serializers/xml_serializer.py:52:13` · attribute · `Serializer.start_serialization` — `self.stream`
4755. `django/core/servers/basehttp.py:250:25` · attribute · `WSGIRequestHandler.handle_one_request` — `self.wfile`
4756. `django/core/validators.py:104:60` · attribute · `DomainNameValidator.__init__` — `self.tld_re`
4757. `django/db/backends/base/base.py:124:23` · attribute · `BaseDatabaseWrapper.__repr__` — `self.vendor`
4758. `django/db/backends/base/operations.py:710:16` · attribute · `BaseDatabaseOperations.integer_field_range` — `self.integer_field_ranges`
4759. `django/db/backends/base/schema.py:219:22` · attribute · `BaseDatabaseSchemaEditor.table_sql` — `model._meta.local_fields`
4760. `django/db/backends/mysql/base.py:297:14` · attribute · `DatabaseWrapper._set_autocommit` — `self.wrap_database_errors`
4761. `django/db/backends/mysql/introspection.py:52:32` · attribute · `DatabaseIntrospection.get_field_type` — `description.extra`
4762. `django/db/backends/mysql/operations.py:245:31` · attribute · `DatabaseOperations.validate_autopk_value` — `self.connection.features.allows_auto_pk_0`
4763. `django/db/backends/mysql/schema.py:99:16` · attribute · `DatabaseSchemaEditor._supports_limited_data_type_defaults` — `self.connection.mysql_version`
4764. `django/db/backends/mysql/validation.py:49:18` · attribute · `DatabaseValidation.check_field_type` — `field.max_length`
4765. `django/db/backends/oracle/base.py:355:45` · attribute · `DatabaseWrapper.create_cursor` — `self.connection`
4766. `django/db/backends/oracle/operations.py:698:22` · attribute · `DatabaseOperations.bulk_insert_sql` — `self.connection.features.bare_select_suffix`
4767. `django/db/backends/oracle/schema.py:161:40` · attribute · `DatabaseSchemaEditor._alter_field_type_workaround` — `new_field.primary_key`
4768. `django/db/backends/postgresql/base.py:190:30` · attribute · `DatabaseWrapper.pool` — `self._connection_pools`
4769. `django/db/backends/postgresql/introspection.py:76:30` · attribute · `DatabaseIntrospection.get_table_list` — `self.ignored_tables`
4770. `django/db/backends/postgresql/operations.py:314:20` · attribute · `DatabaseOperations.last_executed_query` — `cursor._query`
4771. `django/db/backends/postgresql/schema.py:299:12` · attribute · `DatabaseSchemaEditor._alter_field` — `old_field.unique`
4772. `django/db/backends/sqlite3/base.py:185:49` · attribute · `DatabaseWrapper.get_connection_params` — `self.transaction_modes`
4773. `django/db/backends/sqlite3/operations.py:77:21` · attribute · `DatabaseOperations.check_expression_support` — `expression.source_expressions`
4774. `django/db/backends/sqlite3/schema.py:214:26` · attribute · `DatabaseSchemaEditor._remake_table` — `model._meta.app_label`
4775. `django/db/backends/utils.py:59:40` · attribute · `CursorWrapper.callproc` — `self.db.features.supports_callproc_kwargs`
4776. `django/db/migrations/autodetector.py:948:25` · attribute · `MigrationAutodetector.generate_deleted_models` — `self.from_state.relations`
4777. `django/db/migrations/executor.py:287:61` · attribute · `MigrationExecutor.unapply_migration` — `migration.name`
4778. `django/db/migrations/loader.py:334:29` · attribute · `MigrationLoader.check_consistent_history` — `connection.alias`
4779. `django/db/migrations/migration.py:126:29` · attribute · `Migration.apply` — `schema_editor.connection.alias`
4780. `django/db/migrations/operations/models.py:1136:26` · attribute · `RenameIndex.database_forwards` — `to_state.models`
4781. `django/db/migrations/serializer.py:207:13` · attribute · `FunctoolsPartialSerializer.serialize` — `self.value.keywords`
4782. `django/db/migrations/state.py:897:24` · attribute · `ModelState.from_model` — `model._meta.managers`
4783. `django/db/migrations/writer.py:214:13` · attribute · `MigrationWriter.basedir` — `self.migration.app_label`
4784. `django/db/models/aggregates.py:121:32` · attribute · `Aggregate.as_sql` — `self.filter_template`
4785. `django/db/models/base.py:434:16` · attribute · `ModelBase._base_manager` — `cls._meta.base_manager`
4786. `django/db/models/constraints.py:692:47` · attribute · `UniqueConstraint.validate` — `model._meta`
4787. `django/db/models/deletion.py:144:13` · attribute · `Collector.add_dependency` — `dependency._meta.concrete_model`
4788. `django/db/models/expressions.py:1562:13` · attribute · `NegatedExpression.select_format` — `compiler.connection.ops.conditional_expression_supported_in_where_clause`
4789. `django/db/models/fields/__init__.py:2825:12` · attribute · `AutoFieldMixin.contribute_to_class` — `cls._meta.auto_field`
4790. `django/db/models/fields/composite.py:42:33` · attribute · `CompositeAttribute.__set__` — `self.field.name`
4791. `django/db/models/fields/files.py:204:64` · attribute · `FileDescriptor.__get__` — `self.field.db_default`
4792. `django/db/models/fields/json.py:313:12` · attribute · `CaseInsensitiveMixin.process_lhs` — `connection.vendor`
4793. `django/db/models/fields/related.py:157:12` · attribute · `RelatedField._check_related_query_name_is_valid` — `self.remote_field.hidden`
4794. `django/db/models/fields/related_descriptors.py:186:24` · attribute · `ForwardManyToOneDescriptor.get_prefetch_querysets` — `self.field.remote_field`
4795. `django/db/models/fields/related_lookups.py:33:22` · attribute · `get_normalized_value` — `value.pk`
4796. `django/db/models/fields/reverse_related.py:320:46` · attribute · `ManyToOneRel.set_field_name` — `self.model._meta.pk.name`
4797. `django/db/models/fields/tuple_lookups.py:76:25` · attribute · `TupleLookupMixin.get_lhs_str` — `self.lhs.field.name`
4798. `django/db/models/functions/datetime.py:72:20` · attribute · `Extract.as_sql` — `connection.features.has_native_duration_field`
4799. `django/db/models/indexes.py:223:27` · attribute · `IndexExpression.set_wrapper_classes` — `connection.features.collate_as_index_expression`
4800. `django/db/models/lookups.py:703:12` · attribute · `Regex.as_sql` — `self.lookup_name`
4801. `django/db/models/manager.py:37:27` · attribute · `BaseManager.__str__` — `self.model._meta.label`
4802. `django/db/models/options.py:847:30` · attribute · `Options._expire_cache` — `self.FORWARD_PROPERTIES`
4803. `django/db/models/query.py:1038:26` · attribute · `QuerySet._extract_model_params` — `self.model._meta._property_names`
4804. `django/db/models/query_utils.py:421:12` · attribute · `select_related_descend` — `field.remote_field`
4805. `django/db/models/sql/compiler.py:348:12` · attribute · `SQLCompiler._order_by_pairs` — `self.query.standard_ordering`
4806. `django/db/models/sql/query.py:519:16` · attribute · `Query.get_aggregation` — `self.combinator`
4807. `django/db/utils.py:84:35` · attribute · `DatabaseErrorWrapper.__exit__` — `self.wrapper.Database`
4808. `django/forms/boundfield.py:288:12` · attribute · `BoundField.build_widget_attrs` — `self.field.disabled`
4809. `django/forms/fields.py:302:48` · attribute · `CharField.widget_attrs` — `widget.is_hidden`
4810. `django/forms/forms.py:296:49` · attribute · `BaseForm.add_error` — `error.error_list`
4811. `django/forms/formsets.py:495:12` · attribute · `BaseFormSet.add_fields` — `self.can_delete`
4812. `django/forms/models.py:932:21` · attribute · `BaseModelFormSet.save_existing_objects` — `self.initial_forms`
4813. `django/forms/utils.py:95:28` · attribute · `RenderableFormMixin.as_ul` — `self.template_name_ul`
4814. `django/forms/widgets.py:330:29` · attribute · `Widget.render` — `self.template_name`
4815. `django/middleware/cache.py:100:17` · attribute · `UpdateCacheMiddleware.process_response` — `request.COOKIES`
4816. `django/middleware/common.py:69:34` · attribute · `CommonMiddleware.should_redirect_with_slash` — `request.path_info`
4817. `django/middleware/csrf.py:256:17` · attribute · `CsrfViewMiddleware._set_csrf_cookie` — `request.session`
4818. `django/template/backends/django.py:119:76` · attribute · `copy_exception` — `exc.chain`
4819. `django/template/backends/jinja2.py:28:57` · attribute · `Jinja2.__init__` — `self.template_dirs`
4820. `django/template/base.py:192:13` · attribute · `Template.compile_nodelist` — `self.engine.template_builtins`
4821. `django/template/defaulttags.py:1035:16` · attribute · `find_library` — `parser.libraries`
4822. `django/template/loader_tags.py:96:63` · attribute · `ExtendsNode.__repr__` — `self.parent_name.token`
4823. `django/test/client.py:969:24` · attribute · `ClientMixin._follow_redirect` — `response.url`
4824. `django/test/runner.py:606:25` · attribute · `Shuffler._hash_text` — `cls.hash_algorithm`
4825. `django/test/selenium.py:228:16` · attribute · `SeleniumTestCase.take_screenshot` — `self.screenshots`
4826. `django/test/testcases.py:1467:12` · attribute · `TestCase._fixture_setup` — `cls.reset_sequences`
4827. `django/test/utils.py:722:16` · attribute · `CaptureQueriesContext.captured_queries` — `self.connection.queries`
4828. `django/utils/cache.py:195:12` · attribute · `get_conditional_response` — `request.method`
4829. `django/views/debug.py:605:18` · attribute · `ExceptionReporter.get_exception_traceback_frames` — `tb.tb_next`
4830. `django/views/generic/base.py:151:13` · attribute · `View.http_method_not_allowed` — `request.path`
4831. `django/views/generic/dates.py:186:16` · attribute · `WeekMixin.get_week` — `self.week`
4832. `django/views/generic/detail.py:54:16` · attribute · `SingleObjectMixin.get_object` — `queryset.model.DoesNotExist`
4833. `django/views/generic/edit.py:83:12` · attribute · `ModelFormMixin.get_form_class` — `self.fields`
4834. `django/views/generic/list.py:111:16` · attribute · `MultipleObjectMixin.get_allow_empty` — `self.allow_empty`
4835. `django/contrib/admin/checks.py:703:12` · attribute · `BaseModelAdminChecks._check_ordering` — `obj.ordering`
4836. `django/contrib/admin/filters.py:98:12` · attribute · `SimpleListFilter.__init__` — `self.parameter_name`
4837. `django/contrib/admin/helpers.py:179:39` · attribute · `AdminField.label_tag` — `self.field.label`
4838. `django/contrib/admin/models.py:147:68` · attribute · `LogEntry.__str__` — `self.object_repr`
4839. `django/contrib/admin/options.py:424:16` · attribute · `BaseModelAdmin.get_readonly_fields` — `self.readonly_fields`
4840. `django/contrib/admin/sites.py:339:27` · attribute · `AdminSite.each_context` — `self.site_title`
4841. `django/contrib/admin/templatetags/admin_list.py:90:36` · attribute · `result_headers` — `cl.list_display`
4842. `django/contrib/admin/utils.py:362:36` · attribute · `label_for_field` — `model._meta`
4843. `django/contrib/admin/views/main.py:153:30` · attribute · `ChangeList.__init__` — `self.opts.verbose_name`
4844. `django/contrib/admin/widgets.py:197:29` · attribute · `ForeignKeyRawIdWidget.label_and_url_for_value` — `self.rel.model.DoesNotExist`
4845. `django/contrib/auth/admin.py:146:46` · attribute · `UserAdmin._add_view` — `self.model.USERNAME_FIELD`
4846. `django/contrib/auth/forms.py:200:58` · attribute · `SetUnusablePasswordMixin.validate_passwords` — `self.errors`
4847. `django/contrib/auth/hashers.py:498:31` · attribute · `BCryptSHA256PasswordHasher.salt` — `self.rounds`
4848. `django/contrib/auth/management/commands/createsuperuser.py:142:24` · attribute · `Command.handle` — `self.username_field.remote_field`
4849. `django/contrib/auth/middleware.py:208:16` · attribute · `RemoteUserMiddleware.aprocess_request` — `self.force_logout_if_no_header`
4850. `django/contrib/auth/mixins.py:71:16` · attribute · `LoginRequiredMixin.dispatch` — `request.user.is_authenticated`
4851. `django/contrib/auth/models.py:151:13` · attribute · `UserManager._create_user_object` — `self.model._meta.app_label`
4852. `django/contrib/auth/tokens.py:89:13` · attribute · `PasswordResetTokenGenerator._make_token_with_timestamp` — `self.key_salt`
4853. `django/contrib/auth/views.py:81:12` · attribute · `LoginView.dispatch` — `self.redirect_authenticated_user`
4854. `django/contrib/contenttypes/admin.py:119:24` · attribute · `GenericInlineModelAdmin.get_formset` — `self.formset`
4855. `django/contrib/contenttypes/fields.py:506:12` · attribute · `GenericRelation.contribute_to_class` — `self.mti_inherited`
4856. `django/contrib/contenttypes/forms.py:31:15` · attribute · `BaseGenericInlineFormSet.__init__` — `self.ct_fk_field.name`
4857. `django/contrib/contenttypes/models.py:60:28` · attribute · `ContentTypeManager.get_for_model` — `self.db`
4858. `django/contrib/gis/db/backends/base/operations.py:190:27` · attribute · `BaseSpatialOperations.get_area_att_for_field` — `self.connection`
4859. `django/contrib/gis/db/backends/mysql/operations.py:28:16` · attribute · `MySQLOperations.select` — `self.geom_func_prefix`
4860. `django/contrib/gis/db/backends/mysql/schema.py:104:16` · attribute · `MySQLGISSchemaEditor._create_spatial_index_sql` — `self.sql_add_spatial_index`
4861. `django/contrib/gis/db/backends/oracle/schema.py:73:13` · attribute · `OracleGISSchemaEditor.delete_model` — `self.sql_clear_geometry_table_metadata`
4862. `django/contrib/gis/db/backends/postgis/base.py:136:33` · attribute · `DatabaseWrapper._register_type` — `self.alias`
4863. `django/contrib/gis/db/backends/postgis/models.py:34:13` · attribute · `PostGISGeometryColumns.__str__` — `self.srid`
4864. `django/contrib/gis/db/backends/postgis/operations.py:110:16` · attribute · `ST_Polygon.__init__` — `self.source_expressions`
4865. `django/contrib/gis/db/backends/postgis/pgraster.py:115:9` · attribute · `to_pgraster` — `rast.skew.x`
4866. `django/contrib/gis/db/backends/postgis/schema.py:43:12` · attribute · `PostGISSchemaEditor._alter_column_type_sql` — `old_field.dim`
4867. `django/contrib/gis/db/backends/spatialite/models.py:32:13` · attribute · `SpatialiteGeometryColumns.__str__` — `self.srid`
4868. `django/contrib/gis/db/backends/spatialite/schema.py:77:13` · attribute · `SpatialiteSchemaEditor.remove_geometry_metadata` — `self.sql_drop_spatial_index`
4869. `django/contrib/gis/db/models/fields.py:320:16` · attribute · `GeometryField.select_format` — `compiler.query.subquery`
4870. `django/contrib/gis/db/models/functions.py:165:16` · attribute · `Area.as_sql` — `connection.features.supports_area_geodetic`
4871. `django/contrib/gis/db/models/lookups.py:65:52` · attribute · `GISLookup.process_rhs` — `compiler.query`
4872. `django/contrib/gis/geos/linestring.py:47:22` · attribute · `LineString.__init__` — `self._minlength`
4873. `django/contrib/gis/measure.py:223:31` · attribute · `MeasureBase.default_units` — `self.LALIAS`
4874. `django/contrib/gis/serializers/geojson.py:60:25` · attribute · `Serializer.get_dump_object` — `self._geometry.srs`
4875. `django/contrib/gis/utils/layermapping.py:500:28` · attribute · `LayerMapping.verify_geom` — `geom.geom_type`
4876. `django/contrib/messages/storage/cookie.py:23:16` · attribute · `MessageEncoder.default` — `obj.extra_tags`
4877. `django/contrib/postgres/constraints.py:127:38` · attribute · `ExclusionConstraint.remove_sql` — `self.name`
4878. `django/contrib/postgres/fields/ranges.py:284:23` · attribute · `RangeContainedBy.process_lhs` — `self.lhs.output_field`
4879. `django/contrib/postgres/forms/ranges.py:84:17` · attribute · `BaseRangeField.compress` — `self.error_messages`
4880. `django/contrib/postgres/operations.py:128:13` · attribute · `AddIndexConcurrently.describe` — `self.index.name`
4881. `django/contrib/sessions/backends/cache.py:104:20` · attribute · `SessionStore.asave` — `self._cache.aset`
4882. `django/contrib/sitemaps/__init__.py:154:20` · attribute · `Sitemap._urls` — `self.x_default`
4883. `django/contrib/staticfiles/storage.py:517:16` · attribute · `ManifestFilesMixin.stored_name` — `self.manifest_strict`
4884. `django/core/handlers/asgi.py:325:27` · attribute · `ASGIHandler.send_response` — `response.status_code`
4885. `django/core/management/base.py:287:38` · attribute · `BaseCommand.__init__` — `self.style.ERROR`
4886. `django/core/management/commands/inspectdb.py:77:45` · attribute · `Command.handle_inspection` — `self.db_module`
4887. `django/core/management/commands/migrate.py:194:58` · attribute · `Command.handle` — `self.style.MIGRATE_HEADING`
4888. `django/core/management/commands/runserver.py:187:47` · attribute · `Command.on_bind` — `self.protocol`
4889. `django/core/serializers/base.py:277:20` · attribute · `DeserializedObject.save_deferred_fields` — `self.object._meta`
4890. `django/core/serializers/python.py:37:16` · attribute · `Serializer.get_dump_object` — `self.use_natural_primary_keys`
4891. `django/core/serializers/xml_serializer.py:77:22` · attribute · `Serializer.start_object` — `obj.pk`
4892. `django/core/servers/basehttp.py:161:12` · attribute · `ServerHandler.finish_response` — `self.environ`
4893. `django/core/validators.py:112:19` · attribute · `DomainNameValidator.__init__` — `self.ascii_only_tld_re`
4894. `django/db/backends/base/base.py:196:13` · attribute · `BaseDatabaseWrapper.check_database_version_supported` — `self.features.minimum_database_version`
4895. `django/db/backends/base/operations.py:744:52` · attribute · `BaseDatabaseOperations.window_frame_rows_start_end` — `self.UNBOUNDED_PRECEDING`
4896. `django/db/backends/base/schema.py:288:14` · attribute · `BaseDatabaseSchemaEditor.table_sql` — `model._meta.pk`
4897. `django/db/backends/mysql/base.py:241:39` · attribute · `DatabaseWrapper.get_connection_params` — `self.isolation_levels`
4898. `django/db/backends/mysql/introspection.py:96:13` · attribute · `DatabaseIntrospection.get_table_description` — `self.connection.mysql_is_mariadb`
4899. `django/db/backends/mysql/operations.py:322:48` · attribute · `DatabaseOperations.convert_datetimefield_value` — `self.connection.timezone`
4900. `django/db/backends/mysql/schema.py:153:39` · attribute · `DatabaseSchemaEditor._field_should_be_indexed` — `model._meta.db_table`
4901. `django/db/backends/mysql/validation.py:54:32` · attribute · `DatabaseValidation.check_field_type` — `self.connection.display_name`
4902. `django/db/backends/oracle/base.py:374:14` · attribute · `DatabaseWrapper._set_autocommit` — `self.wrap_database_errors`
4903. `django/db/backends/oracle/operations.py:735:58` · attribute · `DatabaseOperations.conditional_expression_supported_in_where_clause` — `expression.conditional`
4904. `django/db/backends/oracle/schema.py:162:17` · attribute · `DatabaseSchemaEditor._alter_field_type_workaround` — `old_field.unique`
4905. `django/db/backends/postgresql/base.py:473:14` · attribute · `DatabaseWrapper._set_autocommit` — `self.wrap_database_errors`
4906. `django/db/backends/postgresql/operations.py:345:20` · attribute · `DatabaseOperations.adapt_integerfield_value` — `self.integerfield_type_map`
4907. `django/db/backends/postgresql/schema.py:326:13` · attribute · `DatabaseSchemaEditor._delete_index_sql` — `self.sql_delete_index_concurrently`
4908. `django/db/backends/sqlite3/base.py:191:39` · attribute · `DatabaseWrapper.get_connection_params` — `self.alias`
4909. `django/db/backends/sqlite3/operations.py:279:52` · attribute · `DatabaseOperations.adapt_datetimefield_value` — `self.connection.timezone`
4910. `django/db/backends/sqlite3/schema.py:215:25` · attribute · `DatabaseSchemaEditor._remake_table` — `model._meta.db_table`
4911. `django/db/backends/utils.py:67:27` · attribute · `CursorWrapper.callproc` — `self.APPS_NOT_READY_WARNING_MSG`
4912. `django/db/migrations/autodetector.py:1565:20` · attribute · `MigrationAutodetector._get_dependencies_for_foreign_key` — `field.remote_field`
4913. `django/db/migrations/executor.py:332:12` · attribute · `MigrationExecutor.detect_soft_applied` — `migration.initial`
4914. `django/db/migrations/operations/models.py:714:32` · attribute · `AlterTogetherOptionOperation.database_forwards` — `from_state.models`
4915. `django/db/migrations/serializer.py:278:13` · attribute · `RegexSerializer.serialize` — `self.value.pattern`
4916. `django/db/migrations/state.py:30:16` · attribute · `_get_app_label_and_model_name` — `model._meta.app_label`
4917. `django/db/migrations/writer.py:279:26` · attribute · `MigrationWriter.filename` — `self.migration.name`
4918. `django/db/models/aggregates.py:122:37` · attribute · `Aggregate.as_sql` — `self.template`
4919. `django/db/models/base.py:438:16` · attribute · `ModelBase._default_manager` — `cls._meta.default_manager`
4920. `django/db/models/constraints.py:206:13` · attribute · `CheckConstraint._check` — `connection.features.supports_table_check_constraints`
4921. `django/db/models/deletion.py:199:21` · attribute · `Collector.can_fast_delete` — `objs._meta.model`
4922. `django/db/models/expressions.py:1862:12` · attribute · `OrderBy.as_sql` — `connection.features.supports_order_by_nulls_modifier`
4923. `django/db/models/fields/__init__.py:513:12` · attribute · `Field._check_deprecation_details` — `self.system_check_removed_details`
4924. `django/db/models/fields/files.py:374:31` · attribute · `FileField.formfield` — `self.max_length`
4925. `django/db/models/fields/json.py:620:16` · attribute · `KeyTransformNumericLookupMixin.process_rhs` — `connection.features.has_native_json_field`
4926. `django/db/models/fields/related.py:235:16` · attribute · `RelatedField._check_clashes` — `self.model._meta`
4927. `django/db/models/fields/related_descriptors.py:375:12` · attribute · `ForwardOneToOneDescriptor.get_object` — `self.field.remote_field.parent_link`
4928. `django/db/models/fields/related_lookups.py:48:25` · attribute · `RelatedIn.get_prep_lookup` — `self.rhs.has_select_fields`
4929. `django/db/models/fields/reverse_related.py:137:13` · attribute · `ForeignObjectRel.__repr__` — `self.related_model._meta.app_label`
4930. `django/db/models/fields/tuple_lookups.py:54:20` · attribute · `TupleLookupMixin.check_rhs_is_tuple_or_list` — `self.lookup_name`
4931. `django/db/models/indexes.py:179:63` · attribute · `Index.set_name_with_model` — `self.suffix`
4932. `django/db/models/lookups.py:703:32` · attribute · `Regex.as_sql` — `connection.operators`
4933. `django/db/models/manager.py:192:62` · attribute · `ManagerDescriptor.__get__` — `cls._meta.object_name`
4934. `django/db/models/options.py:851:30` · attribute · `Options._expire_cache` — `self.REVERSE_PROPERTIES`
4935. `django/db/models/query.py:1080:12` · attribute · `QuerySet.earliest` — `self.query.is_sliced`
4936. `django/db/models/query_utils.py:433:8` · attribute · `select_related_descend` — `field.name`
4937. `django/db/models/sql/compiler.py:581:20` · attribute · `SQLCompiler.get_combinator_sql` — `self.connection.features`
4938. `django/db/models/sql/query.py:809:21` · attribute · `Query._get_defer_select_mask` — `opts.pk`
4939. `django/db/utils.py:271:24` · attribute · `ConnectionRouter.allow_migrate_model` — `model._meta.model_name`
4940. `django/forms/boundfield.py:323:16` · attribute · `BoundField.use_fieldset` — `self.field.widget.use_fieldset`
4941. `django/forms/fields.py:393:62` · attribute · `FloatField.widget_attrs` — `widget.attrs`
4942. `django/forms/forms.py:426:21` · attribute · `BaseForm.get_initial_for_field` — `field.widget.supports_microseconds`
4943. `django/forms/formsets.py:179:70` · attribute · `BaseFormSet.total_form_count` — `self.absolute_max`
4944. `django/forms/models.py:952:21` · attribute · `BaseModelFormSet.save_new_objects` — `self.extra_forms`
4945. `django/forms/utils.py:99:28` · attribute · `RenderableFormMixin.as_div` — `self.template_name_div`
4946. `django/forms/widgets.py:470:22` · attribute · `MultipleHiddenInput.value_from_datadict` — `data.getlist`
4947. `django/middleware/cache.py:146:57` · attribute · `UpdateCacheMiddleware.process_response` — `response.render`
4948. `django/middleware/common.py:113:58` · attribute · `CommonMiddleware.process_response` — `response.content`
4949. `django/template/backends/django.py:104:42` · attribute · `Template.render` — `self.backend.engine.autoescape`
4950. `django/template/backends/jinja2.py:60:18` · attribute · `Template.__init__` — `template.filename`
4951. `django/template/base.py:536:12` · attribute · `Parser.extend_nodelist` — `node.must_be_first`
4952. `django/template/defaulttags.py:1053:20` · attribute · `load_from_library` — `library.tags`
4953. `django/template/loader_tags.py:107:14` · attribute · `ExtendsNode.find_template` — `self.origin`
4954. `django/test/client.py:145:15` · attribute · `conditional_content_removal` — `response.status_code`
4955. `django/test/runner.py:65:33` · attribute · `DebugSQLTextTestResult.stopTest` — `self.separator2`
4956. `django/test/selenium.py:230:30` · attribute · `SeleniumTestCase.take_screenshot` — `self._testMethodName`
4957. `django/test/testcases.py:265:36` · attribute · `SimpleTestCase._add_databases_failures` — `cls._disallowed_connection_methods`
4958. `django/test/utils.py:730:36` · attribute · `CaptureQueriesContext.__enter__` — `self.connection.queries_log`
4959. `django/utils/cache.py:166:33` · attribute · `get_conditional_response` — `response.status_code`
4960. `django/views/debug.py:102:38` · attribute · `get_caller` — `request.path`
4961. `django/views/generic/base.py:199:52` · attribute · `TemplateResponseMixin.render_to_response` — `self.content_type`
4962. `django/views/generic/dates.py:247:16` · attribute · `DateMixin.get_date_field` — `self.date_field`
4963. `django/views/generic/detail.py:68:12` · attribute · `SingleObjectMixin.get_queryset` — `self.queryset`
4964. `django/views/generic/edit.py:90:16` · attribute · `ModelFormMixin.get_form_class` — `self.model`
4965. `django/views/generic/list.py:115:12` · attribute · `MultipleObjectMixin.get_context_object_name` — `self.context_object_name`
4966. `django/contrib/admin/checks.py:948:12` · attribute · `ModelAdminChecks._check_list_display_links` — `obj.list_display_links`
4967. `django/contrib/admin/filters.py:234:33` · attribute · `RelatedFieldListFilter.__init__` — `field.verbose_name`
4968. `django/contrib/admin/helpers.py:210:12` · attribute · `AdminReadonlyField.__init__` — `form._meta.labels`
4969. `django/contrib/admin/models.py:241:17` · attribute · `LogEntry.get_admin_url` — `self.content_type.app_label`
4970. `django/contrib/admin/options.py:430:16` · attribute · `BaseModelAdmin.get_prepopulated_fields` — `self.prepopulated_fields`
4971. `django/contrib/admin/sites.py:340:28` · attribute · `AdminSite.each_context` — `self.site_header`
4972. `django/contrib/admin/templatetags/admin_list.py:510:24` · attribute · `admin_list_filter` — `spec.template`
4973. `django/contrib/admin/utils.py:445:19` · attribute · `display_for_field` — `field.empty_values`
4974. `django/contrib/admin/views/main.py:182:13` · attribute · `ChangeList.get_filters` — `self.model_admin.lookup_allowed`
4975. `django/contrib/admin/widgets.py:271:56` · attribute · `RelatedFieldWidgetWrapper.__init__` — `rel.model`
4976. `django/contrib/auth/admin.py:226:21` · attribute · `UserAdmin.user_change_password` — `self.opts`
4977. `django/contrib/auth/forms.py:358:54` · attribute · `AuthenticationForm.__init__` — `self.username_field.verbose_name`
4978. `django/contrib/auth/hashers.py:505:12` · attribute · `BCryptSHA256PasswordHasher.encode` — `self.digest`
4979. `django/contrib/auth/management/commands/createsuperuser.py:274:22` · attribute · `Command._get_input_message` — `field.verbose_name`
4980. `django/contrib/auth/mixins.py:86:12` · attribute · `PermissionRequiredMixin.get_permission_required` — `self.permission_required`
4981. `django/contrib/auth/models.py:151:41` · attribute · `UserManager._create_user_object` — `self.model._meta.object_name`
4982. `django/contrib/auth/views.py:81:49` · attribute · `LoginView.dispatch` — `self.request.user.is_authenticated`
4983. `django/contrib/contenttypes/admin.py:150:46` · attribute · `GenericInlineModelAdmin.get_formset` — `self.model`
4984. `django/contrib/contenttypes/fields.py:54:22` · attribute · `GenericForeignKey.contribute_to_class` — `self.attname`
4985. `django/contrib/contenttypes/forms.py:64:15` · attribute · `BaseGenericInlineFormSet.get_default_prefix` — `cls.ct_fk_field.name`
4986. `django/contrib/contenttypes/models.py:129:16` · attribute · `ContentTypeManager._add_to_cache` — `ct.app_label`
4987. `django/contrib/gis/db/backends/base/operations.py:191:16` · attribute · `BaseSpatialOperations.get_area_att_for_field` — `self.connection.features.supports_area_geodetic`
4988. `django/contrib/gis/db/backends/mysql/operations.py:74:26` · attribute · `MySQLOperations.disallowed_aggregates` — `self.connection.mysql_version`
4989. `django/contrib/gis/db/backends/mysql/schema.py:18:21` · attribute · `MySQLGISSchemaEditor.skip_default` — `self._supports_limited_data_type_defaults`
4990. `django/contrib/gis/db/backends/oracle/schema.py:52:17` · attribute · `OracleGISSchemaEditor.column_sql` — `self.sql_add_geometry_metadata`
4991. `django/contrib/gis/db/backends/postgis/operations.py:249:12` · attribute · `PostGISOperations.geo_db_type` — `f.geom_type`
4992. `django/contrib/gis/db/backends/postgis/pgraster.py:116:9` · attribute · `to_pgraster` — `rast.skew.y`
4993. `django/contrib/gis/db/backends/postgis/schema.py:43:35` · attribute · `PostGISSchemaEditor._alter_column_type_sql` — `new_field.dim`
4994. `django/contrib/gis/db/backends/spatialite/schema.py:141:13` · attribute · `SpatialiteSchemaEditor.alter_db_table` — `self.connection.features.ignores_table_name_case`
4995. `django/contrib/gis/db/models/fields.py:400:17` · attribute · `RasterField._check_connection` — `connection.features.gis_enabled`
4996. `django/contrib/gis/db/models/functions.py:448:21` · attribute · `Length.as_sql` — `connection.features.supports_length_geodetic`
4997. `django/contrib/gis/db/models/lookups.py:341:17` · attribute · `DWithinLookup.process_distance` — `connection.features.supports_dwithin_distance_expr`
4998. `django/contrib/gis/geos/linestring.py:106:20` · attribute · `LineString.__len__` — `self._cs`
4999. `django/contrib/gis/utils/layermapping.py:255:25` · attribute · `LayerMapping.check_layer` — `self.layer.geom_type`
5000. `django/contrib/messages/storage/cookie.py:92:54` · attribute · `CookieStorage.__init__` — `self.key_salt`
