# 5,000 Django class initializers and callable lookups

Each class assignment runs with fixture operands. Each callable case runs the original Django admindocs get_view_name() and checks its name, defining module, qualified name, and raw docstring. The callback fixtures retain the original location in the module/class hierarchy, parameter list, supported decorator, and docstring. Callback bodies and package initialization are isolated. Locations use one-based lines and byte columns.

1. `django/contrib/admin/apps.py:13:5` · class assignment · `django.contrib.admin.apps.SimpleAdminConfig.verbose_name` — `verbose_name = _('Administration')`
2. `django/contrib/admin/filters.py:172:5` · class assignment · `django.contrib.admin.filters.FieldListFilter._field_list_filters` — `_field_list_filters = []`
3. `django/contrib/admin/helpers.py:31:5` · class assignment · `django.contrib.admin.helpers.ActionForm.action` — `action = forms.ChoiceField(label=_('Action:'))`
4. `django/contrib/admin/helpers.py:32:5` · class assignment · `django.contrib.admin.helpers.ActionForm.select_across` — `select_across = forms.BooleanField(label='', required=False, initial=0, widget=forms.HiddenInput({'class': 'select-across'}))`
5. `django/contrib/admin/migrations/0001_initial.py:7:5` · class assignment · `django.contrib.admin.migrations.0001_initial.Migration.dependencies` — `dependencies = [migrations.swappable_dependency(settings.AUTH_USER_MODEL), ('contenttypes', '__first__')]`
6. `django/contrib/admin/migrations/0001_initial.py:12:5` · class assignment · `django.contrib.admin.migrations.0001_initial.Migration.operations` — `operations = [migrations.CreateModel(name='LogEntry', fields=[('id', models.AutoField(verbose_name='ID', serialize=False, auto_created=True, primary_key=True)), ('action_time', models.DateTimeField(auto_now=True, verbose_name='action time')), ('object_id', models.TextField(null=True, verbose_name='object id', blank=True)), ('object_repr', models.CharField(max_length=200, verbose_name='object repr')), ('action_flag', models.PositiveSmallIntegerField(verbose_name='action flag')), ('change_message', models.TextField(verbose_name='change message', blank=True)), ('content_type', models.ForeignKey(on_delete=models.SET_NULL, blank=True, null=True, to='contenttypes.ContentType', verbose_name='content type')), ('user', models.ForeignKey(to=settings.AUTH_USER_MODEL, on_delete=models.CASCADE, verbose_name='user'))], options={'ordering': ['-action_time'], 'db_table': 'django_admin_log', 'verbose_name': 'log entry', 'verbose_name_plural': 'log entries'}, bases=(models.Model,), managers=[('objects', django.contrib.admin.models.LogEntryManager())])]`
7. `django/contrib/admin/migrations/0002_logentry_remove_auto_add.py:6:5` · class assignment · `django.contrib.admin.migrations.0002_logentry_remove_auto_add.Migration.dependencies` — `dependencies = [('admin', '0001_initial')]`
8. `django/contrib/admin/migrations/0002_logentry_remove_auto_add.py:11:5` · class assignment · `django.contrib.admin.migrations.0002_logentry_remove_auto_add.Migration.operations` — `operations = [migrations.AlterField(model_name='logentry', name='action_time', field=models.DateTimeField(verbose_name='action time', default=timezone.now, editable=False))]`
9. `django/contrib/admin/migrations/0003_logentry_add_action_flag_choices.py:5:5` · class assignment · `django.contrib.admin.migrations.0003_logentry_add_action_flag_choices.Migration.dependencies` — `dependencies = [('admin', '0002_logentry_remove_auto_add')]`
10. `django/contrib/admin/migrations/0003_logentry_add_action_flag_choices.py:10:5` · class assignment · `django.contrib.admin.migrations.0003_logentry_add_action_flag_choices.Migration.operations` — `operations = [migrations.AlterField(model_name='logentry', name='action_flag', field=models.PositiveSmallIntegerField(choices=[(1, 'Addition'), (2, 'Change'), (3, 'Deletion')], verbose_name='action flag'))]`
11. `django/contrib/admin/models.py:107:5` · class assignment · `django.contrib.admin.models.LogEntry.action_time` — `action_time = models.DateTimeField(_('action time'), default=timezone.now, editable=False)`
12. `django/contrib/admin/models.py:112:5` · class assignment · `django.contrib.admin.models.LogEntry.user` — `user = models.ForeignKey(settings.AUTH_USER_MODEL, models.CASCADE, verbose_name=_('user'))`
13. `django/contrib/admin/models.py:117:5` · class assignment · `django.contrib.admin.models.LogEntry.content_type` — `content_type = models.ForeignKey(ContentType, models.SET_NULL, verbose_name=_('content type'), blank=True, null=True)`
14. `django/contrib/admin/models.py:124:5` · class assignment · `django.contrib.admin.models.LogEntry.object_id` — `object_id = models.TextField(_('object id'), blank=True, null=True)`
15. `django/contrib/admin/models.py:127:5` · class assignment · `django.contrib.admin.models.LogEntry.object_repr` — `object_repr = models.CharField(_('object repr'), max_length=200)`
16. `django/contrib/admin/models.py:128:5` · class assignment · `django.contrib.admin.models.LogEntry.action_flag` — `action_flag = models.PositiveSmallIntegerField(_('action flag'), choices=ACTION_FLAG_CHOICES)`
17. `django/contrib/admin/models.py:132:5` · class assignment · `django.contrib.admin.models.LogEntry.change_message` — `change_message = models.TextField(_('change message'), blank=True)`
18. `django/contrib/admin/models.py:134:5` · class assignment · `django.contrib.admin.models.LogEntry.objects` — `objects = LogEntryManager()`
19. `django/contrib/admin/options.py:133:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.autocomplete_fields` — `autocomplete_fields = ()`
20. `django/contrib/admin/options.py:134:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.raw_id_fields` — `raw_id_fields = ()`
21. `django/contrib/admin/options.py:138:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.form` — `form = forms.ModelForm`
22. `django/contrib/admin/options.py:139:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.filter_vertical` — `filter_vertical = ()`
23. `django/contrib/admin/options.py:140:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.filter_horizontal` — `filter_horizontal = ()`
24. `django/contrib/admin/options.py:141:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.radio_fields` — `radio_fields = {}`
25. `django/contrib/admin/options.py:142:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.prepopulated_fields` — `prepopulated_fields = {}`
26. `django/contrib/admin/options.py:143:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.formfield_overrides` — `formfield_overrides = {}`
27. `django/contrib/admin/options.py:144:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.readonly_fields` — `readonly_fields = ()`
28. `django/contrib/admin/options.py:149:5` · class assignment · `django.contrib.admin.options.BaseModelAdmin.checks_class` — `checks_class = BaseModelAdminChecks`
29. `django/contrib/admin/options.py:648:5` · class assignment · `django.contrib.admin.options.ModelAdmin.list_display` — `list_display = ('__str__',)`
30. `django/contrib/admin/options.py:649:5` · class assignment · `django.contrib.admin.options.ModelAdmin.list_display_links` — `list_display_links = ()`
31. `django/contrib/admin/options.py:650:5` · class assignment · `django.contrib.admin.options.ModelAdmin.list_filter` — `list_filter = ()`
32. `django/contrib/admin/options.py:654:5` · class assignment · `django.contrib.admin.options.ModelAdmin.list_editable` — `list_editable = ()`
33. `django/contrib/admin/options.py:655:5` · class assignment · `django.contrib.admin.options.ModelAdmin.search_fields` — `search_fields = ()`
34. `django/contrib/admin/options.py:661:5` · class assignment · `django.contrib.admin.options.ModelAdmin.paginator` — `paginator = Paginator`
35. `django/contrib/admin/options.py:663:5` · class assignment · `django.contrib.admin.options.ModelAdmin.show_facets` — `show_facets = ShowFacets.ALLOW`
36. `django/contrib/admin/options.py:664:5` · class assignment · `django.contrib.admin.options.ModelAdmin.inlines` — `inlines = ()`
37. `django/contrib/admin/options.py:676:5` · class assignment · `django.contrib.admin.options.ModelAdmin.actions` — `actions = ()`
38. `django/contrib/admin/options.py:677:5` · class assignment · `django.contrib.admin.options.ModelAdmin.action_form` — `action_form = helpers.ActionForm`
39. `django/contrib/admin/options.py:681:5` · class assignment · `django.contrib.admin.options.ModelAdmin.checks_class` — `checks_class = ModelAdminChecks`
40. `django/contrib/admin/options.py:2400:5` · class assignment · `django.contrib.admin.options.InlineModelAdmin.formset` — `formset = BaseInlineFormSet`
41. `django/contrib/admin/options.py:2409:5` · class assignment · `django.contrib.admin.options.InlineModelAdmin.checks_class` — `checks_class = InlineModelAdminChecks`
42. `django/contrib/admin/sites.py:40:5` · class assignment · `django.contrib.admin.sites.AdminSite.site_title` — `site_title = gettext_lazy('Django site admin')`
43. `django/contrib/admin/sites.py:43:5` · class assignment · `django.contrib.admin.sites.AdminSite.site_header` — `site_header = gettext_lazy('Django administration')`
44. `django/contrib/admin/sites.py:46:5` · class assignment · `django.contrib.admin.sites.AdminSite.index_title` — `index_title = gettext_lazy('Site administration')`
45. `django/contrib/admin/tests.py:23:5` · class assignment · `django.contrib.admin.tests.AdminSeleniumTestCase.available_apps` — `available_apps = ['django.contrib.admin', 'django.contrib.auth', 'django.contrib.contenttypes', 'django.contrib.sessions', 'django.contrib.sites']`
46. `django/contrib/admin/views/main.py:69:5` · class assignment · `django.contrib.admin.views.main.ChangeList.search_form_class` — `search_form_class = ChangeListSearchForm`
47. `django/contrib/admindocs/apps.py:7:5` · class assignment · `django.contrib.admindocs.apps.AdminDocsConfig.verbose_name` — `verbose_name = _('Administrative Documentation')`
48. `django/contrib/auth/admin.py:30:5` · class assignment · `django.contrib.auth.admin.GroupAdmin.search_fields` — `search_fields = ('name',)`
49. `django/contrib/auth/admin.py:31:5` · class assignment · `django.contrib.auth.admin.GroupAdmin.ordering` — `ordering = ('name',)`
50. `django/contrib/auth/admin.py:32:5` · class assignment · `django.contrib.auth.admin.GroupAdmin.filter_horizontal` — `filter_horizontal = ('permissions',)`
51. `django/contrib/auth/admin.py:47:5` · class assignment · `django.contrib.auth.admin.UserAdmin.fieldsets` — `fieldsets = ((None, {'fields': ('username', 'password')}), (_('Personal info'), {'fields': ('first_name', 'last_name', 'email')}), (_('Permissions'), {'fields': ('is_active', 'is_staff', 'is_superuser', 'groups', 'user_permissions')}), (_('Important dates'), {'fields': ('last_login', 'date_joined')}))`
52. `django/contrib/auth/admin.py:64:5` · class assignment · `django.contrib.auth.admin.UserAdmin.add_fieldsets` — `add_fieldsets = ((None, {'classes': ('wide',), 'fields': ('username', 'usable_password', 'password1', 'password2')}),)`
53. `django/contrib/auth/admin.py:73:5` · class assignment · `django.contrib.auth.admin.UserAdmin.form` — `form = UserChangeForm`
54. `django/contrib/auth/admin.py:74:5` · class assignment · `django.contrib.auth.admin.UserAdmin.add_form` — `add_form = AdminUserCreationForm`
55. `django/contrib/auth/admin.py:75:5` · class assignment · `django.contrib.auth.admin.UserAdmin.change_password_form` — `change_password_form = AdminPasswordChangeForm`
56. `django/contrib/auth/admin.py:76:5` · class assignment · `django.contrib.auth.admin.UserAdmin.list_display` — `list_display = ('username', 'email', 'first_name', 'last_name', 'is_staff')`
57. `django/contrib/auth/admin.py:77:5` · class assignment · `django.contrib.auth.admin.UserAdmin.list_filter` — `list_filter = ('is_staff', 'is_superuser', 'is_active', 'groups')`
58. `django/contrib/auth/admin.py:78:5` · class assignment · `django.contrib.auth.admin.UserAdmin.search_fields` — `search_fields = ('username', 'first_name', 'last_name', 'email')`
59. `django/contrib/auth/admin.py:79:5` · class assignment · `django.contrib.auth.admin.UserAdmin.ordering` — `ordering = ('username',)`
60. `django/contrib/auth/admin.py:80:5` · class assignment · `django.contrib.auth.admin.UserAdmin.filter_horizontal` — `filter_horizontal = ('groups', 'user_permissions')`
61. `django/contrib/auth/apps.py:16:5` · class assignment · `django.contrib.auth.apps.AuthConfig.verbose_name` — `verbose_name = _('Authentication and Authorization')`
62. `django/contrib/auth/base_user.py:44:5` · class assignment · `django.contrib.auth.base_user.AbstractBaseUser.password` — `password = models.CharField(_('password'), max_length=128)`
63. `django/contrib/auth/base_user.py:45:5` · class assignment · `django.contrib.auth.base_user.AbstractBaseUser.last_login` — `last_login = models.DateTimeField(_('last login'), blank=True, null=True)`
64. `django/contrib/auth/base_user.py:49:5` · class assignment · `django.contrib.auth.base_user.AbstractBaseUser.REQUIRED_FIELDS` — `REQUIRED_FIELDS = []`
65. `django/contrib/auth/forms.py:71:5` · class assignment · `django.contrib.auth.forms.ReadOnlyPasswordHashField.widget` — `widget = ReadOnlyPasswordHashWidget`
66. `django/contrib/auth/forms.py:104:5` · class assignment · `django.contrib.auth.forms.SetPasswordMixin.error_messages` — `error_messages = {'password_mismatch': _('The two password fields didn’t match.')}`
67. `django/contrib/auth/forms.py:165:5` · class assignment · `django.contrib.auth.forms.SetUnusablePasswordMixin.usable_password_help_text` — `usable_password_help_text = _('Whether the user will be able to authenticate using a password or not. If disabled, they may still be able to authenticate using other backends, such as Single Sign-On or LDAP.')`
68. `django/contrib/auth/forms.py:293:5` · class assignment · `django.contrib.auth.forms.UserChangeForm.password` — `password = ReadOnlyPasswordHashField(label=_('Password'), help_text=_('Raw passwords are not stored, so there is no way to see the user’s password.'))`
69. `django/contrib/auth/forms.py:328:5` · class assignment · `django.contrib.auth.forms.AuthenticationForm.username` — `username = UsernameField(widget=forms.TextInput(attrs={'autofocus': True}))`
70. `django/contrib/auth/forms.py:329:5` · class assignment · `django.contrib.auth.forms.AuthenticationForm.password` — `password = forms.CharField(label=_('Password'), strip=False, widget=forms.PasswordInput(attrs={'autocomplete': 'current-password'}))`
71. `django/contrib/auth/forms.py:335:5` · class assignment · `django.contrib.auth.forms.AuthenticationForm.error_messages` — `error_messages = {'invalid_login': _('Please enter a correct %(username)s and password. Note that both fields may be case-sensitive.'), 'inactive': _('This account is inactive.')}`
72. `django/contrib/auth/forms.py:405:5` · class assignment · `django.contrib.auth.forms.PasswordResetForm.email` — `email = forms.EmailField(label=_('Email'), max_length=254, widget=forms.EmailInput(attrs={'autocomplete': 'email'}))`
73. `django/contrib/auth/forms.py:543:5` · class assignment · `django.contrib.auth.forms.PasswordChangeForm.old_password` — `old_password = forms.CharField(label=_('Old password'), strip=False, widget=forms.PasswordInput(attrs={'autocomplete': 'current-password', 'autofocus': True}))`
74. `django/contrib/auth/forms.py:551:5` · class assignment · `django.contrib.auth.forms.PasswordChangeForm.field_order` — `field_order = ['old_password', 'new_password1', 'new_password2']`
75. `django/contrib/auth/forms.py:611:5` · class assignment · `django.contrib.auth.forms.AdminUserCreationForm.usable_password` — `usable_password = SetUnusablePasswordMixin.create_usable_password_field()`
76. `django/contrib/auth/hashers.py:322:5` · class assignment · `django.contrib.auth.hashers.PBKDF2PasswordHasher.digest` — `digest = hashlib.sha256`
77. `django/contrib/auth/hashers.py:376:5` · class assignment · `django.contrib.auth.hashers.PBKDF2SHA1PasswordHasher.digest` — `digest = hashlib.sha1`
78. `django/contrib/auth/hashers.py:492:5` · class assignment · `django.contrib.auth.hashers.BCryptSHA256PasswordHasher.digest` — `digest = hashlib.sha256`
79. `django/contrib/auth/hashers.py:493:5` · class assignment · `django.contrib.auth.hashers.BCryptSHA256PasswordHasher.library` — `library = ('bcrypt', 'bcrypt')`
80. `django/contrib/auth/management/commands/changepassword.py:15:5` · class assignment · `django.contrib.auth.management.commands.changepassword.Command.requires_system_checks` — `requires_system_checks = []`
81. `django/contrib/auth/management/commands/createsuperuser.py:29:5` · class assignment · `django.contrib.auth.management.commands.createsuperuser.Command.stealth_options` — `stealth_options = ('stdin',)`
82. `django/contrib/auth/middleware.py:51:5` · class assignment · `django.contrib.auth.middleware.LoginRequiredMiddleware.redirect_field_name` — `redirect_field_name = REDIRECT_FIELD_NAME`
83. `django/contrib/auth/migrations/0001_initial.py:8:5` · class assignment · `django.contrib.auth.migrations.0001_initial.Migration.dependencies` — `dependencies = [('contenttypes', '__first__')]`
84. `django/contrib/auth/migrations/0002_alter_permission_name_max_length.py:5:5` · class assignment · `django.contrib.auth.migrations.0002_alter_permission_name_max_length.Migration.dependencies` — `dependencies = [('auth', '0001_initial')]`
85. `django/contrib/auth/migrations/0002_alter_permission_name_max_length.py:9:5` · class assignment · `django.contrib.auth.migrations.0002_alter_permission_name_max_length.Migration.operations` — `operations = [migrations.AlterField(model_name='permission', name='name', field=models.CharField(max_length=255, verbose_name='name'))]`
86. `django/contrib/auth/migrations/0003_alter_user_email_max_length.py:5:5` · class assignment · `django.contrib.auth.migrations.0003_alter_user_email_max_length.Migration.dependencies` — `dependencies = [('auth', '0002_alter_permission_name_max_length')]`
87. `django/contrib/auth/migrations/0003_alter_user_email_max_length.py:9:5` · class assignment · `django.contrib.auth.migrations.0003_alter_user_email_max_length.Migration.operations` — `operations = [migrations.AlterField(model_name='user', name='email', field=models.EmailField(max_length=254, verbose_name='email address', blank=True))]`
88. `django/contrib/auth/migrations/0004_alter_user_username_opts.py:6:5` · class assignment · `django.contrib.auth.migrations.0004_alter_user_username_opts.Migration.dependencies` — `dependencies = [('auth', '0003_alter_user_email_max_length')]`
89. `django/contrib/auth/migrations/0004_alter_user_username_opts.py:11:5` · class assignment · `django.contrib.auth.migrations.0004_alter_user_username_opts.Migration.operations` — `operations = [migrations.AlterField(model_name='user', name='username', field=models.CharField(error_messages={'unique': 'A user with that username already exists.'}, max_length=30, validators=[validators.UnicodeUsernameValidator()], help_text='Required. 30 characters or fewer. Letters, digits and @/./+/-/_ only.', unique=True, verbose_name='username'))]`
90. `django/contrib/auth/migrations/0005_alter_user_last_login_null.py:5:5` · class assignment · `django.contrib.auth.migrations.0005_alter_user_last_login_null.Migration.dependencies` — `dependencies = [('auth', '0004_alter_user_username_opts')]`
91. `django/contrib/auth/migrations/0005_alter_user_last_login_null.py:9:5` · class assignment · `django.contrib.auth.migrations.0005_alter_user_last_login_null.Migration.operations` — `operations = [migrations.AlterField(model_name='user', name='last_login', field=models.DateTimeField(null=True, verbose_name='last login', blank=True))]`
92. `django/contrib/auth/migrations/0006_require_contenttypes_0002.py:5:5` · class assignment · `django.contrib.auth.migrations.0006_require_contenttypes_0002.Migration.dependencies` — `dependencies = [('auth', '0005_alter_user_last_login_null'), ('contenttypes', '0002_remove_content_type_name')]`
93. `django/contrib/auth/migrations/0006_require_contenttypes_0002.py:10:5` · class assignment · `django.contrib.auth.migrations.0006_require_contenttypes_0002.Migration.operations` — `operations = []`
94. `django/contrib/auth/migrations/0007_alter_validators_add_error_messages.py:6:5` · class assignment · `django.contrib.auth.migrations.0007_alter_validators_add_error_messages.Migration.dependencies` — `dependencies = [('auth', '0006_require_contenttypes_0002')]`
95. `django/contrib/auth/migrations/0007_alter_validators_add_error_messages.py:10:5` · class assignment · `django.contrib.auth.migrations.0007_alter_validators_add_error_messages.Migration.operations` — `operations = [migrations.AlterField(model_name='user', name='username', field=models.CharField(error_messages={'unique': 'A user with that username already exists.'}, help_text='Required. 30 characters or fewer. Letters, digits and @/./+/-/_ only.', max_length=30, unique=True, validators=[validators.UnicodeUsernameValidator()], verbose_name='username'))]`
96. `django/contrib/auth/migrations/0008_alter_user_username_max_length.py:6:5` · class assignment · `django.contrib.auth.migrations.0008_alter_user_username_max_length.Migration.dependencies` — `dependencies = [('auth', '0007_alter_validators_add_error_messages')]`
97. `django/contrib/auth/migrations/0008_alter_user_username_max_length.py:10:5` · class assignment · `django.contrib.auth.migrations.0008_alter_user_username_max_length.Migration.operations` — `operations = [migrations.AlterField(model_name='user', name='username', field=models.CharField(error_messages={'unique': 'A user with that username already exists.'}, help_text='Required. 150 characters or fewer. Letters, digits and @/./+/-/_ only.', max_length=150, unique=True, validators=[validators.UnicodeUsernameValidator()], verbose_name='username'))]`
98. `django/contrib/auth/migrations/0009_alter_user_last_name_max_length.py:5:5` · class assignment · `django.contrib.auth.migrations.0009_alter_user_last_name_max_length.Migration.dependencies` — `dependencies = [('auth', '0008_alter_user_username_max_length')]`
99. `django/contrib/auth/migrations/0009_alter_user_last_name_max_length.py:9:5` · class assignment · `django.contrib.auth.migrations.0009_alter_user_last_name_max_length.Migration.operations` — `operations = [migrations.AlterField(model_name='user', name='last_name', field=models.CharField(blank=True, max_length=150, verbose_name='last name'))]`
100. `django/contrib/auth/migrations/0010_alter_group_name_max_length.py:5:5` · class assignment · `django.contrib.auth.migrations.0010_alter_group_name_max_length.Migration.dependencies` — `dependencies = [('auth', '0009_alter_user_last_name_max_length')]`
101. `django/contrib/auth/migrations/0010_alter_group_name_max_length.py:9:5` · class assignment · `django.contrib.auth.migrations.0010_alter_group_name_max_length.Migration.operations` — `operations = [migrations.AlterField(model_name='group', name='name', field=models.CharField(max_length=150, unique=True, verbose_name='name'))]`
102. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:68:5` · class assignment · `django.contrib.auth.migrations.0011_update_proxy_permissions.Migration.dependencies` — `dependencies = [('auth', '0010_alter_group_name_max_length'), ('contenttypes', '0002_remove_content_type_name')]`
103. `django/contrib/auth/migrations/0011_update_proxy_permissions.py:72:5` · class assignment · `django.contrib.auth.migrations.0011_update_proxy_permissions.Migration.operations` — `operations = [migrations.RunPython(update_proxy_model_permissions, revert_proxy_model_permissions)]`
104. `django/contrib/auth/migrations/0012_alter_user_first_name_max_length.py:5:5` · class assignment · `django.contrib.auth.migrations.0012_alter_user_first_name_max_length.Migration.dependencies` — `dependencies = [('auth', '0011_update_proxy_permissions')]`
105. `django/contrib/auth/migrations/0012_alter_user_first_name_max_length.py:9:5` · class assignment · `django.contrib.auth.migrations.0012_alter_user_first_name_max_length.Migration.operations` — `operations = [migrations.AlterField(model_name='user', name='first_name', field=models.CharField(blank=True, max_length=150, verbose_name='first name'))]`
106. `django/contrib/auth/mixins.py:19:5` · class assignment · `django.contrib.auth.mixins.AccessMixin.redirect_field_name` — `redirect_field_name = REDIRECT_FIELD_NAME`
107. `django/contrib/auth/models.py:63:5` · class assignment · `django.contrib.auth.models.Permission.name` — `name = models.CharField(_('name'), max_length=255)`
108. `django/contrib/auth/models.py:64:5` · class assignment · `django.contrib.auth.models.Permission.content_type` — `content_type = models.ForeignKey(ContentType, models.CASCADE, verbose_name=_('content type'))`
109. `django/contrib/auth/models.py:69:5` · class assignment · `django.contrib.auth.models.Permission.codename` — `codename = models.CharField(_('codename'), max_length=100)`
110. `django/contrib/auth/models.py:71:5` · class assignment · `django.contrib.auth.models.Permission.objects` — `objects = PermissionManager()`
111. `django/contrib/auth/models.py:120:5` · class assignment · `django.contrib.auth.models.Group.name` — `name = models.CharField(_('name'), max_length=150, unique=True)`
112. `django/contrib/auth/models.py:121:5` · class assignment · `django.contrib.auth.models.Group.permissions` — `permissions = models.ManyToManyField(Permission, verbose_name=_('permissions'), blank=True)`
113. `django/contrib/auth/models.py:127:5` · class assignment · `django.contrib.auth.models.Group.objects` — `objects = GroupManager()`
114. `django/contrib/auth/models.py:323:5` · class assignment · `django.contrib.auth.models.PermissionsMixin.is_superuser` — `is_superuser = models.BooleanField(_('superuser status'), default=False, help_text=_('Designates that this user has all permissions without explicitly assigning them.'))`
115. `django/contrib/auth/models.py:331:5` · class assignment · `django.contrib.auth.models.PermissionsMixin.groups` — `groups = models.ManyToManyField(Group, verbose_name=_('groups'), blank=True, help_text=_('The groups this user belongs to. A user will get all permissions granted to each of their groups.'), related_name='user_set', related_query_name='user')`
116. `django/contrib/auth/models.py:342:5` · class assignment · `django.contrib.auth.models.PermissionsMixin.user_permissions` — `user_permissions = models.ManyToManyField(Permission, verbose_name=_('user permissions'), blank=True, help_text=_('Specific permissions for this user.'), related_name='user_set', related_query_name='user')`
117. `django/contrib/auth/models.py:454:5` · class assignment · `django.contrib.auth.models.AbstractUser.username_validator` — `username_validator = UnicodeUsernameValidator()`
118. `django/contrib/auth/models.py:456:5` · class assignment · `django.contrib.auth.models.AbstractUser.username` — `username = models.CharField(_('username'), max_length=150, unique=True, help_text=_('Required. 150 characters or fewer. Letters, digits and @/./+/-/_ only.'), validators=[username_validator], error_messages={'unique': _('A user with that username already exists.')})`
119. `django/contrib/auth/models.py:468:5` · class assignment · `django.contrib.auth.models.AbstractUser.first_name` — `first_name = models.CharField(_('first name'), max_length=150, blank=True)`
120. `django/contrib/auth/models.py:469:5` · class assignment · `django.contrib.auth.models.AbstractUser.last_name` — `last_name = models.CharField(_('last name'), max_length=150, blank=True)`
121. `django/contrib/auth/models.py:470:5` · class assignment · `django.contrib.auth.models.AbstractUser.email` — `email = models.EmailField(_('email address'), blank=True)`
122. `django/contrib/auth/models.py:471:5` · class assignment · `django.contrib.auth.models.AbstractUser.is_staff` — `is_staff = models.BooleanField(_('staff status'), default=False, help_text=_('Designates whether the user can log into this admin site.'))`
123. `django/contrib/auth/models.py:476:5` · class assignment · `django.contrib.auth.models.AbstractUser.is_active` — `is_active = models.BooleanField(_('active'), default=True, help_text=_('Designates whether this user should be treated as active. Unselect this instead of deleting accounts.'))`
124. `django/contrib/auth/models.py:484:5` · class assignment · `django.contrib.auth.models.AbstractUser.date_joined` — `date_joined = models.DateTimeField(_('date joined'), default=timezone.now)`
125. `django/contrib/auth/models.py:486:5` · class assignment · `django.contrib.auth.models.AbstractUser.objects` — `objects = UserManager()`
126. `django/contrib/auth/models.py:490:5` · class assignment · `django.contrib.auth.models.AbstractUser.REQUIRED_FIELDS` — `REQUIRED_FIELDS = ['email']`
127. `django/contrib/auth/models.py:536:5` · class assignment · `django.contrib.auth.models.AnonymousUser._groups` — `_groups = EmptyManager(Group)`
128. `django/contrib/auth/models.py:537:5` · class assignment · `django.contrib.auth.models.AnonymousUser._user_permissions` — `_user_permissions = EmptyManager(Permission)`
129. `django/contrib/auth/password_validation.py:175:5` · class assignment · `django.contrib.auth.password_validation.UserAttributeSimilarityValidator.DEFAULT_USER_ATTRIBUTES` — `DEFAULT_USER_ATTRIBUTES = ('username', 'first_name', 'last_name', 'email')`
130. `django/contrib/auth/validators.py:11:5` · class assignment · `django.contrib.auth.validators.ASCIIUsernameValidator.message` — `message = _('Enter a valid username. This value may contain only unaccented lowercase a-z and uppercase A-Z letters, numbers, and @/./+/-/_ characters.')`
131. `django/contrib/auth/validators.py:15:5` · class assignment · `django.contrib.auth.validators.ASCIIUsernameValidator.flags` — `flags = re.ASCII`
132. `django/contrib/auth/validators.py:21:5` · class assignment · `django.contrib.auth.validators.UnicodeUsernameValidator.message` — `message = _('Enter a valid username. This value may contain only letters, numbers, and @/./+/-/_ characters.')`
133. `django/contrib/auth/views.py:37:5` · class assignment · `django.contrib.auth.views.RedirectURLMixin.redirect_field_name` — `redirect_field_name = REDIRECT_FIELD_NAME`
134. `django/contrib/auth/views.py:71:5` · class assignment · `django.contrib.auth.views.LoginView.form_class` — `form_class = AuthenticationForm`
135. `django/contrib/auth/views.py:130:5` · class assignment · `django.contrib.auth.views.LogoutView.http_method_names` — `http_method_names = ['post', 'options']`
136. `django/contrib/auth/views.py:218:5` · class assignment · `django.contrib.auth.views.PasswordResetView.form_class` — `form_class = PasswordResetForm`
137. `django/contrib/auth/views.py:222:5` · class assignment · `django.contrib.auth.views.PasswordResetView.success_url` — `success_url = reverse_lazy('password_reset_done')`
138. `django/contrib/auth/views.py:224:5` · class assignment · `django.contrib.auth.views.PasswordResetView.title` — `title = _('Password reset')`
139. `django/contrib/auth/views.py:225:5` · class assignment · `django.contrib.auth.views.PasswordResetView.token_generator` — `token_generator = default_token_generator`
140. `django/contrib/auth/views.py:252:5` · class assignment · `django.contrib.auth.views.PasswordResetDoneView.title` — `title = _('Password reset sent')`
141. `django/contrib/auth/views.py:257:5` · class assignment · `django.contrib.auth.views.PasswordResetConfirmView.form_class` — `form_class = SetPasswordForm`
142. `django/contrib/auth/views.py:261:5` · class assignment · `django.contrib.auth.views.PasswordResetConfirmView.success_url` — `success_url = reverse_lazy('password_reset_complete')`
143. `django/contrib/auth/views.py:263:5` · class assignment · `django.contrib.auth.views.PasswordResetConfirmView.title` — `title = _('Enter new password')`
144. `django/contrib/auth/views.py:264:5` · class assignment · `django.contrib.auth.views.PasswordResetConfirmView.token_generator` — `token_generator = default_token_generator`
145. `django/contrib/auth/views.py:346:5` · class assignment · `django.contrib.auth.views.PasswordResetCompleteView.title` — `title = _('Password reset complete')`
146. `django/contrib/auth/views.py:355:5` · class assignment · `django.contrib.auth.views.PasswordChangeView.form_class` — `form_class = PasswordChangeForm`
147. `django/contrib/auth/views.py:356:5` · class assignment · `django.contrib.auth.views.PasswordChangeView.success_url` — `success_url = reverse_lazy('password_change_done')`
148. `django/contrib/auth/views.py:358:5` · class assignment · `django.contrib.auth.views.PasswordChangeView.title` — `title = _('Password change')`
149. `django/contrib/auth/views.py:381:5` · class assignment · `django.contrib.auth.views.PasswordChangeDoneView.title` — `title = _('Password change successful')`
150. `django/contrib/contenttypes/admin.py:94:5` · class assignment · `django.contrib.contenttypes.admin.GenericInlineModelAdmin.formset` — `formset = BaseGenericInlineFormSet`
151. `django/contrib/contenttypes/admin.py:96:5` · class assignment · `django.contrib.contenttypes.admin.GenericInlineModelAdmin.checks_class` — `checks_class = GenericInlineModelAdminChecks`
152. `django/contrib/contenttypes/apps.py:16:5` · class assignment · `django.contrib.contenttypes.apps.ContentTypesConfig.verbose_name` — `verbose_name = _('Content Types')`
153. `django/contrib/contenttypes/fields.py:319:5` · class assignment · `django.contrib.contenttypes.fields.GenericRelation.rel_class` — `rel_class = GenericRel`
154. `django/contrib/contenttypes/migrations/0001_initial.py:6:5` · class assignment · `django.contrib.contenttypes.migrations.0001_initial.Migration.dependencies` — `dependencies = []`
155. `django/contrib/contenttypes/migrations/0002_remove_content_type_name.py:16:5` · class assignment · `django.contrib.contenttypes.migrations.0002_remove_content_type_name.Migration.dependencies` — `dependencies = [('contenttypes', '0001_initial')]`
156. `django/contrib/contenttypes/models.py:135:5` · class assignment · `django.contrib.contenttypes.models.ContentType.app_label` — `app_label = models.CharField(max_length=100)`
157. `django/contrib/contenttypes/models.py:136:5` · class assignment · `django.contrib.contenttypes.models.ContentType.model` — `model = models.CharField(_('python model class name'), max_length=100)`
158. `django/contrib/contenttypes/models.py:137:5` · class assignment · `django.contrib.contenttypes.models.ContentType.objects` — `objects = ContentTypeManager()`
159. `django/contrib/flatpages/admin.py:9:5` · class assignment · `django.contrib.flatpages.admin.FlatPageAdmin.form` — `form = FlatpageForm`
160. `django/contrib/flatpages/admin.py:10:5` · class assignment · `django.contrib.flatpages.admin.FlatPageAdmin.fieldsets` — `fieldsets = ((None, {'fields': ('url', 'title', 'content', 'sites')}), (_('Advanced options'), {'classes': ('collapse',), 'fields': ('registration_required', 'template_name')}))`
161. `django/contrib/flatpages/admin.py:20:5` · class assignment · `django.contrib.flatpages.admin.FlatPageAdmin.list_display` — `list_display = ('url', 'title')`
162. `django/contrib/flatpages/admin.py:21:5` · class assignment · `django.contrib.flatpages.admin.FlatPageAdmin.list_filter` — `list_filter = ('sites', 'registration_required')`
163. `django/contrib/flatpages/admin.py:22:5` · class assignment · `django.contrib.flatpages.admin.FlatPageAdmin.search_fields` — `search_fields = ('url', 'title')`
164. `django/contrib/flatpages/apps.py:8:5` · class assignment · `django.contrib.flatpages.apps.FlatPagesConfig.verbose_name` — `verbose_name = _('Flat Pages')`
165. `django/contrib/flatpages/forms.py:10:5` · class assignment · `django.contrib.flatpages.forms.FlatpageForm.url` — `url = forms.RegexField(label=_('URL'), max_length=100, regex='^[-\\w/.~]+$', help_text=_('Example: “/about/contact/”. Make sure to have leading and trailing slashes.'), error_messages={'invalid': _('This value must contain only letters, numbers, dots, underscores, dashes, slashes or tildes.')})`
166. `django/contrib/flatpages/migrations/0001_initial.py:5:5` · class assignment · `django.contrib.flatpages.migrations.0001_initial.Migration.dependencies` — `dependencies = [('sites', '0001_initial')]`
167. `django/contrib/flatpages/migrations/0001_initial.py:9:5` · class assignment · `django.contrib.flatpages.migrations.0001_initial.Migration.operations` — `operations = [migrations.CreateModel(name='FlatPage', fields=[('id', models.AutoField(verbose_name='ID', serialize=False, auto_created=True, primary_key=True)), ('url', models.CharField(max_length=100, verbose_name='URL', db_index=True)), ('title', models.CharField(max_length=200, verbose_name='title')), ('content', models.TextField(verbose_name='content', blank=True)), ('enable_comments', models.BooleanField(default=False, verbose_name='enable comments')), ('template_name', models.CharField(help_text='Example: “flatpages/contact_page.html”. If this isn’t provided, the system will use “flatpages/default.html”.', max_length=70, verbose_name='template name', blank=True)), ('registration_required', models.BooleanField(default=False, help_text='If this is checked, only logged-in users will be able to view the page.', verbose_name='registration required')), ('sites', models.ManyToManyField(to='sites.Site', verbose_name='sites'))], options={'ordering': ['url'], 'db_table': 'django_flatpage', 'verbose_name': 'flat page', 'verbose_name_plural': 'flat pages'}, bases=(models.Model,))]`
168. `django/contrib/flatpages/models.py:9:5` · class assignment · `django.contrib.flatpages.models.FlatPage.url` — `url = models.CharField(_('URL'), max_length=100, db_index=True)`
169. `django/contrib/flatpages/models.py:10:5` · class assignment · `django.contrib.flatpages.models.FlatPage.title` — `title = models.CharField(_('title'), max_length=200)`
170. `django/contrib/flatpages/models.py:11:5` · class assignment · `django.contrib.flatpages.models.FlatPage.content` — `content = models.TextField(_('content'), blank=True)`
171. `django/contrib/flatpages/models.py:12:5` · class assignment · `django.contrib.flatpages.models.FlatPage.enable_comments` — `enable_comments = models.BooleanField(_('enable comments'), default=False)`
172. `django/contrib/flatpages/models.py:13:5` · class assignment · `django.contrib.flatpages.models.FlatPage.template_name` — `template_name = models.CharField(_('template name'), max_length=70, blank=True, help_text=_('Example: “flatpages/contact_page.html”. If this isn’t provided, the system will use “flatpages/default.html”.'))`
173. `django/contrib/flatpages/models.py:22:5` · class assignment · `django.contrib.flatpages.models.FlatPage.registration_required` — `registration_required = models.BooleanField(_('registration required'), help_text=_('If this is checked, only logged-in users will be able to view the page.'), default=False)`
174. `django/contrib/flatpages/models.py:29:5` · class assignment · `django.contrib.flatpages.models.FlatPage.sites` — `sites = models.ManyToManyField(Site, verbose_name=_('sites'))`
175. `django/contrib/gis/admin/options.py:7:5` · class assignment · `django.contrib.gis.admin.options.GeoModelAdminMixin.gis_widget` — `gis_widget = OSMWidget`
176. `django/contrib/gis/admin/options.py:8:5` · class assignment · `django.contrib.gis.admin.options.GeoModelAdminMixin.gis_widget_kwargs` — `gis_widget_kwargs = {}`
177. `django/contrib/gis/apps.py:9:5` · class assignment · `django.contrib.gis.apps.GISConfig.verbose_name` — `verbose_name = _('GIS')`
178. `django/contrib/gis/db/backends/base/features.py:55:5` · class assignment · `django.contrib.gis.db.backends.base.features.BaseSpatialFeatures.unsupported_geojson_options` — `unsupported_geojson_options = {}`
179. `django/contrib/gis/db/backends/base/operations.py:27:5` · class assignment · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.disallowed_aggregates` — `disallowed_aggregates = ()`
180. `django/contrib/gis/db/backends/base/operations.py:33:5` · class assignment · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.function_names` — `function_names = {}`
181. `django/contrib/gis/db/backends/mysql/base.py:10:5` · class assignment · `django.contrib.gis.db.backends.mysql.base.DatabaseWrapper.SchemaEditorClass` — `SchemaEditorClass = MySQLGISSchemaEditor`
182. `django/contrib/gis/db/backends/mysql/base.py:12:5` · class assignment · `django.contrib.gis.db.backends.mysql.base.DatabaseWrapper.features_class` — `features_class = DatabaseFeatures`
183. `django/contrib/gis/db/backends/mysql/base.py:13:5` · class assignment · `django.contrib.gis.db.backends.mysql.base.DatabaseWrapper.introspection_class` — `introspection_class = MySQLIntrospection`
184. `django/contrib/gis/db/backends/mysql/base.py:14:5` · class assignment · `django.contrib.gis.db.backends.mysql.base.DatabaseWrapper.ops_class` — `ops_class = MySQLOperations`
185. `django/contrib/gis/db/backends/mysql/introspection.py:10:5` · class assignment · `django.contrib.gis.db.backends.mysql.introspection.MySQLIntrospection.data_types_reverse` — `data_types_reverse = DatabaseIntrospection.data_types_reverse.copy()`
186. `django/contrib/gis/db/backends/mysql/operations.py:16:5` · class assignment · `django.contrib.gis.db.backends.mysql.operations.MySQLOperations.Adapter` — `Adapter = WKTAdapter`
187. `django/contrib/gis/db/backends/mysql/operations.py:78:5` · class assignment · `django.contrib.gis.db.backends.mysql.operations.MySQLOperations.function_names` — `function_names = {'FromWKB': 'ST_GeomFromWKB', 'FromWKT': 'ST_GeomFromText'}`
188. `django/contrib/gis/db/backends/oracle/adapter.py:7:5` · class assignment · `django.contrib.gis.db.backends.oracle.adapter.OracleSpatialAdapter.input_size` — `input_size = oracledb.CLOB`
189. `django/contrib/gis/db/backends/oracle/base.py:10:5` · class assignment · `django.contrib.gis.db.backends.oracle.base.DatabaseWrapper.SchemaEditorClass` — `SchemaEditorClass = OracleGISSchemaEditor`
190. `django/contrib/gis/db/backends/oracle/base.py:12:5` · class assignment · `django.contrib.gis.db.backends.oracle.base.DatabaseWrapper.features_class` — `features_class = DatabaseFeatures`
191. `django/contrib/gis/db/backends/oracle/base.py:13:5` · class assignment · `django.contrib.gis.db.backends.oracle.base.DatabaseWrapper.introspection_class` — `introspection_class = OracleIntrospection`
192. `django/contrib/gis/db/backends/oracle/base.py:14:5` · class assignment · `django.contrib.gis.db.backends.oracle.base.DatabaseWrapper.ops_class` — `ops_class = OracleOperations`
193. `django/contrib/gis/db/backends/oracle/models.py:18:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleGeometryColumns.table_name` — `table_name = models.CharField(max_length=32)`
194. `django/contrib/gis/db/backends/oracle/models.py:19:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleGeometryColumns.column_name` — `column_name = models.CharField(max_length=1024)`
195. `django/contrib/gis/db/backends/oracle/models.py:20:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleGeometryColumns.srid` — `srid = models.IntegerField(primary_key=True)`
196. `django/contrib/gis/db/backends/oracle/models.py:51:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleSpatialRefSys.cs_name` — `cs_name = models.CharField(max_length=68)`
197. `django/contrib/gis/db/backends/oracle/models.py:52:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleSpatialRefSys.srid` — `srid = models.IntegerField(primary_key=True)`
198. `django/contrib/gis/db/backends/oracle/models.py:53:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleSpatialRefSys.auth_srid` — `auth_srid = models.IntegerField()`
199. `django/contrib/gis/db/backends/oracle/models.py:54:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleSpatialRefSys.auth_name` — `auth_name = models.CharField(max_length=256)`
200. `django/contrib/gis/db/backends/oracle/models.py:55:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleSpatialRefSys.wktext` — `wktext = models.CharField(max_length=2046)`
201. `django/contrib/gis/db/backends/oracle/models.py:58:5` · class assignment · `django.contrib.gis.db.backends.oracle.models.OracleSpatialRefSys.cs_bounds` — `cs_bounds = models.PolygonField(null=True)`
202. `django/contrib/gis/db/backends/oracle/operations.py:60:5` · class assignment · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.disallowed_aggregates` — `disallowed_aggregates = (models.Collect, models.Extent3D, models.MakeLine)`
203. `django/contrib/gis/db/backends/oracle/operations.py:62:5` · class assignment · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.Adapter` — `Adapter = OracleSpatialAdapter`
204. `django/contrib/gis/db/backends/oracle/operations.py:69:5` · class assignment · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.function_names` — `function_names = {'Area': 'SDO_GEOM.SDO_AREA', 'AsGeoJSON': 'SDO_UTIL.TO_GEOJSON', 'AsWKB': 'SDO_UTIL.TO_WKBGEOMETRY', 'AsWKT': 'SDO_UTIL.TO_WKTGEOMETRY', 'BoundingCircle': 'SDO_GEOM.SDO_MBC', 'Centroid': 'SDO_GEOM.SDO_CENTROID', 'Difference': 'SDO_GEOM.SDO_DIFFERENCE', 'Distance': 'SDO_GEOM.SDO_DISTANCE', 'Envelope': 'SDO_GEOM_MBR', 'FromWKB': 'SDO_UTIL.FROM_WKBGEOMETRY', 'FromWKT': 'SDO_UTIL.FROM_WKTGEOMETRY', 'Intersection': 'SDO_GEOM.SDO_INTERSECTION', 'IsValid': 'SDO_GEOM.VALIDATE_GEOMETRY_WITH_CONTEXT', 'Length': 'SDO_GEOM.SDO_LENGTH', 'NumGeometries': 'SDO_UTIL.GETNUMELEM', 'NumPoints': 'SDO_UTIL.GETNUMVERTICES', 'Perimeter': 'SDO_GEOM.SDO_LENGTH', 'PointOnSurface': 'SDO_GEOM.SDO_POINTONSURFACE', 'Reverse': 'SDO_UTIL.REVERSE_LINESTRING', 'SymDifference': 'SDO_GEOM.SDO_XOR', 'Transform': 'SDO_CS.TRANSFORM', 'Union': 'SDO_GEOM.SDO_UNION'}`
205. `django/contrib/gis/db/backends/oracle/operations.py:101:5` · class assignment · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.gis_operators` — `gis_operators = {'contains': SDOOperator(func='SDO_CONTAINS'), 'coveredby': SDOOperator(func='SDO_COVEREDBY'), 'covers': SDOOperator(func='SDO_COVERS'), 'disjoint': SDODisjoint(), 'intersects': SDOOperator(func='SDO_OVERLAPBDYINTERSECT'), 'equals': SDOOperator(func='SDO_EQUAL'), 'exact': SDOOperator(func='SDO_EQUAL'), 'overlaps': SDOOperator(func='SDO_OVERLAPS'), 'same_as': SDOOperator(func='SDO_EQUAL'), 'relate': SDORelate(), 'touches': SDOOperator(func='SDO_TOUCH'), 'within': SDOOperator(func='SDO_INSIDE'), 'dwithin': SDODWithin()}`
206. `django/contrib/gis/db/backends/postgis/base.py:92:5` · class assignment · `django.contrib.gis.db.backends.postgis.base.DatabaseWrapper.SchemaEditorClass` — `SchemaEditorClass = PostGISSchemaEditor`
207. `django/contrib/gis/db/backends/postgis/base.py:93:5` · class assignment · `django.contrib.gis.db.backends.postgis.base.DatabaseWrapper.features_class` — `features_class = DatabaseFeatures`
208. `django/contrib/gis/db/backends/postgis/base.py:94:5` · class assignment · `django.contrib.gis.db.backends.postgis.base.DatabaseWrapper.ops_class` — `ops_class = PostGISOperations`
209. `django/contrib/gis/db/backends/postgis/base.py:95:5` · class assignment · `django.contrib.gis.db.backends.postgis.base.DatabaseWrapper.introspection_class` — `introspection_class = PostGISIntrospection`
210. `django/contrib/gis/db/backends/postgis/base.py:97:5` · class assignment · `django.contrib.gis.db.backends.postgis.base.DatabaseWrapper._type_infos` — `_type_infos = {'geometry': {}, 'geography': {}, 'raster': {}}`
211. `django/contrib/gis/db/backends/postgis/introspection.py:6:5` · class assignment · `django.contrib.gis.db.backends.postgis.introspection.PostGISIntrospection.postgis_oid_lookup` — `postgis_oid_lookup = {}`
212. `django/contrib/gis/db/backends/postgis/models.py:15:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISGeometryColumns.f_table_catalog` — `f_table_catalog = models.CharField(max_length=256)`
213. `django/contrib/gis/db/backends/postgis/models.py:16:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISGeometryColumns.f_table_schema` — `f_table_schema = models.CharField(max_length=256)`
214. `django/contrib/gis/db/backends/postgis/models.py:17:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISGeometryColumns.f_table_name` — `f_table_name = models.CharField(max_length=256)`
215. `django/contrib/gis/db/backends/postgis/models.py:18:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISGeometryColumns.f_geometry_column` — `f_geometry_column = models.CharField(max_length=256)`
216. `django/contrib/gis/db/backends/postgis/models.py:19:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISGeometryColumns.coord_dimension` — `coord_dimension = models.IntegerField()`
217. `django/contrib/gis/db/backends/postgis/models.py:20:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISGeometryColumns.srid` — `srid = models.IntegerField(primary_key=True)`
218. `django/contrib/gis/db/backends/postgis/models.py:21:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISGeometryColumns.type` — `type = models.CharField(max_length=30)`
219. `django/contrib/gis/db/backends/postgis/models.py:60:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISSpatialRefSys.srid` — `srid = models.IntegerField(primary_key=True)`
220. `django/contrib/gis/db/backends/postgis/models.py:61:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISSpatialRefSys.auth_name` — `auth_name = models.CharField(max_length=256)`
221. `django/contrib/gis/db/backends/postgis/models.py:62:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISSpatialRefSys.auth_srid` — `auth_srid = models.IntegerField()`
222. `django/contrib/gis/db/backends/postgis/models.py:63:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISSpatialRefSys.srtext` — `srtext = models.CharField(max_length=2048)`
223. `django/contrib/gis/db/backends/postgis/models.py:64:5` · class assignment · `django.contrib.gis.db.backends.postgis.models.PostGISSpatialRefSys.proj4text` — `proj4text = models.CharField(max_length=2048)`
224. `django/contrib/gis/db/backends/postgis/operations.py:126:5` · class assignment · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.Adapter` — `Adapter = PostGISAdapter`
225. `django/contrib/gis/db/backends/postgis/operations.py:136:5` · class assignment · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.gis_operators` — `gis_operators = {'bbcontains': PostGISOperator(op='~', raster=True), 'bboverlaps': PostGISOperator(op='&&', geography=True, raster=True), 'contained': PostGISOperator(op='@', raster=True), 'overlaps_left': PostGISOperator(op='&<', raster=BILATERAL), 'overlaps_right': PostGISOperator(op='&>', raster=BILATERAL), 'overlaps_below': PostGISOperator(op='&<|'), 'overlaps_above': PostGISOperator(op='|&>'), 'left': PostGISOperator(op='<<'), 'right': PostGISOperator(op='>>'), 'strictly_below': PostGISOperator(op='<<|'), 'strictly_above': PostGISOperator(op='|>>'), 'same_as': PostGISOperator(op='~=', raster=BILATERAL), 'exact': PostGISOperator(op='~=', raster=BILATERAL), 'contains': PostGISOperator(func='ST_Contains', raster=BILATERAL), 'contains_properly': PostGISOperator(func='ST_ContainsProperly', raster=BILATERAL), 'coveredby': PostGISOperator(func='ST_CoveredBy', geography=True, raster=BILATERAL), 'covers': PostGISOperator(func='ST_Covers', geography=True, raster=BILATERAL), 'crosses': PostGISOperator(func='ST_Crosses'), 'disjoint': PostGISOperator(func='ST_Disjoint', raster=BILATERAL), 'equals': PostGISOperator(func='ST_Equals'), 'intersects': PostGISOperator(func='ST_Intersects', geography=True, raster=BILATERAL), 'overlaps': PostGISOperator(func='ST_Overlaps', raster=BILATERAL), 'relate': PostGISOperator(func='ST_Relate'), 'touches': PostGISOperator(func='ST_Touches', raster=BILATERAL), 'within': PostGISOperator(func='ST_Within', raster=BILATERAL), 'dwithin': PostGISOperator(func='ST_DWithin', geography=True, raster=BILATERAL)}`
226. `django/contrib/gis/db/backends/spatialite/base.py:15:5` · class assignment · `django.contrib.gis.db.backends.spatialite.base.DatabaseWrapper.SchemaEditorClass` — `SchemaEditorClass = SpatialiteSchemaEditor`
227. `django/contrib/gis/db/backends/spatialite/base.py:17:5` · class assignment · `django.contrib.gis.db.backends.spatialite.base.DatabaseWrapper.client_class` — `client_class = SpatiaLiteClient`
228. `django/contrib/gis/db/backends/spatialite/base.py:18:5` · class assignment · `django.contrib.gis.db.backends.spatialite.base.DatabaseWrapper.features_class` — `features_class = DatabaseFeatures`
229. `django/contrib/gis/db/backends/spatialite/base.py:19:5` · class assignment · `django.contrib.gis.db.backends.spatialite.base.DatabaseWrapper.introspection_class` — `introspection_class = SpatiaLiteIntrospection`
230. `django/contrib/gis/db/backends/spatialite/base.py:20:5` · class assignment · `django.contrib.gis.db.backends.spatialite.base.DatabaseWrapper.ops_class` — `ops_class = SpatiaLiteOperations`
231. `django/contrib/gis/db/backends/spatialite/introspection.py:27:5` · class assignment · `django.contrib.gis.db.backends.spatialite.introspection.SpatiaLiteIntrospection.data_types_reverse` — `data_types_reverse = GeoFlexibleFieldLookupDict()`
232. `django/contrib/gis/db/backends/spatialite/models.py:14:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteGeometryColumns.f_table_name` — `f_table_name = models.CharField(max_length=256)`
233. `django/contrib/gis/db/backends/spatialite/models.py:15:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteGeometryColumns.f_geometry_column` — `f_geometry_column = models.CharField(max_length=256)`
234. `django/contrib/gis/db/backends/spatialite/models.py:16:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteGeometryColumns.coord_dimension` — `coord_dimension = models.IntegerField()`
235. `django/contrib/gis/db/backends/spatialite/models.py:17:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteGeometryColumns.srid` — `srid = models.IntegerField(primary_key=True)`
236. `django/contrib/gis/db/backends/spatialite/models.py:18:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteGeometryColumns.spatial_index_enabled` — `spatial_index_enabled = models.IntegerField()`
237. `django/contrib/gis/db/backends/spatialite/models.py:19:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteGeometryColumns.type` — `type = models.IntegerField(db_column='geometry_type')`
238. `django/contrib/gis/db/backends/spatialite/models.py:57:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteSpatialRefSys.srid` — `srid = models.IntegerField(primary_key=True)`
239. `django/contrib/gis/db/backends/spatialite/models.py:58:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteSpatialRefSys.auth_name` — `auth_name = models.CharField(max_length=256)`
240. `django/contrib/gis/db/backends/spatialite/models.py:59:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteSpatialRefSys.auth_srid` — `auth_srid = models.IntegerField()`
241. `django/contrib/gis/db/backends/spatialite/models.py:60:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteSpatialRefSys.ref_sys_name` — `ref_sys_name = models.CharField(max_length=256)`
242. `django/contrib/gis/db/backends/spatialite/models.py:61:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteSpatialRefSys.proj4text` — `proj4text = models.CharField(max_length=2048)`
243. `django/contrib/gis/db/backends/spatialite/models.py:62:5` · class assignment · `django.contrib.gis.db.backends.spatialite.models.SpatialiteSpatialRefSys.srtext` — `srtext = models.CharField(max_length=2048)`
244. `django/contrib/gis/db/backends/spatialite/operations.py:29:5` · class assignment · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.Adapter` — `Adapter = SpatiaLiteAdapter`
245. `django/contrib/gis/db/backends/spatialite/operations.py:38:5` · class assignment · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.gis_operators` — `gis_operators = {'equals': SpatialiteNullCheckOperator(func='Equals'), 'disjoint': SpatialiteNullCheckOperator(func='Disjoint'), 'touches': SpatialiteNullCheckOperator(func='Touches'), 'crosses': SpatialiteNullCheckOperator(func='Crosses'), 'within': SpatialiteNullCheckOperator(func='Within'), 'overlaps': SpatialiteNullCheckOperator(func='Overlaps'), 'contains': SpatialiteNullCheckOperator(func='Contains'), 'intersects': SpatialiteNullCheckOperator(func='Intersects'), 'relate': SpatialiteNullCheckOperator(func='Relate'), 'coveredby': SpatialiteNullCheckOperator(func='CoveredBy'), 'covers': SpatialiteNullCheckOperator(func='Covers'), 'contained': SpatialOperator(func='MbrWithin'), 'bbcontains': SpatialOperator(func='MbrContains'), 'bboverlaps': SpatialOperator(func='MbrOverlaps'), 'same_as': SpatialiteNullCheckOperator(func='Equals'), 'exact': SpatialiteNullCheckOperator(func='Equals'), 'dwithin': SpatialOperator(func='PtDistWithin')}`
246. `django/contrib/gis/db/backends/spatialite/operations.py:64:5` · class assignment · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.disallowed_aggregates` — `disallowed_aggregates = (models.Extent3D,)`
247. `django/contrib/gis/db/backends/spatialite/operations.py:68:5` · class assignment · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.function_names` — `function_names = {'AsWKB': 'St_AsBinary', 'BoundingCircle': 'GEOSMinimumBoundingCircle', 'ForcePolygonCW': 'ST_ForceLHR', 'FromWKB': 'ST_GeomFromWKB', 'FromWKT': 'ST_GeomFromText', 'Length': 'ST_Length', 'LineLocatePoint': 'ST_Line_Locate_Point', 'NumPoints': 'ST_NPoints', 'Reverse': 'ST_Reverse', 'Scale': 'ScaleCoords', 'Translate': 'ST_Translate', 'Union': 'ST_Union'}`
248. `django/contrib/gis/db/backends/spatialite/schema.py:25:5` · class assignment · `django.contrib.gis.db.backends.spatialite.schema.SpatialiteSchemaEditor.geometry_tables` — `geometry_tables = ['geometry_columns', 'geometry_columns_auth', 'geometry_columns_time', 'geometry_columns_statistics']`
249. `django/contrib/gis/db/models/aggregates.py:63:5` · class assignment · `django.contrib.gis.db.models.aggregates.Collect.output_field_class` — `output_field_class = GeometryCollectionField`
250. `django/contrib/gis/db/models/aggregates.py:90:5` · class assignment · `django.contrib.gis.db.models.aggregates.MakeLine.output_field_class` — `output_field_class = LineStringField`
251. `django/contrib/gis/db/models/aggregates.py:95:5` · class assignment · `django.contrib.gis.db.models.aggregates.Union.output_field_class` — `output_field_class = GeometryField`
252. `django/contrib/gis/db/models/fields.py:79:5` · class assignment · `django.contrib.gis.db.models.fields.BaseSpatialField.description` — `description = _('The base GIS field.')`
253. `django/contrib/gis/db/models/fields.py:230:5` · class assignment · `django.contrib.gis.db.models.fields.GeometryField.description` — `description = _('The base Geometry field — maps to the OpenGIS Specification Geometry type.')`
254. `django/contrib/gis/db/models/fields.py:233:5` · class assignment · `django.contrib.gis.db.models.fields.GeometryField.form_class` — `form_class = forms.GeometryField`
255. `django/contrib/gis/db/models/fields.py:328:5` · class assignment · `django.contrib.gis.db.models.fields.PointField.geom_class` — `geom_class = Point`
256. `django/contrib/gis/db/models/fields.py:329:5` · class assignment · `django.contrib.gis.db.models.fields.PointField.form_class` — `form_class = forms.PointField`
257. `django/contrib/gis/db/models/fields.py:330:5` · class assignment · `django.contrib.gis.db.models.fields.PointField.description` — `description = _('Point')`
258. `django/contrib/gis/db/models/fields.py:335:5` · class assignment · `django.contrib.gis.db.models.fields.LineStringField.geom_class` — `geom_class = LineString`
259. `django/contrib/gis/db/models/fields.py:336:5` · class assignment · `django.contrib.gis.db.models.fields.LineStringField.form_class` — `form_class = forms.LineStringField`
260. `django/contrib/gis/db/models/fields.py:337:5` · class assignment · `django.contrib.gis.db.models.fields.LineStringField.description` — `description = _('Line string')`
261. `django/contrib/gis/db/models/fields.py:342:5` · class assignment · `django.contrib.gis.db.models.fields.PolygonField.geom_class` — `geom_class = Polygon`
262. `django/contrib/gis/db/models/fields.py:343:5` · class assignment · `django.contrib.gis.db.models.fields.PolygonField.form_class` — `form_class = forms.PolygonField`
263. `django/contrib/gis/db/models/fields.py:344:5` · class assignment · `django.contrib.gis.db.models.fields.PolygonField.description` — `description = _('Polygon')`
264. `django/contrib/gis/db/models/fields.py:349:5` · class assignment · `django.contrib.gis.db.models.fields.MultiPointField.geom_class` — `geom_class = MultiPoint`
265. `django/contrib/gis/db/models/fields.py:350:5` · class assignment · `django.contrib.gis.db.models.fields.MultiPointField.form_class` — `form_class = forms.MultiPointField`
266. `django/contrib/gis/db/models/fields.py:351:5` · class assignment · `django.contrib.gis.db.models.fields.MultiPointField.description` — `description = _('Multi-point')`
267. `django/contrib/gis/db/models/fields.py:356:5` · class assignment · `django.contrib.gis.db.models.fields.MultiLineStringField.geom_class` — `geom_class = MultiLineString`
268. `django/contrib/gis/db/models/fields.py:357:5` · class assignment · `django.contrib.gis.db.models.fields.MultiLineStringField.form_class` — `form_class = forms.MultiLineStringField`
269. `django/contrib/gis/db/models/fields.py:358:5` · class assignment · `django.contrib.gis.db.models.fields.MultiLineStringField.description` — `description = _('Multi-line string')`
270. `django/contrib/gis/db/models/fields.py:363:5` · class assignment · `django.contrib.gis.db.models.fields.MultiPolygonField.geom_class` — `geom_class = MultiPolygon`
271. `django/contrib/gis/db/models/fields.py:364:5` · class assignment · `django.contrib.gis.db.models.fields.MultiPolygonField.form_class` — `form_class = forms.MultiPolygonField`
272. `django/contrib/gis/db/models/fields.py:365:5` · class assignment · `django.contrib.gis.db.models.fields.MultiPolygonField.description` — `description = _('Multi polygon')`
273. `django/contrib/gis/db/models/fields.py:370:5` · class assignment · `django.contrib.gis.db.models.fields.GeometryCollectionField.geom_class` — `geom_class = GeometryCollection`
274. `django/contrib/gis/db/models/fields.py:371:5` · class assignment · `django.contrib.gis.db.models.fields.GeometryCollectionField.form_class` — `form_class = forms.GeometryCollectionField`
275. `django/contrib/gis/db/models/fields.py:372:5` · class assignment · `django.contrib.gis.db.models.fields.GeometryCollectionField.description` — `description = _('Geometry collection')`
276. `django/contrib/gis/db/models/fields.py:378:5` · class assignment · `django.contrib.gis.db.models.fields.ExtentField.description` — `description = _('Extent Aggregate Field')`
277. `django/contrib/gis/db/models/fields.py:393:5` · class assignment · `django.contrib.gis.db.models.fields.RasterField.description` — `description = _('Raster Field')`
278. `django/contrib/gis/db/models/functions.py:26:5` · class assignment · `django.contrib.gis.db.models.functions.GeoFuncMixin.geom_param_pos` — `geom_param_pos = (0,)`
279. `django/contrib/gis/db/models/functions.py:181:5` · class assignment · `django.contrib.gis.db.models.functions.Azimuth.output_field` — `output_field = FloatField()`
280. `django/contrib/gis/db/models/functions.py:183:5` · class assignment · `django.contrib.gis.db.models.functions.Azimuth.geom_param_pos` — `geom_param_pos = (0, 1)`
281. `django/contrib/gis/db/models/functions.py:187:5` · class assignment · `django.contrib.gis.db.models.functions.AsGeoJSON.output_field` — `output_field = TextField()`
282. `django/contrib/gis/db/models/functions.py:211:5` · class assignment · `django.contrib.gis.db.models.functions.AsGML.geom_param_pos` — `geom_param_pos = (1,)`
283. `django/contrib/gis/db/models/functions.py:212:5` · class assignment · `django.contrib.gis.db.models.functions.AsGML.output_field` — `output_field = TextField()`
284. `django/contrib/gis/db/models/functions.py:234:5` · class assignment · `django.contrib.gis.db.models.functions.AsKML.output_field` — `output_field = TextField()`
285. `django/contrib/gis/db/models/functions.py:244:5` · class assignment · `django.contrib.gis.db.models.functions.AsSVG.output_field` — `output_field = TextField()`
286. `django/contrib/gis/db/models/functions.py:259:5` · class assignment · `django.contrib.gis.db.models.functions.AsWKB.output_field` — `output_field = BinaryField()`
287. `django/contrib/gis/db/models/functions.py:264:5` · class assignment · `django.contrib.gis.db.models.functions.AsWKT.output_field` — `output_field = TextField()`
288. `django/contrib/gis/db/models/functions.py:293:5` · class assignment · `django.contrib.gis.db.models.functions.ClosestPoint.geom_param_pos` — `geom_param_pos = (0, 1)`
289. `django/contrib/gis/db/models/functions.py:298:5` · class assignment · `django.contrib.gis.db.models.functions.Difference.geom_param_pos` — `geom_param_pos = (0, 1)`
290. `django/contrib/gis/db/models/functions.py:311:5` · class assignment · `django.contrib.gis.db.models.functions.Distance.geom_param_pos` — `geom_param_pos = (0, 1)`
291. `django/contrib/gis/db/models/functions.py:371:5` · class assignment · `django.contrib.gis.db.models.functions.FromWKB.geom_param_pos` — `geom_param_pos = ()`
292. `django/contrib/gis/db/models/functions.py:395:5` · class assignment · `django.contrib.gis.db.models.functions.GeoHash.output_field` — `output_field = TextField()`
293. `django/contrib/gis/db/models/functions.py:412:5` · class assignment · `django.contrib.gis.db.models.functions.GeometryDistance.output_field` — `output_field = FloatField()`
294. `django/contrib/gis/db/models/functions.py:416:5` · class assignment · `django.contrib.gis.db.models.functions.GeometryDistance.geom_param_pos` — `geom_param_pos = (0, 1)`
295. `django/contrib/gis/db/models/functions.py:421:5` · class assignment · `django.contrib.gis.db.models.functions.Intersection.geom_param_pos` — `geom_param_pos = (0, 1)`
296. `django/contrib/gis/db/models/functions.py:427:5` · class assignment · `django.contrib.gis.db.models.functions.IsEmpty.output_field` — `output_field = BooleanField()`
297. `django/contrib/gis/db/models/functions.py:433:5` · class assignment · `django.contrib.gis.db.models.functions.IsValid.output_field` — `output_field = BooleanField()`
298. `django/contrib/gis/db/models/functions.py:480:5` · class assignment · `django.contrib.gis.db.models.functions.LineLocatePoint.output_field` — `output_field = FloatField()`
299. `django/contrib/gis/db/models/functions.py:482:5` · class assignment · `django.contrib.gis.db.models.functions.LineLocatePoint.geom_param_pos` — `geom_param_pos = (0, 1)`
300. `django/contrib/gis/db/models/functions.py:490:5` · class assignment · `django.contrib.gis.db.models.functions.MemSize.output_field` — `output_field = IntegerField()`
301. `django/contrib/gis/db/models/functions.py:495:5` · class assignment · `django.contrib.gis.db.models.functions.NumGeometries.output_field` — `output_field = IntegerField()`
302. `django/contrib/gis/db/models/functions.py:500:5` · class assignment · `django.contrib.gis.db.models.functions.NumPoints.output_field` — `output_field = IntegerField()`
303. `django/contrib/gis/db/models/functions.py:565:5` · class assignment · `django.contrib.gis.db.models.functions.SymDifference.geom_param_pos` — `geom_param_pos = (0, 1)`
304. `django/contrib/gis/db/models/functions.py:590:5` · class assignment · `django.contrib.gis.db.models.functions.Union.geom_param_pos` — `geom_param_pos = (0, 1)`
305. `django/contrib/gis/db/models/lookups.py:276:5` · class assignment · `django.contrib.gis.db.models.lookups.RelateLookup.pattern_regex` — `pattern_regex = _lazy_re_compile('^[012TF*]{9}$')`
306. `django/contrib/gis/feeds.py:145:5` · class assignment · `django.contrib.gis.feeds.Feed.feed_type` — `feed_type = GeoRSSFeed`
307. `django/contrib/gis/forms/fields.py:17:5` · class assignment · `django.contrib.gis.forms.fields.GeometryField.widget` — `widget = OpenLayersWidget`
308. `django/contrib/gis/forms/fields.py:20:5` · class assignment · `django.contrib.gis.forms.fields.GeometryField.default_error_messages` — `default_error_messages = {'required': _('No geometry value provided.'), 'invalid_geom': _('Invalid geometry value.'), 'invalid_geom_type': _('Invalid geometry type.'), 'transform_error': _('An error occurred when transforming the geometry to the SRID of the geometry form field.')}`
309. `django/contrib/gis/gdal/base.py:6:5` · class assignment · `django.contrib.gis.gdal.base.GDALBase.null_ptr_exception_class` — `null_ptr_exception_class = GDALException`
310. `django/contrib/gis/gdal/datasource.py:54:5` · class assignment · `django.contrib.gis.gdal.datasource.DataSource.destructor` — `destructor = capi.destroy_ds`
311. `django/contrib/gis/gdal/driver.py:21:5` · class assignment · `django.contrib.gis.gdal.driver.Driver._alias` — `_alias = {'esri': 'ESRI Shapefile', 'shp': 'ESRI Shapefile', 'shape': 'ESRI Shapefile', 'tiger': 'TIGER', 'tiger/line': 'TIGER', 'tiff': 'GTiff', 'tif': 'GTiff', 'jpeg': 'JPEG', 'jpg': 'JPEG'}`
312. `django/contrib/gis/gdal/envelope.py:25:5` · class assignment · `django.contrib.gis.gdal.envelope.OGREnvelope._fields_` — `_fields_ = [('MinX', c_double), ('MaxX', c_double), ('MinY', c_double), ('MaxY', c_double)]`
313. `django/contrib/gis/gdal/feature.py:20:5` · class assignment · `django.contrib.gis.gdal.feature.Feature.destructor` — `destructor = capi.destroy_feature`
314. `django/contrib/gis/gdal/geometries.py:66:5` · class assignment · `django.contrib.gis.gdal.geometries.OGRGeometry.destructor` — `destructor = capi.destroy_geom`
315. `django/contrib/gis/gdal/geometries.py:403:5` · class assignment · `django.contrib.gis.gdal.geometries.OGRGeometry.geojson` — `geojson = json`
316. `django/contrib/gis/gdal/geometries.py:733:5` · class assignment · `django.contrib.gis.gdal.geometries.Polygon.exterior_ring` — `exterior_ring = shell`
317. `django/contrib/gis/gdal/raster/source.py:36:5` · class assignment · `django.contrib.gis.gdal.raster.source.TransformPoint.indices` — `indices = {'origin': (0, 3), 'scale': (1, 5), 'skew': (2, 4)}`
318. `django/contrib/gis/gdal/raster/source.py:75:5` · class assignment · `django.contrib.gis.gdal.raster.source.GDALRaster.destructor` — `destructor = capi.close_ds`
319. `django/contrib/gis/gdal/srs.py:52:5` · class assignment · `django.contrib.gis.gdal.srs.SpatialReference.destructor` — `destructor = capi.release_srs`
320. `django/contrib/gis/gdal/srs.py:349:5` · class assignment · `django.contrib.gis.gdal.srs.CoordTransform.destructor` — `destructor = capi.destroy_ct`
321. `django/contrib/gis/geos/base.py:6:5` · class assignment · `django.contrib.gis.geos.base.GEOSBase.null_ptr_exception_class` — `null_ptr_exception_class = GEOSException`
322. `django/contrib/gis/geos/collections.py:79:5` · class assignment · `django.contrib.gis.geos.collections.GeometryCollection._set_single` — `_set_single = GEOSGeometry._set_single_rebuild`
323. `django/contrib/gis/geos/collections.py:80:5` · class assignment · `django.contrib.gis.geos.collections.GeometryCollection._assign_extended_slice` — `_assign_extended_slice = GEOSGeometry._assign_extended_slice_rebuild`
324. `django/contrib/gis/geos/collections.py:97:5` · class assignment · `django.contrib.gis.geos.collections.MultiPoint._allowed` — `_allowed = Point`
325. `django/contrib/gis/geos/collections.py:102:5` · class assignment · `django.contrib.gis.geos.collections.MultiLineString._allowed` — `_allowed = (LineString, LinearRing)`
326. `django/contrib/gis/geos/collections.py:107:5` · class assignment · `django.contrib.gis.geos.collections.MultiPolygon._allowed` — `_allowed = Polygon`
327. `django/contrib/gis/geos/coordseq.py:19:5` · class assignment · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.ptr_type` — `ptr_type = CS_PTR`
328. `django/contrib/gis/geos/geometry.py:26:5` · class assignment · `django.contrib.gis.geos.geometry.GEOSGeometryBase.ptr_type` — `ptr_type = GEOM_PTR`
329. `django/contrib/gis/geos/geometry.py:27:5` · class assignment · `django.contrib.gis.geos.geometry.GEOSGeometryBase.destructor` — `destructor = capi.destroy_geom`
330. `django/contrib/gis/geos/geometry.py:422:5` · class assignment · `django.contrib.gis.geos.geometry.GEOSGeometryBase.geojson` — `geojson = json`
331. `django/contrib/gis/geos/linestring.py:10:5` · class assignment · `django.contrib.gis.geos.linestring.LineString._init_func` — `_init_func = capi.create_linestring`
332. `django/contrib/gis/geos/linestring.py:111:5` · class assignment · `django.contrib.gis.geos.linestring.LineString._get_single_internal` — `_get_single_internal = _get_single_external`
333. `django/contrib/gis/geos/linestring.py:187:5` · class assignment · `django.contrib.gis.geos.linestring.LinearRing._init_func` — `_init_func = capi.create_linearring`
334. `django/contrib/gis/geos/point.py:116:5` · class assignment · `django.contrib.gis.geos.point.Point._get_single_internal` — `_get_single_internal = _get_single_external`
335. `django/contrib/gis/geos/polygon.py:150:5` · class assignment · `django.contrib.gis.geos.polygon.Polygon._set_single` — `_set_single = GEOSGeometry._set_single_rebuild`
336. `django/contrib/gis/geos/polygon.py:151:5` · class assignment · `django.contrib.gis.geos.polygon.Polygon._assign_extended_slice` — `_assign_extended_slice = GEOSGeometry._assign_extended_slice_rebuild`
337. `django/contrib/gis/geos/polygon.py:170:5` · class assignment · `django.contrib.gis.geos.polygon.Polygon.shell` — `shell = exterior_ring`
338. `django/contrib/gis/geos/prepared.py:12:5` · class assignment · `django.contrib.gis.geos.prepared.PreparedGeometry.ptr_type` — `ptr_type = capi.PREPGEOM_PTR`
339. `django/contrib/gis/geos/prepared.py:13:5` · class assignment · `django.contrib.gis.geos.prepared.PreparedGeometry.destructor` — `destructor = capi.prepared_destroy`
340. `django/contrib/gis/geos/prototypes/coordseq.py:27:5` · class assignment · `django.contrib.gis.geos.prototypes.coordseq.CsInt.argtypes` — `argtypes = [CS_PTR, POINTER(c_uint)]`
341. `django/contrib/gis/geos/prototypes/coordseq.py:28:5` · class assignment · `django.contrib.gis.geos.prototypes.coordseq.CsInt.restype` — `restype = c_int`
342. `django/contrib/gis/geos/prototypes/coordseq.py:35:5` · class assignment · `django.contrib.gis.geos.prototypes.coordseq.CsOperation.restype` — `restype = c_int`
343. `django/contrib/gis/geos/prototypes/coordseq.py:58:5` · class assignment · `django.contrib.gis.geos.prototypes.coordseq.CsOutput.restype` — `restype = CS_PTR`
344. `django/contrib/gis/geos/prototypes/geom.py:29:5` · class assignment · `django.contrib.gis.geos.prototypes.geom.GeomOutput.restype` — `restype = GEOM_PTR`
345. `django/contrib/gis/geos/prototypes/geom.py:36:5` · class assignment · `django.contrib.gis.geos.prototypes.geom.IntFromGeom.argtypes` — `argtypes = [GEOM_PTR]`
346. `django/contrib/gis/geos/prototypes/geom.py:37:5` · class assignment · `django.contrib.gis.geos.prototypes.geom.IntFromGeom.restype` — `restype = c_int`
347. `django/contrib/gis/geos/prototypes/geom.py:44:5` · class assignment · `django.contrib.gis.geos.prototypes.geom.StringFromGeom.argtypes` — `argtypes = [GEOM_PTR]`
348. `django/contrib/gis/geos/prototypes/geom.py:45:5` · class assignment · `django.contrib.gis.geos.prototypes.geom.StringFromGeom.restype` — `restype = geos_char_p`
349. `django/contrib/gis/geos/prototypes/io.py:88:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBReadFunc.argtypes` — `argtypes = [WKB_READ_PTR, c_char_p, c_size_t]`
350. `django/contrib/gis/geos/prototypes/io.py:89:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBReadFunc.restype` — `restype = GEOM_PTR`
351. `django/contrib/gis/geos/prototypes/io.py:103:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriteFunc.argtypes` — `argtypes = [WKB_WRITE_PTR, GEOM_PTR, POINTER(c_size_t)]`
352. `django/contrib/gis/geos/prototypes/io.py:104:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriteFunc.restype` — `restype = c_uchar_p`
353. `django/contrib/gis/geos/prototypes/io.py:114:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriterGet.argtypes` — `argtypes = [WKB_WRITE_PTR]`
354. `django/contrib/gis/geos/prototypes/io.py:115:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriterGet.restype` — `restype = c_int`
355. `django/contrib/gis/geos/prototypes/io.py:119:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriterSet.argtypes` — `argtypes = [WKB_WRITE_PTR, c_int]`
356. `django/contrib/gis/geos/prototypes/io.py:153:5` · class assignment · `django.contrib.gis.geos.prototypes.io._WKTReader._constructor` — `_constructor = wkt_reader_create`
357. `django/contrib/gis/geos/prototypes/io.py:154:5` · class assignment · `django.contrib.gis.geos.prototypes.io._WKTReader.ptr_type` — `ptr_type = WKT_READ_PTR`
358. `django/contrib/gis/geos/prototypes/io.py:155:5` · class assignment · `django.contrib.gis.geos.prototypes.io._WKTReader.destructor` — `destructor = wkt_reader_destroy`
359. `django/contrib/gis/geos/prototypes/io.py:164:5` · class assignment · `django.contrib.gis.geos.prototypes.io._WKBReader._constructor` — `_constructor = wkb_reader_create`
360. `django/contrib/gis/geos/prototypes/io.py:165:5` · class assignment · `django.contrib.gis.geos.prototypes.io._WKBReader.ptr_type` — `ptr_type = WKB_READ_PTR`
361. `django/contrib/gis/geos/prototypes/io.py:166:5` · class assignment · `django.contrib.gis.geos.prototypes.io._WKBReader.destructor` — `destructor = wkb_reader_destroy`
362. `django/contrib/gis/geos/prototypes/io.py:195:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKTWriter._constructor` — `_constructor = wkt_writer_create`
363. `django/contrib/gis/geos/prototypes/io.py:196:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKTWriter.ptr_type` — `ptr_type = WKT_WRITE_PTR`
364. `django/contrib/gis/geos/prototypes/io.py:197:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKTWriter.destructor` — `destructor = wkt_writer_destroy`
365. `django/contrib/gis/geos/prototypes/io.py:248:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriter._constructor` — `_constructor = wkb_writer_create`
366. `django/contrib/gis/geos/prototypes/io.py:249:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriter.ptr_type` — `ptr_type = WKB_WRITE_PTR`
367. `django/contrib/gis/geos/prototypes/io.py:250:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriter.destructor` — `destructor = wkb_writer_destroy`
368. `django/contrib/gis/geos/prototypes/io.py:251:5` · class assignment · `django.contrib.gis.geos.prototypes.io.WKBWriter.geos_version` — `geos_version = geos_version_tuple()`
369. `django/contrib/gis/geos/prototypes/misc.py:21:5` · class assignment · `django.contrib.gis.geos.prototypes.misc.DblFromGeom.restype` — `restype = c_int`
370. `django/contrib/gis/geos/prototypes/predicates.py:16:5` · class assignment · `django.contrib.gis.geos.prototypes.predicates.UnaryPredicate.argtypes` — `argtypes = [GEOM_PTR]`
371. `django/contrib/gis/geos/prototypes/predicates.py:17:5` · class assignment · `django.contrib.gis.geos.prototypes.predicates.UnaryPredicate.restype` — `restype = c_byte`
372. `django/contrib/gis/geos/prototypes/predicates.py:24:5` · class assignment · `django.contrib.gis.geos.prototypes.predicates.BinaryPredicate.argtypes` — `argtypes = [GEOM_PTR, GEOM_PTR]`
373. `django/contrib/gis/geos/prototypes/prepared.py:13:5` · class assignment · `django.contrib.gis.geos.prototypes.prepared.PreparedPredicate.argtypes` — `argtypes = [PREPGEOM_PTR, GEOM_PTR]`
374. `django/contrib/gis/geos/prototypes/prepared.py:14:5` · class assignment · `django.contrib.gis.geos.prototypes.prepared.PreparedPredicate.restype` — `restype = c_byte`
375. `django/contrib/gis/geos/prototypes/threadsafe.py:10:5` · class assignment · `django.contrib.gis.geos.prototypes.threadsafe.GEOSContextHandle.ptr_type` — `ptr_type = CONTEXT_PTR`
376. `django/contrib/gis/geos/prototypes/threadsafe.py:11:5` · class assignment · `django.contrib.gis.geos.prototypes.threadsafe.GEOSContextHandle.destructor` — `destructor = lgeos.finishGEOS_r`
377. `django/contrib/gis/geos/prototypes/topology.py:20:5` · class assignment · `django.contrib.gis.geos.prototypes.topology.Topology.argtypes` — `argtypes = [GEOM_PTR]`
378. `django/contrib/gis/geos/prototypes/topology.py:21:5` · class assignment · `django.contrib.gis.geos.prototypes.topology.Topology.restype` — `restype = GEOM_PTR`
379. `django/contrib/gis/management/commands/ogrinspect.py:42:5` · class assignment · `django.contrib.gis.management.commands.ogrinspect.Command.requires_system_checks` — `requires_system_checks = []`
380. `django/contrib/gis/measure.py:55:5` · class assignment · `django.contrib.gis.measure.MeasureBase.ALIAS` — `ALIAS = {}`
381. `django/contrib/gis/measure.py:56:5` · class assignment · `django.contrib.gis.measure.MeasureBase.UNITS` — `UNITS = {}`
382. `django/contrib/gis/measure.py:57:5` · class assignment · `django.contrib.gis.measure.MeasureBase.LALIAS` — `LALIAS = {}`
383. `django/contrib/gis/measure.py:287:5` · class assignment · `django.contrib.gis.measure.Distance.ALIAS` — `ALIAS = {'centimeter': 'cm', 'foot': 'ft', 'inches': 'inch', 'kilometer': 'km', 'kilometre': 'km', 'meter': 'm', 'metre': 'm', 'micrometer': 'um', 'micrometre': 'um', 'millimeter': 'mm', 'millimetre': 'mm', 'mile': 'mi', 'yard': 'yd', 'British chain (Benoit 1895 B)': 'british_chain_benoit', 'British chain (Sears 1922)': 'british_chain_sears', 'British chain (Sears 1922 truncated)': 'british_chain_sears_truncated', 'British foot (Sears 1922)': 'british_ft', 'British foot': 'british_ft', 'British yard (Sears 1922)': 'british_yd', 'British yard': 'british_yd', "Clarke's Foot": 'clarke_ft', "Clarke's link": 'clarke_link', 'Chain (Benoit)': 'chain_benoit', 'Chain (Sears)': 'chain_sears', 'Foot (International)': 'ft', 'Furrow Long': 'furlong', 'German legal metre': 'german_m', 'Gold Coast foot': 'gold_coast_ft', 'Indian yard': 'indian_yd', 'Link (Benoit)': 'link_benoit', 'Link (Sears)': 'link_sears', 'Nautical Mile': 'nm', 'Nautical Mile (UK)': 'nm_uk', 'US survey foot': 'survey_ft', 'U.S. Foot': 'survey_ft', 'Yard (Indian)': 'indian_yd', 'Yard (Sears)': 'sears_yd'}`
384. `django/contrib/gis/ptr.py:11:5` · class assignment · `django.contrib.gis.ptr.CPointerBase.ptr_type` — `ptr_type = c_void_p`
385. `django/contrib/humanize/apps.py:7:5` · class assignment · `django.contrib.humanize.apps.HumanizeConfig.verbose_name` — `verbose_name = _('Humanize')`
386. `django/contrib/humanize/templatetags/humanize.py:213:5` · class assignment · `django.contrib.humanize.templatetags.humanize.NaturalTimeFormatter.time_strings` — `time_strings = {'past-day': gettext_lazy('%(delta)s ago'), 'past-hour': ngettext_lazy('an hour ago', '%(count)s\xa0hours ago', 'count'), 'past-minute': ngettext_lazy('a minute ago', '%(count)s\xa0minutes ago', 'count'), 'past-second': ngettext_lazy('a second ago', '%(count)s\xa0seconds ago', 'count'), 'now': gettext_lazy('now'), 'future-second': ngettext_lazy('a second from now', '%(count)s\xa0seconds from now', 'count'), 'future-minute': ngettext_lazy('a minute from now', '%(count)s\xa0minutes from now', 'count'), 'future-hour': ngettext_lazy('an hour from now', '%(count)s\xa0hours from now', 'count'), 'future-day': gettext_lazy('%(delta)s from now')}`
387. `django/contrib/humanize/templatetags/humanize.py:248:5` · class assignment · `django.contrib.humanize.templatetags.humanize.NaturalTimeFormatter.past_substrings` — `past_substrings = {'year': npgettext_lazy('naturaltime-past', '%(num)d year', '%(num)d years', 'num'), 'month': npgettext_lazy('naturaltime-past', '%(num)d month', '%(num)d months', 'num'), 'week': npgettext_lazy('naturaltime-past', '%(num)d week', '%(num)d weeks', 'num'), 'day': npgettext_lazy('naturaltime-past', '%(num)d day', '%(num)d days', 'num'), 'hour': npgettext_lazy('naturaltime-past', '%(num)d hour', '%(num)d hours', 'num'), 'minute': npgettext_lazy('naturaltime-past', '%(num)d minute', '%(num)d minutes', 'num')}`
388. `django/contrib/humanize/templatetags/humanize.py:270:5` · class assignment · `django.contrib.humanize.templatetags.humanize.NaturalTimeFormatter.future_substrings` — `future_substrings = {'year': npgettext_lazy('naturaltime-future', '%(num)d year', '%(num)d years', 'num'), 'month': npgettext_lazy('naturaltime-future', '%(num)d month', '%(num)d months', 'num'), 'week': npgettext_lazy('naturaltime-future', '%(num)d week', '%(num)d weeks', 'num'), 'day': npgettext_lazy('naturaltime-future', '%(num)d day', '%(num)d days', 'num'), 'hour': npgettext_lazy('naturaltime-future', '%(num)d hour', '%(num)d hours', 'num'), 'minute': npgettext_lazy('naturaltime-future', '%(num)d minute', '%(num)d minutes', 'num')}`
389. `django/contrib/messages/apps.py:16:5` · class assignment · `django.contrib.messages.apps.MessagesConfig.verbose_name` — `verbose_name = _('Messages')`
390. `django/contrib/messages/storage/cookie.py:87:5` · class assignment · `django.contrib.messages.storage.cookie.CookieStorage.not_finished_json` — `not_finished_json = json.dumps('__messagesnotfinished__')`
391. `django/contrib/messages/storage/fallback.py:12:5` · class assignment · `django.contrib.messages.storage.fallback.FallbackStorage.storage_classes` — `storage_classes = (CookieStorage, SessionStorage)`
392. `django/contrib/postgres/aggregates/general.py:42:5` · class assignment · `django.contrib.postgres.aggregates.general.BoolAnd.output_field` — `output_field = BooleanField()`
393. `django/contrib/postgres/aggregates/general.py:47:5` · class assignment · `django.contrib.postgres.aggregates.general.BoolOr.output_field` — `output_field = BooleanField()`
394. `django/contrib/postgres/aggregates/general.py:54:5` · class assignment · `django.contrib.postgres.aggregates.general.JSONBAgg.output_field` — `output_field = JSONField()`
395. `django/contrib/postgres/aggregates/general.py:61:5` · class assignment · `django.contrib.postgres.aggregates.general.StringAgg.output_field` — `output_field = TextField()`
396. `django/contrib/postgres/aggregates/statistics.py:20:5` · class assignment · `django.contrib.postgres.aggregates.statistics.StatAggregate.output_field` — `output_field = FloatField()`
397. `django/contrib/postgres/aggregates/statistics.py:50:5` · class assignment · `django.contrib.postgres.aggregates.statistics.RegrCount.output_field` — `output_field = IntegerField()`
398. `django/contrib/postgres/apps.py:54:5` · class assignment · `django.contrib.postgres.apps.PostgresConfig.verbose_name` — `verbose_name = _('PostgreSQL extensions')`
399. `django/contrib/postgres/fields/array.py:20:5` · class assignment · `django.contrib.postgres.fields.array.ArrayField.default_error_messages` — `default_error_messages = {'item_invalid': _('Item %(nth)s in the array did not validate:'), 'nested_array_mismatch': _('Nested arrays must have the same length.')}`
400. `django/contrib/postgres/fields/array.py:24:5` · class assignment · `django.contrib.postgres.fields.array.ArrayField._default_hint` — `_default_hint = ('list', '[]')`
401. `django/contrib/postgres/fields/array.py:297:5` · class assignment · `django.contrib.postgres.fields.array.ArrayLenTransform.output_field` — `output_field = IntegerField()`
402. `django/contrib/postgres/fields/citext.py:7:5` · class assignment · `django.contrib.postgres.fields.citext.CICharField.system_check_removed_details` — `system_check_removed_details = {'msg': 'django.contrib.postgres.fields.CICharField is removed except for support in historical migrations.', 'hint': 'Use CharField(db_collation="…") with a case-insensitive non-deterministic collation instead.', 'id': 'fields.E905'}`
403. `django/contrib/postgres/fields/citext.py:21:5` · class assignment · `django.contrib.postgres.fields.citext.CIEmailField.system_check_removed_details` — `system_check_removed_details = {'msg': 'django.contrib.postgres.fields.CIEmailField is removed except for support in historical migrations.', 'hint': 'Use EmailField(db_collation="…") with a case-insensitive non-deterministic collation instead.', 'id': 'fields.E906'}`
404. `django/contrib/postgres/fields/citext.py:35:5` · class assignment · `django.contrib.postgres.fields.citext.CITextField.system_check_removed_details` — `system_check_removed_details = {'msg': 'django.contrib.postgres.fields.CITextField is removed except for support in historical migrations.', 'hint': 'Use TextField(db_collation="…") with a case-insensitive non-deterministic collation instead.', 'id': 'fields.E907'}`
405. `django/contrib/postgres/fields/hstore.py:15:5` · class assignment · `django.contrib.postgres.fields.hstore.HStoreField.description` — `description = _('Map of strings to strings/nulls')`
406. `django/contrib/postgres/fields/hstore.py:16:5` · class assignment · `django.contrib.postgres.fields.hstore.HStoreField.default_error_messages` — `default_error_messages = {'not_a_string': _('The value of “%(key)s” is not a string or null.')}`
407. `django/contrib/postgres/fields/hstore.py:19:5` · class assignment · `django.contrib.postgres.fields.hstore.HStoreField._default_hint` — `_default_hint = ('dict', '{}')`
408. `django/contrib/postgres/fields/hstore.py:82:5` · class assignment · `django.contrib.postgres.fields.hstore.KeyTransform.output_field` — `output_field = TextField()`
409. `django/contrib/postgres/fields/hstore.py:105:5` · class assignment · `django.contrib.postgres.fields.hstore.KeysTransform.output_field` — `output_field = ArrayField(TextField())`
410. `django/contrib/postgres/fields/hstore.py:112:5` · class assignment · `django.contrib.postgres.fields.hstore.ValuesTransform.output_field` — `output_field = ArrayField(TextField())`
411. `django/contrib/postgres/fields/jsonb.py:7:5` · class assignment · `django.contrib.postgres.fields.jsonb.JSONField.system_check_removed_details` — `system_check_removed_details = {'msg': 'django.contrib.postgres.fields.JSONField is removed except for support in historical migrations.', 'hint': 'Use django.db.models.JSONField instead.', 'id': 'fields.E904'}`
412. `django/contrib/postgres/fields/ranges.py:168:5` · class assignment · `django.contrib.postgres.fields.ranges.IntegerRangeField.base_field` — `base_field = models.IntegerField`
413. `django/contrib/postgres/fields/ranges.py:169:5` · class assignment · `django.contrib.postgres.fields.ranges.IntegerRangeField.range_type` — `range_type = NumericRange`
414. `django/contrib/postgres/fields/ranges.py:170:5` · class assignment · `django.contrib.postgres.fields.ranges.IntegerRangeField.form_field` — `form_field = forms.IntegerRangeField`
415. `django/contrib/postgres/fields/ranges.py:177:5` · class assignment · `django.contrib.postgres.fields.ranges.BigIntegerRangeField.base_field` — `base_field = models.BigIntegerField`
416. `django/contrib/postgres/fields/ranges.py:178:5` · class assignment · `django.contrib.postgres.fields.ranges.BigIntegerRangeField.range_type` — `range_type = NumericRange`
417. `django/contrib/postgres/fields/ranges.py:179:5` · class assignment · `django.contrib.postgres.fields.ranges.BigIntegerRangeField.form_field` — `form_field = forms.IntegerRangeField`
418. `django/contrib/postgres/fields/ranges.py:186:5` · class assignment · `django.contrib.postgres.fields.ranges.DecimalRangeField.base_field` — `base_field = models.DecimalField`
419. `django/contrib/postgres/fields/ranges.py:187:5` · class assignment · `django.contrib.postgres.fields.ranges.DecimalRangeField.range_type` — `range_type = NumericRange`
420. `django/contrib/postgres/fields/ranges.py:188:5` · class assignment · `django.contrib.postgres.fields.ranges.DecimalRangeField.form_field` — `form_field = forms.DecimalRangeField`
421. `django/contrib/postgres/fields/ranges.py:195:5` · class assignment · `django.contrib.postgres.fields.ranges.DateTimeRangeField.base_field` — `base_field = models.DateTimeField`
422. `django/contrib/postgres/fields/ranges.py:196:5` · class assignment · `django.contrib.postgres.fields.ranges.DateTimeRangeField.range_type` — `range_type = DateTimeTZRange`
423. `django/contrib/postgres/fields/ranges.py:197:5` · class assignment · `django.contrib.postgres.fields.ranges.DateTimeRangeField.form_field` — `form_field = forms.DateTimeRangeField`
424. `django/contrib/postgres/fields/ranges.py:204:5` · class assignment · `django.contrib.postgres.fields.ranges.DateRangeField.base_field` — `base_field = models.DateField`
425. `django/contrib/postgres/fields/ranges.py:205:5` · class assignment · `django.contrib.postgres.fields.ranges.DateRangeField.range_type` — `range_type = DateRange`
426. `django/contrib/postgres/fields/ranges.py:206:5` · class assignment · `django.contrib.postgres.fields.ranges.DateRangeField.form_field` — `form_field = forms.DateRangeField`
427. `django/contrib/postgres/fields/ranges.py:231:5` · class assignment · `django.contrib.postgres.fields.ranges.DateTimeRangeContains.postgres_operator` — `postgres_operator = RangeOperators.CONTAINS`
428. `django/contrib/postgres/fields/ranges.py:264:5` · class assignment · `django.contrib.postgres.fields.ranges.RangeContainedBy.type_mapping` — `type_mapping = {'smallint': 'int4range', 'integer': 'int4range', 'bigint': 'int8range', 'double precision': 'numrange', 'numeric': 'numrange', 'date': 'daterange', 'timestamp with time zone': 'tstzrange'}`
429. `django/contrib/postgres/fields/ranges.py:273:5` · class assignment · `django.contrib.postgres.fields.ranges.RangeContainedBy.postgres_operator` — `postgres_operator = RangeOperators.CONTAINED_BY`
430. `django/contrib/postgres/fields/ranges.py:304:5` · class assignment · `django.contrib.postgres.fields.ranges.FullyLessThan.postgres_operator` — `postgres_operator = RangeOperators.FULLY_LT`
431. `django/contrib/postgres/fields/ranges.py:310:5` · class assignment · `django.contrib.postgres.fields.ranges.FullGreaterThan.postgres_operator` — `postgres_operator = RangeOperators.FULLY_GT`
432. `django/contrib/postgres/fields/ranges.py:316:5` · class assignment · `django.contrib.postgres.fields.ranges.NotLessThan.postgres_operator` — `postgres_operator = RangeOperators.NOT_LT`
433. `django/contrib/postgres/fields/ranges.py:322:5` · class assignment · `django.contrib.postgres.fields.ranges.NotGreaterThan.postgres_operator` — `postgres_operator = RangeOperators.NOT_GT`
434. `django/contrib/postgres/fields/ranges.py:328:5` · class assignment · `django.contrib.postgres.fields.ranges.AdjacentToLookup.postgres_operator` — `postgres_operator = RangeOperators.ADJACENT_TO`
435. `django/contrib/postgres/fields/ranges.py:355:5` · class assignment · `django.contrib.postgres.fields.ranges.IsEmpty.output_field` — `output_field = models.BooleanField()`
436. `django/contrib/postgres/fields/ranges.py:362:5` · class assignment · `django.contrib.postgres.fields.ranges.LowerInclusive.output_field` — `output_field = models.BooleanField()`
437. `django/contrib/postgres/fields/ranges.py:369:5` · class assignment · `django.contrib.postgres.fields.ranges.LowerInfinite.output_field` — `output_field = models.BooleanField()`
438. `django/contrib/postgres/fields/ranges.py:376:5` · class assignment · `django.contrib.postgres.fields.ranges.UpperInclusive.output_field` — `output_field = models.BooleanField()`
439. `django/contrib/postgres/fields/ranges.py:383:5` · class assignment · `django.contrib.postgres.fields.ranges.UpperInfinite.output_field` — `output_field = models.BooleanField()`
440. `django/contrib/postgres/forms/array.py:16:5` · class assignment · `django.contrib.postgres.forms.array.SimpleArrayField.default_error_messages` — `default_error_messages = {'item_invalid': _('Item %(nth)s in the array did not validate:')}`
441. `django/contrib/postgres/forms/array.py:184:5` · class assignment · `django.contrib.postgres.forms.array.SplitArrayField.default_error_messages` — `default_error_messages = {'item_invalid': _('Item %(nth)s in the array did not validate:')}`
442. `django/contrib/postgres/forms/hstore.py:15:5` · class assignment · `django.contrib.postgres.forms.hstore.HStoreField.widget` — `widget = forms.Textarea`
443. `django/contrib/postgres/forms/hstore.py:16:5` · class assignment · `django.contrib.postgres.forms.hstore.HStoreField.default_error_messages` — `default_error_messages = {'invalid_json': _('Could not load JSON data.'), 'invalid_format': _('Input must be a JSON dictionary.')}`
444. `django/contrib/postgres/forms/ranges.py:41:5` · class assignment · `django.contrib.postgres.forms.ranges.BaseRangeField.default_error_messages` — `default_error_messages = {'invalid': _('Enter two valid values.'), 'bound_ordering': _('The start of the range must not exceed the end of the range.')}`
445. `django/contrib/postgres/forms/ranges.py:47:5` · class assignment · `django.contrib.postgres.forms.ranges.BaseRangeField.hidden_widget` — `hidden_widget = HiddenRangeWidget`
446. `django/contrib/postgres/forms/ranges.py:99:5` · class assignment · `django.contrib.postgres.forms.ranges.IntegerRangeField.default_error_messages` — `default_error_messages = {'invalid': _('Enter two whole numbers.')}`
447. `django/contrib/postgres/forms/ranges.py:100:5` · class assignment · `django.contrib.postgres.forms.ranges.IntegerRangeField.base_field` — `base_field = forms.IntegerField`
448. `django/contrib/postgres/forms/ranges.py:101:5` · class assignment · `django.contrib.postgres.forms.ranges.IntegerRangeField.range_type` — `range_type = NumericRange`
449. `django/contrib/postgres/forms/ranges.py:105:5` · class assignment · `django.contrib.postgres.forms.ranges.DecimalRangeField.default_error_messages` — `default_error_messages = {'invalid': _('Enter two numbers.')}`
450. `django/contrib/postgres/forms/ranges.py:106:5` · class assignment · `django.contrib.postgres.forms.ranges.DecimalRangeField.base_field` — `base_field = forms.DecimalField`
451. `django/contrib/postgres/forms/ranges.py:107:5` · class assignment · `django.contrib.postgres.forms.ranges.DecimalRangeField.range_type` — `range_type = NumericRange`
452. `django/contrib/postgres/forms/ranges.py:111:5` · class assignment · `django.contrib.postgres.forms.ranges.DateTimeRangeField.default_error_messages` — `default_error_messages = {'invalid': _('Enter two valid date/times.')}`
453. `django/contrib/postgres/forms/ranges.py:112:5` · class assignment · `django.contrib.postgres.forms.ranges.DateTimeRangeField.base_field` — `base_field = forms.DateTimeField`
454. `django/contrib/postgres/forms/ranges.py:113:5` · class assignment · `django.contrib.postgres.forms.ranges.DateTimeRangeField.range_type` — `range_type = DateTimeTZRange`
455. `django/contrib/postgres/forms/ranges.py:117:5` · class assignment · `django.contrib.postgres.forms.ranges.DateRangeField.default_error_messages` — `default_error_messages = {'invalid': _('Enter two valid dates.')}`
456. `django/contrib/postgres/forms/ranges.py:118:5` · class assignment · `django.contrib.postgres.forms.ranges.DateRangeField.base_field` — `base_field = forms.DateField`
457. `django/contrib/postgres/forms/ranges.py:119:5` · class assignment · `django.contrib.postgres.forms.ranges.DateRangeField.range_type` — `range_type = DateRange`
458. `django/contrib/postgres/functions.py:6:5` · class assignment · `django.contrib.postgres.functions.RandomUUID.output_field` — `output_field = UUIDField()`
459. `django/contrib/postgres/functions.py:11:5` · class assignment · `django.contrib.postgres.functions.TransactionNow.output_field` — `output_field = DateTimeField()`
460. `django/contrib/postgres/operations.py:14:5` · class assignment · `django.contrib.postgres.operations.CreateExtension.category` — `category = OperationCategory.ADDITION`
461. `django/contrib/postgres/operations.py:124:5` · class assignment · `django.contrib.postgres.operations.AddIndexConcurrently.category` — `category = OperationCategory.ADDITION`
462. `django/contrib/postgres/operations.py:150:5` · class assignment · `django.contrib.postgres.operations.RemoveIndexConcurrently.category` — `category = OperationCategory.REMOVAL`
463. `django/contrib/postgres/operations.py:219:5` · class assignment · `django.contrib.postgres.operations.CreateCollation.category` — `category = OperationCategory.ADDITION`
464. `django/contrib/postgres/operations.py:249:5` · class assignment · `django.contrib.postgres.operations.RemoveCollation.category` — `category = OperationCategory.REMOVAL`
465. `django/contrib/postgres/operations.py:277:5` · class assignment · `django.contrib.postgres.operations.AddConstraintNotValid.category` — `category = OperationCategory.ADDITION`
466. `django/contrib/postgres/operations.py:310:5` · class assignment · `django.contrib.postgres.operations.ValidateConstraint.category` — `category = OperationCategory.ALTERATION`
467. `django/contrib/postgres/search.py:93:5` · class assignment · `django.contrib.postgres.search.SearchVector.output_field` — `output_field = SearchVectorField()`
468. `django/contrib/postgres/search.py:189:5` · class assignment · `django.contrib.postgres.search.SearchQuery.output_field` — `output_field = SearchQueryField()`
469. `django/contrib/postgres/search.py:190:5` · class assignment · `django.contrib.postgres.search.SearchQuery.SEARCH_TYPES` — `SEARCH_TYPES = {'plain': 'plainto_tsquery', 'phrase': 'phraseto_tsquery', 'raw': 'to_tsquery', 'websearch': 'websearch_to_tsquery'}`
470. `django/contrib/postgres/search.py:245:5` · class assignment · `django.contrib.postgres.search.SearchRank.output_field` — `output_field = FloatField()`
471. `django/contrib/postgres/search.py:279:5` · class assignment · `django.contrib.postgres.search.SearchHeadline.output_field` — `output_field = TextField()`
472. `django/contrib/postgres/search.py:342:5` · class assignment · `django.contrib.postgres.search.TrigramBase.output_field` — `output_field = FloatField()`
473. `django/contrib/postgres/search.py:351:5` · class assignment · `django.contrib.postgres.search.TrigramWordBase.output_field` — `output_field = FloatField()`
474. `django/contrib/postgres/validators.py:14:5` · class assignment · `django.contrib.postgres.validators.ArrayMaxLengthValidator.message` — `message = ngettext_lazy('List contains %(show_value)d item, it should contain no more than %(limit_value)d.', 'List contains %(show_value)d items, it should contain no more than %(limit_value)d.', 'show_value')`
475. `django/contrib/postgres/validators.py:24:5` · class assignment · `django.contrib.postgres.validators.ArrayMinLengthValidator.message` — `message = ngettext_lazy('List contains %(show_value)d item, it should contain no fewer than %(limit_value)d.', 'List contains %(show_value)d items, it should contain no fewer than %(limit_value)d.', 'show_value')`
476. `django/contrib/postgres/validators.py:37:5` · class assignment · `django.contrib.postgres.validators.KeysValidator.messages` — `messages = {'missing_keys': _('Some keys were missing: %(keys)s'), 'extra_keys': _('Some unknown keys were provided: %(keys)s')}`
477. `django/contrib/postgres/validators.py:80:5` · class assignment · `django.contrib.postgres.validators.RangeMaxValueValidator.message` — `message = _('Ensure that the upper bound of the range is not greater than %(limit_value)s.')`
478. `django/contrib/postgres/validators.py:89:5` · class assignment · `django.contrib.postgres.validators.RangeMinValueValidator.message` — `message = _('Ensure that the lower bound of the range is not less than %(limit_value)s.')`
479. `django/contrib/redirects/admin.py:7:5` · class assignment · `django.contrib.redirects.admin.RedirectAdmin.list_display` — `list_display = ('old_path', 'new_path')`
480. `django/contrib/redirects/admin.py:8:5` · class assignment · `django.contrib.redirects.admin.RedirectAdmin.list_filter` — `list_filter = ('site',)`
481. `django/contrib/redirects/admin.py:9:5` · class assignment · `django.contrib.redirects.admin.RedirectAdmin.search_fields` — `search_fields = ('old_path', 'new_path')`
482. `django/contrib/redirects/admin.py:10:5` · class assignment · `django.contrib.redirects.admin.RedirectAdmin.radio_fields` — `radio_fields = {'site': admin.VERTICAL}`
483. `django/contrib/redirects/apps.py:8:5` · class assignment · `django.contrib.redirects.apps.RedirectsConfig.verbose_name` — `verbose_name = _('Redirects')`
484. `django/contrib/redirects/middleware.py:12:5` · class assignment · `django.contrib.redirects.middleware.RedirectFallbackMiddleware.response_gone_class` — `response_gone_class = HttpResponseGone`
485. `django/contrib/redirects/middleware.py:13:5` · class assignment · `django.contrib.redirects.middleware.RedirectFallbackMiddleware.response_redirect_class` — `response_redirect_class = HttpResponsePermanentRedirect`
486. `django/contrib/redirects/migrations/0001_initial.py:5:5` · class assignment · `django.contrib.redirects.migrations.0001_initial.Migration.dependencies` — `dependencies = [('sites', '0001_initial')]`
487. `django/contrib/redirects/migrations/0002_alter_redirect_new_path_help_text.py:5:5` · class assignment · `django.contrib.redirects.migrations.0002_alter_redirect_new_path_help_text.Migration.dependencies` — `dependencies = [('redirects', '0001_initial')]`
488. `django/contrib/redirects/migrations/0002_alter_redirect_new_path_help_text.py:9:5` · class assignment · `django.contrib.redirects.migrations.0002_alter_redirect_new_path_help_text.Migration.operations` — `operations = [migrations.AlterField(model_name='redirect', name='new_path', field=models.CharField(blank=True, help_text='This can be either an absolute path (as above) or a full URL starting with a scheme such as “https://”.', max_length=200, verbose_name='redirect to'))]`
489. `django/contrib/redirects/models.py:7:5` · class assignment · `django.contrib.redirects.models.Redirect.site` — `site = models.ForeignKey(Site, models.CASCADE, verbose_name=_('site'))`
490. `django/contrib/redirects/models.py:8:5` · class assignment · `django.contrib.redirects.models.Redirect.old_path` — `old_path = models.CharField(_('redirect from'), max_length=200, db_index=True, help_text=_('This should be an absolute path, excluding the domain name. Example: “/events/search/”.'))`
491. `django/contrib/redirects/models.py:17:5` · class assignment · `django.contrib.redirects.models.Redirect.new_path` — `new_path = models.CharField(_('redirect to'), max_length=200, blank=True, help_text=_('This can be either an absolute path (as above) or a full URL starting with a scheme such as “https://”.'))`
492. `django/contrib/sessions/apps.py:7:5` · class assignment · `django.contrib.sessions.apps.SessionsConfig.verbose_name` — `verbose_name = _('Sessions')`
493. `django/contrib/sessions/backends/cache.py:13:5` · class assignment · `django.contrib.sessions.backends.cache.SessionStore.cache_key_prefix` — `cache_key_prefix = KEY_PREFIX`
494. `django/contrib/sessions/backends/cached_db.py:21:5` · class assignment · `django.contrib.sessions.backends.cached_db.SessionStore.cache_key_prefix` — `cache_key_prefix = KEY_PREFIX`
495. `django/contrib/sessions/base_session.py:28:5` · class assignment · `django.contrib.sessions.base_session.AbstractBaseSession.session_key` — `session_key = models.CharField(_('session key'), max_length=40, primary_key=True)`
496. `django/contrib/sessions/base_session.py:29:5` · class assignment · `django.contrib.sessions.base_session.AbstractBaseSession.session_data` — `session_data = models.TextField(_('session data'))`
497. `django/contrib/sessions/base_session.py:30:5` · class assignment · `django.contrib.sessions.base_session.AbstractBaseSession.expire_date` — `expire_date = models.DateTimeField(_('expire date'), db_index=True)`
498. `django/contrib/sessions/base_session.py:32:5` · class assignment · `django.contrib.sessions.base_session.AbstractBaseSession.objects` — `objects = BaseSessionManager()`
499. `django/contrib/sessions/migrations/0001_initial.py:6:5` · class assignment · `django.contrib.sessions.migrations.0001_initial.Migration.dependencies` — `dependencies = []`
500. `django/contrib/sessions/migrations/0001_initial.py:8:5` · class assignment · `django.contrib.sessions.migrations.0001_initial.Migration.operations` — `operations = [migrations.CreateModel(name='Session', fields=[('session_key', models.CharField(max_length=40, serialize=False, verbose_name='session key', primary_key=True)), ('session_data', models.TextField(verbose_name='session data')), ('expire_date', models.DateTimeField(verbose_name='expire date', db_index=True))], options={'abstract': False, 'db_table': 'django_session', 'verbose_name': 'session', 'verbose_name_plural': 'sessions'}, managers=[('objects', django.contrib.sessions.models.SessionManager())])]`
501. `django/contrib/sessions/models.py:26:5` · class assignment · `django.contrib.sessions.models.Session.objects` — `objects = SessionManager()`
502. `django/contrib/sitemaps/apps.py:8:5` · class assignment · `django.contrib.sitemaps.apps.SiteMapsConfig.verbose_name` — `verbose_name = _('Site Maps')`
503. `django/contrib/sites/admin.py:7:5` · class assignment · `django.contrib.sites.admin.SiteAdmin.list_display` — `list_display = ('domain', 'name')`
504. `django/contrib/sites/admin.py:8:5` · class assignment · `django.contrib.sites.admin.SiteAdmin.search_fields` — `search_fields = ('domain', 'name')`
505. `django/contrib/sites/apps.py:13:5` · class assignment · `django.contrib.sites.apps.SitesConfig.verbose_name` — `verbose_name = _('Sites')`
506. `django/contrib/sites/migrations/0001_initial.py:7:5` · class assignment · `django.contrib.sites.migrations.0001_initial.Migration.dependencies` — `dependencies = []`
507. `django/contrib/sites/migrations/0001_initial.py:9:5` · class assignment · `django.contrib.sites.migrations.0001_initial.Migration.operations` — `operations = [migrations.CreateModel(name='Site', fields=[('id', models.AutoField(verbose_name='ID', serialize=False, auto_created=True, primary_key=True)), ('domain', models.CharField(max_length=100, verbose_name='domain name', validators=[_simple_domain_name_validator])), ('name', models.CharField(max_length=50, verbose_name='display name'))], options={'ordering': ['domain'], 'db_table': 'django_site', 'verbose_name': 'site', 'verbose_name_plural': 'sites'}, bases=(models.Model,), managers=[('objects', django.contrib.sites.models.SiteManager())])]`
508. `django/contrib/sites/migrations/0002_alter_domain_unique.py:6:5` · class assignment · `django.contrib.sites.migrations.0002_alter_domain_unique.Migration.dependencies` — `dependencies = [('sites', '0001_initial')]`
509. `django/contrib/sites/migrations/0002_alter_domain_unique.py:10:5` · class assignment · `django.contrib.sites.migrations.0002_alter_domain_unique.Migration.operations` — `operations = [migrations.AlterField(model_name='site', name='domain', field=models.CharField(max_length=100, unique=True, validators=[django.contrib.sites.models._simple_domain_name_validator], verbose_name='domain name'))]`
510. `django/contrib/sites/models.py:80:5` · class assignment · `django.contrib.sites.models.Site.domain` — `domain = models.CharField(_('domain name'), max_length=100, validators=[_simple_domain_name_validator], unique=True)`
511. `django/contrib/sites/models.py:86:5` · class assignment · `django.contrib.sites.models.Site.name` — `name = models.CharField(_('display name'), max_length=50)`
512. `django/contrib/sites/models.py:88:5` · class assignment · `django.contrib.sites.models.Site.objects` — `objects = SiteManager()`
513. `django/contrib/staticfiles/apps.py:9:5` · class assignment · `django.contrib.staticfiles.apps.StaticFilesConfig.verbose_name` — `verbose_name = _('Static Files')`
514. `django/contrib/staticfiles/apps.py:10:5` · class assignment · `django.contrib.staticfiles.apps.StaticFilesConfig.ignore_patterns` — `ignore_patterns = ['CVS', '.*', '*~']`
515. `django/contrib/staticfiles/finders.py:204:5` · class assignment · `django.contrib.staticfiles.finders.AppDirectoriesFinder.storage_class` — `storage_class = FileSystemStorage`
516. `django/contrib/staticfiles/finders.py:326:5` · class assignment · `django.contrib.staticfiles.finders.DefaultStorageFinder.storage` — `storage = default_storage`
517. `django/contrib/staticfiles/management/commands/collectstatic.py:20:5` · class assignment · `django.contrib.staticfiles.management.commands.collectstatic.Command.requires_system_checks` — `requires_system_checks = [Tags.staticfiles]`
518. `django/contrib/staticfiles/storage.py:51:5` · class assignment · `django.contrib.staticfiles.storage.HashedFilesMixin._js_module_import_aggregation_patterns` — `_js_module_import_aggregation_patterns = ('*.js', (('(?P<matched>import(?s:(?P<import>[\\s\\{].*?|\\*\\s*as\\s*\\w+))\\s*from\\s*[\'"](?P<url>[./].*?)["\']\\s*;)', 'import%(import)s from "%(url)s";'), ('(?P<matched>export(?s:(?P<exports>[\\s\\{].*?))\\s*from\\s*["\'](?P<url>[./].*?)["\']\\s*;)', 'export%(exports)s from "%(url)s";'), ('(?P<matched>import\\s*[\'"](?P<url>[./].*?)["\']\\s*;)', 'import"%(url)s";'), ('(?P<matched>import\\(["\'](?P<url>.*?)["\']\\))', 'import("%(url)s")')))`
519. `django/contrib/staticfiles/storage.py:79:5` · class assignment · `django.contrib.staticfiles.storage.HashedFilesMixin.patterns` — `patterns = (('*.css', ('(?P<matched>url\\([\'"]{0,1}\\s*(?P<url>.*?)["\']{0,1}\\))', ('(?P<matched>@import\\s*["\']\\s*(?P<url>.*?)["\'])', '@import url("%(url)s")'), ('(?m)^(?P<matched>/\\*#[ \\t](?-i:sourceMappingURL)=(?P<url>.*)[ \\t]*\\*/)$', '/*# sourceMappingURL=%(url)s */'))), ('*.js', (('(?m)^(?P<matched>//# (?-i:sourceMappingURL)=(?P<url>.*))$', '//# sourceMappingURL=%(url)s'),)))`
520. `django/contrib/staticfiles/testing.py:13:5` · class assignment · `django.contrib.staticfiles.testing.StaticLiveServerTestCase.static_handler` — `static_handler = StaticFilesHandler`
521. `django/contrib/syndication/apps.py:7:5` · class assignment · `django.contrib.syndication.apps.SyndicationConfig.verbose_name` — `verbose_name = _('Syndication')`
522. `django/contrib/syndication/views.py:30:5` · class assignment · `django.contrib.syndication.views.Feed.feed_type` — `feed_type = feedgenerator.DefaultFeed`
523. `django/core/cache/__init__.py:41:5` · class assignment · `django.core.cache.CacheHandler.exception_class` — `exception_class = InvalidCacheBackendError`
524. `django/core/cache/backends/db.py:50:5` · class assignment · `django.core.cache.backends.db.DatabaseCache.pickle_protocol` — `pickle_protocol = pickle.HIGHEST_PROTOCOL`
525. `django/core/cache/backends/filebased.py:20:5` · class assignment · `django.core.cache.backends.filebased.FileBasedCache.pickle_protocol` — `pickle_protocol = pickle.HIGHEST_PROTOCOL`
526. `django/core/cache/backends/locmem.py:18:5` · class assignment · `django.core.cache.backends.locmem.LocMemCache.pickle_protocol` — `pickle_protocol = pickle.HIGHEST_PROTOCOL`
527. `django/core/handlers/asgi.py:146:5` · class assignment · `django.core.handlers.asgi.ASGIHandler.request_class` — `request_class = ASGIRequest`
528. `django/core/handlers/wsgi.py:114:5` · class assignment · `django.core.handlers.wsgi.WSGIHandler.request_class` — `request_class = WSGIRequest`
529. `django/core/management/base.py:273:5` · class assignment · `django.core.management.base.BaseCommand.base_stealth_options` — `base_stealth_options = ('stderr', 'stdout')`
530. `django/core/management/base.py:275:5` · class assignment · `django.core.management.base.BaseCommand.stealth_options` — `stealth_options = ()`
531. `django/core/management/commands/check.py:11:5` · class assignment · `django.core.management.commands.check.Command.requires_system_checks` — `requires_system_checks = []`
532. `django/core/management/commands/compilemessages.py:32:5` · class assignment · `django.core.management.commands.compilemessages.Command.requires_system_checks` — `requires_system_checks = []`
533. `django/core/management/commands/compilemessages.py:35:5` · class assignment · `django.core.management.commands.compilemessages.Command.program_options` — `program_options = ['--check-format']`
534. `django/core/management/commands/createcachetable.py:18:5` · class assignment · `django.core.management.commands.createcachetable.Command.requires_system_checks` — `requires_system_checks = []`
535. `django/core/management/commands/dbshell.py:13:5` · class assignment · `django.core.management.commands.dbshell.Command.requires_system_checks` — `requires_system_checks = []`
536. `django/core/management/commands/diffsettings.py:13:5` · class assignment · `django.core.management.commands.diffsettings.Command.requires_system_checks` — `requires_system_checks = []`
537. `django/core/management/commands/flush.py:15:5` · class assignment · `django.core.management.commands.flush.Command.stealth_options` — `stealth_options = ('reset_sequences', 'allow_cascade', 'inhibit_post_migrate')`
538. `django/core/management/commands/inspectdb.py:14:5` · class assignment · `django.core.management.commands.inspectdb.Command.requires_system_checks` — `requires_system_checks = []`
539. `django/core/management/commands/inspectdb.py:15:5` · class assignment · `django.core.management.commands.inspectdb.Command.stealth_options` — `stealth_options = ('table_name_filter',)`
540. `django/core/management/commands/makemessages.py:208:5` · class assignment · `django.core.management.commands.makemessages.Command.translatable_file_class` — `translatable_file_class = TranslatableFile`
541. `django/core/management/commands/makemessages.py:209:5` · class assignment · `django.core.management.commands.makemessages.Command.build_file_class` — `build_file_class = BuildFile`
542. `django/core/management/commands/makemessages.py:211:5` · class assignment · `django.core.management.commands.makemessages.Command.requires_system_checks` — `requires_system_checks = []`
543. `django/core/management/commands/makemessages.py:213:5` · class assignment · `django.core.management.commands.makemessages.Command.msgmerge_options` — `msgmerge_options = ['-q', '--backup=none', '--previous', '--update']`
544. `django/core/management/commands/makemessages.py:214:5` · class assignment · `django.core.management.commands.makemessages.Command.msguniq_options` — `msguniq_options = ['--to-code=utf-8']`
545. `django/core/management/commands/makemessages.py:215:5` · class assignment · `django.core.management.commands.makemessages.Command.msgattrib_options` — `msgattrib_options = ['--no-obsolete']`
546. `django/core/management/commands/makemessages.py:216:5` · class assignment · `django.core.management.commands.makemessages.Command.xgettext_options` — `xgettext_options = ['--from-code=UTF-8', '--add-comments=Translators']`
547. `django/core/management/commands/makemigrations.py:27:5` · class assignment · `django.core.management.commands.makemigrations.Command.autodetector` — `autodetector = MigrationAutodetector`
548. `django/core/management/commands/migrate.py:18:5` · class assignment · `django.core.management.commands.migrate.Command.autodetector` — `autodetector = MigrationAutodetector`
549. `django/core/management/commands/runserver.py:30:5` · class assignment · `django.core.management.commands.runserver.Command.stealth_options` — `stealth_options = ('shutdown_message',)`
550. `django/core/management/commands/runserver.py:37:5` · class assignment · `django.core.management.commands.runserver.Command.server_cls` — `server_cls = WSGIServer`
551. `django/core/management/commands/shell.py:22:5` · class assignment · `django.core.management.commands.shell.Command.requires_system_checks` — `requires_system_checks = []`
552. `django/core/management/commands/shell.py:23:5` · class assignment · `django.core.management.commands.shell.Command.shells` — `shells = ['ipython', 'bpython', 'python']`
553. `django/core/management/commands/test.py:14:5` · class assignment · `django.core.management.commands.test.Command.requires_system_checks` — `requires_system_checks = []`
554. `django/core/management/commands/testserver.py:9:5` · class assignment · `django.core.management.commands.testserver.Command.requires_system_checks` — `requires_system_checks = []`
555. `django/core/management/templates.py:37:5` · class assignment · `django.core.management.templates.TemplateCommand.requires_system_checks` — `requires_system_checks = []`
556. `django/core/management/templates.py:39:5` · class assignment · `django.core.management.templates.TemplateCommand.url_schemes` — `url_schemes = ['http', 'https', 'ftp']`
557. `django/core/management/templates.py:41:5` · class assignment · `django.core.management.templates.TemplateCommand.rewrite_template_suffixes` — `rewrite_template_suffixes = (('.py-tpl', '.py'),)`
558. `django/core/paginator.py:30:5` · class assignment · `django.core.paginator.Paginator.ELLIPSIS` — `ELLIPSIS = _('…')`
559. `django/core/paginator.py:31:5` · class assignment · `django.core.paginator.Paginator.default_error_messages` — `default_error_messages = {'invalid_page': _('That page number is not an integer'), 'min_page': _('That page number is less than 1'), 'no_results': _('That page contains no results')}`
560. `django/core/serializers/base.py:81:5` · class assignment · `django.core.serializers.base.Serializer.progress_class` — `progress_class = ProgressBar`
561. `django/core/serializers/base.py:82:5` · class assignment · `django.core.serializers.base.Serializer.stream_class` — `stream_class = StringIO`
562. `django/core/validators.py:22:5` · class assignment · `django.core.validators.RegexValidator.message` — `message = _('Enter a valid value.')`
563. `django/core/validators.py:70:5` · class assignment · `django.core.validators.DomainNameValidator.message` — `message = _('Enter a valid domain name.')`
564. `django/core/validators.py:138:5` · class assignment · `django.core.validators.URLValidator.hostname_re` — `hostname_re = DomainNameValidator.hostname_re`
565. `django/core/validators.py:139:5` · class assignment · `django.core.validators.URLValidator.domain_re` — `domain_re = DomainNameValidator.domain_re`
566. `django/core/validators.py:140:5` · class assignment · `django.core.validators.URLValidator.tld_re` — `tld_re = DomainNameValidator.tld_re`
567. `django/core/validators.py:153:5` · class assignment · `django.core.validators.URLValidator.message` — `message = _('Enter a valid URL.')`
568. `django/core/validators.py:154:5` · class assignment · `django.core.validators.URLValidator.schemes` — `schemes = ['http', 'https', 'ftp', 'ftps']`
569. `django/core/validators.py:156:5` · class assignment · `django.core.validators.URLValidator.max_length` — `max_length = MAX_URL_LENGTH`
570. `django/core/validators.py:211:5` · class assignment · `django.core.validators.EmailValidator.message` — `message = _('Enter a valid email address.')`
571. `django/core/validators.py:213:5` · class assignment · `django.core.validators.EmailValidator.hostname_re` — `hostname_re = DomainNameValidator.hostname_re`
572. `django/core/validators.py:214:5` · class assignment · `django.core.validators.EmailValidator.domain_re` — `domain_re = DomainNameValidator.domain_re`
573. `django/core/validators.py:215:5` · class assignment · `django.core.validators.EmailValidator.tld_no_fqdn_re` — `tld_no_fqdn_re = DomainNameValidator.tld_no_fqdn_re`
574. `django/core/validators.py:217:5` · class assignment · `django.core.validators.EmailValidator.user_regex` — `user_regex = _lazy_re_compile('(^[-!#$%&\'*+/=?^_`{}|~0-9A-Z]+(\\.[-!#$%&\'*+/=?^_`{}|~0-9A-Z]+)*\\Z|^"([\\001-\\010\\013\\014\\016-\\037!#-\\[\\]-\\177]|\\\\[\\001-\\011\\013\\014\\016-\\177])*"\\Z)', re.IGNORECASE)`
575. `django/core/validators.py:229:5` · class assignment · `django.core.validators.EmailValidator.literal_regex` — `literal_regex = _lazy_re_compile('\\[([A-F0-9:.]+)\\]\\Z', re.IGNORECASE)`
576. `django/core/validators.py:234:5` · class assignment · `django.core.validators.EmailValidator.domain_allowlist` — `domain_allowlist = ['localhost']`
577. `django/core/validators.py:381:5` · class assignment · `django.core.validators.BaseValidator.message` — `message = _('Ensure this value is %(limit_value)s (it is %(show_value)s).')`
578. `django/core/validators.py:416:5` · class assignment · `django.core.validators.MaxValueValidator.message` — `message = _('Ensure this value is less than or equal to %(limit_value)s.')`
579. `django/core/validators.py:425:5` · class assignment · `django.core.validators.MinValueValidator.message` — `message = _('Ensure this value is greater than or equal to %(limit_value)s.')`
580. `django/core/validators.py:434:5` · class assignment · `django.core.validators.StepValueValidator.message` — `message = _('Ensure this value is a multiple of step size %(limit_value)s.')`
581. `django/core/validators.py:472:5` · class assignment · `django.core.validators.MinLengthValidator.message` — `message = ngettext_lazy('Ensure this value has at least %(limit_value)d character (it has %(show_value)d).', 'Ensure this value has at least %(limit_value)d characters (it has %(show_value)d).', 'limit_value')`
582. `django/core/validators.py:490:5` · class assignment · `django.core.validators.MaxLengthValidator.message` — `message = ngettext_lazy('Ensure this value has at most %(limit_value)d character (it has %(show_value)d).', 'Ensure this value has at most %(limit_value)d characters (it has %(show_value)d).', 'limit_value')`
583. `django/core/validators.py:513:5` · class assignment · `django.core.validators.DecimalValidator.messages` — `messages = {'invalid': _('Enter a number.'), 'max_digits': ngettext_lazy('Ensure that there are no more than %(max)s digit in total.', 'Ensure that there are no more than %(max)s digits in total.', 'max'), 'max_decimal_places': ngettext_lazy('Ensure that there are no more than %(max)s decimal place.', 'Ensure that there are no more than %(max)s decimal places.', 'max'), 'max_whole_digits': ngettext_lazy('Ensure that there are no more than %(max)s digit before the decimal point.', 'Ensure that there are no more than %(max)s digits before the decimal point.', 'max')}`
584. `django/core/validators.py:596:5` · class assignment · `django.core.validators.FileExtensionValidator.message` — `message = _('File extension “%(extension)s” is not allowed. Allowed extensions are: %(allowed_extensions)s.')`
585. `django/core/validators.py:659:5` · class assignment · `django.core.validators.ProhibitNullCharactersValidator.message` — `message = _('Null characters are not allowed.')`
586. `django/db/backends/base/base.py:34:5` · class assignment · `django.db.backends.base.base.BaseDatabaseWrapper.data_types` — `data_types = {}`
587. `django/db/backends/base/base.py:36:5` · class assignment · `django.db.backends.base.base.BaseDatabaseWrapper.data_types_suffix` — `data_types_suffix = {}`
588. `django/db/backends/base/base.py:38:5` · class assignment · `django.db.backends.base.base.BaseDatabaseWrapper.data_type_check_constraints` — `data_type_check_constraints = {}`
589. `django/db/backends/base/base.py:49:5` · class assignment · `django.db.backends.base.base.BaseDatabaseWrapper.validation_class` — `validation_class = BaseDatabaseValidation`
590. `django/db/backends/base/features.py:13:5` · class assignment · `django.db.backends.base.features.BaseDatabaseFeatures.empty_fetchmany_value` — `empty_fetchmany_value = []`
591. `django/db/backends/base/features.py:142:5` · class assignment · `django.db.backends.base.features.BaseDatabaseFeatures.introspected_field_types` — `introspected_field_types = {'AutoField': 'AutoField', 'BigAutoField': 'BigAutoField', 'BigIntegerField': 'BigIntegerField', 'BinaryField': 'BinaryField', 'BooleanField': 'BooleanField', 'CharField': 'CharField', 'DurationField': 'DurationField', 'GenericIPAddressField': 'GenericIPAddressField', 'IntegerField': 'IntegerField', 'PositiveBigIntegerField': 'PositiveBigIntegerField', 'PositiveIntegerField': 'PositiveIntegerField', 'PositiveSmallIntegerField': 'PositiveSmallIntegerField', 'SmallAutoField': 'SmallAutoField', 'SmallIntegerField': 'SmallIntegerField', 'TimeField': 'TimeField'}`
592. `django/db/backends/base/features.py:219:5` · class assignment · `django.db.backends.base.features.BaseDatabaseFeatures.closed_cursor_error_class` — `closed_cursor_error_class = ProgrammingError`
593. `django/db/backends/base/features.py:371:5` · class assignment · `django.db.backends.base.features.BaseDatabaseFeatures.test_collations` — `test_collations = {'ci': None, 'cs': None, 'non_default': None, 'swedish_ci': None, 'virtual': None}`
594. `django/db/backends/base/features.py:392:5` · class assignment · `django.db.backends.base.features.BaseDatabaseFeatures.django_test_skips` — `django_test_skips = {}`
595. `django/db/backends/base/introspection.py:17:5` · class assignment · `django.db.backends.base.introspection.BaseDatabaseIntrospection.data_types_reverse` — `data_types_reverse = {}`
596. `django/db/backends/base/operations.py:38:5` · class assignment · `django.db.backends.base.operations.BaseDatabaseOperations.set_operators` — `set_operators = {'union': 'UNION', 'intersection': 'INTERSECT', 'difference': 'EXCEPT'}`
597. `django/db/backends/base/operations.py:46:5` · class assignment · `django.db.backends.base.operations.BaseDatabaseOperations.cast_data_types` — `cast_data_types = {}`
598. `django/db/backends/base/operations.py:522:5` · class assignment · `django.db.backends.base.operations.BaseDatabaseOperations.prep_for_iexact_query` — `prep_for_iexact_query = prep_for_like_query`
599. `django/db/backends/base/schema.py:97:5` · class assignment · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.sql_alter_column_no_default_null` — `sql_alter_column_no_default_null = sql_alter_column_no_default`
600. `django/db/backends/base/schema.py:113:5` · class assignment · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.sql_delete_check` — `sql_delete_check = sql_delete_constraint`
601. `django/db/backends/base/schema.py:119:5` · class assignment · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.sql_delete_unique` — `sql_delete_unique = sql_delete_constraint`
602. `django/db/backends/base/schema.py:127:5` · class assignment · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.sql_delete_fk` — `sql_delete_fk = sql_delete_constraint`
603. `django/db/backends/base/schema.py:143:5` · class assignment · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.sql_delete_pk` — `sql_delete_pk = sql_delete_constraint`
604. `django/db/backends/dummy/base.py:32:5` · class assignment · `django.db.backends.dummy.base.DatabaseOperations.quote_name` — `quote_name = complain`
605. `django/db/backends/dummy/base.py:36:5` · class assignment · `django.db.backends.dummy.base.DatabaseClient.runshell` — `runshell = complain`
606. `django/db/backends/dummy/base.py:40:5` · class assignment · `django.db.backends.dummy.base.DatabaseCreation.create_test_db` — `create_test_db = ignore`
607. `django/db/backends/dummy/base.py:41:5` · class assignment · `django.db.backends.dummy.base.DatabaseCreation.destroy_test_db` — `destroy_test_db = ignore`
608. `django/db/backends/dummy/base.py:42:5` · class assignment · `django.db.backends.dummy.base.DatabaseCreation.serialize_db_to_string` — `serialize_db_to_string = ignore`
609. `django/db/backends/dummy/base.py:46:5` · class assignment · `django.db.backends.dummy.base.DatabaseIntrospection.get_table_list` — `get_table_list = complain`
610. `django/db/backends/dummy/base.py:47:5` · class assignment · `django.db.backends.dummy.base.DatabaseIntrospection.get_table_description` — `get_table_description = complain`
611. `django/db/backends/dummy/base.py:48:5` · class assignment · `django.db.backends.dummy.base.DatabaseIntrospection.get_relations` — `get_relations = complain`
612. `django/db/backends/dummy/base.py:49:5` · class assignment · `django.db.backends.dummy.base.DatabaseIntrospection.get_indexes` — `get_indexes = complain`
613. `django/db/backends/dummy/base.py:53:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper.operators` — `operators = {}`
614. `django/db/backends/dummy/base.py:58:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper._cursor` — `_cursor = complain`
615. `django/db/backends/dummy/base.py:59:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper.ensure_connection` — `ensure_connection = complain`
616. `django/db/backends/dummy/base.py:60:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper._commit` — `_commit = complain`
617. `django/db/backends/dummy/base.py:61:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper._rollback` — `_rollback = ignore`
618. `django/db/backends/dummy/base.py:62:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper._close` — `_close = ignore`
619. `django/db/backends/dummy/base.py:63:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper._savepoint` — `_savepoint = ignore`
620. `django/db/backends/dummy/base.py:64:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper._savepoint_commit` — `_savepoint_commit = complain`
621. `django/db/backends/dummy/base.py:65:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper._savepoint_rollback` — `_savepoint_rollback = ignore`
622. `django/db/backends/dummy/base.py:66:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper._set_autocommit` — `_set_autocommit = complain`
623. `django/db/backends/dummy/base.py:68:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper.client_class` — `client_class = DatabaseClient`
624. `django/db/backends/dummy/base.py:69:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper.creation_class` — `creation_class = DatabaseCreation`
625. `django/db/backends/dummy/base.py:70:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper.features_class` — `features_class = DummyDatabaseFeatures`
626. `django/db/backends/dummy/base.py:71:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper.introspection_class` — `introspection_class = DatabaseIntrospection`
627. `django/db/backends/dummy/base.py:72:5` · class assignment · `django.db.backends.dummy.base.DatabaseWrapper.ops_class` — `ops_class = DatabaseOperations`
628. `django/db/backends/mysql/base.py:63:5` · class assignment · `django.db.backends.mysql.base.CursorWrapper.codes_for_integrityerror` — `codes_for_integrityerror = (1048, 1690, 3819, 4025)`
629. `django/db/backends/mysql/base.py:108:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper._data_types` — `_data_types = {'AutoField': 'integer AUTO_INCREMENT', 'BigAutoField': 'bigint AUTO_INCREMENT', 'BinaryField': 'longblob', 'BooleanField': 'bool', 'CharField': 'varchar(%(max_length)s)', 'DateField': 'date', 'DateTimeField': 'datetime(6)', 'DecimalField': 'numeric(%(max_digits)s, %(decimal_places)s)', 'DurationField': 'bigint', 'FileField': 'varchar(%(max_length)s)', 'FilePathField': 'varchar(%(max_length)s)', 'FloatField': 'double precision', 'IntegerField': 'integer', 'BigIntegerField': 'bigint', 'IPAddressField': 'char(15)', 'GenericIPAddressField': 'char(39)', 'JSONField': 'json', 'OneToOneField': 'integer', 'PositiveBigIntegerField': 'bigint UNSIGNED', 'PositiveIntegerField': 'integer UNSIGNED', 'PositiveSmallIntegerField': 'smallint UNSIGNED', 'SlugField': 'varchar(%(max_length)s)', 'SmallAutoField': 'smallint AUTO_INCREMENT', 'SmallIntegerField': 'smallint', 'TextField': 'longtext', 'TimeField': 'time(6)', 'UUIDField': 'char(32)'}`
630. `django/db/backends/mysql/base.py:150:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper._limited_data_types` — `_limited_data_types = ('tinyblob', 'blob', 'mediumblob', 'longblob', 'tinytext', 'text', 'mediumtext', 'longtext', 'json')`
631. `django/db/backends/mysql/base.py:162:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.operators` — `operators = {'exact': '= %s', 'iexact': 'LIKE %s', 'contains': 'LIKE BINARY %s', 'icontains': 'LIKE %s', 'gt': '> %s', 'gte': '>= %s', 'lt': '< %s', 'lte': '<= %s', 'startswith': 'LIKE BINARY %s', 'endswith': 'LIKE BINARY %s', 'istartswith': 'LIKE %s', 'iendswith': 'LIKE %s'}`
632. `django/db/backends/mysql/base.py:186:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.pattern_ops` — `pattern_ops = {'contains': "LIKE BINARY CONCAT('%%', {}, '%%')", 'icontains': "LIKE CONCAT('%%', {}, '%%')", 'startswith': "LIKE BINARY CONCAT({}, '%%')", 'istartswith': "LIKE CONCAT({}, '%%')", 'endswith': "LIKE BINARY CONCAT('%%', {})", 'iendswith': "LIKE CONCAT('%%', {})"}`
633. `django/db/backends/mysql/base.py:202:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.Database` — `Database = Database`
634. `django/db/backends/mysql/base.py:203:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.SchemaEditorClass` — `SchemaEditorClass = DatabaseSchemaEditor`
635. `django/db/backends/mysql/base.py:205:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.client_class` — `client_class = DatabaseClient`
636. `django/db/backends/mysql/base.py:206:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.creation_class` — `creation_class = DatabaseCreation`
637. `django/db/backends/mysql/base.py:207:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.features_class` — `features_class = DatabaseFeatures`
638. `django/db/backends/mysql/base.py:208:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.introspection_class` — `introspection_class = DatabaseIntrospection`
639. `django/db/backends/mysql/base.py:209:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.ops_class` — `ops_class = DatabaseOperations`
640. `django/db/backends/mysql/base.py:210:5` · class assignment · `django.db.backends.mysql.base.DatabaseWrapper.validation_class` — `validation_class = DatabaseValidation`
641. `django/db/backends/mysql/features.py:8:5` · class assignment · `django.db.backends.mysql.features.DatabaseFeatures.empty_fetchmany_value` — `empty_fetchmany_value = ()`
642. `django/db/backends/mysql/operations.py:23:5` · class assignment · `django.db.backends.mysql.operations.DatabaseOperations.cast_data_types` — `cast_data_types = {'AutoField': 'signed integer', 'BigAutoField': 'signed integer', 'SmallAutoField': 'signed integer', 'CharField': 'char(%(max_length)s)', 'DecimalField': 'decimal(%(max_digits)s, %(decimal_places)s)', 'TextField': 'char', 'IntegerField': 'signed integer', 'BigIntegerField': 'signed integer', 'SmallIntegerField': 'signed integer', 'PositiveBigIntegerField': 'unsigned integer', 'PositiveIntegerField': 'unsigned integer', 'PositiveSmallIntegerField': 'unsigned integer', 'DurationField': 'signed integer'}`
643. `django/db/backends/mysql/operations.py:42:5` · class assignment · `django.db.backends.mysql.operations.DatabaseOperations._extract_format_re` — `_extract_format_re = _lazy_re_compile('[A-Z_]+')`
644. `django/db/backends/oracle/base.py:120:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.data_types` — `data_types = {'AutoField': 'NUMBER(11) GENERATED BY DEFAULT ON NULL AS IDENTITY', 'BigAutoField': 'NUMBER(19) GENERATED BY DEFAULT ON NULL AS IDENTITY', 'BinaryField': 'BLOB', 'BooleanField': 'NUMBER(1)', 'CharField': 'NVARCHAR2(%(max_length)s)', 'DateField': 'DATE', 'DateTimeField': 'TIMESTAMP', 'DecimalField': 'NUMBER(%(max_digits)s, %(decimal_places)s)', 'DurationField': 'INTERVAL DAY(9) TO SECOND(6)', 'FileField': 'NVARCHAR2(%(max_length)s)', 'FilePathField': 'NVARCHAR2(%(max_length)s)', 'FloatField': 'DOUBLE PRECISION', 'IntegerField': 'NUMBER(11)', 'JSONField': 'NCLOB', 'BigIntegerField': 'NUMBER(19)', 'IPAddressField': 'VARCHAR2(15)', 'GenericIPAddressField': 'VARCHAR2(39)', 'OneToOneField': 'NUMBER(11)', 'PositiveBigIntegerField': 'NUMBER(19)', 'PositiveIntegerField': 'NUMBER(11)', 'PositiveSmallIntegerField': 'NUMBER(11)', 'SlugField': 'NVARCHAR2(%(max_length)s)', 'SmallAutoField': 'NUMBER(5) GENERATED BY DEFAULT ON NULL AS IDENTITY', 'SmallIntegerField': 'NUMBER(11)', 'TextField': 'NCLOB', 'TimeField': 'TIMESTAMP', 'URLField': 'VARCHAR2(%(max_length)s)', 'UUIDField': 'VARCHAR2(32)'}`
645. `django/db/backends/oracle/base.py:150:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.data_type_check_constraints` — `data_type_check_constraints = {'BooleanField': '%(qn_column)s IN (0,1)', 'JSONField': '%(qn_column)s IS JSON', 'PositiveBigIntegerField': '%(qn_column)s >= 0', 'PositiveIntegerField': '%(qn_column)s >= 0', 'PositiveSmallIntegerField': '%(qn_column)s >= 0'}`
646. `django/db/backends/oracle/base.py:159:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper._limited_data_types` — `_limited_data_types = ('clob', 'nclob', 'blob')`
647. `django/db/backends/oracle/base.py:161:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.operators` — `operators = _UninitializedOperatorsDescriptor()`
648. `django/db/backends/oracle/base.py:163:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper._standard_operators` — `_standard_operators = {'exact': '= %s', 'iexact': '= UPPER(%s)', 'contains': "LIKE TRANSLATE(%s USING NCHAR_CS) ESCAPE TRANSLATE('\\' USING NCHAR_CS)", 'icontains': "LIKE UPPER(TRANSLATE(%s USING NCHAR_CS)) ESCAPE TRANSLATE('\\' USING NCHAR_CS)", 'gt': '> %s', 'gte': '>= %s', 'lt': '< %s', 'lte': '<= %s', 'startswith': "LIKE TRANSLATE(%s USING NCHAR_CS) ESCAPE TRANSLATE('\\' USING NCHAR_CS)", 'endswith': "LIKE TRANSLATE(%s USING NCHAR_CS) ESCAPE TRANSLATE('\\' USING NCHAR_CS)", 'istartswith': "LIKE UPPER(TRANSLATE(%s USING NCHAR_CS)) ESCAPE TRANSLATE('\\' USING NCHAR_CS)", 'iendswith': "LIKE UPPER(TRANSLATE(%s USING NCHAR_CS)) ESCAPE TRANSLATE('\\' USING NCHAR_CS)"}`
649. `django/db/backends/oracle/base.py:212:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper._pattern_ops` — `_pattern_ops = {'contains': "'%%' || {} || '%%'", 'icontains': "'%%' || UPPER({}) || '%%'", 'startswith': "{} || '%%'", 'istartswith': "UPPER({}) || '%%'", 'endswith': "'%%' || {}", 'iendswith': "'%%' || UPPER({})"}`
650. `django/db/backends/oracle/base.py:230:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.Database` — `Database = Database`
651. `django/db/backends/oracle/base.py:231:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.SchemaEditorClass` — `SchemaEditorClass = DatabaseSchemaEditor`
652. `django/db/backends/oracle/base.py:233:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.client_class` — `client_class = DatabaseClient`
653. `django/db/backends/oracle/base.py:234:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.creation_class` — `creation_class = DatabaseCreation`
654. `django/db/backends/oracle/base.py:235:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.features_class` — `features_class = DatabaseFeatures`
655. `django/db/backends/oracle/base.py:236:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.introspection_class` — `introspection_class = DatabaseIntrospection`
656. `django/db/backends/oracle/base.py:237:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.ops_class` — `ops_class = DatabaseOperations`
657. `django/db/backends/oracle/base.py:238:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper.validation_class` — `validation_class = DatabaseValidation`
658. `django/db/backends/oracle/base.py:239:5` · class assignment · `django.db.backends.oracle.base.DatabaseWrapper._connection_pools` — `_connection_pools = {}`
659. `django/db/backends/oracle/features.py:8:5` · class assignment · `django.db.backends.oracle.features.DatabaseFeatures.minimum_database_version` — `minimum_database_version = (19,)`
660. `django/db/backends/oracle/features.py:40:5` · class assignment · `django.db.backends.oracle.features.DatabaseFeatures.closed_cursor_error_class` — `closed_cursor_error_class = InterfaceError`
661. `django/db/backends/oracle/operations.py:72:5` · class assignment · `django.db.backends.oracle.operations.DatabaseOperations.cast_data_types` — `cast_data_types = {'AutoField': 'NUMBER(11)', 'BigAutoField': 'NUMBER(19)', 'SmallAutoField': 'NUMBER(5)', 'TextField': cast_char_field_without_max_length}`
662. `django/db/backends/oracle/operations.py:88:5` · class assignment · `django.db.backends.oracle.operations.DatabaseOperations._extract_format_re` — `_extract_format_re = _lazy_re_compile('[A-Z_]+')`
663. `django/db/backends/oracle/operations.py:132:5` · class assignment · `django.db.backends.oracle.operations.DatabaseOperations._tzname_re` — `_tzname_re = _lazy_re_compile('^[\\w/:+-]+$')`
664. `django/db/backends/oracle/schema.py:20:5` · class assignment · `django.db.backends.oracle.schema.DatabaseSchemaEditor.sql_alter_column_no_default_null` — `sql_alter_column_no_default_null = sql_alter_column_no_default`
665. `django/db/backends/oracle/utils.py:50:5` · class assignment · `django.db.backends.oracle.utils.Oracle_datetime.input_size` — `input_size = Database.DB_TYPE_TIMESTAMP`
666. `django/db/backends/oracle/utils.py:73:5` · class assignment · `django.db.backends.oracle.utils.BulkInsertMapper.types` — `types = {'AutoField': NUMBER, 'BigAutoField': NUMBER, 'BigIntegerField': NUMBER, 'BinaryField': BLOB, 'BooleanField': NUMBER, 'DateField': DATE, 'DateTimeField': TIMESTAMP, 'DecimalField': NUMBER, 'DurationField': INTERVAL, 'FloatField': NUMBER, 'IntegerField': NUMBER, 'PositiveBigIntegerField': NUMBER, 'PositiveIntegerField': NUMBER, 'PositiveSmallIntegerField': NUMBER, 'SmallAutoField': NUMBER, 'SmallIntegerField': NUMBER, 'TextField': NCLOB, 'TimeField': TIMESTAMP}`
667. `django/db/backends/postgresql/base.py:96:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.data_types` — `data_types = {'AutoField': 'integer', 'BigAutoField': 'bigint', 'BinaryField': 'bytea', 'BooleanField': 'boolean', 'CharField': _get_varchar_column, 'DateField': 'date', 'DateTimeField': 'timestamp with time zone', 'DecimalField': 'numeric(%(max_digits)s, %(decimal_places)s)', 'DurationField': 'interval', 'FileField': 'varchar(%(max_length)s)', 'FilePathField': 'varchar(%(max_length)s)', 'FloatField': 'double precision', 'IntegerField': 'integer', 'BigIntegerField': 'bigint', 'IPAddressField': 'inet', 'GenericIPAddressField': 'inet', 'JSONField': 'jsonb', 'OneToOneField': 'integer', 'PositiveBigIntegerField': 'bigint', 'PositiveIntegerField': 'integer', 'PositiveSmallIntegerField': 'smallint', 'SlugField': 'varchar(%(max_length)s)', 'SmallAutoField': 'smallint', 'SmallIntegerField': 'smallint', 'TextField': 'text', 'TimeField': 'time', 'UUIDField': 'uuid'}`
668. `django/db/backends/postgresql/base.py:125:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.data_type_check_constraints` — `data_type_check_constraints = {'PositiveBigIntegerField': '"%(column)s" >= 0', 'PositiveIntegerField': '"%(column)s" >= 0', 'PositiveSmallIntegerField': '"%(column)s" >= 0'}`
669. `django/db/backends/postgresql/base.py:130:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.data_types_suffix` — `data_types_suffix = {'AutoField': 'GENERATED BY DEFAULT AS IDENTITY', 'BigAutoField': 'GENERATED BY DEFAULT AS IDENTITY', 'SmallAutoField': 'GENERATED BY DEFAULT AS IDENTITY'}`
670. `django/db/backends/postgresql/base.py:135:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.operators` — `operators = {'exact': '= %s', 'iexact': '= UPPER(%s)', 'contains': 'LIKE %s', 'icontains': 'LIKE UPPER(%s)', 'regex': '~ %s', 'iregex': '~* %s', 'gt': '> %s', 'gte': '>= %s', 'lt': '< %s', 'lte': '<= %s', 'startswith': 'LIKE %s', 'endswith': 'LIKE %s', 'istartswith': 'LIKE UPPER(%s)', 'iendswith': 'LIKE UPPER(%s)'}`
671. `django/db/backends/postgresql/base.py:163:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.pattern_ops` — `pattern_ops = {'contains': "LIKE '%%' || {} || '%%'", 'icontains': "LIKE '%%' || UPPER({}) || '%%'", 'startswith': "LIKE {} || '%%'", 'istartswith': "LIKE UPPER({}) || '%%'", 'endswith': "LIKE '%%' || {}", 'iendswith': "LIKE '%%' || UPPER({})"}`
672. `django/db/backends/postgresql/base.py:172:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.Database` — `Database = Database`
673. `django/db/backends/postgresql/base.py:173:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.SchemaEditorClass` — `SchemaEditorClass = DatabaseSchemaEditor`
674. `django/db/backends/postgresql/base.py:175:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.client_class` — `client_class = DatabaseClient`
675. `django/db/backends/postgresql/base.py:176:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.creation_class` — `creation_class = DatabaseCreation`
676. `django/db/backends/postgresql/base.py:177:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.features_class` — `features_class = DatabaseFeatures`
677. `django/db/backends/postgresql/base.py:178:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.introspection_class` — `introspection_class = DatabaseIntrospection`
678. `django/db/backends/postgresql/base.py:179:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper.ops_class` — `ops_class = DatabaseOperations`
679. `django/db/backends/postgresql/base.py:182:5` · class assignment · `django.db.backends.postgresql.base.DatabaseWrapper._connection_pools` — `_connection_pools = {}`
680. `django/db/backends/postgresql/features.py:10:5` · class assignment · `django.db.backends.postgresql.features.DatabaseFeatures.minimum_database_version` — `minimum_database_version = (14,)`
681. `django/db/backends/postgresql/features.py:34:5` · class assignment · `django.db.backends.postgresql.features.DatabaseFeatures.closed_cursor_error_class` — `closed_cursor_error_class = InterfaceError`
682. `django/db/backends/postgresql/features.py:70:5` · class assignment · `django.db.backends.postgresql.features.DatabaseFeatures.test_collations` — `test_collations = {'deterministic': 'C', 'non_default': 'sv-x-icu', 'swedish_ci': 'sv-x-icu', 'virtual': 'sv-x-icu'}`
683. `django/db/backends/postgresql/introspection.py:39:5` · class assignment · `django.db.backends.postgresql.introspection.DatabaseIntrospection.ignored_tables` — `ignored_tables = []`
684. `django/db/backends/postgresql/operations.py:46:5` · class assignment · `django.db.backends.postgresql.operations.DatabaseOperations.cast_data_types` — `cast_data_types = {'AutoField': 'integer', 'BigAutoField': 'bigint', 'SmallAutoField': 'smallint'}`
685. `django/db/backends/postgresql/operations.py:85:5` · class assignment · `django.db.backends.postgresql.operations.DatabaseOperations._extract_format_re` — `_extract_format_re = _lazy_re_compile('[A-Z_]+')`
686. `django/db/backends/sqlite3/_functions.py:503:5` · class assignment · `django.db.backends.sqlite3._functions.StdDevPop.finalize` — `finalize = statistics.pstdev`
687. `django/db/backends/sqlite3/_functions.py:507:5` · class assignment · `django.db.backends.sqlite3._functions.StdDevSamp.finalize` — `finalize = statistics.stdev`
688. `django/db/backends/sqlite3/_functions.py:511:5` · class assignment · `django.db.backends.sqlite3._functions.VarPop.finalize` — `finalize = statistics.pvariance`
689. `django/db/backends/sqlite3/_functions.py:515:5` · class assignment · `django.db.backends.sqlite3._functions.VarSamp.finalize` — `finalize = statistics.variance`
690. `django/db/backends/sqlite3/base.py:66:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.data_types` — `data_types = {'AutoField': 'integer', 'BigAutoField': 'integer', 'BinaryField': 'BLOB', 'BooleanField': 'bool', 'CharField': _get_varchar_column, 'DateField': 'date', 'DateTimeField': 'datetime', 'DecimalField': 'decimal', 'DurationField': 'bigint', 'FileField': 'varchar(%(max_length)s)', 'FilePathField': 'varchar(%(max_length)s)', 'FloatField': 'real', 'IntegerField': 'integer', 'BigIntegerField': 'bigint', 'IPAddressField': 'char(15)', 'GenericIPAddressField': 'char(39)', 'JSONField': 'text', 'OneToOneField': 'integer', 'PositiveBigIntegerField': 'bigint unsigned', 'PositiveIntegerField': 'integer unsigned', 'PositiveSmallIntegerField': 'smallint unsigned', 'SlugField': 'varchar(%(max_length)s)', 'SmallAutoField': 'integer', 'SmallIntegerField': 'smallint', 'TextField': 'text', 'TimeField': 'time', 'UUIDField': 'char(32)'}`
691. `django/db/backends/sqlite3/base.py:95:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.data_type_check_constraints` — `data_type_check_constraints = {'PositiveBigIntegerField': '"%(column)s" >= 0', 'JSONField': '(JSON_VALID("%(column)s") OR "%(column)s" IS NULL)', 'PositiveIntegerField': '"%(column)s" >= 0', 'PositiveSmallIntegerField': '"%(column)s" >= 0'}`
692. `django/db/backends/sqlite3/base.py:101:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.data_types_suffix` — `data_types_suffix = {'AutoField': 'AUTOINCREMENT', 'BigAutoField': 'AUTOINCREMENT', 'SmallAutoField': 'AUTOINCREMENT'}`
693. `django/db/backends/sqlite3/base.py:109:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.operators` — `operators = {'exact': '= %s', 'iexact': "LIKE %s ESCAPE '\\'", 'contains': "LIKE %s ESCAPE '\\'", 'icontains': "LIKE %s ESCAPE '\\'", 'regex': 'REGEXP %s', 'iregex': "REGEXP '(?i)' || %s", 'gt': '> %s', 'gte': '>= %s', 'lt': '< %s', 'lte': '<= %s', 'startswith': "LIKE %s ESCAPE '\\'", 'endswith': "LIKE %s ESCAPE '\\'", 'istartswith': "LIKE %s ESCAPE '\\'", 'iendswith': "LIKE %s ESCAPE '\\'"}`
694. `django/db/backends/sqlite3/base.py:135:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.pattern_ops` — `pattern_ops = {'contains': "LIKE '%%' || {} || '%%' ESCAPE '\\'", 'icontains': "LIKE '%%' || UPPER({}) || '%%' ESCAPE '\\'", 'startswith': "LIKE {} || '%%' ESCAPE '\\'", 'istartswith': "LIKE UPPER({}) || '%%' ESCAPE '\\'", 'endswith': "LIKE '%%' || {} ESCAPE '\\'", 'iendswith': "LIKE '%%' || UPPER({}) ESCAPE '\\'"}`
695. `django/db/backends/sqlite3/base.py:146:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.Database` — `Database = Database`
696. `django/db/backends/sqlite3/base.py:147:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.SchemaEditorClass` — `SchemaEditorClass = DatabaseSchemaEditor`
697. `django/db/backends/sqlite3/base.py:149:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.client_class` — `client_class = DatabaseClient`
698. `django/db/backends/sqlite3/base.py:150:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.creation_class` — `creation_class = DatabaseCreation`
699. `django/db/backends/sqlite3/base.py:151:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.features_class` — `features_class = DatabaseFeatures`
700. `django/db/backends/sqlite3/base.py:152:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.introspection_class` — `introspection_class = DatabaseIntrospection`
701. `django/db/backends/sqlite3/base.py:153:5` · class assignment · `django.db.backends.sqlite3.base.DatabaseWrapper.ops_class` — `ops_class = DatabaseOperations`
702. `django/db/backends/sqlite3/features.py:12:5` · class assignment · `django.db.backends.sqlite3.features.DatabaseFeatures.minimum_database_version` — `minimum_database_version = (3, 31)`
703. `django/db/backends/sqlite3/features.py:43:5` · class assignment · `django.db.backends.sqlite3.features.DatabaseFeatures.test_collations` — `test_collations = {'ci': 'nocase', 'cs': 'binary', 'non_default': 'nocase', 'virtual': 'nocase'}`
704. `django/db/backends/sqlite3/introspection.py:32:5` · class assignment · `django.db.backends.sqlite3.introspection.FlexibleFieldLookupDict.base_data_types_reverse` — `base_data_types_reverse = {'bool': 'BooleanField', 'boolean': 'BooleanField', 'smallint': 'SmallIntegerField', 'smallint unsigned': 'PositiveSmallIntegerField', 'smallinteger': 'SmallIntegerField', 'int': 'IntegerField', 'integer': 'IntegerField', 'bigint': 'BigIntegerField', 'integer unsigned': 'PositiveIntegerField', 'bigint unsigned': 'PositiveBigIntegerField', 'decimal': 'DecimalField', 'real': 'FloatField', 'text': 'TextField', 'char': 'CharField', 'varchar': 'CharField', 'blob': 'BinaryField', 'date': 'DateField', 'datetime': 'DateTimeField', 'time': 'TimeField'}`
705. `django/db/backends/sqlite3/introspection.py:60:5` · class assignment · `django.db.backends.sqlite3.introspection.DatabaseIntrospection.data_types_reverse` — `data_types_reverse = FlexibleFieldLookupDict()`
706. `django/db/backends/sqlite3/operations.py:22:5` · class assignment · `django.db.backends.sqlite3.operations.DatabaseOperations.cast_data_types` — `cast_data_types = {'DateField': 'TEXT', 'DateTimeField': 'TEXT'}`
707. `django/db/backends/sqlite3/schema.py:18:5` · class assignment · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor.sql_create_column_inline_fk` — `sql_create_column_inline_fk = sql_create_inline_fk`
708. `django/db/migrations/migration.py:28:5` · class assignment · `django.db.migrations.migration.Migration.operations` — `operations = []`
709. `django/db/migrations/migration.py:32:5` · class assignment · `django.db.migrations.migration.Migration.dependencies` — `dependencies = []`
710. `django/db/migrations/migration.py:37:5` · class assignment · `django.db.migrations.migration.Migration.run_before` — `run_before = []`
711. `django/db/migrations/migration.py:42:5` · class assignment · `django.db.migrations.migration.Migration.replaces` — `replaces = []`
712. `django/db/migrations/operations/base.py:45:5` · class assignment · `django.db.migrations.operations.base.Operation.serialization_expand_args` — `serialization_expand_args = []`
713. `django/db/migrations/operations/fields.py:78:5` · class assignment · `django.db.migrations.operations.fields.AddField.category` — `category = OperationCategory.ADDITION`
714. `django/db/migrations/operations/fields.py:159:5` · class assignment · `django.db.migrations.operations.fields.RemoveField.category` — `category = OperationCategory.REMOVAL`
715. `django/db/migrations/operations/fields.py:208:5` · class assignment · `django.db.migrations.operations.fields.AlterField.category` — `category = OperationCategory.ALTERATION`
716. `django/db/migrations/operations/fields.py:279:5` · class assignment · `django.db.migrations.operations.fields.RenameField.category` — `category = OperationCategory.ALTERATION`
717. `django/db/migrations/operations/models.py:44:5` · class assignment · `django.db.migrations.operations.models.CreateModel.category` — `category = OperationCategory.ADDITION`
718. `django/db/migrations/operations/models.py:45:5` · class assignment · `django.db.migrations.operations.models.CreateModel.serialization_expand_args` — `serialization_expand_args = ['fields', 'options', 'managers']`
719. `django/db/migrations/operations/models.py:428:5` · class assignment · `django.db.migrations.operations.models.DeleteModel.category` — `category = OperationCategory.REMOVAL`
720. `django/db/migrations/operations/models.py:465:5` · class assignment · `django.db.migrations.operations.models.RenameModel.category` — `category = OperationCategory.ALTERATION`
721. `django/db/migrations/operations/models.py:584:5` · class assignment · `django.db.migrations.operations.models.ModelOptionOperation.category` — `category = OperationCategory.ALTERATION`
722. `django/db/migrations/operations/models.py:850:5` · class assignment · `django.db.migrations.operations.models.AlterModelOptions.ALTER_OPTION_KEYS` — `ALTER_OPTION_KEYS = ['base_manager_name', 'default_manager_name', 'default_related_name', 'get_latest_by', 'managed', 'ordering', 'permissions', 'default_permissions', 'select_on_save', 'verbose_name', 'verbose_name_plural']`
723. `django/db/migrations/operations/models.py:900:5` · class assignment · `django.db.migrations.operations.models.AlterModelManagers.serialization_expand_args` — `serialization_expand_args = ['managers']`
724. `django/db/migrations/operations/models.py:937:5` · class assignment · `django.db.migrations.operations.models.AddIndex.category` — `category = OperationCategory.ADDITION`
725. `django/db/migrations/operations/models.py:1001:5` · class assignment · `django.db.migrations.operations.models.RemoveIndex.category` — `category = OperationCategory.REMOVAL`
726. `django/db/migrations/operations/models.py:1046:5` · class assignment · `django.db.migrations.operations.models.RenameIndex.category` — `category = OperationCategory.ALTERATION`
727. `django/db/migrations/operations/models.py:1198:5` · class assignment · `django.db.migrations.operations.models.AddConstraint.category` — `category = OperationCategory.ADDITION`
728. `django/db/migrations/operations/models.py:1255:5` · class assignment · `django.db.migrations.operations.models.RemoveConstraint.category` — `category = OperationCategory.REMOVAL`
729. `django/db/migrations/operations/models.py:1298:5` · class assignment · `django.db.migrations.operations.models.AlterConstraint.category` — `category = OperationCategory.ALTERATION`
730. `django/db/migrations/operations/special.py:14:5` · class assignment · `django.db.migrations.operations.special.SeparateDatabaseAndState.category` — `category = OperationCategory.MIXED`
731. `django/db/migrations/operations/special.py:15:5` · class assignment · `django.db.migrations.operations.special.SeparateDatabaseAndState.serialization_expand_args` — `serialization_expand_args = ['database_operations', 'state_operations']`
732. `django/db/migrations/operations/special.py:72:5` · class assignment · `django.db.migrations.operations.special.RunSQL.category` — `category = OperationCategory.SQL`
733. `django/db/migrations/operations/special.py:143:5` · class assignment · `django.db.migrations.operations.special.RunPython.category` — `category = OperationCategory.PYTHON`
734. `django/db/models/aggregates.py:162:5` · class assignment · `django.db.models.aggregates.Count.output_field` — `output_field = IntegerField()`
735. `django/db/models/base.py:458:5` · class assignment · `django.db.models.base.ModelState.fields_cache` — `fields_cache = ModelStateFieldsCacheDescriptor()`
736. `django/db/models/constraints.py:22:5` · class assignment · `django.db.models.constraints.BaseConstraint.default_violation_error_message` — `default_violation_error_message = _('Constraint “%(name)s” is violated.')`
737. `django/db/models/constraints.py:26:5` · class assignment · `django.db.models.constraints.BaseConstraint.non_db_attrs` — `non_db_attrs = ('violation_error_code', 'violation_error_message')`
738. `django/db/models/expressions.py:861:5` · class assignment · `django.db.models.expressions.TemporalSubtraction.output_field` — `output_field = fields.DurationField()`
739. `django/db/models/expressions.py:1795:5` · class assignment · `django.db.models.expressions.Exists.output_field` — `output_field = fields.BooleanField()`
740. `django/db/models/fields/__init__.py:132:5` · class assignment · `django.db.models.fields.Field.default_validators` — `default_validators = []`
741. `django/db/models/fields/__init__.py:133:5` · class assignment · `django.db.models.fields.Field.default_error_messages` — `default_error_messages = {'invalid_choice': _('Value %(value)r is not a valid choice.'), 'null': _('This field cannot be null.'), 'blank': _('This field cannot be blank.'), 'unique': _('%(model_name)s with this %(field_label)s already exists.'), 'unique_for_date': _('%(field_label)s must be unique for %(date_field_label)s %(lookup_type)s.')}`
742. `django/db/models/fields/__init__.py:150:5` · class assignment · `django.db.models.fields.Field.non_db_attrs` — `non_db_attrs = ('blank', 'choices', 'db_column', 'editable', 'error_messages', 'help_text', 'limit_choices_to', 'on_delete', 'related_name', 'related_query_name', 'validators', 'verbose_name')`
743. `django/db/models/fields/__init__.py:176:5` · class assignment · `django.db.models.fields.Field.descriptor_class` — `descriptor_class = DeferredAttribute`
744. `django/db/models/fields/__init__.py:1161:5` · class assignment · `django.db.models.fields.BooleanField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value must be either True or False.'), 'invalid_nullable': _('“%(value)s” value must be either True, False, or None.')}`
745. `django/db/models/fields/__init__.py:1165:5` · class assignment · `django.db.models.fields.BooleanField.description` — `description = _('Boolean (Either True or False)')`
746. `django/db/models/fields/__init__.py:1325:5` · class assignment · `django.db.models.fields.CommaSeparatedIntegerField.default_validators` — `default_validators = [validators.validate_comma_separated_integer_list]`
747. `django/db/models/fields/__init__.py:1326:5` · class assignment · `django.db.models.fields.CommaSeparatedIntegerField.description` — `description = _('Comma-separated integers')`
748. `django/db/models/fields/__init__.py:1327:5` · class assignment · `django.db.models.fields.CommaSeparatedIntegerField.system_check_removed_details` — `system_check_removed_details = {'msg': 'CommaSeparatedIntegerField is removed except for support in historical migrations.', 'hint': 'Use CharField(validators=[validate_comma_separated_integer_list]) instead.', 'id': 'fields.E901'}`
749. `django/db/models/fields/__init__.py:1425:5` · class assignment · `django.db.models.fields.DateField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value has an invalid date format. It must be in YYYY-MM-DD format.'), 'invalid_date': _('“%(value)s” value has the correct format (YYYY-MM-DD) but it is an invalid date.')}`
750. `django/db/models/fields/__init__.py:1435:5` · class assignment · `django.db.models.fields.DateField.description` — `description = _('Date (without time)')`
751. `django/db/models/fields/__init__.py:1560:5` · class assignment · `django.db.models.fields.DateTimeField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value has an invalid format. It must be in YYYY-MM-DD HH:MM[:ss[.uuuuuu]][TZ] format.'), 'invalid_date': _('“%(value)s” value has the correct format (YYYY-MM-DD) but it is an invalid date.'), 'invalid_datetime': _('“%(value)s” value has the correct format (YYYY-MM-DD HH:MM[:ss[.uuuuuu]][TZ]) but it is an invalid date/time.')}`
752. `django/db/models/fields/__init__.py:1575:5` · class assignment · `django.db.models.fields.DateTimeField.description` — `description = _('Date (with time)')`
753. `django/db/models/fields/__init__.py:1701:5` · class assignment · `django.db.models.fields.DecimalField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value must be a decimal number.')}`
754. `django/db/models/fields/__init__.py:1704:5` · class assignment · `django.db.models.fields.DecimalField.description` — `description = _('Decimal number')`
755. `django/db/models/fields/__init__.py:1862:5` · class assignment · `django.db.models.fields.DurationField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value has an invalid format. It must be in [DD] [[HH:]MM:]ss[.uuuuuu] format.')}`
756. `django/db/models/fields/__init__.py:1868:5` · class assignment · `django.db.models.fields.DurationField.description` — `description = _('Duration')`
757. `django/db/models/fields/__init__.py:1919:5` · class assignment · `django.db.models.fields.EmailField.default_validators` — `default_validators = [validators.validate_email]`
758. `django/db/models/fields/__init__.py:1920:5` · class assignment · `django.db.models.fields.EmailField.description` — `description = _('Email address')`
759. `django/db/models/fields/__init__.py:1945:5` · class assignment · `django.db.models.fields.FilePathField.description` — `description = _('File path')`
760. `django/db/models/fields/__init__.py:2022:5` · class assignment · `django.db.models.fields.FloatField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value must be a float.')}`
761. `django/db/models/fields/__init__.py:2025:5` · class assignment · `django.db.models.fields.FloatField.description` — `description = _('Floating point number')`
762. `django/db/models/fields/__init__.py:2064:5` · class assignment · `django.db.models.fields.IntegerField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value must be an integer.')}`
763. `django/db/models/fields/__init__.py:2067:5` · class assignment · `django.db.models.fields.IntegerField.description` — `description = _('Integer')`
764. `django/db/models/fields/__init__.py:2163:5` · class assignment · `django.db.models.fields.BigIntegerField.description` — `description = _('Big (8 byte) integer')`
765. `django/db/models/fields/__init__.py:2180:5` · class assignment · `django.db.models.fields.SmallIntegerField.description` — `description = _('Small integer')`
766. `django/db/models/fields/__init__.py:2188:5` · class assignment · `django.db.models.fields.IPAddressField.description` — `description = _('IPv4 address')`
767. `django/db/models/fields/__init__.py:2189:5` · class assignment · `django.db.models.fields.IPAddressField.system_check_removed_details` — `system_check_removed_details = {'msg': 'IPAddressField has been removed except for support in historical migrations.', 'hint': 'Use GenericIPAddressField instead.', 'id': 'fields.E900'}`
768. `django/db/models/fields/__init__.py:2219:5` · class assignment · `django.db.models.fields.GenericIPAddressField.description` — `description = _('IP address')`
769. `django/db/models/fields/__init__.py:2220:5` · class assignment · `django.db.models.fields.GenericIPAddressField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a valid %(protocol)s address.')}`
770. `django/db/models/fields/__init__.py:2309:5` · class assignment · `django.db.models.fields.NullBooleanField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value must be either None, True or False.'), 'invalid_nullable': _('“%(value)s” value must be either None, True or False.')}`
771. `django/db/models/fields/__init__.py:2313:5` · class assignment · `django.db.models.fields.NullBooleanField.description` — `description = _('Boolean (Either True, False or None)')`
772. `django/db/models/fields/__init__.py:2314:5` · class assignment · `django.db.models.fields.NullBooleanField.system_check_removed_details` — `system_check_removed_details = {'msg': 'NullBooleanField is removed except for support in historical migrations.', 'hint': 'Use BooleanField(null=True, blank=True) instead.', 'id': 'fields.E903'}`
773. `django/db/models/fields/__init__.py:2364:5` · class assignment · `django.db.models.fields.PositiveBigIntegerField.description` — `description = _('Positive big integer')`
774. `django/db/models/fields/__init__.py:2379:5` · class assignment · `django.db.models.fields.PositiveIntegerField.description` — `description = _('Positive integer')`
775. `django/db/models/fields/__init__.py:2394:5` · class assignment · `django.db.models.fields.PositiveSmallIntegerField.description` — `description = _('Positive small integer')`
776. `django/db/models/fields/__init__.py:2409:5` · class assignment · `django.db.models.fields.SlugField.default_validators` — `default_validators = [validators.validate_slug]`
777. `django/db/models/fields/__init__.py:2410:5` · class assignment · `django.db.models.fields.SlugField.description` — `description = _('Slug (up to %(max_length)s)')`
778. `django/db/models/fields/__init__.py:2446:5` · class assignment · `django.db.models.fields.TextField.description` — `description = _('Text')`
779. `django/db/models/fields/__init__.py:2524:5` · class assignment · `django.db.models.fields.TimeField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” value has an invalid format. It must be in HH:MM[:ss[.uuuuuu]] format.'), 'invalid_time': _('“%(value)s” value has the correct format (HH:MM[:ss[.uuuuuu]]) but it is an invalid time.')}`
780. `django/db/models/fields/__init__.py:2534:5` · class assignment · `django.db.models.fields.TimeField.description` — `description = _('Time')`
781. `django/db/models/fields/__init__.py:2641:5` · class assignment · `django.db.models.fields.URLField.default_validators` — `default_validators = [validators.URLValidator()]`
782. `django/db/models/fields/__init__.py:2642:5` · class assignment · `django.db.models.fields.URLField.description` — `description = _('URL')`
783. `django/db/models/fields/__init__.py:2666:5` · class assignment · `django.db.models.fields.BinaryField.description` — `description = _('Raw binary data')`
784. `django/db/models/fields/__init__.py:2730:5` · class assignment · `django.db.models.fields.UUIDField.default_error_messages` — `default_error_messages = {'invalid': _('“%(value)s” is not a valid UUID.')}`
785. `django/db/models/fields/__init__.py:2733:5` · class assignment · `django.db.models.fields.UUIDField.description` — `description = _('Universally unique identifier')`
786. `django/db/models/fields/composite.py:51:5` · class assignment · `django.db.models.fields.composite.CompositePrimaryKey.descriptor_class` — `descriptor_class = CompositeAttribute`
787. `django/db/models/fields/files.py:239:5` · class assignment · `django.db.models.fields.files.FileField.attr_class` — `attr_class = FieldFile`
788. `django/db/models/fields/files.py:242:5` · class assignment · `django.db.models.fields.files.FileField.descriptor_class` — `descriptor_class = FileDescriptor`
789. `django/db/models/fields/files.py:244:5` · class assignment · `django.db.models.fields.files.FileField.description` — `description = _('File')`
790. `django/db/models/fields/files.py:418:5` · class assignment · `django.db.models.fields.files.ImageField.attr_class` — `attr_class = ImageFieldFile`
791. `django/db/models/fields/files.py:419:5` · class assignment · `django.db.models.fields.files.ImageField.descriptor_class` — `descriptor_class = ImageFileDescriptor`
792. `django/db/models/fields/files.py:420:5` · class assignment · `django.db.models.fields.files.ImageField.description` — `description = _('Image')`
793. `django/db/models/fields/json.py:24:5` · class assignment · `django.db.models.fields.json.JSONField.description` — `description = _('A JSON object')`
794. `django/db/models/fields/json.py:25:5` · class assignment · `django.db.models.fields.json.JSONField.default_error_messages` — `default_error_messages = {'invalid': _('Value must be valid JSON.')}`
795. `django/db/models/fields/json.py:28:5` · class assignment · `django.db.models.fields.json.JSONField._default_hint` — `_default_hint = ('dict', '{}')`
796. `django/db/models/fields/json.py:435:5` · class assignment · `django.db.models.fields.json.KeyTextTransform.output_field` — `output_field = TextField()`
797. `django/db/models/fields/mixins.py:54:5` · class assignment · `django.db.models.fields.mixins.CheckFieldDefaultMixin._default_hint` — `_default_hint = ('<valid default>', '<invalid default>')`
798. `django/db/models/fields/related.py:531:5` · class assignment · `django.db.models.fields.related.ForeignObject.related_accessor_class` — `related_accessor_class = ReverseManyToOneDescriptor`
799. `django/db/models/fields/related.py:532:5` · class assignment · `django.db.models.fields.related.ForeignObject.forward_related_accessor_class` — `forward_related_accessor_class = ForwardManyToOneDescriptor`
800. `django/db/models/fields/related.py:533:5` · class assignment · `django.db.models.fields.related.ForeignObject.rel_class` — `rel_class = ForeignObjectRel`
801. `django/db/models/fields/related.py:967:5` · class assignment · `django.db.models.fields.related.ForeignKey.descriptor_class` — `descriptor_class = ForeignKeyDeferredAttribute`
802. `django/db/models/fields/related.py:974:5` · class assignment · `django.db.models.fields.related.ForeignKey.rel_class` — `rel_class = ManyToOneRel`
803. `django/db/models/fields/related.py:977:5` · class assignment · `django.db.models.fields.related.ForeignKey.default_error_messages` — `default_error_messages = {'invalid': _('%(model)s instance with %(field)s %(value)r is not a valid choice.')}`
804. `django/db/models/fields/related.py:982:5` · class assignment · `django.db.models.fields.related.ForeignKey.description` — `description = _('Foreign Key (type determined by related field)')`
805. `django/db/models/fields/related.py:1272:5` · class assignment · `django.db.models.fields.related.OneToOneField.related_accessor_class` — `related_accessor_class = ReverseOneToOneDescriptor`
806. `django/db/models/fields/related.py:1273:5` · class assignment · `django.db.models.fields.related.OneToOneField.forward_related_accessor_class` — `forward_related_accessor_class = ForwardOneToOneDescriptor`
807. `django/db/models/fields/related.py:1274:5` · class assignment · `django.db.models.fields.related.OneToOneField.rel_class` — `rel_class = OneToOneRel`
808. `django/db/models/fields/related.py:1276:5` · class assignment · `django.db.models.fields.related.OneToOneField.description` — `description = _('One-to-one relationship')`
809. `django/db/models/fields/related.py:1381:5` · class assignment · `django.db.models.fields.related.ManyToManyField.rel_class` — `rel_class = ManyToManyRel`
810. `django/db/models/fields/related.py:1383:5` · class assignment · `django.db.models.fields.related.ManyToManyField.description` — `description = _('Many-to-many relationship')`
811. `django/db/models/fields/tuple_lookups.py:29:5` · class assignment · `django.db.models.fields.tuple_lookups.Tuple.output_field` — `output_field = models.Field()`
812. `django/db/models/functions/comparison.py:109:5` · class assignment · `django.db.models.functions.comparison.Collate.collation_re` — `collation_re = _lazy_re_compile('^[\\w-]+$')`
813. `django/db/models/functions/datetime.py:43:5` · class assignment · `django.db.models.functions.datetime.Extract.output_field` — `output_field = IntegerField()`
814. `django/db/models/functions/datetime.py:216:5` · class assignment · `django.db.models.functions.datetime.Now.output_field` — `output_field = DateTimeField()`
815. `django/db/models/functions/datetime.py:405:5` · class assignment · `django.db.models.functions.datetime.TruncDate.output_field` — `output_field = DateField()`
816. `django/db/models/functions/datetime.py:417:5` · class assignment · `django.db.models.functions.datetime.TruncTime.output_field` — `output_field = TimeField()`
817. `django/db/models/functions/json.py:10:5` · class assignment · `django.db.models.functions.json.JSONArray.output_field` — `output_field = JSONField()`
818. `django/db/models/functions/json.py:70:5` · class assignment · `django.db.models.functions.json.JSONObject.output_field` — `output_field = JSONField()`
819. `django/db/models/functions/text.py:45:5` · class assignment · `django.db.models.functions.text.Chr.output_field` — `output_field = CharField()`
820. `django/db/models/functions/text.py:86:5` · class assignment · `django.db.models.functions.text.ConcatPair.as_sqlite` — `as_sqlite = pipes_concat_sql`
821. `django/db/models/functions/text.py:156:5` · class assignment · `django.db.models.functions.text.Left.output_field` — `output_field = CharField()`
822. `django/db/models/functions/text.py:183:5` · class assignment · `django.db.models.functions.text.Length.output_field` — `output_field = IntegerField()`
823. `django/db/models/functions/text.py:198:5` · class assignment · `django.db.models.functions.text.LPad.output_field` — `output_field = CharField()`
824. `django/db/models/functions/text.py:223:5` · class assignment · `django.db.models.functions.text.Ord.output_field` — `output_field = IntegerField()`
825. `django/db/models/functions/text.py:234:5` · class assignment · `django.db.models.functions.text.Repeat.output_field` — `output_field = CharField()`
826. `django/db/models/functions/text.py:338:5` · class assignment · `django.db.models.functions.text.StrIndex.output_field` — `output_field = IntegerField()`
827. `django/db/models/functions/text.py:346:5` · class assignment · `django.db.models.functions.text.Substr.output_field` — `output_field = CharField()`
828. `django/db/models/functions/window.py:21:5` · class assignment · `django.db.models.functions.window.CumeDist.output_field` — `output_field = FloatField()`
829. `django/db/models/functions/window.py:27:5` · class assignment · `django.db.models.functions.window.DenseRank.output_field` — `output_field = IntegerField()`
830. `django/db/models/functions/window.py:96:5` · class assignment · `django.db.models.functions.window.Ntile.output_field` — `output_field = IntegerField()`
831. `django/db/models/functions/window.py:107:5` · class assignment · `django.db.models.functions.window.PercentRank.output_field` — `output_field = FloatField()`
832. `django/db/models/functions/window.py:113:5` · class assignment · `django.db.models.functions.window.Rank.output_field` — `output_field = IntegerField()`
833. `django/db/models/functions/window.py:119:5` · class assignment · `django.db.models.functions.window.RowNumber.output_field` — `output_field = IntegerField()`
834. `django/db/models/indexes.py:219:5` · class assignment · `django.db.models.indexes.IndexExpression.wrapper_classes` — `wrapper_classes = (OrderBy, Collate)`
835. `django/db/models/lookups.py:462:5` · class assignment · `django.db.models.lookups.IntegerFieldOverflow.underflow_exception` — `underflow_exception = EmptyResultSet`
836. `django/db/models/lookups.py:463:5` · class assignment · `django.db.models.lookups.IntegerFieldOverflow.overflow_exception` — `overflow_exception = EmptyResultSet`
837. `django/db/models/lookups.py:498:5` · class assignment · `django.db.models.lookups.IntegerGreaterThan.underflow_exception` — `underflow_exception = FullResultSet`
838. `django/db/models/lookups.py:505:5` · class assignment · `django.db.models.lookups.IntegerGreaterThanOrEqual.underflow_exception` — `underflow_exception = FullResultSet`
839. `django/db/models/lookups.py:510:5` · class assignment · `django.db.models.lookups.IntegerLessThan.overflow_exception` — `overflow_exception = FullResultSet`
840. `django/db/models/lookups.py:515:5` · class assignment · `django.db.models.lookups.IntegerLessThanOrEqual.overflow_exception` — `overflow_exception = FullResultSet`
841. `django/db/models/options.py:106:5` · class assignment · `django.db.models.options.Options.default_apps` — `default_apps = apps`
842. `django/db/models/query_utils.py:49:5` · class assignment · `django.db.models.query_utils.Q.default` — `default = AND`
843. `django/db/models/query_utils.py:51:5` · class assignment · `django.db.models.query_utils.Q.connectors` — `connectors = (None, AND, OR, XOR)`
844. `django/db/models/query_utils.py:321:5` · class assignment · `django.db.models.query_utils.RegisterLookupMixin.get_lookups` — `get_lookups = class_or_instance_method(get_class_lookups, get_instance_lookups)`
845. `django/db/models/query_utils.py:377:5` · class assignment · `django.db.models.query_utils.RegisterLookupMixin.register_lookup` — `register_lookup = class_or_instance_method(register_class_lookup, register_instance_lookup)`
846. `django/db/models/query_utils.py:401:5` · class assignment · `django.db.models.query_utils.RegisterLookupMixin._unregister_lookup` — `_unregister_lookup = class_or_instance_method(_unregister_class_lookup, _unregister_instance_lookup)`
847. `django/db/models/sql/compiler.py:1680:5` · class assignment · `django.db.models.sql.compiler.SQLInsertCompiler.returning_params` — `returning_params = ()`
848. `django/db/models/sql/query.py:231:5` · class assignment · `django.db.models.sql.query.Query.base_table_class` — `base_table_class = BaseTable`
849. `django/db/models/sql/query.py:232:5` · class assignment · `django.db.models.sql.query.Query.join_class` — `join_class = Join`
850. `django/db/models/sql/query.py:246:5` · class assignment · `django.db.models.sql.query.Query.select` — `select = ()`
851. `django/db/models/sql/query.py:254:5` · class assignment · `django.db.models.sql.query.Query.order_by` — `order_by = ()`
852. `django/db/models/sql/query.py:258:5` · class assignment · `django.db.models.sql.query.Query.distinct_fields` — `distinct_fields = ()`
853. `django/db/models/sql/query.py:262:5` · class assignment · `django.db.models.sql.query.Query.select_for_update_of` — `select_for_update_of = ()`
854. `django/db/models/sql/query.py:269:5` · class assignment · `django.db.models.sql.query.Query.values_select` — `values_select = ()`
855. `django/db/models/sql/query.py:279:5` · class assignment · `django.db.models.sql.query.Query.combined_queries` — `combined_queries = ()`
856. `django/db/models/sql/query.py:286:5` · class assignment · `django.db.models.sql.query.Query.extra_tables` — `extra_tables = ()`
857. `django/db/models/sql/query.py:287:5` · class assignment · `django.db.models.sql.query.Query.extra_order_by` — `extra_order_by = ()`
858. `django/db/models/sql/where.py:36:5` · class assignment · `django.db.models.sql.where.WhereNode.default` — `default = AND`
859. `django/db/utils.py:237:5` · class assignment · `django.db.utils.ConnectionRouter.db_for_read` — `db_for_read = _router_func('db_for_read')`
860. `django/db/utils.py:238:5` · class assignment · `django.db.utils.ConnectionRouter.db_for_write` — `db_for_write = _router_func('db_for_write')`
861. `django/forms/fields.py:86:5` · class assignment · `django.forms.fields.Field.widget` — `widget = TextInput`
862. `django/forms/fields.py:87:5` · class assignment · `django.forms.fields.Field.hidden_widget` — `hidden_widget = HiddenInput`
863. `django/forms/fields.py:90:5` · class assignment · `django.forms.fields.Field.default_validators` — `default_validators = []`
864. `django/forms/fields.py:93:5` · class assignment · `django.forms.fields.Field.default_error_messages` — `default_error_messages = {'required': _('This field is required.')}`
865. `django/forms/fields.py:312:5` · class assignment · `django.forms.fields.IntegerField.widget` — `widget = NumberInput`
866. `django/forms/fields.py:313:5` · class assignment · `django.forms.fields.IntegerField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a whole number.')}`
867. `django/forms/fields.py:316:5` · class assignment · `django.forms.fields.IntegerField.re_decimal` — `re_decimal = _lazy_re_compile('\\.0*\\s*$')`
868. `django/forms/fields.py:364:5` · class assignment · `django.forms.fields.FloatField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a number.')}`
869. `django/forms/fields.py:403:5` · class assignment · `django.forms.fields.DecimalField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a number.')}`
870. `django/forms/fields.py:482:5` · class assignment · `django.forms.fields.DateField.widget` — `widget = DateInput`
871. `django/forms/fields.py:483:5` · class assignment · `django.forms.fields.DateField.input_formats` — `input_formats = formats.get_format_lazy('DATE_INPUT_FORMATS')`
872. `django/forms/fields.py:484:5` · class assignment · `django.forms.fields.DateField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a valid date.')}`
873. `django/forms/fields.py:506:5` · class assignment · `django.forms.fields.TimeField.widget` — `widget = TimeInput`
874. `django/forms/fields.py:507:5` · class assignment · `django.forms.fields.TimeField.input_formats` — `input_formats = formats.get_format_lazy('TIME_INPUT_FORMATS')`
875. `django/forms/fields.py:508:5` · class assignment · `django.forms.fields.TimeField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a valid time.')}`
876. `django/forms/fields.py:532:5` · class assignment · `django.forms.fields.DateTimeField.widget` — `widget = DateTimeInput`
877. `django/forms/fields.py:533:5` · class assignment · `django.forms.fields.DateTimeField.input_formats` — `input_formats = DateTimeFormatsIterator()`
878. `django/forms/fields.py:534:5` · class assignment · `django.forms.fields.DateTimeField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a valid date/time.')}`
879. `django/forms/fields.py:568:5` · class assignment · `django.forms.fields.DurationField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a valid duration.'), 'overflow': _('The number of days must be between {min_days} and {max_days}.')}`
880. `django/forms/fields.py:626:5` · class assignment · `django.forms.fields.EmailField.widget` — `widget = EmailInput`
881. `django/forms/fields.py:627:5` · class assignment · `django.forms.fields.EmailField.default_validators` — `default_validators = [validators.validate_email]`
882. `django/forms/fields.py:637:5` · class assignment · `django.forms.fields.FileField.widget` — `widget = ClearableFileInput`
883. `django/forms/fields.py:638:5` · class assignment · `django.forms.fields.FileField.default_error_messages` — `default_error_messages = {'invalid': _('No file was submitted. Check the encoding type on the form.'), 'missing': _('No file was submitted.'), 'empty': _('The submitted file is empty.'), 'max_length': ngettext_lazy('Ensure this filename has at most %(max)d character (it has %(length)d).', 'Ensure this filename has at most %(max)d characters (it has %(length)d).', 'max'), 'contradiction': _('Please either submit a file or check the clear checkbox, not both.')}`
884. `django/forms/fields.py:713:5` · class assignment · `django.forms.fields.ImageField.default_validators` — `default_validators = [validators.validate_image_file_extension]`
885. `django/forms/fields.py:714:5` · class assignment · `django.forms.fields.ImageField.default_error_messages` — `default_error_messages = {'invalid_image': _('Upload a valid image. The file you uploaded was either not an image or a corrupted image.')}`
886. `django/forms/fields.py:772:5` · class assignment · `django.forms.fields.URLField.widget` — `widget = URLInput`
887. `django/forms/fields.py:773:5` · class assignment · `django.forms.fields.URLField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a valid URL.')}`
888. `django/forms/fields.py:776:5` · class assignment · `django.forms.fields.URLField.default_validators` — `default_validators = [validators.URLValidator()]`
889. `django/forms/fields.py:821:5` · class assignment · `django.forms.fields.BooleanField.widget` — `widget = CheckboxInput`
890. `django/forms/fields.py:853:5` · class assignment · `django.forms.fields.NullBooleanField.widget` — `widget = NullBooleanSelect`
891. `django/forms/fields.py:876:5` · class assignment · `django.forms.fields.ChoiceField.widget` — `widget = Select`
892. `django/forms/fields.py:877:5` · class assignment · `django.forms.fields.ChoiceField.default_error_messages` — `default_error_messages = {'invalid_choice': _('Select a valid choice. %(value)s is not one of the available choices.')}`
893. `django/forms/fields.py:961:5` · class assignment · `django.forms.fields.MultipleChoiceField.hidden_widget` — `hidden_widget = MultipleHiddenInput`
894. `django/forms/fields.py:962:5` · class assignment · `django.forms.fields.MultipleChoiceField.widget` — `widget = SelectMultiple`
895. `django/forms/fields.py:963:5` · class assignment · `django.forms.fields.MultipleChoiceField.default_error_messages` — `default_error_messages = {'invalid_choice': _('Select a valid choice. %(value)s is not one of the available choices.'), 'invalid_list': _('Enter a list of values.')}`
896. `django/forms/fields.py:1085:5` · class assignment · `django.forms.fields.MultiValueField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a list of values.'), 'incomplete': _('Enter a complete value.')}`
897. `django/forms/fields.py:1254:5` · class assignment · `django.forms.fields.SplitDateTimeField.widget` — `widget = SplitDateTimeWidget`
898. `django/forms/fields.py:1255:5` · class assignment · `django.forms.fields.SplitDateTimeField.hidden_widget` — `hidden_widget = SplitHiddenDateTimeWidget`
899. `django/forms/fields.py:1256:5` · class assignment · `django.forms.fields.SplitDateTimeField.default_error_messages` — `default_error_messages = {'invalid_date': _('Enter a valid date.'), 'invalid_time': _('Enter a valid time.')}`
900. `django/forms/fields.py:1318:5` · class assignment · `django.forms.fields.SlugField.default_validators` — `default_validators = [validators.validate_slug]`
901. `django/forms/fields.py:1328:5` · class assignment · `django.forms.fields.UUIDField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a valid UUID.')}`
902. `django/forms/fields.py:1358:5` · class assignment · `django.forms.fields.JSONField.default_error_messages` — `default_error_messages = {'invalid': _('Enter a valid JSON.')}`
903. `django/forms/fields.py:1361:5` · class assignment · `django.forms.fields.JSONField.widget` — `widget = Textarea`
904. `django/forms/formsets.py:35:5` · class assignment · `django.forms.formsets.ManagementForm.TOTAL_FORMS` — `TOTAL_FORMS = IntegerField(widget=HiddenInput)`
905. `django/forms/formsets.py:36:5` · class assignment · `django.forms.formsets.ManagementForm.INITIAL_FORMS` — `INITIAL_FORMS = IntegerField(widget=HiddenInput)`
906. `django/forms/formsets.py:40:5` · class assignment · `django.forms.formsets.ManagementForm.MIN_NUM_FORMS` — `MIN_NUM_FORMS = IntegerField(required=False, widget=HiddenInput)`
907. `django/forms/formsets.py:41:5` · class assignment · `django.forms.formsets.ManagementForm.MAX_NUM_FORMS` — `MAX_NUM_FORMS = IntegerField(required=False, widget=HiddenInput)`
908. `django/forms/formsets.py:57:5` · class assignment · `django.forms.formsets.BaseFormSet.deletion_widget` — `deletion_widget = CheckboxInput`
909. `django/forms/formsets.py:58:5` · class assignment · `django.forms.formsets.BaseFormSet.ordering_widget` — `ordering_widget = NumberInput`
910. `django/forms/formsets.py:59:5` · class assignment · `django.forms.formsets.BaseFormSet.default_error_messages` — `default_error_messages = {'missing_management_form': _('ManagementForm data is missing or has been tampered with. Missing fields: %(field_names)s. You may need to file a bug report if the issue persists.'), 'too_many_forms': ngettext_lazy('Please submit at most %(num)d form.', 'Please submit at most %(num)d forms.', 'num'), 'too_few_forms': ngettext_lazy('Please submit at least %(num)d form.', 'Please submit at least %(num)d forms.', 'num')}`
911. `django/forms/models.py:1357:5` · class assignment · `django.forms.models.InlineForeignKeyField.widget` — `widget = HiddenInput`
912. `django/forms/models.py:1358:5` · class assignment · `django.forms.models.InlineForeignKeyField.default_error_messages` — `default_error_messages = {'invalid_choice': _('The inline value did not match the parent instance.')}`
913. `django/forms/models.py:1448:5` · class assignment · `django.forms.models.ModelChoiceField.default_error_messages` — `default_error_messages = {'invalid_choice': _('Select a valid choice. That choice is not one of the available choices.')}`
914. `django/forms/models.py:1453:5` · class assignment · `django.forms.models.ModelChoiceField.iterator` — `iterator = ModelChoiceIterator`
915. `django/forms/models.py:1587:5` · class assignment · `django.forms.models.ModelMultipleChoiceField.widget` — `widget = SelectMultiple`
916. `django/forms/models.py:1588:5` · class assignment · `django.forms.models.ModelMultipleChoiceField.hidden_widget` — `hidden_widget = MultipleHiddenInput`
917. `django/forms/models.py:1589:5` · class assignment · `django.forms.models.ModelMultipleChoiceField.default_error_messages` — `default_error_messages = {'invalid_list': _('Enter a list of values.'), 'invalid_choice': _('Select a valid choice. %(value)s is not one of the available choices.'), 'invalid_pk_value': _('“%(pk)s” is not a valid value.')}`
918. `django/forms/renderers.py:56:5` · class assignment · `django.forms.renderers.DjangoTemplates.backend` — `backend = DjangoTemplates`
919. `django/forms/widgets.py:527:5` · class assignment · `django.forms.widgets.ClearableFileInput.clear_checkbox_label` — `clear_checkbox_label = _('Clear')`
920. `django/forms/widgets.py:528:5` · class assignment · `django.forms.widgets.ClearableFileInput.initial_text` — `initial_text = _('Currently')`
921. `django/forms/widgets.py:529:5` · class assignment · `django.forms.widgets.ClearableFileInput.input_text` — `input_text = _('Change')`
922. `django/forms/widgets.py:689:5` · class assignment · `django.forms.widgets.ChoiceWidget.checked_attribute` — `checked_attribute = {'checked': True}`
923. `django/forms/widgets.py:826:5` · class assignment · `django.forms.widgets.Select.checked_attribute` — `checked_attribute = {'selected': True}`
924. `django/forms/widgets.py:1121:5` · class assignment · `django.forms.widgets.SelectDateWidget.none_value` — `none_value = ('', '---')`
925. `django/forms/widgets.py:1127:5` · class assignment · `django.forms.widgets.SelectDateWidget.select_widget` — `select_widget = Select`
926. `django/forms/widgets.py:1128:5` · class assignment · `django.forms.widgets.SelectDateWidget.date_re` — `date_re = _lazy_re_compile('(\\d{4}|0)-(\\d\\d?)-(\\d\\d?)$')`
927. `django/http/multipartparser.py:56:5` · class assignment · `django.http.multipartparser.MultiPartParser.boundary_re` — `boundary_re = _lazy_re_compile('[ -~]{0,200}[!-~]')`
928. `django/http/multipartparser.py:407:5` · class assignment · `django.http.multipartparser.MultiPartParser.IE_sanitize` — `IE_sanitize = sanitize_file_name`
929. `django/http/request.py:59:5` · class assignment · `django.http.request.HttpRequest._upload_handlers` — `_upload_handlers = []`
930. `django/http/response.py:634:5` · class assignment · `django.http.response.HttpResponseRedirectBase.allowed_schemes` — `allowed_schemes = ['http', 'https', 'ftp']`
931. `django/middleware/common.py:32:5` · class assignment · `django.middleware.common.CommonMiddleware.response_redirect_class` — `response_redirect_class = HttpResponsePermanentRedirect`
932. `django/middleware/locale.py:17:5` · class assignment · `django.middleware.locale.LocaleMiddleware.response_redirect_class` — `response_redirect_class = HttpResponseRedirect`
933. `django/template/base.py:962:5` · class assignment · `django.template.base.Node.child_nodelists` — `child_nodelists = ('nodelist',)`
934. `django/template/base.py:1029:5` · class assignment · `django.template.base.TextNode.child_nodelists` — `child_nodelists = ()`
935. `django/template/base.py:1067:5` · class assignment · `django.template.base.VariableNode.child_nodelists` — `child_nodelists = ()`
936. `django/template/defaulttags.py:64:5` · class assignment · `django.template.defaulttags.CommentNode.child_nodelists` — `child_nodelists = ()`
937. `django/template/defaulttags.py:71:5` · class assignment · `django.template.defaulttags.CsrfTokenNode.child_nodelists` — `child_nodelists = ()`
938. `django/template/defaulttags.py:164:5` · class assignment · `django.template.defaulttags.ForNode.child_nodelists` — `child_nodelists = ('nodelist_loop', 'nodelist_empty')`
939. `django/template/defaulttags.py:254:5` · class assignment · `django.template.defaulttags.IfChangedNode.child_nodelists` — `child_nodelists = ('nodelist_true', 'nodelist_false')`
940. `django/template/defaulttags.py:385:5` · class assignment · `django.template.defaulttags.LoadNode.child_nodelists` — `child_nodelists = ()`
941. `django/template/defaulttags.py:427:5` · class assignment · `django.template.defaulttags.TemplateTagNode.mapping` — `mapping = {'openblock': BLOCK_TAG_START, 'closeblock': BLOCK_TAG_END, 'openvariable': VARIABLE_TAG_START, 'closevariable': VARIABLE_TAG_END, 'openbrace': SINGLE_BRACE_START, 'closebrace': SINGLE_BRACE_END, 'opencomment': COMMENT_TAG_START, 'closecomment': COMMENT_TAG_END}`
942. `django/template/defaulttags.py:446:5` · class assignment · `django.template.defaulttags.URLNode.child_nodelists` — `child_nodelists = ()`
943. `django/template/defaulttags.py:890:5` · class assignment · `django.template.defaulttags.TemplateIfParser.error_class` — `error_class = TemplateSyntaxError`
944. `django/template/engine.py:14:5` · class assignment · `django.template.engine.Engine.default_builtins` — `default_builtins = ['django.template.defaulttags', 'django.template.defaultfilters', 'django.template.loader_tags']`
945. `django/template/library.py:316:5` · class assignment · `django.template.library.SimpleNode.child_nodelists` — `child_nodelists = ()`
946. `django/template/response.py:11:5` · class assignment · `django.template.response.SimpleTemplateResponse.rendering_attrs` — `rendering_attrs = ['template_name', 'context_data', '_post_render_callbacks']`
947. `django/templatetags/i18n.py:73:5` · class assignment · `django.templatetags.i18n.TranslateNode.child_nodelists` — `child_nodelists = ()`
948. `django/templatetags/static.py:96:5` · class assignment · `django.templatetags.static.StaticNode.child_nodelists` — `child_nodelists = ()`
949. `django/test/runner.py:356:5` · class assignment · `django.test.runner.RemoteTestRunner.resultclass` — `resultclass = RemoteTestResult`
950. `django/test/runner.py:480:5` · class assignment · `django.test.runner.ParallelTestSuite.init_worker` — `init_worker = _init_worker`
951. `django/test/runner.py:481:5` · class assignment · `django.test.runner.ParallelTestSuite.process_setup` — `process_setup = _process_setup_stub`
952. `django/test/runner.py:482:5` · class assignment · `django.test.runner.ParallelTestSuite.process_setup_args` — `process_setup_args = ()`
953. `django/test/runner.py:483:5` · class assignment · `django.test.runner.ParallelTestSuite.run_subsuite` — `run_subsuite = _run_subsuite`
954. `django/test/runner.py:484:5` · class assignment · `django.test.runner.ParallelTestSuite.runner_class` — `runner_class = RemoteTestRunner`
955. `django/test/runner.py:654:5` · class assignment · `django.test.runner.DiscoverRunner.test_suite` — `test_suite = unittest.TestSuite`
956. `django/test/runner.py:655:5` · class assignment · `django.test.runner.DiscoverRunner.parallel_test_suite` — `parallel_test_suite = ParallelTestSuite`
957. `django/test/runner.py:656:5` · class assignment · `django.test.runner.DiscoverRunner.test_runner` — `test_runner = unittest.TextTestRunner`
958. `django/test/runner.py:657:5` · class assignment · `django.test.runner.DiscoverRunner.test_loader` — `test_loader = unittest.defaultTestLoader`
959. `django/test/runner.py:658:5` · class assignment · `django.test.runner.DiscoverRunner.reorder_by` — `reorder_by = (TestCase, SimpleTestCase)`
960. `django/test/selenium.py:16:5` · class assignment · `django.test.selenium.SeleniumTestCaseBase.browsers` — `browsers = []`
961. `django/test/testcases.py:207:5` · class assignment · `django.test.testcases.SimpleTestCase.client_class` — `client_class = Client`
962. `django/test/testcases.py:208:5` · class assignment · `django.test.testcases.SimpleTestCase.async_client_class` — `async_client_class = AsyncClient`
963. `django/test/testcases.py:220:5` · class assignment · `django.test.testcases.SimpleTestCase._disallowed_connection_methods` — `_disallowed_connection_methods = [('connect', 'connections'), ('temporary_connection', 'connections'), ('cursor', 'queries'), ('chunked_cursor', 'queries')]`
964. `django/test/testcases.py:1732:5` · class assignment · `django.test.testcases.LiveServerThread.server_class` — `server_class = ThreadedWSGIServer`
965. `django/test/testcases.py:1801:5` · class assignment · `django.test.testcases.LiveServerTestCase.server_thread_class` — `server_thread_class = LiveServerThread`
966. `django/test/testcases.py:1802:5` · class assignment · `django.test.testcases.LiveServerTestCase.static_handler` — `static_handler = _StaticFilesHandler`
967. `django/urls/resolvers.py:193:5` · class assignment · `django.urls.resolvers.RegexPattern.regex` — `regex = LocaleRegexDescriptor()`
968. `django/urls/resolvers.py:315:5` · class assignment · `django.urls.resolvers.RoutePattern.regex` — `regex = LocaleRegexRouteDescriptor()`
969. `django/utils/connection.py:36:5` · class assignment · `django.utils.connection.BaseConnectionHandler.exception_class` — `exception_class = ConnectionDoesNotExist`
970. `django/utils/datastructures.py:248:5` · class assignment · `django.utils.datastructures.ImmutableList.append` — `append = complain`
971. `django/utils/datastructures.py:249:5` · class assignment · `django.utils.datastructures.ImmutableList.extend` — `extend = complain`
972. `django/utils/datastructures.py:250:5` · class assignment · `django.utils.datastructures.ImmutableList.insert` — `insert = complain`
973. `django/utils/datastructures.py:251:5` · class assignment · `django.utils.datastructures.ImmutableList.pop` — `pop = complain`
974. `django/utils/datastructures.py:252:5` · class assignment · `django.utils.datastructures.ImmutableList.remove` — `remove = complain`
975. `django/utils/datastructures.py:253:5` · class assignment · `django.utils.datastructures.ImmutableList.sort` — `sort = complain`
976. `django/utils/datastructures.py:254:5` · class assignment · `django.utils.datastructures.ImmutableList.reverse` — `reverse = complain`
977. `django/utils/deprecation.py:53:5` · class assignment · `django.utils.deprecation.RenameMethodsBase.renamed_methods` — `renamed_methods = ()`
978. `django/utils/html.py:300:5` · class assignment · `django.utils.html.Urlizer.wrapping_punctuation` — `wrapping_punctuation = [('(', ')'), ('[', ']')]`
979. `django/utils/html.py:302:5` · class assignment · `django.utils.html.Urlizer.simple_url_re` — `simple_url_re = _lazy_re_compile('^https?://\\[?\\w', re.IGNORECASE)`
980. `django/utils/html.py:303:5` · class assignment · `django.utils.html.Urlizer.simple_url_2_re` — `simple_url_2_re = _lazy_re_compile('^www\\.|^(?!http)\\w[^@]+\\.(com|edu|gov|int|mil|net|org)($|/.*)$', re.IGNORECASE)`
981. `django/utils/html.py:306:5` · class assignment · `django.utils.html.Urlizer.word_split_re` — `word_split_re = _lazy_re_compile('([\\s<>"\']+)')`
982. `django/views/debug.py:115:5` · class assignment · `django.views.debug.SafeExceptionReporterFilter.hidden_settings` — `hidden_settings = _lazy_re_compile('API|AUTH|TOKEN|KEY|SECRET|PASS|SIGNATURE|HTTP_COOKIE', flags=re.I)`
983. `django/views/generic/base.py:43:5` · class assignment · `django.views.generic.base.View.http_method_names` — `http_method_names = ['get', 'post', 'put', 'patch', 'delete', 'head', 'options', 'trace']`
984. `django/views/generic/base.py:189:5` · class assignment · `django.views.generic.base.TemplateResponseMixin.response_class` — `response_class = TemplateResponse`
985. `django/views/generic/edit.py:16:5` · class assignment · `django.views.generic.edit.FormMixin.initial` — `initial = {}`
986. `django/views/generic/edit.py:248:5` · class assignment · `django.views.generic.edit.BaseDeleteView.form_class` — `form_class = Form`
987. `django/views/generic/list.py:18:5` · class assignment · `django.views.generic.list.MultipleObjectMixin.paginator_class` — `paginator_class = Paginator`
988. `django/__init__.py:8:1` · function · `django.setup`
989. `django/apps/config.py:16:5` · method · `django.apps.config.AppConfig.__init__`
990. `django/apps/config.py:71:5` · method · `django.apps.config.AppConfig._path_from_module`
991. `django/apps/config.py:100:5` · classmethod · `django.apps.config.AppConfig.create`
992. `django/apps/config.py:224:5` · method · `django.apps.config.AppConfig.get_model`
993. `django/apps/config.py:241:5` · method · `django.apps.config.AppConfig.get_models`
994. `django/apps/config.py:262:5` · method · `django.apps.config.AppConfig.import_models`
995. `django/apps/config.py:271:5` · method · `django.apps.config.AppConfig.ready`
996. `django/apps/registry.py:129:5` · method · `django.apps.registry.Apps.check_apps_ready`
997. `django/apps/registry.py:140:5` · method · `django.apps.registry.Apps.check_models_ready`
998. `django/apps/registry.py:370:5` · method · `django.apps.registry.Apps.clear_cache`
999. `django/apps/registry.py:427:5` · method · `django.apps.registry.Apps.do_pending_operations`
1000. `django/apps/registry.py:150:5` · method · `django.apps.registry.Apps.get_app_config`
1001. `django/apps/registry.py:145:5` · method · `django.apps.registry.Apps.get_app_configs`
1002. `django/apps/registry.py:251:5` · method · `django.apps.registry.Apps.get_containing_app_config`
1003. `django/apps/registry.py:188:5` · method · `django.apps.registry.Apps.get_model`
1004. `django/apps/registry.py:270:5` · method · `django.apps.registry.Apps.get_registered_model`
1005. `django/apps/registry.py:242:5` · method · `django.apps.registry.Apps.is_installed`
1006. `django/apps/registry.py:61:5` · method · `django.apps.registry.Apps.populate`
1007. `django/apps/registry.py:215:5` · method · `django.apps.registry.Apps.register_model`
1008. `django/apps/registry.py:306:5` · method · `django.apps.registry.Apps.set_available_apps`
1009. `django/apps/registry.py:339:5` · method · `django.apps.registry.Apps.set_installed_apps`
1010. `django/apps/registry.py:334:5` · method · `django.apps.registry.Apps.unset_available_apps`
1011. `django/apps/registry.py:364:5` · method · `django.apps.registry.Apps.unset_installed_apps`
1012. `django/conf/__init__.py:127:5` · staticmethod · `django.conf.LazySettings._add_script_prefix`
1013. `django/conf/__init__.py:52:5` · method · `django.conf.LazySettings._setup`
1014. `django/conf/__init__.py:146:5` · method · `django.conf.LazySettings._show_deprecation_warning`
1015. `django/conf/__init__.py:157:5` · method · `django.conf.Settings.__init__`
1016. `django/conf/__init__.py:41:5` · method · `django.conf.SettingsReference.__init__`
1017. `django/conf/__init__.py:224:5` · method · `django.conf.UserSettingsHolder.__init__`
1018. `django/conf/__init__.py:258:5` · method · `django.conf.UserSettingsHolder.is_overridden`
1019. `django/conf/global_settings.py:9:1` · function · `django.conf.global_settings.gettext_noop`
1020. `django/contrib/admin/__init__.py:51:1` · function · `django.contrib.admin.autodiscover`
1021. `django/contrib/admin/apps.py:25:5` · method · `django.contrib.admin.apps.AdminConfig.ready`
1022. `django/contrib/admin/apps.py:15:5` · method · `django.contrib.admin.apps.SimpleAdminConfig.ready`
1023. `django/contrib/admin/checks.py:30:1` · function · `django.contrib.admin.checks._contains_subclass`
1024. `django/contrib/admin/checks.py:19:1` · function · `django.contrib.admin.checks._issubclass`
1025. `django/contrib/admin/checks.py:195:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_autocomplete_fields`
1026. `django/contrib/admin/checks.py:218:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_autocomplete_fields_item`
1027. `django/contrib/admin/checks.py:463:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_exclude`
1028. `django/contrib/admin/checks.py:416:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_field_spec`
1029. `django/contrib/admin/checks.py:433:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_field_spec_item`
1030. `django/contrib/admin/checks.py:317:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_fields`
1031. `django/contrib/admin/checks.py:351:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_fieldsets`
1032. `django/contrib/admin/checks.py:372:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_fieldsets_item`
1033. `django/contrib/admin/checks.py:508:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_filter_horizontal`
1034. `django/contrib/admin/checks.py:524:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_filter_item`
1035. `django/contrib/admin/checks.py:492:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_filter_vertical`
1036. `django/contrib/admin/checks.py:483:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_form`
1037. `django/contrib/admin/checks.py:623:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_prepopulated_fields`
1038. `django/contrib/admin/checks.py:552:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_radio_fields`
1039. `django/contrib/admin/checks.py:569:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_radio_fields_key`
1040. `django/contrib/admin/checks.py:593:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_radio_fields_value`
1041. `django/contrib/admin/checks.py:269:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_raw_id_fields`
1042. `django/contrib/admin/checks.py:287:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_raw_id_fields_item`
1043. `django/contrib/admin/checks.py:610:5` · method · `django.contrib.admin.checks.BaseModelAdminChecks._check_view_on_site_url`
1044. `django/contrib/admin/filters.py:78:5` · method · `django.contrib.admin.filters.FacetsMixin.get_facet_counts`
1045. `django/contrib/admin/filters.py:83:5` · method · `django.contrib.admin.filters.FacetsMixin.get_facet_queryset`
1046. `django/contrib/admin/filters.py:176:5` · method · `django.contrib.admin.filters.FieldListFilter.__init__`
1047. `django/contrib/admin/filters.py:214:5` · classmethod · `django.contrib.admin.filters.FieldListFilter.create`
1048. `django/contrib/admin/filters.py:191:5` · method · `django.contrib.admin.filters.FieldListFilter.queryset`
1049. `django/contrib/admin/filters.py:201:5` · classmethod · `django.contrib.admin.filters.FieldListFilter.register`
1050. `django/contrib/admin/filters.py:30:5` · method · `django.contrib.admin.filters.ListFilter.__init__`
1051. `django/contrib/admin/filters.py:49:5` · method · `django.contrib.admin.filters.ListFilter.choices`
1052. `django/contrib/admin/filters.py:67:5` · method · `django.contrib.admin.filters.ListFilter.expected_parameters`
1053. `django/contrib/admin/filters.py:41:5` · method · `django.contrib.admin.filters.ListFilter.has_output`
1054. `django/contrib/admin/filters.py:59:5` · method · `django.contrib.admin.filters.ListFilter.queryset`
1055. `django/contrib/admin/filters.py:223:5` · method · `django.contrib.admin.filters.RelatedFieldListFilter.__init__`
1056. `django/contrib/admin/filters.py:288:5` · method · `django.contrib.admin.filters.RelatedFieldListFilter.choices`
1057. `django/contrib/admin/filters.py:258:5` · method · `django.contrib.admin.filters.RelatedFieldListFilter.field_admin_ordering`
1058. `django/contrib/admin/filters.py:271:5` · method · `django.contrib.admin.filters.RelatedFieldListFilter.field_choices`
1059. `django/contrib/admin/filters.py:275:5` · method · `django.contrib.admin.filters.RelatedFieldListFilter.get_facet_counts`
1060. `django/contrib/admin/filters.py:96:5` · method · `django.contrib.admin.filters.SimpleListFilter.__init__`
1061. `django/contrib/admin/filters.py:148:5` · method · `django.contrib.admin.filters.SimpleListFilter.choices`
1062. `django/contrib/admin/filters.py:134:5` · method · `django.contrib.admin.filters.SimpleListFilter.get_facet_counts`
1063. `django/contrib/admin/filters.py:122:5` · method · `django.contrib.admin.filters.SimpleListFilter.lookups`
1064. `django/contrib/admin/filters.py:114:5` · method · `django.contrib.admin.filters.SimpleListFilter.value`
1065. `django/contrib/admin/forms.py:20:5` · method · `django.contrib.admin.forms.AdminAuthenticationForm.confirm_login_allowed`
1066. `django/contrib/admin/helpers.py:560:5` · method · `django.contrib.admin.helpers.AdminErrorList.__init__`
1067. `django/contrib/admin/helpers.py:171:5` · method · `django.contrib.admin.helpers.AdminField.__init__`
1068. `django/contrib/admin/helpers.py:196:5` · method · `django.contrib.admin.helpers.AdminField.errors`
1069. `django/contrib/admin/helpers.py:177:5` · method · `django.contrib.admin.helpers.AdminField.label_tag`
1070. `django/contrib/admin/helpers.py:41:5` · method · `django.contrib.admin.helpers.AdminForm.__init__`
1071. `django/contrib/admin/helpers.py:201:5` · method · `django.contrib.admin.helpers.AdminReadonlyField.__init__`
1072. `django/contrib/admin/helpers.py:266:5` · method · `django.contrib.admin.helpers.AdminReadonlyField.contents`
1073. `django/contrib/admin/helpers.py:251:5` · method · `django.contrib.admin.helpers.AdminReadonlyField.get_admin_url`
1074. `django/contrib/admin/helpers.py:239:5` · method · `django.contrib.admin.helpers.AdminReadonlyField.label_tag`
1075. `django/contrib/admin/helpers.py:136:5` · method · `django.contrib.admin.helpers.Fieldline.__init__`
1076. `django/contrib/admin/helpers.py:160:5` · method · `django.contrib.admin.helpers.Fieldline.errors`
1077. `django/contrib/admin/helpers.py:476:5` · method · `django.contrib.admin.helpers.InlineAdminForm.__init__`
1078. `django/contrib/admin/helpers.py:537:5` · method · `django.contrib.admin.helpers.InlineAdminForm.deletion_field`
1079. `django/contrib/admin/helpers.py:530:5` · method · `django.contrib.admin.helpers.InlineAdminForm.fk_field`
1080. `django/contrib/admin/helpers.py:507:5` · method · `django.contrib.admin.helpers.InlineAdminForm.needs_explicit_pk_field`
1081. `django/contrib/admin/helpers.py:527:5` · method · `django.contrib.admin.helpers.InlineAdminForm.pk_field`
1082. `django/contrib/admin/helpers.py:312:5` · method · `django.contrib.admin.helpers.InlineAdminFormSet.__init__`
1083. `django/contrib/admin/helpers.py:384:5` · method · `django.contrib.admin.helpers.InlineAdminFormSet.fields`
1084. `django/contrib/admin/helpers.py:426:5` · method · `django.contrib.admin.helpers.InlineAdminFormSet.inline_formset_data`
1085. `django/contrib/admin/helpers.py:452:5` · method · `django.contrib.admin.helpers.InlineAdminFormSet.non_form_errors`
1086. `django/contrib/admin/models.py:235:5` · method · `django.contrib.admin.models.LogEntry.get_admin_url`
1087. `django/contrib/admin/models.py:167:5` · method · `django.contrib.admin.models.LogEntry.get_change_message`
1088. `django/contrib/admin/models.py:231:5` · method · `django.contrib.admin.models.LogEntry.get_edited_object`
1089. `django/contrib/admin/models.py:158:5` · method · `django.contrib.admin.models.LogEntry.is_addition`
1090. `django/contrib/admin/models.py:161:5` · method · `django.contrib.admin.models.LogEntry.is_change`
1091. `django/contrib/admin/models.py:164:5` · method · `django.contrib.admin.models.LogEntry.is_deletion`
1092. `django/contrib/admin/models.py:29:5` · method · `django.contrib.admin.models.LogEntryManager.log_action`
1093. `django/contrib/admin/options.py:90:1` · function · `django.contrib.admin.options.get_content_type_for_model`
1094. `django/contrib/admin/options.py:98:1` · function · `django.contrib.admin.options.get_ul_class`
1095. `django/contrib/admin/options.py:154:5` · method · `django.contrib.admin.options.BaseModelAdmin.__init__`
1096. `django/contrib/admin/options.py:377:5` · method · `django.contrib.admin.options.BaseModelAdmin.get_empty_value_display`
1097. `django/contrib/admin/options.py:253:5` · method · `django.contrib.admin.options.BaseModelAdmin.get_field_queryset`
1098. `django/contrib/admin/options.py:392:5` · method · `django.contrib.admin.options.BaseModelAdmin.get_fields`
1099. `django/contrib/admin/options.py:402:5` · method · `django.contrib.admin.options.BaseModelAdmin.get_fieldsets`
1100. `django/contrib/admin/options.py:432:5` · method · `django.contrib.admin.options.BaseModelAdmin.get_queryset`
1101. `django/contrib/admin/options.py:444:5` · method · `django.contrib.admin.options.BaseModelAdmin.get_sortable_by`
1102. `django/contrib/admin/options.py:360:5` · method · `django.contrib.admin.options.BaseModelAdmin.get_view_on_site_url`
1103. `django/contrib/admin/options.py:569:5` · method · `django.contrib.admin.options.BaseModelAdmin.has_add_permission`
1104. `django/contrib/admin/options.py:578:5` · method · `django.contrib.admin.options.BaseModelAdmin.has_change_permission`
1105. `django/contrib/admin/options.py:593:5` · method · `django.contrib.admin.options.BaseModelAdmin.has_delete_permission`
1106. `django/contrib/admin/options.py:631:5` · method · `django.contrib.admin.options.BaseModelAdmin.has_module_permission`
1107. `django/contrib/admin/options.py:626:5` · method · `django.contrib.admin.options.BaseModelAdmin.has_view_or_change_permission`
1108. `django/contrib/admin/options.py:608:5` · method · `django.contrib.admin.options.BaseModelAdmin.has_view_permission`
1109. `django/contrib/admin/options.py:454:5` · method · `django.contrib.admin.options.BaseModelAdmin.lookup_allowed`
1110. `django/contrib/admin/options.py:523:5` · method · `django.contrib.admin.options.BaseModelAdmin.to_field_allowed`
1111. `django/contrib/admin/options.py:683:5` · method · `django.contrib.admin.options.ModelAdmin.__init__`
1112. `django/contrib/admin/options.py:698:5` · method · `django.contrib.admin.options.ModelAdmin.get_inline_instances`
1113. `django/contrib/admin/options.py:715:5` · method · `django.contrib.admin.options.ModelAdmin.get_urls`
1114. `django/contrib/admin/sites.py:65:5` · method · `django.contrib.admin.sites.AdminSite.__init__`
1115. `django/contrib/admin/sites.py:469:5` · method · `django.contrib.admin.sites.AdminSite._build_app_dict`
1116. `django/contrib/admin/sites.py:174:5` · method · `django.contrib.admin.sites.AdminSite.add_action`
1117. `django/contrib/admin/sites.py:209:5` · method · `django.contrib.admin.sites.AdminSite.admin_view`
1118. `django/contrib/admin/sites.py:578:5` · method · `django.contrib.admin.sites.AdminSite.app_index`
1119. `django/contrib/admin/sites.py:451:5` · method · `django.contrib.admin.sites.AdminSite.autocomplete_view`
1120. `django/contrib/admin/sites.py:75:5` · method · `django.contrib.admin.sites.AdminSite.check`
1121. `django/contrib/admin/sites.py:182:5` · method · `django.contrib.admin.sites.AdminSite.disable_action`
1122. `django/contrib/admin/sites.py:326:5` · method · `django.contrib.admin.sites.AdminSite.each_context`
1123. `django/contrib/admin/sites.py:188:5` · method · `django.contrib.admin.sites.AdminSite.get_action`
1124. `django/contrib/admin/sites.py:541:5` · method · `django.contrib.admin.sites.AdminSite.get_app_list`
1125. `django/contrib/admin/sites.py:602:5` · method · `django.contrib.admin.sites.AdminSite.get_log_entries`
1126. `django/contrib/admin/sites.py:168:5` · method · `django.contrib.admin.sites.AdminSite.get_model_admin`
1127. `django/contrib/admin/sites.py:256:5` · method · `django.contrib.admin.sites.AdminSite.get_urls`
1128. `django/contrib/admin/sites.py:202:5` · method · `django.contrib.admin.sites.AdminSite.has_permission`
1129. `django/contrib/admin/sites.py:381:5` · method · `django.contrib.admin.sites.AdminSite.i18n_javascript`
1130. `django/contrib/admin/sites.py:557:5` · method · `django.contrib.admin.sites.AdminSite.index`
1131. `django/contrib/admin/sites.py:390:5` · method · `django.contrib.admin.sites.AdminSite.logout`
1132. `django/contrib/admin/sites.py:349:5` · method · `django.contrib.admin.sites.AdminSite.password_change`
1133. `django/contrib/admin/sites.py:367:5` · method · `django.contrib.admin.sites.AdminSite.password_change_done`
1134. `django/contrib/admin/sites.py:149:5` · method · `django.contrib.admin.sites.AdminSite.unregister`
1135. `django/contrib/admin/templatetags/admin_list.py:181:1` · function · `django.contrib.admin.templatetags.admin_list._boolean_icon`
1136. `django/contrib/admin/templatetags/admin_list.py:188:1` · function · `django.contrib.admin.templatetags.admin_list._coerce_field_name`
1137. `django/contrib/admin/templatetags/admin_list.py:520:1` · function · `django.contrib.admin.templatetags.admin_list.admin_actions`
1138. `django/contrib/admin/templatetags/admin_list.py:369:1` · function · `django.contrib.admin.templatetags.admin_list.date_hierarchy`
1139. `django/contrib/admin/templatetags/admin_list.py:200:1` · function · `django.contrib.admin.templatetags.admin_list.items_for_result`
1140. `django/contrib/admin/templatetags/admin_list.py:55:1` · function · `django.contrib.admin.templatetags.admin_list.pagination`
1141. `django/contrib/admin/templatetags/admin_list.py:85:1` · function · `django.contrib.admin.templatetags.admin_list.result_headers`
1142. `django/contrib/admin/templatetags/admin_list.py:333:1` · function · `django.contrib.admin.templatetags.admin_list.result_hidden_fields`
1143. `django/contrib/admin/templatetags/admin_list.py:340:1` · function · `django.contrib.admin.templatetags.admin_list.result_list`
1144. `django/contrib/admin/templatetags/admin_list.py:324:1` · function · `django.contrib.admin.templatetags.admin_list.results`
1145. `django/contrib/admin/templatetags/admin_list.py:484:1` · function · `django.contrib.admin.templatetags.admin_list.search_form`
1146. `django/contrib/admin/templatetags/admin_modify.py:11:1` · function · `django.contrib.admin.templatetags.admin_modify.prepopulated_fields_js`
1147. `django/contrib/admin/templatetags/admin_modify.py:61:1` · function · `django.contrib.admin.templatetags.admin_modify.submit_row`
1148. `django/contrib/admin/templatetags/base.py:13:5` · method · `django.contrib.admin.templatetags.base.InclusionAdminNode.__init__`
1149. `django/contrib/admin/templatetags/base.py:34:5` · method · `django.contrib.admin.templatetags.base.InclusionAdminNode.render`
1150. `django/contrib/admin/templatetags/log.py:7:5` · method · `django.contrib.admin.templatetags.log.AdminLogNode.__init__`
1151. `django/contrib/admin/templatetags/log.py:15:5` · method · `django.contrib.admin.templatetags.log.AdminLogNode.render`
1152. `django/contrib/admin/tests.py:187:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase._assertOptionsValues`
1153. `django/contrib/admin/tests.py:135:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.admin_login`
1154. `django/contrib/admin/tests.py:174:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.assertCountSeleniumElements`
1155. `django/contrib/admin/tests.py:207:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.assertSelectOptions`
1156. `django/contrib/admin/tests.py:214:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.assertSelectedOptions`
1157. `django/contrib/admin/tests.py:163:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.deselect_option`
1158. `django/contrib/admin/tests.py:221:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.is_disabled`
1159. `django/contrib/admin/tests.py:152:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.select_option`
1160. `django/contrib/admin/tests.py:52:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.wait_for`
1161. `django/contrib/admin/tests.py:42:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.wait_for_and_switch_to_popup`
1162. `django/contrib/admin/tests.py:63:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.wait_for_text`
1163. `django/contrib/admin/tests.py:75:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.wait_for_value`
1164. `django/contrib/admin/tests.py:111:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.wait_page_ready`
1165. `django/contrib/admin/tests.py:31:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.wait_until`
1166. `django/contrib/admin/tests.py:100:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.wait_until_invisible`
1167. `django/contrib/admin/tests.py:89:5` · method · `django.contrib.admin.tests.AdminSeleniumTestCase.wait_until_visible`
1168. `django/contrib/admin/tests.py:16:5` · method · `django.contrib.admin.tests.CSPMiddleware.process_response`
1169. `django/contrib/admin/utils.py:322:1` · function · `django.contrib.admin.utils._get_non_gfk_field`
1170. `django/contrib/admin/utils.py:80:1` · function · `django.contrib.admin.utils.build_q_object_from_lookup_parameters`
1171. `django/contrib/admin/utils.py:429:1` · function · `django.contrib.admin.utils.display_for_field`
1172. `django/contrib/admin/utils.py:468:1` · function · `django.contrib.admin.utils.display_for_value`
1173. `django/contrib/admin/utils.py:102:1` · function · `django.contrib.admin.utils.flatten`
1174. `django/contrib/admin/utils.py:115:1` · function · `django.contrib.admin.utils.flatten_fieldsets`
1175. `django/contrib/admin/utils.py:123:1` · function · `django.contrib.admin.utils.get_deleted_objects`
1176. `django/contrib/admin/utils.py:60:1` · function · `django.contrib.admin.utils.get_last_value_from_parameters`
1177. `django/contrib/admin/utils.py:417:1` · function · `django.contrib.admin.utils.help_text_for_field`
1178. `django/contrib/admin/utils.py:351:1` · function · `django.contrib.admin.utils.label_for_field`
1179. `django/contrib/admin/utils.py:287:1` · function · `django.contrib.admin.utils.lookup_field`
1180. `django/contrib/admin/utils.py:34:1` · function · `django.contrib.admin.utils.lookup_spawns_duplicates`
1181. `django/contrib/admin/utils.py:250:1` · function · `django.contrib.admin.utils.model_format_dict`
1182. `django/contrib/admin/utils.py:269:1` · function · `django.contrib.admin.utils.model_ngettext`
1183. `django/contrib/admin/utils.py:65:1` · function · `django.contrib.admin.utils.prepare_lookup_value`
1184. `django/contrib/admin/utils.py:87:1` · function · `django.contrib.admin.utils.quote`
1185. `django/contrib/admin/utils.py:97:1` · function · `django.contrib.admin.utils.unquote`
1186. `django/contrib/admin/utils.py:217:5` · method · `django.contrib.admin.utils.NestedObjects._nested`
1187. `django/contrib/admin/utils.py:190:5` · method · `django.contrib.admin.utils.NestedObjects.add_edge`
1188. `django/contrib/admin/utils.py:232:5` · method · `django.contrib.admin.utils.NestedObjects.nested`
1189. `django/contrib/admin/utils.py:211:5` · method · `django.contrib.admin.utils.NestedObjects.related_objects`
1190. `django/contrib/admin/views/autocomplete.py:56:5` · method · `django.contrib.admin.views.autocomplete.AutocompleteJsonView.get_queryset`
1191. `django/contrib/admin/views/autocomplete.py:121:5` · method · `django.contrib.admin.views.autocomplete.AutocompleteJsonView.has_perm`
1192. `django/contrib/admin/views/autocomplete.py:67:5` · method · `django.contrib.admin.views.autocomplete.AutocompleteJsonView.process_request`
1193. `django/contrib/admin/views/autocomplete.py:45:5` · method · `django.contrib.admin.views.autocomplete.AutocompleteJsonView.serialize_result`
1194. `django/contrib/admin/views/main.py:71:5` · method · `django.contrib.admin.views.main.ChangeList.__init__`
1195. `django/contrib/admin/views/main.py:348:5` · method · `django.contrib.admin.views.main.ChangeList._get_default_ordering`
1196. `django/contrib/admin/views/main.py:432:5` · method · `django.contrib.admin.views.main.ChangeList._get_deterministic_ordering`
1197. `django/contrib/admin/views/main.py:600:5` · method · `django.contrib.admin.views.main.ChangeList.apply_select_related`
1198. `django/contrib/admin/views/main.py:176:5` · method · `django.contrib.admin.views.main.ChangeList.get_filters`
1199. `django/contrib/admin/views/main.py:163:5` · method · `django.contrib.admin.views.main.ChangeList.get_filters_params`
1200. `django/contrib/admin/views/main.py:385:5` · method · `django.contrib.admin.views.main.ChangeList.get_ordering`
1201. `django/contrib/admin/views/main.py:356:5` · method · `django.contrib.admin.views.main.ChangeList.get_ordering_field`
1202. `django/contrib/admin/views/main.py:497:5` · method · `django.contrib.admin.views.main.ChangeList.get_ordering_field_columns`
1203. `django/contrib/admin/views/main.py:290:5` · method · `django.contrib.admin.views.main.ChangeList.get_query_string`
1204. `django/contrib/admin/views/main.py:537:5` · method · `django.contrib.admin.views.main.ChangeList.get_queryset`
1205. `django/contrib/admin/views/main.py:308:5` · method · `django.contrib.admin.views.main.ChangeList.get_results`
1206. `django/contrib/admin/views/main.py:612:5` · method · `django.contrib.admin.views.main.ChangeList.has_related_field_in_list_display`
1207. `django/contrib/admin/views/main.py:625:5` · method · `django.contrib.admin.views.main.ChangeList.url_for_result`
1208. `django/contrib/admin/widgets.py:112:1` · function · `django.contrib.admin.widgets.url_params_from_lookup_dict`
1209. `django/contrib/admin/widgets.py:91:5` · method · `django.contrib.admin.widgets.AdminSplitDateTime.__init__`
1210. `django/contrib/admin/widgets.py:97:5` · method · `django.contrib.admin.widgets.AdminSplitDateTime.get_context`
1211. `django/contrib/admin/widgets.py:365:5` · method · `django.contrib.admin.widgets.AdminTextareaWidget.__init__`
1212. `django/contrib/admin/widgets.py:59:5` · method · `django.contrib.admin.widgets.BaseAdminDateWidget.__init__`
1213. `django/contrib/admin/widgets.py:75:5` · method · `django.contrib.admin.widgets.BaseAdminTimeWidget.__init__`
1214. `django/contrib/admin/widgets.py:42:5` · method · `django.contrib.admin.widgets.FilteredSelectMultiple.get_context`
1215. `django/contrib/admin/widgets.py:140:5` · method · `django.contrib.admin.widgets.ForeignKeyRawIdWidget.__init__`
1216. `django/contrib/admin/widgets.py:180:5` · method · `django.contrib.admin.widgets.ForeignKeyRawIdWidget.base_url_parameters`
1217. `django/contrib/admin/widgets.py:146:5` · method · `django.contrib.admin.widgets.ForeignKeyRawIdWidget.get_context`
1218. `django/contrib/admin/widgets.py:193:5` · method · `django.contrib.admin.widgets.ForeignKeyRawIdWidget.label_and_url_for_value`
1219. `django/contrib/admin/widgets.py:186:5` · method · `django.contrib.admin.widgets.ForeignKeyRawIdWidget.url_parameters`
1220. `django/contrib/admin/widgets.py:242:5` · method · `django.contrib.admin.widgets.ManyToManyRawIdWidget.format_value`
1221. `django/contrib/admin/widgets.py:224:5` · method · `django.contrib.admin.widgets.ManyToManyRawIdWidget.get_context`
1222. `django/contrib/admin/widgets.py:231:5` · method · `django.contrib.admin.widgets.ManyToManyRawIdWidget.url_parameters`
1223. `django/contrib/admin/widgets.py:237:5` · method · `django.contrib.admin.widgets.ManyToManyRawIdWidget.value_from_datadict`
1224. `django/contrib/admin/widgets.py:254:5` · method · `django.contrib.admin.widgets.RelatedFieldWidgetWrapper.__init__`
1225. `django/contrib/admin/widgets.py:315:5` · method · `django.contrib.admin.widgets.RelatedFieldWidgetWrapper.get_context`
1226. `django/contrib/admin/widgets.py:360:5` · method · `django.contrib.admin.widgets.RelatedFieldWidgetWrapper.id_for_label`
1227. `django/contrib/admin/widgets.py:354:5` · method · `django.contrib.admin.widgets.RelatedFieldWidgetWrapper.value_from_datadict`
1228. `django/contrib/admin/widgets.py:357:5` · method · `django.contrib.admin.widgets.RelatedFieldWidgetWrapper.value_omitted_from_data`
1229. `django/contrib/admindocs/middleware.py:14:5` · method · `django.contrib.admindocs.middleware.XViewMiddleware.process_view`
1230. `django/contrib/admindocs/utils.py:208:1` · function · `django.contrib.admindocs.utils._find_groups`
1231. `django/contrib/admindocs/utils.py:191:1` · function · `django.contrib.admindocs.utils._get_group_start_end`
1232. `django/contrib/admindocs/utils.py:122:1` · function · `django.contrib.admindocs.utils.create_reference_role`
1233. `django/contrib/admindocs/utils.py:147:1` · function · `django.contrib.admindocs.utils.default_reference_role`
1234. `django/contrib/admindocs/utils.py:23:1` · function · `django.contrib.admindocs.utils.get_view_name`
1235. `django/contrib/admindocs/utils.py:32:1` · function · `django.contrib.admindocs.utils.parse_docstring`
1236. `django/contrib/admindocs/utils.py:60:1` · function · `django.contrib.admindocs.utils.parse_rst`
1237. `django/contrib/admindocs/utils.py:252:1` · function · `django.contrib.admindocs.utils.remove_non_capturing_groups`
1238. `django/contrib/admindocs/utils.py:182:1` · function · `django.contrib.admindocs.utils.replace_metacharacters`
1239. `django/contrib/admindocs/utils.py:218:1` · function · `django.contrib.admindocs.utils.replace_named_groups`
1240. `django/contrib/admindocs/utils.py:235:1` · function · `django.contrib.admindocs.utils.replace_unnamed_groups`
1241. `django/contrib/admindocs/utils.py:109:1` · function · `django.contrib.admindocs.utils.split_explicit_title`
1242. `django/contrib/admindocs/utils.py:267:1` · function · `django.contrib.admindocs.utils.strip_p_tags`
1243. `django/contrib/admindocs/views.py:480:1` · function · `django.contrib.admindocs.views.extract_views_from_urlpatterns`
1244. `django/contrib/admindocs/views.py:471:1` · function · `django.contrib.admindocs.views.get_readable_field_data_type`
1245. `django/contrib/admindocs/views.py:461:1` · function · `django.contrib.admindocs.views.get_return_data_type`
1246. `django/contrib/admindocs/views.py:511:1` · function · `django.contrib.admindocs.views.simplify_regex`
1247. `django/contrib/admindocs/views.py:210:1` · function · `django.contrib.admindocs.views.user_has_model_view_permission`
1248. `django/contrib/admindocs/views.py:173:5` · staticmethod · `django.contrib.admindocs.views.ViewDetailView._get_view_func`
1249. `django/contrib/auth/__init__.py:55:1` · function · `django.contrib.auth._get_backend_from_user`
1250. `django/contrib/auth/__init__.py:26:1` · function · `django.contrib.auth._get_backends`
1251. `django/contrib/auth/__init__.py:92:1` · function · `django.contrib.auth._get_user_session_key`
1252. `django/contrib/auth/__init__.py:39:1` · function · `django.contrib.auth.get_backends`
1253. `django/contrib/auth/__init__.py:380:1` · function · `django.contrib.auth.get_permission_codename`
1254. `django/contrib/auth/__init__.py:295:1` · function · `django.contrib.auth.get_user`
1255. `django/contrib/auth/__init__.py:278:1` · function · `django.contrib.auth.get_user_model`
1256. `django/contrib/auth/__init__.py:22:1` · function · `django.contrib.auth.load_backend`
1257. `django/contrib/auth/__init__.py:153:1` · function · `django.contrib.auth.login`
1258. `django/contrib/auth/__init__.py:243:1` · function · `django.contrib.auth.logout`
1259. `django/contrib/auth/__init__.py:387:1` · function · `django.contrib.auth.update_session_auth_hash`
1260. `django/contrib/auth/admin.py:126:5` · method · `django.contrib.auth.admin.UserAdmin._add_view`
1261. `django/contrib/auth/admin.py:85:5` · method · `django.contrib.auth.admin.UserAdmin.get_fieldsets`
1262. `django/contrib/auth/admin.py:100:5` · method · `django.contrib.auth.admin.UserAdmin.get_urls`
1263. `django/contrib/auth/admin.py:111:5` · method · `django.contrib.auth.admin.UserAdmin.lookup_allowed`
1264. `django/contrib/auth/admin.py:242:5` · method · `django.contrib.auth.admin.UserAdmin.response_add`
1265. `django/contrib/auth/apps.py:18:5` · method · `django.contrib.auth.apps.AuthConfig.ready`
1266. `django/contrib/auth/backends.py:35:5` · method · `django.contrib.auth.backends.BaseBackend.get_all_permissions`
1267. `django/contrib/auth/backends.py:29:5` · method · `django.contrib.auth.backends.BaseBackend.get_group_permissions`
1268. `django/contrib/auth/backends.py:23:5` · method · `django.contrib.auth.backends.BaseBackend.get_user_permissions`
1269. `django/contrib/auth/backends.py:47:5` · method · `django.contrib.auth.backends.BaseBackend.has_perm`
1270. `django/contrib/auth/backends.py:101:5` · method · `django.contrib.auth.backends.ModelBackend._get_group_permissions`
1271. `django/contrib/auth/backends.py:104:5` · method · `django.contrib.auth.backends.ModelBackend._get_permissions`
1272. `django/contrib/auth/backends.py:98:5` · method · `django.contrib.auth.backends.ModelBackend._get_user_permissions`
1273. `django/contrib/auth/backends.py:166:5` · method · `django.contrib.auth.backends.ModelBackend.get_all_permissions`
1274. `django/contrib/auth/backends.py:155:5` · method · `django.contrib.auth.backends.ModelBackend.get_group_permissions`
1275. `django/contrib/auth/backends.py:230:5` · method · `django.contrib.auth.backends.ModelBackend.get_user`
1276. `django/contrib/auth/backends.py:144:5` · method · `django.contrib.auth.backends.ModelBackend.get_user_permissions`
1277. `django/contrib/auth/backends.py:179:5` · method · `django.contrib.auth.backends.ModelBackend.has_module_perms`
1278. `django/contrib/auth/backends.py:173:5` · method · `django.contrib.auth.backends.ModelBackend.has_perm`
1279. `django/contrib/auth/backends.py:91:5` · method · `django.contrib.auth.backends.ModelBackend.user_can_authenticate`
1280. `django/contrib/auth/backends.py:195:5` · method · `django.contrib.auth.backends.ModelBackend.with_perm`
1281. `django/contrib/auth/backends.py:265:5` · method · `django.contrib.auth.backends.RemoteUserBackend.authenticate`
1282. `django/contrib/auth/base_user.py:145:5` · method · `django.contrib.auth.base_user.AbstractBaseUser._get_session_auth_hash`
1283. `django/contrib/auth/base_user.py:100:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.check_password`
1284. `django/contrib/auth/base_user.py:74:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.clean`
1285. `django/contrib/auth/base_user.py:155:5` · classmethod · `django.contrib.auth.base_user.AbstractBaseUser.get_email_field_name`
1286. `django/contrib/auth/base_user.py:141:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.get_session_auth_fallback_hash`
1287. `django/contrib/auth/base_user.py:135:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.get_session_auth_hash`
1288. `django/contrib/auth/base_user.py:70:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.get_username`
1289. `django/contrib/auth/base_user.py:129:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.has_usable_password`
1290. `django/contrib/auth/base_user.py:77:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.natural_key`
1291. `django/contrib/auth/base_user.py:162:5` · classmethod · `django.contrib.auth.base_user.AbstractBaseUser.normalize_username`
1292. `django/contrib/auth/base_user.py:96:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.set_password`
1293. `django/contrib/auth/base_user.py:125:5` · method · `django.contrib.auth.base_user.AbstractBaseUser.set_unusable_password`
1294. `django/contrib/auth/base_user.py:36:5` · method · `django.contrib.auth.base_user.BaseUserManager.get_by_natural_key`
1295. `django/contrib/auth/base_user.py:23:5` · classmethod · `django.contrib.auth.base_user.BaseUserManager.normalize_email`
1296. `django/contrib/auth/checks.py:12:1` · function · `django.contrib.auth.checks._subclass_index`
1297. `django/contrib/auth/context_processors.py:49:1` · function · `django.contrib.auth.context_processors.auth`
1298. `django/contrib/auth/context_processors.py:6:5` · method · `django.contrib.auth.context_processors.PermLookupDict.__init__`
1299. `django/contrib/auth/context_processors.py:25:5` · method · `django.contrib.auth.context_processors.PermWrapper.__init__`
1300. `django/contrib/auth/decorators.py:88:1` · function · `django.contrib.auth.decorators.login_not_required`
1301. `django/contrib/auth/decorators.py:96:1` · function · `django.contrib.auth.decorators.permission_required`
1302. `django/contrib/auth/forms.py:24:1` · function · `django.contrib.auth.forms._unicode_ci_compare`
1303. `django/contrib/auth/forms.py:592:5` · method · `django.contrib.auth.forms.AdminPasswordChangeForm.clean`
1304. `django/contrib/auth/forms.py:597:5` · method · `django.contrib.auth.forms.AdminPasswordChangeForm.save`
1305. `django/contrib/auth/forms.py:376:5` · method · `django.contrib.auth.forms.AuthenticationForm.confirm_login_allowed`
1306. `django/contrib/auth/forms.py:396:5` · method · `django.contrib.auth.forms.AuthenticationForm.get_invalid_login_error`
1307. `django/contrib/auth/forms.py:257:5` · method · `django.contrib.auth.forms.BaseUserCreationForm._post_clean`
1308. `django/contrib/auth/forms.py:253:5` · method · `django.contrib.auth.forms.BaseUserCreationForm.clean`
1309. `django/contrib/auth/forms.py:263:5` · method · `django.contrib.auth.forms.BaseUserCreationForm.save`
1310. `django/contrib/auth/forms.py:440:5` · method · `django.contrib.auth.forms.PasswordResetForm.get_users`
1311. `django/contrib/auth/forms.py:411:5` · method · `django.contrib.auth.forms.PasswordResetForm.send_mail`
1312. `django/contrib/auth/forms.py:40:5` · method · `django.contrib.auth.forms.ReadOnlyPasswordHashWidget.get_context`
1313. `django/contrib/auth/forms.py:522:5` · method · `django.contrib.auth.forms.SetPasswordForm.clean`
1314. `django/contrib/auth/forms.py:527:5` · method · `django.contrib.auth.forms.SetPasswordForm.save`
1315. `django/contrib/auth/forms.py:151:5` · method · `django.contrib.auth.forms.SetPasswordMixin.set_password_and_save`
1316. `django/contrib/auth/forms.py:272:5` · method · `django.contrib.auth.forms.UserCreationForm.clean_username`
1317. `django/contrib/auth/forms.py:80:5` · method · `django.contrib.auth.forms.UsernameField.to_python`
1318. `django/contrib/auth/forms.py:91:5` · method · `django.contrib.auth.forms.UsernameField.widget_attrs`
1319. `django/contrib/auth/handlers/modwsgi.py:7:1` · function · `django.contrib.auth.handlers.modwsgi._get_user`
1320. `django/contrib/auth/handlers/modwsgi.py:30:1` · function · `django.contrib.auth.handlers.modwsgi.check_password`
1321. `django/contrib/auth/handlers/modwsgi.py:52:1` · function · `django.contrib.auth.handlers.modwsgi.groups_for_user`
1322. `django/contrib/auth/hashers.py:72:1` · function · `django.contrib.auth.hashers.check_password`
1323. `django/contrib/auth/hashers.py:142:1` · function · `django.contrib.auth.hashers.get_hasher`
1324. `django/contrib/auth/hashers.py:167:1` · function · `django.contrib.auth.hashers.identify_hasher`
1325. `django/contrib/auth/hashers.py:28:1` · function · `django.contrib.auth.hashers.is_password_usable`
1326. `django/contrib/auth/hashers.py:94:1` · function · `django.contrib.auth.hashers.make_password`
1327. `django/contrib/auth/hashers.py:189:1` · function · `django.contrib.auth.hashers.mask_hash`
1328. `django/contrib/auth/hashers.py:199:1` · function · `django.contrib.auth.hashers.must_update_salt`
1329. `django/contrib/auth/hashers.py:36:1` · function · `django.contrib.auth.hashers.verify_password`
1330. `django/contrib/auth/hashers.py:252:5` · method · `django.contrib.auth.hashers.BasePasswordHasher._check_encode_args`
1331. `django/contrib/auth/hashers.py:218:5` · method · `django.contrib.auth.hashers.BasePasswordHasher._load_library`
1332. `django/contrib/auth/hashers.py:269:5` · method · `django.contrib.auth.hashers.BasePasswordHasher.decode`
1333. `django/contrib/auth/hashers.py:258:5` · method · `django.contrib.auth.hashers.BasePasswordHasher.encode`
1334. `django/contrib/auth/hashers.py:295:5` · method · `django.contrib.auth.hashers.BasePasswordHasher.harden_runtime`
1335. `django/contrib/auth/hashers.py:281:5` · method · `django.contrib.auth.hashers.BasePasswordHasher.safe_summary`
1336. `django/contrib/auth/hashers.py:236:5` · method · `django.contrib.auth.hashers.BasePasswordHasher.salt`
1337. `django/contrib/auth/hashers.py:246:5` · method · `django.contrib.auth.hashers.BasePasswordHasher.verify`
1338. `django/contrib/auth/hashers.py:331:5` · method · `django.contrib.auth.hashers.PBKDF2PasswordHasher.decode`
1339. `django/contrib/auth/hashers.py:324:5` · method · `django.contrib.auth.hashers.PBKDF2PasswordHasher.encode`
1340. `django/contrib/auth/hashers.py:355:5` · method · `django.contrib.auth.hashers.PBKDF2PasswordHasher.must_update`
1341. `django/contrib/auth/hashers.py:346:5` · method · `django.contrib.auth.hashers.PBKDF2PasswordHasher.safe_summary`
1342. `django/contrib/auth/hashers.py:341:5` · method · `django.contrib.auth.hashers.PBKDF2PasswordHasher.verify`
1343. `django/contrib/auth/management/__init__.py:15:1` · function · `django.contrib.auth.management._get_all_permissions`
1344. `django/contrib/auth/management/__init__.py:22:1` · function · `django.contrib.auth.management._get_builtin_permissions`
1345. `django/contrib/auth/management/__init__.py:111:1` · function · `django.contrib.auth.management.get_system_username`
1346. `django/contrib/auth/management/commands/changepassword.py:17:5` · method · `django.contrib.auth.management.commands.changepassword.Command._get_pass`
1347. `django/contrib/auth/management/commands/changepassword.py:23:5` · method · `django.contrib.auth.management.commands.changepassword.Command.add_arguments`
1348. `django/contrib/auth/management/commands/createsuperuser.py:272:5` · method · `django.contrib.auth.management.commands.createsuperuser.Command._get_input_message`
1349. `django/contrib/auth/management/commands/createsuperuser.py:301:5` · method · `django.contrib.auth.management.commands.createsuperuser.Command._validate_username`
1350. `django/contrib/auth/management/commands/createsuperuser.py:38:5` · method · `django.contrib.auth.management.commands.createsuperuser.Command.add_arguments`
1351. `django/contrib/auth/management/commands/createsuperuser.py:256:5` · method · `django.contrib.auth.management.commands.createsuperuser.Command.get_input_data`
1352. `django/contrib/auth/middleware.py:18:1` · function · `django.contrib.auth.middleware.get_user`
1353. `django/contrib/auth/middleware.py:31:5` · method · `django.contrib.auth.middleware.AuthenticationMiddleware.process_request`
1354. `django/contrib/auth/middleware.py:62:5` · method · `django.contrib.auth.middleware.LoginRequiredMiddleware.get_login_url`
1355. `django/contrib/auth/middleware.py:72:5` · method · `django.contrib.auth.middleware.LoginRequiredMiddleware.get_redirect_field_name`
1356. `django/contrib/auth/middleware.py:75:5` · method · `django.contrib.auth.middleware.LoginRequiredMiddleware.handle_no_permission`
1357. `django/contrib/auth/middleware.py:53:5` · method · `django.contrib.auth.middleware.LoginRequiredMiddleware.process_view`
1358. `django/contrib/auth/middleware.py:114:5` · method · `django.contrib.auth.middleware.RemoteUserMiddleware.__init__`
1359. `django/contrib/auth/middleware.py:247:5` · method · `django.contrib.auth.middleware.RemoteUserMiddleware._remove_invalid_user`
1360. `django/contrib/auth/middleware.py:234:5` · method · `django.contrib.auth.middleware.RemoteUserMiddleware.clean_username`
1361. `django/contrib/auth/middleware.py:135:5` · method · `django.contrib.auth.middleware.RemoteUserMiddleware.process_request`
1362. `django/contrib/auth/mixins.py:21:5` · method · `django.contrib.auth.mixins.AccessMixin.get_login_url`
1363. `django/contrib/auth/mixins.py:46:5` · method · `django.contrib.auth.mixins.AccessMixin.handle_no_permission`
1364. `django/contrib/auth/mixins.py:81:5` · method · `django.contrib.auth.mixins.PermissionRequiredMixin.get_permission_required`
1365. `django/contrib/auth/mixins.py:99:5` · method · `django.contrib.auth.mixins.PermissionRequiredMixin.has_permission`
1366. `django/contrib/auth/mixins.py:118:5` · method · `django.contrib.auth.mixins.UserPassesTestMixin.test_func`
1367. `django/contrib/auth/models.py:243:1` · function · `django.contrib.auth.models._user_get_permissions`
1368. `django/contrib/auth/models.py:289:1` · function · `django.contrib.auth.models._user_has_module_perms`
1369. `django/contrib/auth/models.py:261:1` · function · `django.contrib.auth.models._user_has_perm`
1370. `django/contrib/auth/models.py:497:5` · method · `django.contrib.auth.models.AbstractUser.clean`
1371. `django/contrib/auth/models.py:569:5` · method · `django.contrib.auth.models.AnonymousUser.check_password`
1372. `django/contrib/auth/models.py:559:5` · method · `django.contrib.auth.models.AnonymousUser.delete`
1373. `django/contrib/auth/models.py:594:5` · method · `django.contrib.auth.models.AnonymousUser.get_all_permissions`
1374. `django/contrib/auth/models.py:588:5` · method · `django.contrib.auth.models.AnonymousUser.get_group_permissions`
1375. `django/contrib/auth/models.py:582:5` · method · `django.contrib.auth.models.AnonymousUser.get_user_permissions`
1376. `django/contrib/auth/models.py:554:5` · method · `django.contrib.auth.models.AnonymousUser.save`
1377. `django/contrib/auth/models.py:564:5` · method · `django.contrib.auth.models.AnonymousUser.set_password`
1378. `django/contrib/auth/models.py:95:5` · method · `django.contrib.auth.models.GroupManager.get_by_natural_key`
1379. `django/contrib/auth/models.py:82:5` · method · `django.contrib.auth.models.Permission.natural_key`
1380. `django/contrib/auth/models.py:30:5` · method · `django.contrib.auth.models.PermissionManager.get_by_natural_key`
1381. `django/contrib/auth/models.py:378:5` · method · `django.contrib.auth.models.PermissionsMixin.get_all_permissions`
1382. `django/contrib/auth/models.py:366:5` · method · `django.contrib.auth.models.PermissionsMixin.get_group_permissions`
1383. `django/contrib/auth/models.py:354:5` · method · `django.contrib.auth.models.PermissionsMixin.get_user_permissions`
1384. `django/contrib/auth/models.py:426:5` · method · `django.contrib.auth.models.PermissionsMixin.has_module_perms`
1385. `django/contrib/auth/models.py:384:5` · method · `django.contrib.auth.models.PermissionsMixin.has_perm`
1386. `django/contrib/auth/models.py:408:5` · method · `django.contrib.auth.models.PermissionsMixin.has_perms`
1387. `django/contrib/auth/models.py:214:5` · method · `django.contrib.auth.models.UserManager.with_perm`
1388. `django/contrib/auth/password_validation.py:84:1` · function · `django.contrib.auth.password_validation._password_validators_help_text_html`
1389. `django/contrib/auth/password_validation.py:133:1` · function · `django.contrib.auth.password_validation.exceeds_maximum_length_ratio`
1390. `django/contrib/auth/password_validation.py:25:1` · function · `django.contrib.auth.password_validation.get_password_validators`
1391. `django/contrib/auth/password_validation.py:60:1` · function · `django.contrib.auth.password_validation.password_changed`
1392. `django/contrib/auth/password_validation.py:72:1` · function · `django.contrib.auth.password_validation.password_validators_help_texts`
1393. `django/contrib/auth/password_validation.py:41:1` · function · `django.contrib.auth.password_validation.validate_password`
1394. `django/contrib/auth/password_validation.py:256:5` · method · `django.contrib.auth.password_validation.CommonPasswordValidator.get_error_message`
1395. `django/contrib/auth/password_validation.py:259:5` · method · `django.contrib.auth.password_validation.CommonPasswordValidator.get_help_text`
1396. `django/contrib/auth/password_validation.py:249:5` · method · `django.contrib.auth.password_validation.CommonPasswordValidator.validate`
1397. `django/contrib/auth/password_validation.py:104:5` · method · `django.contrib.auth.password_validation.MinimumLengthValidator.__init__`
1398. `django/contrib/auth/password_validation.py:115:5` · method · `django.contrib.auth.password_validation.MinimumLengthValidator.get_error_message`
1399. `django/contrib/auth/password_validation.py:125:5` · method · `django.contrib.auth.password_validation.MinimumLengthValidator.get_help_text`
1400. `django/contrib/auth/password_validation.py:107:5` · method · `django.contrib.auth.password_validation.MinimumLengthValidator.validate`
1401. `django/contrib/auth/password_validation.py:275:5` · method · `django.contrib.auth.password_validation.NumericPasswordValidator.get_error_message`
1402. `django/contrib/auth/password_validation.py:278:5` · method · `django.contrib.auth.password_validation.NumericPasswordValidator.get_help_text`
1403. `django/contrib/auth/password_validation.py:268:5` · method · `django.contrib.auth.password_validation.NumericPasswordValidator.validate`
1404. `django/contrib/auth/password_validation.py:215:5` · method · `django.contrib.auth.password_validation.UserAttributeSimilarityValidator.get_error_message`
1405. `django/contrib/auth/password_validation.py:218:5` · method · `django.contrib.auth.password_validation.UserAttributeSimilarityValidator.get_help_text`
1406. `django/contrib/auth/password_validation.py:183:5` · method · `django.contrib.auth.password_validation.UserAttributeSimilarityValidator.validate`
1407. `django/contrib/auth/tokens.py:19:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator.__init__`
1408. `django/contrib/auth/tokens.py:30:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator._get_fallbacks`
1409. `django/contrib/auth/tokens.py:22:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator._get_secret`
1410. `django/contrib/auth/tokens.py:98:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator._make_hash_value`
1411. `django/contrib/auth/tokens.py:84:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator._make_token_with_timestamp`
1412. `django/contrib/auth/tokens.py:127:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator._now`
1413. `django/contrib/auth/tokens.py:124:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator._num_seconds`
1414. `django/contrib/auth/tokens.py:51:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator.check_token`
1415. `django/contrib/auth/tokens.py:40:5` · method · `django.contrib.auth.tokens.PasswordResetTokenGenerator.make_token`
1416. `django/contrib/auth/views.py:172:1` · function · `django.contrib.auth.views.logout_then_login`
1417. `django/contrib/auth/views.py:106:5` · method · `django.contrib.auth.views.LoginView.form_valid`
1418. `django/contrib/auth/views.py:91:5` · method · `django.contrib.auth.views.LoginView.get_default_redirect_url`
1419. `django/contrib/auth/views.py:101:5` · method · `django.contrib.auth.views.LoginView.get_form_kwargs`
1420. `django/contrib/auth/views.py:148:5` · method · `django.contrib.auth.views.LogoutView.get_default_redirect_url`
1421. `django/contrib/auth/views.py:371:5` · method · `django.contrib.auth.views.PasswordChangeView.form_valid`
1422. `django/contrib/auth/views.py:366:5` · method · `django.contrib.auth.views.PasswordChangeView.get_form_kwargs`
1423. `django/contrib/auth/views.py:321:5` · method · `django.contrib.auth.views.PasswordResetConfirmView.form_valid`
1424. `django/contrib/auth/views.py:316:5` · method · `django.contrib.auth.views.PasswordResetConfirmView.get_form_kwargs`
1425. `django/contrib/auth/views.py:300:5` · method · `django.contrib.auth.views.PasswordResetConfirmView.get_user`
1426. `django/contrib/auth/views.py:231:5` · method · `django.contrib.auth.views.PasswordResetView.form_valid`
1427. `django/contrib/auth/views.py:58:5` · method · `django.contrib.auth.views.RedirectURLMixin.get_default_redirect_url`
1428. `django/contrib/auth/views.py:43:5` · method · `django.contrib.auth.views.RedirectURLMixin.get_redirect_url`
1429. `django/contrib/auth/views.py:40:5` · method · `django.contrib.auth.views.RedirectURLMixin.get_success_url`
1430. `django/contrib/auth/views.py:55:5` · method · `django.contrib.auth.views.RedirectURLMixin.get_success_url_allowed_hosts`
1431. `django/contrib/contenttypes/admin.py:21:5` · method · `django.contrib.contenttypes.admin.GenericInlineModelAdminChecks._check_relation`
1432. `django/contrib/contenttypes/apps.py:18:5` · method · `django.contrib.contenttypes.apps.ContentTypesConfig.ready`
1433. `django/contrib/contenttypes/fields.py:42:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey.__init__`
1434. `django/contrib/contenttypes/fields.py:96:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey._check_content_type_field`
1435. `django/contrib/contenttypes/fields.py:81:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey._check_object_id_field`
1436. `django/contrib/contenttypes/fields.py:56:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey.get_attname_column`
1437. `django/contrib/contenttypes/fields.py:147:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey.get_content_type`
1438. `django/contrib/contenttypes/fields.py:60:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey.get_filter_kwargs_for_object`
1439. `django/contrib/contenttypes/fields.py:67:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey.get_forward_related_filter`
1440. `django/contrib/contenttypes/fields.py:162:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey.get_prefetch_queryset`
1441. `django/contrib/contenttypes/fields.py:173:5` · method · `django.contrib.contenttypes.fields.GenericForeignKey.get_prefetch_querysets`
1442. `django/contrib/contenttypes/fields.py:287:5` · method · `django.contrib.contenttypes.fields.GenericRel.__init__`
1443. `django/contrib/contenttypes/fields.py:377:5` · method · `django.contrib.contenttypes.fields.GenericRelation._check_generic_foreign_key_existence`
1444. `django/contrib/contenttypes/fields.py:419:5` · method · `django.contrib.contenttypes.fields.GenericRelation._get_path_info_with_parent`
1445. `django/contrib/contenttypes/fields.py:365:5` · method · `django.contrib.contenttypes.fields.GenericRelation._is_matching_generic_foreign_key`
1446. `django/contrib/contenttypes/fields.py:534:5` · method · `django.contrib.contenttypes.fields.GenericRelation.get_content_type`
1447. `django/contrib/contenttypes/fields.py:408:5` · method · `django.contrib.contenttypes.fields.GenericRelation.get_foreign_related_value`
1448. `django/contrib/contenttypes/fields.py:405:5` · method · `django.contrib.contenttypes.fields.GenericRelation.get_local_related_value`
1449. `django/contrib/contenttypes/fields.py:461:5` · method · `django.contrib.contenttypes.fields.GenericRelation.get_path_info`
1450. `django/contrib/contenttypes/fields.py:480:5` · method · `django.contrib.contenttypes.fields.GenericRelation.get_reverse_path_info`
1451. `django/contrib/contenttypes/fields.py:396:5` · method · `django.contrib.contenttypes.fields.GenericRelation.resolve_related_fields`
1452. `django/contrib/contenttypes/fields.py:528:5` · method · `django.contrib.contenttypes.fields.GenericRelation.set_attributes_from_rel`
1453. `django/contrib/contenttypes/fields.py:495:5` · method · `django.contrib.contenttypes.fields.GenericRelation.value_to_string`
1454. `django/contrib/contenttypes/forms.py:55:5` · classmethod · `django.contrib.contenttypes.forms.BaseGenericInlineFormSet.get_default_prefix`
1455. `django/contrib/contenttypes/forms.py:49:5` · method · `django.contrib.contenttypes.forms.BaseGenericInlineFormSet.initial_form_count`
1456. `django/contrib/contenttypes/forms.py:67:5` · method · `django.contrib.contenttypes.forms.BaseGenericInlineFormSet.save_new`
1457. `django/contrib/contenttypes/management/__init__.py:92:1` · function · `django.contrib.contenttypes.management.get_contenttypes_and_models`
1458. `django/contrib/contenttypes/management/__init__.py:6:5` · method · `django.contrib.contenttypes.management.RenameContentType.__init__`
1459. `django/contrib/contenttypes/management/__init__.py:12:5` · method · `django.contrib.contenttypes.management.RenameContentType._rename`
1460. `django/contrib/contenttypes/management/__init__.py:42:5` · method · `django.contrib.contenttypes.management.RenameContentType.rename_backward`
1461. `django/contrib/contenttypes/management/__init__.py:39:5` · method · `django.contrib.contenttypes.management.RenameContentType.rename_forward`
1462. `django/contrib/contenttypes/management/commands/remove_stale_contenttypes.py:13:5` · method · `django.contrib.contenttypes.management.commands.remove_stale_contenttypes.Command.add_arguments`
1463. `django/contrib/contenttypes/models.py:165:5` · method · `django.contrib.contenttypes.models.ContentType.model_class`
1464. `django/contrib/contenttypes/models.py:124:5` · method · `django.contrib.contenttypes.models.ContentTypeManager._add_to_cache`
1465. `django/contrib/contenttypes/models.py:31:5` · method · `django.contrib.contenttypes.models.ContentTypeManager._get_from_cache`
1466. `django/contrib/contenttypes/models.py:26:5` · method · `django.contrib.contenttypes.models.ContentTypeManager._get_opts`
1467. `django/contrib/contenttypes/models.py:118:5` · method · `django.contrib.contenttypes.models.ContentTypeManager.clear_cache`
1468. `django/contrib/contenttypes/models.py:18:5` · method · `django.contrib.contenttypes.models.ContentTypeManager.get_by_natural_key`
1469. `django/contrib/contenttypes/models.py:104:5` · method · `django.contrib.contenttypes.models.ContentTypeManager.get_for_id`
1470. `django/contrib/contenttypes/models.py:35:5` · method · `django.contrib.contenttypes.models.ContentTypeManager.get_for_model`
1471. `django/contrib/contenttypes/prefetch.py:6:5` · method · `django.contrib.contenttypes.prefetch.GenericPrefetch.__init__`
1472. `django/contrib/contenttypes/prefetch.py:33:5` · method · `django.contrib.contenttypes.prefetch.GenericPrefetch.get_current_querysets`
1473. `django/contrib/contenttypes/views.py:9:1` · function · `django.contrib.contenttypes.views.shortcut`
1474. `django/contrib/flatpages/forms.py:37:5` · method · `django.contrib.flatpages.forms.FlatpageForm._trailing_slash_required`
1475. `django/contrib/flatpages/forms.py:57:5` · method · `django.contrib.flatpages.forms.FlatpageForm.clean`
1476. `django/contrib/flatpages/forms.py:43:5` · method · `django.contrib.flatpages.forms.FlatpageForm.clean_url`
1477. `django/contrib/flatpages/middleware.py:8:5` · method · `django.contrib.flatpages.middleware.FlatpageFallbackMiddleware.process_response`
1478. `django/contrib/flatpages/models.py:40:5` · method · `django.contrib.flatpages.models.FlatPage.get_absolute_url`
1479. `django/contrib/flatpages/sitemaps.py:7:5` · method · `django.contrib.flatpages.sitemaps.FlatPageSitemap.items`
1480. `django/contrib/flatpages/templatetags/flatpages.py:10:5` · method · `django.contrib.flatpages.templatetags.flatpages.FlatpageNode.__init__`
1481. `django/contrib/flatpages/templatetags/flatpages.py:21:5` · method · `django.contrib.flatpages.templatetags.flatpages.FlatpageNode.render`
1482. `django/contrib/flatpages/views.py:22:1` · function · `django.contrib.flatpages.views.flatpage`
1483. `django/contrib/gis/apps.py:11:5` · method · `django.contrib.gis.apps.GISConfig.ready`
1484. `django/contrib/gis/db/backends/base/adapter.py:6:5` · method · `django.contrib.gis.db.backends.base.adapter.WKTAdapter.__init__`
1485. `django/contrib/gis/db/backends/base/models.py:117:5` · classmethod · `django.contrib.gis.db.backends.base.models.SpatialRefSysMixin.get_spheroid`
1486. `django/contrib/gis/db/backends/base/models.py:109:5` · classmethod · `django.contrib.gis.db.backends.base.models.SpatialRefSysMixin.get_units`
1487. `django/contrib/gis/db/backends/base/operations.py:142:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.check_expression_support`
1488. `django/contrib/gis/db/backends/base/operations.py:78:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.convert_extent`
1489. `django/contrib/gis/db/backends/base/operations.py:83:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.convert_extent3d`
1490. `django/contrib/gis/db/backends/base/operations.py:93:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.geo_db_type`
1491. `django/contrib/gis/db/backends/base/operations.py:163:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.geometry_columns`
1492. `django/contrib/gis/db/backends/base/operations.py:189:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.get_area_att_for_field`
1493. `django/contrib/gis/db/backends/base/operations.py:177:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.get_db_converters`
1494. `django/contrib/gis/db/backends/base/operations.py:102:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.get_distance`
1495. `django/contrib/gis/db/backends/base/operations.py:201:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.get_distance_att_for_field`
1496. `django/contrib/gis/db/backends/base/operations.py:111:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.get_geom_placeholder`
1497. `django/contrib/gis/db/backends/base/operations.py:183:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.get_geometry_converter`
1498. `django/contrib/gis/db/backends/base/operations.py:150:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.spatial_aggregate_name`
1499. `django/contrib/gis/db/backends/base/operations.py:155:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.spatial_function_name`
1500. `django/contrib/gis/db/backends/base/operations.py:169:5` · method · `django.contrib.gis.db.backends.base.operations.BaseSpatialOperations.spatial_ref_sys`
1501. `django/contrib/gis/db/backends/mysql/introspection.py:13:5` · method · `django.contrib.gis.db.backends.mysql.introspection.MySQLIntrospection.get_geometry_type`
1502. `django/contrib/gis/db/backends/mysql/introspection.py:30:5` · method · `django.contrib.gis.db.backends.mysql.introspection.MySQLIntrospection.supports_spatial_index`
1503. `django/contrib/gis/db/backends/mysql/operations.py:111:5` · method · `django.contrib.gis.db.backends.mysql.operations.MySQLOperations.geo_db_type`
1504. `django/contrib/gis/db/backends/mysql/operations.py:114:5` · method · `django.contrib.gis.db.backends.mysql.operations.MySQLOperations.get_distance`
1505. `django/contrib/gis/db/backends/mysql/operations.py:129:5` · method · `django.contrib.gis.db.backends.mysql.operations.MySQLOperations.get_geometry_converter`
1506. `django/contrib/gis/db/backends/mysql/operations.py:145:5` · method · `django.contrib.gis.db.backends.mysql.operations.MySQLOperations.spatial_aggregate_name`
1507. `django/contrib/gis/db/backends/mysql/schema.py:61:5` · method · `django.contrib.gis.db.backends.mysql.schema.MySQLGISSchemaEditor._alter_field`
1508. `django/contrib/gis/db/backends/mysql/schema.py:98:5` · method · `django.contrib.gis.db.backends.mysql.schema.MySQLGISSchemaEditor._create_spatial_index_name`
1509. `django/contrib/gis/db/backends/mysql/schema.py:101:5` · method · `django.contrib.gis.db.backends.mysql.schema.MySQLGISSchemaEditor._create_spatial_index_sql`
1510. `django/contrib/gis/db/backends/mysql/schema.py:110:5` · method · `django.contrib.gis.db.backends.mysql.schema.MySQLGISSchemaEditor._delete_spatial_index_sql`
1511. `django/contrib/gis/db/backends/mysql/schema.py:28:5` · method · `django.contrib.gis.db.backends.mysql.schema.MySQLGISSchemaEditor._field_indexes_sql`
1512. `django/contrib/gis/db/backends/mysql/schema.py:23:5` · method · `django.contrib.gis.db.backends.mysql.schema.MySQLGISSchemaEditor.quote_value`
1513. `django/contrib/gis/db/backends/mysql/schema.py:47:5` · method · `django.contrib.gis.db.backends.mysql.schema.MySQLGISSchemaEditor.remove_field`
1514. `django/contrib/gis/db/backends/mysql/schema.py:13:5` · method · `django.contrib.gis.db.backends.mysql.schema.MySQLGISSchemaEditor.skip_default`
1515. `django/contrib/gis/db/backends/oracle/adapter.py:9:5` · method · `django.contrib.gis.db.backends.oracle.adapter.OracleSpatialAdapter.__init__`
1516. `django/contrib/gis/db/backends/oracle/adapter.py:52:5` · classmethod · `django.contrib.gis.db.backends.oracle.adapter.OracleSpatialAdapter._fix_geometry_collection`
1517. `django/contrib/gis/db/backends/oracle/adapter.py:37:5` · classmethod · `django.contrib.gis.db.backends.oracle.adapter.OracleSpatialAdapter._fix_polygon`
1518. `django/contrib/gis/db/backends/oracle/adapter.py:30:5` · staticmethod · `django.contrib.gis.db.backends.oracle.adapter.OracleSpatialAdapter._polygon_must_be_fixed`
1519. `django/contrib/gis/db/backends/oracle/introspection.py:17:5` · method · `django.contrib.gis.db.backends.oracle.introspection.OracleIntrospection.get_geometry_type`
1520. `django/contrib/gis/db/backends/oracle/operations.py:140:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.convert_extent`
1521. `django/contrib/gis/db/backends/oracle/operations.py:137:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.geo_quote_name`
1522. `django/contrib/gis/db/backends/oracle/operations.py:212:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.geometry_columns`
1523. `django/contrib/gis/db/backends/oracle/operations.py:172:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.get_distance`
1524. `django/contrib/gis/db/backends/oracle/operations.py:199:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.get_geom_placeholder`
1525. `django/contrib/gis/db/backends/oracle/operations.py:230:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.get_geometry_converter`
1526. `django/contrib/gis/db/backends/oracle/operations.py:222:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.modify_insert_params`
1527. `django/contrib/gis/db/backends/oracle/operations.py:204:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.spatial_aggregate_name`
1528. `django/contrib/gis/db/backends/oracle/operations.py:217:5` · method · `django.contrib.gis.db.backends.oracle.operations.OracleOperations.spatial_ref_sys`
1529. `django/contrib/gis/db/backends/oracle/operations.py:52:5` · method · `django.contrib.gis.db.backends.oracle.operations.SDORelate.as_sql`
1530. `django/contrib/gis/db/backends/oracle/operations.py:43:5` · method · `django.contrib.gis.db.backends.oracle.operations.SDORelate.check_relate_argument`
1531. `django/contrib/gis/db/backends/oracle/schema.py:101:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor._alter_field`
1532. `django/contrib/gis/db/backends/oracle/schema.py:134:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor._create_spatial_index_name`
1533. `django/contrib/gis/db/backends/oracle/schema.py:141:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor._create_spatial_index_sql`
1534. `django/contrib/gis/db/backends/oracle/schema.py:149:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor._delete_spatial_index_sql`
1535. `django/contrib/gis/db/backends/oracle/schema.py:43:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor._field_indexes_sql`
1536. `django/contrib/gis/db/backends/oracle/schema.py:79:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor.add_field`
1537. `django/contrib/gis/db/backends/oracle/schema.py:48:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor.column_sql`
1538. `django/contrib/gis/db/backends/oracle/schema.py:66:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor.create_model`
1539. `django/contrib/gis/db/backends/oracle/schema.py:70:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor.delete_model`
1540. `django/contrib/gis/db/backends/oracle/schema.py:35:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor.geo_quote_name`
1541. `django/contrib/gis/db/backends/oracle/schema.py:38:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor.quote_value`
1542. `django/contrib/gis/db/backends/oracle/schema.py:83:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor.remove_field`
1543. `django/contrib/gis/db/backends/oracle/schema.py:96:5` · method · `django.contrib.gis.db.backends.oracle.schema.OracleGISSchemaEditor.run_geometry_sql`
1544. `django/contrib/gis/db/backends/postgis/adapter.py:11:5` · method · `django.contrib.gis.db.backends.postgis.adapter.PostGISAdapter.__init__`
1545. `django/contrib/gis/db/backends/postgis/adapter.py:51:5` · method · `django.contrib.gis.db.backends.postgis.adapter.PostGISAdapter.getquoted`
1546. `django/contrib/gis/db/backends/postgis/base.py:125:5` · method · `django.contrib.gis.db.backends.postgis.base.DatabaseWrapper.get_new_connection`
1547. `django/contrib/gis/db/backends/postgis/base.py:112:5` · method · `django.contrib.gis.db.backends.postgis.base.DatabaseWrapper.prepare_database`
1548. `django/contrib/gis/db/backends/postgis/introspection.py:16:5` · method · `django.contrib.gis.db.backends.postgis.introspection.PostGISIntrospection.get_field_type`
1549. `django/contrib/gis/db/backends/postgis/introspection.py:35:5` · method · `django.contrib.gis.db.backends.postgis.introspection.PostGISIntrospection.get_geometry_type`
1550. `django/contrib/gis/db/backends/postgis/operations.py:334:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations._get_postgis_func`
1551. `django/contrib/gis/db/backends/postgis/operations.py:409:5` · staticmethod · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations._normalize_distance_lookup_arg`
1552. `django/contrib/gis/db/backends/postgis/operations.py:219:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.convert_extent`
1553. `django/contrib/gis/db/backends/postgis/operations.py:232:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.convert_extent3d`
1554. `django/contrib/gis/db/backends/postgis/operations.py:245:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.geo_db_type`
1555. `django/contrib/gis/db/backends/postgis/operations.py:391:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.geometry_columns`
1556. `django/contrib/gis/db/backends/postgis/operations.py:268:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.get_distance`
1557. `django/contrib/gis/db/backends/postgis/operations.py:305:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.get_geom_placeholder`
1558. `django/contrib/gis/db/backends/postgis/operations.py:417:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.get_geometry_converter`
1559. `django/contrib/gis/db/backends/postgis/operations.py:397:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.parse_raster`
1560. `django/contrib/gis/db/backends/postgis/operations.py:359:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.postgis_full_version`
1561. `django/contrib/gis/db/backends/postgis/operations.py:343:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.postgis_geos_version`
1562. `django/contrib/gis/db/backends/postgis/operations.py:347:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.postgis_lib_version`
1563. `django/contrib/gis/db/backends/postgis/operations.py:351:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.postgis_proj_version`
1564. `django/contrib/gis/db/backends/postgis/operations.py:355:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.postgis_version`
1565. `django/contrib/gis/db/backends/postgis/operations.py:363:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.postgis_version_tuple`
1566. `django/contrib/gis/db/backends/postgis/operations.py:371:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.proj_version_tuple`
1567. `django/contrib/gis/db/backends/postgis/operations.py:394:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperations.spatial_ref_sys`
1568. `django/contrib/gis/db/backends/postgis/operations.py:98:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperator.check_geography`
1569. `django/contrib/gis/db/backends/postgis/operations.py:45:5` · method · `django.contrib.gis.db.backends.postgis.operations.PostGISOperator.check_raster`
1570. `django/contrib/gis/db/backends/postgis/operations.py:108:5` · method · `django.contrib.gis.db.backends.postgis.operations.ST_Polygon.__init__`
1571. `django/contrib/gis/db/backends/postgis/pgraster.py:30:1` · function · `django.contrib.gis.db.backends.postgis.pgraster.chunk`
1572. `django/contrib/gis/db/backends/postgis/pgraster.py:37:1` · function · `django.contrib.gis.db.backends.postgis.pgraster.from_pgraster`
1573. `django/contrib/gis/db/backends/postgis/pgraster.py:16:1` · function · `django.contrib.gis.db.backends.postgis.pgraster.pack`
1574. `django/contrib/gis/db/backends/postgis/pgraster.py:100:1` · function · `django.contrib.gis.db.backends.postgis.pgraster.to_pgraster`
1575. `django/contrib/gis/db/backends/postgis/pgraster.py:23:1` · function · `django.contrib.gis.db.backends.postgis.pgraster.unpack`
1576. `django/contrib/gis/db/backends/postgis/schema.py:32:5` · method · `django.contrib.gis.db.backends.postgis.schema.PostGISSchemaEditor._alter_column_type_sql`
1577. `django/contrib/gis/db/backends/postgis/schema.py:62:5` · method · `django.contrib.gis.db.backends.postgis.schema.PostGISSchemaEditor._alter_field`
1578. `django/contrib/gis/db/backends/postgis/schema.py:95:5` · method · `django.contrib.gis.db.backends.postgis.schema.PostGISSchemaEditor._create_spatial_index_name`
1579. `django/contrib/gis/db/backends/postgis/schema.py:122:5` · method · `django.contrib.gis.db.backends.postgis.schema.PostGISSchemaEditor._delete_spatial_index_sql`
1580. `django/contrib/gis/db/backends/postgis/schema.py:21:5` · method · `django.contrib.gis.db.backends.postgis.schema.PostGISSchemaEditor._field_should_be_indexed`
1581. `django/contrib/gis/db/backends/postgis/schema.py:18:5` · method · `django.contrib.gis.db.backends.postgis.schema.PostGISSchemaEditor.geo_quote_name`
1582. `django/contrib/gis/db/backends/spatialite/base.py:40:5` · method · `django.contrib.gis.db.backends.spatialite.base.DatabaseWrapper.get_new_connection`
1583. `django/contrib/gis/db/backends/spatialite/base.py:70:5` · method · `django.contrib.gis.db.backends.spatialite.base.DatabaseWrapper.prepare_database`
1584. `django/contrib/gis/db/backends/spatialite/introspection.py:65:5` · method · `django.contrib.gis.db.backends.spatialite.introspection.SpatiaLiteIntrospection.get_constraints`
1585. `django/contrib/gis/db/backends/spatialite/introspection.py:29:5` · method · `django.contrib.gis.db.backends.spatialite.introspection.SpatiaLiteIntrospection.get_geometry_type`
1586. `django/contrib/gis/db/backends/spatialite/operations.py:149:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations._get_spatialite_func`
1587. `django/contrib/gis/db/backends/spatialite/operations.py:107:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.convert_extent`
1588. `django/contrib/gis/db/backends/spatialite/operations.py:179:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.geom_lib_version`
1589. `django/contrib/gis/db/backends/spatialite/operations.py:210:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.geometry_columns`
1590. `django/contrib/gis/db/backends/spatialite/operations.py:163:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.geos_version`
1591. `django/contrib/gis/db/backends/spatialite/operations.py:125:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.get_distance`
1592. `django/contrib/gis/db/backends/spatialite/operations.py:224:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.get_geometry_converter`
1593. `django/contrib/gis/db/backends/spatialite/operations.py:171:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.lwgeom_version`
1594. `django/contrib/gis/db/backends/spatialite/operations.py:167:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.proj_version`
1595. `django/contrib/gis/db/backends/spatialite/operations.py:175:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.rttopo_version`
1596. `django/contrib/gis/db/backends/spatialite/operations.py:201:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.spatial_aggregate_name`
1597. `django/contrib/gis/db/backends/spatialite/operations.py:217:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.spatial_ref_sys`
1598. `django/contrib/gis/db/backends/spatialite/operations.py:189:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.spatialite_version`
1599. `django/contrib/gis/db/backends/spatialite/operations.py:193:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatiaLiteOperations.spatialite_version_tuple`
1600. `django/contrib/gis/db/backends/spatialite/operations.py:20:5` · method · `django.contrib.gis.db.backends.spatialite.operations.SpatialiteNullCheckOperator.as_sql`
1601. `django/contrib/gis/db/backends/spatialite/schema.py:112:5` · method · `django.contrib.gis.db.backends.spatialite.schema.SpatialiteSchemaEditor.add_field`
1602. `django/contrib/gis/db/backends/spatialite/schema.py:137:5` · method · `django.contrib.gis.db.backends.spatialite.schema.SpatialiteSchemaEditor.alter_db_table`
1603. `django/contrib/gis/db/backends/spatialite/schema.py:39:5` · method · `django.contrib.gis.db.backends.spatialite.schema.SpatialiteSchemaEditor.column_sql`
1604. `django/contrib/gis/db/backends/spatialite/schema.py:84:5` · method · `django.contrib.gis.db.backends.spatialite.schema.SpatialiteSchemaEditor.create_model`
1605. `django/contrib/gis/db/backends/spatialite/schema.py:36:5` · method · `django.contrib.gis.db.backends.spatialite.schema.SpatialiteSchemaEditor.geo_quote_name`
1606. `django/contrib/gis/db/backends/spatialite/schema.py:124:5` · method · `django.contrib.gis.db.backends.spatialite.schema.SpatialiteSchemaEditor.remove_field`
1607. `django/contrib/gis/db/backends/spatialite/schema.py:68:5` · method · `django.contrib.gis.db.backends.spatialite.schema.SpatialiteSchemaEditor.remove_geometry_metadata`
1608. `django/contrib/gis/db/backends/utils.py:14:5` · method · `django.contrib.gis.db.backends.utils.SpatialOperator.__init__`
1609. `django/contrib/gis/db/backends/utils.py:25:5` · method · `django.contrib.gis.db.backends.utils.SpatialOperator.as_sql`
1610. `django/contrib/gis/db/models/aggregates.py:73:5` · method · `django.contrib.gis.db.models.aggregates.Extent.convert_value`
1611. `django/contrib/gis/db/models/aggregates.py:84:5` · method · `django.contrib.gis.db.models.aggregates.Extent3D.convert_value`
1612. `django/contrib/gis/db/models/aggregates.py:49:5` · method · `django.contrib.gis.db.models.aggregates.GeoAggregate.resolve_expression`
1613. `django/contrib/gis/db/models/fields.py:32:1` · function · `django.contrib.gis.db.models.fields.get_srid_info`
1614. `django/contrib/gis/db/models/fields.py:119:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.db_type`
1615. `django/contrib/gis/db/models/fields.py:110:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.deconstruct`
1616. `django/contrib/gis/db/models/fields.py:131:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.geodetic`
1617. `django/contrib/gis/db/models/fields.py:138:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.get_placeholder`
1618. `django/contrib/gis/db/models/fields.py:189:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.get_prep_value`
1619. `django/contrib/gis/db/models/fields.py:170:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.get_raster_prep_value`
1620. `django/contrib/gis/db/models/fields.py:145:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.get_srid`
1621. `django/contrib/gis/db/models/fields.py:122:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.spheroid`
1622. `django/contrib/gis/db/models/fields.py:125:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.units`
1623. `django/contrib/gis/db/models/fields.py:128:5` · method · `django.contrib.gis.db.models.fields.BaseSpatialField.units_name`
1624. `django/contrib/gis/db/models/fields.py:383:5` · method · `django.contrib.gis.db.models.fields.ExtentField.select_format`
1625. `django/contrib/gis/db/models/fields.py:278:5` · method · `django.contrib.gis.db.models.fields.GeometryField.deconstruct`
1626. `django/contrib/gis/db/models/fields.py:314:5` · method · `django.contrib.gis.db.models.fields.GeometryField.select_format`
1627. `django/contrib/gis/db/models/fields.py:397:5` · method · `django.contrib.gis.db.models.fields.RasterField._check_connection`
1628. `django/contrib/gis/db/models/fields.py:407:5` · method · `django.contrib.gis.db.models.fields.RasterField.db_type`
1629. `django/contrib/gis/db/models/fields.py:411:5` · method · `django.contrib.gis.db.models.fields.RasterField.from_db_value`
1630. `django/contrib/gis/db/models/fields.py:422:5` · method · `django.contrib.gis.db.models.fields.RasterField.get_transform`
1631. `django/contrib/gis/db/models/functions.py:306:5` · method · `django.contrib.gis.db.models.functions.DistanceResultMixin.source_is_geography`
1632. `django/contrib/gis/db/models/functions.py:100:5` · method · `django.contrib.gis.db.models.functions.GeoFuncMixin._handle_param`
1633. `django/contrib/gis/db/models/lookups.py:338:5` · method · `django.contrib.gis.db.models.lookups.DWithinLookup.process_distance`
1634. `django/contrib/gis/db/models/lookups.py:351:5` · method · `django.contrib.gis.db.models.lookups.DWithinLookup.process_rhs`
1635. `django/contrib/gis/db/models/lookups.py:319:5` · method · `django.contrib.gis.db.models.lookups.DistanceLookupBase.process_distance`
1636. `django/contrib/gis/db/models/lookups.py:304:5` · method · `django.contrib.gis.db.models.lookups.DistanceLookupBase.process_rhs_params`
1637. `django/contrib/gis/db/models/lookups.py:359:5` · method · `django.contrib.gis.db.models.lookups.DistanceLookupFromFunction.as_sql`
1638. `django/contrib/gis/db/models/lookups.py:21:5` · method · `django.contrib.gis.db.models.lookups.GISLookup.__init__`
1639. `django/contrib/gis/db/models/lookups.py:78:5` · method · `django.contrib.gis.db.models.lookups.GISLookup.as_sql`
1640. `django/contrib/gis/db/models/lookups.py:56:5` · method · `django.contrib.gis.db.models.lookups.GISLookup.get_db_prep_lookup`
1641. `django/contrib/gis/db/models/lookups.py:72:5` · method · `django.contrib.gis.db.models.lookups.GISLookup.get_rhs_op`
1642. `django/contrib/gis/db/models/lookups.py:37:5` · method · `django.contrib.gis.db.models.lookups.GISLookup.process_band_indices`
1643. `django/contrib/gis/db/models/lookups.py:60:5` · method · `django.contrib.gis.db.models.lookups.GISLookup.process_rhs`
1644. `django/contrib/gis/db/models/lookups.py:27:5` · method · `django.contrib.gis.db.models.lookups.GISLookup.process_rhs_params`
1645. `django/contrib/gis/db/models/lookups.py:10:5` · method · `django.contrib.gis.db.models.lookups.RasterBandTransform.as_sql`
1646. `django/contrib/gis/db/models/lookups.py:278:5` · method · `django.contrib.gis.db.models.lookups.RelateLookup.process_rhs`
1647. `django/contrib/gis/db/models/proxy.py:13:5` · method · `django.contrib.gis.db.models.proxy.SpatialProxy.__init__`
1648. `django/contrib/gis/db/models/sql/conversion.py:15:5` · method · `django.contrib.gis.db.models.sql.conversion.AreaField.__init__`
1649. `django/contrib/gis/db/models/sql/conversion.py:30:5` · method · `django.contrib.gis.db.models.sql.conversion.AreaField.from_db_value`
1650. `django/contrib/gis/db/models/sql/conversion.py:24:5` · method · `django.contrib.gis.db.models.sql.conversion.AreaField.get_db_prep_value`
1651. `django/contrib/gis/db/models/sql/conversion.py:19:5` · method · `django.contrib.gis.db.models.sql.conversion.AreaField.get_prep_value`
1652. `django/contrib/gis/db/models/sql/conversion.py:48:5` · method · `django.contrib.gis.db.models.sql.conversion.DistanceField.__init__`
1653. `django/contrib/gis/db/models/sql/conversion.py:67:5` · method · `django.contrib.gis.db.models.sql.conversion.DistanceField.from_db_value`
1654. `django/contrib/gis/db/models/sql/conversion.py:57:5` · method · `django.contrib.gis.db.models.sql.conversion.DistanceField.get_db_prep_value`
1655. `django/contrib/gis/db/models/sql/conversion.py:52:5` · method · `django.contrib.gis.db.models.sql.conversion.DistanceField.get_prep_value`
1656. `django/contrib/gis/feeds.py:147:5` · method · `django.contrib.gis.feeds.Feed.feed_extra_kwargs`
1657. `django/contrib/gis/feeds.py:150:5` · method · `django.contrib.gis.feeds.Feed.item_extra_kwargs`
1658. `django/contrib/gis/feeds.py:112:5` · method · `django.contrib.gis.feeds.GeoAtom1Feed.add_item_elements`
1659. `django/contrib/gis/feeds.py:116:5` · method · `django.contrib.gis.feeds.GeoAtom1Feed.add_root_elements`
1660. `django/contrib/gis/feeds.py:107:5` · method · `django.contrib.gis.feeds.GeoAtom1Feed.root_attributes`
1661. `django/contrib/gis/feeds.py:32:5` · method · `django.contrib.gis.feeds.GeoFeedMixin.add_georss_element`
1662. `django/contrib/gis/feeds.py:19:5` · method · `django.contrib.gis.feeds.GeoFeedMixin.add_georss_point`
1663. `django/contrib/gis/feeds.py:11:5` · method · `django.contrib.gis.feeds.GeoFeedMixin.georss_coords`
1664. `django/contrib/gis/feeds.py:97:5` · method · `django.contrib.gis.feeds.GeoRSSFeed.add_item_elements`
1665. `django/contrib/gis/feeds.py:101:5` · method · `django.contrib.gis.feeds.GeoRSSFeed.add_root_elements`
1666. `django/contrib/gis/feeds.py:92:5` · method · `django.contrib.gis.feeds.GeoRSSFeed.rss_attributes`
1667. `django/contrib/gis/feeds.py:127:5` · method · `django.contrib.gis.feeds.W3CGeoFeed.add_item_elements`
1668. `django/contrib/gis/feeds.py:131:5` · method · `django.contrib.gis.feeds.W3CGeoFeed.add_root_elements`
1669. `django/contrib/gis/feeds.py:122:5` · method · `django.contrib.gis.feeds.W3CGeoFeed.rss_attributes`
1670. `django/contrib/gis/forms/fields.py:67:5` · method · `django.contrib.gis.forms.fields.GeometryField.clean`
1671. `django/contrib/gis/forms/fields.py:98:5` · method · `django.contrib.gis.forms.fields.GeometryField.has_changed`
1672. `django/contrib/gis/forms/fields.py:37:5` · method · `django.contrib.gis.forms.fields.GeometryField.to_python`
1673. `django/contrib/gis/forms/widgets.py:26:5` · method · `django.contrib.gis.forms.widgets.BaseGeometryWidget.__init__`
1674. `django/contrib/gis/forms/widgets.py:36:5` · method · `django.contrib.gis.forms.widgets.BaseGeometryWidget.deserialize`
1675. `django/contrib/gis/forms/widgets.py:43:5` · method · `django.contrib.gis.forms.widgets.BaseGeometryWidget.get_context`
1676. `django/contrib/gis/forms/widgets.py:33:5` · method · `django.contrib.gis.forms.widgets.BaseGeometryWidget.serialize`
1677. `django/contrib/gis/forms/widgets.py:120:5` · method · `django.contrib.gis.forms.widgets.OSMWidget.__init__`
1678. `django/contrib/gis/forms/widgets.py:102:5` · method · `django.contrib.gis.forms.widgets.OpenLayersWidget.deserialize`
1679. `django/contrib/gis/forms/widgets.py:99:5` · method · `django.contrib.gis.forms.widgets.OpenLayersWidget.serialize`
1680. `django/contrib/gis/gdal/datasource.py:56:5` · method · `django.contrib.gis.gdal.datasource.DataSource.__init__`
1681. `django/contrib/gis/gdal/driver.py:35:5` · method · `django.contrib.gis.gdal.driver.Driver.__init__`
1682. `django/contrib/gis/gdal/driver.py:83:5` · classmethod · `django.contrib.gis.gdal.driver.Driver.driver_count`
1683. `django/contrib/gis/gdal/driver.py:73:5` · classmethod · `django.contrib.gis.gdal.driver.Driver.ensure_registered`
1684. `django/contrib/gis/gdal/envelope.py:99:5` · method · `django.contrib.gis.gdal.envelope.Envelope._from_sequence`
1685. `django/contrib/gis/gdal/error.py:49:1` · function · `django.contrib.gis.gdal.error.check_err`
1686. `django/contrib/gis/gdal/feature.py:22:5` · method · `django.contrib.gis.gdal.feature.Feature.__init__`
1687. `django/contrib/gis/gdal/feature.py:106:5` · method · `django.contrib.gis.gdal.feature.Feature.get`
1688. `django/contrib/gis/gdal/feature.py:115:5` · method · `django.contrib.gis.gdal.feature.Feature.index`
1689. `django/contrib/gis/gdal/field.py:19:5` · method · `django.contrib.gis.gdal.field.Field.__init__`
1690. `django/contrib/gis/gdal/field.py:72:5` · method · `django.contrib.gis.gdal.field.Field.as_datetime`
1691. `django/contrib/gis/gdal/field.py:42:5` · method · `django.contrib.gis.gdal.field.Field.as_double`
1692. `django/contrib/gis/gdal/field.py:50:5` · method · `django.contrib.gis.gdal.field.Field.as_int`
1693. `django/contrib/gis/gdal/field.py:65:5` · method · `django.contrib.gis.gdal.field.Field.as_string`
1694. `django/contrib/gis/gdal/geometries.py:69:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.__init__`
1695. `django/contrib/gis/gdal/geometries.py:158:5` · staticmethod · `django.contrib.gis.gdal.geometries.OGRGeometry._from_json`
1696. `django/contrib/gis/gdal/geometries.py:152:5` · classmethod · `django.contrib.gis.gdal.geometries.OGRGeometry._from_wkb`
1697. `django/contrib/gis/gdal/geometries.py:369:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry._geos_ptr`
1698. `django/contrib/gis/gdal/geometries.py:354:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry._get_srid`
1699. `django/contrib/gis/gdal/geometries.py:324:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry._get_srs`
1700. `django/contrib/gis/gdal/geometries.py:360:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry._set_srid`
1701. `django/contrib/gis/gdal/geometries.py:332:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry._set_srs`
1702. `django/contrib/gis/gdal/geometries.py:494:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry._topology`
1703. `django/contrib/gis/gdal/geometries.py:452:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.clone`
1704. `django/contrib/gis/gdal/geometries.py:456:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.close_rings`
1705. `django/contrib/gis/gdal/geometries.py:510:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.equals`
1706. `django/contrib/gis/gdal/geometries.py:162:5` · classmethod · `django.contrib.gis.gdal.geometries.OGRGeometry.from_bbox`
1707. `django/contrib/gis/gdal/geometries.py:175:5` · classmethod · `django.contrib.gis.gdal.geometries.OGRGeometry.from_gml`
1708. `django/contrib/gis/gdal/geometries.py:171:5` · staticmethod · `django.contrib.gis.gdal.geometries.OGRGeometry.from_json`
1709. `django/contrib/gis/gdal/geometries.py:317:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.get_curve_geometry`
1710. `django/contrib/gis/gdal/geometries.py:313:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.get_linear_geometry`
1711. `django/contrib/gis/gdal/geometries.py:506:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.intersects`
1712. `django/contrib/gis/gdal/geometries.py:283:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.set_3d`
1713. `django/contrib/gis/gdal/geometries.py:297:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.set_measured`
1714. `django/contrib/gis/gdal/geometries.py:465:5` · method · `django.contrib.gis.gdal.geometries.OGRGeometry.transform`
1715. `django/contrib/gis/gdal/geomtype.py:81:5` · method · `django.contrib.gis.gdal.geomtype.OGRGeomType.__init__`
1716. `django/contrib/gis/gdal/geomtype.py:140:5` · method · `django.contrib.gis.gdal.geomtype.OGRGeomType.to_multi`
1717. `django/contrib/gis/gdal/layer.py:27:5` · method · `django.contrib.gis.gdal.layer.Layer.__init__`
1718. `django/contrib/gis/gdal/layer.py:178:5` · method · `django.contrib.gis.gdal.layer.Layer._get_spatial_filter`
1719. `django/contrib/gis/gdal/layer.py:75:5` · method · `django.contrib.gis.gdal.layer.Layer._make_feature`
1720. `django/contrib/gis/gdal/layer.py:184:5` · method · `django.contrib.gis.gdal.layer.Layer._set_spatial_filter`
1721. `django/contrib/gis/gdal/layer.py:205:5` · method · `django.contrib.gis.gdal.layer.Layer.get_fields`
1722. `django/contrib/gis/gdal/layer.py:214:5` · method · `django.contrib.gis.gdal.layer.Layer.get_geoms`
1723. `django/contrib/gis/gdal/layer.py:226:5` · method · `django.contrib.gis.gdal.layer.Layer.test_capability`
1724. `django/contrib/gis/gdal/libgdal.py:127:1` · function · `django.contrib.gis.gdal.libgdal.err_handler`
1725. `django/contrib/gis/gdal/libgdal.py:134:1` · function · `django.contrib.gis.gdal.libgdal.function`
1726. `django/contrib/gis/gdal/libgdal.py:107:1` · function · `django.contrib.gis.gdal.libgdal.gdal_full_version`
1727. `django/contrib/gis/gdal/libgdal.py:102:1` · function · `django.contrib.gis.gdal.libgdal.gdal_version`
1728. `django/contrib/gis/gdal/libgdal.py:112:1` · function · `django.contrib.gis.gdal.libgdal.gdal_version_info`
1729. `django/contrib/gis/gdal/libgdal.py:83:1` · function · `django.contrib.gis.gdal.libgdal.std_call`
1730. `django/contrib/gis/gdal/prototypes/errcheck.py:108:1` · function · `django.contrib.gis.gdal.prototypes.errcheck.check_arg_errcode`
1731. `django/contrib/gis/gdal/prototypes/errcheck.py:25:1` · function · `django.contrib.gis.gdal.prototypes.errcheck.check_const_string`
1732. `django/contrib/gis/gdal/prototypes/errcheck.py:117:1` · function · `django.contrib.gis.gdal.prototypes.errcheck.check_errcode`
1733. `django/contrib/gis/gdal/prototypes/errcheck.py:76:1` · function · `django.contrib.gis.gdal.prototypes.errcheck.check_geom`
1734. `django/contrib/gis/gdal/prototypes/errcheck.py:124:1` · function · `django.contrib.gis.gdal.prototypes.errcheck.check_pointer`
1735. `django/contrib/gis/gdal/prototypes/errcheck.py:97:1` · function · `django.contrib.gis.gdal.prototypes.errcheck.check_srs`
1736. `django/contrib/gis/gdal/prototypes/errcheck.py:134:1` · function · `django.contrib.gis.gdal.prototypes.errcheck.check_str_arg`
1737. `django/contrib/gis/gdal/prototypes/generation.py:26:1` · function · `django.contrib.gis.gdal.prototypes.generation.bool_output`
1738. `django/contrib/gis/gdal/prototypes/generation.py:172:1` · function · `django.contrib.gis.gdal.prototypes.generation.chararray_output`
1739. `django/contrib/gis/gdal/prototypes/generation.py:98:1` · function · `django.contrib.gis.gdal.prototypes.generation.const_string_output`
1740. `django/contrib/gis/gdal/prototypes/generation.py:35:1` · function · `django.contrib.gis.gdal.prototypes.generation.double_output`
1741. `django/contrib/gis/gdal/prototypes/generation.py:46:1` · function · `django.contrib.gis.gdal.prototypes.generation.geom_output`
1742. `django/contrib/gis/gdal/prototypes/generation.py:79:1` · function · `django.contrib.gis.gdal.prototypes.generation.int64_output`
1743. `django/contrib/gis/gdal/prototypes/generation.py:70:1` · function · `django.contrib.gis.gdal.prototypes.generation.int_output`
1744. `django/contrib/gis/gdal/prototypes/generation.py:86:1` · function · `django.contrib.gis.gdal.prototypes.generation.srs_output`
1745. `django/contrib/gis/gdal/prototypes/generation.py:145:1` · function · `django.contrib.gis.gdal.prototypes.generation.void_output`
1746. `django/contrib/gis/gdal/prototypes/generation.py:163:1` · function · `django.contrib.gis.gdal.prototypes.generation.voidptr_output`
1747. `django/contrib/gis/gdal/prototypes/geom.py:19:1` · function · `django.contrib.gis.gdal.prototypes.geom.env_func`
1748. `django/contrib/gis/gdal/prototypes/geom.py:27:1` · function · `django.contrib.gis.gdal.prototypes.geom.pnt_func`
1749. `django/contrib/gis/gdal/prototypes/geom.py:32:1` · function · `django.contrib.gis.gdal.prototypes.geom.topology_func`
1750. `django/contrib/gis/gdal/prototypes/srs.py:15:1` · function · `django.contrib.gis.gdal.prototypes.srs.srs_double`
1751. `django/contrib/gis/gdal/prototypes/srs.py:23:1` · function · `django.contrib.gis.gdal.prototypes.srs.units_func`
1752. `django/contrib/gis/gdal/raster/band.py:258:5` · method · `django.contrib.gis.gdal.raster.band.BandList.__init__`
1753. `django/contrib/gis/gdal/raster/band.py:22:5` · method · `django.contrib.gis.gdal.raster.band.GDALBand.__init__`
1754. `django/contrib/gis/gdal/raster/band.py:26:5` · method · `django.contrib.gis.gdal.raster.band.GDALBand._flush`
1755. `django/contrib/gis/gdal/raster/band.py:181:5` · method · `django.contrib.gis.gdal.raster.band.GDALBand.color_interp`
1756. `django/contrib/gis/gdal/raster/band.py:188:5` · method · `django.contrib.gis.gdal.raster.band.GDALBand.data`
1757. `django/contrib/gis/gdal/raster/band.py:172:5` · method · `django.contrib.gis.gdal.raster.band.GDALBand.datatype`
1758. `django/contrib/gis/gdal/raster/band.py:64:5` · method · `django.contrib.gis.gdal.raster.band.GDALBand.statistics`
1759. `django/contrib/gis/gdal/raster/source.py:77:5` · method · `django.contrib.gis.gdal.raster.source.GDALRaster.__init__`
1760. `django/contrib/gis/gdal/raster/source.py:229:5` · method · `django.contrib.gis.gdal.raster.source.GDALRaster._flush`
1761. `django/contrib/gis/gdal/raster/source.py:461:5` · method · `django.contrib.gis.gdal.raster.source.GDALRaster.clone`
1762. `django/contrib/gis/gdal/raster/source.py:42:5` · method · `django.contrib.gis.gdal.raster.source.TransformPoint.__init__`
1763. `django/contrib/gis/gdal/srs.py:351:5` · method · `django.contrib.gis.gdal.srs.CoordTransform.__init__`
1764. `django/contrib/gis/gdal/srs.py:54:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.__init__`
1765. `django/contrib/gis/gdal/srs.py:147:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.attr_value`
1766. `django/contrib/gis/gdal/srs.py:162:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.auth_code`
1767. `django/contrib/gis/gdal/srs.py:156:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.auth_name`
1768. `django/contrib/gis/gdal/srs.py:168:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.clone`
1769. `django/contrib/gis/gdal/srs.py:172:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.from_esri`
1770. `django/contrib/gis/gdal/srs.py:176:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.identify_epsg`
1771. `django/contrib/gis/gdal/srs.py:299:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.import_epsg`
1772. `django/contrib/gis/gdal/srs.py:303:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.import_proj`
1773. `django/contrib/gis/gdal/srs.py:307:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.import_user_input`
1774. `django/contrib/gis/gdal/srs.py:311:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.import_wkt`
1775. `django/contrib/gis/gdal/srs.py:315:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.import_xml`
1776. `django/contrib/gis/gdal/srs.py:183:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.to_esri`
1777. `django/contrib/gis/gdal/srs.py:187:5` · method · `django.contrib.gis.gdal.srs.SpatialReference.validate`
1778. `django/contrib/gis/geoip2.py:72:5` · method · `django.contrib.gis.geoip2.GeoIP2.__init__`
1779. `django/contrib/gis/geoip2.py:166:5` · method · `django.contrib.gis.geoip2.GeoIP2.city`
1780. `django/contrib/gis/geoip2.py:202:5` · method · `django.contrib.gis.geoip2.GeoIP2.country`
1781. `django/contrib/gis/geoip2.py:194:5` · method · `django.contrib.gis.geoip2.GeoIP2.country_code`
1782. `django/contrib/gis/geoip2.py:198:5` · method · `django.contrib.gis.geoip2.GeoIP2.country_name`
1783. `django/contrib/gis/geoip2.py:236:5` · method · `django.contrib.gis.geoip2.GeoIP2.geos`
1784. `django/contrib/gis/geoip2.py:231:5` · method · `django.contrib.gis.geoip2.GeoIP2.lat_lon`
1785. `django/contrib/gis/geoip2.py:226:5` · method · `django.contrib.gis.geoip2.GeoIP2.lon_lat`
1786. `django/contrib/gis/geoip2.py:244:5` · classmethod · `django.contrib.gis.geoip2.GeoIP2.open`
1787. `django/contrib/gis/geos/collections.py:48:5` · method · `django.contrib.gis.geos.collections.GeometryCollection._create_collection`
1788. `django/contrib/gis/geos/collections.py:63:5` · method · `django.contrib.gis.geos.collections.GeometryCollection._get_single_external`
1789. `django/contrib/gis/geos/collections.py:60:5` · method · `django.contrib.gis.geos.collections.GeometryCollection._get_single_internal`
1790. `django/contrib/gis/geos/collections.py:70:5` · method · `django.contrib.gis.geos.collections.GeometryCollection._set_list`
1791. `django/contrib/gis/geos/coordseq.py:21:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.__init__`
1792. `django/contrib/gis/geos/coordseq.py:75:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._checkdim`
1793. `django/contrib/gis/geos/coordseq.py:70:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._checkindex`
1794. `django/contrib/gis/geos/coordseq.py:102:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._get_point_2d`
1795. `django/contrib/gis/geos/coordseq.py:105:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._get_point_3d`
1796. `django/contrib/gis/geos/coordseq.py:80:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._get_x`
1797. `django/contrib/gis/geos/coordseq.py:83:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._get_y`
1798. `django/contrib/gis/geos/coordseq.py:86:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._get_z`
1799. `django/contrib/gis/geos/coordseq.py:108:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._set_point_2d`
1800. `django/contrib/gis/geos/coordseq.py:113:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._set_point_3d`
1801. `django/contrib/gis/geos/coordseq.py:89:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._set_x`
1802. `django/contrib/gis/geos/coordseq.py:92:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._set_y`
1803. `django/contrib/gis/geos/coordseq.py:95:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq._set_z`
1804. `django/contrib/gis/geos/coordseq.py:120:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.getOrdinate`
1805. `django/contrib/gis/geos/coordseq.py:132:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.getX`
1806. `django/contrib/gis/geos/coordseq.py:140:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.getY`
1807. `django/contrib/gis/geos/coordseq.py:148:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.getZ`
1808. `django/contrib/gis/geos/coordseq.py:126:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.setOrdinate`
1809. `django/contrib/gis/geos/coordseq.py:136:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.setX`
1810. `django/contrib/gis/geos/coordseq.py:144:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.setY`
1811. `django/contrib/gis/geos/coordseq.py:152:5` · method · `django.contrib.gis.geos.coordseq.GEOSCoordSeq.setZ`
1812. `django/contrib/gis/geos/factory.py:4:1` · function · `django.contrib.gis.geos.factory.fromfile`
1813. `django/contrib/gis/geos/geometry.py:30:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.__init__`
1814. `django/contrib/gis/geos/geometry.py:97:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase._from_pickle_wkb`
1815. `django/contrib/gis/geos/geometry.py:116:5` · classmethod · `django.contrib.gis.geos.geometry.GEOSGeometryBase._from_wkb`
1816. `django/contrib/gis/geos/geometry.py:137:5` · staticmethod · `django.contrib.gis.geos.geometry.GEOSGeometryBase._from_wkt`
1817. `django/contrib/gis/geos/geometry.py:62:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase._post_init`
1818. `django/contrib/gis/geos/geometry.py:94:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase._to_pickle_wkb`
1819. `django/contrib/gis/geos/geometry.py:281:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.contains`
1820. `django/contrib/gis/geos/geometry.py:285:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.covers`
1821. `django/contrib/gis/geos/geometry.py:293:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.crosses`
1822. `django/contrib/gis/geos/geometry.py:301:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.disjoint`
1823. `django/contrib/gis/geos/geometry.py:308:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.equals`
1824. `django/contrib/gis/geos/geometry.py:315:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.equals_exact`
1825. `django/contrib/gis/geos/geometry.py:322:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.equals_identical`
1826. `django/contrib/gis/geos/geometry.py:120:5` · staticmethod · `django.contrib.gis.geos.geometry.GEOSGeometryBase.from_ewkt`
1827. `django/contrib/gis/geos/geometry.py:141:5` · classmethod · `django.contrib.gis.geos.geometry.GEOSGeometryBase.from_gml`
1828. `django/contrib/gis/geos/geometry.py:332:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.intersects`
1829. `django/contrib/gis/geos/geometry.py:237:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.make_valid`
1830. `django/contrib/gis/geos/geometry.py:225:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.normalize`
1831. `django/contrib/gis/geos/geometry.py:336:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.overlaps`
1832. `django/contrib/gis/geos/geometry.py:343:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.relate_pattern`
1833. `django/contrib/gis/geos/geometry.py:352:5` · method · `django.contrib.gis.geos.geometry.GEOSGeometryBase.touches`
1834. `django/contrib/gis/geos/io.py:20:5` · method · `django.contrib.gis.geos.io.WKBReader.read`
1835. `django/contrib/gis/geos/io.py:26:5` · method · `django.contrib.gis.geos.io.WKTReader.read`
1836. `django/contrib/gis/geos/libgeos.py:94:1` · function · `django.contrib.gis.geos.libgeos.error_h`
1837. `django/contrib/gis/geos/libgeos.py:168:1` · function · `django.contrib.gis.geos.libgeos.geos_version`
1838. `django/contrib/gis/geos/libgeos.py:173:1` · function · `django.contrib.gis.geos.libgeos.geos_version_tuple`
1839. `django/contrib/gis/geos/libgeos.py:22:1` · function · `django.contrib.gis.geos.libgeos.load_geos`
1840. `django/contrib/gis/geos/libgeos.py:80:1` · function · `django.contrib.gis.geos.libgeos.notice_h`
1841. `django/contrib/gis/geos/linestring.py:137:5` · method · `django.contrib.gis.geos.linestring.LineString._checkdim`
1842. `django/contrib/gis/geos/linestring.py:108:5` · method · `django.contrib.gis.geos.linestring.LineString._get_single_external`
1843. `django/contrib/gis/geos/linestring.py:149:5` · method · `django.contrib.gis.geos.linestring.LineString._listarr`
1844. `django/contrib/gis/geos/linestring.py:113:5` · method · `django.contrib.gis.geos.linestring.LineString._set_list`
1845. `django/contrib/gis/geos/linestring.py:134:5` · method · `django.contrib.gis.geos.linestring.LineString._set_single`
1846. `django/contrib/gis/geos/mutable_list.py:287:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin._assign_extended_slice`
1847. `django/contrib/gis/geos/mutable_list.py:264:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin._assign_extended_slice_rebuild`
1848. `django/contrib/gis/geos/mutable_list.py:300:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin._assign_simple_slice`
1849. `django/contrib/gis/geos/mutable_list.py:240:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin._check_allowed`
1850. `django/contrib/gis/geos/mutable_list.py:232:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin._checkindex`
1851. `django/contrib/gis/geos/mutable_list.py:221:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin._rebuild`
1852. `django/contrib/gis/geos/mutable_list.py:229:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin._set_single_rebuild`
1853. `django/contrib/gis/geos/mutable_list.py:245:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin._set_slice`
1854. `django/contrib/gis/geos/mutable_list.py:188:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin.append`
1855. `django/contrib/gis/geos/mutable_list.py:172:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin.count`
1856. `django/contrib/gis/geos/mutable_list.py:192:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin.extend`
1857. `django/contrib/gis/geos/mutable_list.py:180:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin.index`
1858. `django/contrib/gis/geos/mutable_list.py:196:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin.insert`
1859. `django/contrib/gis/geos/mutable_list.py:208:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin.remove`
1860. `django/contrib/gis/geos/mutable_list.py:212:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin.reverse`
1861. `django/contrib/gis/geos/mutable_list.py:216:5` · method · `django.contrib.gis.geos.mutable_list.ListMixin.sort`
1862. `django/contrib/gis/geos/point.py:14:5` · method · `django.contrib.gis.geos.point.Point.__init__`
1863. `django/contrib/gis/geos/point.py:55:5` · classmethod · `django.contrib.gis.geos.point.Point._create_empty`
1864. `django/contrib/gis/geos/point.py:59:5` · classmethod · `django.contrib.gis.geos.point.Point._create_point`
1865. `django/contrib/gis/geos/point.py:46:5` · method · `django.contrib.gis.geos.point.Point._from_pickle_wkb`
1866. `django/contrib/gis/geos/point.py:49:5` · method · `django.contrib.gis.geos.point.Point._ogr_ptr`
1867. `django/contrib/gis/geos/point.py:78:5` · method · `django.contrib.gis.geos.point.Point._set_list`
1868. `django/contrib/gis/geos/point.py:91:5` · method · `django.contrib.gis.geos.point.Point._set_single`
1869. `django/contrib/gis/geos/point.py:43:5` · method · `django.contrib.gis.geos.point.Point._to_pickle_wkb`
1870. `django/contrib/gis/geos/polygon.py:95:5` · method · `django.contrib.gis.geos.polygon.Polygon._clone`
1871. `django/contrib/gis/geos/polygon.py:101:5` · method · `django.contrib.gis.geos.polygon.Polygon._construct_ring`
1872. `django/contrib/gis/geos/polygon.py:70:5` · method · `django.contrib.gis.geos.polygon.Polygon._create_polygon`
1873. `django/contrib/gis/geos/polygon.py:160:5` · method · `django.contrib.gis.geos.polygon.Polygon._get_ext_ring`
1874. `django/contrib/gis/geos/polygon.py:145:5` · method · `django.contrib.gis.geos.polygon.Polygon._get_single_external`
1875. `django/contrib/gis/geos/polygon.py:127:5` · method · `django.contrib.gis.geos.polygon.Polygon._get_single_internal`
1876. `django/contrib/gis/geos/polygon.py:164:5` · method · `django.contrib.gis.geos.polygon.Polygon._set_ext_ring`
1877. `django/contrib/gis/geos/polygon.py:117:5` · method · `django.contrib.gis.geos.polygon.Polygon._set_list`
1878. `django/contrib/gis/geos/polygon.py:58:5` · classmethod · `django.contrib.gis.geos.polygon.Polygon.from_bbox`
1879. `django/contrib/gis/geos/prepared.py:15:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.__init__`
1880. `django/contrib/gis/geos/prepared.py:26:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.contains`
1881. `django/contrib/gis/geos/prepared.py:29:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.contains_properly`
1882. `django/contrib/gis/geos/prepared.py:32:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.covers`
1883. `django/contrib/gis/geos/prepared.py:38:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.crosses`
1884. `django/contrib/gis/geos/prepared.py:41:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.disjoint`
1885. `django/contrib/gis/geos/prepared.py:35:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.intersects`
1886. `django/contrib/gis/geos/prepared.py:44:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.overlaps`
1887. `django/contrib/gis/geos/prepared.py:47:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.touches`
1888. `django/contrib/gis/geos/prepared.py:50:5` · method · `django.contrib.gis.geos.prepared.PreparedGeometry.within`
1889. `django/contrib/gis/geos/prototypes/coordseq.py:16:1` · function · `django.contrib.gis.geos.prototypes.coordseq.check_cs_get`
1890. `django/contrib/gis/geos/prototypes/coordseq.py:8:1` · function · `django.contrib.gis.geos.prototypes.coordseq.check_cs_op`
1891. `django/contrib/gis/geos/prototypes/coordseq.py:61:5` · staticmethod · `django.contrib.gis.geos.prototypes.coordseq.CsOutput.errcheck`
1892. `django/contrib/gis/geos/prototypes/errcheck.py:21:1` · function · `django.contrib.gis.geos.prototypes.errcheck.check_dbl`
1893. `django/contrib/gis/geos/prototypes/errcheck.py:30:1` · function · `django.contrib.gis.geos.prototypes.errcheck.check_geom`
1894. `django/contrib/gis/geos/prototypes/errcheck.py:40:1` · function · `django.contrib.gis.geos.prototypes.errcheck.check_minus_one`
1895. `django/contrib/gis/geos/prototypes/errcheck.py:50:1` · function · `django.contrib.gis.geos.prototypes.errcheck.check_predicate`
1896. `django/contrib/gis/geos/prototypes/errcheck.py:62:1` · function · `django.contrib.gis.geos.prototypes.errcheck.check_sized_string`
1897. `django/contrib/gis/geos/prototypes/errcheck.py:81:1` · function · `django.contrib.gis.geos.prototypes.errcheck.check_string`
1898. `django/contrib/gis/geos/prototypes/errcheck.py:16:1` · function · `django.contrib.gis.geos.prototypes.errcheck.last_arg_byref`
1899. `django/contrib/gis/geos/prototypes/io.py:182:1` · function · `django.contrib.gis.geos.prototypes.io.default_trim_value`
1900. `django/contrib/gis/geos/prototypes/io.py:363:1` · function · `django.contrib.gis.geos.prototypes.io.ewkb_w`
1901. `django/contrib/gis/geos/prototypes/io.py:350:1` · function · `django.contrib.gis.geos.prototypes.io.wkb_r`
1902. `django/contrib/gis/geos/prototypes/io.py:355:1` · function · `django.contrib.gis.geos.prototypes.io.wkb_w`
1903. `django/contrib/gis/geos/prototypes/io.py:335:1` · function · `django.contrib.gis.geos.prototypes.io.wkt_r`
1904. `django/contrib/gis/geos/prototypes/io.py:340:1` · function · `django.contrib.gis.geos.prototypes.io.wkt_w`
1905. `django/contrib/gis/geos/prototypes/io.py:138:5` · method · `django.contrib.gis.geos.prototypes.io.IOBase.__init__`
1906. `django/contrib/gis/geos/prototypes/io.py:253:5` · method · `django.contrib.gis.geos.prototypes.io.WKBWriter.__init__`
1907. `django/contrib/gis/geos/prototypes/io.py:285:5` · method · `django.contrib.gis.geos.prototypes.io.WKBWriter._get_byteorder`
1908. `django/contrib/gis/geos/prototypes/io.py:257:5` · method · `django.contrib.gis.geos.prototypes.io.WKBWriter._handle_empty_point`
1909. `django/contrib/gis/geos/prototypes/io.py:288:5` · method · `django.contrib.gis.geos.prototypes.io.WKBWriter._set_byteorder`
1910. `django/contrib/gis/geos/prototypes/io.py:270:5` · method · `django.contrib.gis.geos.prototypes.io.WKBWriter.write`
1911. `django/contrib/gis/geos/prototypes/io.py:276:5` · method · `django.contrib.gis.geos.prototypes.io.WKBWriter.write_hex`
1912. `django/contrib/gis/geos/prototypes/io.py:200:5` · method · `django.contrib.gis.geos.prototypes.io.WKTWriter.__init__`
1913. `django/contrib/gis/geos/prototypes/io.py:208:5` · method · `django.contrib.gis.geos.prototypes.io.WKTWriter.write`
1914. `django/contrib/gis/geos/prototypes/io.py:168:5` · method · `django.contrib.gis.geos.prototypes.io._WKBReader.read`
1915. `django/contrib/gis/geos/prototypes/io.py:157:5` · method · `django.contrib.gis.geos.prototypes.io._WKTReader.read`
1916. `django/contrib/gis/geos/prototypes/threadsafe.py:13:5` · method · `django.contrib.gis.geos.prototypes.threadsafe.GEOSContextHandle.__init__`
1917. `django/contrib/gis/geos/prototypes/threadsafe.py:34:5` · method · `django.contrib.gis.geos.prototypes.threadsafe.GEOSFunc.__init__`
1918. `django/contrib/gis/geos/prototypes/threadsafe.py:53:5` · method · `django.contrib.gis.geos.prototypes.threadsafe.GEOSFunc._get_argtypes`
1919. `django/contrib/gis/geos/prototypes/threadsafe.py:71:5` · method · `django.contrib.gis.geos.prototypes.threadsafe.GEOSFunc._get_errcheck`
1920. `django/contrib/gis/geos/prototypes/threadsafe.py:62:5` · method · `django.contrib.gis.geos.prototypes.threadsafe.GEOSFunc._get_restype`
1921. `django/contrib/gis/geos/prototypes/threadsafe.py:56:5` · method · `django.contrib.gis.geos.prototypes.threadsafe.GEOSFunc._set_argtypes`
1922. `django/contrib/gis/geos/prototypes/threadsafe.py:74:5` · method · `django.contrib.gis.geos.prototypes.threadsafe.GEOSFunc._set_errcheck`
1923. `django/contrib/gis/geos/prototypes/threadsafe.py:65:5` · method · `django.contrib.gis.geos.prototypes.threadsafe.GEOSFunc._set_restype`
1924. `django/contrib/gis/management/commands/inspectdb.py:7:5` · method · `django.contrib.gis.management.commands.inspectdb.Command.get_field_type`
1925. `django/contrib/gis/management/commands/ogrinspect.py:44:5` · method · `django.contrib.gis.management.commands.ogrinspect.Command.add_arguments`
1926. `django/contrib/gis/measure.py:48:1` · function · `django.contrib.gis.measure.pretty_name`
1927. `django/contrib/gis/measure.py:65:5` · method · `django.contrib.gis.measure.MeasureBase._get_standard`
1928. `django/contrib/gis/measure.py:68:5` · method · `django.contrib.gis.measure.MeasureBase._set_standard`
1929. `django/contrib/gis/measure.py:201:5` · method · `django.contrib.gis.measure.MeasureBase.default_units`
1930. `django/contrib/gis/measure.py:232:5` · classmethod · `django.contrib.gis.measure.MeasureBase.unit_attname`
1931. `django/contrib/gis/serializers/geojson.py:13:5` · method · `django.contrib.gis.serializers.geojson.Serializer._init_options`
1932. `django/contrib/gis/serializers/geojson.py:30:5` · method · `django.contrib.gis.serializers.geojson.Serializer.end_serialization`
1933. `django/contrib/gis/serializers/geojson.py:43:5` · method · `django.contrib.gis.serializers.geojson.Serializer.get_dump_object`
1934. `django/contrib/gis/serializers/geojson.py:68:5` · method · `django.contrib.gis.serializers.geojson.Serializer.handle_field`
1935. `django/contrib/gis/serializers/geojson.py:33:5` · method · `django.contrib.gis.serializers.geojson.Serializer.start_object`
1936. `django/contrib/gis/serializers/geojson.py:25:5` · method · `django.contrib.gis.serializers.geojson.Serializer.start_serialization`
1937. `django/contrib/gis/shortcuts.py:15:1` · function · `django.contrib.gis.shortcuts.compress_kml`
1938. `django/contrib/gis/sitemaps/kml.py:15:5` · method · `django.contrib.gis.sitemaps.kml.KMLSitemap.__init__`
1939. `django/contrib/gis/sitemaps/kml.py:20:5` · method · `django.contrib.gis.sitemaps.kml.KMLSitemap._build_kml_sources`
1940. `django/contrib/gis/sitemaps/kml.py:53:5` · method · `django.contrib.gis.sitemaps.kml.KMLSitemap.get_urls`
1941. `django/contrib/gis/sitemaps/kml.py:66:5` · method · `django.contrib.gis.sitemaps.kml.KMLSitemap.location`
1942. `django/contrib/gis/utils/layermapping.py:97:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.__init__`
1943. `django/contrib/gis/utils/layermapping.py:180:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.check_fid_range`
1944. `django/contrib/gis/utils/layermapping.py:192:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.check_layer`
1945. `django/contrib/gis/utils/layermapping.py:309:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.check_srs`
1946. `django/contrib/gis/utils/layermapping.py:327:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.check_unique`
1947. `django/contrib/gis/utils/layermapping.py:518:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.coord_transform`
1948. `django/contrib/gis/utils/layermapping.py:344:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.feature_kwargs`
1949. `django/contrib/gis/utils/layermapping.py:536:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.geometry_field`
1950. `django/contrib/gis/utils/layermapping.py:543:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.make_multi`
1951. `django/contrib/gis/utils/layermapping.py:377:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.unique_kwargs`
1952. `django/contrib/gis/utils/layermapping.py:461:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.verify_fk`
1953. `django/contrib/gis/utils/layermapping.py:486:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.verify_geom`
1954. `django/contrib/gis/utils/layermapping.py:389:5` · method · `django.contrib.gis.utils.layermapping.LayerMapping.verify_ogr_field`
1955. `django/contrib/gis/utils/ogrinfo.py:11:1` · function · `django.contrib.gis.utils.ogrinfo.ogrinfo`
1956. `django/contrib/gis/utils/ogrinspect.py:130:1` · function · `django.contrib.gis.utils.ogrinspect._ogrinspect`
1957. `django/contrib/gis/utils/ogrinspect.py:19:1` · function · `django.contrib.gis.utils.ogrinspect.mapping`
1958. `django/contrib/gis/utils/srs.py:5:1` · function · `django.contrib.gis.utils.srs.add_srs_entry`
1959. `django/contrib/gis/views.py:5:1` · function · `django.contrib.gis.views.feed`
1960. `django/contrib/humanize/templatetags/humanize.py:296:5` · classmethod · `django.contrib.humanize.templatetags.humanize.NaturalTimeFormatter.string_for`
1961. `django/contrib/messages/api.py:22:1` · function · `django.contrib.messages.api.add_message`
1962. `django/contrib/messages/api.py:75:1` · function · `django.contrib.messages.api.debug`
1963. `django/contrib/messages/api.py:119:1` · function · `django.contrib.messages.api.error`
1964. `django/contrib/messages/api.py:51:1` · function · `django.contrib.messages.api.get_level`
1965. `django/contrib/messages/api.py:43:1` · function · `django.contrib.messages.api.get_messages`
1966. `django/contrib/messages/api.py:86:1` · function · `django.contrib.messages.api.info`
1967. `django/contrib/messages/api.py:62:1` · function · `django.contrib.messages.api.set_level`
1968. `django/contrib/messages/api.py:97:1` · function · `django.contrib.messages.api.success`
1969. `django/contrib/messages/api.py:108:1` · function · `django.contrib.messages.api.warning`
1970. `django/contrib/messages/apps.py:18:5` · method · `django.contrib.messages.apps.MessagesConfig.ready`
1971. `django/contrib/messages/context_processors.py:5:1` · function · `django.contrib.messages.context_processors.messages`
1972. `django/contrib/messages/middleware.py:11:5` · method · `django.contrib.messages.middleware.MessageMiddleware.process_request`
1973. `django/contrib/messages/middleware.py:14:5` · method · `django.contrib.messages.middleware.MessageMiddleware.process_response`
1974. `django/contrib/messages/storage/__init__.py:5:1` · function · `django.contrib.messages.storage.default_storage`
1975. `django/contrib/messages/storage/base.py:160:5` · method · `django.contrib.messages.storage.base.BaseStorage._get_level`
1976. `django/contrib/messages/storage/base.py:121:5` · method · `django.contrib.messages.storage.base.BaseStorage._prepare_messages`
1977. `django/contrib/messages/storage/base.py:171:5` · method · `django.contrib.messages.storage.base.BaseStorage._set_level`
1978. `django/contrib/messages/storage/base.py:142:5` · method · `django.contrib.messages.storage.base.BaseStorage.add`
1979. `django/contrib/messages/storage/base.py:128:5` · method · `django.contrib.messages.storage.base.BaseStorage.update`
1980. `django/contrib/messages/storage/base.py:15:5` · method · `django.contrib.messages.storage.base.Message.__init__`
1981. `django/contrib/messages/storage/cookie.py:217:1` · function · `django.contrib.messages.storage.cookie.bisect_keep_left`
1982. `django/contrib/messages/storage/cookie.py:234:1` · function · `django.contrib.messages.storage.cookie.bisect_keep_right`
1983. `django/contrib/messages/storage/cookie.py:198:5` · method · `django.contrib.messages.storage.cookie.CookieStorage._decode`
1984. `django/contrib/messages/storage/cookie.py:188:5` · method · `django.contrib.messages.storage.cookie.CookieStorage._encode`
1985. `django/contrib/messages/storage/cookie.py:175:5` · method · `django.contrib.messages.storage.cookie.CookieStorage._encode_parts`
1986. `django/contrib/messages/storage/cookie.py:109:5` · method · `django.contrib.messages.storage.cookie.CookieStorage._update_cookie`
1987. `django/contrib/messages/storage/cookie.py:34:5` · method · `django.contrib.messages.storage.cookie.MessageDecoder.process_messages`
1988. `django/contrib/messages/storage/cookie.py:18:5` · method · `django.contrib.messages.storage.cookie.MessageEncoder.default`
1989. `django/contrib/messages/storage/cookie.py:63:5` · method · `django.contrib.messages.storage.cookie.MessagePartGatherSerializer.dumps`
1990. `django/contrib/messages/storage/cookie.py:51:5` · method · `django.contrib.messages.storage.cookie.MessagePartSerializer.dumps`
1991. `django/contrib/messages/storage/cookie.py:72:5` · method · `django.contrib.messages.storage.cookie.MessageSerializer.loads`
1992. `django/contrib/messages/storage/session.py:49:5` · method · `django.contrib.messages.storage.session.SessionStorage.deserialize_messages`
1993. `django/contrib/messages/storage/session.py:45:5` · method · `django.contrib.messages.storage.session.SessionStorage.serialize_messages`
1994. `django/contrib/messages/utils.py:5:1` · function · `django.contrib.messages.utils.get_level_tags`
1995. `django/contrib/messages/views.py:11:5` · method · `django.contrib.messages.views.SuccessMessageMixin.form_valid`
1996. `django/contrib/messages/views.py:18:5` · method · `django.contrib.messages.views.SuccessMessageMixin.get_success_message`
1997. `django/contrib/postgres/aggregates/mixins.py:37:5` · method · `django.contrib.postgres.aggregates.mixins.OrderableAggMixin.as_sql`
1998. `django/contrib/postgres/aggregates/mixins.py:30:5` · method · `django.contrib.postgres.aggregates.mixins.OrderableAggMixin.get_source_expressions`
1999. `django/contrib/postgres/aggregates/mixins.py:33:5` · method · `django.contrib.postgres.aggregates.mixins.OrderableAggMixin.set_source_expressions`
2000. `django/contrib/postgres/aggregates/statistics.py:35:5` · method · `django.contrib.postgres.aggregates.statistics.CovarPop.__init__`
2001. `django/contrib/postgres/aggregates/statistics.py:22:5` · method · `django.contrib.postgres.aggregates.statistics.StatAggregate.__init__`
2002. `django/contrib/postgres/apps.py:56:5` · method · `django.contrib.postgres.apps.PostgresConfig.ready`
2003. `django/contrib/postgres/constraints.py:79:5` · method · `django.contrib.postgres.constraints.ExclusionConstraint._check`
2004. `django/contrib/postgres/constraints.py:87:5` · method · `django.contrib.postgres.constraints.ExclusionConstraint._get_condition_sql`
2005. `django/contrib/postgres/constraints.py:69:5` · method · `django.contrib.postgres.constraints.ExclusionConstraint._get_expressions`
2006. `django/contrib/postgres/constraints.py:94:5` · method · `django.contrib.postgres.constraints.ExclusionConstraint.constraint_sql`
2007. `django/contrib/postgres/constraints.py:116:5` · method · `django.contrib.postgres.constraints.ExclusionConstraint.create_sql`
2008. `django/contrib/postgres/constraints.py:130:5` · method · `django.contrib.postgres.constraints.ExclusionConstraint.deconstruct`
2009. `django/contrib/postgres/constraints.py:123:5` · method · `django.contrib.postgres.constraints.ExclusionConstraint.remove_sql`
2010. `django/contrib/postgres/fields/array.py:56:5` · classmethod · `django.contrib.postgres.fields.array.ArrayField._choices_is_value`
2011. `django/contrib/postgres/fields/array.py:152:5` · method · `django.contrib.postgres.fields.array.ArrayField._from_db_value`
2012. `django/contrib/postgres/fields/array.py:113:5` · method · `django.contrib.postgres.fields.array.ArrayField.cast_db_type`
2013. `django/contrib/postgres/fields/array.py:117:5` · method · `django.contrib.postgres.fields.array.ArrayField.db_parameters`
2014. `django/contrib/postgres/fields/array.py:109:5` · method · `django.contrib.postgres.fields.array.ArrayField.db_type`
2015. `django/contrib/postgres/fields/array.py:133:5` · method · `django.contrib.postgres.fields.array.ArrayField.deconstruct`
2016. `django/contrib/postgres/fields/array.py:125:5` · method · `django.contrib.postgres.fields.array.ArrayField.get_db_prep_value`
2017. `django/contrib/postgres/fields/array.py:122:5` · method · `django.contrib.postgres.fields.array.ArrayField.get_placeholder`
2018. `django/contrib/postgres/fields/array.py:173:5` · method · `django.contrib.postgres.fields.array.ArrayField.get_transform`
2019. `django/contrib/postgres/fields/array.py:213:5` · method · `django.contrib.postgres.fields.array.ArrayField.run_validators`
2020. `django/contrib/postgres/fields/array.py:101:5` · method · `django.contrib.postgres.fields.array.ArrayField.set_attributes_from_name`
2021. `django/contrib/postgres/fields/array.py:236:5` · method · `django.contrib.postgres.fields.array.ArrayField.slice_expression`
2022. `django/contrib/postgres/fields/array.py:145:5` · method · `django.contrib.postgres.fields.array.ArrayField.to_python`
2023. `django/contrib/postgres/fields/array.py:194:5` · method · `django.contrib.postgres.fields.array.ArrayField.validate`
2024. `django/contrib/postgres/fields/array.py:160:5` · method · `django.contrib.postgres.fields.array.ArrayField.value_to_string`
2025. `django/contrib/postgres/fields/array.py:310:5` · method · `django.contrib.postgres.fields.array.ArrayInLookup.get_prep_lookup`
2026. `django/contrib/postgres/fields/array.py:299:5` · method · `django.contrib.postgres.fields.array.ArrayLenTransform.as_sql`
2027. `django/contrib/postgres/fields/array.py:244:5` · method · `django.contrib.postgres.fields.array.ArrayRHSMixin.__init__`
2028. `django/contrib/postgres/fields/array.py:266:5` · method · `django.contrib.postgres.fields.array.ArrayRHSMixin._rhs_not_none_values`
2029. `django/contrib/postgres/fields/array.py:261:5` · method · `django.contrib.postgres.fields.array.ArrayRHSMixin.process_rhs`
2030. `django/contrib/postgres/fields/array.py:331:5` · method · `django.contrib.postgres.fields.array.IndexTransform.as_sql`
2031. `django/contrib/postgres/fields/hstore.py:56:5` · method · `django.contrib.postgres.fields.hstore.HStoreField.get_prep_value`
2032. `django/contrib/postgres/fields/hstore.py:24:5` · method · `django.contrib.postgres.fields.hstore.HStoreField.get_transform`
2033. `django/contrib/postgres/fields/hstore.py:40:5` · method · `django.contrib.postgres.fields.hstore.HStoreField.to_python`
2034. `django/contrib/postgres/fields/hstore.py:30:5` · method · `django.contrib.postgres.fields.hstore.HStoreField.validate`
2035. `django/contrib/postgres/fields/hstore.py:45:5` · method · `django.contrib.postgres.fields.hstore.HStoreField.value_to_string`
2036. `django/contrib/postgres/fields/hstore.py:88:5` · method · `django.contrib.postgres.fields.hstore.KeyTransform.as_sql`
2037. `django/contrib/postgres/fields/hstore.py:94:5` · method · `django.contrib.postgres.fields.hstore.KeyTransformFactory.__init__`
2038. `django/contrib/postgres/fields/ranges.py:160:5` · method · `django.contrib.postgres.fields.ranges.ContinuousRangeField.deconstruct`
2039. `django/contrib/postgres/fields/ranges.py:151:5` · method · `django.contrib.postgres.fields.ranges.ContinuousRangeField.get_prep_value`
2040. `django/contrib/postgres/fields/ranges.py:240:5` · method · `django.contrib.postgres.fields.ranges.DateTimeRangeContains.as_postgresql`
2041. `django/contrib/postgres/fields/ranges.py:233:5` · method · `django.contrib.postgres.fields.ranges.DateTimeRangeContains.process_rhs`
2042. `django/contrib/postgres/fields/ranges.py:32:5` · method · `django.contrib.postgres.fields.ranges.RangeBoundary.__init__`
2043. `django/contrib/postgres/fields/ranges.py:290:5` · method · `django.contrib.postgres.fields.ranges.RangeContainedBy.get_prep_lookup`
2044. `django/contrib/postgres/fields/ranges.py:282:5` · method · `django.contrib.postgres.fields.ranges.RangeContainedBy.process_lhs`
2045. `django/contrib/postgres/fields/ranges.py:275:5` · method · `django.contrib.postgres.fields.ranges.RangeContainedBy.process_rhs`
2046. `django/contrib/postgres/fields/ranges.py:213:5` · method · `django.contrib.postgres.fields.ranges.RangeContains.get_prep_lookup`
2047. `django/contrib/postgres/fields/ranges.py:83:5` · classmethod · `django.contrib.postgres.fields.ranges.RangeField._choices_is_value`
2048. `django/contrib/postgres/fields/ranges.py:86:5` · method · `django.contrib.postgres.fields.ranges.RangeField.get_placeholder`
2049. `django/contrib/postgres/fields/ranges.py:89:5` · method · `django.contrib.postgres.fields.ranges.RangeField.get_prep_value`
2050. `django/contrib/postgres/fields/ranges.py:110:5` · method · `django.contrib.postgres.fields.ranges.RangeField.set_attributes_from_name`
2051. `django/contrib/postgres/fields/ranges.py:98:5` · method · `django.contrib.postgres.fields.ranges.RangeField.to_python`
2052. `django/contrib/postgres/fields/ranges.py:114:5` · method · `django.contrib.postgres.fields.ranges.RangeField.value_to_string`
2053. `django/contrib/postgres/fields/utils.py:2:5` · method · `django.contrib.postgres.fields.utils.AttributeSetter.__init__`
2054. `django/contrib/postgres/forms/array.py:33:5` · method · `django.contrib.postgres.forms.array.SimpleArrayField.clean`
2055. `django/contrib/postgres/forms/array.py:105:5` · method · `django.contrib.postgres.forms.array.SimpleArrayField.has_changed`
2056. `django/contrib/postgres/forms/array.py:37:5` · method · `django.contrib.postgres.forms.array.SimpleArrayField.prepare_value`
2057. `django/contrib/postgres/forms/array.py:87:5` · method · `django.contrib.postgres.forms.array.SimpleArrayField.run_validators`
2058. `django/contrib/postgres/forms/array.py:44:5` · method · `django.contrib.postgres.forms.array.SimpleArrayField.to_python`
2059. `django/contrib/postgres/forms/array.py:69:5` · method · `django.contrib.postgres.forms.array.SimpleArrayField.validate`
2060. `django/contrib/postgres/forms/array.py:196:5` · method · `django.contrib.postgres.forms.array.SplitArrayField._remove_trailing_nulls`
2061. `django/contrib/postgres/forms/array.py:212:5` · method · `django.contrib.postgres.forms.array.SplitArrayField.clean`
2062. `django/contrib/postgres/forms/array.py:242:5` · method · `django.contrib.postgres.forms.array.SplitArrayField.has_changed`
2063. `django/contrib/postgres/forms/array.py:208:5` · method · `django.contrib.postgres.forms.array.SplitArrayField.to_python`
2064. `django/contrib/postgres/forms/array.py:146:5` · method · `django.contrib.postgres.forms.array.SplitArrayWidget.get_context`
2065. `django/contrib/postgres/forms/array.py:140:5` · method · `django.contrib.postgres.forms.array.SplitArrayWidget.id_for_label`
2066. `django/contrib/postgres/forms/array.py:128:5` · method · `django.contrib.postgres.forms.array.SplitArrayWidget.value_from_datadict`
2067. `django/contrib/postgres/forms/array.py:134:5` · method · `django.contrib.postgres.forms.array.SplitArrayWidget.value_omitted_from_data`
2068. `django/contrib/postgres/forms/hstore.py:51:5` · method · `django.contrib.postgres.forms.hstore.HStoreField.has_changed`
2069. `django/contrib/postgres/forms/hstore.py:21:5` · method · `django.contrib.postgres.forms.hstore.HStoreField.prepare_value`
2070. `django/contrib/postgres/forms/hstore.py:26:5` · method · `django.contrib.postgres.forms.hstore.HStoreField.to_python`
2071. `django/contrib/postgres/forms/ranges.py:78:5` · method · `django.contrib.postgres.forms.ranges.BaseRangeField.compress`
2072. `django/contrib/postgres/forms/ranges.py:64:5` · method · `django.contrib.postgres.forms.ranges.BaseRangeField.prepare_value`
2073. `django/contrib/postgres/forms/ranges.py:36:5` · method · `django.contrib.postgres.forms.ranges.HiddenRangeWidget.__init__`
2074. `django/contrib/postgres/forms/ranges.py:23:5` · method · `django.contrib.postgres.forms.ranges.RangeWidget.__init__`
2075. `django/contrib/postgres/forms/ranges.py:27:5` · method · `django.contrib.postgres.forms.ranges.RangeWidget.decompress`
2076. `django/contrib/postgres/indexes.py:124:5` · method · `django.contrib.postgres.indexes.BTreeIndex.deconstruct`
2077. `django/contrib/postgres/indexes.py:66:5` · method · `django.contrib.postgres.indexes.BloomIndex.deconstruct`
2078. `django/contrib/postgres/indexes.py:74:5` · method · `django.contrib.postgres.indexes.BloomIndex.get_with_params`
2079. `django/contrib/postgres/indexes.py:97:5` · method · `django.contrib.postgres.indexes.BrinIndex.deconstruct`
2080. `django/contrib/postgres/indexes.py:153:5` · method · `django.contrib.postgres.indexes.GinIndex.deconstruct`
2081. `django/contrib/postgres/indexes.py:180:5` · method · `django.contrib.postgres.indexes.GistIndex.deconstruct`
2082. `django/contrib/postgres/indexes.py:204:5` · method · `django.contrib.postgres.indexes.HashIndex.deconstruct`
2083. `django/contrib/postgres/indexes.py:241:5` · method · `django.contrib.postgres.indexes.OpClass.__init__`
2084. `django/contrib/postgres/indexes.py:37:5` · method · `django.contrib.postgres.indexes.PostgresIndex.check_supported`
2085. `django/contrib/postgres/indexes.py:224:5` · method · `django.contrib.postgres.indexes.SpGistIndex.deconstruct`
2086. `django/contrib/postgres/lookups.py:40:5` · method · `django.contrib.postgres.lookups.HasKeys.get_prep_lookup`
2087. `django/contrib/postgres/lookups.py:22:5` · method · `django.contrib.postgres.lookups.Overlap.get_prep_lookup`
2088. `django/contrib/postgres/lookups.py:58:5` · method · `django.contrib.postgres.lookups.SearchLookup.process_lhs`
2089. `django/contrib/postgres/operations.py:139:5` · method · `django.contrib.postgres.operations.AddIndexConcurrently.database_backwards`
2090. `django/contrib/postgres/operations.py:133:5` · method · `django.contrib.postgres.operations.AddIndexConcurrently.database_forwards`
2091. `django/contrib/postgres/operations.py:126:5` · method · `django.contrib.postgres.operations.AddIndexConcurrently.describe`
2092. `django/contrib/postgres/operations.py:72:5` · method · `django.contrib.postgres.operations.BloomExtension.__init__`
2093. `django/contrib/postgres/operations.py:77:5` · method · `django.contrib.postgres.operations.BtreeGinExtension.__init__`
2094. `django/contrib/postgres/operations.py:82:5` · method · `django.contrib.postgres.operations.BtreeGistExtension.__init__`
2095. `django/contrib/postgres/operations.py:87:5` · method · `django.contrib.postgres.operations.CITextExtension.__init__`
2096. `django/contrib/postgres/operations.py:182:5` · method · `django.contrib.postgres.operations.CollationOperation.deconstruct`
2097. `django/contrib/postgres/operations.py:179:5` · method · `django.contrib.postgres.operations.CollationOperation.state_forwards`
2098. `django/contrib/postgres/operations.py:16:5` · method · `django.contrib.postgres.operations.CreateExtension.__init__`
2099. `django/contrib/postgres/operations.py:44:5` · method · `django.contrib.postgres.operations.CreateExtension.database_backwards`
2100. `django/contrib/postgres/operations.py:22:5` · method · `django.contrib.postgres.operations.CreateExtension.database_forwards`
2101. `django/contrib/postgres/operations.py:55:5` · method · `django.contrib.postgres.operations.CreateExtension.extension_exists`
2102. `django/contrib/postgres/operations.py:19:5` · method · `django.contrib.postgres.operations.CreateExtension.state_forwards`
2103. `django/contrib/postgres/operations.py:92:5` · method · `django.contrib.postgres.operations.CryptoExtension.__init__`
2104. `django/contrib/postgres/operations.py:97:5` · method · `django.contrib.postgres.operations.HStoreExtension.__init__`
2105. `django/contrib/postgres/operations.py:112:5` · method · `django.contrib.postgres.operations.NotInTransactionMixin._ensure_not_in_transaction`
2106. `django/contrib/postgres/operations.py:163:5` · method · `django.contrib.postgres.operations.RemoveIndexConcurrently.database_backwards`
2107. `django/contrib/postgres/operations.py:155:5` · method · `django.contrib.postgres.operations.RemoveIndexConcurrently.database_forwards`
2108. `django/contrib/postgres/operations.py:102:5` · method · `django.contrib.postgres.operations.TrigramExtension.__init__`
2109. `django/contrib/postgres/operations.py:107:5` · method · `django.contrib.postgres.operations.UnaccentExtension.__init__`
2110. `django/contrib/postgres/search.py:235:5` · method · `django.contrib.postgres.search.CombinedSearchQuery.__init__`
2111. `django/contrib/postgres/search.py:153:5` · method · `django.contrib.postgres.search.CombinedSearchVector.__init__`
2112. `django/contrib/postgres/search.py:48:5` · method · `django.contrib.postgres.search.SearchConfig.__init__`
2113. `django/contrib/postgres/search.py:66:5` · method · `django.contrib.postgres.search.SearchConfig.as_sql`
2114. `django/contrib/postgres/search.py:55:5` · classmethod · `django.contrib.postgres.search.SearchConfig.from_parameter`
2115. `django/contrib/postgres/search.py:63:5` · method · `django.contrib.postgres.search.SearchConfig.set_source_expressions`
2116. `django/contrib/postgres/search.py:317:5` · method · `django.contrib.postgres.search.SearchHeadline.as_sql`
2117. `django/contrib/postgres/search.py:218:5` · method · `django.contrib.postgres.search.SearchQuery.as_sql`
2118. `django/contrib/postgres/search.py:162:5` · method · `django.contrib.postgres.search.SearchQueryCombinable._combine`
2119. `django/contrib/postgres/search.py:247:5` · method · `django.contrib.postgres.search.SearchRank.__init__`
2120. `django/contrib/postgres/search.py:114:5` · method · `django.contrib.postgres.search.SearchVector.as_sql`
2121. `django/contrib/postgres/search.py:102:5` · method · `django.contrib.postgres.search.SearchVector.resolve_expression`
2122. `django/contrib/postgres/search.py:74:5` · method · `django.contrib.postgres.search.SearchVectorCombinable._combine`
2123. `django/contrib/postgres/search.py:25:5` · method · `django.contrib.postgres.search.SearchVectorExact.as_sql`
2124. `django/contrib/postgres/search.py:18:5` · method · `django.contrib.postgres.search.SearchVectorExact.process_rhs`
2125. `django/contrib/postgres/serializers.py:5:5` · method · `django.contrib.postgres.serializers.RangeSerializer.serialize`
2126. `django/contrib/postgres/signals.py:8:1` · function · `django.contrib.postgres.signals.get_type_oids`
2127. `django/contrib/postgres/utils.py:6:1` · function · `django.contrib.postgres.utils.prefix_validation_error`
2128. `django/contrib/postgres/validators.py:43:5` · method · `django.contrib.postgres.validators.KeysValidator.__init__`
2129. `django/contrib/postgres/validators.py:77:5` · method · `django.contrib.postgres.validators.RangeMaxValueValidator.compare`
2130. `django/contrib/postgres/validators.py:86:5` · method · `django.contrib.postgres.validators.RangeMinValueValidator.compare`
2131. `django/contrib/redirects/middleware.py:15:5` · method · `django.contrib.redirects.middleware.RedirectFallbackMiddleware.__init__`
2132. `django/contrib/redirects/middleware.py:23:5` · method · `django.contrib.redirects.middleware.RedirectFallbackMiddleware.process_response`
2133. `django/contrib/sessions/backends/base.py:45:5` · method · `django.contrib.sessions.backends.base.SessionBase.__init__`
2134. `django/contrib/sessions/backends/base.py:192:5` · method · `django.contrib.sessions.backends.base.SessionBase._get_new_session_key`
2135. `django/contrib/sessions/backends/base.py:205:5` · method · `django.contrib.sessions.backends.base.SessionBase._get_or_create_session_key`
2136. `django/contrib/sessions/backends/base.py:237:5` · method · `django.contrib.sessions.backends.base.SessionBase._get_session`
2137. `django/contrib/sessions/backends/base.py:222:5` · method · `django.contrib.sessions.backends.base.SessionBase._get_session_key`
2138. `django/contrib/sessions/backends/base.py:225:5` · method · `django.contrib.sessions.backends.base.SessionBase._set_session_key`
2139. `django/contrib/sessions/backends/base.py:131:5` · method · `django.contrib.sessions.backends.base.SessionBase.decode`
2140. `django/contrib/sessions/backends/base.py:116:5` · method · `django.contrib.sessions.backends.base.SessionBase.delete_test_cookie`
2141. `django/contrib/sessions/backends/base.py:122:5` · method · `django.contrib.sessions.backends.base.SessionBase.encode`
2142. `django/contrib/sessions/backends/base.py:73:5` · method · `django.contrib.sessions.backends.base.SessionBase.get`
2143. `django/contrib/sessions/backends/base.py:396:5` · method · `django.contrib.sessions.backends.base.SessionBase.get_expire_at_browser_close`
2144. `django/contrib/sessions/backends/base.py:265:5` · method · `django.contrib.sessions.backends.base.SessionBase.get_session_cookie_age`
2145. `django/contrib/sessions/backends/base.py:185:5` · method · `django.contrib.sessions.backends.base.SessionBase.is_empty`
2146. `django/contrib/sessions/backends/base.py:171:5` · method · `django.contrib.sessions.backends.base.SessionBase.items`
2147. `django/contrib/sessions/backends/base.py:159:5` · method · `django.contrib.sessions.backends.base.SessionBase.keys`
2148. `django/contrib/sessions/backends/base.py:354:5` · method · `django.contrib.sessions.backends.base.SessionBase.set_expiry`
2149. `django/contrib/sessions/backends/base.py:104:5` · method · `django.contrib.sessions.backends.base.SessionBase.set_test_cookie`
2150. `django/contrib/sessions/backends/base.py:89:5` · method · `django.contrib.sessions.backends.base.SessionBase.setdefault`
2151. `django/contrib/sessions/backends/base.py:110:5` · method · `django.contrib.sessions.backends.base.SessionBase.test_cookie_worked`
2152. `django/contrib/sessions/backends/base.py:145:5` · method · `django.contrib.sessions.backends.base.SessionBase.update`
2153. `django/contrib/sessions/backends/base.py:165:5` · method · `django.contrib.sessions.backends.base.SessionBase.values`
2154. `django/contrib/sessions/backends/cache.py:15:5` · method · `django.contrib.sessions.backends.cache.SessionStore.__init__`
2155. `django/contrib/sessions/backends/cache.py:140:5` · classmethod · `django.contrib.sessions.backends.cache.SessionStore.clear_expired`
2156. `django/contrib/sessions/backends/cache.py:48:5` · method · `django.contrib.sessions.backends.cache.SessionStore.create`
2157. `django/contrib/sessions/backends/cache.py:125:5` · method · `django.contrib.sessions.backends.cache.SessionStore.delete`
2158. `django/contrib/sessions/backends/cache.py:26:5` · method · `django.contrib.sessions.backends.cache.SessionStore.load`
2159. `django/contrib/sessions/backends/cache.py:81:5` · method · `django.contrib.sessions.backends.cache.SessionStore.save`
2160. `django/contrib/sessions/backends/cached_db.py:23:5` · method · `django.contrib.sessions.backends.cached_db.SessionStore.__init__`
2161. `django/contrib/sessions/backends/cached_db.py:106:5` · method · `django.contrib.sessions.backends.cached_db.SessionStore.delete`
2162. `django/contrib/sessions/backends/cached_db.py:74:5` · method · `django.contrib.sessions.backends.cached_db.SessionStore.exists`
2163. `django/contrib/sessions/backends/cached_db.py:122:5` · method · `django.contrib.sessions.backends.cached_db.SessionStore.flush`
2164. `django/contrib/sessions/backends/cached_db.py:34:5` · method · `django.contrib.sessions.backends.cached_db.SessionStore.load`
2165. `django/contrib/sessions/backends/cached_db.py:88:5` · method · `django.contrib.sessions.backends.cached_db.SessionStore.save`
2166. `django/contrib/sessions/backends/db.py:17:5` · method · `django.contrib.sessions.backends.db.SessionStore.__init__`
2167. `django/contrib/sessions/backends/db.py:32:5` · method · `django.contrib.sessions.backends.db.SessionStore._get_session_from_db`
2168. `django/contrib/sessions/backends/db.py:191:5` · classmethod · `django.contrib.sessions.backends.db.SessionStore.clear_expired`
2169. `django/contrib/sessions/backends/db.py:68:5` · method · `django.contrib.sessions.backends.db.SessionStore.create`
2170. `django/contrib/sessions/backends/db.py:94:5` · method · `django.contrib.sessions.backends.db.SessionStore.create_model_instance`
2171. `django/contrib/sessions/backends/db.py:169:5` · method · `django.contrib.sessions.backends.db.SessionStore.delete`
2172. `django/contrib/sessions/backends/db.py:62:5` · method · `django.contrib.sessions.backends.db.SessionStore.exists`
2173. `django/contrib/sessions/backends/db.py:21:5` · classmethod · `django.contrib.sessions.backends.db.SessionStore.get_model_class`
2174. `django/contrib/sessions/backends/db.py:54:5` · method · `django.contrib.sessions.backends.db.SessionStore.load`
2175. `django/contrib/sessions/backends/db.py:114:5` · method · `django.contrib.sessions.backends.db.SessionStore.save`
2176. `django/contrib/sessions/backends/file.py:23:5` · method · `django.contrib.sessions.backends.file.SessionStore.__init__`
2177. `django/contrib/sessions/backends/file.py:70:5` · method · `django.contrib.sessions.backends.file.SessionStore._expiry_date`
2178. `django/contrib/sessions/backends/file.py:29:5` · classmethod · `django.contrib.sessions.backends.file.SessionStore._get_storage_path`
2179. `django/contrib/sessions/backends/file.py:47:5` · method · `django.contrib.sessions.backends.file.SessionStore._key_to_file`
2180. `django/contrib/sessions/backends/file.py:62:5` · method · `django.contrib.sessions.backends.file.SessionStore._last_modification`
2181. `django/contrib/sessions/backends/file.py:209:5` · classmethod · `django.contrib.sessions.backends.file.SessionStore.clear_expired`
2182. `django/contrib/sessions/backends/file.py:110:5` · method · `django.contrib.sessions.backends.file.SessionStore.create`
2183. `django/contrib/sessions/backends/file.py:195:5` · method · `django.contrib.sessions.backends.file.SessionStore.delete`
2184. `django/contrib/sessions/backends/file.py:189:5` · method · `django.contrib.sessions.backends.file.SessionStore.exists`
2185. `django/contrib/sessions/backends/file.py:79:5` · method · `django.contrib.sessions.backends.file.SessionStore.load`
2186. `django/contrib/sessions/backends/file.py:123:5` · method · `django.contrib.sessions.backends.file.SessionStore.save`
2187. `django/contrib/sessions/backends/signed_cookies.py:85:5` · method · `django.contrib.sessions.backends.signed_cookies.SessionStore._get_session_key`
2188. `django/contrib/sessions/backends/signed_cookies.py:98:5` · classmethod · `django.contrib.sessions.backends.signed_cookies.SessionStore.clear_expired`
2189. `django/contrib/sessions/backends/signed_cookies.py:75:5` · method · `django.contrib.sessions.backends.signed_cookies.SessionStore.cycle_key`
2190. `django/contrib/sessions/backends/signed_cookies.py:6:5` · method · `django.contrib.sessions.backends.signed_cookies.SessionStore.load`
2191. `django/contrib/sessions/backends/signed_cookies.py:39:5` · method · `django.contrib.sessions.backends.signed_cookies.SessionStore.save`
2192. `django/contrib/sessions/base_session.py:46:5` · method · `django.contrib.sessions.base_session.AbstractBaseSession.get_decoded`
2193. `django/contrib/sessions/base_session.py:43:5` · classmethod · `django.contrib.sessions.base_session.AbstractBaseSession.get_session_store_class`
2194. `django/contrib/sessions/base_session.py:11:5` · method · `django.contrib.sessions.base_session.BaseSessionManager.encode`
2195. `django/contrib/sessions/base_session.py:18:5` · method · `django.contrib.sessions.base_session.BaseSessionManager.save`
2196. `django/contrib/sessions/middleware.py:13:5` · method · `django.contrib.sessions.middleware.SessionMiddleware.__init__`
2197. `django/contrib/sessions/middleware.py:18:5` · method · `django.contrib.sessions.middleware.SessionMiddleware.process_request`
2198. `django/contrib/sessions/middleware.py:22:5` · method · `django.contrib.sessions.middleware.SessionMiddleware.process_response`
2199. `django/contrib/sessions/models.py:29:5` · classmethod · `django.contrib.sessions.models.Session.get_session_store_class`
2200. `django/contrib/sitemaps/__init__.py:177:5` · method · `django.contrib.sitemaps.GenericSitemap.__init__`
2201. `django/contrib/sitemaps/__init__.py:193:5` · method · `django.contrib.sitemaps.GenericSitemap.get_latest_lastmod`
2202. `django/contrib/sitemaps/__init__.py:184:5` · method · `django.contrib.sitemaps.GenericSitemap.items`
2203. `django/contrib/sitemaps/__init__.py:188:5` · method · `django.contrib.sitemaps.GenericSitemap.lastmod`
2204. `django/contrib/sitemaps/__init__.py:29:5` · method · `django.contrib.sitemaps.Sitemap._get`
2205. `django/contrib/sitemaps/__init__.py:51:5` · method · `django.contrib.sitemaps.Sitemap._items`
2206. `django/contrib/sitemaps/__init__.py:46:5` · method · `django.contrib.sitemaps.Sitemap._languages`
2207. `django/contrib/sitemaps/__init__.py:63:5` · method · `django.contrib.sitemaps.Sitemap._location`
2208. `django/contrib/sitemaps/__init__.py:117:5` · method · `django.contrib.sitemaps.Sitemap._urls`
2209. `django/contrib/sitemaps/__init__.py:85:5` · method · `django.contrib.sitemaps.Sitemap.get_domain`
2210. `django/contrib/sitemaps/__init__.py:42:5` · method · `django.contrib.sitemaps.Sitemap.get_languages_for_item`
2211. `django/contrib/sitemaps/__init__.py:106:5` · method · `django.contrib.sitemaps.Sitemap.get_latest_lastmod`
2212. `django/contrib/sitemaps/__init__.py:101:5` · method · `django.contrib.sitemaps.Sitemap.get_urls`
2213. `django/contrib/sitemaps/__init__.py:78:5` · method · `django.contrib.sitemaps.Sitemap.location`
2214. `django/contrib/sitemaps/views.py:30:1` · function · `django.contrib.sitemaps.views._get_latest_lastmod`
2215. `django/contrib/sitemaps/views.py:20:1` · function · `django.contrib.sitemaps.views.x_robots_tag`
2216. `django/contrib/sites/apps.py:15:5` · method · `django.contrib.sites.apps.SitesConfig.ready`
2217. `django/contrib/sites/managers.py:12:5` · method · `django.contrib.sites.managers.CurrentSiteManager.__init__`
2218. `django/contrib/sites/managers.py:21:5` · method · `django.contrib.sites.managers.CurrentSiteManager._check_field_name`
2219. `django/contrib/sites/managers.py:48:5` · method · `django.contrib.sites.managers.CurrentSiteManager._get_field_name`
2220. `django/contrib/sites/managers.py:60:5` · method · `django.contrib.sites.managers.CurrentSiteManager.get_queryset`
2221. `django/contrib/sites/middleware.py:11:5` · method · `django.contrib.sites.middleware.CurrentSiteMiddleware.process_request`
2222. `django/contrib/sites/models.py:12:1` · function · `django.contrib.sites.models._simple_domain_name_validator`
2223. `django/contrib/sites/models.py:28:5` · method · `django.contrib.sites.models.SiteManager._get_site_by_id`
2224. `django/contrib/sites/models.py:34:5` · method · `django.contrib.sites.models.SiteManager._get_site_by_request`
2225. `django/contrib/sites/models.py:70:5` · method · `django.contrib.sites.models.SiteManager.clear_cache`
2226. `django/contrib/sites/models.py:75:5` · method · `django.contrib.sites.models.SiteManager.get_by_natural_key`
2227. `django/contrib/sites/models.py:48:5` · method · `django.contrib.sites.models.SiteManager.get_current`
2228. `django/contrib/sites/requests.py:10:5` · method · `django.contrib.sites.requests.RequestSite.__init__`
2229. `django/contrib/sites/requests.py:19:5` · method · `django.contrib.sites.requests.RequestSite.delete`
2230. `django/contrib/sites/requests.py:16:5` · method · `django.contrib.sites.requests.RequestSite.save`
2231. `django/contrib/sites/shortcuts.py:6:1` · function · `django.contrib.sites.shortcuts.get_current_site`
2232. `django/contrib/staticfiles/apps.py:12:5` · method · `django.contrib.staticfiles.apps.StaticFilesConfig.ready`
2233. `django/contrib/staticfiles/finders.py:366:1` · function · `django.contrib.staticfiles.finders.get_finders`
2234. `django/contrib/staticfiles/finders.py:256:5` · method · `django.contrib.staticfiles.finders.AppDirectoriesFinder.find_in_app`
2235. `django/contrib/staticfiles/finders.py:226:5` · method · `django.contrib.staticfiles.finders.AppDirectoriesFinder.list`
2236. `django/contrib/staticfiles/finders.py:76:5` · method · `django.contrib.staticfiles.finders.BaseFinder.list`
2237. `django/contrib/staticfiles/finders.py:313:5` · method · `django.contrib.staticfiles.finders.BaseStorageFinder.list`
2238. `django/contrib/staticfiles/finders.py:172:5` · method · `django.contrib.staticfiles.finders.FileSystemFinder.find_location`
2239. `django/contrib/staticfiles/finders.py:186:5` · method · `django.contrib.staticfiles.finders.FileSystemFinder.list`
2240. `django/contrib/staticfiles/handlers.py:90:5` · method · `django.contrib.staticfiles.handlers.ASGIStaticFilesHandler.__init__`
2241. `django/contrib/staticfiles/handlers.py:73:5` · method · `django.contrib.staticfiles.handlers.StaticFilesHandler.__init__`
2242. `django/contrib/staticfiles/handlers.py:33:5` · method · `django.contrib.staticfiles.handlers.StaticFilesHandlerMixin._should_handle`
2243. `django/contrib/staticfiles/handlers.py:41:5` · method · `django.contrib.staticfiles.handlers.StaticFilesHandlerMixin.file_path`
2244. `django/contrib/staticfiles/handlers.py:29:5` · method · `django.contrib.staticfiles.handlers.StaticFilesHandlerMixin.get_base_url`
2245. `django/contrib/staticfiles/handlers.py:52:5` · method · `django.contrib.staticfiles.handlers.StaticFilesHandlerMixin.get_response`
2246. `django/contrib/staticfiles/handlers.py:24:5` · method · `django.contrib.staticfiles.handlers.StaticFilesHandlerMixin.load_middleware`
2247. `django/contrib/staticfiles/handlers.py:48:5` · method · `django.contrib.staticfiles.handlers.StaticFilesHandlerMixin.serve`
2248. `django/contrib/staticfiles/management/commands/collectstatic.py:39:5` · method · `django.contrib.staticfiles.management.commands.collectstatic.Command.add_arguments`
2249. `django/contrib/staticfiles/management/commands/collectstatic.py:247:5` · method · `django.contrib.staticfiles.management.commands.collectstatic.Command.clear_dir`
2250. `django/contrib/staticfiles/management/commands/collectstatic.py:107:5` · method · `django.contrib.staticfiles.management.commands.collectstatic.Command.collect`
2251. `django/contrib/staticfiles/management/commands/collectstatic.py:360:5` · method · `django.contrib.staticfiles.management.commands.collectstatic.Command.copy_file`
2252. `django/contrib/staticfiles/management/commands/collectstatic.py:274:5` · method · `django.contrib.staticfiles.management.commands.collectstatic.Command.delete_file`
2253. `django/contrib/staticfiles/management/commands/collectstatic.py:244:5` · method · `django.contrib.staticfiles.management.commands.collectstatic.Command.is_local_storage`
2254. `django/contrib/staticfiles/management/commands/collectstatic.py:325:5` · method · `django.contrib.staticfiles.management.commands.collectstatic.Command.link_file`
2255. `django/contrib/staticfiles/management/commands/collectstatic.py:237:5` · method · `django.contrib.staticfiles.management.commands.collectstatic.Command.log`
2256. `django/contrib/staticfiles/management/commands/findstatic.py:11:5` · method · `django.contrib.staticfiles.management.commands.findstatic.Command.add_arguments`
2257. `django/contrib/staticfiles/management/commands/runserver.py:11:5` · method · `django.contrib.staticfiles.management.commands.runserver.Command.add_arguments`
2258. `django/contrib/staticfiles/storage.py:541:5` · method · `django.contrib.staticfiles.storage.ConfiguredStorage._setup`
2259. `django/contrib/staticfiles/storage.py:335:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin._post_process`
2260. `django/contrib/staticfiles/storage.py:418:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin._stored_name`
2261. `django/contrib/staticfiles/storage.py:169:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin._url`
2262. `django/contrib/staticfiles/storage.py:412:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin.clean_name`
2263. `django/contrib/staticfiles/storage.py:124:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin.file_hash`
2264. `django/contrib/staticfiles/storage.py:135:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin.hashed_name`
2265. `django/contrib/staticfiles/storage.py:430:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin.stored_name`
2266. `django/contrib/staticfiles/storage.py:200:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin.url`
2267. `django/contrib/staticfiles/storage.py:206:5` · method · `django.contrib.staticfiles.storage.HashedFilesMixin.url_converter`
2268. `django/contrib/staticfiles/storage.py:474:5` · method · `django.contrib.staticfiles.storage.ManifestFilesMixin.load_manifest`
2269. `django/contrib/staticfiles/storage.py:467:5` · method · `django.contrib.staticfiles.storage.ManifestFilesMixin.read_manifest`
2270. `django/contrib/staticfiles/storage.py:497:5` · method · `django.contrib.staticfiles.storage.ManifestFilesMixin.save_manifest`
2271. `django/contrib/staticfiles/storage.py:511:5` · method · `django.contrib.staticfiles.storage.ManifestFilesMixin.stored_name`
2272. `django/contrib/staticfiles/storage.py:37:5` · method · `django.contrib.staticfiles.storage.StaticFilesStorage.path`
2273. `django/contrib/staticfiles/urls.py:8:1` · function · `django.contrib.staticfiles.urls.staticfiles_urlpatterns`
2274. `django/contrib/staticfiles/utils.py:42:1` · function · `django.contrib.staticfiles.utils.check_settings`
2275. `django/contrib/staticfiles/utils.py:16:1` · function · `django.contrib.staticfiles.utils.get_files`
2276. `django/contrib/staticfiles/utils.py:8:1` · function · `django.contrib.staticfiles.utils.matches_patterns`
2277. `django/contrib/syndication/views.py:15:1` · function · `django.contrib.syndication.views.add_domain`
2278. `django/contrib/syndication/views.py:78:5` · method · `django.contrib.syndication.views.Feed._get_dynamic_attr`
2279. `django/contrib/syndication/views.py:135:5` · method · `django.contrib.syndication.views.Feed.get_feed`
2280. `django/contrib/syndication/views.py:67:5` · method · `django.contrib.syndication.views.Feed.item_enclosures`
2281. `django/contrib/syndication/views.py:58:5` · method · `django.contrib.syndication.views.Feed.item_link`
2282. `django/contrib/syndication/views.py:51:5` · method · `django.contrib.syndication.views.Feed.item_title`
2283. `django/core/asgi.py:5:1` · function · `django.core.asgi.get_asgi_application`
2284. `django/core/cache/__init__.py:43:5` · method · `django.core.cache.CacheHandler.create_connection`
2285. `django/core/cache/backends/base.py:33:1` · function · `django.core.cache.backends.base.default_key_func`
2286. `django/core/cache/backends/base.py:44:1` · function · `django.core.cache.backends.base.get_key_func`
2287. `django/core/cache/backends/base.py:396:1` · function · `django.core.cache.backends.base.memcache_key_warnings`
2288. `django/core/cache/backends/base.py:61:5` · method · `django.core.cache.backends.base.BaseCache.__init__`
2289. `django/core/cache/backends/base.py:337:5` · method · `django.core.cache.backends.base.BaseCache.clear`
2290. `django/core/cache/backends/base.py:284:5` · method · `django.core.cache.backends.base.BaseCache.decr`
2291. `django/core/cache/backends/base.py:375:5` · method · `django.core.cache.backends.base.BaseCache.decr_version`
2292. `django/core/cache/backends/base.py:182:5` · method · `django.core.cache.backends.base.BaseCache.delete`
2293. `django/core/cache/backends/base.py:324:5` · method · `django.core.cache.backends.base.BaseCache.delete_many`
2294. `django/core/cache/backends/base.py:144:5` · method · `django.core.cache.backends.base.BaseCache.get`
2295. `django/core/cache/backends/base.py:194:5` · method · `django.core.cache.backends.base.BaseCache.get_many`
2296. `django/core/cache/backends/base.py:249:5` · method · `django.core.cache.backends.base.BaseCache.has_key`
2297. `django/core/cache/backends/base.py:263:5` · method · `django.core.cache.backends.base.BaseCache.incr`
2298. `django/core/cache/backends/base.py:346:5` · method · `django.core.cache.backends.base.BaseCache.incr_version`
2299. `django/core/cache/backends/base.py:121:5` · method · `django.core.cache.backends.base.BaseCache.make_and_validate_key`
2300. `django/core/cache/backends/base.py:99:5` · method · `django.core.cache.backends.base.BaseCache.make_key`
2301. `django/core/cache/backends/base.py:112:5` · method · `django.core.cache.backends.base.BaseCache.validate_key`
2302. `django/core/cache/backends/db.py:33:5` · method · `django.core.cache.backends.db.BaseDatabaseCache.__init__`
2303. `django/core/cache/backends/db.py:214:5` · method · `django.core.cache.backends.db.DatabaseCache._base_delete_many`
2304. `django/core/cache/backends/db.py:257:5` · method · `django.core.cache.backends.db.DatabaseCache._cull`
2305. `django/core/cache/backends/db.py:289:5` · method · `django.core.cache.backends.db.DatabaseCache.clear`
2306. `django/core/cache/backends/db.py:206:5` · method · `django.core.cache.backends.db.DatabaseCache.delete`
2307. `django/core/cache/backends/db.py:210:5` · method · `django.core.cache.backends.db.DatabaseCache.delete_many`
2308. `django/core/cache/backends/db.py:52:5` · method · `django.core.cache.backends.db.DatabaseCache.get`
2309. `django/core/cache/backends/db.py:55:5` · method · `django.core.cache.backends.db.DatabaseCache.get_many`
2310. `django/core/cache/backends/db.py:235:5` · method · `django.core.cache.backends.db.DatabaseCache.has_key`
2311. `django/core/cache/backends/db.py:19:5` · method · `django.core.cache.backends.db.Options.__init__`
2312. `django/core/cache/backends/dummy.py:33:5` · method · `django.core.cache.backends.dummy.DummyCache.clear`
2313. `django/core/cache/backends/dummy.py:25:5` · method · `django.core.cache.backends.dummy.DummyCache.delete`
2314. `django/core/cache/backends/dummy.py:14:5` · method · `django.core.cache.backends.dummy.DummyCache.get`
2315. `django/core/cache/backends/dummy.py:29:5` · method · `django.core.cache.backends.dummy.DummyCache.has_key`
2316. `django/core/cache/backends/filebased.py:22:5` · method · `django.core.cache.backends.filebased.FileBasedCache.__init__`
2317. `django/core/cache/backends/filebased.py:118:5` · method · `django.core.cache.backends.filebased.FileBasedCache._createdir`
2318. `django/core/cache/backends/filebased.py:101:5` · method · `django.core.cache.backends.filebased.FileBasedCache._cull`
2319. `django/core/cache/backends/filebased.py:83:5` · method · `django.core.cache.backends.filebased.FileBasedCache._delete`
2320. `django/core/cache/backends/filebased.py:147:5` · method · `django.core.cache.backends.filebased.FileBasedCache._is_expired`
2321. `django/core/cache/backends/filebased.py:124:5` · method · `django.core.cache.backends.filebased.FileBasedCache._key_to_file`
2322. `django/core/cache/backends/filebased.py:161:5` · method · `django.core.cache.backends.filebased.FileBasedCache._list_cache_files`
2323. `django/core/cache/backends/filebased.py:43:5` · method · `django.core.cache.backends.filebased.FileBasedCache._write_content`
2324. `django/core/cache/backends/filebased.py:140:5` · method · `django.core.cache.backends.filebased.FileBasedCache.clear`
2325. `django/core/cache/backends/filebased.py:80:5` · method · `django.core.cache.backends.filebased.FileBasedCache.delete`
2326. `django/core/cache/backends/filebased.py:33:5` · method · `django.core.cache.backends.filebased.FileBasedCache.get`
2327. `django/core/cache/backends/filebased.py:93:5` · method · `django.core.cache.backends.filebased.FileBasedCache.has_key`
2328. `django/core/cache/backends/locmem.py:20:5` · method · `django.core.cache.backends.locmem.LocMemCache.__init__`
2329. `django/core/cache/backends/locmem.py:92:5` · method · `django.core.cache.backends.locmem.LocMemCache._cull`
2330. `django/core/cache/backends/locmem.py:102:5` · method · `django.core.cache.backends.locmem.LocMemCache._delete`
2331. `django/core/cache/backends/locmem.py:88:5` · method · `django.core.cache.backends.locmem.LocMemCache._has_expired`
2332. `django/core/cache/backends/locmem.py:115:5` · method · `django.core.cache.backends.locmem.LocMemCache.clear`
2333. `django/core/cache/backends/locmem.py:110:5` · method · `django.core.cache.backends.locmem.LocMemCache.delete`
2334. `django/core/cache/backends/locmem.py:35:5` · method · `django.core.cache.backends.locmem.LocMemCache.get`
2335. `django/core/cache/backends/locmem.py:80:5` · method · `django.core.cache.backends.locmem.LocMemCache.has_key`
2336. `django/core/cache/backends/locmem.py:66:5` · method · `django.core.cache.backends.locmem.LocMemCache.incr`
2337. `django/core/cache/backends/memcached.py:16:5` · method · `django.core.cache.backends.memcached.BaseMemcachedCache.__init__`
2338. `django/core/cache/backends/memcached.py:136:5` · method · `django.core.cache.backends.memcached.BaseMemcachedCache.clear`
2339. `django/core/cache/backends/memcached.py:88:5` · method · `django.core.cache.backends.memcached.BaseMemcachedCache.delete`
2340. `django/core/cache/backends/memcached.py:132:5` · method · `django.core.cache.backends.memcached.BaseMemcachedCache.delete_many`
2341. `django/core/cache/backends/memcached.py:73:5` · method · `django.core.cache.backends.memcached.BaseMemcachedCache.get`
2342. `django/core/cache/backends/memcached.py:92:5` · method · `django.core.cache.backends.memcached.BaseMemcachedCache.get_many`
2343. `django/core/cache/backends/memcached.py:103:5` · method · `django.core.cache.backends.memcached.BaseMemcachedCache.incr`
2344. `django/core/cache/backends/memcached.py:139:5` · method · `django.core.cache.backends.memcached.BaseMemcachedCache.validate_key`
2345. `django/core/cache/backends/memcached.py:147:5` · method · `django.core.cache.backends.memcached.PyLibMCCache.__init__`
2346. `django/core/cache/backends/memcached.py:176:5` · method · `django.core.cache.backends.memcached.PyMemcacheCache.__init__`
2347. `django/core/cache/backends/redis.py:161:5` · method · `django.core.cache.backends.redis.RedisCache.__init__`
2348. `django/core/cache/backends/redis.py:198:5` · method · `django.core.cache.backends.redis.RedisCache.delete`
2349. `django/core/cache/backends/redis.py:186:5` · method · `django.core.cache.backends.redis.RedisCache.get`
2350. `django/core/cache/backends/redis.py:202:5` · method · `django.core.cache.backends.redis.RedisCache.get_many`
2351. `django/core/cache/backends/redis.py:209:5` · method · `django.core.cache.backends.redis.RedisCache.has_key`
2352. `django/core/cache/backends/redis.py:71:5` · method · `django.core.cache.backends.redis.RedisCacheClient._get_connection_pool`
2353. `django/core/cache/backends/redis.py:64:5` · method · `django.core.cache.backends.redis.RedisCacheClient._get_connection_pool_index`
2354. `django/core/cache/backends/redis.py:87:5` · method · `django.core.cache.backends.redis.RedisCacheClient.add`
2355. `django/core/cache/backends/redis.py:155:5` · method · `django.core.cache.backends.redis.RedisCacheClient.clear`
2356. `django/core/cache/backends/redis.py:118:5` · method · `django.core.cache.backends.redis.RedisCacheClient.delete`
2357. `django/core/cache/backends/redis.py:151:5` · method · `django.core.cache.backends.redis.RedisCacheClient.delete_many`
2358. `django/core/cache/backends/redis.py:98:5` · method · `django.core.cache.backends.redis.RedisCacheClient.get`
2359. `django/core/cache/backends/redis.py:122:5` · method · `django.core.cache.backends.redis.RedisCacheClient.get_many`
2360. `django/core/cache/backends/redis.py:129:5` · method · `django.core.cache.backends.redis.RedisCacheClient.has_key`
2361. `django/core/cache/backends/redis.py:133:5` · method · `django.core.cache.backends.redis.RedisCacheClient.incr`
2362. `django/core/cache/backends/redis.py:103:5` · method · `django.core.cache.backends.redis.RedisCacheClient.set`
2363. `django/core/cache/backends/redis.py:139:5` · method · `django.core.cache.backends.redis.RedisCacheClient.set_many`
2364. `django/core/cache/backends/redis.py:111:5` · method · `django.core.cache.backends.redis.RedisCacheClient.touch`
2365. `django/core/cache/backends/redis.py:13:5` · method · `django.core.cache.backends.redis.RedisSerializer.__init__`
2366. `django/core/cache/backends/redis.py:16:5` · method · `django.core.cache.backends.redis.RedisSerializer.dumps`
2367. `django/core/cache/backends/redis.py:24:5` · method · `django.core.cache.backends.redis.RedisSerializer.loads`
2368. `django/core/cache/utils.py:6:1` · function · `django.core.cache.utils.make_template_fragment_key`
2369. `django/core/checks/messages.py:10:5` · method · `django.core.checks.messages.CheckMessage.__init__`
2370. `django/core/checks/messages.py:53:5` · method · `django.core.checks.messages.CheckMessage.is_silenced`
2371. `django/core/checks/model_checks.py:93:1` · function · `django.core.checks.model_checks._check_lazy_references`
2372. `django/core/checks/registry.py:30:5` · method · `django.core.checks.registry.CheckRegistry.__init__`
2373. `django/core/checks/registry.py:108:5` · method · `django.core.checks.registry.CheckRegistry.get_checks`
2374. `django/core/checks/registry.py:72:5` · method · `django.core.checks.registry.CheckRegistry.run_checks`
2375. `django/core/checks/registry.py:98:5` · method · `django.core.checks.registry.CheckRegistry.tag_exists`
2376. `django/core/checks/registry.py:101:5` · method · `django.core.checks.registry.CheckRegistry.tags_available`
2377. `django/core/checks/security/base.py:207:1` · function · `django.core.checks.security.base._check_secret_key`
2378. `django/core/checks/security/base.py:145:1` · function · `django.core.checks.security.base._security_middleware`
2379. `django/core/checks/security/base.py:149:1` · function · `django.core.checks.security.base._xframe_middleware`
2380. `django/core/checks/security/csrf.py:24:1` · function · `django.core.checks.security.csrf._csrf_middleware`
2381. `django/core/checks/security/sessions.py:98:1` · function · `django.core.checks.security.sessions._session_app`
2382. `django/core/checks/security/sessions.py:94:1` · function · `django.core.checks.security.sessions._session_middleware`
2383. `django/core/checks/security/sessions.py:36:1` · function · `django.core.checks.security.sessions.add_httponly_message`
2384. `django/core/checks/security/sessions.py:6:1` · function · `django.core.checks.security.sessions.add_session_cookie_message`
2385. `django/core/checks/urls.py:115:1` · function · `django.core.checks.urls.E006`
2386. `django/core/checks/urls.py:20:1` · function · `django.core.checks.urls.check_resolver`
2387. `django/core/checks/urls.py:78:1` · function · `django.core.checks.urls.get_warning_for_invalid_pattern`
2388. `django/core/exceptions.py:137:5` · method · `django.core.exceptions.ValidationError.__init__`
2389. `django/core/exceptions.py:194:5` · method · `django.core.exceptions.ValidationError.update_error_dict`
2390. `django/core/files/base.py:149:1` · function · `django.core.files.base.endswith_cr`
2391. `django/core/files/base.py:154:1` · function · `django.core.files.base.endswith_lf`
2392. `django/core/files/base.py:159:1` · function · `django.core.files.base.equals_lf`
2393. `django/core/files/base.py:126:5` · method · `django.core.files.base.ContentFile.__init__`
2394. `django/core/files/base.py:141:5` · method · `django.core.files.base.ContentFile.close`
2395. `django/core/files/base.py:137:5` · method · `django.core.files.base.ContentFile.open`
2396. `django/core/files/base.py:144:5` · method · `django.core.files.base.ContentFile.write`
2397. `django/core/files/base.py:11:5` · method · `django.core.files.base.File.__init__`
2398. `django/core/files/base.py:48:5` · method · `django.core.files.base.File.chunks`
2399. `django/core/files/base.py:117:5` · method · `django.core.files.base.File.close`
2400. `django/core/files/images.py:35:1` · function · `django.core.files.images.get_image_dimensions`
2401. `django/core/files/images.py:27:5` · method · `django.core.files.images.ImageFile._get_image_dimensions`
2402. `django/core/files/locks.py:25:1` · function · `django.core.files.locks._fd`
2403. `django/core/files/storage/__init__.py:22:5` · method · `django.core.files.storage.DefaultStorage._setup`
2404. `django/core/files/storage/base.py:142:5` · method · `django.core.files.storage.base.Storage.delete`
2405. `django/core/files/storage/base.py:150:5` · method · `django.core.files.storage.base.Storage.exists`
2406. `django/core/files/storage/base.py:117:5` · method · `django.core.files.storage.base.Storage.generate_filename`
2407. `django/core/files/storage/base.py:181:5` · method · `django.core.files.storage.base.Storage.get_accessed_time`
2408. `django/core/files/storage/base.py:67:5` · method · `django.core.files.storage.base.Storage.get_alternative_name`
2409. `django/core/files/storage/base.py:75:5` · method · `django.core.files.storage.base.Storage.get_available_name`
2410. `django/core/files/storage/base.py:190:5` · method · `django.core.files.storage.base.Storage.get_created_time`
2411. `django/core/files/storage/base.py:199:5` · method · `django.core.files.storage.base.Storage.get_modified_time`
2412. `django/core/files/storage/base.py:60:5` · method · `django.core.files.storage.base.Storage.get_valid_name`
2413. `django/core/files/storage/base.py:54:5` · method · `django.core.files.storage.base.Storage.is_name_available`
2414. `django/core/files/storage/base.py:159:5` · method · `django.core.files.storage.base.Storage.listdir`
2415. `django/core/files/storage/base.py:20:5` · method · `django.core.files.storage.base.Storage.open`
2416. `django/core/files/storage/base.py:131:5` · method · `django.core.files.storage.base.Storage.path`
2417. `django/core/files/storage/base.py:24:5` · method · `django.core.files.storage.base.Storage.save`
2418. `django/core/files/storage/base.py:168:5` · method · `django.core.files.storage.base.Storage.size`
2419. `django/core/files/storage/base.py:174:5` · method · `django.core.files.storage.base.Storage.url`
2420. `django/core/files/storage/filesystem.py:29:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.__init__`
2421. `django/core/files/storage/filesystem.py:228:5` · method · `django.core.files.storage.filesystem.FileSystemStorage._datetime_from_timestamp`
2422. `django/core/files/storage/filesystem.py:165:5` · method · `django.core.files.storage.filesystem.FileSystemStorage._ensure_location_group_id`
2423. `django/core/files/storage/filesystem.py:80:5` · method · `django.core.files.storage.filesystem.FileSystemStorage._open`
2424. `django/core/files/storage/filesystem.py:83:5` · method · `django.core.files.storage.filesystem.FileSystemStorage._save`
2425. `django/core/files/storage/filesystem.py:175:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.delete`
2426. `django/core/files/storage/filesystem.py:200:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.exists`
2427. `django/core/files/storage/filesystem.py:236:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.get_accessed_time`
2428. `django/core/files/storage/filesystem.py:195:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.get_alternative_name`
2429. `django/core/files/storage/filesystem.py:239:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.get_created_time`
2430. `django/core/files/storage/filesystem.py:242:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.get_modified_time`
2431. `django/core/files/storage/filesystem.py:190:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.is_name_available`
2432. `django/core/files/storage/filesystem.py:203:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.listdir`
2433. `django/core/files/storage/filesystem.py:214:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.path`
2434. `django/core/files/storage/filesystem.py:217:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.size`
2435. `django/core/files/storage/filesystem.py:220:5` · method · `django.core.files.storage.filesystem.FileSystemStorage.url`
2436. `django/core/files/storage/handler.py:12:5` · method · `django.core.files.storage.handler.StorageHandler.__init__`
2437. `django/core/files/storage/handler.py:38:5` · method · `django.core.files.storage.handler.StorageHandler.create_storage`
2438. `django/core/files/storage/memory.py:89:5` · method · `django.core.files.storage.memory.InMemoryDirNode.__init__`
2439. `django/core/files/storage/memory.py:140:5` · method · `django.core.files.storage.memory.InMemoryDirNode._resolve_child`
2440. `django/core/files/storage/memory.py:151:5` · method · `django.core.files.storage.memory.InMemoryDirNode.listdir`
2441. `django/core/files/storage/memory.py:160:5` · method · `django.core.files.storage.memory.InMemoryDirNode.remove_child`
2442. `django/core/files/storage/memory.py:93:5` · method · `django.core.files.storage.memory.InMemoryDirNode.resolve`
2443. `django/core/files/storage/memory.py:48:5` · method · `django.core.files.storage.memory.InMemoryFileNode.__init__`
2444. `django/core/files/storage/memory.py:66:5` · method · `django.core.files.storage.memory.InMemoryFileNode._convert_stream_content`
2445. `django/core/files/storage/memory.py:62:5` · method · `django.core.files.storage.memory.InMemoryFileNode._initialize_stream`
2446. `django/core/files/storage/memory.py:53:5` · method · `django.core.files.storage.memory.InMemoryFileNode.open`
2447. `django/core/files/storage/memory.py:58:5` · method · `django.core.files.storage.memory.InMemoryFileNode.write`
2448. `django/core/files/storage/memory.py:171:5` · method · `django.core.files.storage.memory.InMemoryStorage.__init__`
2449. `django/core/files/storage/memory.py:231:5` · method · `django.core.files.storage.memory.InMemoryStorage._open`
2450. `django/core/files/storage/memory.py:214:5` · method · `django.core.files.storage.memory.InMemoryStorage._relative_path`
2451. `django/core/files/storage/memory.py:218:5` · method · `django.core.files.storage.memory.InMemoryStorage._resolve`
2452. `django/core/files/storage/memory.py:238:5` · method · `django.core.files.storage.memory.InMemoryStorage._save`
2453. `django/core/files/storage/memory.py:258:5` · method · `django.core.files.storage.memory.InMemoryStorage.delete`
2454. `django/core/files/storage/memory.py:265:5` · method · `django.core.files.storage.memory.InMemoryStorage.exists`
2455. `django/core/files/storage/memory.py:255:5` · method · `django.core.files.storage.memory.InMemoryStorage.path`
2456. `django/core/files/storage/memory.py:28:5` · method · `django.core.files.storage.memory.TimingMixin._initialize_times`
2457. `django/core/files/storage/memory.py:33:5` · method · `django.core.files.storage.memory.TimingMixin._update_accessed_time`
2458. `django/core/files/storage/memory.py:36:5` · method · `django.core.files.storage.memory.TimingMixin._update_modified_time`
2459. `django/core/files/uploadedfile.py:101:5` · method · `django.core.files.uploadedfile.InMemoryUploadedFile.__init__`
2460. `django/core/files/uploadedfile.py:118:5` · method · `django.core.files.uploadedfile.InMemoryUploadedFile.chunks`
2461. `django/core/files/uploadedfile.py:114:5` · method · `django.core.files.uploadedfile.InMemoryUploadedFile.open`
2462. `django/core/files/uploadedfile.py:132:5` · method · `django.core.files.uploadedfile.SimpleUploadedFile.__init__`
2463. `django/core/files/uploadedfile.py:139:5` · classmethod · `django.core.files.uploadedfile.SimpleUploadedFile.from_dict`
2464. `django/core/files/uploadedfile.py:75:5` · method · `django.core.files.uploadedfile.TemporaryUploadedFile.__init__`
2465. `django/core/files/uploadedfile.py:86:5` · method · `django.core.files.uploadedfile.TemporaryUploadedFile.close`
2466. `django/core/files/uploadedfile.py:82:5` · method · `django.core.files.uploadedfile.TemporaryUploadedFile.temporary_file_path`
2467. `django/core/files/uploadedfile.py:30:5` · method · `django.core.files.uploadedfile.UploadedFile.__init__`
2468. `django/core/files/uploadedfile.py:51:5` · method · `django.core.files.uploadedfile.UploadedFile._set_name`
2469. `django/core/files/uploadhandler.py:76:5` · method · `django.core.files.uploadhandler.FileUploadHandler.__init__`
2470. `django/core/files/uploadhandler.py:135:5` · method · `django.core.files.uploadhandler.FileUploadHandler.file_complete`
2471. `django/core/files/uploadhandler.py:84:5` · method · `django.core.files.uploadhandler.FileUploadHandler.handle_raw_input`
2472. `django/core/files/uploadhandler.py:126:5` · method · `django.core.files.uploadhandler.FileUploadHandler.receive_data_chunk`
2473. `django/core/files/uploadhandler.py:146:5` · method · `django.core.files.uploadhandler.FileUploadHandler.upload_complete`
2474. `django/core/files/uploadhandler.py:153:5` · method · `django.core.files.uploadhandler.FileUploadHandler.upload_interrupted`
2475. `django/core/files/uploadhandler.py:237:5` · method · `django.core.files.uploadhandler.MemoryFileUploadHandler.file_complete`
2476. `django/core/files/uploadhandler.py:198:5` · method · `django.core.files.uploadhandler.MemoryFileUploadHandler.handle_raw_input`
2477. `django/core/files/uploadhandler.py:230:5` · method · `django.core.files.uploadhandler.MemoryFileUploadHandler.receive_data_chunk`
2478. `django/core/files/uploadhandler.py:37:5` · method · `django.core.files.uploadhandler.StopUpload.__init__`
2479. `django/core/files/uploadhandler.py:178:5` · method · `django.core.files.uploadhandler.TemporaryFileUploadHandler.file_complete`
2480. `django/core/files/uploadhandler.py:175:5` · method · `django.core.files.uploadhandler.TemporaryFileUploadHandler.receive_data_chunk`
2481. `django/core/files/uploadhandler.py:183:5` · method · `django.core.files.uploadhandler.TemporaryFileUploadHandler.upload_interrupted`
2482. `django/core/files/utils.py:7:1` · function · `django.core.files.utils.validate_file_name`
2483. `django/core/files/utils.py:55:5` · method · `django.core.files.utils.FileProxyMixin.readable`
2484. `django/core/files/utils.py:69:5` · method · `django.core.files.utils.FileProxyMixin.seekable`
2485. `django/core/files/utils.py:62:5` · method · `django.core.files.utils.FileProxyMixin.writable`
2486. `django/core/handlers/asgi.py:30:1` · function · `django.core.handlers.asgi.get_script_prefix`
2487. `django/core/handlers/asgi.py:150:5` · method · `django.core.handlers.asgi.ASGIHandler.__init__`
2488. `django/core/handlers/asgi.py:362:5` · classmethod · `django.core.handlers.asgi.ASGIHandler.chunk_bytes`
2489. `django/core/handlers/asgi.py:277:5` · method · `django.core.handlers.asgi.ASGIHandler.create_request`
2490. `django/core/handlers/asgi.py:294:5` · method · `django.core.handlers.asgi.ASGIHandler.handle_uncaught_exception`
2491. `django/core/handlers/asgi.py:49:5` · method · `django.core.handlers.asgi.ASGIRequest.__init__`
2492. `django/core/handlers/asgi.py:126:5` · method · `django.core.handlers.asgi.ASGIRequest._get_files`
2493. `django/core/handlers/asgi.py:118:5` · method · `django.core.handlers.asgi.ASGIRequest._get_post`
2494. `django/core/handlers/asgi.py:115:5` · method · `django.core.handlers.asgi.ASGIRequest._get_scheme`
2495. `django/core/handlers/asgi.py:138:5` · method · `django.core.handlers.asgi.ASGIRequest.close`
2496. `django/core/handlers/base.py:174:5` · method · `django.core.handlers.base.BaseHandler._get_response`
2497. `django/core/handlers/base.py:104:5` · method · `django.core.handlers.base.BaseHandler.adapt_method_mode`
2498. `django/core/handlers/base.py:317:5` · method · `django.core.handlers.base.BaseHandler.check_response`
2499. `django/core/handlers/base.py:136:5` · method · `django.core.handlers.base.BaseHandler.get_response`
2500. `django/core/handlers/base.py:26:5` · method · `django.core.handlers.base.BaseHandler.load_middleware`
2501. `django/core/handlers/base.py:345:5` · method · `django.core.handlers.base.BaseHandler.make_view_atomic`
2502. `django/core/handlers/base.py:356:5` · method · `django.core.handlers.base.BaseHandler.process_exception_by_middleware`
2503. `django/core/handlers/base.py:300:5` · method · `django.core.handlers.base.BaseHandler.resolve_request`
2504. `django/core/handlers/exception.py:24:1` · function · `django.core.handlers.exception.convert_exception_to_response`
2505. `django/core/handlers/exception.py:162:1` · function · `django.core.handlers.exception.get_exception_response`
2506. `django/core/handlers/exception.py:173:1` · function · `django.core.handlers.exception.handle_uncaught_exception`
2507. `django/core/handlers/exception.py:63:1` · function · `django.core.handlers.exception.response_for_exception`
2508. `django/core/handlers/wsgi.py:187:1` · function · `django.core.handlers.wsgi.get_bytes_from_wsgi`
2509. `django/core/handlers/wsgi.py:147:1` · function · `django.core.handlers.wsgi.get_path_info`
2510. `django/core/handlers/wsgi.py:154:1` · function · `django.core.handlers.wsgi.get_script_name`
2511. `django/core/handlers/wsgi.py:200:1` · function · `django.core.handlers.wsgi.get_str_from_wsgi`
2512. `django/core/handlers/wsgi.py:23:5` · method · `django.core.handlers.wsgi.LimitedStream.__init__`
2513. `django/core/handlers/wsgi.py:57:5` · method · `django.core.handlers.wsgi.WSGIRequest.__init__`
2514. `django/core/handlers/wsgi.py:91:5` · method · `django.core.handlers.wsgi.WSGIRequest._get_post`
2515. `django/core/handlers/wsgi.py:82:5` · method · `django.core.handlers.wsgi.WSGIRequest._get_scheme`
2516. `django/core/mail/__init__.py:122:1` · function · `django.core.mail.mail_admins`
2517. `django/core/mail/__init__.py:142:1` · function · `django.core.mail.mail_managers`
2518. `django/core/mail/__init__.py:59:1` · function · `django.core.mail.send_mail`
2519. `django/core/mail/__init__.py:95:1` · function · `django.core.mail.send_mass_mail`
2520. `django/core/mail/backends/base.py:40:5` · method · `django.core.mail.backends.base.BaseEmailBackend.close`
2521. `django/core/mail/backends/base.py:21:5` · method · `django.core.mail.backends.base.BaseEmailBackend.open`
2522. `django/core/mail/backends/base.py:55:5` · method · `django.core.mail.backends.base.BaseEmailBackend.send_messages`
2523. `django/core/mail/backends/console.py:28:5` · method · `django.core.mail.backends.console.EmailBackend.send_messages`
2524. `django/core/mail/backends/console.py:17:5` · method · `django.core.mail.backends.console.EmailBackend.write_message`
2525. `django/core/mail/backends/filebased.py:47:5` · method · `django.core.mail.backends.filebased.EmailBackend._get_filename`
2526. `django/core/mail/backends/filebased.py:61:5` · method · `django.core.mail.backends.filebased.EmailBackend.close`
2527. `django/core/mail/backends/filebased.py:55:5` · method · `django.core.mail.backends.filebased.EmailBackend.open`
2528. `django/core/mail/backends/filebased.py:42:5` · method · `django.core.mail.backends.filebased.EmailBackend.write_message`
2529. `django/core/mail/backends/locmem.py:26:5` · method · `django.core.mail.backends.locmem.EmailBackend.send_messages`
2530. `django/core/mail/backends/smtp.py:112:5` · method · `django.core.mail.backends.smtp.EmailBackend._close_connection`
2531. `django/core/mail/backends/smtp.py:162:5` · method · `django.core.mail.backends.smtp.EmailBackend._send`
2532. `django/core/mail/backends/smtp.py:125:5` · method · `django.core.mail.backends.smtp.EmailBackend.close`
2533. `django/core/mail/backends/smtp.py:69:5` · method · `django.core.mail.backends.smtp.EmailBackend.open`
2534. `django/core/mail/backends/smtp.py:138:5` · method · `django.core.mail.backends.smtp.EmailBackend.send_messages`
2535. `django/core/mail/message.py:56:1` · function · `django.core.mail.message.forbid_multi_line_headers`
2536. `django/core/mail/message.py:79:1` · function · `django.core.mail.message.sanitize_address`
2537. `django/core/mail/message.py:205:5` · method · `django.core.mail.message.EmailMessage.__init__`
2538. `django/core/mail/message.py:412:5` · method · `django.core.mail.message.EmailMessage._create_attachment`
2539. `django/core/mail/message.py:368:5` · method · `django.core.mail.message.EmailMessage._create_attachments`
2540. `django/core/mail/message.py:365:5` · method · `django.core.mail.message.EmailMessage._create_message`
2541. `django/core/mail/message.py:382:5` · method · `django.core.mail.message.EmailMessage._create_mime_attachment`
2542. `django/core/mail/message.py:428:5` · method · `django.core.mail.message.EmailMessage._set_list_header_if_not_empty`
2543. `django/core/mail/message.py:309:5` · method · `django.core.mail.message.EmailMessage.attach`
2544. `django/core/mail/message.py:349:5` · method · `django.core.mail.message.EmailMessage.attach_file`
2545. `django/core/mail/message.py:259:5` · method · `django.core.mail.message.EmailMessage.get_connection`
2546. `django/core/mail/message.py:266:5` · method · `django.core.mail.message.EmailMessage.message`
2547. `django/core/mail/message.py:294:5` · method · `django.core.mail.message.EmailMessage.recipients`
2548. `django/core/mail/message.py:301:5` · method · `django.core.mail.message.EmailMessage.send`
2549. `django/core/mail/message.py:449:5` · method · `django.core.mail.message.EmailMultiAlternatives.__init__`
2550. `django/core/mail/message.py:489:5` · method · `django.core.mail.message.EmailMultiAlternatives._create_message`
2551. `django/core/mail/message.py:483:5` · method · `django.core.mail.message.EmailMultiAlternatives.attach_alternative`
2552. `django/core/mail/message.py:139:5` · method · `django.core.mail.message.MIMEMixin.as_bytes`
2553. `django/core/mail/message.py:126:5` · method · `django.core.mail.message.MIMEMixin.as_string`
2554. `django/core/mail/message.py:161:5` · method · `django.core.mail.message.SafeMIMEText.__init__`
2555. `django/core/mail/message.py:169:5` · method · `django.core.mail.message.SafeMIMEText.set_payload`
2556. `django/core/mail/utils.py:16:5` · method · `django.core.mail.utils.CachedDnsName.get_fqdn`
2557. `django/core/management/__init__.py:439:1` · function · `django.core.management.execute_from_command_line`
2558. `django/core/management/__init__.py:29:1` · function · `django.core.management.find_commands`
2559. `django/core/management/__init__.py:42:1` · function · `django.core.management.load_command_class`
2560. `django/core/management/__init__.py:202:5` · method · `django.core.management.ManagementUtility.__init__`
2561. `django/core/management/__init__.py:278:5` · method · `django.core.management.ManagementUtility.autocomplete`
2562. `django/core/management/__init__.py:353:5` · method · `django.core.management.ManagementUtility.execute`
2563. `django/core/management/__init__.py:246:5` · method · `django.core.management.ManagementUtility.fetch_command`
2564. `django/core/management/__init__.py:209:5` · method · `django.core.management.ManagementUtility.main_help_text`
2565. `django/core/management/base.py:90:1` · function · `django.core.management.base.handle_default_options`
2566. `django/core/management/base.py:102:1` · function · `django.core.management.base.no_translations`
2567. `django/core/management/base.py:637:5` · method · `django.core.management.base.AppCommand.add_arguments`
2568. `django/core/management/base.py:278:5` · method · `django.core.management.base.BaseCommand.__init__`
2569. `django/core/management/base.py:378:5` · method · `django.core.management.base.BaseCommand.add_arguments`
2570. `django/core/management/base.py:583:5` · method · `django.core.management.base.BaseCommand.check_migrations`
2571. `django/core/management/base.py:476:5` · method · `django.core.management.base.BaseCommand.get_check_kwargs`
2572. `django/core/management/base.py:294:5` · method · `django.core.management.base.BaseCommand.get_version`
2573. `django/core/management/base.py:395:5` · method · `django.core.management.base.BaseCommand.print_help`
2574. `django/core/management/base.py:403:5` · method · `django.core.management.base.BaseCommand.run_from_argv`
2575. `django/core/management/base.py:74:5` · method · `django.core.management.base.CommandParser.error`
2576. `django/core/management/base.py:66:5` · method · `django.core.management.base.CommandParser.parse_args`
2577. `django/core/management/base.py:137:5` · method · `django.core.management.base.DjangoHelpFormatter._reordered_actions`
2578. `django/core/management/base.py:145:5` · method · `django.core.management.base.DjangoHelpFormatter.add_arguments`
2579. `django/core/management/base.py:693:5` · method · `django.core.management.base.LabelCommand.add_arguments`
2580. `django/core/management/base.py:165:5` · method · `django.core.management.base.OutputWrapper.__init__`
2581. `django/core/management/base.py:173:5` · method · `django.core.management.base.OutputWrapper.flush`
2582. `django/core/management/base.py:177:5` · method · `django.core.management.base.OutputWrapper.isatty`
2583. `django/core/management/base.py:180:5` · method · `django.core.management.base.OutputWrapper.write`
2584. `django/core/management/color.py:114:1` · function · `django.core.management.color.color_style`
2585. `django/core/management/color.py:74:1` · function · `django.core.management.color.make_style`
2586. `django/core/management/color.py:28:1` · function · `django.core.management.color.supports_color`
2587. `django/core/management/commands/check.py:13:5` · method · `django.core.management.commands.check.Command.add_arguments`
2588. `django/core/management/commands/compilemessages.py:12:1` · function · `django.core.management.commands.compilemessages.has_bom`
2589. `django/core/management/commands/compilemessages.py:20:1` · function · `django.core.management.commands.compilemessages.is_dir_writable`
2590. `django/core/management/commands/compilemessages.py:37:5` · method · `django.core.management.commands.compilemessages.Command.add_arguments`
2591. `django/core/management/commands/compilemessages.py:142:5` · method · `django.core.management.commands.compilemessages.Command.compile_messages`
2592. `django/core/management/commands/createcachetable.py:20:5` · method · `django.core.management.commands.createcachetable.Command.add_arguments`
2593. `django/core/management/commands/createcachetable.py:57:5` · method · `django.core.management.commands.createcachetable.Command.create_table`
2594. `django/core/management/commands/dbshell.py:15:5` · method · `django.core.management.commands.dbshell.Command.add_arguments`
2595. `django/core/management/commands/diffsettings.py:15:5` · method · `django.core.management.commands.diffsettings.Command.add_arguments`
2596. `django/core/management/commands/dumpdata.py:36:5` · method · `django.core.management.commands.dumpdata.Command.add_arguments`
2597. `django/core/management/commands/flush.py:17:5` · method · `django.core.management.commands.flush.Command.add_arguments`
2598. `django/core/management/commands/inspectdb.py:18:5` · method · `django.core.management.commands.inspectdb.Command.add_arguments`
2599. `django/core/management/commands/inspectdb.py:329:5` · method · `django.core.management.commands.inspectdb.Command.get_field_type`
2600. `django/core/management/commands/inspectdb.py:370:5` · method · `django.core.management.commands.inspectdb.Command.get_meta`
2601. `django/core/management/commands/inspectdb.py:55:5` · method · `django.core.management.commands.inspectdb.Command.handle_inspection`
2602. `django/core/management/commands/inspectdb.py:265:5` · method · `django.core.management.commands.inspectdb.Command.normalize_col_name`
2603. `django/core/management/commands/inspectdb.py:325:5` · method · `django.core.management.commands.inspectdb.Command.normalize_table_name`
2604. `django/core/management/commands/loaddata.py:432:1` · function · `django.core.management.commands.loaddata.humanize`
2605. `django/core/management/commands/loaddata.py:51:5` · method · `django.core.management.commands.loaddata.Command.add_arguments`
2606. `django/core/management/commands/loaddata.py:305:5` · method · `django.core.management.commands.loaddata.Command.find_fixture_files_in_dir`
2607. `django/core/management/commands/loaddata.py:282:5` · method · `django.core.management.commands.loaddata.Command.get_fixture_name_and_dirs`
2608. `django/core/management/commands/loaddata.py:292:5` · method · `django.core.management.commands.loaddata.Command.get_targets`
2609. `django/core/management/commands/loaddata.py:226:5` · method · `django.core.management.commands.loaddata.Command.load_label`
2610. `django/core/management/commands/loaddata.py:140:5` · method · `django.core.management.commands.loaddata.Command.loaddata`
2611. `django/core/management/commands/loaddata.py:386:5` · method · `django.core.management.commands.loaddata.Command.parse_name`
2612. `django/core/management/commands/loaddata.py:130:5` · method · `django.core.management.commands.loaddata.Command.reset_sequences`
2613. `django/core/management/commands/loaddata.py:198:5` · method · `django.core.management.commands.loaddata.Command.save_obj`
2614. `django/core/management/commands/loaddata.py:428:5` · method · `django.core.management.commands.loaddata.SingleZipReader.read`
2615. `django/core/management/commands/makemessages.py:42:1` · function · `django.core.management.commands.makemessages.is_valid_locale`
2616. `django/core/management/commands/makemessages.py:157:1` · function · `django.core.management.commands.makemessages.normalize_eols`
2617. `django/core/management/commands/makemessages.py:172:1` · function · `django.core.management.commands.makemessages.write_pot_file`
2618. `django/core/management/commands/makemessages.py:75:5` · method · `django.core.management.commands.makemessages.BuildFile.__init__`
2619. `django/core/management/commands/makemessages.py:145:5` · method · `django.core.management.commands.makemessages.BuildFile.cleanup`
2620. `django/core/management/commands/makemessages.py:119:5` · method · `django.core.management.commands.makemessages.BuildFile.postprocess_messages`
2621. `django/core/management/commands/makemessages.py:102:5` · method · `django.core.management.commands.makemessages.BuildFile.preprocess`
2622. `django/core/management/commands/makemessages.py:218:5` · method · `django.core.management.commands.makemessages.Command.add_arguments`
2623. `django/core/management/commands/makemessages.py:489:5` · method · `django.core.management.commands.makemessages.Command.build_potfiles`
2624. `django/core/management/commands/makemessages.py:738:5` · method · `django.core.management.commands.makemessages.Command.copy_plural_forms`
2625. `django/core/management/commands/makemessages.py:522:5` · method · `django.core.management.commands.makemessages.Command.find_files`
2626. `django/core/management/commands/makemessages.py:576:5` · method · `django.core.management.commands.makemessages.Command.process_files`
2627. `django/core/management/commands/makemessages.py:588:5` · method · `django.core.management.commands.makemessages.Command.process_locale_dir`
2628. `django/core/management/commands/makemessages.py:516:5` · method · `django.core.management.commands.makemessages.Command.remove_potfiles`
2629. `django/core/management/commands/makemessages.py:693:5` · method · `django.core.management.commands.makemessages.Command.write_po_file`
2630. `django/core/management/commands/makemessages.py:48:5` · method · `django.core.management.commands.makemessages.TranslatableFile.__init__`
2631. `django/core/management/commands/makemigrations.py:30:5` · method · `django.core.management.commands.makemigrations.Command.add_arguments`
2632. `django/core/management/commands/makemigrations.py:398:5` · staticmethod · `django.core.management.commands.makemigrations.Command.get_relative_path`
2633. `django/core/management/commands/makemigrations.py:407:5` · method · `django.core.management.commands.makemigrations.Command.handle_merge`
2634. `django/core/management/commands/makemigrations.py:102:5` · method · `django.core.management.commands.makemigrations.Command.log`
2635. `django/core/management/commands/makemigrations.py:335:5` · method · `django.core.management.commands.makemigrations.Command.write_migration_files`
2636. `django/core/management/commands/makemigrations.py:264:5` · method · `django.core.management.commands.makemigrations.Command.write_to_last_migration_files`
2637. `django/core/management/commands/migrate.py:23:5` · method · `django.core.management.commands.migrate.Command.add_arguments`
2638. `django/core/management/commands/migrate.py:487:5` · staticmethod · `django.core.management.commands.migrate.Command.describe_operation`
2639. `django/core/management/commands/migrate.py:92:5` · method · `django.core.management.commands.migrate.Command.get_check_kwargs`
2640. `django/core/management/commands/migrate.py:389:5` · method · `django.core.management.commands.migrate.Command.migration_progress_callback`
2641. `django/core/management/commands/migrate.py:429:5` · method · `django.core.management.commands.migrate.Command.sync_apps`
2642. `django/core/management/commands/optimizemigration.py:18:5` · method · `django.core.management.commands.optimizemigration.Command.add_arguments`
2643. `django/core/management/commands/runserver.py:39:5` · method · `django.core.management.commands.runserver.Command.add_arguments`
2644. `django/core/management/commands/runserver.py:75:5` · method · `django.core.management.commands.runserver.Command.get_check_kwargs`
2645. `django/core/management/commands/runserver.py:172:5` · method · `django.core.management.commands.runserver.Command.on_bind`
2646. `django/core/management/commands/sendtestemail.py:15:5` · method · `django.core.management.commands.sendtestemail.Command.add_arguments`
2647. `django/core/management/commands/shell.py:25:5` · method · `django.core.management.commands.shell.Command.add_arguments`
2648. `django/core/management/commands/shell.py:62:5` · method · `django.core.management.commands.shell.Command.bpython`
2649. `django/core/management/commands/shell.py:124:5` · method · `django.core.management.commands.shell.Command.get_auto_imports`
2650. `django/core/management/commands/shell.py:57:5` · method · `django.core.management.commands.shell.Command.ipython`
2651. `django/core/management/commands/shell.py:67:5` · method · `django.core.management.commands.shell.Command.python`
2652. `django/core/management/commands/showmigrations.py:69:5` · method · `django.core.management.commands.showmigrations.Command._validate_app_names`
2653. `django/core/management/commands/showmigrations.py:13:5` · method · `django.core.management.commands.showmigrations.Command.add_arguments`
2654. `django/core/management/commands/showmigrations.py:80:5` · method · `django.core.management.commands.showmigrations.Command.show_list`
2655. `django/core/management/commands/showmigrations.py:135:5` · method · `django.core.management.commands.showmigrations.Command.show_plan`
2656. `django/core/management/commands/sqlflush.py:14:5` · method · `django.core.management.commands.sqlflush.Command.add_arguments`
2657. `django/core/management/commands/sqlmigrate.py:12:5` · method · `django.core.management.commands.sqlmigrate.Command.add_arguments`
2658. `django/core/management/commands/sqlsequencereset.py:12:5` · method · `django.core.management.commands.sqlsequencereset.Command.add_arguments`
2659. `django/core/management/commands/squashmigrations.py:22:5` · method · `django.core.management.commands.squashmigrations.Command.add_arguments`
2660. `django/core/management/commands/squashmigrations.py:255:5` · method · `django.core.management.commands.squashmigrations.Command.find_migration`
2661. `django/core/management/commands/test.py:26:5` · method · `django.core.management.commands.test.Command.add_arguments`
2662. `django/core/management/commands/test.py:17:5` · method · `django.core.management.commands.test.Command.run_from_argv`
2663. `django/core/management/commands/testserver.py:11:5` · method · `django.core.management.commands.testserver.Command.add_arguments`
2664. `django/core/management/sql.py:7:1` · function · `django.core.management.sql.sql_flush`
2665. `django/core/management/templates.py:46:5` · method · `django.core.management.templates.TemplateCommand.add_arguments`
2666. `django/core/management/templates.py:388:5` · method · `django.core.management.templates.TemplateCommand.apply_umask`
2667. `django/core/management/templates.py:291:5` · method · `django.core.management.templates.TemplateCommand.download`
2668. `django/core/management/templates.py:363:5` · method · `django.core.management.templates.TemplateCommand.extract`
2669. `django/core/management/templates.py:234:5` · method · `django.core.management.templates.TemplateCommand.handle_template`
2670. `django/core/management/templates.py:394:5` · method · `django.core.management.templates.TemplateCommand.make_writeable`
2671. `django/core/management/templates.py:353:5` · method · `django.core.management.templates.TemplateCommand.splitext`
2672. `django/core/management/templates.py:260:5` · method · `django.core.management.templates.TemplateCommand.validate_name`
2673. `django/core/management/utils.py:56:1` · function · `django.core.management.utils.find_command`
2674. `django/core/management/utils.py:162:1` · function · `django.core.management.utils.find_formatters`
2675. `django/core/management/utils.py:116:1` · function · `django.core.management.utils.get_command_line_option`
2676. `django/core/management/utils.py:81:1` · function · `django.core.management.utils.get_random_secret_key`
2677. `django/core/management/utils.py:34:1` · function · `django.core.management.utils.handle_extensions`
2678. `django/core/management/utils.py:147:1` · function · `django.core.management.utils.is_ignored_path`
2679. `django/core/management/utils.py:132:1` · function · `django.core.management.utils.normalize_path_patterns`
2680. `django/core/management/utils.py:89:1` · function · `django.core.management.utils.parse_apps_and_model_labels`
2681. `django/core/management/utils.py:17:1` · function · `django.core.management.utils.popen_wrapper`
2682. `django/core/paginator.py:182:5` · method · `django.core.paginator.Page.__init__`
2683. `django/core/paginator.py:230:5` · method · `django.core.paginator.Page.end_index`
2684. `django/core/paginator.py:205:5` · method · `django.core.paginator.Page.has_next`
2685. `django/core/paginator.py:211:5` · method · `django.core.paginator.Page.has_other_pages`
2686. `django/core/paginator.py:214:5` · method · `django.core.paginator.Page.next_page_number`
2687. `django/core/paginator.py:217:5` · method · `django.core.paginator.Page.previous_page_number`
2688. `django/core/paginator.py:220:5` · method · `django.core.paginator.Page.start_index`
2689. `django/core/paginator.py:37:5` · method · `django.core.paginator.Paginator.__init__`
2690. `django/core/paginator.py:129:5` · method · `django.core.paginator.Paginator._check_object_list_is_ordered`
2691. `django/core/paginator.py:74:5` · method · `django.core.paginator.Paginator.get_page`
2692. `django/core/paginator.py:87:5` · method · `django.core.paginator.Paginator.page`
2693. `django/core/paginator.py:60:5` · method · `django.core.paginator.Paginator.validate_number`
2694. `django/core/serializers/__init__.py:149:1` · function · `django.core.serializers._load_serializers`
2695. `django/core/serializers/__init__.py:120:1` · function · `django.core.serializers.get_deserializer`
2696. `django/core/serializers/__init__.py:114:1` · function · `django.core.serializers.get_public_serializer_formats`
2697. `django/core/serializers/__init__.py:100:1` · function · `django.core.serializers.get_serializer`
2698. `django/core/serializers/__init__.py:108:1` · function · `django.core.serializers.get_serializer_formats`
2699. `django/core/serializers/__init__.py:55:1` · function · `django.core.serializers.register_serializer`
2700. `django/core/serializers/__init__.py:167:1` · function · `django.core.serializers.sort_dependencies`
2701. `django/core/serializers/__init__.py:91:1` · function · `django.core.serializers.unregister_serializer`
2702. `django/core/serializers/__init__.py:48:5` · method · `django.core.serializers.BadSerializer.__init__`
2703. `django/core/serializers/base.py:302:1` · function · `django.core.serializers.base.build_instance`
2704. `django/core/serializers/base.py:363:1` · function · `django.core.serializers.base.deserialize_fk_value`
2705. `django/core/serializers/base.py:328:1` · function · `django.core.serializers.base.deserialize_m2m_values`
2706. `django/core/serializers/base.py:29:5` · classmethod · `django.core.serializers.base.DeserializationError.WithData`
2707. `django/core/serializers/base.py:249:5` · method · `django.core.serializers.base.DeserializedObject.__init__`
2708. `django/core/serializers/base.py:274:5` · method · `django.core.serializers.base.DeserializedObject.save_deferred_fields`
2709. `django/core/serializers/base.py:43:5` · method · `django.core.serializers.base.M2MDeserializationError.__init__`
2710. `django/core/serializers/base.py:51:5` · method · `django.core.serializers.base.ProgressBar.__init__`
2711. `django/core/serializers/base.py:56:5` · method · `django.core.serializers.base.ProgressBar.update`
2712. `django/core/serializers/base.py:173:5` · method · `django.core.serializers.base.Serializer.end_object`
2713. `django/core/serializers/base.py:159:5` · method · `django.core.serializers.base.Serializer.end_serialization`
2714. `django/core/serializers/base.py:203:5` · method · `django.core.serializers.base.Serializer.getvalue`
2715. `django/core/serializers/base.py:179:5` · method · `django.core.serializers.base.Serializer.handle_field`
2716. `django/core/serializers/base.py:187:5` · method · `django.core.serializers.base.Serializer.handle_fk_field`
2717. `django/core/serializers/base.py:195:5` · method · `django.core.serializers.base.Serializer.handle_m2m_field`
2718. `django/core/serializers/base.py:165:5` · method · `django.core.serializers.base.Serializer.start_object`
2719. `django/core/serializers/base.py:151:5` · method · `django.core.serializers.base.Serializer.start_serialization`
2720. `django/core/serializers/json.py:76:5` · method · `django.core.serializers.json.Deserializer._handle_object`
2721. `django/core/serializers/json.py:91:5` · method · `django.core.serializers.json.DjangoJSONEncoder.default`
2722. `django/core/serializers/json.py:23:5` · method · `django.core.serializers.json.Serializer._init_options`
2723. `django/core/serializers/json.py:45:5` · method · `django.core.serializers.json.Serializer.end_object`
2724. `django/core/serializers/json.py:38:5` · method · `django.core.serializers.json.Serializer.end_serialization`
2725. `django/core/serializers/json.py:57:5` · method · `django.core.serializers.json.Serializer.getvalue`
2726. `django/core/serializers/json.py:34:5` · method · `django.core.serializers.json.Serializer.start_serialization`
2727. `django/core/serializers/jsonl.py:61:5` · staticmethod · `django.core.serializers.jsonl.Deserializer._get_lines`
2728. `django/core/serializers/jsonl.py:52:5` · method · `django.core.serializers.jsonl.Deserializer._handle_object`
2729. `django/core/serializers/jsonl.py:18:5` · method · `django.core.serializers.jsonl.Serializer._init_options`
2730. `django/core/serializers/jsonl.py:31:5` · method · `django.core.serializers.jsonl.Serializer.end_object`
2731. `django/core/serializers/jsonl.py:37:5` · method · `django.core.serializers.jsonl.Serializer.getvalue`
2732. `django/core/serializers/jsonl.py:28:5` · method · `django.core.serializers.jsonl.Serializer.start_serialization`
2733. `django/core/serializers/python.py:215:5` · staticmethod · `django.core.serializers.python.Deserializer._get_model_from_node`
2734. `django/core/serializers/python.py:209:5` · method · `django.core.serializers.python.Deserializer._handle_fk_field_node`
2735. `django/core/serializers/python.py:204:5` · method · `django.core.serializers.python.Deserializer._handle_m2m_field_node`
2736. `django/core/serializers/python.py:130:5` · method · `django.core.serializers.python.Deserializer._handle_object`
2737. `django/core/serializers/python.py:42:5` · method · `django.core.serializers.python.Serializer._value_from_field`
2738. `django/core/serializers/python.py:31:5` · method · `django.core.serializers.python.Serializer.end_object`
2739. `django/core/serializers/python.py:25:5` · method · `django.core.serializers.python.Serializer.end_serialization`
2740. `django/core/serializers/python.py:35:5` · method · `django.core.serializers.python.Serializer.get_dump_object`
2741. `django/core/serializers/python.py:51:5` · method · `django.core.serializers.python.Serializer.handle_field`
2742. `django/core/serializers/python.py:54:5` · method · `django.core.serializers.python.Serializer.handle_fk_field`
2743. `django/core/serializers/python.py:67:5` · method · `django.core.serializers.python.Serializer.handle_m2m_field`
2744. `django/core/serializers/pyyaml.py:81:5` · method · `django.core.serializers.pyyaml.Deserializer._handle_object`
2745. `django/core/serializers/pyyaml.py:26:5` · method · `django.core.serializers.pyyaml.DjangoSafeDumper.represent_decimal`
2746. `django/core/serializers/pyyaml.py:29:5` · method · `django.core.serializers.pyyaml.DjangoSafeDumper.represent_ordered_dict`
2747. `django/core/serializers/pyyaml.py:47:5` · method · `django.core.serializers.pyyaml.Serializer._value_from_field`
2748. `django/core/serializers/pyyaml.py:59:5` · method · `django.core.serializers.pyyaml.Serializer.end_serialization`
2749. `django/core/serializers/pyyaml.py:63:5` · method · `django.core.serializers.pyyaml.Serializer.getvalue`
2750. `django/core/serializers/xml_serializer.py:416:1` · function · `django.core.serializers.xml_serializer.getInnerText`
2751. `django/core/serializers/xml_serializer.py:422:1` · function · `django.core.serializers.xml_serializer.getInnerTextList`
2752. `django/core/serializers/xml_serializer.py:457:5` · method · `django.core.serializers.xml_serializer.DefusedExpatParser.entity_decl`
2753. `django/core/serializers/xml_serializer.py:466:5` · method · `django.core.serializers.xml_serializer.DefusedExpatParser.external_entity_ref_handler`
2754. `django/core/serializers/xml_serializer.py:469:5` · method · `django.core.serializers.xml_serializer.DefusedExpatParser.reset`
2755. `django/core/serializers/xml_serializer.py:454:5` · method · `django.core.serializers.xml_serializer.DefusedExpatParser.start_doctype_decl`
2756. `django/core/serializers/xml_serializer.py:462:5` · method · `django.core.serializers.xml_serializer.DefusedExpatParser.unparsed_entity_decl`
2757. `django/core/serializers/xml_serializer.py:396:5` · method · `django.core.serializers.xml_serializer.Deserializer._get_model_from_node`
2758. `django/core/serializers/xml_serializer.py:315:5` · method · `django.core.serializers.xml_serializer.Deserializer._handle_fk_field_node`
2759. `django/core/serializers/xml_serializer.py:356:5` · method · `django.core.serializers.xml_serializer.Deserializer._handle_m2m_field_node`
2760. `django/core/serializers/xml_serializer.py:238:5` · method · `django.core.serializers.xml_serializer.Deserializer._handle_object`
2761. `django/core/serializers/xml_serializer.py:226:5` · method · `django.core.serializers.xml_serializer.Deserializer._make_parser`
2762. `django/core/serializers/xml_serializer.py:196:5` · method · `django.core.serializers.xml_serializer.Serializer._start_relational_field`
2763. `django/core/serializers/xml_serializer.py:83:5` · method · `django.core.serializers.xml_serializer.Serializer.end_object`
2764. `django/core/serializers/xml_serializer.py:57:5` · method · `django.core.serializers.xml_serializer.Serializer.end_serialization`
2765. `django/core/serializers/xml_serializer.py:90:5` · method · `django.core.serializers.xml_serializer.Serializer.handle_field`
2766. `django/core/serializers/xml_serializer.py:123:5` · method · `django.core.serializers.xml_serializer.Serializer.handle_fk_field`
2767. `django/core/serializers/xml_serializer.py:148:5` · method · `django.core.serializers.xml_serializer.Serializer.handle_m2m_field`
2768. `django/core/serializers/xml_serializer.py:41:5` · method · `django.core.serializers.xml_serializer.Serializer.indent`
2769. `django/core/serializers/xml_serializer.py:65:5` · method · `django.core.serializers.xml_serializer.Serializer.start_object`
2770. `django/core/serializers/xml_serializer.py:47:5` · method · `django.core.serializers.xml_serializer.Serializer.start_serialization`
2771. `django/core/servers/basehttp.py:28:1` · function · `django.core.servers.basehttp.get_internal_wsgi_application`
2772. `django/core/servers/basehttp.py:56:1` · function · `django.core.servers.basehttp.is_broken_pipe_error`
2773. `django/core/servers/basehttp.py:132:5` · method · `django.core.servers.basehttp.ServerHandler.cleanup_headers`
2774. `django/core/servers/basehttp.py:156:5` · method · `django.core.servers.basehttp.ServerHandler.close`
2775. `django/core/servers/basehttp.py:160:5` · method · `django.core.servers.basehttp.ServerHandler.finish_response`
2776. `django/core/servers/basehttp.py:105:5` · method · `django.core.servers.basehttp.ThreadedWSGIServer._close_connections`
2777. `django/core/servers/basehttp.py:109:5` · method · `django.core.servers.basehttp.ThreadedWSGIServer.close_request`
2778. `django/core/servers/basehttp.py:97:5` · method · `django.core.servers.basehttp.ThreadedWSGIServer.process_request_thread`
2779. `django/core/servers/basehttp.py:215:5` · method · `django.core.servers.basehttp.WSGIRequestHandler.get_environ`
2780. `django/core/servers/basehttp.py:226:5` · method · `django.core.servers.basehttp.WSGIRequestHandler.handle`
2781. `django/core/servers/basehttp.py:236:5` · method · `django.core.servers.basehttp.WSGIRequestHandler.handle_one_request`
2782. `django/core/servers/basehttp.py:79:5` · method · `django.core.servers.basehttp.WSGIServer.handle_error`
2783. `django/core/signing.py:104:1` · function · `django.core.signing._cookie_signer_key`
2784. `django/core/signing.py:114:1` · function · `django.core.signing._cookie_signer_legacy_salt`
2785. `django/core/signing.py:109:1` · function · `django.core.signing._cookie_signer_salt`
2786. `django/core/signing.py:76:1` · function · `django.core.signing.b62_decode`
2787. `django/core/signing.py:64:1` · function · `django.core.signing.b62_encode`
2788. `django/core/signing.py:93:1` · function · `django.core.signing.b64_decode`
2789. `django/core/signing.py:89:1` · function · `django.core.signing.b64_encode`
2790. `django/core/signing.py:98:1` · function · `django.core.signing.base64_hmac`
2791. `django/core/signing.py:133:1` · function · `django.core.signing.get_cookie_signer`
2792. `django/core/signing.py:148:5` · method · `django.core.signing.JSONSerializer.dumps`
2793. `django/core/signing.py:151:5` · method · `django.core.signing.JSONSerializer.loads`
2794. `django/core/signing.py:227:5` · method · `django.core.signing.Signer.sign`
2795. `django/core/signing.py:223:5` · method · `django.core.signing.Signer.signature`
2796. `django/core/signing.py:230:5` · method · `django.core.signing.Signer.unsign`
2797. `django/core/signing.py:282:5` · method · `django.core.signing.TimestampSigner.sign`
2798. `django/core/signing.py:279:5` · method · `django.core.signing.TimestampSigner.timestamp`
2799. `django/core/signing.py:286:5` · method · `django.core.signing.TimestampSigner.unsign`
2800. `django/core/validators.py:639:1` · function · `django.core.validators.get_available_image_extensions`
2801. `django/core/validators.py:363:1` · function · `django.core.validators.int_list_validator`
2802. `django/core/validators.py:345:1` · function · `django.core.validators.ip_address_validators`
2803. `django/core/validators.py:649:1` · function · `django.core.validators.validate_image_file_extension`
2804. `django/core/validators.py:205:1` · function · `django.core.validators.validate_integer`
2805. `django/core/validators.py:324:1` · function · `django.core.validators.validate_ipv46_address`
2806. `django/core/validators.py:304:1` · function · `django.core.validators.validate_ipv4_address`
2807. `django/core/validators.py:315:1` · function · `django.core.validators.validate_ipv6_address`
2808. `django/core/validators.py:384:5` · method · `django.core.validators.BaseValidator.__init__`
2809. `django/core/validators.py:407:5` · method · `django.core.validators.BaseValidator.compare`
2810. `django/core/validators.py:534:5` · method · `django.core.validators.DecimalValidator.__init__`
2811. `django/core/validators.py:236:5` · method · `django.core.validators.EmailValidator.__init__`
2812. `django/core/validators.py:260:5` · method · `django.core.validators.EmailValidator.validate_domain_part`
2813. `django/core/validators.py:602:5` · method · `django.core.validators.FileExtensionValidator.__init__`
2814. `django/core/validators.py:662:5` · method · `django.core.validators.ProhibitNullCharactersValidator.__init__`
2815. `django/core/validators.py:27:5` · method · `django.core.validators.RegexValidator.__init__`
2816. `django/core/validators.py:437:5` · method · `django.core.validators.StepValueValidator.__init__`
2817. `django/core/validators.py:465:5` · method · `django.core.validators.StepValueValidator.compare`
2818. `django/core/wsgi.py:5:1` · function · `django.core.wsgi.get_wsgi_application`
2819. `django/db/backends/base/base.py:310:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._close`
2820. `django/db/backends/base/base.py:300:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._commit`
2821. `django/db/backends/base/base.py:294:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._cursor`
2822. `django/db/backends/base/base.py:283:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._prepare_cursor`
2823. `django/db/backends/base/base.py:305:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._rollback`
2824. `django/db/backends/base/base.py:365:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._savepoint`
2825. `django/db/backends/base/base.py:377:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._savepoint_allowed`
2826. `django/db/backends/base/base.py:373:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._savepoint_commit`
2827. `django/db/backends/base/base.py:369:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._savepoint_rollback`
2828. `django/db/backends/base/base.py:442:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper._set_autocommit`
2829. `django/db/backends/base/base.py:190:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.check_database_version_supported`
2830. `django/db/backends/base/base.py:263:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.check_settings`
2831. `django/db/backends/base/base.py:228:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.create_cursor`
2832. `django/db/backends/base/base.py:452:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.get_autocommit`
2833. `django/db/backends/base/base.py:208:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.get_connection_params`
2834. `django/db/backends/base/base.py:183:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.get_database_version`
2835. `django/db/backends/base/base.py:215:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.get_new_connection`
2836. `django/db/backends/base/base.py:494:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.get_rollback`
2837. `django/db/backends/base/base.py:222:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.init_connection_state`
2838. `django/db/backends/base/base.py:457:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.set_autocommit`
2839. `django/db/backends/base/base.py:502:5` · method · `django.db.backends.base.base.BaseDatabaseWrapper.set_rollback`
2840. `django/db/backends/base/client.py:12:5` · method · `django.db.backends.base.client.BaseDatabaseClient.__init__`
2841. `django/db/backends/base/client.py:23:5` · method · `django.db.backends.base.client.BaseDatabaseClient.runshell`
2842. `django/db/backends/base/client.py:17:5` · classmethod · `django.db.backends.base.client.BaseDatabaseClient.settings_to_cmd_args_env`
2843. `django/db/backends/base/creation.py:23:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.__init__`
2844. `django/db/backends/base/creation.py:274:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation._clone_test_db`
2845. `django/db/backends/base/creation.py:192:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation._create_test_db`
2846. `django/db/backends/base/creation.py:318:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation._destroy_test_db`
2847. `django/db/backends/base/creation.py:189:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation._execute_create_test_db`
2848. `django/db/backends/base/creation.py:169:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation._get_database_display_str`
2849. `django/db/backends/base/creation.py:178:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation._get_test_db_name`
2850. `django/db/backends/base/creation.py:26:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation._nodb_cursor`
2851. `django/db/backends/base/creation.py:239:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.clone_test_db`
2852. `django/db/backends/base/creation.py:32:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.create_test_db`
2853. `django/db/backends/base/creation.py:148:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.deserialize_db_from_string`
2854. `django/db/backends/base/creation.py:283:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.destroy_test_db`
2855. `django/db/backends/base/creation.py:261:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.get_test_db_clone_settings`
2856. `django/db/backends/base/creation.py:29:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.log`
2857. `django/db/backends/base/creation.py:331:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.mark_expected_failures_and_skips`
2858. `django/db/backends/base/creation.py:113:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.serialize_db_to_string`
2859. `django/db/backends/base/creation.py:106:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.set_as_test_mirror`
2860. `django/db/backends/base/creation.py:377:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.setup_worker_connection`
2861. `django/db/backends/base/creation.py:363:5` · method · `django.db.backends.base.creation.BaseDatabaseCreation.test_db_signature`
2862. `django/db/backends/base/features.py:394:5` · method · `django.db.backends.base.features.BaseDatabaseFeatures.__init__`
2863. `django/db/backends/base/features.py:416:5` · method · `django.db.backends.base.features.BaseDatabaseFeatures.allows_group_by_selected_pks_on_model`
2864. `django/db/backends/base/introspection.py:19:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.__init__`
2865. `django/db/backends/base/introspection.py:91:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.django_table_names`
2866. `django/db/backends/base/introspection.py:190:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.get_constraints`
2867. `django/db/backends/base/introspection.py:22:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.get_field_type`
2868. `django/db/backends/base/introspection.py:80:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.get_migratable_models`
2869. `django/db/backends/base/introspection.py:176:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.get_primary_key_column`
2870. `django/db/backends/base/introspection.py:183:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.get_primary_key_columns`
2871. `django/db/backends/base/introspection.py:166:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.get_relations`
2872. `django/db/backends/base/introspection.py:70:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.get_table_description`
2873. `django/db/backends/base/introspection.py:60:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.get_table_list`
2874. `django/db/backends/base/introspection.py:116:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.installed_models`
2875. `django/db/backends/base/introspection.py:128:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.sequence_list`
2876. `django/db/backends/base/introspection.py:40:5` · method · `django.db.backends.base.introspection.BaseDatabaseIntrospection.table_names`
2877. `django/db/backends/base/operations.py:60:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.__init__`
2878. `django/db/backends/base/operations.py:259:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations._get_limit_offset_params`
2879. `django/db/backends/base/operations.py:279:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.bulk_insert_sql`
2880. `django/db/backends/base/operations.py:87:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.cache_key_culling_sql`
2881. `django/db/backends/base/operations.py:106:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.date_extract_sql`
2882. `django/db/backends/base/operations.py:116:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.date_trunc_sql`
2883. `django/db/backends/base/operations.py:130:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.datetime_cast_date_sql`
2884. `django/db/backends/base/operations.py:139:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.datetime_cast_time_sql`
2885. `django/db/backends/base/operations.py:148:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.datetime_extract_sql`
2886. `django/db/backends/base/operations.py:159:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.datetime_trunc_sql`
2887. `django/db/backends/base/operations.py:197:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.distinct_sql`
2888. `django/db/backends/base/operations.py:210:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.fetch_returned_insert_columns`
2889. `django/db/backends/base/operations.py:217:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.field_cast_sql`
2890. `django/db/backends/base/operations.py:81:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.format_for_duration_arithmetic`
2891. `django/db/backends/base/operations.py:284:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.last_executed_query`
2892. `django/db/backends/base/operations.py:308:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.last_insert_id`
2893. `django/db/backends/base/operations.py:267:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.limit_offset_sql`
2894. `django/db/backends/base/operations.py:339:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.no_limit_value`
2895. `django/db/backends/base/operations.py:355:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.prepare_sql_script`
2896. `django/db/backends/base/operations.py:183:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.time_extract_sql`
2897. `django/db/backends/base/operations.py:170:5` · method · `django.db.backends.base.operations.BaseDatabaseOperations.time_trunc_sql`
2898. `django/db/backends/base/schema.py:41:1` · function · `django.db.backends.base.schema._all_related_fields`
2899. `django/db/backends/base/schema.py:25:1` · function · `django.db.backends.base.schema._is_relevant_relation`
2900. `django/db/backends/base/schema.py:54:1` · function · `django.db.backends.base.schema._related_non_m2m_objects`
2901. `django/db/backends/base/schema.py:150:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.__init__`
2902. `django/db/backends/base/schema.py:453:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor._column_generated_sql`
2903. `django/db/backends/base/schema.py:463:5` · staticmethod · `django.db.backends.base.schema.BaseDatabaseSchemaEditor._effective_default`
2904. `django/db/backends/base/schema.py:310:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor._iter_column_sql`
2905. `django/db/backends/base/schema.py:590:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.add_constraint`
2906. `django/db/backends/base/schema.py:560:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.add_index`
2907. `django/db/backends/base/schema.py:377:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.column_sql`
2908. `django/db/backends/base/schema.py:504:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.create_model`
2909. `django/db/backends/base/schema.py:434:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.db_default_sql`
2910. `django/db/backends/base/schema.py:539:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.delete_model`
2911. `django/db/backends/base/schema.py:488:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.effective_default`
2912. `django/db/backends/base/schema.py:418:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.prepare_default`
2913. `django/db/backends/base/schema.py:206:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.quote_name`
2914. `django/db/backends/base/schema.py:492:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.quote_value`
2915. `django/db/backends/base/schema.py:598:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.remove_constraint`
2916. `django/db/backends/base/schema.py:571:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.remove_index`
2917. `django/db/backends/base/schema.py:580:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.rename_index`
2918. `django/db/backends/base/schema.py:209:5` · method · `django.db.backends.base.schema.BaseDatabaseSchemaEditor.table_sql`
2919. `django/db/backends/base/validation.py:4:5` · method · `django.db.backends.base.validation.BaseDatabaseValidation.__init__`
2920. `django/db/backends/ddl_references.py:240:5` · method · `django.db.backends.ddl_references.Expressions.__init__`
2921. `django/db/backends/ddl_references.py:256:5` · method · `django.db.backends.ddl_references.Expressions.rename_column_references`
2922. `django/db/backends/ddl_references.py:250:5` · method · `django.db.backends.ddl_references.Expressions.rename_table_references`
2923. `django/db/backends/ddl_references.py:151:5` · method · `django.db.backends.ddl_references.ForeignKeyName.__init__`
2924. `django/db/backends/ddl_references.py:173:5` · method · `django.db.backends.ddl_references.ForeignKeyName.references_column`
2925. `django/db/backends/ddl_references.py:168:5` · method · `django.db.backends.ddl_references.ForeignKeyName.references_table`
2926. `django/db/backends/ddl_references.py:182:5` · method · `django.db.backends.ddl_references.ForeignKeyName.rename_column_references`
2927. `django/db/backends/ddl_references.py:178:5` · method · `django.db.backends.ddl_references.ForeignKeyName.rename_table_references`
2928. `django/db/backends/ddl_references.py:116:5` · method · `django.db.backends.ddl_references.IndexName.__init__`
2929. `django/db/backends/ddl_references.py:36:5` · method · `django.db.backends.ddl_references.Reference.rename_column_references`
2930. `django/db/backends/ddl_references.py:30:5` · method · `django.db.backends.ddl_references.Reference.rename_table_references`
2931. `django/db/backends/ddl_references.py:213:5` · method · `django.db.backends.ddl_references.Statement.references_column`
2932. `django/db/backends/ddl_references.py:219:5` · method · `django.db.backends.ddl_references.Statement.references_index`
2933. `django/db/backends/ddl_references.py:207:5` · method · `django.db.backends.ddl_references.Statement.references_table`
2934. `django/db/backends/ddl_references.py:230:5` · method · `django.db.backends.ddl_references.Statement.rename_column_references`
2935. `django/db/backends/ddl_references.py:225:5` · method · `django.db.backends.ddl_references.Statement.rename_table_references`
2936. `django/db/backends/ddl_references.py:54:5` · method · `django.db.backends.ddl_references.Table.__init__`
2937. `django/db/backends/ddl_references.py:61:5` · method · `django.db.backends.ddl_references.Table.references_index`
2938. `django/db/backends/ddl_references.py:75:5` · method · `django.db.backends.ddl_references.TableColumns.__init__`
2939. `django/db/backends/ddl_references.py:82:5` · method · `django.db.backends.ddl_references.TableColumns.rename_column_references`
2940. `django/db/backends/mysql/base.py:70:5` · method · `django.db.backends.mysql.base.CursorWrapper.__init__`
2941. `django/db/backends/mysql/base.py:73:5` · method · `django.db.backends.mysql.base.CursorWrapper.execute`
2942. `django/db/backends/mysql/base.py:84:5` · method · `django.db.backends.mysql.base.CursorWrapper.executemany`
2943. `django/db/backends/mysql/base.py:290:5` · method · `django.db.backends.mysql.base.DatabaseWrapper._rollback`
2944. `django/db/backends/mysql/base.py:296:5` · method · `django.db.backends.mysql.base.DatabaseWrapper._set_autocommit`
2945. `django/db/backends/mysql/base.py:323:5` · method · `django.db.backends.mysql.base.DatabaseWrapper.check_constraints`
2946. `django/db/backends/mysql/base.py:300:5` · method · `django.db.backends.mysql.base.DatabaseWrapper.disable_constraint_checking`
2947. `django/db/backends/mysql/base.py:310:5` · method · `django.db.backends.mysql.base.DatabaseWrapper.enable_constraint_checking`
2948. `django/db/backends/mysql/base.py:215:5` · method · `django.db.backends.mysql.base.DatabaseWrapper.get_connection_params`
2949. `django/db/backends/mysql/base.py:265:5` · method · `django.db.backends.mysql.base.DatabaseWrapper.init_connection_state`
2950. `django/db/backends/mysql/base.py:379:5` · method · `django.db.backends.mysql.base.DatabaseWrapper.is_usable`
2951. `django/db/backends/mysql/client.py:64:5` · method · `django.db.backends.mysql.client.DatabaseClient.runshell`
2952. `django/db/backends/mysql/client.py:10:5` · classmethod · `django.db.backends.mysql.client.DatabaseClient.settings_to_cmd_args_env`
2953. `django/db/backends/mysql/compiler.py:18:5` · method · `django.db.backends.mysql.compiler.SQLDeleteCompiler.as_sql`
2954. `django/db/backends/mysql/compiler.py:48:5` · method · `django.db.backends.mysql.compiler.SQLUpdateCompiler.as_sql`
2955. `django/db/backends/mysql/creation.py:62:5` · method · `django.db.backends.mysql.creation.DatabaseCreation._clone_db`
2956. `django/db/backends/mysql/creation.py:31:5` · method · `django.db.backends.mysql.creation.DatabaseCreation._clone_test_db`
2957. `django/db/backends/mysql/creation.py:20:5` · method · `django.db.backends.mysql.creation.DatabaseCreation._execute_create_test_db`
2958. `django/db/backends/mysql/creation.py:11:5` · method · `django.db.backends.mysql.creation.DatabaseCreation.sql_table_creation_suffix`
2959. `django/db/backends/mysql/introspection.py:230:5` · method · `django.db.backends.mysql.introspection.DatabaseIntrospection._parse_constraint_columns`
2960. `django/db/backends/mysql/introspection.py:243:5` · method · `django.db.backends.mysql.introspection.DatabaseIntrospection.get_constraints`
2961. `django/db/backends/mysql/introspection.py:50:5` · method · `django.db.backends.mysql.introspection.DatabaseIntrospection.get_field_type`
2962. `django/db/backends/mysql/introspection.py:188:5` · method · `django.db.backends.mysql.introspection.DatabaseIntrospection.get_relations`
2963. `django/db/backends/mysql/introspection.py:210:5` · method · `django.db.backends.mysql.introspection.DatabaseIntrospection.get_storage_engine`
2964. `django/db/backends/mysql/introspection.py:89:5` · method · `django.db.backends.mysql.introspection.DatabaseIntrospection.get_table_description`
2965. `django/db/backends/mysql/introspection.py:74:5` · method · `django.db.backends.mysql.introspection.DatabaseIntrospection.get_table_list`
2966. `django/db/backends/mysql/operations.py:92:5` · method · `django.db.backends.mysql.operations.DatabaseOperations._convert_sql_to_tz`
2967. `django/db/backends/mysql/operations.py:88:5` · method · `django.db.backends.mysql.operations.DatabaseOperations._prepare_tzname_delta`
2968. `django/db/backends/mysql/operations.py:251:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.adapt_datetimefield_value`
2969. `django/db/backends/mysql/operations.py:270:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.adapt_timefield_value`
2970. `django/db/backends/mysql/operations.py:330:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.binary_placeholder_sql`
2971. `django/db/backends/mysql/operations.py:290:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.combine_expression`
2972. `django/db/backends/mysql/operations.py:320:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.convert_datetimefield_value`
2973. `django/db/backends/mysql/operations.py:325:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.convert_uuidfield_value`
2974. `django/db/backends/mysql/operations.py:44:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.date_extract_sql`
2975. `django/db/backends/mysql/operations.py:68:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.date_trunc_sql`
2976. `django/db/backends/mysql/operations.py:101:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.datetime_cast_date_sql`
2977. `django/db/backends/mysql/operations.py:105:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.datetime_cast_time_sql`
2978. `django/db/backends/mysql/operations.py:109:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.datetime_extract_sql`
2979. `django/db/backends/mysql/operations.py:113:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.datetime_trunc_sql`
2980. `django/db/backends/mysql/operations.py:151:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.fetch_returned_insert_rows`
2981. `django/db/backends/mysql/operations.py:303:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.get_db_converters`
2982. `django/db/backends/mysql/operations.py:169:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.last_executed_query`
2983. `django/db/backends/mysql/operations.py:185:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.return_insert_columns`
2984. `django/db/backends/mysql/operations.py:230:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.sequence_reset_by_name_sql`
2985. `django/db/backends/mysql/operations.py:138:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.time_trunc_sql`
2986. `django/db/backends/mysql/operations.py:242:5` · method · `django.db.backends.mysql.operations.DatabaseOperations.validate_autopk_value`
2987. `django/db/backends/mysql/schema.py:268:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._alter_column_null_sql`
2988. `django/db/backends/mysql/schema.py:235:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._alter_column_type_sql`
2989. `django/db/backends/mysql/schema.py:101:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._column_default_sql`
2990. `django/db/backends/mysql/schema.py:264:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._comment_sql`
2991. `django/db/backends/mysql/schema.py:243:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._field_db_check`
2992. `django/db/backends/mysql/schema.py:148:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._field_should_be_indexed`
2993. `django/db/backends/mysql/schema.py:65:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._is_limited_data_type`
2994. `django/db/backends/mysql/schema.py:72:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._is_text_or_blob`
2995. `django/db/backends/mysql/schema.py:256:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._rename_field_sql`
2996. `django/db/backends/mysql/schema.py:220:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor._set_field_new_type`
2997. `django/db/backends/mysql/schema.py:112:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor.add_field`
2998. `django/db/backends/mysql/schema.py:55:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor.quote_value`
2999. `django/db/backends/mysql/schema.py:128:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor.remove_constraint`
3000. `django/db/backends/mysql/schema.py:140:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor.remove_index`
3001. `django/db/backends/mysql/schema.py:76:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor.skip_default`
3002. `django/db/backends/mysql/schema.py:84:5` · method · `django.db.backends.mysql.schema.DatabaseSchemaEditor.skip_default_on_alter`
3003. `django/db/backends/mysql/validation.py:38:5` · method · `django.db.backends.mysql.validation.DatabaseValidation.check_field_type`
3004. `django/db/backends/oracle/base.py:30:1` · function · `django.db.backends.oracle.base._setup_environment`
3005. `django/db/backends/oracle/base.py:357:5` · method · `django.db.backends.oracle.base.DatabaseWrapper._commit`
3006. `django/db/backends/oracle/base.py:364:5` · method · `django.db.backends.oracle.base.DatabaseWrapper._savepoint_commit`
3007. `django/db/backends/oracle/base.py:373:5` · method · `django.db.backends.oracle.base.DatabaseWrapper._set_autocommit`
3008. `django/db/backends/oracle/base.py:377:5` · method · `django.db.backends.oracle.base.DatabaseWrapper.check_constraints`
3009. `django/db/backends/oracle/base.py:394:5` · method · `django.db.backends.oracle.base.DatabaseWrapper.close_if_health_check_failed`
3010. `django/db/backends/oracle/base.py:279:5` · method · `django.db.backends.oracle.base.DatabaseWrapper.close_pool`
3011. `django/db/backends/oracle/base.py:288:5` · method · `django.db.backends.oracle.base.DatabaseWrapper.get_connection_params`
3012. `django/db/backends/oracle/base.py:310:5` · method · `django.db.backends.oracle.base.DatabaseWrapper.init_connection_state`
3013. `django/db/backends/oracle/base.py:386:5` · method · `django.db.backends.oracle.base.DatabaseWrapper.is_usable`
3014. `django/db/backends/oracle/base.py:497:5` · method · `django.db.backends.oracle.base.FormatStylePlaceholderCursor.__init__`
3015. `django/db/backends/oracle/base.py:586:5` · method · `django.db.backends.oracle.base.FormatStylePlaceholderCursor._fix_for_params`
3016. `django/db/backends/oracle/base.py:553:5` · method · `django.db.backends.oracle.base.FormatStylePlaceholderCursor._format_params`
3017. `django/db/backends/oracle/base.py:507:5` · staticmethod · `django.db.backends.oracle.base.FormatStylePlaceholderCursor._get_decimal_converter`
3018. `django/db/backends/oracle/base.py:559:5` · method · `django.db.backends.oracle.base.FormatStylePlaceholderCursor._guess_input_sizes`
3019. `django/db/backends/oracle/base.py:503:5` · staticmethod · `django.db.backends.oracle.base.FormatStylePlaceholderCursor._output_number_converter`
3020. `django/db/backends/oracle/base.py:515:5` · staticmethod · `django.db.backends.oracle.base.FormatStylePlaceholderCursor._output_type_handler`
3021. `django/db/backends/oracle/base.py:579:5` · method · `django.db.backends.oracle.base.FormatStylePlaceholderCursor._param_generator`
3022. `django/db/backends/oracle/base.py:629:5` · method · `django.db.backends.oracle.base.FormatStylePlaceholderCursor.execute`
3023. `django/db/backends/oracle/base.py:420:5` · method · `django.db.backends.oracle.base.OracleParam.__init__`
3024. `django/db/backends/oracle/base.py:472:5` · method · `django.db.backends.oracle.base.VariableWrapper.__init__`
3025. `django/db/backends/oracle/client.py:11:5` · staticmethod · `django.db.backends.oracle.client.DatabaseClient.connect_string`
3026. `django/db/backends/oracle/client.py:21:5` · classmethod · `django.db.backends.oracle.client.DatabaseClient.settings_to_cmd_args_env`
3027. `django/db/backends/oracle/creation.py:29:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._create_test_db`
3028. `django/db/backends/oracle/creation.py:265:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._create_test_user`
3029. `django/db/backends/oracle/creation.py:203:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._destroy_test_db`
3030. `django/db/backends/oracle/creation.py:316:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._destroy_test_user`
3031. `django/db/backends/oracle/creation.py:339:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._execute_allow_fail_statements`
3032. `django/db/backends/oracle/creation.py:325:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._execute_statements`
3033. `django/db/backends/oracle/creation.py:230:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._execute_test_db_creation`
3034. `django/db/backends/oracle/creation.py:305:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._execute_test_db_destruction`
3035. `django/db/backends/oracle/creation.py:366:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._get_test_db_params`
3036. `django/db/backends/oracle/creation.py:159:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._handle_objects_preventing_db_destruction`
3037. `django/db/backends/oracle/creation.py:126:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._switch_to_test_user`
3038. `django/db/backends/oracle/creation.py:397:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_database_create`
3039. `django/db/backends/oracle/creation.py:394:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_database_name`
3040. `django/db/backends/oracle/creation.py:406:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_database_passwd`
3041. `django/db/backends/oracle/creation.py:413:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_database_tblspace`
3042. `django/db/backends/oracle/creation.py:422:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_database_tblspace_datafile`
3043. `django/db/backends/oracle/creation.py:416:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_database_tblspace_tmp`
3044. `django/db/backends/oracle/creation.py:403:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_database_user`
3045. `django/db/backends/oracle/creation.py:383:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_settings_get`
3046. `django/db/backends/oracle/creation.py:400:5` · method · `django.db.backends.oracle.creation.DatabaseCreation._test_user_create`
3047. `django/db/backends/oracle/creation.py:151:5` · method · `django.db.backends.oracle.creation.DatabaseCreation.set_as_test_mirror`
3048. `django/db/backends/oracle/introspection.py:296:5` · method · `django.db.backends.oracle.introspection.DatabaseIntrospection.get_constraints`
3049. `django/db/backends/oracle/introspection.py:34:5` · method · `django.db.backends.oracle.introspection.DatabaseIntrospection.get_field_type`
3050. `django/db/backends/oracle/introspection.py:277:5` · method · `django.db.backends.oracle.introspection.DatabaseIntrospection.get_primary_key_columns`
3051. `django/db/backends/oracle/introspection.py:252:5` · method · `django.db.backends.oracle.introspection.DatabaseIntrospection.get_relations`
3052. `django/db/backends/oracle/introspection.py:86:5` · method · `django.db.backends.oracle.introspection.DatabaseIntrospection.get_table_description`
3053. `django/db/backends/oracle/introspection.py:59:5` · method · `django.db.backends.oracle.introspection.DatabaseIntrospection.get_table_list`
3054. `django/db/backends/oracle/operations.py:138:5` · method · `django.db.backends.oracle.operations.DatabaseOperations._convert_sql_to_tz`
3055. `django/db/backends/oracle/operations.py:134:5` · method · `django.db.backends.oracle.operations.DatabaseOperations._prepare_tzname_delta`
3056. `django/db/backends/oracle/operations.py:79:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.cache_key_culling_sql`
3057. `django/db/backends/oracle/operations.py:256:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.convert_binaryfield_value`
3058. `django/db/backends/oracle/operations.py:275:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.convert_datefield_value`
3059. `django/db/backends/oracle/operations.py:270:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.convert_datetimefield_value`
3060. `django/db/backends/oracle/operations.py:295:5` · staticmethod · `django.db.backends.oracle.operations.DatabaseOperations.convert_empty_bytes`
3061. `django/db/backends/oracle/operations.py:251:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.convert_textfield_value`
3062. `django/db/backends/oracle/operations.py:280:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.convert_timefield_value`
3063. `django/db/backends/oracle/operations.py:285:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.convert_uuidfield_value`
3064. `django/db/backends/oracle/operations.py:90:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.date_extract_sql`
3065. `django/db/backends/oracle/operations.py:114:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.date_trunc_sql`
3066. `django/db/backends/oracle/operations.py:156:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.datetime_cast_date_sql`
3067. `django/db/backends/oracle/operations.py:160:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.datetime_cast_time_sql`
3068. `django/db/backends/oracle/operations.py:173:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.datetime_extract_sql`
3069. `django/db/backends/oracle/operations.py:180:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.datetime_trunc_sql`
3070. `django/db/backends/oracle/operations.py:301:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.fetch_returned_insert_columns`
3071. `django/db/backends/oracle/operations.py:222:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.get_db_converters`
3072. `django/db/backends/oracle/operations.py:320:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.limit_offset_sql`
3073. `django/db/backends/oracle/operations.py:201:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.time_extract_sql`
3074. `django/db/backends/oracle/operations.py:207:5` · method · `django.db.backends.oracle.operations.DatabaseOperations.time_trunc_sql`
3075. `django/db/backends/oracle/schema.py:170:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor._alter_column_type_sql`
3076. `django/db/backends/oracle/schema.py:103:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor._alter_field_type_workaround`
3077. `django/db/backends/oracle/schema.py:249:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor._collate_sql`
3078. `django/db/backends/oracle/schema.py:230:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor._drop_identity`
3079. `django/db/backends/oracle/schema.py:203:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor._field_should_be_indexed`
3080. `django/db/backends/oracle/schema.py:195:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor._generate_temp_name`
3081. `django/db/backends/oracle/schema.py:239:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor._get_default_collation`
3082. `django/db/backends/oracle/schema.py:213:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor._is_identity_column`
3083. `django/db/backends/oracle/schema.py:73:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor.alter_field`
3084. `django/db/backends/oracle/schema.py:50:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor.delete_model`
3085. `django/db/backends/oracle/schema.py:185:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor.normalize_name`
3086. `django/db/backends/oracle/schema.py:200:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor.prepare_default`
3087. `django/db/backends/oracle/schema.py:29:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor.quote_value`
3088. `django/db/backends/oracle/schema.py:43:5` · method · `django.db.backends.oracle.schema.DatabaseSchemaEditor.remove_field`
3089. `django/db/backends/oracle/utils.py:95:1` · function · `django.db.backends.oracle.utils.dsn`
3090. `django/db/backends/oracle/utils.py:31:5` · method · `django.db.backends.oracle.utils.InsertVar.__init__`
3091. `django/db/backends/oracle/utils.py:36:5` · method · `django.db.backends.oracle.utils.InsertVar.bind_parameter`
3092. `django/db/backends/oracle/utils.py:40:5` · method · `django.db.backends.oracle.utils.InsertVar.get_value`
3093. `django/db/backends/oracle/utils.py:53:5` · classmethod · `django.db.backends.oracle.utils.Oracle_datetime.from_datetime`
3094. `django/db/backends/oracle/validation.py:6:5` · method · `django.db.backends.oracle.validation.DatabaseValidation.check_field_type`
3095. `django/db/backends/postgresql/base.py:83:1` · function · `django.db.backends.postgresql.base._get_varchar_column`
3096. `django/db/backends/postgresql/base.py:32:1` · function · `django.db.backends.postgresql.base.psycopg_version`
3097. `django/db/backends/postgresql/base.py:381:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper._close`
3098. `django/db/backends/postgresql/base.py:368:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper._configure_connection`
3099. `django/db/backends/postgresql/base.py:360:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper._configure_role`
3100. `django/db/backends/postgresql/base.py:351:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper._configure_timezone`
3101. `django/db/backends/postgresql/base.py:472:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper._set_autocommit`
3102. `django/db/backends/postgresql/base.py:476:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.check_constraints`
3103. `django/db/backends/postgresql/base.py:497:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.close_if_health_check_failed`
3104. `django/db/backends/postgresql/base.py:225:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.close_pool`
3105. `django/db/backends/postgresql/base.py:344:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.ensure_timezone`
3106. `django/db/backends/postgresql/base.py:237:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.get_connection_params`
3107. `django/db/backends/postgresql/base.py:230:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.get_database_version`
3108. `django/db/backends/postgresql/base.py:397:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.init_connection_state`
3109. `django/db/backends/postgresql/base.py:485:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.is_usable`
3110. `django/db/backends/postgresql/base.py:546:5` · method · `django.db.backends.postgresql.base.DatabaseWrapper.make_debug_cursor`
3111. `django/db/backends/postgresql/client.py:56:5` · method · `django.db.backends.postgresql.client.DatabaseClient.runshell`
3112. `django/db/backends/postgresql/client.py:10:5` · classmethod · `django.db.backends.postgresql.client.DatabaseClient.settings_to_cmd_args_env`
3113. `django/db/backends/postgresql/compiler.py:29:5` · method · `django.db.backends.postgresql.compiler.SQLCompiler.quote_name_unless_alias`
3114. `django/db/backends/postgresql/compiler.py:38:5` · method · `django.db.backends.postgresql.compiler.SQLInsertCompiler.assemble_as_sql`
3115. `django/db/backends/postgresql/creation.py:57:5` · method · `django.db.backends.postgresql.creation.DatabaseCreation._clone_test_db`
3116. `django/db/backends/postgresql/creation.py:33:5` · method · `django.db.backends.postgresql.creation.DatabaseCreation._database_exists`
3117. `django/db/backends/postgresql/creation.py:89:5` · method · `django.db.backends.postgresql.creation.DatabaseCreation._destroy_test_db`
3118. `django/db/backends/postgresql/creation.py:40:5` · method · `django.db.backends.postgresql.creation.DatabaseCreation._execute_create_test_db`
3119. `django/db/backends/postgresql/creation.py:13:5` · method · `django.db.backends.postgresql.creation.DatabaseCreation._get_database_create_suffix`
3120. `django/db/backends/postgresql/creation.py:10:5` · method · `django.db.backends.postgresql.creation.DatabaseCreation._quote_name`
3121. `django/db/backends/postgresql/creation.py:21:5` · method · `django.db.backends.postgresql.creation.DatabaseCreation.sql_table_creation_suffix`
3122. `django/db/backends/postgresql/introspection.py:178:5` · method · `django.db.backends.postgresql.introspection.DatabaseIntrospection.get_constraints`
3123. `django/db/backends/postgresql/introspection.py:41:5` · method · `django.db.backends.postgresql.introspection.DatabaseIntrospection.get_field_type`
3124. `django/db/backends/postgresql/introspection.py:153:5` · method · `django.db.backends.postgresql.introspection.DatabaseIntrospection.get_relations`
3125. `django/db/backends/postgresql/introspection.py:79:5` · method · `django.db.backends.postgresql.introspection.DatabaseIntrospection.get_table_description`
3126. `django/db/backends/postgresql/introspection.py:56:5` · method · `django.db.backends.postgresql.introspection.DatabaseIntrospection.get_table_list`
3127. `django/db/backends/postgresql/operations.py:114:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations._convert_sql_to_tz`
3128. `django/db/backends/postgresql/operations.py:107:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations._prepare_tzname_delta`
3129. `django/db/backends/postgresql/operations.py:356:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.adapt_ipaddressfield_value`
3130. `django/db/backends/postgresql/operations.py:361:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.adapt_json_value`
3131. `django/db/backends/postgresql/operations.py:153:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.bulk_insert_sql`
3132. `django/db/backends/postgresql/operations.py:201:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.compose_sql`
3133. `django/db/backends/postgresql/operations.py:87:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.date_extract_sql`
3134. `django/db/backends/postgresql/operations.py:102:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.date_trunc_sql`
3135. `django/db/backends/postgresql/operations.py:120:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.datetime_cast_date_sql`
3136. `django/db/backends/postgresql/operations.py:124:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.datetime_cast_time_sql`
3137. `django/db/backends/postgresql/operations.py:128:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.datetime_extract_sql`
3138. `django/db/backends/postgresql/operations.py:135:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.datetime_trunc_sql`
3139. `django/db/backends/postgresql/operations.py:298:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.distinct_sql`
3140. `django/db/backends/postgresql/operations.py:158:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.fetch_returned_insert_rows`
3141. `django/db/backends/postgresql/operations.py:327:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.return_insert_columns`
3142. `django/db/backends/postgresql/operations.py:223:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.sequence_reset_by_name_sql`
3143. `django/db/backends/postgresql/operations.py:248:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.sequence_reset_sql`
3144. `django/db/backends/postgresql/operations.py:242:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.tablespace_sql`
3145. `django/db/backends/postgresql/operations.py:140:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.time_extract_sql`
3146. `django/db/backends/postgresql/operations.py:146:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.time_trunc_sql`
3147. `django/db/backends/postgresql/operations.py:64:5` · method · `django.db.backends.postgresql.operations.DatabaseOperations.unification_cast_sql`
3148. `django/db/backends/postgresql/schema.py:152:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._alter_column_type_sql`
3149. `django/db/backends/postgresql/schema.py:263:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._alter_field`
3150. `django/db/backends/postgresql/schema.py:83:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._create_like_index_sql`
3151. `django/db/backends/postgresql/schema.py:324:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._delete_index_sql`
3152. `django/db/backends/postgresql/schema.py:76:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._field_base_data_types`
3153. `django/db/backends/postgresql/schema.py:68:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._field_data_type`
3154. `django/db/backends/postgresql/schema.py:61:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._field_indexes_sql`
3155. `django/db/backends/postgresql/schema.py:138:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._get_sequence_name`
3156. `django/db/backends/postgresql/schema.py:305:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._index_columns`
3157. `django/db/backends/postgresql/schema.py:145:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._is_changing_type_of_indexed_text_column`
3158. `django/db/backends/postgresql/schema.py:369:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._is_collation_deterministic`
3159. `django/db/backends/postgresql/schema.py:122:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor._using_sql`
3160. `django/db/backends/postgresql/schema.py:316:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor.add_index`
3161. `django/db/backends/postgresql/schema.py:58:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor.quote_value`
3162. `django/db/backends/postgresql/schema.py:321:5` · method · `django.db.backends.postgresql.schema.DatabaseSchemaEditor.remove_index`
3163. `django/db/backends/sqlite3/_functions.py:310:1` · function · `django.db.backends.sqlite3._functions._sqlite_acos`
3164. `django/db/backends/sqlite3/_functions.py:316:1` · function · `django.db.backends.sqlite3._functions._sqlite_asin`
3165. `django/db/backends/sqlite3/_functions.py:322:1` · function · `django.db.backends.sqlite3._functions._sqlite_atan`
3166. `django/db/backends/sqlite3/_functions.py:328:1` · function · `django.db.backends.sqlite3._functions._sqlite_atan2`
3167. `django/db/backends/sqlite3/_functions.py:334:1` · function · `django.db.backends.sqlite3._functions._sqlite_bitxor`
3168. `django/db/backends/sqlite3/_functions.py:340:1` · function · `django.db.backends.sqlite3._functions._sqlite_ceiling`
3169. `django/db/backends/sqlite3/_functions.py:346:1` · function · `django.db.backends.sqlite3._functions._sqlite_cos`
3170. `django/db/backends/sqlite3/_functions.py:128:1` · function · `django.db.backends.sqlite3._functions._sqlite_date_trunc`
3171. `django/db/backends/sqlite3/_functions.py:167:1` · function · `django.db.backends.sqlite3._functions._sqlite_datetime_cast_date`
3172. `django/db/backends/sqlite3/_functions.py:174:1` · function · `django.db.backends.sqlite3._functions._sqlite_datetime_cast_time`
3173. `django/db/backends/sqlite3/_functions.py:181:1` · function · `django.db.backends.sqlite3._functions._sqlite_datetime_extract`
3174. `django/db/backends/sqlite3/_functions.py:106:1` · function · `django.db.backends.sqlite3._functions._sqlite_datetime_parse`
3175. `django/db/backends/sqlite3/_functions.py:199:1` · function · `django.db.backends.sqlite3._functions._sqlite_datetime_trunc`
3176. `django/db/backends/sqlite3/_functions.py:249:1` · function · `django.db.backends.sqlite3._functions._sqlite_format_dtdelta`
3177. `django/db/backends/sqlite3/_functions.py:240:1` · function · `django.db.backends.sqlite3._functions._sqlite_prepare_dtdelta_param`
3178. `django/db/backends/sqlite3/_functions.py:302:1` · function · `django.db.backends.sqlite3._functions._sqlite_regexp`
3179. `django/db/backends/sqlite3/_functions.py:277:1` · function · `django.db.backends.sqlite3._functions._sqlite_time_diff`
3180. `django/db/backends/sqlite3/_functions.py:230:1` · function · `django.db.backends.sqlite3._functions._sqlite_time_extract`
3181. `django/db/backends/sqlite3/_functions.py:147:1` · function · `django.db.backends.sqlite3._functions._sqlite_time_trunc`
3182. `django/db/backends/sqlite3/_functions.py:294:1` · function · `django.db.backends.sqlite3._functions._sqlite_timestamp_diff`
3183. `django/db/backends/sqlite3/_functions.py:40:1` · function · `django.db.backends.sqlite3._functions.register`
3184. `django/db/backends/sqlite3/base.py:43:1` · function · `django.db.backends.sqlite3.base._get_varchar_column`
3185. `django/db/backends/sqlite3/base.py:35:1` · function · `django.db.backends.sqlite3.base.adapt_date`
3186. `django/db/backends/sqlite3/base.py:39:1` · function · `django.db.backends.sqlite3.base.adapt_datetime`
3187. `django/db/backends/sqlite3/base.py:28:1` · function · `django.db.backends.sqlite3.base.decoder`
3188. `django/db/backends/sqlite3/base.py:238:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper._set_autocommit`
3189. `django/db/backends/sqlite3/base.py:322:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper._start_transaction_under_autocommit`
3190. `django/db/backends/sqlite3/base.py:263:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper.check_constraints`
3191. `django/db/backends/sqlite3/base.py:218:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper.create_cursor`
3192. `django/db/backends/sqlite3/base.py:250:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper.disable_constraint_checking`
3193. `django/db/backends/sqlite3/base.py:259:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper.enable_constraint_checking`
3194. `django/db/backends/sqlite3/base.py:155:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper.get_connection_params`
3195. `django/db/backends/sqlite3/base.py:201:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper.get_database_version`
3196. `django/db/backends/sqlite3/base.py:334:5` · method · `django.db.backends.sqlite3.base.DatabaseWrapper.is_in_memory_db`
3197. `django/db/backends/sqlite3/base.py:354:5` · method · `django.db.backends.sqlite3.base.SQLiteCursorWrapper.execute`
3198. `django/db/backends/sqlite3/base.py:362:5` · method · `django.db.backends.sqlite3.base.SQLiteCursorWrapper.executemany`
3199. `django/db/backends/sqlite3/client.py:8:5` · classmethod · `django.db.backends.sqlite3.client.DatabaseClient.settings_to_cmd_args_env`
3200. `django/db/backends/sqlite3/creation.py:74:5` · method · `django.db.backends.sqlite3.creation.DatabaseCreation._clone_test_db`
3201. `django/db/backends/sqlite3/creation.py:25:5` · method · `django.db.backends.sqlite3.creation.DatabaseCreation._create_test_db`
3202. `django/db/backends/sqlite3/creation.py:109:5` · method · `django.db.backends.sqlite3.creation.DatabaseCreation._destroy_test_db`
3203. `django/db/backends/sqlite3/creation.py:19:5` · method · `django.db.backends.sqlite3.creation.DatabaseCreation._get_test_db_name`
3204. `django/db/backends/sqlite3/creation.py:54:5` · method · `django.db.backends.sqlite3.creation.DatabaseCreation.get_test_db_clone_settings`
3205. `django/db/backends/sqlite3/creation.py:14:5` · staticmethod · `django.db.backends.sqlite3.creation.DatabaseCreation.is_in_memory_db`
3206. `django/db/backends/sqlite3/creation.py:130:5` · method · `django.db.backends.sqlite3.creation.DatabaseCreation.setup_worker_connection`
3207. `django/db/backends/sqlite3/creation.py:114:5` · method · `django.db.backends.sqlite3.creation.DatabaseCreation.test_db_signature`
3208. `django/db/backends/sqlite3/introspection.py:19:1` · function · `django.db.backends.sqlite3.introspection.get_field_size`
3209. `django/db/backends/sqlite3/introspection.py:422:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection._get_column_collations`
3210. `django/db/backends/sqlite3/introspection.py:414:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection._get_index_columns_orders`
3211. `django/db/backends/sqlite3/introspection.py:178:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection._parse_column_or_constraint_definition`
3212. `django/db/backends/sqlite3/introspection.py:278:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection._parse_table_constraints`
3213. `django/db/backends/sqlite3/introspection.py:317:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection.get_constraints`
3214. `django/db/backends/sqlite3/introspection.py:62:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection.get_field_type`
3215. `django/db/backends/sqlite3/introspection.py:172:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection.get_primary_key_columns`
3216. `django/db/backends/sqlite3/introspection.py:152:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection.get_relations`
3217. `django/db/backends/sqlite3/introspection.py:86:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection.get_table_description`
3218. `django/db/backends/sqlite3/introspection.py:76:5` · method · `django.db.backends.sqlite3.introspection.DatabaseIntrospection.get_table_list`
3219. `django/db/backends/sqlite3/operations.py:117:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations._convert_tznames_to_sql`
3220. `django/db/backends/sqlite3/operations.py:154:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations._quote_params_for_last_executed_query`
3221. `django/db/backends/sqlite3/operations.py:272:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.adapt_datetimefield_value`
3222. `django/db/backends/sqlite3/operations.py:288:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.adapt_timefield_value`
3223. `django/db/backends/sqlite3/operations.py:31:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.bulk_batch_size`
3224. `django/db/backends/sqlite3/operations.py:56:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.check_expression_support`
3225. `django/db/backends/sqlite3/operations.py:323:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.convert_datefield_value`
3226. `django/db/backends/sqlite3/operations.py:315:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.convert_datetimefield_value`
3227. `django/db/backends/sqlite3/operations.py:329:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.convert_timefield_value`
3228. `django/db/backends/sqlite3/operations.py:84:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.date_extract_sql`
3229. `django/db/backends/sqlite3/operations.py:103:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.date_trunc_sql`
3230. `django/db/backends/sqlite3/operations.py:122:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.datetime_cast_date_sql`
3231. `django/db/backends/sqlite3/operations.py:128:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.datetime_cast_time_sql`
3232. `django/db/backends/sqlite3/operations.py:134:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.datetime_extract_sql`
3233. `django/db/backends/sqlite3/operations.py:141:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.datetime_trunc_sql`
3234. `django/db/backends/sqlite3/operations.py:92:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.fetch_returned_insert_rows`
3235. `django/db/backends/sqlite3/operations.py:298:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.get_db_converters`
3236. `django/db/backends/sqlite3/operations.py:181:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.last_executed_query`
3237. `django/db/backends/sqlite3/operations.py:253:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.sequence_reset_by_name_sql`
3238. `django/db/backends/sqlite3/operations.py:148:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.time_extract_sql`
3239. `django/db/backends/sqlite3/operations.py:110:5` · method · `django.db.backends.sqlite3.operations.DatabaseOperations.time_trunc_sql`
3240. `django/db/backends/sqlite3/schema.py:358:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor._alter_field`
3241. `django/db/backends/sqlite3/schema.py:416:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor._alter_many_to_many`
3242. `django/db/backends/sqlite3/schema.py:77:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor._remake_table`
3243. `django/db/backends/sqlite3/schema.py:480:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor.add_constraint`
3244. `django/db/backends/sqlite3/schema.py:299:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor.add_field`
3245. `django/db/backends/sqlite3/schema.py:281:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor.delete_model`
3246. `django/db/backends/sqlite3/schema.py:74:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor.prepare_default`
3247. `django/db/backends/sqlite3/schema.py:43:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor.quote_value`
3248. `django/db/backends/sqlite3/schema.py:491:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor.remove_constraint`
3249. `django/db/backends/sqlite3/schema.py:330:5` · method · `django.db.backends.sqlite3.schema.DatabaseSchemaEditor.remove_field`
3250. `django/db/backends/utils.py:315:1` · function · `django.db.backends.utils.format_number`
3251. `django/db/backends/utils.py:269:1` · function · `django.db.backends.utils.split_identifier`
3252. `django/db/backends/utils.py:195:1` · function · `django.db.backends.utils.split_tzname_delta`
3253. `django/db/backends/utils.py:335:1` · function · `django.db.backends.utils.strip_quotes`
3254. `django/db/backends/utils.py:283:1` · function · `django.db.backends.utils.truncate_name`
3255. `django/db/backends/utils.py:214:1` · function · `django.db.backends.utils.typecast_date`
3256. `django/db/backends/utils.py:220:1` · function · `django.db.backends.utils.typecast_time`
3257. `django/db/backends/utils.py:233:1` · function · `django.db.backends.utils.typecast_timestamp`
3258. `django/db/backends/utils.py:120:5` · method · `django.db.backends.utils.CursorDebugWrapper.execute`
3259. `django/db/backends/utils.py:124:5` · method · `django.db.backends.utils.CursorDebugWrapper.executemany`
3260. `django/db/backends/utils.py:18:5` · method · `django.db.backends.utils.CursorWrapper.__init__`
3261. `django/db/backends/utils.py:88:5` · method · `django.db.backends.utils.CursorWrapper._execute_with_wrappers`
3262. `django/db/backends/utils.py:56:5` · method · `django.db.backends.utils.CursorWrapper.callproc`
3263. `django/db/backends/utils.py:78:5` · method · `django.db.backends.utils.CursorWrapper.execute`
3264. `django/db/backends/utils.py:83:5` · method · `django.db.backends.utils.CursorWrapper.executemany`
3265. `django/db/migrations/autodetector.py:55:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.__init__`
3266. `django/db/migrations/autodetector.py:295:5` · method · `django.db.migrations.autodetector.MigrationAutodetector._build_migration_list`
3267. `django/db/migrations/autodetector.py:125:5` · method · `django.db.migrations.autodetector.MigrationAutodetector._detect_changes`
3268. `django/db/migrations/autodetector.py:254:5` · method · `django.db.migrations.autodetector.MigrationAutodetector._generate_through_model_map`
3269. `django/db/migrations/autodetector.py:433:5` · method · `django.db.migrations.autodetector.MigrationAutodetector._optimize_migrations`
3270. `django/db/migrations/autodetector.py:231:5` · method · `django.db.migrations.autodetector.MigrationAutodetector._prepare_field_lists`
3271. `django/db/migrations/autodetector.py:275:5` · staticmethod · `django.db.migrations.autodetector.MigrationAutodetector._resolve_dependency`
3272. `django/db/migrations/autodetector.py:415:5` · method · `django.db.migrations.autodetector.MigrationAutodetector._sort_migrations`
3273. `django/db/migrations/autodetector.py:535:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.add_operation`
3274. `django/db/migrations/autodetector.py:61:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.changes`
3275. `django/db/migrations/autodetector.py:451:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.check_dependency`
3276. `django/db/migrations/autodetector.py:1006:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.create_renamed_fields`
3277. `django/db/migrations/autodetector.py:73:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.deep_deconstruct`
3278. `django/db/migrations/autodetector.py:635:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.generate_created_models`
3279. `django/db/migrations/autodetector.py:856:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.generate_created_proxies`
3280. `django/db/migrations/autodetector.py:898:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.generate_deleted_models`
3281. `django/db/migrations/autodetector.py:993:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.generate_deleted_proxies`
3282. `django/db/migrations/autodetector.py:1068:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.generate_renamed_fields`
3283. `django/db/migrations/autodetector.py:567:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.generate_renamed_models`
3284. `django/db/migrations/autodetector.py:111:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.only_relation_agnostic_fields`
3285. `django/db/migrations/autodetector.py:544:5` · method · `django.db.migrations.autodetector.MigrationAutodetector.swappable_first_key`
3286. `django/db/migrations/exceptions.py:43:5` · method · `django.db.migrations.exceptions.NodeNotFoundError.__init__`
3287. `django/db/migrations/executor.py:16:5` · method · `django.db.migrations.executor.MigrationExecutor.__init__`
3288. `django/db/migrations/executor.py:73:5` · method · `django.db.migrations.executor.MigrationExecutor._create_project_state`
3289. `django/db/migrations/executor.py:174:5` · method · `django.db.migrations.executor.MigrationExecutor._migrate_all_backwards`
3290. `django/db/migrations/executor.py:147:5` · method · `django.db.migrations.executor.MigrationExecutor._migrate_all_forwards`
3291. `django/db/migrations/executor.py:239:5` · method · `django.db.migrations.executor.MigrationExecutor.apply_migration`
3292. `django/db/migrations/executor.py:293:5` · method · `django.db.migrations.executor.MigrationExecutor.check_replacements`
3293. `django/db/migrations/executor.py:310:5` · method · `django.db.migrations.executor.MigrationExecutor.detect_soft_applied`
3294. `django/db/migrations/executor.py:94:5` · method · `django.db.migrations.executor.MigrationExecutor.migrate`
3295. `django/db/migrations/executor.py:22:5` · method · `django.db.migrations.executor.MigrationExecutor.migration_plan`
3296. `django/db/migrations/executor.py:266:5` · method · `django.db.migrations.executor.MigrationExecutor.record_migration`
3297. `django/db/migrations/executor.py:274:5` · method · `django.db.migrations.executor.MigrationExecutor.unapply_migration`
3298. `django/db/migrations/graph.py:54:5` · method · `django.db.migrations.graph.DummyNode.__init__`
3299. `django/db/migrations/graph.py:59:5` · method · `django.db.migrations.graph.DummyNode.raise_error`
3300. `django/db/migrations/graph.py:86:5` · method · `django.db.migrations.graph.MigrationGraph.__init__`
3301. `django/db/migrations/graph.py:306:5` · method · `django.db.migrations.graph.MigrationGraph._generate_plan`
3302. `django/db/migrations/graph.py:301:5` · method · `django.db.migrations.graph.MigrationGraph._nodes_and_edges`
3303. `django/db/migrations/graph.py:101:5` · method · `django.db.migrations.graph.MigrationGraph.add_dependency`
3304. `django/db/migrations/graph.py:96:5` · method · `django.db.migrations.graph.MigrationGraph.add_dummy_node`
3305. `django/db/migrations/graph.py:90:5` · method · `django.db.migrations.graph.MigrationGraph.add_node`
3306. `django/db/migrations/graph.py:210:5` · method · `django.db.migrations.graph.MigrationGraph.backwards_plan`
3307. `django/db/migrations/graph.py:269:5` · method · `django.db.migrations.graph.MigrationGraph.ensure_not_cyclic`
3308. `django/db/migrations/graph.py:200:5` · method · `django.db.migrations.graph.MigrationGraph.forwards_plan`
3309. `django/db/migrations/graph.py:220:5` · method · `django.db.migrations.graph.MigrationGraph.iterative_dfs`
3310. `django/db/migrations/graph.py:253:5` · method · `django.db.migrations.graph.MigrationGraph.leaf_nodes`
3311. `django/db/migrations/graph.py:314:5` · method · `django.db.migrations.graph.MigrationGraph.make_state`
3312. `django/db/migrations/graph.py:124:5` · method · `django.db.migrations.graph.MigrationGraph.remove_replaced_nodes`
3313. `django/db/migrations/graph.py:159:5` · method · `django.db.migrations.graph.MigrationGraph.remove_replacement_node`
3314. `django/db/migrations/graph.py:240:5` · method · `django.db.migrations.graph.MigrationGraph.root_nodes`
3315. `django/db/migrations/graph.py:196:5` · method · `django.db.migrations.graph.MigrationGraph.validate_consistency`
3316. `django/db/migrations/graph.py:15:5` · method · `django.db.migrations.graph.Node.__init__`
3317. `django/db/migrations/graph.py:38:5` · method · `django.db.migrations.graph.Node.add_child`
3318. `django/db/migrations/graph.py:41:5` · method · `django.db.migrations.graph.Node.add_parent`
3319. `django/db/migrations/loader.py:45:5` · method · `django.db.migrations.loader.MigrationLoader.__init__`
3320. `django/db/migrations/loader.py:209:5` · method · `django.db.migrations.loader.MigrationLoader.add_external_dependencies`
3321. `django/db/migrations/loader.py:199:5` · method · `django.db.migrations.loader.MigrationLoader.add_internal_dependencies`
3322. `django/db/migrations/loader.py:222:5` · method · `django.db.migrations.loader.MigrationLoader.build_graph`
3323. `django/db/migrations/loader.py:307:5` · method · `django.db.migrations.loader.MigrationLoader.check_consistent_history`
3324. `django/db/migrations/loader.py:169:5` · method · `django.db.migrations.loader.MigrationLoader.check_key`
3325. `django/db/migrations/loader.py:365:5` · method · `django.db.migrations.loader.MigrationLoader.collect_sql`
3326. `django/db/migrations/loader.py:338:5` · method · `django.db.migrations.loader.MigrationLoader.detect_conflicts`
3327. `django/db/migrations/loader.py:141:5` · method · `django.db.migrations.loader.MigrationLoader.get_migration`
3328. `django/db/migrations/loader.py:145:5` · method · `django.db.migrations.loader.MigrationLoader.get_migration_by_prefix`
3329. `django/db/migrations/loader.py:73:5` · method · `django.db.migrations.loader.MigrationLoader.load_disk`
3330. `django/db/migrations/loader.py:61:5` · classmethod · `django.db.migrations.loader.MigrationLoader.migrations_module`
3331. `django/db/migrations/loader.py:354:5` · method · `django.db.migrations.loader.MigrationLoader.project_state`
3332. `django/db/migrations/migration.py:237:1` · function · `django.db.migrations.migration.swappable_dependency`
3333. `django/db/migrations/migration.py:55:5` · method · `django.db.migrations.migration.Migration.__init__`
3334. `django/db/migrations/migration.py:94:5` · method · `django.db.migrations.migration.Migration.apply`
3335. `django/db/migrations/migration.py:80:5` · method · `django.db.migrations.migration.Migration.mutate_state`
3336. `django/db/migrations/migration.py:200:5` · method · `django.db.migrations.migration.Migration.suggest_name`
3337. `django/db/migrations/migration.py:139:5` · method · `django.db.migrations.migration.Migration.unapply`
3338. `django/db/migrations/operations/base.py:137:5` · method · `django.db.migrations.operations.base.Operation.allow_migrate_model`
3339. `django/db/migrations/operations/base.py:85:5` · method · `django.db.migrations.operations.base.Operation.database_backwards`
3340. `django/db/migrations/operations/base.py:76:5` · method · `django.db.migrations.operations.base.Operation.database_forwards`
3341. `django/db/migrations/operations/base.py:55:5` · method · `django.db.migrations.operations.base.Operation.deconstruct`
3342. `django/db/migrations/operations/base.py:95:5` · method · `django.db.migrations.operations.base.Operation.describe`
3343. `django/db/migrations/operations/base.py:101:5` · method · `django.db.migrations.operations.base.Operation.formatted_description`
3344. `django/db/migrations/operations/base.py:149:5` · method · `django.db.migrations.operations.base.Operation.reduce`
3345. `django/db/migrations/operations/base.py:128:5` · method · `django.db.migrations.operations.base.Operation.references_field`
3346. `django/db/migrations/operations/base.py:67:5` · method · `django.db.migrations.operations.base.Operation.state_forwards`
3347. `django/db/migrations/operations/fields.py:80:5` · method · `django.db.migrations.operations.fields.AddField.__init__`
3348. `django/db/migrations/operations/fields.py:117:5` · method · `django.db.migrations.operations.fields.AddField.database_backwards`
3349. `django/db/migrations/operations/fields.py:103:5` · method · `django.db.migrations.operations.fields.AddField.database_forwards`
3350. `django/db/migrations/operations/fields.py:84:5` · method · `django.db.migrations.operations.fields.AddField.deconstruct`
3351. `django/db/migrations/operations/fields.py:131:5` · method · `django.db.migrations.operations.fields.AddField.reduce`
3352. `django/db/migrations/operations/fields.py:94:5` · method · `django.db.migrations.operations.fields.AddField.state_forwards`
3353. `django/db/migrations/operations/fields.py:210:5` · method · `django.db.migrations.operations.fields.AlterField.__init__`
3354. `django/db/migrations/operations/fields.py:233:5` · method · `django.db.migrations.operations.fields.AlterField.database_forwards`
3355. `django/db/migrations/operations/fields.py:214:5` · method · `django.db.migrations.operations.fields.AlterField.deconstruct`
3356. `django/db/migrations/operations/fields.py:224:5` · method · `django.db.migrations.operations.fields.AlterField.state_forwards`
3357. `django/db/migrations/operations/fields.py:9:5` · method · `django.db.migrations.operations.fields.FieldOperation.__init__`
3358. `django/db/migrations/operations/fields.py:25:5` · method · `django.db.migrations.operations.fields.FieldOperation.is_same_field_operation`
3359. `django/db/migrations/operations/fields.py:22:5` · method · `django.db.migrations.operations.fields.FieldOperation.is_same_model_operation`
3360. `django/db/migrations/operations/fields.py:69:5` · method · `django.db.migrations.operations.fields.FieldOperation.reduce`
3361. `django/db/migrations/operations/fields.py:45:5` · method · `django.db.migrations.operations.fields.FieldOperation.references_field`
3362. `django/db/migrations/operations/fields.py:31:5` · method · `django.db.migrations.operations.fields.FieldOperation.references_model`
3363. `django/db/migrations/operations/fields.py:178:5` · method · `django.db.migrations.operations.fields.RemoveField.database_backwards`
3364. `django/db/migrations/operations/fields.py:171:5` · method · `django.db.migrations.operations.fields.RemoveField.database_forwards`
3365. `django/db/migrations/operations/fields.py:161:5` · method · `django.db.migrations.operations.fields.RemoveField.deconstruct`
3366. `django/db/migrations/operations/fields.py:191:5` · method · `django.db.migrations.operations.fields.RemoveField.reduce`
3367. `django/db/migrations/operations/fields.py:168:5` · method · `django.db.migrations.operations.fields.RemoveField.state_forwards`
3368. `django/db/migrations/operations/models.py:11:1` · function · `django.db.migrations.operations.models._check_for_duplicates`
3369. `django/db/migrations/operations/models.py:47:5` · method · `django.db.migrations.operations.models.CreateModel.__init__`
3370. `django/db/migrations/operations/models.py:110:5` · method · `django.db.migrations.operations.models.CreateModel.database_backwards`
3371. `django/db/migrations/operations/models.py:94:5` · method · `django.db.migrations.operations.models.CreateModel.database_forwards`
3372. `django/db/migrations/operations/models.py:69:5` · method · `django.db.migrations.operations.models.CreateModel.deconstruct`
3373. `django/db/migrations/operations/models.py:115:5` · method · `django.db.migrations.operations.models.CreateModel.describe`
3374. `django/db/migrations/operations/models.py:148:5` · method · `django.db.migrations.operations.models.CreateModel.reduce`
3375. `django/db/migrations/operations/models.py:125:5` · method · `django.db.migrations.operations.models.CreateModel.references_model`
3376. `django/db/migrations/operations/models.py:82:5` · method · `django.db.migrations.operations.models.CreateModel.state_forwards`
3377. `django/db/migrations/operations/models.py:444:5` · method · `django.db.migrations.operations.models.DeleteModel.database_backwards`
3378. `django/db/migrations/operations/models.py:439:5` · method · `django.db.migrations.operations.models.DeleteModel.database_forwards`
3379. `django/db/migrations/operations/models.py:430:5` · method · `django.db.migrations.operations.models.DeleteModel.deconstruct`
3380. `django/db/migrations/operations/models.py:436:5` · method · `django.db.migrations.operations.models.DeleteModel.state_forwards`
3381. `django/db/migrations/operations/models.py:22:5` · method · `django.db.migrations.operations.models.ModelOperation.__init__`
3382. `django/db/migrations/operations/models.py:37:5` · method · `django.db.migrations.operations.models.ModelOperation.can_reduce_through`
3383. `django/db/migrations/operations/models.py:32:5` · method · `django.db.migrations.operations.models.ModelOperation.reduce`
3384. `django/db/migrations/operations/models.py:467:5` · method · `django.db.migrations.operations.models.RenameModel.__init__`
3385. `django/db/migrations/operations/models.py:538:5` · method · `django.db.migrations.operations.models.RenameModel.database_backwards`
3386. `django/db/migrations/operations/models.py:490:5` · method · `django.db.migrations.operations.models.RenameModel.database_forwards`
3387. `django/db/migrations/operations/models.py:480:5` · method · `django.db.migrations.operations.models.RenameModel.deconstruct`
3388. `django/db/migrations/operations/models.py:487:5` · method · `django.db.migrations.operations.models.RenameModel.state_forwards`
3389. `django/db/migrations/operations/special.py:146:5` · method · `django.db.migrations.operations.special.RunPython.__init__`
3390. `django/db/migrations/operations/special.py:198:5` · method · `django.db.migrations.operations.special.RunPython.database_backwards`
3391. `django/db/migrations/operations/special.py:185:5` · method · `django.db.migrations.operations.special.RunPython.database_forwards`
3392. `django/db/migrations/operations/special.py:164:5` · method · `django.db.migrations.operations.special.RunPython.deconstruct`
3393. `django/db/migrations/operations/special.py:180:5` · method · `django.db.migrations.operations.special.RunPython.state_forwards`
3394. `django/db/migrations/operations/special.py:75:5` · method · `django.db.migrations.operations.special.RunSQL.__init__`
3395. `django/db/migrations/operations/special.py:121:5` · method · `django.db.migrations.operations.special.RunSQL._run_sql`
3396. `django/db/migrations/operations/special.py:110:5` · method · `django.db.migrations.operations.special.RunSQL.database_backwards`
3397. `django/db/migrations/operations/special.py:104:5` · method · `django.db.migrations.operations.special.RunSQL.database_forwards`
3398. `django/db/migrations/operations/special.py:84:5` · method · `django.db.migrations.operations.special.RunSQL.deconstruct`
3399. `django/db/migrations/operations/special.py:100:5` · method · `django.db.migrations.operations.special.RunSQL.state_forwards`
3400. `django/db/migrations/operations/special.py:17:5` · method · `django.db.migrations.operations.special.SeparateDatabaseAndState.__init__`
3401. `django/db/migrations/operations/special.py:43:5` · method · `django.db.migrations.operations.special.SeparateDatabaseAndState.database_backwards`
3402. `django/db/migrations/operations/special.py:33:5` · method · `django.db.migrations.operations.special.SeparateDatabaseAndState.database_forwards`
3403. `django/db/migrations/operations/special.py:21:5` · method · `django.db.migrations.operations.special.SeparateDatabaseAndState.deconstruct`
3404. `django/db/migrations/operations/special.py:29:5` · method · `django.db.migrations.operations.special.SeparateDatabaseAndState.state_forwards`
3405. `django/db/migrations/optimizer.py:12:5` · method · `django.db.migrations.optimizer.MigrationOptimizer.optimize`
3406. `django/db/migrations/optimizer.py:40:5` · method · `django.db.migrations.optimizer.MigrationOptimizer.optimize_inner`
3407. `django/db/migrations/questioner.py:91:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner.__init__`
3408. `django/db/migrations/questioner.py:128:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner._ask_default`
3409. `django/db/migrations/questioner.py:99:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner._boolean_input`
3410. `django/db/migrations/questioner.py:109:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner._choice_input`
3411. `django/db/migrations/questioner.py:255:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner.ask_auto_now_add_addition`
3412. `django/db/migrations/questioner.py:247:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner.ask_merge`
3413. `django/db/migrations/questioner.py:172:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner.ask_not_null_addition`
3414. `django/db/migrations/questioner.py:195:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner.ask_not_null_alteration`
3415. `django/db/migrations/questioner.py:223:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner.ask_rename`
3416. `django/db/migrations/questioner.py:238:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner.ask_rename_model`
3417. `django/db/migrations/questioner.py:275:5` · method · `django.db.migrations.questioner.InteractiveMigrationQuestioner.ask_unique_callable_default_addition`
3418. `django/db/migrations/questioner.py:22:5` · method · `django.db.migrations.questioner.MigrationQuestioner.__init__`
3419. `django/db/migrations/questioner.py:27:5` · method · `django.db.migrations.questioner.MigrationQuestioner.ask_initial`
3420. `django/db/migrations/questioner.py:75:5` · method · `django.db.migrations.questioner.MigrationQuestioner.ask_merge`
3421. `django/db/migrations/questioner.py:67:5` · method · `django.db.migrations.questioner.MigrationQuestioner.ask_rename`
3422. `django/db/migrations/questioner.py:71:5` · method · `django.db.migrations.questioner.MigrationQuestioner.ask_rename_model`
3423. `django/db/migrations/questioner.py:298:5` · method · `django.db.migrations.questioner.NonInteractiveMigrationQuestioner.__init__`
3424. `django/db/migrations/questioner.py:339:5` · method · `django.db.migrations.questioner.NonInteractiveMigrationQuestioner.ask_auto_now_add_addition`
3425. `django/db/migrations/questioner.py:321:5` · method · `django.db.migrations.questioner.NonInteractiveMigrationQuestioner.ask_not_null_addition`
3426. `django/db/migrations/questioner.py:331:5` · method · `django.db.migrations.questioner.NonInteractiveMigrationQuestioner.ask_not_null_alteration`
3427. `django/db/migrations/questioner.py:314:5` · method · `django.db.migrations.questioner.NonInteractiveMigrationQuestioner.log_lack_of_migration`
3428. `django/db/migrations/recorder.py:48:5` · method · `django.db.migrations.recorder.MigrationRecorder.__init__`
3429. `django/db/migrations/recorder.py:84:5` · method · `django.db.migrations.recorder.MigrationRecorder.applied_migrations`
3430. `django/db/migrations/recorder.py:69:5` · method · `django.db.migrations.recorder.MigrationRecorder.ensure_schema`
3431. `django/db/migrations/recorder.py:109:5` · method · `django.db.migrations.recorder.MigrationRecorder.flush`
3432. `django/db/migrations/recorder.py:56:5` · method · `django.db.migrations.recorder.MigrationRecorder.has_table`
3433. `django/db/migrations/recorder.py:99:5` · method · `django.db.migrations.recorder.MigrationRecorder.record_applied`
3434. `django/db/migrations/recorder.py:104:5` · method · `django.db.migrations.recorder.MigrationRecorder.record_unapplied`
3435. `django/db/migrations/serializer.py:42:5` · method · `django.db.migrations.serializer.BaseSequenceSerializer._format`
3436. `django/db/migrations/serializer.py:47:5` · method · `django.db.migrations.serializer.BaseSequenceSerializer.serialize`
3437. `django/db/migrations/serializer.py:32:5` · method · `django.db.migrations.serializer.BaseSerializer.__init__`
3438. `django/db/migrations/serializer.py:35:5` · method · `django.db.migrations.serializer.BaseSerializer.serialize`
3439. `django/db/migrations/serializer.py:64:5` · method · `django.db.migrations.serializer.BaseSimpleSerializer.serialize`
3440. `django/db/migrations/serializer.py:59:5` · method · `django.db.migrations.serializer.BaseUnorderedSequenceSerializer.__init__`
3441. `django/db/migrations/serializer.py:69:5` · method · `django.db.migrations.serializer.ChoicesSerializer.serialize`
3442. `django/db/migrations/serializer.py:76:5` · method · `django.db.migrations.serializer.DateTimeSerializer.serialize`
3443. `django/db/migrations/serializer.py:83:5` · method · `django.db.migrations.serializer.DatetimeDatetimeSerializer.serialize`
3444. `django/db/migrations/serializer.py:91:5` · method · `django.db.migrations.serializer.DecimalSerializer.serialize`
3445. `django/db/migrations/serializer.py:111:5` · staticmethod · `django.db.migrations.serializer.DeconstructableSerializer._serialize_path`
3446. `django/db/migrations/serializer.py:121:5` · method · `django.db.migrations.serializer.DeconstructableSerializer.serialize`
3447. `django/db/migrations/serializer.py:97:5` · staticmethod · `django.db.migrations.serializer.DeconstructableSerializer.serialize_deconstructed`
3448. `django/db/migrations/serializer.py:126:5` · method · `django.db.migrations.serializer.DictionarySerializer.serialize`
3449. `django/db/migrations/serializer.py:139:5` · method · `django.db.migrations.serializer.EnumSerializer.serialize`
3450. `django/db/migrations/serializer.py:162:5` · method · `django.db.migrations.serializer.FloatSerializer.serialize`
3451. `django/db/migrations/serializer.py:174:5` · method · `django.db.migrations.serializer.FunctionTypeSerializer.serialize`
3452. `django/db/migrations/serializer.py:202:5` · method · `django.db.migrations.serializer.FunctoolsPartialSerializer.serialize`
3453. `django/db/migrations/serializer.py:224:5` · method · `django.db.migrations.serializer.IterableSerializer.serialize`
3454. `django/db/migrations/serializer.py:238:5` · method · `django.db.migrations.serializer.ModelFieldSerializer.serialize`
3455. `django/db/migrations/serializer.py:244:5` · method · `django.db.migrations.serializer.ModelManagerSerializer.serialize`
3456. `django/db/migrations/state.py:25:1` · function · `django.db.migrations.state._get_app_label_and_model_name`
3457. `django/db/migrations/state.py:33:1` · function · `django.db.migrations.state._get_related_models`
3458. `django/db/migrations/state.py:68:1` · function · `django.db.migrations.state.get_related_models_recursive`
3459. `django/db/migrations/state.py:57:1` · function · `django.db.migrations.state.get_related_models_tuples`
3460. `django/db/migrations/state.py:100:5` · method · `django.db.migrations.state.ProjectState.__init__`
3461. `django/db/migrations/state.py:214:5` · method · `django.db.migrations.state.ProjectState._alter_option`
3462. `django/db/migrations/state.py:203:5` · method · `django.db.migrations.state.ProjectState._append_option`
3463. `django/db/migrations/state.py:208:5` · method · `django.db.migrations.state.ProjectState._remove_option`
3464. `django/db/migrations/state.py:242:5` · method · `django.db.migrations.state.ProjectState.add_constraint`
3465. `django/db/migrations/state.py:253:5` · method · `django.db.migrations.state.ProjectState.add_field`
3466. `django/db/migrations/state.py:222:5` · method · `django.db.migrations.state.ProjectState.add_index`
3467. `django/db/migrations/state.py:118:5` · method · `django.db.migrations.state.ProjectState.add_model`
3468. `django/db/migrations/state.py:248:5` · method · `django.db.migrations.state.ProjectState.alter_constraint`
3469. `django/db/migrations/state.py:198:5` · method · `django.db.migrations.state.ProjectState.alter_model_managers`
3470. `django/db/migrations/state.py:181:5` · method · `django.db.migrations.state.ProjectState.alter_model_options`
3471. `django/db/migrations/state.py:245:5` · method · `django.db.migrations.state.ProjectState.remove_constraint`
3472. `django/db/migrations/state.py:225:5` · method · `django.db.migrations.state.ProjectState.remove_index`
3473. `django/db/migrations/state.py:126:5` · method · `django.db.migrations.state.ProjectState.remove_model`
3474. `django/db/migrations/state.py:190:5` · method · `django.db.migrations.state.ProjectState.remove_model_options`
3475. `django/db/migrations/state.py:228:5` · method · `django.db.migrations.state.ProjectState.rename_index`
3476. `django/db/migrations/state.py:142:5` · method · `django.db.migrations.state.ProjectState.rename_model`
3477. `django/db/migrations/utils.py:127:1` · function · `django.db.migrations.utils.field_is_referenced`
3478. `django/db/migrations/utils.py:53:1` · function · `django.db.migrations.utils.field_references`
3479. `django/db/migrations/utils.py:23:1` · function · `django.db.migrations.utils.get_migration_name_timestamp`
3480. `django/db/migrations/utils.py:27:1` · function · `django.db.migrations.utils.resolve_relation`
3481. `django/db/migrations/utils.py:13:5` · method · `django.db.migrations.utils.RegexObject.__init__`
3482. `django/db/migrations/writer.py:124:5` · method · `django.db.migrations.writer.MigrationWriter.__init__`
3483. `django/db/migrations/writer.py:129:5` · method · `django.db.migrations.writer.MigrationWriter.as_string`
3484. `django/db/migrations/writer.py:290:5` · classmethod · `django.db.migrations.writer.MigrationWriter.register_serializer`
3485. `django/db/migrations/writer.py:286:5` · classmethod · `django.db.migrations.writer.MigrationWriter.serialize`
3486. `django/db/migrations/writer.py:294:5` · classmethod · `django.db.migrations.writer.MigrationWriter.unregister_serializer`
3487. `django/db/migrations/writer.py:19:5` · method · `django.db.migrations.writer.OperationWriter.__init__`
3488. `django/db/migrations/writer.py:111:5` · method · `django.db.migrations.writer.OperationWriter.feed`
3489. `django/db/migrations/writer.py:105:5` · method · `django.db.migrations.writer.OperationWriter.indent`
3490. `django/db/migrations/writer.py:114:5` · method · `django.db.migrations.writer.OperationWriter.render`
3491. `django/db/migrations/writer.py:24:5` · method · `django.db.migrations.writer.OperationWriter.serialize`
3492. `django/db/migrations/writer.py:108:5` · method · `django.db.migrations.writer.OperationWriter.unindent`
3493. `django/db/models/aggregates.py:143:5` · method · `django.db.models.aggregates.Aggregate._get_repr_options`
3494. `django/db/models/aggregates.py:51:5` · method · `django.db.models.aggregates.Aggregate.get_source_expressions`
3495. `django/db/models/aggregates.py:47:5` · method · `django.db.models.aggregates.Aggregate.get_source_fields`
3496. `django/db/models/aggregates.py:59:5` · method · `django.db.models.aggregates.Aggregate.resolve_expression`
3497. `django/db/models/aggregates.py:55:5` · method · `django.db.models.aggregates.Aggregate.set_source_expressions`
3498. `django/db/models/aggregates.py:212:5` · method · `django.db.models.aggregates.StdDev._get_repr_options`
3499. `django/db/models/aggregates.py:231:5` · method · `django.db.models.aggregates.Variance._get_repr_options`
3500. `django/db/models/base.py:89:1` · function · `django.db.models.base._has_contribute_to_class`
3501. `django/db/models/base.py:71:1` · function · `django.db.models.base.subclass_exception`
3502. `django/db/models/base.py:1205:5` · method · `django.db.models.base.Model._do_insert`
3503. `django/db/models/base.py:1177:5` · method · `django.db.models.base.Model._do_update`
3504. `django/db/models/base.py:1293:5` · method · `django.db.models.base.Model._get_FIELD_display`
3505. `django/db/models/base.py:1322:5` · method · `django.db.models.base.Model._get_next_or_previous_in_order`
3506. `django/db/models/base.py:655:5` · method · `django.db.models.base.Model._get_pk_val`
3507. `django/db/models/base.py:667:5` · method · `django.db.models.base.Model._is_pk_set`
3508. `django/db/models/base.py:1218:5` · method · `django.db.models.base.Model._prepare_related_fields_for_save`
3509. `django/db/models/base.py:1034:5` · method · `django.db.models.base.Model._save_parents`
3510. `django/db/models/base.py:1081:5` · method · `django.db.models.base.Model._save_table`
3511. `django/db/models/base.py:659:5` · method · `django.db.models.base.Model._set_pk_val`
3512. `django/db/models/base.py:943:5` · classmethod · `django.db.models.base.Model._validate_force_insert`
3513. `django/db/models/base.py:1272:5` · method · `django.db.models.base.Model.delete`
3514. `django/db/models/base.py:577:5` · classmethod · `django.db.models.base.Model.from_db`
3515. `django/db/models/base.py:674:5` · method · `django.db.models.base.Model.get_deferred_fields`
3516. `django/db/models/base.py:684:5` · method · `django.db.models.base.Model.refresh_from_db`
3517. `django/db/models/base.py:962:5` · method · `django.db.models.base.Model.save_base`
3518. `django/db/models/base.py:772:5` · method · `django.db.models.base.Model.serializable_value`
3519. `django/db/models/base.py:377:5` · method · `django.db.models.base.ModelBase._prepare`
3520. `django/db/models/base.py:371:5` · method · `django.db.models.base.ModelBase.add_to_class`
3521. `django/db/models/constraints.py:95:5` · method · `django.db.models.constraints.BaseConstraint._check_references`
3522. `django/db/models/constraints.py:74:5` · classmethod · `django.db.models.constraints.BaseConstraint._expression_refs_exclude`
3523. `django/db/models/constraints.py:148:5` · method · `django.db.models.constraints.BaseConstraint.clone`
3524. `django/db/models/constraints.py:64:5` · method · `django.db.models.constraints.BaseConstraint.constraint_sql`
3525. `django/db/models/constraints.py:67:5` · method · `django.db.models.constraints.BaseConstraint.create_sql`
3526. `django/db/models/constraints.py:135:5` · method · `django.db.models.constraints.BaseConstraint.deconstruct`
3527. `django/db/models/constraints.py:89:5` · method · `django.db.models.constraints.BaseConstraint.get_violation_error_message`
3528. `django/db/models/constraints.py:70:5` · method · `django.db.models.constraints.BaseConstraint.remove_sql`
3529. `django/db/models/constraints.py:203:5` · method · `django.db.models.constraints.CheckConstraint._check`
3530. `django/db/models/constraints.py:185:5` · method · `django.db.models.constraints.CheckConstraint._get_check`
3531. `django/db/models/constraints.py:242:5` · method · `django.db.models.constraints.CheckConstraint._get_check_sql`
3532. `django/db/models/constraints.py:193:5` · method · `django.db.models.constraints.CheckConstraint._set_check`
3533. `django/db/models/constraints.py:249:5` · method · `django.db.models.constraints.CheckConstraint.constraint_sql`
3534. `django/db/models/constraints.py:253:5` · method · `django.db.models.constraints.CheckConstraint.create_sql`
3535. `django/db/models/constraints.py:298:5` · method · `django.db.models.constraints.CheckConstraint.deconstruct`
3536. `django/db/models/constraints.py:257:5` · method · `django.db.models.constraints.CheckConstraint.remove_sql`
3537. `django/db/models/constraints.py:388:5` · method · `django.db.models.constraints.UniqueConstraint._check`
3538. `django/db/models/constraints.py:486:5` · method · `django.db.models.constraints.UniqueConstraint._get_condition_sql`
3539. `django/db/models/constraints.py:495:5` · method · `django.db.models.constraints.UniqueConstraint._get_index_expressions`
3540. `django/db/models/constraints.py:507:5` · method · `django.db.models.constraints.UniqueConstraint.constraint_sql`
3541. `django/db/models/deletion.py:22:1` · function · `django.db.models.deletion.CASCADE`
3542. `django/db/models/deletion.py:80:1` · function · `django.db.models.deletion.DO_NOTHING`
3543. `django/db/models/deletion.py:34:1` · function · `django.db.models.deletion.PROTECT`
3544. `django/db/models/deletion.py:47:1` · function · `django.db.models.deletion.RESTRICT`
3545. `django/db/models/deletion.py:52:1` · function · `django.db.models.deletion.SET`
3546. `django/db/models/deletion.py:76:1` · function · `django.db.models.deletion.SET_DEFAULT`
3547. `django/db/models/deletion.py:69:1` · function · `django.db.models.deletion.SET_NULL`
3548. `django/db/models/deletion.py:84:1` · function · `django.db.models.deletion.get_candidate_relations_to_delete`
3549. `django/db/models/deletion.py:95:5` · method · `django.db.models.deletion.Collector.__init__`
3550. `django/db/models/deletion.py:180:5` · method · `django.db.models.deletion.Collector._has_signal_listeners`
3551. `django/db/models/deletion.py:116:5` · method · `django.db.models.deletion.Collector.add`
3552. `django/db/models/deletion.py:140:5` · method · `django.db.models.deletion.Collector.add_dependency`
3553. `django/db/models/deletion.py:148:5` · method · `django.db.models.deletion.Collector.add_field_update`
3554. `django/db/models/deletion.py:155:5` · method · `django.db.models.deletion.Collector.add_restricted_objects`
3555. `django/db/models/deletion.py:185:5` · method · `django.db.models.deletion.Collector.can_fast_delete`
3556. `django/db/models/deletion.py:167:5` · method · `django.db.models.deletion.Collector.clear_restricted_objects_from_queryset`
3557. `django/db/models/deletion.py:160:5` · method · `django.db.models.deletion.Collector.clear_restricted_objects_from_set`
3558. `django/db/models/deletion.py:229:5` · method · `django.db.models.deletion.Collector.get_del_batches`
3559. `django/db/models/deletion.py:11:5` · method · `django.db.models.deletion.ProtectedError.__init__`
3560. `django/db/models/deletion.py:17:5` · method · `django.db.models.deletion.RestrictedError.__init__`
3561. `django/db/models/expressions.py:193:5` · method · `django.db.models.expressions.BaseExpression.__init__`
3562. `django/db/models/expressions.py:345:5` · method · `django.db.models.expressions.BaseExpression._resolve_output_field`
3563. `django/db/models/expressions.py:225:5` · method · `django.db.models.expressions.BaseExpression.as_sql`
3564. `django/db/models/expressions.py:442:5` · method · `django.db.models.expressions.BaseExpression.copy`
3565. `django/db/models/expressions.py:202:5` · method · `django.db.models.expressions.BaseExpression.get_db_converters`
3566. `django/db/models/expressions.py:459:5` · method · `django.db.models.expressions.BaseExpression.get_group_by_cols`
3567. `django/db/models/expressions.py:402:5` · method · `django.db.models.expressions.BaseExpression.get_lookup`
3568. `django/db/models/expressions.py:434:5` · method · `django.db.models.expressions.BaseExpression.get_refs`
3569. `django/db/models/expressions.py:405:5` · method · `django.db.models.expressions.BaseExpression.get_transform`
3570. `django/db/models/expressions.py:445:5` · method · `django.db.models.expressions.BaseExpression.prefix_references`
3571. `django/db/models/expressions.py:408:5` · method · `django.db.models.expressions.BaseExpression.relabeled_clone`
3572. `django/db/models/expressions.py:418:5` · method · `django.db.models.expressions.BaseExpression.replace_expressions`
3573. `django/db/models/expressions.py:279:5` · method · `django.db.models.expressions.BaseExpression.resolve_expression`
3574. `django/db/models/expressions.py:212:5` · method · `django.db.models.expressions.BaseExpression.set_source_expressions`
3575. `django/db/models/expressions.py:63:5` · method · `django.db.models.expressions.Combinable._combine`
3576. `django/db/models/expressions.py:104:5` · method · `django.db.models.expressions.Combinable.bitand`
3577. `django/db/models/expressions.py:107:5` · method · `django.db.models.expressions.Combinable.bitleftshift`
3578. `django/db/models/expressions.py:130:5` · method · `django.db.models.expressions.Combinable.bitor`
3579. `django/db/models/expressions.py:110:5` · method · `django.db.models.expressions.Combinable.bitrightshift`
3580. `django/db/models/expressions.py:120:5` · method · `django.db.models.expressions.Combinable.bitxor`
3581. `django/db/models/fields/__init__.py:108:1` · function · `django.db.models.fields._empty`
3582. `django/db/models/fields/__init__.py:88:1` · function · `django.db.models.fields._load_field`
3583. `django/db/models/fields/__init__.py:114:1` · function · `django.db.models.fields.return_None`
3584. `django/db/models/fields/__init__.py:317:5` · method · `django.db.models.fields.Field._check_choices`
3585. `django/db/models/fields/__init__.py:426:5` · method · `django.db.models.fields.Field._check_db_index`
3586. `django/db/models/fields/__init__.py:512:5` · method · `django.db.models.fields.Field._check_deprecation_details`
3587. `django/db/models/fields/__init__.py:279:5` · method · `django.db.models.fields.Field._check_field_name`
3588. `django/db/models/fields/__init__.py:460:5` · method · `django.db.models.fields.Field._check_null_allowed_for_primary_keys`
3589. `django/db/models/fields/__init__.py:492:5` · method · `django.db.models.fields.Field._check_validators`
3590. `django/db/models/fields/__init__.py:314:5` · classmethod · `django.db.models.fields.Field._choices_is_value`
3591. `django/db/models/fields/__init__.py:179:5` · method · `django.db.models.fields.Field._description`
3592. `django/db/models/fields/__init__.py:829:5` · method · `django.db.models.fields.Field.clean`
3593. `django/db/models/fields/__init__.py:666:5` · method · `django.db.models.fields.Field.clone`
3594. `django/db/models/fields/__init__.py:843:5` · method · `django.db.models.fields.Field.db_check`
3595. `django/db/models/fields/__init__.py:840:5` · method · `django.db.models.fields.Field.db_type_parameters`
3596. `django/db/models/fields/__init__.py:570:5` · method · `django.db.models.fields.Field.deconstruct`
3597. `django/db/models/fields/__init__.py:539:5` · method · `django.db.models.fields.Field.get_col`
3598. `django/db/models/fields/__init__.py:747:5` · method · `django.db.models.fields.Field.get_pk_value_on_save`
3599. `django/db/models/fields/__init__.py:782:5` · method · `django.db.models.fields.Field.run_validators`
3600. `django/db/models/fields/__init__.py:798:5` · method · `django.db.models.fields.Field.validate`
3601. `django/db/models/fields/composite.py:168:1` · function · `django.db.models.fields.composite.unnest`
3602. `django/db/models/fields/composite.py:19:5` · method · `django.db.models.fields.composite.AttributeSetter.__init__`
3603. `django/db/models/fields/composite.py:24:5` · method · `django.db.models.fields.composite.CompositeAttribute.__init__`
3604. `django/db/models/fields/composite.py:129:5` · method · `django.db.models.fields.composite.CompositePrimaryKey._check_field_name`
3605. `django/db/models/fields/composite.py:92:5` · method · `django.db.models.fields.composite.CompositePrimaryKey.contribute_to_class`
3606. `django/db/models/fields/composite.py:78:5` · method · `django.db.models.fields.composite.CompositePrimaryKey.deconstruct`
3607. `django/db/models/fields/composite.py:97:5` · method · `django.db.models.fields.composite.CompositePrimaryKey.get_attname_column`
3608. `django/db/models/fields/composite.py:110:5` · method · `django.db.models.fields.composite.CompositePrimaryKey.get_col`
3609. `django/db/models/fields/composite.py:118:5` · method · `django.db.models.fields.composite.CompositePrimaryKey.get_pk_value_on_save`
3610. `django/db/models/fields/composite.py:148:5` · method · `django.db.models.fields.composite.CompositePrimaryKey.to_python`
3611. `django/db/models/fields/composite.py:140:5` · method · `django.db.models.fields.composite.CompositePrimaryKey.value_to_string`
3612. `django/db/models/fields/files.py:21:5` · method · `django.db.models.fields.files.FieldFile.__init__`
3613. `django/db/models/fields/files.py:57:5` · method · `django.db.models.fields.files.FieldFile._del_file`
3614. `django/db/models/fields/files.py:48:5` · method · `django.db.models.fields.files.FieldFile._get_file`
3615. `django/db/models/fields/files.py:42:5` · method · `django.db.models.fields.files.FieldFile._require_file`
3616. `django/db/models/fields/files.py:94:5` · method · `django.db.models.fields.files.FieldFile._set_instance_attribute`
3617. `django/db/models/fields/files.py:134:5` · method · `django.db.models.fields.files.FieldFile.close`
3618. `django/db/models/fields/files.py:109:5` · method · `django.db.models.fields.files.FieldFile.delete`
3619. `django/db/models/fields/files.py:79:5` · method · `django.db.models.fields.files.FieldFile.open`
3620. `django/db/models/fields/files.py:97:5` · method · `django.db.models.fields.files.FieldFile.save`
3621. `django/db/models/fields/files.py:277:5` · method · `django.db.models.fields.files.FileField._check_primary_key`
3622. `django/db/models/fields/files.py:290:5` · method · `django.db.models.fields.files.FileField._check_upload_to`
3623. `django/db/models/fields/files.py:304:5` · method · `django.db.models.fields.files.FileField.deconstruct`
3624. `django/db/models/fields/files.py:345:5` · method · `django.db.models.fields.files.FileField.generate_filename`
3625. `django/db/models/fields/files.py:317:5` · method · `django.db.models.fields.files.FileField.get_prep_value`
3626. `django/db/models/fields/files.py:325:5` · method · `django.db.models.fields.files.FileField.pre_save`
3627. `django/db/models/fields/files.py:360:5` · method · `django.db.models.fields.files.FileField.save_form_data`
3628. `django/db/models/fields/files.py:439:5` · method · `django.db.models.fields.files.ImageField._check_image_library_installed`
3629. `django/db/models/fields/files.py:457:5` · method · `django.db.models.fields.files.ImageField.deconstruct`
3630. `django/db/models/fields/files.py:404:5` · method · `django.db.models.fields.files.ImageFieldFile._set_instance_attribute`
3631. `django/db/models/fields/files.py:410:5` · method · `django.db.models.fields.files.ImageFieldFile.delete`
3632. `django/db/models/fields/generated.py:140:5` · method · `django.db.models.fields.generated.GeneratedField._check_persistence`
3633. `django/db/models/fields/generated.py:111:5` · method · `django.db.models.fields.generated.GeneratedField._check_supported`
3634. `django/db/models/fields/generated.py:193:5` · method · `django.db.models.fields.generated.GeneratedField.db_parameters`
3635. `django/db/models/fields/generated.py:196:5` · method · `django.db.models.fields.generated.GeneratedField.db_type_parameters`
3636. `django/db/models/fields/generated.py:181:5` · method · `django.db.models.fields.generated.GeneratedField.deconstruct`
3637. `django/db/models/fields/generated.py:54:5` · method · `django.db.models.fields.generated.GeneratedField.generated_sql`
3638. `django/db/models/fields/generated.py:41:5` · method · `django.db.models.fields.generated.GeneratedField.get_col`
3639. `django/db/models/fields/generated.py:190:5` · method · `django.db.models.fields.generated.GeneratedField.get_internal_type`
3640. `django/db/models/fields/json.py:151:1` · function · `django.db.models.fields.json.compile_json_path`
3641. `django/db/models/fields/json.py:183:5` · method · `django.db.models.fields.json.ContainedBy.as_sql`
3642. `django/db/models/fields/json.py:168:5` · method · `django.db.models.fields.json.DataContains.as_sql`
3643. `django/db/models/fields/json.py:201:5` · method · `django.db.models.fields.json.HasKeyLookup._as_sql_parts`
3644. `django/db/models/fields/json.py:225:5` · method · `django.db.models.fields.json.HasKeyLookup._combine_sql_parts`
3645. `django/db/models/fields/json.py:241:5` · method · `django.db.models.fields.json.HasKeyLookup.as_mysql`
3646. `django/db/models/fields/json.py:246:5` · method · `django.db.models.fields.json.HasKeyLookup.as_oracle`
3647. `django/db/models/fields/json.py:263:5` · method · `django.db.models.fields.json.HasKeyLookup.as_postgresql`
3648. `django/db/models/fields/json.py:231:5` · method · `django.db.models.fields.json.HasKeyLookup.as_sql`
3649. `django/db/models/fields/json.py:271:5` · method · `django.db.models.fields.json.HasKeyLookup.as_sqlite`
3650. `django/db/models/fields/json.py:197:5` · method · `django.db.models.fields.json.HasKeyLookup.compile_json_path_final_key`
3651. `django/db/models/fields/json.py:288:5` · method · `django.db.models.fields.json.HasKeys.get_prep_lookup`
3652. `django/db/models/fields/json.py:52:5` · method · `django.db.models.fields.json.JSONField._check_supported`
3653. `django/db/models/fields/json.py:76:5` · method · `django.db.models.fields.json.JSONField.deconstruct`
3654. `django/db/models/fields/json.py:84:5` · method · `django.db.models.fields.json.JSONField.from_db_value`
3655. `django/db/models/fields/json.py:104:5` · method · `django.db.models.fields.json.JSONField.get_db_prep_save`
3656. `django/db/models/fields/json.py:99:5` · method · `django.db.models.fields.json.JSONField.get_db_prep_value`
3657. `django/db/models/fields/json.py:120:5` · method · `django.db.models.fields.json.JSONField.get_transform`
3658. `django/db/models/fields/json.py:126:5` · method · `django.db.models.fields.json.JSONField.validate`
3659. `django/db/models/fields/json.py:137:5` · method · `django.db.models.fields.json.JSONField.value_to_string`
3660. `django/db/models/fields/mixins.py:56:5` · method · `django.db.models.fields.mixins.CheckFieldDefaultMixin._check_default`
3661. `django/db/models/fields/mixins.py:49:5` · method · `django.db.models.fields.mixins.FieldCacheMixin.delete_cached_value`
3662. `django/db/models/fields/mixins.py:19:5` · method · `django.db.models.fields.mixins.FieldCacheMixin.get_cache_name`
3663. `django/db/models/fields/mixins.py:43:5` · method · `django.db.models.fields.mixins.FieldCacheMixin.is_cached`
3664. `django/db/models/fields/mixins.py:46:5` · method · `django.db.models.fields.mixins.FieldCacheMixin.set_cached_value`
3665. `django/db/models/fields/related.py:45:1` · function · `django.db.models.fields.related.resolve_relation`
3666. `django/db/models/fields/related.py:609:5` · method · `django.db.models.fields.related.ForeignObject._check_to_fields_composite_pk`
3667. `django/db/models/fields/related.py:587:5` · method · `django.db.models.fields.related.ForeignObject._check_to_fields_exist`
3668. `django/db/models/fields/related.py:640:5` · method · `django.db.models.fields.related.ForeignObject._check_unique_target`
3669. `django/db/models/fields/related.py:714:5` · method · `django.db.models.fields.related.ForeignObject.deconstruct`
3670. `django/db/models/fields/related.py:794:5` · method · `django.db.models.fields.related.ForeignObject.get_foreign_related_value`
3671. `django/db/models/fields/related.py:791:5` · method · `django.db.models.fields.related.ForeignObject.get_local_related_value`
3672. `django/db/models/fields/related.py:749:5` · method · `django.db.models.fields.related.ForeignObject.resolve_related_fields`
3673. `django/db/models/fields/related.py:230:5` · method · `django.db.models.fields.related.RelatedField._check_clashes`
3674. `django/db/models/fields/related.py:212:5` · method · `django.db.models.fields.related.RelatedField._check_referencing_to_swapped_model`
3675. `django/db/models/fields/related.py:128:5` · method · `django.db.models.fields.related.RelatedField._check_related_name_is_valid`
3676. `django/db/models/fields/related.py:156:5` · method · `django.db.models.fields.related.RelatedField._check_related_query_name_is_valid`
3677. `django/db/models/fields/related.py:189:5` · method · `django.db.models.fields.related.RelatedField._check_relation_model_exists`
3678. `django/db/models/fields/related.py:384:5` · method · `django.db.models.fields.related.RelatedField.deconstruct`
3679. `django/db/models/fields/related.py:452:5` · method · `django.db.models.fields.related.RelatedField.do_related_class`
3680. `django/db/models/fields/related.py:394:5` · method · `django.db.models.fields.related.RelatedField.get_forward_related_filter`
3681. `django/db/models/fields/related.py:456:5` · method · `django.db.models.fields.related.RelatedField.get_limit_choices_to`
3682. `django/db/models/fields/related.py:407:5` · method · `django.db.models.fields.related.RelatedField.get_reverse_related_filter`
3683. `django/db/models/fields/related.py:489:5` · method · `django.db.models.fields.related.RelatedField.related_query_name`
3684. `django/db/models/fields/related.py:442:5` · method · `django.db.models.fields.related.RelatedField.set_attributes_from_rel`
3685. `django/db/models/fields/related_descriptors.py:99:1` · function · `django.db.models.fields.related_descriptors._filter_prefetch_queryset`
3686. `django/db/models/fields/related_descriptors.py:1035:1` · function · `django.db.models.fields.related_descriptors.create_forward_many_to_many_manager`
3687. `django/db/models/fields/related_descriptors.py:674:1` · function · `django.db.models.fields.related_descriptors.create_reverse_many_to_one_manager`
3688. `django/db/models/fields/related_descriptors.py:136:5` · method · `django.db.models.fields.related_descriptors.ForwardManyToOneDescriptor.__init__`
3689. `django/db/models/fields/related_descriptors.py:221:5` · method · `django.db.models.fields.related_descriptors.ForwardManyToOneDescriptor.get_object`
3690. `django/db/models/fields/related_descriptors.py:163:5` · method · `django.db.models.fields.related_descriptors.ForwardManyToOneDescriptor.get_prefetch_queryset`
3691. `django/db/models/fields/related_descriptors.py:174:5` · method · `django.db.models.fields.related_descriptors.ForwardManyToOneDescriptor.get_prefetch_querysets`
3692. `django/db/models/fields/related_descriptors.py:157:5` · method · `django.db.models.fields.related_descriptors.ForwardManyToOneDescriptor.is_cached`
3693. `django/db/models/fields/related_descriptors.py:374:5` · method · `django.db.models.fields.related_descriptors.ForwardOneToOneDescriptor.get_object`
3694. `django/db/models/fields/related_descriptors.py:1005:5` · method · `django.db.models.fields.related_descriptors.ManyToManyDescriptor.__init__`
3695. `django/db/models/fields/related_descriptors.py:1027:5` · method · `django.db.models.fields.related_descriptors.ManyToManyDescriptor._get_set_deprecation_msg_params`
3696. `django/db/models/fields/related_descriptors.py:633:5` · method · `django.db.models.fields.related_descriptors.ReverseManyToOneDescriptor.__init__`
3697. `django/db/models/fields/related_descriptors.py:661:5` · method · `django.db.models.fields.related_descriptors.ReverseManyToOneDescriptor._get_set_deprecation_msg_params`
3698. `django/db/models/fields/related_descriptors.py:426:5` · method · `django.db.models.fields.related_descriptors.ReverseOneToOneDescriptor.__init__`
3699. `django/db/models/fields/related_descriptors.py:454:5` · method · `django.db.models.fields.related_descriptors.ReverseOneToOneDescriptor.get_prefetch_queryset`
3700. `django/db/models/fields/related_descriptors.py:465:5` · method · `django.db.models.fields.related_descriptors.ReverseOneToOneDescriptor.get_prefetch_querysets`
3701. `django/db/models/fields/related_descriptors.py:448:5` · method · `django.db.models.fields.related_descriptors.ReverseOneToOneDescriptor.is_cached`
3702. `django/db/models/fields/related_lookups.py:15:1` · function · `django.db.models.fields.related_lookups.get_normalized_value`
3703. `django/db/models/fields/related_lookups.py:85:5` · method · `django.db.models.fields.related_lookups.RelatedIn.as_sql`
3704. `django/db/models/fields/related_lookups.py:42:5` · method · `django.db.models.fields.related_lookups.RelatedIn.get_prep_lookup`
3705. `django/db/models/fields/related_lookups.py:116:5` · method · `django.db.models.fields.related_lookups.RelatedLookupMixin.as_sql`
3706. `django/db/models/fields/related_lookups.py:98:5` · method · `django.db.models.fields.related_lookups.RelatedLookupMixin.get_prep_lookup`
3707. `django/db/models/fields/reverse_related.py:42:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.__init__`
3708. `django/db/models/fields/reverse_related.py:224:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_accessor_name`
3709. `django/db/models/fields/reverse_related.py:207:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_extra_restriction`
3710. `django/db/models/fields/reverse_related.py:127:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_internal_type`
3711. `django/db/models/fields/reverse_related.py:195:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_joining_columns`
3712. `django/db/models/fields/reverse_related.py:204:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_joining_fields`
3713. `django/db/models/fields/reverse_related.py:118:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_lookup`
3714. `django/db/models/fields/reverse_related.py:121:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_lookups`
3715. `django/db/models/fields/reverse_related.py:242:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_path_info`
3716. `django/db/models/fields/reverse_related.py:124:5` · method · `django.db.models.fields.reverse_related.ForeignObjectRel.get_transform`
3717. `django/db/models/fields/reverse_related.py:364:5` · method · `django.db.models.fields.reverse_related.ManyToManyRel.__init__`
3718. `django/db/models/fields/reverse_related.py:403:5` · method · `django.db.models.fields.reverse_related.ManyToManyRel.get_related_field`
3719. `django/db/models/fields/reverse_related.py:276:5` · method · `django.db.models.fields.reverse_related.ManyToOneRel.__init__`
3720. `django/db/models/fields/reverse_related.py:308:5` · method · `django.db.models.fields.reverse_related.ManyToOneRel.get_related_field`
3721. `django/db/models/fields/reverse_related.py:319:5` · method · `django.db.models.fields.reverse_related.ManyToOneRel.set_field_name`
3722. `django/db/models/fields/reverse_related.py:331:5` · method · `django.db.models.fields.reverse_related.OneToOneRel.__init__`
3723. `django/db/models/fields/tuple_lookups.py:127:5` · method · `django.db.models.fields.tuple_lookups.TupleExact.get_fallback_sql`
3724. `django/db/models/fields/tuple_lookups.py:163:5` · method · `django.db.models.fields.tuple_lookups.TupleGreaterThan.get_fallback_sql`
3725. `django/db/models/fields/tuple_lookups.py:191:5` · method · `django.db.models.fields.tuple_lookups.TupleGreaterThanOrEqual.get_fallback_sql`
3726. `django/db/models/fields/tuple_lookups.py:294:5` · method · `django.db.models.fields.tuple_lookups.TupleIn.check_rhs_elements_length_equals_lhs_length`
3727. `django/db/models/fields/tuple_lookups.py:286:5` · method · `django.db.models.fields.tuple_lookups.TupleIn.check_rhs_is_collection_of_tuples_or_lists`
3728. `django/db/models/fields/tuple_lookups.py:275:5` · method · `django.db.models.fields.tuple_lookups.TupleIn.get_prep_lookup`
3729. `django/db/models/fields/tuple_lookups.py:151:5` · method · `django.db.models.fields.tuple_lookups.TupleIsNull.as_sql`
3730. `django/db/models/fields/tuple_lookups.py:141:5` · method · `django.db.models.fields.tuple_lookups.TupleIsNull.get_prep_lookup`
3731. `django/db/models/fields/tuple_lookups.py:219:5` · method · `django.db.models.fields.tuple_lookups.TupleLessThan.get_fallback_sql`
3732. `django/db/models/fields/tuple_lookups.py:247:5` · method · `django.db.models.fields.tuple_lookups.TupleLessThanOrEqual.get_fallback_sql`
3733. `django/db/models/fields/tuple_lookups.py:120:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.as_sql`
3734. `django/db/models/fields/tuple_lookups.py:65:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.check_rhs_is_supported_expression`
3735. `django/db/models/fields/tuple_lookups.py:50:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.check_rhs_is_tuple_or_list`
3736. `django/db/models/fields/tuple_lookups.py:57:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.check_rhs_length_equals_lhs_length`
3737. `django/db/models/fields/tuple_lookups.py:114:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.get_fallback_sql`
3738. `django/db/models/fields/tuple_lookups.py:74:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.get_lhs_str`
3739. `django/db/models/fields/tuple_lookups.py:81:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.get_prep_lhs`
3740. `django/db/models/fields/tuple_lookups.py:41:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.get_prep_lookup`
3741. `django/db/models/fields/tuple_lookups.py:86:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.process_lhs`
3742. `django/db/models/fields/tuple_lookups.py:92:5` · method · `django.db.models.fields.tuple_lookups.TupleLookupMixin.process_rhs`
3743. `django/db/models/functions/comparison.py:13:5` · method · `django.db.models.functions.comparison.Cast.__init__`
3744. `django/db/models/functions/comparison.py:111:5` · method · `django.db.models.functions.comparison.Collate.__init__`
3745. `django/db/models/functions/datetime.py:53:5` · method · `django.db.models.functions.datetime.Extract.as_sql`
3746. `django/db/models/functions/datetime.py:85:5` · method · `django.db.models.functions.datetime.Extract.resolve_expression`
3747. `django/db/models/functions/datetime.py:27:5` · method · `django.db.models.functions.datetime.TimezoneMixin.get_tzname`
3748. `django/db/models/functions/datetime.py:259:5` · method · `django.db.models.functions.datetime.TruncBase.as_sql`
3749. `django/db/models/functions/datetime.py:345:5` · method · `django.db.models.functions.datetime.TruncBase.convert_value`
3750. `django/db/models/functions/datetime.py:284:5` · method · `django.db.models.functions.datetime.TruncBase.resolve_expression`
3751. `django/db/models/functions/datetime.py:407:5` · method · `django.db.models.functions.datetime.TruncDate.as_sql`
3752. `django/db/models/functions/datetime.py:419:5` · method · `django.db.models.functions.datetime.TruncTime.as_sql`
3753. `django/db/models/functions/json.py:85:5` · method · `django.db.models.functions.json.JSONObject.join`
3754. `django/db/models/functions/math.py:192:5` · method · `django.db.models.functions.math.Round._resolve_output_field`
3755. `django/db/models/functions/mixins.py:56:5` · method · `django.db.models.functions.mixins.NumericOutputFieldMixin._resolve_output_field`
3756. `django/db/models/functions/text.py:140:5` · method · `django.db.models.functions.text.Concat._paired`
3757. `django/db/models/functions/text.py:112:5` · method · `django.db.models.functions.text.ConcatPair.coalesce`
3758. `django/db/models/functions/text.py:168:5` · method · `django.db.models.functions.text.Left.get_substr`
3759. `django/db/models/functions/text.py:284:5` · method · `django.db.models.functions.text.Right.get_substr`
3760. `django/db/models/functions/window.py:55:5` · method · `django.db.models.functions.window.LagLeadFunction._resolve_output_field`
3761. `django/db/models/functions/window.py:89:5` · method · `django.db.models.functions.window.NthValue._resolve_output_field`
3762. `django/db/models/indexes.py:85:5` · method · `django.db.models.indexes.Index._get_condition_sql`
3763. `django/db/models/indexes.py:153:5` · method · `django.db.models.indexes.Index.clone`
3764. `django/db/models/indexes.py:137:5` · method · `django.db.models.indexes.Index.deconstruct`
3765. `django/db/models/indexes.py:158:5` · method · `django.db.models.indexes.Index.set_name_with_model`
3766. `django/db/models/indexes.py:236:5` · method · `django.db.models.indexes.IndexExpression.resolve_expression`
3767. `django/db/models/indexes.py:221:5` · method · `django.db.models.indexes.IndexExpression.set_wrapper_classes`
3768. `django/db/models/lookups.py:256:5` · method · `django.db.models.lookups.BuiltinLookup.as_sql`
3769. `django/db/models/lookups.py:263:5` · method · `django.db.models.lookups.BuiltinLookup.get_rhs_op`
3770. `django/db/models/lookups.py:232:5` · method · `django.db.models.lookups.BuiltinLookup.process_lhs`
3771. `django/db/models/lookups.py:306:5` · method · `django.db.models.lookups.FieldGetDbPrepValueIterableMixin.get_prep_lookup`
3772. `django/db/models/lookups.py:275:5` · method · `django.db.models.lookups.FieldGetDbPrepValueMixin.get_db_prep_lookup`
3773. `django/db/models/lookups.py:36:5` · method · `django.db.models.lookups.Lookup.__init__`
3774. `django/db/models/lookups.py:55:5` · method · `django.db.models.lookups.Lookup.apply_bilateral_transforms`
3775. `django/db/models/lookups.py:152:5` · method · `django.db.models.lookups.Lookup.as_oracle`
3776. `django/db/models/lookups.py:63:5` · method · `django.db.models.lookups.Lookup.batch_process_rhs`
3777. `django/db/models/lookups.py:146:5` · method · `django.db.models.lookups.Lookup.get_group_by_cols`
3778. `django/db/models/lookups.py:101:5` · method · `django.db.models.lookups.Lookup.get_prep_lhs`
3779. `django/db/models/lookups.py:91:5` · method · `django.db.models.lookups.Lookup.get_prep_lookup`
3780. `django/db/models/lookups.py:80:5` · method · `django.db.models.lookups.Lookup.get_source_expressions`
3781. `django/db/models/lookups.py:109:5` · method · `django.db.models.lookups.Lookup.process_lhs`
3782. `django/db/models/lookups.py:119:5` · method · `django.db.models.lookups.Lookup.process_rhs`
3783. `django/db/models/lookups.py:181:5` · method · `django.db.models.lookups.Lookup.resolve_expression`
3784. `django/db/models/lookups.py:143:5` · method · `django.db.models.lookups.Lookup.rhs_is_direct_value`
3785. `django/db/models/lookups.py:195:5` · method · `django.db.models.lookups.Lookup.select_format`
3786. `django/db/models/lookups.py:85:5` · method · `django.db.models.lookups.Lookup.set_source_expressions`
3787. `django/db/models/lookups.py:221:5` · method · `django.db.models.lookups.Transform.get_bilateral_transforms`
3788. `django/db/models/manager.py:27:5` · method · `django.db.models.manager.BaseManager.__init__`
3789. `django/db/models/manager.py:83:5` · classmethod · `django.db.models.manager.BaseManager._get_queryset_methods`
3790. `django/db/models/manager.py:128:5` · method · `django.db.models.manager.BaseManager._set_creation_counter`
3791. `django/db/models/manager.py:157:5` · method · `django.db.models.manager.BaseManager.all`
3792. `django/db/models/manager.py:120:5` · method · `django.db.models.manager.BaseManager.contribute_to_class`
3793. `django/db/models/manager.py:136:5` · method · `django.db.models.manager.BaseManager.db_manager`
3794. `django/db/models/manager.py:42:5` · method · `django.db.models.manager.BaseManager.deconstruct`
3795. `django/db/models/manager.py:108:5` · classmethod · `django.db.models.manager.BaseManager.from_queryset`
3796. `django/db/models/manager.py:150:5` · method · `django.db.models.manager.BaseManager.get_queryset`
3797. `django/db/models/manager.py:208:5` · method · `django.db.models.manager.EmptyManager.__init__`
3798. `django/db/models/manager.py:212:5` · method · `django.db.models.manager.EmptyManager.get_queryset`
3799. `django/db/models/manager.py:181:5` · method · `django.db.models.manager.ManagerDescriptor.__init__`
3800. `django/db/models/options.py:86:1` · function · `django.db.models.options.make_immutable_fields_list`
3801. `django/db/models/options.py:64:1` · function · `django.db.models.options.normalize_together`
3802. `django/db/models/options.py:108:5` · method · `django.db.models.options.Options.__init__`
3803. `django/db/models/options.py:843:5` · method · `django.db.models.options.Options._expire_cache`
3804. `django/db/models/options.py:244:5` · method · `django.db.models.options.Options._format_names`
3805. `django/db/models/options.py:254:5` · method · `django.db.models.options.Options._get_default_pk_class`
3806. `django/db/models/options.py:799:5` · method · `django.db.models.options.Options._populate_directed_relation_graph`
3807. `django/db/models/options.py:285:5` · method · `django.db.models.options.Options._prepare`
3808. `django/db/models/options.py:333:5` · method · `django.db.models.options.Options.add_field`
3809. `django/db/models/options.py:329:5` · method · `django.db.models.options.Options.add_manager`
3810. `django/db/models/options.py:387:5` · method · `django.db.models.options.Options.can_migrate`
3811. `django/db/models/options.py:178:5` · method · `django.db.models.options.Options.contribute_to_class`
3812. `django/db/models/options.py:725:5` · method · `django.db.models.options.Options.get_ancestor_link`
3813. `django/db/models/options.py:689:5` · method · `django.db.models.options.Options.get_base_chain`
3814. `django/db/models/options.py:662:5` · method · `django.db.models.options.Options.get_field`
3815. `django/db/models/options.py:856:5` · method · `django.db.models.options.Options.get_fields`
3816. `django/db/models/options.py:777:5` · method · `django.db.models.options.Options.get_path_from_parent`
3817. `django/db/models/options.py:745:5` · method · `django.db.models.options.Options.get_path_to_parent`
3818. `django/db/models/options.py:367:5` · method · `django.db.models.options.Options.setup_pk`
3819. `django/db/models/options.py:372:5` · method · `django.db.models.options.Options.setup_proxy`
3820. `django/db/models/query.py:282:5` · method · `django.db.models.query.QuerySet.__init__`
3821. `django/db/models/query.py:693:5` · method · `django.db.models.query.QuerySet._check_bulk_create_options`
3822. `django/db/models/query.py:497:5` · method · `django.db.models.query.QuerySet._iterator`
3823. `django/db/models/query.py:1328:5` · method · `django.db.models.query.QuerySet._prefetch_related_objects`
3824. `django/db/models/query.py:675:5` · method · `django.db.models.query.QuerySet._prepare_for_bulk_create`
3825. `django/db/models/query.py:1216:5` · method · `django.db.models.query.QuerySet._raw_delete`
3826. `django/db/models/query.py:1274:5` · method · `django.db.models.query.QuerySet._update`
3827. `django/db/models/query.py:312:5` · method · `django.db.models.query.QuerySet.as_manager`
3828. `django/db/models/query.py:747:5` · method · `django.db.models.query.QuerySet.bulk_create`
3829. `django/db/models/query.py:869:5` · method · `django.db.models.query.QuerySet.bulk_update`
3830. `django/db/models/query.py:1304:5` · method · `django.db.models.query.QuerySet.contains`
3831. `django/db/models/query.py:595:5` · method · `django.db.models.query.QuerySet.count`
3832. `django/db/models/query.py:1419:5` · method · `django.db.models.query.QuerySet.dates`
3833. `django/db/models/query.py:1439:5` · method · `django.db.models.query.QuerySet.datetimes`
3834. `django/db/models/query.py:1177:5` · method · `django.db.models.query.QuerySet.delete`
3835. `django/db/models/query.py:1293:5` · method · `django.db.models.query.QuerySet.exists`
3836. `django/db/models/query.py:1099:5` · method · `django.db.models.query.QuerySet.first`
3837. `django/db/models/query.py:512:5` · method · `django.db.models.query.QuerySet.iterator`
3838. `django/db/models/query.py:1112:5` · method · `django.db.models.query.QuerySet.last`
3839. `django/db/models/query.py:1472:5` · method · `django.db.models.query.QuerySet.none`
3840. `django/db/models/query_utils.py:407:1` · function · `django.db.models.query_utils.select_related_descend`
3841. `django/db/models/query_utils.py:33:1` · function · `django.db.models.query_utils.subclasses`
3842. `django/db/models/query_utils.py:249:5` · method · `django.db.models.query_utils.DeferredAttribute.__init__`
3843. `django/db/models/query_utils.py:275:5` · method · `django.db.models.query_utils.DeferredAttribute._check_parent_chain`
3844. `django/db/models/query_utils.py:63:5` · method · `django.db.models.query_utils.Q._combine`
3845. `django/db/models/query_utils.py:196:5` · method · `django.db.models.query_utils.Q.deconstruct`
3846. `django/db/models/query_utils.py:145:5` · method · `django.db.models.query_utils.Q.flatten`
3847. `django/db/models/query_utils.py:106:5` · method · `django.db.models.query_utils.Q.replace_expressions`
3848. `django/db/models/query_utils.py:90:5` · method · `django.db.models.query_utils.Q.resolve_expression`
3849. `django/db/models/query_utils.py:356:5` · classmethod · `django.db.models.query_utils.RegisterLookupMixin._clear_cached_class_lookups`
3850. `django/db/models/query_utils.py:305:5` · method · `django.db.models.query_utils.RegisterLookupMixin._get_lookup`
3851. `django/db/models/query_utils.py:382:5` · method · `django.db.models.query_utils.RegisterLookupMixin._unregister_class_lookup`
3852. `django/db/models/query_utils.py:392:5` · method · `django.db.models.query_utils.RegisterLookupMixin._unregister_instance_lookup`
3853. `django/db/models/query_utils.py:315:5` · method · `django.db.models.query_utils.RegisterLookupMixin.get_instance_lookups`
3854. `django/db/models/query_utils.py:324:5` · method · `django.db.models.query_utils.RegisterLookupMixin.get_lookup`
3855. `django/db/models/query_utils.py:334:5` · method · `django.db.models.query_utils.RegisterLookupMixin.get_transform`
3856. `django/db/models/query_utils.py:345:5` · staticmethod · `django.db.models.query_utils.RegisterLookupMixin.merge_dicts`
3857. `django/db/models/query_utils.py:360:5` · method · `django.db.models.query_utils.RegisterLookupMixin.register_class_lookup`
3858. `django/db/models/query_utils.py:369:5` · method · `django.db.models.query_utils.RegisterLookupMixin.register_instance_lookup`
3859. `django/db/models/query_utils.py:294:5` · method · `django.db.models.query_utils.class_or_instance_method.__init__`
3860. `django/db/models/signals.py:26:5` · method · `django.db.models.signals.ModelSignal.connect`
3861. `django/db/models/signals.py:36:5` · method · `django.db.models.signals.ModelSignal.disconnect`
3862. `django/db/models/sql/compiler.py:32:5` · method · `django.db.models.sql.compiler.PositionRef.__init__`
3863. `django/db/models/sql/compiler.py:47:5` · method · `django.db.models.sql.compiler.SQLCompiler.__init__`
3864. `django/db/models/sql/compiler.py:633:5` · method · `django.db.models.sql.compiler.SQLCompiler._get_combinator_part_sql`
3865. `django/db/models/sql/compiler.py:336:5` · method · `django.db.models.sql.compiler.SQLCompiler._order_by_pairs`
3866. `django/db/models/sql/compiler.py:1124:5` · method · `django.db.models.sql.compiler.SQLCompiler._setup_joins`
3867. `django/db/models/sql/compiler.py:755:5` · method · `django.db.models.sql.compiler.SQLCompiler.as_sql`
3868. `django/db/models/sql/compiler.py:198:5` · method · `django.db.models.sql.compiler.SQLCompiler.collapse_group_by`
3869. `django/db/models/sql/compiler.py:572:5` · method · `django.db.models.sql.compiler.SQLCompiler.compile`
3870. `django/db/models/sql/compiler.py:1059:5` · method · `django.db.models.sql.compiler.SQLCompiler.find_ordering_name`
3871. `django/db/models/sql/compiler.py:580:5` · method · `django.db.models.sql.compiler.SQLCompiler.get_combinator_sql`
3872. `django/db/models/sql/compiler.py:982:5` · method · `django.db.models.sql.compiler.SQLCompiler.get_default_columns`
3873. `django/db/models/sql/compiler.py:1033:5` · method · `django.db.models.sql.compiler.SQLCompiler.get_distinct`
3874. `django/db/models/sql/compiler.py:540:5` · method · `django.db.models.sql.compiler.SQLCompiler.get_extra_select`
3875. `django/db/models/sql/compiler.py:95:5` · method · `django.db.models.sql.compiler.SQLCompiler.get_group_by`
3876. `django/db/models/sql/compiler.py:479:5` · method · `django.db.models.sql.compiler.SQLCompiler.get_order_by`
3877. `django/db/models/sql/compiler.py:659:5` · method · `django.db.models.sql.compiler.SQLCompiler.get_qualify_sql`
3878. `django/db/models/sql/compiler.py:230:5` · method · `django.db.models.sql.compiler.SQLCompiler.get_select`
3879. `django/db/models/sql/compiler.py:79:5` · method · `django.db.models.sql.compiler.SQLCompiler.pre_sql_setup`
3880. `django/db/models/sql/compiler.py:550:5` · method · `django.db.models.sql.compiler.SQLCompiler.quote_name_unless_alias`
3881. `django/db/models/sql/compiler.py:71:5` · method · `django.db.models.sql.compiler.SQLCompiler.setup_query`
3882. `django/db/models/sql/datastructures.py:212:5` · method · `django.db.models.sql.datastructures.BaseTable.__init__`
3883. `django/db/models/sql/datastructures.py:216:5` · method · `django.db.models.sql.datastructures.BaseTable.as_sql`
3884. `django/db/models/sql/datastructures.py:223:5` · method · `django.db.models.sql.datastructures.BaseTable.relabeled_clone`
3885. `django/db/models/sql/datastructures.py:49:5` · method · `django.db.models.sql.datastructures.Join.__init__`
3886. `django/db/models/sql/datastructures.py:88:5` · method · `django.db.models.sql.datastructures.Join.as_sql`
3887. `django/db/models/sql/datastructures.py:189:5` · method · `django.db.models.sql.datastructures.Join.demote`
3888. `django/db/models/sql/datastructures.py:194:5` · method · `django.db.models.sql.datastructures.Join.promote`
3889. `django/db/models/sql/datastructures.py:154:5` · method · `django.db.models.sql.datastructures.Join.relabeled_clone`
3890. `django/db/models/sql/datastructures.py:20:5` · method · `django.db.models.sql.datastructures.MultiJoin.__init__`
3891. `django/db/models/sql/query.py:96:1` · function · `django.db.models.sql.query.get_child_with_renamed_prefix`
3892. `django/db/models/sql/query.py:83:1` · function · `django.db.models.sql.query.get_children_from_q`
3893. `django/db/models/sql/query.py:62:1` · function · `django.db.models.sql.query.get_field_names_from_opts`
3894. `django/db/models/sql/query.py:72:1` · function · `django.db.models.sql.query.get_paths_from_expression`
3895. `django/db/models/sql/query.py:132:1` · function · `django.db.models.sql.query.rename_prefix_from_q`
3896. `django/db/models/sql/query.py:295:5` · method · `django.db.models.sql.query.Query.__init__`
3897. `django/db/models/sql/query.py:443:5` · method · `django.db.models.sql.query.Query._get_col`
3898. `django/db/models/sql/query.py:423:5` · method · `django.db.models.sql.query.Query.chain`
3899. `django/db/models/sql/query.py:378:5` · method · `django.db.models.sql.query.Query.clone`
3900. `django/db/models/sql/query.py:651:5` · method · `django.db.models.sql.query.Query.exists`
3901. `django/db/models/sql/query.py:448:5` · method · `django.db.models.sql.query.Query.get_aggregation`
3902. `django/db/models/sql/query.py:360:5` · method · `django.db.models.sql.query.Query.get_compiler`
3903. `django/db/models/sql/query.py:641:5` · method · `django.db.models.sql.query.Query.get_count`
3904. `django/db/models/sql/query.py:369:5` · method · `django.db.models.sql.query.Query.get_meta`
3905. `django/db/models/sql/query.py:438:5` · method · `django.db.models.sql.query.Query.relabeled_clone`
3906. `django/db/models/sql/query.py:347:5` · method · `django.db.models.sql.query.Query.sql_with_params`
3907. `django/db/models/sql/query.py:199:5` · method · `django.db.models.sql.query.RawQuery._execute_query`
3908. `django/db/models/sql/query.py:161:5` · method · `django.db.models.sql.query.RawQuery.chain`
3909. `django/db/models/sql/query.py:164:5` · method · `django.db.models.sql.query.RawQuery.clone`
3910. `django/db/models/sql/query.py:167:5` · method · `django.db.models.sql.query.RawQuery.get_columns`
3911. `django/db/models/sql/subqueries.py:176:5` · method · `django.db.models.sql.subqueries.AggregateQuery.__init__`
3912. `django/db/models/sql/subqueries.py:26:5` · method · `django.db.models.sql.subqueries.DeleteQuery.delete_batch`
3913. `django/db/models/sql/subqueries.py:21:5` · method · `django.db.models.sql.subqueries.DeleteQuery.do_query`
3914. `django/db/models/sql/subqueries.py:123:5` · method · `django.db.models.sql.subqueries.UpdateQuery.add_related_update`
3915. `django/db/models/sql/subqueries.py:108:5` · method · `django.db.models.sql.subqueries.UpdateQuery.add_update_fields`
3916. `django/db/models/sql/subqueries.py:80:5` · method · `django.db.models.sql.subqueries.UpdateQuery.add_update_values`
3917. `django/db/models/sql/subqueries.py:66:5` · method · `django.db.models.sql.subqueries.UpdateQuery.clone`
3918. `django/db/models/sql/subqueries.py:131:5` · method · `django.db.models.sql.subqueries.UpdateQuery.get_related_updates`
3919. `django/db/models/sql/subqueries.py:71:5` · method · `django.db.models.sql.subqueries.UpdateQuery.update_batch`
3920. `django/db/models/sql/where.py:339:5` · method · `django.db.models.sql.where.ExtraWhere.__init__`
3921. `django/db/models/sql/where.py:343:5` · method · `django.db.models.sql.where.ExtraWhere.as_sql`
3922. `django/db/models/sql/where.py:330:5` · method · `django.db.models.sql.where.NothingNode.as_sql`
3923. `django/db/models/sql/where.py:247:5` · classmethod · `django.db.models.sql.where.WhereNode._contains_aggregate`
3924. `django/db/models/sql/where.py:257:5` · classmethod · `django.db.models.sql.where.WhereNode._contains_over_clause`
3925. `django/db/models/sql/where.py:116:5` · method · `django.db.models.sql.where.WhereNode.as_sql`
3926. `django/db/models/sql/where.py:217:5` · method · `django.db.models.sql.where.WhereNode.clone`
3927. `django/db/models/sql/where.py:310:5` · method · `django.db.models.sql.where.WhereNode.get_db_converters`
3928. `django/db/models/sql/where.py:190:5` · method · `django.db.models.sql.where.WhereNode.get_group_by_cols`
3929. `django/db/models/sql/where.py:313:5` · method · `django.db.models.sql.where.WhereNode.get_lookup`
3930. `django/db/models/sql/where.py:240:5` · method · `django.db.models.sql.where.WhereNode.get_refs`
3931. `django/db/models/sql/where.py:316:5` · method · `django.db.models.sql.where.WhereNode.leaves`
3932. `django/db/models/sql/where.py:203:5` · method · `django.db.models.sql.where.WhereNode.relabel_aliases`
3933. `django/db/models/sql/where.py:225:5` · method · `django.db.models.sql.where.WhereNode.relabeled_clone`
3934. `django/db/models/sql/where.py:230:5` · method · `django.db.models.sql.where.WhereNode.replace_expressions`
3935. `django/db/models/sql/where.py:302:5` · method · `django.db.models.sql.where.WhereNode.select_format`
3936. `django/db/models/sql/where.py:199:5` · method · `django.db.models.sql.where.WhereNode.set_source_expressions`
3937. `django/db/models/sql/where.py:40:5` · method · `django.db.models.sql.where.WhereNode.split_having_qualify`
3938. `django/db/models/utils.py:5:1` · function · `django.db.models.utils.make_model_tuple`
3939. `django/db/models/utils.py:28:1` · function · `django.db.models.utils.resolve_callables`
3940. `django/db/models/utils.py:37:1` · function · `django.db.models.utils.unpickle_named_row`
3941. `django/db/transaction.py:326:1` · function · `django.db.transaction._non_atomic_requests`
3942. `django/db/transaction.py:316:1` · function · `django.db.transaction.atomic`
3943. `django/db/transaction.py:73:1` · function · `django.db.transaction.clean_savepoints`
3944. `django/db/transaction.py:38:1` · function · `django.db.transaction.commit`
3945. `django/db/transaction.py:28:1` · function · `django.db.transaction.get_autocommit`
3946. `django/db/transaction.py:18:1` · function · `django.db.transaction.get_connection`
3947. `django/db/transaction.py:80:1` · function · `django.db.transaction.get_rollback`
3948. `django/db/transaction.py:334:1` · function · `django.db.transaction.non_atomic_requests`
3949. `django/db/transaction.py:129:1` · function · `django.db.transaction.on_commit`
3950. `django/db/transaction.py:43:1` · function · `django.db.transaction.rollback`
3951. `django/db/transaction.py:48:1` · function · `django.db.transaction.savepoint`
3952. `django/db/transaction.py:65:1` · function · `django.db.transaction.savepoint_commit`
3953. `django/db/transaction.py:57:1` · function · `django.db.transaction.savepoint_rollback`
3954. `django/db/transaction.py:33:1` · function · `django.db.transaction.set_autocommit`
3955. `django/db/transaction.py:85:1` · function · `django.db.transaction.set_rollback`
3956. `django/db/transaction.py:176:5` · method · `django.db.transaction.Atomic.__init__`
3957. `django/db/utils.py:103:1` · function · `django.db.utils.load_backend`
3958. `django/db/utils.py:147:5` · method · `django.db.utils.ConnectionHandler.configure_settings`
3959. `django/db/utils.py:191:5` · method · `django.db.utils.ConnectionHandler.create_connection`
3960. `django/db/utils.py:198:5` · method · `django.db.utils.ConnectionRouter.__init__`
3961. `django/db/utils.py:217:5` · method · `django.db.utils.ConnectionRouter._router_func`
3962. `django/db/utils.py:267:5` · method · `django.db.utils.ConnectionRouter.allow_migrate_model`
3963. `django/db/utils.py:275:5` · method · `django.db.utils.ConnectionRouter.get_migratable_models`
3964. `django/db/utils.py:59:5` · method · `django.db.utils.DatabaseErrorWrapper.__init__`
3965. `django/dispatch/dispatcher.py:13:1` · function · `django.dispatch.dispatcher._make_id`
3966. `django/dispatch/dispatcher.py:35:5` · method · `django.dispatch.dispatcher.Signal.__init__`
3967. `django/dispatch/dispatcher.py:406:5` · method · `django.dispatch.dispatcher.Signal._clear_dead_receivers`
3968. `django/dispatch/dispatcher.py:416:5` · method · `django.dispatch.dispatcher.Signal._live_receivers`
3969. `django/dispatch/dispatcher.py:263:5` · method · `django.dispatch.dispatcher.Signal._log_robust_failure`
3970. `django/dispatch/dispatcher.py:50:5` · method · `django.dispatch.dispatcher.Signal.connect`
3971. `django/dispatch/dispatcher.py:119:5` · method · `django.dispatch.dispatcher.Signal.disconnect`
3972. `django/dispatch/dispatcher.py:155:5` · method · `django.dispatch.dispatcher.Signal.has_listeners`
3973. `django/forms/boundfield.py:16:5` · method · `django.forms.boundfield.BoundField.__init__`
3974. `django/forms/boundfield.py:148:5` · method · `django.forms.boundfield.BoundField._has_changed`
3975. `django/forms/boundfield.py:85:5` · method · `django.forms.boundfield.BoundField.as_widget`
3976. `django/forms/boundfield.py:266:5` · method · `django.forms.boundfield.BoundField.build_widget_attrs`
3977. `django/forms/boundfield.py:220:5` · method · `django.forms.boundfield.BoundField.css_classes`
3978. `django/forms/boundfield.py:82:5` · method · `django.forms.boundfield.BoundField.get_context`
3979. `django/forms/boundfield.py:165:5` · method · `django.forms.boundfield.BoundField.label_tag`
3980. `django/forms/boundfield.py:208:5` · method · `django.forms.boundfield.BoundField.legend_tag`
3981. `django/forms/boundfield.py:138:5` · method · `django.forms.boundfield.BoundField.value`
3982. `django/forms/boundfield.py:341:5` · method · `django.forms.boundfield.BoundWidget.__init__`
3983. `django/forms/boundfield.py:349:5` · method · `django.forms.boundfield.BoundWidget.tag`
3984. `django/forms/fields.py:477:5` · method · `django.forms.fields.BaseTemporalField.strptime`
3985. `django/forms/fields.py:467:5` · method · `django.forms.fields.BaseTemporalField.to_python`
3986. `django/forms/fields.py:300:5` · method · `django.forms.fields.CharField.widget_attrs`
3987. `django/forms/fields.py:501:5` · method · `django.forms.fields.DateField.strptime`
3988. `django/forms/fields.py:488:5` · method · `django.forms.fields.DateField.to_python`
3989. `django/forms/fields.py:420:5` · method · `django.forms.fields.DecimalField.to_python`
3990. `django/forms/fields.py:437:5` · method · `django.forms.fields.DecimalField.validate`
3991. `django/forms/fields.py:448:5` · method · `django.forms.fields.DecimalField.widget_attrs`
3992. `django/forms/fields.py:270:5` · method · `django.forms.fields.Field._clean_bound_field`
3993. `django/forms/fields.py:202:5` · method · `django.forms.fields.Field.clean`
3994. `django/forms/fields.py:252:5` · method · `django.forms.fields.Field.get_bound_field`
3995. `django/forms/fields.py:233:5` · method · `django.forms.fields.Field.has_changed`
3996. `django/forms/fields.py:188:5` · method · `django.forms.fields.Field.run_validators`
3997. `django/forms/fields.py:184:5` · method · `django.forms.fields.Field.validate`
3998. `django/forms/fields.py:368:5` · method · `django.forms.fields.FloatField.to_python`
3999. `django/forms/fields.py:384:5` · method · `django.forms.fields.FloatField.validate`
4000. `django/forms/fields.py:391:5` · method · `django.forms.fields.FloatField.widget_attrs`
4001. `django/forms/fields.py:334:5` · method · `django.forms.fields.IntegerField.to_python`
4002. `django/forms/fields.py:351:5` · method · `django.forms.fields.IntegerField.widget_attrs`
4003. `django/forms/fields.py:510:5` · method · `django.forms.fields.TimeField.to_python`
4004. `django/forms/forms.py:170:5` · method · `django.forms.forms.BaseForm._bound_items`
4005. `django/forms/forms.py:341:5` · method · `django.forms.forms.BaseForm._clean_fields`
4006. `django/forms/forms.py:352:5` · method · `django.forms.forms.BaseForm._clean_form`
4007. `django/forms/forms.py:361:5` · method · `django.forms.forms.BaseForm._post_clean`
4008. `django/forms/forms.py:221:5` · method · `django.forms.forms.BaseForm._widget_data_value`
4009. `django/forms/forms.py:264:5` · method · `django.forms.forms.BaseForm.add_error`
4010. `django/forms/forms.py:217:5` · method · `django.forms.forms.BaseForm.add_initial_prefix`
4011. `django/forms/forms.py:324:5` · method · `django.forms.forms.BaseForm.full_clean`
4012. `django/forms/forms.py:231:5` · method · `django.forms.forms.BaseForm.get_context`
4013. `django/forms/forms.py:414:5` · method · `django.forms.forms.BaseForm.get_initial_for_field`
4014. `django/forms/forms.py:318:5` · method · `django.forms.forms.BaseForm.has_error`
4015. `django/forms/forms.py:400:5` · method · `django.forms.forms.BaseForm.hidden_fields`
4016. `django/forms/forms.py:393:5` · method · `django.forms.forms.BaseForm.is_multipart`
4017. `django/forms/forms.py:253:5` · method · `django.forms.forms.BaseForm.non_field_errors`
4018. `django/forms/forms.py:136:5` · method · `django.forms.forms.BaseForm.order_fields`
4019. `django/forms/forms.py:407:5` · method · `django.forms.forms.BaseForm.visible_fields`
4020. `django/forms/formsets.py:581:1` · function · `django.forms.formsets.all_valid`
4021. `django/forms/formsets.py:375:5` · method · `django.forms.formsets.BaseFormSet._should_delete_form`
4022. `django/forms/formsets.py:477:5` · method · `django.forms.formsets.BaseFormSet.add_fields`
4023. `django/forms/formsets.py:464:5` · method · `django.forms.formsets.BaseFormSet.clean`
4024. `django/forms/formsets.py:396:5` · method · `django.forms.formsets.BaseFormSet.full_clean`
4025. `django/forms/formsets.py:530:5` · method · `django.forms.formsets.BaseFormSet.get_context`
4026. `django/forms/formsets.py:210:5` · method · `django.forms.formsets.BaseFormSet.get_form_kwargs`
4027. `django/forms/formsets.py:473:5` · method · `django.forms.formsets.BaseFormSet.has_changed`
4028. `django/forms/formsets.py:192:5` · method · `django.forms.formsets.BaseFormSet.initial_form_count`
4029. `django/forms/formsets.py:507:5` · method · `django.forms.formsets.BaseFormSet.is_multipart`
4030. `django/forms/formsets.py:379:5` · method · `django.forms.formsets.BaseFormSet.is_valid`
4031. `django/forms/formsets.py:352:5` · method · `django.forms.formsets.BaseFormSet.non_form_errors`
4032. `django/forms/formsets.py:369:5` · method · `django.forms.formsets.BaseFormSet.total_error_count`
4033. `django/forms/formsets.py:171:5` · method · `django.forms.formsets.BaseFormSet.total_form_count`
4034. `django/forms/formsets.py:43:5` · method · `django.forms.formsets.ManagementForm.clean`
4035. `django/forms/models.py:123:1` · function · `django.forms.models.apply_limit_choices_to_to_formfield`
4036. `django/forms/models.py:50:1` · function · `django.forms.models.construct_instance`
4037. `django/forms/models.py:98:1` · function · `django.forms.models.model_to_dict`
4038. `django/forms/models.py:392:5` · method · `django.forms.models.BaseModelForm._get_validation_exclusions`
4039. `django/forms/models.py:474:5` · method · `django.forms.models.BaseModelForm._post_clean`
4040. `django/forms/models.py:517:5` · method · `django.forms.models.BaseModelForm._save_m2m`
4041. `django/forms/models.py:441:5` · method · `django.forms.models.BaseModelForm._update_errors`
4042. `django/forms/models.py:538:5` · method · `django.forms.models.BaseModelForm.save`
4043. `django/forms/models.py:506:5` · method · `django.forms.models.BaseModelForm.validate_unique`
4044. `django/forms/models.py:700:5` · method · `django.forms.models.BaseModelFormSet._existing_object`
4045. `django/forms/models.py:705:5` · method · `django.forms.models.BaseModelFormSet._get_to_python`
4046. `django/forms/models.py:800:5` · method · `django.forms.models.BaseModelFormSet.clean`
4047. `django/forms/models.py:775:5` · method · `django.forms.models.BaseModelFormSet.delete_existing`
4048. `django/forms/models.py:748:5` · method · `django.forms.models.BaseModelFormSet.get_queryset`
4049. `django/forms/models.py:694:5` · method · `django.forms.models.BaseModelFormSet.initial_form_count`
4050. `django/forms/models.py:780:5` · method · `django.forms.models.BaseModelFormSet.save`
4051. `django/forms/models.py:771:5` · method · `django.forms.models.BaseModelFormSet.save_existing`
4052. `django/forms/models.py:767:5` · method · `django.forms.models.BaseModelFormSet.save_new`
4053. `django/forms/models.py:803:5` · method · `django.forms.models.BaseModelFormSet.validate_unique`
4054. `django/forms/models.py:259:5` · method · `django.forms.models.ModelFormOptions.__init__`
4055. `django/forms/renderers.py:26:5` · method · `django.forms.renderers.BaseRenderer.get_template`
4056. `django/forms/renderers.py:29:5` · method · `django.forms.renderers.BaseRenderer.render`
4057. `django/forms/renderers.py:35:5` · method · `django.forms.renderers.EngineMixin.get_template`
4058. `django/forms/renderers.py:113:5` · method · `django.forms.renderers.TemplatesSetting.get_template`
4059. `django/forms/utils.py:20:1` · function · `django.forms.utils.flatatt`
4060. `django/forms/utils.py:13:1` · function · `django.forms.utils.pretty_name`
4061. `django/forms/utils.py:128:5` · method · `django.forms.utils.ErrorDict.as_data`
4062. `django/forms/utils.py:134:5` · method · `django.forms.utils.ErrorDict.get_context`
4063. `django/forms/utils.py:131:5` · method · `django.forms.utils.ErrorDict.get_json_data`
4064. `django/forms/utils.py:150:5` · method · `django.forms.utils.ErrorList.__init__`
4065. `django/forms/utils.py:160:5` · method · `django.forms.utils.ErrorList.as_data`
4066. `django/forms/utils.py:163:5` · method · `django.forms.utils.ErrorList.copy`
4067. `django/forms/utils.py:103:5` · method · `django.forms.utils.RenderableErrorMixin.as_json`
4068. `django/forms/utils.py:106:5` · method · `django.forms.utils.RenderableErrorMixin.as_text`
4069. `django/forms/utils.py:109:5` · method · `django.forms.utils.RenderableErrorMixin.as_ul`
4070. `django/forms/utils.py:62:5` · method · `django.forms.utils.RenderableFieldMixin.as_field_group`
4071. `django/forms/utils.py:65:5` · method · `django.forms.utils.RenderableFieldMixin.as_hidden`
4072. `django/forms/utils.py:70:5` · method · `django.forms.utils.RenderableFieldMixin.as_widget`
4073. `django/forms/utils.py:97:5` · method · `django.forms.utils.RenderableFormMixin.as_div`
4074. `django/forms/utils.py:85:5` · method · `django.forms.utils.RenderableFormMixin.as_p`
4075. `django/forms/utils.py:89:5` · method · `django.forms.utils.RenderableFormMixin.as_table`
4076. `django/forms/utils.py:93:5` · method · `django.forms.utils.RenderableFormMixin.as_ul`
4077. `django/forms/utils.py:46:5` · method · `django.forms.utils.RenderableMixin.get_context`
4078. `django/forms/utils.py:51:5` · method · `django.forms.utils.RenderableMixin.render`
4079. `django/forms/widgets.py:240:1` · function · `django.forms.widgets.media_property`
4080. `django/forms/widgets.py:375:5` · method · `django.forms.widgets.Input.__init__`
4081. `django/forms/widgets.py:381:5` · method · `django.forms.widgets.Input.get_context`
4082. `django/forms/widgets.py:114:5` · method · `django.forms.widgets.Media.__init__`
4083. `django/forms/widgets.py:183:5` · method · `django.forms.widgets.Media.absolute_path`
4084. `django/forms/widgets.py:144:5` · method · `django.forms.widgets.Media.render`
4085. `django/forms/widgets.py:163:5` · method · `django.forms.widgets.Media.render_css`
4086. `django/forms/widgets.py:153:5` · method · `django.forms.widgets.Media.render_js`
4087. `django/forms/widgets.py:449:5` · method · `django.forms.widgets.MultipleHiddenInput.get_context`
4088. `django/forms/widgets.py:468:5` · method · `django.forms.widgets.MultipleHiddenInput.value_from_datadict`
4089. `django/forms/widgets.py:426:5` · method · `django.forms.widgets.PasswordInput.__init__`
4090. `django/forms/widgets.py:430:5` · method · `django.forms.widgets.PasswordInput.get_context`
4091. `django/forms/widgets.py:288:5` · method · `django.forms.widgets.Widget.__init__`
4092. `django/forms/widgets.py:332:5` · method · `django.forms.widgets.Widget._render`
4093. `django/forms/widgets.py:337:5` · method · `django.forms.widgets.Widget.build_attrs`
4094. `django/forms/widgets.py:305:5` · method · `django.forms.widgets.Widget.format_value`
4095. `django/forms/widgets.py:315:5` · method · `django.forms.widgets.Widget.get_context`
4096. `django/forms/widgets.py:327:5` · method · `django.forms.widgets.Widget.render`
4097. `django/forms/widgets.py:301:5` · method · `django.forms.widgets.Widget.subwidgets`
4098. `django/forms/widgets.py:341:5` · method · `django.forms.widgets.Widget.value_from_datadict`
4099. `django/http/cookie.py:7:1` · function · `django.http.cookie.parse_cookie`
4100. `django/http/multipartparser.py:677:1` · function · `django.http.multipartparser.exhaust`
4101. `django/http/multipartparser.py:686:1` · function · `django.http.multipartparser.parse_boundary_stream`
4102. `django/http/multipartparser.py:593:5` · method · `django.http.multipartparser.BoundaryIter.__init__`
4103. `django/http/multipartparser.py:652:5` · method · `django.http.multipartparser.BoundaryIter._find_boundary`
4104. `django/http/multipartparser.py:567:5` · method · `django.http.multipartparser.InterBoundaryIter.__init__`
4105. `django/http/multipartparser.py:428:5` · method · `django.http.multipartparser.LazyStream.__init__`
4106. `django/http/multipartparser.py:513:5` · method · `django.http.multipartparser.LazyStream._update_unget_history`
4107. `django/http/multipartparser.py:446:5` · method · `django.http.multipartparser.LazyStream.read`
4108. `django/http/multipartparser.py:500:5` · method · `django.http.multipartparser.LazyStream.unget`
4109. `django/http/multipartparser.py:58:5` · method · `django.http.multipartparser.MultiPartParser.__init__`
4110. `django/http/multipartparser.py:409:5` · method · `django.http.multipartparser.MultiPartParser._close_files`
4111. `django/http/multipartparser.py:133:5` · method · `django.http.multipartparser.MultiPartParser._parse`
4112. `django/http/multipartparser.py:370:5` · method · `django.http.multipartparser.MultiPartParser.handle_file_complete`
4113. `django/http/multipartparser.py:117:5` · method · `django.http.multipartparser.MultiPartParser.parse`
4114. `django/http/multipartparser.py:384:5` · method · `django.http.multipartparser.MultiPartParser.sanitize_file_name`
4115. `django/http/multipartparser.py:749:5` · method · `django.http.multipartparser.Parser.__init__`
4116. `django/http/request.py:514:5` · method · `django.http.request.HttpHeaders.__init__`
4117. `django/http/request.py:61:5` · method · `django.http.request.HttpRequest.__init__`
4118. `django/http/request.py:419:5` · method · `django.http.request.HttpRequest._check_data_too_big`
4119. `django/http/request.py:219:5` · method · `django.http.request.HttpRequest._get_full_path`
4120. `django/http/request.py:165:5` · method · `django.http.request.HttpRequest._get_raw_host`
4121. `django/http/request.py:342:5` · method · `django.http.request.HttpRequest._initialize_handlers`
4122. `django/http/request.py:431:5` · method · `django.http.request.HttpRequest._load_post_and_files`
4123. `django/http/request.py:427:5` · method · `django.http.request.HttpRequest._mark_post_parse_error`
4124. `django/http/request.py:152:5` · method · `django.http.request.HttpRequest._set_content_type_params`
4125. `django/http/request.py:117:5` · method · `django.http.request.HttpRequest.accepted_type`
4126. `django/http/request.py:148:5` · method · `django.http.request.HttpRequest.accepts`
4127. `django/http/request.py:256:5` · method · `django.http.request.HttpRequest.build_absolute_uri`
4128. `django/http/request.py:475:5` · method · `django.http.request.HttpRequest.close`
4129. `django/http/request.py:213:5` · method · `django.http.request.HttpRequest.get_full_path`
4130. `django/http/request.py:216:5` · method · `django.http.request.HttpRequest.get_full_path_info`
4131. `django/http/request.py:183:5` · method · `django.http.request.HttpRequest.get_host`
4132. `django/http/request.py:205:5` · method · `django.http.request.HttpRequest.get_port`
4133. `django/http/request.py:131:5` · method · `django.http.request.HttpRequest.get_preferred_type`
4134. `django/http/request.py:364:5` · method · `django.http.request.HttpRequest.parse_file_upload`
4135. `django/http/request.py:505:5` · method · `django.http.request.HttpRequest.readlines`
4136. `django/http/response.py:392:5` · method · `django.http.response.HttpResponse.serialize`
4137. `django/http/response.py:427:5` · method · `django.http.response.HttpResponse.write`
4138. `django/http/response.py:439:5` · method · `django.http.response.HttpResponse.writelines`
4139. `django/http/response.py:117:5` · method · `django.http.response.HttpResponseBase.__init__`
4140. `django/http/response.py:333:5` · method · `django.http.response.HttpResponseBase.close`
4141. `django/http/response.py:292:5` · method · `django.http.response.HttpResponseBase.delete_cookie`
4142. `django/http/response.py:347:5` · method · `django.http.response.HttpResponseBase.flush`
4143. `django/http/response.py:215:5` · method · `django.http.response.HttpResponseBase.get`
4144. `django/http/response.py:212:5` · method · `django.http.response.HttpResponseBase.items`
4145. `django/http/response.py:312:5` · method · `django.http.response.HttpResponseBase.make_bytes`
4146. `django/http/response.py:178:5` · method · `django.http.response.HttpResponseBase.serialize_headers`
4147. `django/http/response.py:218:5` · method · `django.http.response.HttpResponseBase.set_cookie`
4148. `django/http/response.py:282:5` · method · `django.http.response.HttpResponseBase.setdefault`
4149. `django/http/response.py:350:5` · method · `django.http.response.HttpResponseBase.tell`
4150. `django/http/response.py:344:5` · method · `django.http.response.HttpResponseBase.write`
4151. `django/http/response.py:367:5` · method · `django.http.response.HttpResponseBase.writelines`
4152. `django/http/response.py:38:5` · method · `django.http.response.ResponseHeaders.__init__`
4153. `django/http/response.py:48:5` · method · `django.http.response.ResponseHeaders._convert_to_charset`
4154. `django/http/response.py:95:5` · method · `django.http.response.ResponseHeaders.pop`
4155. `django/http/response.py:98:5` · method · `django.http.response.ResponseHeaders.setdefault`
4156. `django/middleware/cache.py:164:5` · method · `django.middleware.cache.FetchFromCacheMiddleware.__init__`
4157. `django/middleware/cache.py:173:5` · method · `django.middleware.cache.FetchFromCacheMiddleware.process_request`
4158. `django/middleware/cache.py:74:5` · method · `django.middleware.cache.UpdateCacheMiddleware.__init__`
4159. `django/middleware/cache.py:85:5` · method · `django.middleware.cache.UpdateCacheMiddleware._should_update_cache`
4160. `django/middleware/cache.py:88:5` · method · `django.middleware.cache.UpdateCacheMiddleware.process_response`
4161. `django/middleware/clickjacking.py:40:5` · method · `django.middleware.clickjacking.XFrameOptionsMiddleware.get_xframe_options_value`
4162. `django/middleware/clickjacking.py:25:5` · method · `django.middleware.clickjacking.XFrameOptionsMiddleware.process_response`
4163. `django/middleware/common.py:153:5` · method · `django.middleware.common.BrokenLinkEmailsMiddleware.is_ignorable_request`
4164. `django/middleware/common.py:145:5` · method · `django.middleware.common.BrokenLinkEmailsMiddleware.is_internal_request`
4165. `django/middleware/common.py:119:5` · method · `django.middleware.common.BrokenLinkEmailsMiddleware.process_response`
4166. `django/middleware/common.py:76:5` · method · `django.middleware.common.CommonMiddleware.get_full_path_with_slash`
4167. `django/middleware/common.py:34:5` · method · `django.middleware.common.CommonMiddleware.process_request`
4168. `django/middleware/common.py:100:5` · method · `django.middleware.common.CommonMiddleware.process_response`
4169. `django/middleware/common.py:62:5` · method · `django.middleware.common.CommonMiddleware.should_redirect_with_slash`
4170. `django/middleware/csrf.py:84:1` · function · `django.middleware.csrf._add_new_csrf_cookie`
4171. `django/middleware/csrf.py:130:1` · function · `django.middleware.csrf._check_token_format`
4172. `django/middleware/csrf.py:143:1` · function · `django.middleware.csrf._does_token_match`
4173. `django/middleware/csrf.py:50:1` · function · `django.middleware.csrf._get_failure_view`
4174. `django/middleware/csrf.py:55:1` · function · `django.middleware.csrf._get_new_csrf_string`
4175. `django/middleware/csrf.py:59:1` · function · `django.middleware.csrf._mask_cipher_secret`
4176. `django/middleware/csrf.py:71:1` · function · `django.middleware.csrf._unmask_cipher_token`
4177. `django/middleware/csrf.py:96:1` · function · `django.middleware.csrf.get_token`
4178. `django/middleware/csrf.py:117:1` · function · `django.middleware.csrf.rotate_token`
4179. `django/middleware/csrf.py:202:5` · method · `django.middleware.csrf.CsrfViewMiddleware._accept`
4180. `django/middleware/csrf.py:342:5` · method · `django.middleware.csrf.CsrfViewMiddleware._bad_token_message`
4181. `django/middleware/csrf.py:297:5` · method · `django.middleware.csrf.CsrfViewMiddleware._check_referer`
4182. `django/middleware/csrf.py:349:5` · method · `django.middleware.csrf.CsrfViewMiddleware._check_token`
4183. `django/middleware/csrf.py:221:5` · method · `django.middleware.csrf.CsrfViewMiddleware._get_secret`
4184. `django/middleware/csrf.py:271:5` · method · `django.middleware.csrf.CsrfViewMiddleware._origin_verified`
4185. `django/middleware/csrf.py:209:5` · method · `django.middleware.csrf.CsrfViewMiddleware._reject`
4186. `django/middleware/csrf.py:253:5` · method · `django.middleware.csrf.CsrfViewMiddleware._set_csrf_cookie`
4187. `django/middleware/csrf.py:401:5` · method · `django.middleware.csrf.CsrfViewMiddleware.process_request`
4188. `django/middleware/csrf.py:126:5` · method · `django.middleware.csrf.InvalidTokenFormat.__init__`
4189. `django/middleware/csrf.py:161:5` · method · `django.middleware.csrf.RejectRequest.__init__`
4190. `django/middleware/gzip.py:18:5` · method · `django.middleware.gzip.GZipMiddleware.process_response`
4191. `django/middleware/http.py:37:5` · method · `django.middleware.http.ConditionalGetMiddleware.needs_etag`
4192. `django/middleware/http.py:13:5` · method · `django.middleware.http.ConditionalGetMiddleware.process_response`
4193. `django/middleware/locale.py:19:5` · method · `django.middleware.locale.LocaleMiddleware.process_request`
4194. `django/middleware/locale.py:38:5` · method · `django.middleware.locale.LocaleMiddleware.process_response`
4195. `django/middleware/security.py:9:5` · method · `django.middleware.security.SecurityMiddleware.__init__`
4196. `django/middleware/security.py:21:5` · method · `django.middleware.security.SecurityMiddleware.process_request`
4197. `django/middleware/security.py:33:5` · method · `django.middleware.security.SecurityMiddleware.process_response`
4198. `django/shortcuts.py:56:1` · function · `django.shortcuts._get_queryset`
4199. `django/shortcuts.py:18:1` · function · `django.shortcuts.render`
4200. `django/template/autoreload.py:10:1` · function · `django.template.autoreload.get_template_directories`
4201. `django/template/autoreload.py:33:1` · function · `django.template.autoreload.reset_loaders`
4202. `django/template/backends/base.py:11:5` · method · `django.template.backends.base.BaseEngine.__init__`
4203. `django/template/backends/base.py:36:5` · method · `django.template.backends.base.BaseEngine.from_string`
4204. `django/template/backends/base.py:46:5` · method · `django.template.backends.base.BaseEngine.get_template`
4205. `django/template/backends/base.py:70:5` · method · `django.template.backends.base.BaseEngine.iter_template_filenames`
4206. `django/template/backends/django.py:112:1` · function · `django.template.backends.django.copy_exception`
4207. `django/template/backends/django.py:155:1` · function · `django.template.backends.django.get_installed_libraries`
4208. `django/template/backends/django.py:167:1` · function · `django.template.backends.django.get_package_libraries`
4209. `django/template/backends/django.py:133:1` · function · `django.template.backends.django.get_template_tag_modules`
4210. `django/template/backends/django.py:125:1` · function · `django.template.backends.django.reraise`
4211. `django/template/backends/django.py:19:5` · method · `django.template.backends.django.DjangoTemplates.__init__`
4212. `django/template/backends/django.py:49:5` · method · `django.template.backends.django.DjangoTemplates._check_for_template_tags_with_the_same_name`
4213. `django/template/backends/django.py:36:5` · method · `django.template.backends.django.DjangoTemplates._check_string_if_invalid_is_string`
4214. `django/template/backends/django.py:74:5` · method · `django.template.backends.django.DjangoTemplates.from_string`
4215. `django/template/backends/django.py:77:5` · method · `django.template.backends.django.DjangoTemplates.get_template`
4216. `django/template/backends/django.py:83:5` · method · `django.template.backends.django.DjangoTemplates.get_templatetag_libraries`
4217. `django/template/backends/django.py:94:5` · method · `django.template.backends.django.Template.__init__`
4218. `django/template/backends/django.py:102:5` · method · `django.template.backends.django.Template.render`
4219. `django/template/backends/dummy.py:43:5` · method · `django.template.backends.dummy.Template.render`
4220. `django/template/backends/dummy.py:14:5` · method · `django.template.backends.dummy.TemplateStrings.__init__`
4221. `django/template/backends/dummy.py:21:5` · method · `django.template.backends.dummy.TemplateStrings.from_string`
4222. `django/template/backends/dummy.py:24:5` · method · `django.template.backends.dummy.TemplateStrings.get_template`
4223. `django/template/backends/jinja2.py:92:1` · function · `django.template.backends.jinja2.get_exception_info`
4224. `django/template/backends/jinja2.py:17:5` · method · `django.template.backends.jinja2.Jinja2.__init__`
4225. `django/template/backends/jinja2.py:37:5` · method · `django.template.backends.jinja2.Jinja2.from_string`
4226. `django/template/backends/jinja2.py:40:5` · method · `django.template.backends.jinja2.Jinja2.get_template`
4227. `django/template/backends/jinja2.py:87:5` · method · `django.template.backends.jinja2.Origin.__init__`
4228. `django/template/backends/jinja2.py:56:5` · method · `django.template.backends.jinja2.Template.__init__`
4229. `django/template/backends/jinja2.py:64:5` · method · `django.template.backends.jinja2.Template.render`
4230. `django/template/backends/utils.py:7:1` · function · `django.template.backends.utils.csrf_input`
4231. `django/template/base.py:284:1` · function · `django.template.base.linebreak_iter`
4232. `django/template/base.py:413:5` · method · `django.template.base.DebugLexer._tag_re_split`
4233. `django/template/base.py:403:5` · method · `django.template.base.DebugLexer._tag_re_split_positions`
4234. `django/template/base.py:417:5` · method · `django.template.base.DebugLexer.tokenize`
4235. `django/template/base.py:342:5` · method · `django.template.base.Lexer.__init__`
4236. `django/template/base.py:367:5` · method · `django.template.base.Lexer.create_token`
4237. `django/template/base.py:353:5` · method · `django.template.base.Lexer.tokenize`
4238. `django/template/base.py:112:5` · method · `django.template.base.Origin.__init__`
4239. `django/template/base.py:437:5` · method · `django.template.base.Parser.__init__`
4240. `django/template/base.py:553:5` · method · `django.template.base.Parser.error`
4241. `django/template/base.py:534:5` · method · `django.template.base.Parser.extend_nodelist`
4242. `django/template/base.py:464:5` · method · `django.template.base.Parser.parse`
4243. `django/template/base.py:527:5` · method · `django.template.base.Parser.skip_past`
4244. `django/template/base.py:140:5` · method · `django.template.base.Template.__init__`
4245. `django/template/base.py:163:5` · method · `django.template.base.Template._render`
4246. `django/template/base.py:176:5` · method · `django.template.base.Template.compile_nodelist`
4247. `django/template/base.py:205:5` · method · `django.template.base.Template.get_exception_info`
4248. `django/template/base.py:166:5` · method · `django.template.base.Template.render`
4249. `django/template/base.py:294:5` · method · `django.template.base.Token.__init__`
4250. `django/template/base.py:325:5` · method · `django.template.base.Token.split_contents`
4251. `django/template/context.py:29:5` · method · `django.template.context.BaseContext.__init__`
4252. `django/template/context.py:32:5` · method · `django.template.context.BaseContext._reset_dicts`
4253. `django/template/context.py:119:5` · method · `django.template.context.BaseContext.flatten`
4254. `django/template/context.py:97:5` · method · `django.template.context.BaseContext.get`
4255. `django/template/context.py:110:5` · method · `django.template.context.BaseContext.new`
4256. `django/template/context.py:62:5` · method · `django.template.context.BaseContext.pop`
4257. `django/template/context.py:71:5` · method · `django.template.context.BaseContext.set_upward`
4258. `django/template/context.py:103:5` · method · `django.template.context.BaseContext.setdefault`
4259. `django/template/context.py:141:5` · method · `django.template.context.Context.__init__`
4260. `django/template/context.py:167:5` · method · `django.template.context.Context.update`
4261. `django/template/context.py:200:5` · method · `django.template.context.RenderContext.get`
4262. `django/template/context.py:228:5` · method · `django.template.context.RequestContext.__init__`
4263. `django/template/context.py:277:5` · method · `django.template.context.RequestContext.new`
4264. `django/template/context_processors.py:17:1` · function · `django.template.context_processors.csrf`
4265. `django/template/context_processors.py:36:1` · function · `django.template.context_processors.debug`
4266. `django/template/context_processors.py:58:1` · function · `django.template.context_processors.i18n`
4267. `django/template/context_processors.py:81:1` · function · `django.template.context_processors.media`
4268. `django/template/context_processors.py:88:1` · function · `django.template.context_processors.request`
4269. `django/template/context_processors.py:74:1` · function · `django.template.context_processors.static`
4270. `django/template/context_processors.py:68:1` · function · `django.template.context_processors.tz`
4271. `django/template/defaultfilters.py:535:1` · function · `django.template.defaultfilters._property_resolver`
4272. `django/template/defaultfilters.py:38:1` · function · `django.template.defaultfilters.stringfilter`
4273. `django/template/defaulttags.py:48:5` · method · `django.template.defaulttags.AutoEscapeControlNode.__init__`
4274. `django/template/defaulttags.py:52:5` · method · `django.template.defaulttags.AutoEscapeControlNode.render`
4275. `django/template/defaulttags.py:73:5` · method · `django.template.defaulttags.CsrfTokenNode.render`
4276. `django/template/defaulttags.py:96:5` · method · `django.template.defaulttags.CycleNode.__init__`
4277. `django/template/defaulttags.py:101:5` · method · `django.template.defaulttags.CycleNode.render`
4278. `django/template/defaulttags.py:113:5` · method · `django.template.defaulttags.CycleNode.reset`
4279. `django/template/defaulttags.py:121:5` · method · `django.template.defaulttags.DebugNode.render`
4280. `django/template/defaulttags.py:134:5` · method · `django.template.defaulttags.FilterNode.__init__`
4281. `django/template/defaulttags.py:138:5` · method · `django.template.defaulttags.FilterNode.render`
4282. `django/template/defaulttags.py:146:5` · method · `django.template.defaulttags.FirstOfNode.__init__`
4283. `django/template/defaulttags.py:150:5` · method · `django.template.defaulttags.FirstOfNode.render`
4284. `django/template/defaulttags.py:166:5` · method · `django.template.defaulttags.ForNode.__init__`
4285. `django/template/defaulttags.py:188:5` · method · `django.template.defaulttags.ForNode.render`
4286. `django/template/defaulttags.py:286:5` · method · `django.template.defaulttags.IfChangedNode._get_context_stack_frame`
4287. `django/template/defaulttags.py:261:5` · method · `django.template.defaulttags.IfChangedNode.render`
4288. `django/template/defaulttags.py:302:5` · method · `django.template.defaulttags.IfNode.__init__`
4289. `django/template/defaulttags.py:316:5` · method · `django.template.defaulttags.IfNode.render`
4290. `django/template/defaulttags.py:333:5` · method · `django.template.defaulttags.LoremNode.__init__`
4291. `django/template/defaulttags.py:338:5` · method · `django.template.defaulttags.LoremNode.render`
4292. `django/template/defaulttags.py:356:5` · method · `django.template.defaulttags.RegroupNode.__init__`
4293. `django/template/engine.py:20:5` · method · `django.template.engine.Engine.__init__`
4294. `django/template/engine.py:155:5` · method · `django.template.engine.Engine.find_template`
4295. `django/template/engine.py:141:5` · method · `django.template.engine.Engine.find_template_loader`
4296. `django/template/engine.py:165:5` · method · `django.template.engine.Engine.from_string`
4297. `django/template/engine.py:172:5` · method · `django.template.engine.Engine.get_template`
4298. `django/template/engine.py:120:5` · method · `django.template.engine.Engine.get_template_builtins`
4299. `django/template/engine.py:123:5` · method · `django.template.engine.Engine.get_template_libraries`
4300. `django/template/engine.py:133:5` · method · `django.template.engine.Engine.get_template_loaders`
4301. `django/template/engine.py:183:5` · method · `django.template.engine.Engine.render_to_string`
4302. `django/template/engine.py:199:5` · method · `django.template.engine.Engine.select_template`
4303. `django/template/exceptions.py:28:5` · method · `django.template.exceptions.TemplateDoesNotExist.__init__`
4304. `django/template/library.py:475:1` · function · `django.template.library.import_library`
4305. `django/template/library.py:387:1` · function · `django.template.library.parse_bits`
4306. `django/template/library.py:351:5` · method · `django.template.library.InclusionNode.__init__`
4307. `django/template/library.py:355:5` · method · `django.template.library.InclusionNode.render`
4308. `django/template/library.py:25:5` · method · `django.template.library.Library.__init__`
4309. `django/template/library.py:242:5` · method · `django.template.library.Library.inclusion_tag`
4310. `django/template/library.py:158:5` · method · `django.template.library.Library.simple_block_tag`
4311. `django/template/library.py:103:5` · method · `django.template.library.Library.simple_tag`
4312. `django/template/library.py:29:5` · method · `django.template.library.Library.tag`
4313. `django/template/library.py:53:5` · method · `django.template.library.Library.tag_function`
4314. `django/template/library.py:338:5` · method · `django.template.library.SimpleBlockNode.get_resolved_arguments`
4315. `django/template/library.py:318:5` · method · `django.template.library.SimpleNode.__init__`
4316. `django/template/library.py:322:5` · method · `django.template.library.SimpleNode.render`
4317. `django/template/library.py:301:5` · method · `django.template.library.TagHelperNode.__init__`
4318. `django/template/library.py:307:5` · method · `django.template.library.TagHelperNode.get_resolved_arguments`
4319. `django/template/loader.py:65:1` · function · `django.template.loader._engine_list`
4320. `django/template/loader.py:5:1` · function · `django.template.loader.get_template`
4321. `django/template/loader.py:52:1` · function · `django.template.loader.render_to_string`
4322. `django/template/loader.py:22:1` · function · `django.template.loader.select_template`
4323. `django/template/loader_tags.py:245:1` · function · `django.template.loader_tags.construct_relative_path`
4324. `django/template/loader_tags.py:15:5` · method · `django.template.loader_tags.BlockContext.__init__`
4325. `django/template/loader_tags.py:22:5` · method · `django.template.loader_tags.BlockContext.add_blocks`
4326. `django/template/loader_tags.py:35:5` · method · `django.template.loader_tags.BlockContext.get_block`
4327. `django/template/loader_tags.py:26:5` · method · `django.template.loader_tags.BlockContext.pop`
4328. `django/template/loader_tags.py:32:5` · method · `django.template.loader_tags.BlockContext.push`
4329. `django/template/loader_tags.py:43:5` · method · `django.template.loader_tags.BlockNode.__init__`
4330. `django/template/loader_tags.py:51:5` · method · `django.template.loader_tags.BlockNode.render`
4331. `django/template/loader_tags.py:70:5` · method · `django.template.loader_tags.BlockNode.super`
4332. `django/template/loader_tags.py:89:5` · method · `django.template.loader_tags.ExtendsNode.__init__`
4333. `django/template/loader_tags.py:98:5` · method · `django.template.loader_tags.ExtendsNode.find_template`
4334. `django/template/loader_tags.py:116:5` · method · `django.template.loader_tags.ExtendsNode.get_parent`
4335. `django/template/loader_tags.py:133:5` · method · `django.template.loader_tags.ExtendsNode.render`
4336. `django/template/loader_tags.py:176:5` · method · `django.template.loader_tags.IncludeNode.render`
4337. `django/template/loaders/app_directories.py:12:5` · method · `django.template.loaders.app_directories.Loader.get_dirs`
4338. `django/template/loaders/base.py:5:5` · method · `django.template.loaders.base.Loader.__init__`
4339. `django/template/loaders/base.py:8:5` · method · `django.template.loaders.base.Loader.get_template`
4340. `django/template/loaders/base.py:37:5` · method · `django.template.loaders.base.Loader.get_template_sources`
4341. `django/template/loaders/base.py:46:5` · method · `django.template.loaders.base.Loader.reset`
4342. `django/template/loaders/cached.py:15:5` · method · `django.template.loaders.cached.Loader.__init__`
4343. `django/template/loaders/cached.py:72:5` · method · `django.template.loaders.cached.Loader.cache_key`
4344. `django/template/loaders/cached.py:95:5` · method · `django.template.loaders.cached.Loader.generate_hash`
4345. `django/template/loaders/cached.py:25:5` · method · `django.template.loaders.cached.Loader.get_contents`
4346. `django/template/loaders/cached.py:20:5` · method · `django.template.loaders.cached.Loader.get_dirs`
4347. `django/template/loaders/cached.py:28:5` · method · `django.template.loaders.cached.Loader.get_template`
4348. `django/template/loaders/cached.py:68:5` · method · `django.template.loaders.cached.Loader.get_template_sources`
4349. `django/template/loaders/cached.py:98:5` · method · `django.template.loaders.cached.Loader.reset`
4350. `django/template/loaders/filesystem.py:13:5` · method · `django.template.loaders.filesystem.Loader.__init__`
4351. `django/template/loaders/filesystem.py:20:5` · method · `django.template.loaders.filesystem.Loader.get_contents`
4352. `django/template/loaders/filesystem.py:17:5` · method · `django.template.loaders.filesystem.Loader.get_dirs`
4353. `django/template/loaders/filesystem.py:27:5` · method · `django.template.loaders.filesystem.Loader.get_template_sources`
4354. `django/template/loaders/locmem.py:11:5` · method · `django.template.loaders.locmem.Loader.__init__`
4355. `django/template/loaders/locmem.py:15:5` · method · `django.template.loaders.locmem.Loader.get_contents`
4356. `django/template/loaders/locmem.py:21:5` · method · `django.template.loaders.locmem.Loader.get_template_sources`
4357. `django/template/response.py:13:5` · method · `django.template.response.SimpleTemplateResponse.__init__`
4358. `django/template/response.py:94:5` · method · `django.template.response.SimpleTemplateResponse.add_post_render_callback`
4359. `django/template/response.py:105:5` · method · `django.template.response.SimpleTemplateResponse.render`
4360. `django/template/response.py:69:5` · method · `django.template.response.SimpleTemplateResponse.resolve_template`
4361. `django/template/response.py:150:5` · method · `django.template.response.TemplateResponse.__init__`
4362. `django/template/smartif.py:45:1` · function · `django.template.smartif.infix`
4363. `django/template/smartif.py:71:1` · function · `django.template.smartif.prefix`
4364. `django/template/smartif.py:148:5` · method · `django.template.smartif.EndToken.nud`
4365. `django/template/smartif.py:158:5` · method · `django.template.smartif.IfParser.__init__`
4366. `django/template/smartif.py:213:5` · method · `django.template.smartif.IfParser.create_var`
4367. `django/template/smartif.py:203:5` · method · `django.template.smartif.IfParser.expression`
4368. `django/template/smartif.py:186:5` · method · `django.template.smartif.IfParser.next_token`
4369. `django/template/smartif.py:194:5` · method · `django.template.smartif.IfParser.parse`
4370. `django/template/smartif.py:178:5` · method · `django.template.smartif.IfParser.translate_token`
4371. `django/template/smartif.py:129:5` · method · `django.template.smartif.Literal.__init__`
4372. `django/template/smartif.py:132:5` · method · `django.template.smartif.Literal.display`
4373. `django/template/smartif.py:28:5` · method · `django.template.smartif.TokenBase.led`
4374. `django/template/smartif.py:22:5` · method · `django.template.smartif.TokenBase.nud`
4375. `django/template/utils.py:17:5` · method · `django.template.utils.EngineHandler.__init__`
4376. `django/template/utils.py:93:5` · method · `django.template.utils.EngineHandler.all`
4377. `django/templatetags/cache.py:9:5` · method · `django.templatetags.cache.CacheNode.__init__`
4378. `django/templatetags/cache.py:16:5` · method · `django.templatetags.cache.CacheNode.render`
4379. `django/templatetags/i18n.py:105:5` · method · `django.templatetags.i18n.BlockTranslateNode.__init__`
4380. `django/templatetags/i18n.py:148:5` · method · `django.templatetags.i18n.BlockTranslateNode.render`
4381. `django/templatetags/i18n.py:134:5` · method · `django.templatetags.i18n.BlockTranslateNode.render_token_list`
4382. `django/templatetags/i18n.py:14:5` · method · `django.templatetags.i18n.GetAvailableLanguagesNode.__init__`
4383. `django/templatetags/i18n.py:17:5` · method · `django.templatetags.i18n.GetAvailableLanguagesNode.render`
4384. `django/templatetags/i18n.py:64:5` · method · `django.templatetags.i18n.GetCurrentLanguageBidiNode.__init__`
4385. `django/templatetags/i18n.py:67:5` · method · `django.templatetags.i18n.GetCurrentLanguageBidiNode.render`
4386. `django/templatetags/i18n.py:55:5` · method · `django.templatetags.i18n.GetCurrentLanguageNode.__init__`
4387. `django/templatetags/i18n.py:58:5` · method · `django.templatetags.i18n.GetCurrentLanguageNode.render`
4388. `django/templatetags/i18n.py:36:5` · method · `django.templatetags.i18n.GetLanguageInfoListNode.__init__`
4389. `django/templatetags/i18n.py:40:5` · method · `django.templatetags.i18n.GetLanguageInfoListNode.get_language_info`
4390. `django/templatetags/i18n.py:48:5` · method · `django.templatetags.i18n.GetLanguageInfoListNode.render`
4391. `django/templatetags/i18n.py:25:5` · method · `django.templatetags.i18n.GetLanguageInfoNode.__init__`
4392. `django/templatetags/i18n.py:29:5` · method · `django.templatetags.i18n.GetLanguageInfoNode.render`
4393. `django/templatetags/i18n.py:208:5` · method · `django.templatetags.i18n.LanguageNode.__init__`
4394. `django/templatetags/i18n.py:212:5` · method · `django.templatetags.i18n.LanguageNode.render`
4395. `django/templatetags/i18n.py:75:5` · method · `django.templatetags.i18n.TranslateNode.__init__`
4396. `django/templatetags/i18n.py:84:5` · method · `django.templatetags.i18n.TranslateNode.render`
4397. `django/templatetags/l10n.py:24:5` · method · `django.templatetags.l10n.LocalizeNode.__init__`
4398. `django/templatetags/l10n.py:31:5` · method · `django.templatetags.l10n.LocalizeNode.render`
4399. `django/templatetags/static.py:174:1` · function · `django.templatetags.static.static`
4400. `django/templatetags/static.py:15:5` · method · `django.templatetags.static.PrefixNode.__init__`
4401. `django/templatetags/static.py:42:5` · classmethod · `django.templatetags.static.PrefixNode.handle_simple`
4402. `django/templatetags/static.py:24:5` · classmethod · `django.templatetags.static.PrefixNode.handle_token`
4403. `django/templatetags/static.py:51:5` · method · `django.templatetags.static.PrefixNode.render`
4404. `django/templatetags/static.py:98:5` · method · `django.templatetags.static.StaticNode.__init__`
4405. `django/templatetags/static.py:125:5` · classmethod · `django.templatetags.static.StaticNode.handle_simple`
4406. `django/templatetags/static.py:134:5` · classmethod · `django.templatetags.static.StaticNode.handle_token`
4407. `django/templatetags/static.py:115:5` · method · `django.templatetags.static.StaticNode.render`
4408. `django/templatetags/static.py:111:5` · method · `django.templatetags.static.StaticNode.url`
4409. `django/templatetags/tz.py:129:5` · method · `django.templatetags.tz.GetCurrentTimezoneNode.__init__`
4410. `django/templatetags/tz.py:132:5` · method · `django.templatetags.tz.GetCurrentTimezoneNode.render`
4411. `django/templatetags/tz.py:97:5` · method · `django.templatetags.tz.LocalTimeNode.__init__`
4412. `django/templatetags/tz.py:101:5` · method · `django.templatetags.tz.LocalTimeNode.render`
4413. `django/templatetags/tz.py:114:5` · method · `django.templatetags.tz.TimezoneNode.__init__`
4414. `django/templatetags/tz.py:118:5` · method · `django.templatetags.tz.TimezoneNode.render`
4415. `django/test/client.py:120:1` · function · `django.test.client.closing_iterator_wrapper`
4416. `django/test/client.py:139:1` · function · `django.test.client.conditional_content_removal`
4417. `django/test/client.py:340:1` · function · `django.test.client.encode_file`
4418. `django/test/client.py:278:1` · function · `django.test.client.encode_multipart`
4419. `django/test/client.py:1015:5` · method · `django.test.client.ClientMixin._ensure_redirects_not_cyclic`
4420. `django/test/client.py:866:5` · method · `django.test.client.ClientMixin._get_backend`
4421. `django/test/client.py:874:5` · method · `django.test.client.ClientMixin._login`
4422. `django/test/client.py:906:5` · method · `django.test.client.ClientMixin._set_login_cookies`
4423. `django/test/client.py:794:5` · method · `django.test.client.ClientMixin.check_exception`
4424. `django/test/client.py:854:5` · method · `django.test.client.ClientMixin.force_login`
4425. `django/test/client.py:919:5` · method · `django.test.client.ClientMixin.logout`
4426. `django/test/client.py:76:5` · method · `django.test.client.FakePayload.__init__`
4427. `django/test/client.py:112:5` · method · `django.test.client.FakePayload.write`
4428. `django/test/client.py:62:5` · method · `django.test.client.RedirectCycleError.__init__`
4429. `django/test/client.py:438:5` · method · `django.test.client.RequestFactory._encode_data`
4430. `django/test/client.py:450:5` · method · `django.test.client.RequestFactory._encode_json`
4431. `django/test/client.py:460:5` · method · `django.test.client.RequestFactory._get_path`
4432. `django/test/html.py:49:1` · function · `django.test.html.normalize_attributes`
4433. `django/test/html.py:45:1` · function · `django.test.html.normalize_whitespace`
4434. `django/test/html.py:258:1` · function · `django.test.html.parse_html`
4435. `django/test/html.py:71:5` · method · `django.test.html.Element.__init__`
4436. `django/test/html.py:118:5` · method · `django.test.html.Element._count`
4437. `django/test/html.py:76:5` · method · `django.test.html.Element.append`
4438. `django/test/html.py:160:5` · method · `django.test.html.Element.count`
4439. `django/test/html.py:92:5` · method · `django.test.html.Element.finalize`
4440. `django/test/html.py:205:5` · method · `django.test.html.Parser.__init__`
4441. `django/test/html.py:211:5` · method · `django.test.html.Parser.error`
4442. `django/test/html.py:214:5` · method · `django.test.html.Parser.format_position`
4443. `django/test/html.py:254:5` · method · `django.test.html.Parser.handle_data`
4444. `django/test/html.py:243:5` · method · `django.test.html.Parser.handle_endtag`
4445. `django/test/html.py:230:5` · method · `django.test.html.Parser.handle_startendtag`
4446. `django/test/html.py:235:5` · method · `django.test.html.Parser.handle_starttag`
4447. `django/test/html.py:191:5` · method · `django.test.html.RootElement.__init__`
4448. `django/test/runner.py:47:5` · method · `django.test.runner.DebugSQLTextTestResult.__init__`
4449. `django/test/runner.py:67:5` · method · `django.test.runner.DebugSQLTextTestResult.addError`
4450. `django/test/runner.py:77:5` · method · `django.test.runner.DebugSQLTextTestResult.addFailure`
4451. `django/test/runner.py:82:5` · method · `django.test.runner.DebugSQLTextTestResult.addSubTest`
4452. `django/test/runner.py:93:5` · method · `django.test.runner.DebugSQLTextTestResult.printErrorList`
4453. `django/test/runner.py:53:5` · method · `django.test.runner.DebugSQLTextTestResult.startTest`
4454. `django/test/runner.py:59:5` · method · `django.test.runner.DebugSQLTextTestResult.stopTest`
4455. `django/test/runner.py:142:5` · method · `django.test.runner.DummyList.append`
4456. `django/test/runner.py:111:5` · method · `django.test.runner.PDBDebugResult.addError`
4457. `django/test/runner.py:115:5` · method · `django.test.runner.PDBDebugResult.addFailure`
4458. `django/test/runner.py:119:5` · method · `django.test.runner.PDBDebugResult.addSubTest`
4459. `django/test/runner.py:124:5` · method · `django.test.runner.PDBDebugResult.debug`
4460. `django/test/runner.py:183:5` · method · `django.test.runner.RemoteTestResult._confirm_picklable`
4461. `django/test/runner.py:191:5` · method · `django.test.runner.RemoteTestResult._print_unpicklable_subtest`
4462. `django/test/runner.py:207:5` · method · `django.test.runner.RemoteTestResult.check_picklable`
4463. `django/test/runner.py:258:5` · method · `django.test.runner.RemoteTestResult.check_subtest_picklable`
4464. `django/test/runner.py:273:5` · method · `django.test.runner.RemoteTestResult.startTest`
4465. `django/test/runner.py:265:5` · method · `django.test.runner.RemoteTestResult.startTestRun`
4466. `django/test/runner.py:277:5` · method · `django.test.runner.RemoteTestResult.stopTest`
4467. `django/test/runner.py:269:5` · method · `django.test.runner.RemoteTestResult.stopTestRun`
4468. `django/test/selenium.py:254:1` · function · `django.test.selenium.screenshot_cases`
4469. `django/test/selenium.py:105:5` · method · `django.test.selenium.ChangeWindowSize.__init__`
4470. `django/test/selenium.py:237:5` · classmethod · `django.test.selenium.SeleniumTestCase._quit_selenium`
4471. `django/test/selenium.py:158:5` · classmethod · `django.test.selenium.SeleniumTestCase.setUpClass`
4472. `django/test/selenium.py:227:5` · method · `django.test.selenium.SeleniumTestCase.take_screenshot`
4473. `django/test/selenium.py:82:5` · method · `django.test.selenium.SeleniumTestCaseBase.create_options`
4474. `django/test/selenium.py:92:5` · method · `django.test.selenium.SeleniumTestCaseBase.create_webdriver`
4475. `django/test/selenium.py:77:5` · classmethod · `django.test.selenium.SeleniumTestCaseBase.get_capability`
4476. `django/test/selenium.py:73:5` · classmethod · `django.test.selenium.SeleniumTestCaseBase.import_options`
4477. `django/test/selenium.py:69:5` · classmethod · `django.test.selenium.SeleniumTestCaseBase.import_webdriver`
4478. `django/test/testcases.py:111:1` · function · `django.test.testcases.assert_and_parse_html`
4479. `django/test/testcases.py:99:1` · function · `django.test.testcases.is_pickable`
4480. `django/test/testcases.py:92:1` · function · `django.test.testcases.to_list`
4481. `django/test/testcases.py:259:5` · classmethod · `django.test.testcases.SimpleTestCase._add_databases_failures`
4482. `django/test/testcases.py:568:5` · method · `django.test.testcases.SimpleTestCase._assert_contains`
4483. `django/test/testcases.py:397:5` · method · `django.test.testcases.SimpleTestCase._post_teardown`
4484. `django/test/testcases.py:387:5` · classmethod · `django.test.testcases.SimpleTestCase._pre_setup`
4485. `django/test/testcases.py:282:5` · classmethod · `django.test.testcases.SimpleTestCase._remove_databases_failures`
4486. `django/test/testcases.py:345:5` · method · `django.test.testcases.SimpleTestCase._setup_and_call`
4487. `django/test/testcases.py:238:5` · classmethod · `django.test.testcases.SimpleTestCase._validate_databases`
4488. `django/test/testcases.py:425:5` · method · `django.test.testcases.SimpleTestCase.assertRedirects`
4489. `django/test/testcases.py:544:5` · method · `django.test.testcases.SimpleTestCase.assertURLEqual`
4490. `django/test/testcases.py:340:5` · method · `django.test.testcases.SimpleTestCase.debug`
4491. `django/test/testcases.py:292:5` · classmethod · `django.test.testcases.SimpleTestCase.ensure_connection_patch_method`
4492. `django/test/testcases.py:228:5` · classmethod · `django.test.testcases.SimpleTestCase.setUpClass`
4493. `django/test/testcases.py:121:5` · method · `django.test.testcases._AssertNumQueriesContext.__init__`
4494. `django/test/testcases.py:180:5` · method · `django.test.testcases._AssertTemplateNotUsedContext.test`
4495. `django/test/testcases.py:147:5` · method · `django.test.testcases._AssertTemplateUsedContext.__init__`
4496. `django/test/testcases.py:160:5` · method · `django.test.testcases._AssertTemplateUsedContext.test`
4497. `django/test/testcases.py:196:5` · method · `django.test.testcases._DatabaseFailure.__init__`
4498. `django/test/utils.py:270:1` · function · `django.test.utils.dependency_ordered`
4499. `django/test/utils.py:382:1` · function · `django.test.utils.get_runner`
4500. `django/test/utils.py:312:1` · function · `django.test.utils.get_unique_databases_and_mirrors`
4501. `django/test/utils.py:108:1` · function · `django.test.utils.instrumented_test_render`
4502. `django/test/utils.py:249:1` · function · `django.test.utils.iter_test_cases`
4503. `django/test/utils.py:121:1` · function · `django.test.utils.setup_test_environment`
4504. `django/test/utils.py:368:1` · function · `django.test.utils.teardown_databases`
4505. `django/test/utils.py:157:1` · function · `django.test.utils.teardown_test_environment`
4506. `django/test/utils.py:62:5` · method · `django.test.utils.Approximate.__init__`
4507. `django/test/utils.py:88:5` · method · `django.test.utils.ContextList.get`
4508. `django/test/utils.py:101:5` · method · `django.test.utils.ContextList.keys`
4509. `django/test/utils.py:407:5` · method · `django.test.utils.TestContextDecorator.__init__`
4510. `django/test/utils.py:438:5` · method · `django.test.utils.TestContextDecorator.decorate_callable`
4511. `django/test/utils.py:423:5` · method · `django.test.utils.TestContextDecorator.decorate_class`
4512. `django/test/utils.py:414:5` · method · `django.test.utils.TestContextDecorator.disable`
4513. `django/test/utils.py:411:5` · method · `django.test.utils.TestContextDecorator.enable`
4514. `django/test/utils.py:541:5` · method · `django.test.utils.override_settings.decorate_class`
4515. `django/test/utils.py:508:5` · method · `django.test.utils.override_settings.disable`
4516. `django/test/utils.py:482:5` · method · `django.test.utils.override_settings.enable`
4517. `django/test/utils.py:531:5` · method · `django.test.utils.override_settings.save_options`
4518. `django/urls/base.py:138:1` · function · `django.urls.base.clear_script_prefix`
4519. `django/urls/base.py:114:1` · function · `django.urls.base.clear_url_caches`
4520. `django/urls/base.py:129:1` · function · `django.urls.base.get_script_prefix`
4521. `django/urls/base.py:161:1` · function · `django.urls.base.get_urlconf`
4522. `django/urls/base.py:169:1` · function · `django.urls.base.is_valid_path`
4523. `django/urls/base.py:22:1` · function · `django.urls.base.resolve`
4524. `django/urls/base.py:120:1` · function · `django.urls.base.set_script_prefix`
4525. `django/urls/base.py:148:1` · function · `django.urls.base.set_urlconf`
4526. `django/urls/base.py:181:1` · function · `django.urls.base.translate_url`
4527. `django/urls/conf.py:62:1` · function · `django.urls.conf._path`
4528. `django/urls/conf.py:17:1` · function · `django.urls.conf.include`
4529. `django/urls/converters.py:58:1` · function · `django.urls.converters.register_converter`
4530. `django/urls/converters.py:31:5` · method · `django.urls.converters.UUIDConverter.to_python`
4531. `django/urls/resolvers.py:108:1` · function · `django.urls.resolvers.get_resolver`
4532. `django/urls/resolvers.py:168:5` · method · `django.urls.resolvers.CheckURLMixin._check_pattern_startswith_slash`
4533. `django/urls/resolvers.py:159:5` · method · `django.urls.resolvers.CheckURLMixin.describe`
4534. `django/urls/resolvers.py:379:5` · method · `django.urls.resolvers.LocalePrefixPattern.__init__`
4535. `django/urls/resolvers.py:405:5` · method · `django.urls.resolvers.LocalePrefixPattern.describe`
4536. `django/urls/resolvers.py:396:5` · method · `django.urls.resolvers.LocalePrefixPattern.match`
4537. `django/urls/resolvers.py:149:5` · method · `django.urls.resolvers.LocaleRegexDescriptor._compile`
4538. `django/urls/resolvers.py:195:5` · method · `django.urls.resolvers.RegexPattern.__init__`
4539. `django/urls/resolvers.py:225:5` · method · `django.urls.resolvers.RegexPattern._check_include_trailing_dollar`
4540. `django/urls/resolvers.py:218:5` · method · `django.urls.resolvers.RegexPattern.check`
4541. `django/urls/resolvers.py:202:5` · method · `django.urls.resolvers.RegexPattern.match`
4542. `django/urls/resolvers.py:35:5` · method · `django.urls.resolvers.ResolverMatch.__init__`
4543. `django/urls/resolvers.py:317:5` · method · `django.urls.resolvers.RoutePattern.__init__`
4544. `django/urls/resolvers.py:355:5` · method · `django.urls.resolvers.RoutePattern._check_pattern_unmatched_angle_brackets`
4545. `django/urls/resolvers.py:338:5` · method · `django.urls.resolvers.RoutePattern.check`
4546. `django/urls/resolvers.py:324:5` · method · `django.urls.resolvers.RoutePattern.match`
4547. `django/urls/resolvers.py:413:5` · method · `django.urls.resolvers.URLPattern.__init__`
4548. `django/urls/resolvers.py:442:5` · method · `django.urls.resolvers.URLPattern._check_callback`
4549. `django/urls/resolvers.py:428:5` · method · `django.urls.resolvers.URLPattern._check_pattern_name`
4550. `django/urls/resolvers.py:422:5` · method · `django.urls.resolvers.URLPattern.check`
4551. `django/urls/utils.py:59:1` · function · `django.urls.utils.get_mod_func`
4552. `django/utils/_os.py:60:1` · function · `django.utils._os.safe_makedirs`
4553. `django/utils/_os.py:94:1` · function · `django.utils._os.symlinks_supported`
4554. `django/utils/_os.py:112:1` · function · `django.utils._os.to_path`
4555. `django/utils/archive.py:46:1` · function · `django.utils.archive.extract`
4556. `django/utils/archive.py:60:5` · method · `django.utils.archive.Archive.__init__`
4557. `django/utils/archive.py:64:5` · staticmethod · `django.utils.archive.Archive._archive_cls`
4558. `django/utils/archive.py:98:5` · method · `django.utils.archive.Archive.close`
4559. `django/utils/archive.py:92:5` · method · `django.utils.archive.Archive.extract`
4560. `django/utils/archive.py:95:5` · method · `django.utils.archive.Archive.list`
4561. `django/utils/archive.py:108:5` · staticmethod · `django.utils.archive.BaseArchive._copy_permissions`
4562. `django/utils/archive.py:156:5` · method · `django.utils.archive.BaseArchive.extract`
4563. `django/utils/archive.py:129:5` · method · `django.utils.archive.BaseArchive.has_leading_dir`
4564. `django/utils/archive.py:161:5` · method · `django.utils.archive.BaseArchive.list`
4565. `django/utils/archive.py:117:5` · method · `django.utils.archive.BaseArchive.split_leading_dir`
4566. `django/utils/archive.py:145:5` · method · `django.utils.archive.BaseArchive.target_filename`
4567. `django/utils/archive.py:168:5` · method · `django.utils.archive.TarArchive.__init__`
4568. `django/utils/archive.py:206:5` · method · `django.utils.archive.TarArchive.close`
4569. `django/utils/archive.py:174:5` · method · `django.utils.archive.TarArchive.extract`
4570. `django/utils/archive.py:211:5` · method · `django.utils.archive.ZipArchive.__init__`
4571. `django/utils/archive.py:241:5` · method · `django.utils.archive.ZipArchive.close`
4572. `django/utils/archive.py:217:5` · method · `django.utils.archive.ZipArchive.extract`
4573. `django/utils/asyncio.py:8:1` · function · `django.utils.asyncio.async_unsafe`
4574. `django/utils/autoreload.py:59:1` · function · `django.utils.autoreload.check_errors`
4575. `django/utils/autoreload.py:89:1` · function · `django.utils.autoreload.ensure_echo_on`
4576. `django/utils/autoreload.py:220:1` · function · `django.utils.autoreload.get_child_arguments`
4577. `django/utils/autoreload.py:49:1` · function · `django.utils.autoreload.is_django_module`
4578. `django/utils/autoreload.py:54:1` · function · `django.utils.autoreload.is_django_path`
4579. `django/utils/autoreload.py:108:1` · function · `django.utils.autoreload.iter_all_python_module_files`
4580. `django/utils/autoreload.py:84:1` · function · `django.utils.autoreload.raise_last_exception`
4581. `django/utils/autoreload.py:269:1` · function · `django.utils.autoreload.restart_with_reloader`
4582. `django/utils/autoreload.py:203:1` · function · `django.utils.autoreload.sys_path_directories`
4583. `django/utils/autoreload.py:264:1` · function · `django.utils.autoreload.trigger_reload`
4584. `django/utils/autoreload.py:279:5` · method · `django.utils.autoreload.BaseReloader.__init__`
4585. `django/utils/autoreload.py:365:5` · classmethod · `django.utils.autoreload.BaseReloader.check_availability`
4586. `django/utils/autoreload.py:368:5` · method · `django.utils.autoreload.BaseReloader.notify_file_changed`
4587. `django/utils/autoreload.py:328:5` · method · `django.utils.autoreload.BaseReloader.run`
4588. `django/utils/autoreload.py:345:5` · method · `django.utils.autoreload.BaseReloader.run_loop`
4589. `django/utils/autoreload.py:379:5` · method · `django.utils.autoreload.BaseReloader.stop`
4590. `django/utils/autoreload.py:354:5` · method · `django.utils.autoreload.BaseReloader.tick`
4591. `django/utils/autoreload.py:310:5` · method · `django.utils.autoreload.BaseReloader.wait_for_apps_ready`
4592. `django/utils/autoreload.py:284:5` · method · `django.utils.autoreload.BaseReloader.watch_dir`
4593. `django/utils/autoreload.py:298:5` · method · `django.utils.autoreload.BaseReloader.watched_files`
4594. `django/utils/cache.py:367:1` · function · `django.utils.cache._generate_cache_header_key`
4595. `django/utils/cache.py:350:1` · function · `django.utils.cache._generate_cache_key`
4596. `django/utils/cache.py:338:1` · function · `django.utils.cache._i18n_cache_key_suffix`
4597. `django/utils/cache.py:214:1` · function · `django.utils.cache._if_match_passes`
4598. `django/utils/cache.py:262:1` · function · `django.utils.cache._if_modified_since_passes`
4599. `django/utils/cache.py:243:1` · function · `django.utils.cache._if_none_match_passes`
4600. `django/utils/cache.py:235:1` · function · `django.utils.cache._if_unmodified_since_passes`
4601. `django/utils/cache.py:138:1` · function · `django.utils.cache._not_modified`
4602. `django/utils/cache.py:127:1` · function · `django.utils.cache._precondition_failed`
4603. `django/utils/cache.py:440:1` · function · `django.utils.cache._to_tuple`
4604. `django/utils/cache.py:289:1` · function · `django.utils.cache.add_never_cache_headers`
4605. `django/utils/cache.py:377:1` · function · `django.utils.cache.get_cache_key`
4606. `django/utils/cache.py:164:1` · function · `django.utils.cache.get_conditional_response`
4607. `django/utils/cache.py:103:1` · function · `django.utils.cache.get_max_age`
4608. `django/utils/cache.py:327:1` · function · `django.utils.cache.has_vary_header`
4609. `django/utils/cache.py:399:1` · function · `django.utils.cache.learn_cache_key`
4610. `django/utils/cache.py:270:1` · function · `django.utils.cache.patch_response_headers`
4611. `django/utils/cache.py:299:1` · function · `django.utils.cache.patch_vary_headers`
4612. `django/utils/cache.py:119:1` · function · `django.utils.cache.set_response_etag`
4613. `django/utils/choices.py:63:1` · function · `django.utils.choices.flatten_choices`
4614. `django/utils/choices.py:42:5` · method · `django.utils.choices.BlankChoiceIterator.__init__`
4615. `django/utils/choices.py:56:5` · method · `django.utils.choices.CallableChoiceIterator.__init__`
4616. `django/utils/connection.py:39:5` · method · `django.utils.connection.BaseConnectionHandler.__init__`
4617. `django/utils/connection.py:75:5` · method · `django.utils.connection.BaseConnectionHandler.all`
4618. `django/utils/connection.py:83:5` · method · `django.utils.connection.BaseConnectionHandler.close_all`
4619. `django/utils/connection.py:48:5` · method · `django.utils.connection.BaseConnectionHandler.configure_settings`
4620. `django/utils/connection.py:53:5` · method · `django.utils.connection.BaseConnectionHandler.create_connection`
4621. `django/utils/connection.py:10:5` · method · `django.utils.connection.ConnectionProxy.__init__`
4622. `django/utils/crypto.py:65:1` · function · `django.utils.crypto.constant_time_compare`
4623. `django/utils/crypto.py:70:1` · function · `django.utils.crypto.pbkdf2`
4624. `django/utils/datastructures.py:304:5` · method · `django.utils.datastructures.CaseInsensitiveMapping.__init__`
4625. `django/utils/datastructures.py:328:5` · staticmethod · `django.utils.datastructures.CaseInsensitiveMapping._unpack_items`
4626. `django/utils/datastructures.py:267:5` · method · `django.utils.datastructures.DictWrapper.__init__`
4627. `django/utils/datastructures.py:129:5` · method · `django.utils.datastructures.MultiValueDict._getlist`
4628. `django/utils/datastructures.py:173:5` · method · `django.utils.datastructures.MultiValueDict.appendlist`
4629. `django/utils/datastructures.py:194:5` · method · `django.utils.datastructures.MultiValueDict.copy`
4630. `django/utils/datastructures.py:215:5` · method · `django.utils.datastructures.MultiValueDict.dict`
4631. `django/utils/datastructures.py:116:5` · method · `django.utils.datastructures.MultiValueDict.get`
4632. `django/utils/datastructures.py:147:5` · method · `django.utils.datastructures.MultiValueDict.getlist`
4633. `django/utils/datastructures.py:177:5` · method · `django.utils.datastructures.MultiValueDict.items`
4634. `django/utils/datastructures.py:185:5` · method · `django.utils.datastructures.MultiValueDict.lists`
4635. `django/utils/datastructures.py:157:5` · method · `django.utils.datastructures.MultiValueDict.setdefault`
4636. `django/utils/datastructures.py:154:5` · method · `django.utils.datastructures.MultiValueDict.setlist`
4637. `django/utils/datastructures.py:164:5` · method · `django.utils.datastructures.MultiValueDict.setlistdefault`
4638. `django/utils/datastructures.py:189:5` · method · `django.utils.datastructures.MultiValueDict.values`
4639. `django/utils/datastructures.py:10:5` · method · `django.utils.datastructures.OrderedSet.__init__`
4640. `django/utils/datastructures.py:13:5` · method · `django.utils.datastructures.OrderedSet.add`
4641. `django/utils/datastructures.py:19:5` · method · `django.utils.datastructures.OrderedSet.discard`
4642. `django/utils/datastructures.py:16:5` · method · `django.utils.datastructures.OrderedSet.remove`
4643. `django/utils/dateformat.py:198:5` · method · `django.utils.dateformat.DateFormat.b`
4644. `django/utils/dateformat.py:202:5` · method · `django.utils.dateformat.DateFormat.c`
4645. `django/utils/dateformat.py:209:5` · method · `django.utils.dateformat.DateFormat.d`
4646. `django/utils/dateformat.py:40:5` · method · `django.utils.dateformat.Formatter.format`
4647. `django/utils/dateformat.py:77:5` · method · `django.utils.dateformat.TimeFormat.A`
4648. `django/utils/dateformat.py:114:5` · method · `django.utils.dateformat.TimeFormat.G`
4649. `django/utils/dateformat.py:122:5` · method · `django.utils.dateformat.TimeFormat.H`
4650. `django/utils/dateformat.py:130:5` · method · `django.utils.dateformat.TimeFormat.O`
4651. `django/utils/dateformat.py:145:5` · method · `django.utils.dateformat.TimeFormat.P`
4652. `django/utils/dateformat.py:162:5` · method · `django.utils.dateformat.TimeFormat.T`
4653. `django/utils/dateformat.py:177:5` · method · `django.utils.dateformat.TimeFormat.Z`
4654. `django/utils/dateformat.py:56:5` · method · `django.utils.dateformat.TimeFormat.__init__`
4655. `django/utils/dateformat.py:71:5` · method · `django.utils.dateformat.TimeFormat.a`
4656. `django/utils/dateformat.py:83:5` · method · `django.utils.dateformat.TimeFormat.e`
4657. `django/utils/dateformat.py:99:5` · method · `django.utils.dateformat.TimeFormat.f`
4658. `django/utils/dateformat.py:110:5` · method · `django.utils.dateformat.TimeFormat.g`
4659. `django/utils/dateformat.py:118:5` · method · `django.utils.dateformat.TimeFormat.h`
4660. `django/utils/dateformat.py:126:5` · method · `django.utils.dateformat.TimeFormat.i`
4661. `django/utils/dateformat.py:158:5` · method · `django.utils.dateformat.TimeFormat.s`
4662. `django/utils/dateformat.py:173:5` · method · `django.utils.dateformat.TimeFormat.u`
4663. `django/utils/dateparse.py:67:1` · function · `django.utils.dateparse.parse_date`
4664. `django/utils/dateparse.py:104:1` · function · `django.utils.dateparse.parse_datetime`
4665. `django/utils/dateparse.py:132:1` · function · `django.utils.dateparse.parse_duration`
4666. `django/utils/dateparse.py:81:1` · function · `django.utils.dateparse.parse_time`
4667. `django/utils/decorators.py:27:1` · function · `django.utils.decorators._multi_decorate`
4668. `django/utils/decorators.py:17:1` · function · `django.utils.decorators._update_method_wrapper`
4669. `django/utils/decorators.py:225:1` · function · `django.utils.decorators.async_only_middleware`
4670. `django/utils/decorators.py:115:1` · function · `django.utils.decorators.decorator_from_middleware`
4671. `django/utils/decorators.py:99:1` · function · `django.utils.decorators.decorator_from_middleware_with_args`
4672. `django/utils/decorators.py:124:1` · function · `django.utils.decorators.make_middleware_decorator`
4673. `django/utils/decorators.py:62:1` · function · `django.utils.decorators.method_decorator`
4674. `django/utils/decorators.py:205:1` · function · `django.utils.decorators.sync_and_async_middleware`
4675. `django/utils/decorators.py:215:1` · function · `django.utils.decorators.sync_only_middleware`
4676. `django/utils/deprecation.py:90:5` · method · `django.utils.deprecation.MiddlewareMixin.__init__`
4677. `django/utils/deprecation.py:20:5` · method · `django.utils.deprecation.warn_about_renamed_method.__init__`
4678. `django/utils/duration.py:4:1` · function · `django.utils.duration._get_duration_components`
4679. `django/utils/duration.py:31:1` · function · `django.utils.duration.duration_iso_string`
4680. `django/utils/duration.py:45:1` · function · `django.utils.duration.duration_microseconds`
4681. `django/utils/duration.py:18:1` · function · `django.utils.duration.duration_string`
4682. `django/utils/encoding.py:191:1` · function · `django.utils.encoding.escape_uri_path`
4683. `django/utils/encoding.py:233:1` · function · `django.utils.encoding.filepath_to_uri`
4684. `django/utils/encoding.py:87:1` · function · `django.utils.encoding.force_bytes`
4685. `django/utils/encoding.py:53:1` · function · `django.utils.encoding.force_str`
4686. `django/utils/encoding.py:248:1` · function · `django.utils.encoding.get_system_encoding`
4687. `django/utils/encoding.py:107:1` · function · `django.utils.encoding.iri_to_uri`
4688. `django/utils/encoding.py:44:1` · function · `django.utils.encoding.is_protected_type`
4689. `django/utils/encoding.py:208:1` · function · `django.utils.encoding.punycode`
4690. `django/utils/encoding.py:213:1` · function · `django.utils.encoding.repercent_broken_unicode`
4691. `django/utils/encoding.py:75:1` · function · `django.utils.encoding.smart_bytes`
4692. `django/utils/encoding.py:20:1` · function · `django.utils.encoding.smart_str`
4693. `django/utils/encoding.py:155:1` · function · `django.utils.encoding.uri_to_iri`
4694. `django/utils/feedgenerator.py:62:1` · function · `django.utils.feedgenerator._guess_stylesheet_mimetype`
4695. `django/utils/feedgenerator.py:48:1` · function · `django.utils.feedgenerator.get_tag_uri`
4696. `django/utils/feedgenerator.py:36:1` · function · `django.utils.feedgenerator.rfc2822_date`
4697. `django/utils/feedgenerator.py:42:1` · function · `django.utils.feedgenerator.rfc3339_date`
4698. `django/utils/feedgenerator.py:422:5` · method · `django.utils.feedgenerator.Atom1Feed.write`
4699. `django/utils/feedgenerator.py:287:5` · method · `django.utils.feedgenerator.Enclosure.__init__`
4700. `django/utils/feedgenerator.py:361:5` · method · `django.utils.feedgenerator.Rss201rev2Feed.add_item_elements`
4701. `django/utils/feedgenerator.py:325:5` · method · `django.utils.feedgenerator.RssFeed.add_root_elements`
4702. `django/utils/feedgenerator.py:321:5` · method · `django.utils.feedgenerator.RssFeed.add_stylesheets`
4703. `django/utils/feedgenerator.py:343:5` · method · `django.utils.feedgenerator.RssFeed.endChannelElement`
4704. `django/utils/feedgenerator.py:296:5` · method · `django.utils.feedgenerator.RssFeed.write`
4705. `django/utils/feedgenerator.py:315:5` · method · `django.utils.feedgenerator.RssFeed.write_items`
4706. `django/utils/feedgenerator.py:350:5` · method · `django.utils.feedgenerator.RssUserland091Feed.add_item_elements`
4707. `django/utils/feedgenerator.py:80:5` · method · `django.utils.feedgenerator.Stylesheet.__init__`
4708. `django/utils/feedgenerator.py:243:5` · method · `django.utils.feedgenerator.SyndicationFeed.add_item_elements`
4709. `django/utils/feedgenerator.py:224:5` · method · `django.utils.feedgenerator.SyndicationFeed.add_root_elements`
4710. `django/utils/feedgenerator.py:231:5` · method · `django.utils.feedgenerator.SyndicationFeed.add_stylesheets`
4711. `django/utils/feedgenerator.py:266:5` · method · `django.utils.feedgenerator.SyndicationFeed.latest_post_date`
4712. `django/utils/feedgenerator.py:249:5` · method · `django.utils.feedgenerator.SyndicationFeed.write`
4713. `django/utils/feedgenerator.py:258:5` · method · `django.utils.feedgenerator.SyndicationFeed.writeString`
4714. `django/utils/formats.py:147:1` · function · `django.utils.formats.date_format`
4715. `django/utils/formats.py:100:1` · function · `django.utils.formats.get_format`
4716. `django/utils/formats.py:89:1` · function · `django.utils.formats.get_format_modules`
4717. `django/utils/formats.py:62:1` · function · `django.utils.formats.iter_format_modules`
4718. `django/utils/formats.py:193:1` · function · `django.utils.formats.localize`
4719. `django/utils/formats.py:218:1` · function · `django.utils.formats.localize_input`
4720. `django/utils/formats.py:172:1` · function · `django.utils.formats.number_format`
4721. `django/utils/formats.py:51:1` · function · `django.utils.formats.reset_format_cache`
4722. `django/utils/formats.py:276:1` · function · `django.utils.formats.sanitize_separators`
4723. `django/utils/formats.py:160:1` · function · `django.utils.formats.time_format`
4724. `django/utils/functional.py:238:1` · function · `django.utils.functional.keep_lazy_text`
4725. `django/utils/functional.py:204:1` · function · `django.utils.functional.lazystr`
4726. `django/utils/functional.py:248:1` · function · `django.utils.functional.new_method_proxy`
4727. `django/utils/functional.py:440:1` · function · `django.utils.functional.partition`
4728. `django/utils/functional.py:375:1` · function · `django.utils.functional.unpickle_lazyobject`
4729. `django/utils/functional.py:271:5` · method · `django.utils.functional.LazyObject.__init__`
4730. `django/utils/functional.py:305:5` · method · `django.utils.functional.LazyObject._setup`
4731. `django/utils/functional.py:391:5` · method · `django.utils.functional.SimpleLazyObject.__init__`
4732. `django/utils/functional.py:403:5` · method · `django.utils.functional.SimpleLazyObject._setup`
4733. `django/utils/functional.py:25:5` · method · `django.utils.functional.cached_property.__init__`
4734. `django/utils/functional.py:19:5` · staticmethod · `django.utils.functional.cached_property.func`
4735. `django/utils/functional.py:57:5` · method · `django.utils.functional.classproperty.__init__`
4736. `django/utils/hashable.py:4:1` · function · `django.utils.hashable.make_hashable`
4737. `django/utils/html.py:205:1` · function · `django.utils.html._strip_once`
4738. `django/utils/html.py:485:1` · function · `django.utils.html.avoid_wrapping`
4739. `django/utils/html.py:114:1` · function · `django.utils.html.conditional_escape`
4740. `django/utils/html.py:148:1` · function · `django.utils.html.format_html_join`
4741. `django/utils/html.py:493:1` · function · `django.utils.html.html_safe`
4742. `django/utils/html.py:94:1` · function · `django.utils.html.json_script`
4743. `django/utils/html.py:243:1` · function · `django.utils.html.smart_urlquote`
4744. `django/utils/html.py:187:5` · method · `django.utils.html.MLStripper.__init__`
4745. `django/utils/html.py:201:5` · method · `django.utils.html.MLStripper.get_data`
4746. `django/utils/html.py:198:5` · method · `django.utils.html.MLStripper.handle_charref`
4747. `django/utils/html.py:192:5` · method · `django.utils.html.MLStripper.handle_data`
4748. `django/utils/html.py:195:5` · method · `django.utils.html.MLStripper.handle_entityref`
4749. `django/utils/html.py:466:5` · staticmethod · `django.utils.html.Urlizer.is_email_simple`
4750. `django/utils/html.py:408:5` · method · `django.utils.html.Urlizer.trim_punctuation`
4751. `django/utils/http.py:318:1` · function · `django.utils.http._parseparam`
4752. `django/utils/http.py:274:1` · function · `django.utils.http._url_has_allowed_host_and_scheme`
4753. `django/utils/http.py:152:1` · function · `django.utils.http.base36_to_int`
4754. `django/utils/http.py:361:1` · function · `django.utils.http.content_disposition_header`
4755. `django/utils/http.py:307:1` · function · `django.utils.http.escape_leading_slashes`
4756. `django/utils/http.py:85:1` · function · `django.utils.http.http_date`
4757. `django/utils/http.py:165:1` · function · `django.utils.http.int_to_base36`
4758. `django/utils/http.py:224:1` · function · `django.utils.http.is_same_domain`
4759. `django/utils/http.py:199:1` · function · `django.utils.http.parse_etags`
4760. `django/utils/http.py:331:1` · function · `django.utils.http.parse_header_parameters`
4761. `django/utils/http.py:99:1` · function · `django.utils.http.parse_http_date`
4762. `django/utils/http.py:139:1` · function · `django.utils.http.parse_http_date_safe`
4763. `django/utils/http.py:213:1` · function · `django.utils.http.quote_etag`
4764. `django/utils/http.py:244:1` · function · `django.utils.http.url_has_allowed_host_and_scheme`
4765. `django/utils/http.py:44:1` · function · `django.utils.http.urlencode`
4766. `django/utils/http.py:187:1` · function · `django.utils.http.urlsafe_base64_decode`
4767. `django/utils/http.py:179:1` · function · `django.utils.http.urlsafe_base64_encode`
4768. `django/utils/inspect.py:26:1` · function · `django.utils.inspect._get_callable_parameters`
4769. `django/utils/inspect.py:70:1` · function · `django.utils.inspect.func_accepts_kwargs`
4770. `django/utils/inspect.py:75:1` · function · `django.utils.inspect.func_accepts_var_args`
4771. `django/utils/inspect.py:88:1` · function · `django.utils.inspect.func_supports_parameter`
4772. `django/utils/inspect.py:41:1` · function · `django.utils.inspect.get_func_args`
4773. `django/utils/inspect.py:46:1` · function · `django.utils.inspect.get_func_full_args`
4774. `django/utils/inspect.py:82:1` · function · `django.utils.inspect.method_has_no_args`
4775. `django/utils/inspect.py:116:1` · function · `django.utils.inspect.signature`
4776. `django/utils/ipv6.py:54:1` · function · `django.utils.ipv6.is_valid_ipv6_address`
4777. `django/utils/itercompat.py:8:1` · function · `django.utils.itercompat.is_iterable`
4778. `django/utils/log.py:67:1` · function · `django.utils.log.configure_logging`
4779. `django/utils/log.py:86:5` · method · `django.utils.log.AdminEmailHandler.__init__`
4780. `django/utils/log.py:142:5` · method · `django.utils.log.AdminEmailHandler.connection`
4781. `django/utils/log.py:94:5` · method · `django.utils.log.AdminEmailHandler.emit`
4782. `django/utils/log.py:145:5` · method · `django.utils.log.AdminEmailHandler.format_subject`
4783. `django/utils/log.py:159:5` · method · `django.utils.log.CallbackFilter.__init__`
4784. `django/utils/log.py:162:5` · method · `django.utils.log.CallbackFilter.filter`
4785. `django/utils/log.py:169:5` · method · `django.utils.log.RequireDebugFalse.filter`
4786. `django/utils/log.py:174:5` · method · `django.utils.log.RequireDebugTrue.filter`
4787. `django/utils/log.py:185:5` · method · `django.utils.log.ServerFormatter.format`
4788. `django/utils/log.py:213:5` · method · `django.utils.log.ServerFormatter.uses_server_time`
4789. `django/utils/lorem_ipsum.py:243:1` · function · `django.utils.lorem_ipsum.paragraph`
4790. `django/utils/lorem_ipsum.py:252:1` · function · `django.utils.lorem_ipsum.paragraphs`
4791. `django/utils/lorem_ipsum.py:225:1` · function · `django.utils.lorem_ipsum.sentence`
4792. `django/utils/lorem_ipsum.py:269:1` · function · `django.utils.lorem_ipsum.words`
4793. `django/utils/module_loading.py:8:1` · function · `django.utils.module_loading.cached_import`
4794. `django/utils/module_loading.py:19:1` · function · `django.utils.module_loading.import_string`
4795. `django/utils/module_loading.py:92:1` · function · `django.utils.module_loading.module_dir`
4796. `django/utils/module_loading.py:74:1` · function · `django.utils.module_loading.module_has_submodule`
4797. `django/utils/numberformat.py:7:1` · function · `django.utils.numberformat.format`
4798. `django/utils/regex_helper.py:343:1` · function · `django.utils.regex_helper._lazy_re_compile`
4799. `django/utils/regex_helper.py:275:1` · function · `django.utils.regex_helper.contains`
4800. `django/utils/regex_helper.py:289:1` · function · `django.utils.regex_helper.flatten_result`
4801. `django/utils/regex_helper.py:238:1` · function · `django.utils.regex_helper.get_quantifier`
4802. `django/utils/regex_helper.py:196:1` · function · `django.utils.regex_helper.next_char`
4803. `django/utils/regex_helper.py:42:1` · function · `django.utils.regex_helper.normalize`
4804. `django/utils/regex_helper.py:217:1` · function · `django.utils.regex_helper.walk_to_end`
4805. `django/utils/safestring.py:56:1` · function · `django.utils.safestring._safety_decorator`
4806. `django/utils/termcolors.py:143:1` · function · `django.utils.termcolors.parse_color_setting`
4807. `django/utils/text.py:347:1` · function · `django.utils.text._get_random_filename`
4808. `django/utils/text.py:73:1` · function · `django.utils.text.add_truncation_text`
4809. `django/utils/text.py:89:1` · function · `django.utils.text.calculate_truncate_chars_length`
4810. `django/utils/text.py:468:1` · function · `django.utils.text.camel_case_to_spaces`
4811. `django/utils/text.py:407:1` · function · `django.utils.text.smart_split`
4812. `django/utils/text.py:367:5` · method · `django.utils.text.StreamingBuffer.read`
4813. `django/utils/text.py:167:5` · method · `django.utils.text.TruncateCharsHTMLParser.process`
4814. `django/utils/text.py:145:5` · method · `django.utils.text.TruncateHTMLParser.feed`
4815. `django/utils/text.py:135:5` · method · `django.utils.text.TruncateHTMLParser.handle_data`
4816. `django/utils/text.py:126:5` · method · `django.utils.text.TruncateHTMLParser.handle_endtag`
4817. `django/utils/text.py:116:5` · method · `django.utils.text.TruncateHTMLParser.handle_startendtag`
4818. `django/utils/text.py:121:5` · method · `django.utils.text.TruncateHTMLParser.handle_starttag`
4819. `django/utils/text.py:179:5` · method · `django.utils.text.TruncateWordsHTMLParser.process`
4820. `django/utils/text.py:190:5` · method · `django.utils.text.Truncator.__init__`
4821. `django/utils/text.py:214:5` · method · `django.utils.text.Truncator._text_chars`
4822. `django/utils/text.py:251:5` · method · `django.utils.text.Truncator._text_words`
4823. `django/utils/text.py:193:5` · method · `django.utils.text.Truncator.chars`
4824. `django/utils/text.py:234:5` · method · `django.utils.text.Truncator.words`
4825. `django/utils/timesince.py:28:1` · function · `django.utils.timesince.timesince`
4826. `django/utils/timesince.py:138:1` · function · `django.utils.timesince.timeuntil`
4827. `django/utils/timezone.py:258:1` · function · `django.utils.timezone._datetime_ambiguous_or_imaginary`
4828. `django/utils/timezone.py:74:1` · function · `django.utils.timezone._get_timezone_name`
4829. `django/utils/timezone.py:88:1` · function · `django.utils.timezone.activate`
4830. `django/utils/timezone.py:103:1` · function · `django.utils.timezone.deactivate`
4831. `django/utils/timezone.py:64:1` · function · `django.utils.timezone.get_current_timezone`
4832. `django/utils/timezone.py:69:1` · function · `django.utils.timezone.get_current_timezone_name`
4833. `django/utils/timezone.py:56:1` · function · `django.utils.timezone.get_default_timezone_name`
4834. `django/utils/timezone.py:33:1` · function · `django.utils.timezone.get_fixed_timezone`
4835. `django/utils/timezone.py:211:1` · function · `django.utils.timezone.is_aware`
4836. `django/utils/timezone.py:224:1` · function · `django.utils.timezone.is_naive`
4837. `django/utils/timezone.py:187:1` · function · `django.utils.timezone.localdate`
4838. `django/utils/timezone.py:167:1` · function · `django.utils.timezone.localtime`
4839. `django/utils/timezone.py:237:1` · function · `django.utils.timezone.make_aware`
4840. `django/utils/timezone.py:248:1` · function · `django.utils.timezone.make_naive`
4841. `django/utils/timezone.py:200:1` · function · `django.utils.timezone.now`
4842. `django/utils/timezone.py:146:1` · function · `django.utils.timezone.template_localtime`
4843. `django/utils/timezone.py:126:5` · method · `django.utils.timezone.override.__init__`
4844. `django/utils/translation/__init__.py:167:1` · function · `django.utils.translation._lazy_number_unpickle`
4845. `django/utils/translation/__init__.py:181:1` · function · `django.utils.translation.activate`
4846. `django/utils/translation/__init__.py:218:1` · function · `django.utils.translation.check_for_language`
4847. `django/utils/translation/__init__.py:185:1` · function · `django.utils.translation.deactivate`
4848. `django/utils/translation/__init__.py:265:1` · function · `django.utils.translation.deactivate_all`
4849. `django/utils/translation/__init__.py:210:1` · function · `django.utils.translation.get_language`
4850. `django/utils/translation/__init__.py:214:1` · function · `django.utils.translation.get_language_bidi`
4851. `django/utils/translation/__init__.py:251:1` · function · `django.utils.translation.get_language_from_path`
4852. `django/utils/translation/__init__.py:247:1` · function · `django.utils.translation.get_language_from_request`
4853. `django/utils/translation/__init__.py:269:1` · function · `django.utils.translation.get_language_info`
4854. `django/utils/translation/__init__.py:95:1` · function · `django.utils.translation.gettext`
4855. `django/utils/translation/__init__.py:91:1` · function · `django.utils.translation.gettext_noop`
4856. `django/utils/translation/__init__.py:99:1` · function · `django.utils.translation.ngettext`
4857. `django/utils/translation/__init__.py:171:1` · function · `django.utils.translation.ngettext_lazy`
4858. `django/utils/translation/__init__.py:107:1` · function · `django.utils.translation.npgettext`
4859. `django/utils/translation/__init__.py:175:1` · function · `django.utils.translation.npgettext_lazy`
4860. `django/utils/translation/__init__.py:103:1` · function · `django.utils.translation.pgettext`
4861. `django/utils/translation/__init__.py:222:1` · function · `django.utils.translation.to_language`
4862. `django/utils/translation/__init__.py:231:1` · function · `django.utils.translation.to_locale`
4863. `django/utils/translation/__init__.py:190:5` · method · `django.utils.translation.override.__init__`
4864. `django/utils/translation/template.py:14:1` · function · `django.utils.translation.template.blankout`
4865. `django/utils/translation/template.py:39:1` · function · `django.utils.translation.template.templatize`
4866. `django/utils/translation/trans_null.py:32:1` · function · `django.utils.translation.trans_null.activate`
4867. `django/utils/translation/trans_null.py:51:1` · function · `django.utils.translation.trans_null.check_for_language`
4868. `django/utils/translation/trans_null.py:36:1` · function · `django.utils.translation.trans_null.deactivate`
4869. `django/utils/translation/trans_null.py:43:1` · function · `django.utils.translation.trans_null.get_language`
4870. `django/utils/translation/trans_null.py:47:1` · function · `django.utils.translation.trans_null.get_language_bidi`
4871. `django/utils/translation/trans_null.py:59:1` · function · `django.utils.translation.trans_null.get_language_from_path`
4872. `django/utils/translation/trans_null.py:55:1` · function · `django.utils.translation.trans_null.get_language_from_request`
4873. `django/utils/translation/trans_null.py:63:1` · function · `django.utils.translation.trans_null.get_supported_language_variant`
4874. `django/utils/translation/trans_null.py:8:1` · function · `django.utils.translation.trans_null.gettext`
4875. `django/utils/translation/trans_null.py:15:1` · function · `django.utils.translation.trans_null.ngettext`
4876. `django/utils/translation/trans_null.py:28:1` · function · `django.utils.translation.trans_null.npgettext`
4877. `django/utils/translation/trans_null.py:24:1` · function · `django.utils.translation.trans_null.pgettext`
4878. `django/utils/translation/trans_real.py:295:1` · function · `django.utils.translation.trans_real.activate`
4879. `django/utils/translation/trans_real.py:305:1` · function · `django.utils.translation.trans_real.deactivate`
4880. `django/utils/translation/trans_real.py:314:1` · function · `django.utils.translation.trans_real.deactivate_all`
4881. `django/utils/translation/trans_real.py:286:1` · function · `django.utils.translation.trans_real.translation`
4882. `django/utils/translation/trans_real.py:141:5` · method · `django.utils.translation.trans_real.DjangoTranslation.__init__`
4883. `django/utils/translation/trans_real.py:234:5` · method · `django.utils.translation.trans_real.DjangoTranslation._add_fallback`
4884. `django/utils/translation/trans_real.py:212:5` · method · `django.utils.translation.trans_real.DjangoTranslation._add_installed_apps_translations`
4885. `django/utils/translation/trans_real.py:228:5` · method · `django.utils.translation.trans_real.DjangoTranslation._add_local_translations`
4886. `django/utils/translation/trans_real.py:205:5` · method · `django.utils.translation.trans_real.DjangoTranslation._init_translation_catalog`
4887. `django/utils/translation/trans_real.py:190:5` · method · `django.utils.translation.trans_real.DjangoTranslation._new_gnu_trans`
4888. `django/utils/translation/trans_real.py:265:5` · method · `django.utils.translation.trans_real.DjangoTranslation.language`
4889. `django/utils/translation/trans_real.py:251:5` · method · `django.utils.translation.trans_real.DjangoTranslation.merge`
4890. `django/utils/translation/trans_real.py:273:5` · method · `django.utils.translation.trans_real.DjangoTranslation.ngettext`
4891. `django/utils/translation/trans_real.py:269:5` · method · `django.utils.translation.trans_real.DjangoTranslation.to_language`
4892. `django/utils/translation/trans_real.py:79:5` · method · `django.utils.translation.trans_real.TranslationCatalog.__init__`
4893. `django/utils/translation/trans_real.py:113:5` · method · `django.utils.translation.trans_real.TranslationCatalog.get`
4894. `django/utils/translation/trans_real.py:97:5` · method · `django.utils.translation.trans_real.TranslationCatalog.items`
4895. `django/utils/translation/trans_real.py:101:5` · method · `django.utils.translation.trans_real.TranslationCatalog.keys`
4896. `django/utils/translation/trans_real.py:121:5` · method · `django.utils.translation.trans_real.TranslationCatalog.plural`
4897. `django/utils/translation/trans_real.py:105:5` · method · `django.utils.translation.trans_real.TranslationCatalog.update`
4898. `django/utils/tree.py:22:5` · method · `django.utils.tree.Node.__init__`
4899. `django/utils/tree.py:89:5` · method · `django.utils.tree.Node.add`
4900. `django/utils/tree.py:29:5` · classmethod · `django.utils.tree.Node.create`
4901. `django/utils/version.py:56:1` · function · `django.utils.version.get_complete_version`
4902. `django/utils/version.py:70:1` · function · `django.utils.version.get_docs_version`
4903. `django/utils/version.py:49:1` · function · `django.utils.version.get_main_version`
4904. `django/utils/version.py:25:1` · function · `django.utils.version.get_version`
4905. `django/utils/version.py:110:1` · function · `django.utils.version.get_version_tuple`
4906. `django/utils/xmlutils.py:14:5` · method · `django.utils.xmlutils.SimplerXMLGenerator.addQuickElement`
4907. `django/utils/xmlutils.py:23:5` · method · `django.utils.xmlutils.SimplerXMLGenerator.characters`
4908. `django/utils/xmlutils.py:32:5` · method · `django.utils.xmlutils.SimplerXMLGenerator.startElement`
4909. `django/views/csrf.py:12:1` · function · `django.views.csrf.builtin_template_path`
4910. `django/views/debug.py:33:1` · function · `django.views.debug.builtin_template_path`
4911. `django/views/debug.py:98:1` · function · `django.views.debug.get_caller`
4912. `django/views/debug.py:89:1` · function · `django.views.debug.get_exception_reporter_class`
4913. `django/views/debug.py:84:1` · function · `django.views.debug.get_exception_reporter_filter`
4914. `django/views/debug.py:62:1` · function · `django.views.debug.technical_500_response`
4915. `django/views/debug.py:55:5` · method · `django.views.debug.CallableSettingWrapper.__init__`
4916. `django/views/debug.py:321:5` · method · `django.views.debug.ExceptionReporter.__init__`
4917. `django/views/debug.py:333:5` · method · `django.views.debug.ExceptionReporter._get_raw_insecure_uri`
4918. `django/views/debug.py:344:5` · method · `django.views.debug.ExceptionReporter.get_traceback_data`
4919. `django/views/debug.py:424:5` · method · `django.views.debug.ExceptionReporter.get_traceback_html`
4920. `django/views/debug.py:431:5` · method · `django.views.debug.ExceptionReporter.get_traceback_text`
4921. `django/views/debug.py:119:5` · method · `django.views.debug.SafeExceptionReporterFilter.cleanse_setting`
4922. `django/views/debug.py:225:5` · method · `django.views.debug.SafeExceptionReporterFilter.cleanse_special_types`
4923. `django/views/debug.py:184:5` · method · `django.views.debug.SafeExceptionReporterFilter.get_cleansed_multivaluedict`
4924. `django/views/debug.py:198:5` · method · `django.views.debug.SafeExceptionReporterFilter.get_post_parameters`
4925. `django/views/debug.py:167:5` · method · `django.views.debug.SafeExceptionReporterFilter.get_safe_cookies`
4926. `django/views/debug.py:159:5` · method · `django.views.debug.SafeExceptionReporterFilter.get_safe_request_meta`
4927. `django/views/debug.py:148:5` · method · `django.views.debug.SafeExceptionReporterFilter.get_safe_settings`
4928. `django/views/debug.py:239:5` · method · `django.views.debug.SafeExceptionReporterFilter.get_traceback_frame_variables`
4929. `django/views/debug.py:175:5` · method · `django.views.debug.SafeExceptionReporterFilter.is_active`
4930. `django/views/decorators/cache.py:31:1` · function · `django.views.decorators.cache._check_request`
4931. `django/views/decorators/cache.py:63:1` · function · `django.views.decorators.cache.never_cache`
4932. `django/views/decorators/clickjacking.py:6:1` · function · `django.views.decorators.clickjacking.xframe_options_deny`
4933. `django/views/decorators/clickjacking.py:66:1` · function · `django.views.decorators.clickjacking.xframe_options_exempt`
4934. `django/views/decorators/clickjacking.py:36:1` · function · `django.views.decorators.clickjacking.xframe_options_sameorigin`
4935. `django/views/decorators/common.py:6:1` · function · `django.views.decorators.common.no_append_slash`
4936. `django/views/decorators/csrf.py:51:1` · function · `django.views.decorators.csrf.csrf_exempt`
4937. `django/views/decorators/csrf.py:36:5` · method · `django.views.decorators.csrf._EnsureCsrfCookie.process_view`
4938. `django/views/decorators/http.py:83:1` · function · `django.views.decorators.http.condition`
4939. `django/views/decorators/http.py:164:1` · function · `django.views.decorators.http.etag`
4940. `django/views/decorators/http.py:168:1` · function · `django.views.decorators.http.last_modified`
4941. `django/views/decorators/http.py:21:1` · function · `django.views.decorators.http.require_http_methods`
4942. `django/views/generic/base.py:208:5` · method · `django.views.generic.base.TemplateResponseMixin.get_template_names`
4943. `django/views/generic/base.py:180:5` · method · `django.views.generic.base.View._allowed_methods`
4944. `django/views/generic/dates.py:166:5` · method · `django.views.generic.dates.DayMixin._get_current_day`
4945. `django/views/generic/dates.py:158:5` · method · `django.views.generic.dates.DayMixin._get_next_day`
4946. `django/views/generic/dates.py:137:5` · method · `django.views.generic.dates.DayMixin.get_day`
4947. `django/views/generic/dates.py:130:5` · method · `django.views.generic.dates.DayMixin.get_day_format`
4948. `django/views/generic/dates.py:150:5` · method · `django.views.generic.dates.DayMixin.get_next_day`
4949. `django/views/generic/dates.py:154:5` · method · `django.views.generic.dates.DayMixin.get_previous_day`
4950. `django/views/generic/dates.py:119:5` · method · `django.views.generic.dates.MonthMixin._get_current_month`
4951. `django/views/generic/dates.py:105:5` · method · `django.views.generic.dates.MonthMixin._get_next_month`
4952. `django/views/generic/dates.py:84:5` · method · `django.views.generic.dates.MonthMixin.get_month`
4953. `django/views/generic/dates.py:97:5` · method · `django.views.generic.dates.MonthMixin.get_next_month`
4954. `django/views/generic/dates.py:101:5` · method · `django.views.generic.dates.MonthMixin.get_previous_month`
4955. `django/views/generic/dates.py:197:5` · method · `django.views.generic.dates.WeekMixin.get_next_week`
4956. `django/views/generic/dates.py:201:5` · method · `django.views.generic.dates.WeekMixin.get_previous_week`
4957. `django/views/generic/dates.py:184:5` · method · `django.views.generic.dates.WeekMixin.get_week`
4958. `django/views/generic/dates.py:177:5` · method · `django.views.generic.dates.WeekMixin.get_week_format`
4959. `django/views/generic/dates.py:66:5` · method · `django.views.generic.dates.YearMixin._get_current_year`
4960. `django/views/generic/dates.py:55:5` · method · `django.views.generic.dates.YearMixin._get_next_year`
4961. `django/views/generic/dates.py:47:5` · method · `django.views.generic.dates.YearMixin.get_next_year`
4962. `django/views/generic/dates.py:51:5` · method · `django.views.generic.dates.YearMixin.get_previous_year`
4963. `django/views/generic/dates.py:34:5` · method · `django.views.generic.dates.YearMixin.get_year`
4964. `django/views/generic/detail.py:83:5` · method · `django.views.generic.detail.SingleObjectMixin.get_context_object_name`
4965. `django/views/generic/detail.py:21:5` · method · `django.views.generic.detail.SingleObjectMixin.get_object`
4966. `django/views/generic/detail.py:61:5` · method · `django.views.generic.detail.SingleObjectMixin.get_queryset`
4967. `django/views/generic/detail.py:79:5` · method · `django.views.generic.detail.SingleObjectMixin.get_slug_field`
4968. `django/views/generic/detail.py:121:5` · method · `django.views.generic.detail.SingleObjectTemplateResponseMixin.get_template_names`
4969. `django/views/generic/edit.py:262:5` · method · `django.views.generic.edit.BaseDeleteView.form_valid`
4970. `django/views/generic/edit.py:234:5` · method · `django.views.generic.edit.DeletionMixin.get_success_url`
4971. `django/views/generic/edit.py:65:5` · method · `django.views.generic.edit.FormMixin.form_invalid`
4972. `django/views/generic/edit.py:61:5` · method · `django.views.generic.edit.FormMixin.form_valid`
4973. `django/views/generic/edit.py:33:5` · method · `django.views.generic.edit.FormMixin.get_form`
4974. `django/views/generic/edit.py:29:5` · method · `django.views.generic.edit.FormMixin.get_form_class`
4975. `django/views/generic/edit.py:39:5` · method · `django.views.generic.edit.FormMixin.get_form_kwargs`
4976. `django/views/generic/edit.py:21:5` · method · `django.views.generic.edit.FormMixin.get_initial`
4977. `django/views/generic/edit.py:25:5` · method · `django.views.generic.edit.FormMixin.get_prefix`
4978. `django/views/generic/edit.py:55:5` · method · `django.views.generic.edit.FormMixin.get_success_url`
4979. `django/views/generic/edit.py:131:5` · method · `django.views.generic.edit.ModelFormMixin.form_valid`
4980. `django/views/generic/edit.py:81:5` · method · `django.views.generic.edit.ModelFormMixin.get_form_class`
4981. `django/views/generic/edit.py:110:5` · method · `django.views.generic.edit.ModelFormMixin.get_form_kwargs`
4982. `django/views/generic/edit.py:117:5` · method · `django.views.generic.edit.ModelFormMixin.get_success_url`
4983. `django/views/generic/list.py:106:5` · method · `django.views.generic.list.MultipleObjectMixin.get_allow_empty`
4984. `django/views/generic/list.py:113:5` · method · `django.views.generic.list.MultipleObjectMixin.get_context_object_name`
4985. `django/views/generic/list.py:49:5` · method · `django.views.generic.list.MultipleObjectMixin.get_ordering`
4986. `django/views/generic/list.py:81:5` · method · `django.views.generic.list.MultipleObjectMixin.get_paginate_by`
4987. `django/views/generic/list.py:99:5` · method · `django.views.generic.list.MultipleObjectMixin.get_paginate_orphans`
4988. `django/views/generic/list.py:22:5` · method · `django.views.generic.list.MultipleObjectMixin.get_queryset`
4989. `django/views/generic/list.py:53:5` · method · `django.views.generic.list.MultipleObjectMixin.paginate_queryset`
4990. `django/views/generic/list.py:187:5` · method · `django.views.generic.list.MultipleObjectTemplateResponseMixin.get_template_names`
4991. `django/views/i18n.py:20:1` · function · `django.views.i18n.builtin_template_path`
4992. `django/views/i18n.py:77:1` · function · `django.views.i18n.get_formats`
4993. `django/views/i18n.py:30:1` · function · `django.views.i18n.set_language`
4994. `django/views/i18n.py:178:5` · method · `django.views.i18n.JavaScriptCatalog.get_catalog`
4995. `django/views/i18n.py:126:5` · method · `django.views.i18n.JavaScriptCatalog.get_paths`
4996. `django/views/i18n.py:165:5` · method · `django.views.i18n.JavaScriptCatalog.get_plural`
4997. `django/views/static.py:18:1` · function · `django.views.static.builtin_template_path`
4998. `django/views/static.py:71:1` · function · `django.views.static.directory_index`
4999. `django/views/static.py:28:1` · function · `django.views.static.serve`
5000. `django/views/static.py:103:1` · function · `django.views.static.was_modified_since`
