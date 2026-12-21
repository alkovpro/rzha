# Full Linux import diagnostics

The current build target is Debian ARM64, CPython 3.11.2 and Django 5.2.15. Entries 1–137 record the previous target. Each entry records a diagnostic that stopped the full import. A later run progressed past that point. An entry can describe target-specific branch selection, name resolution or runtime support.

## Subprocess and selectors

1. `selectors.PollSelector` at `subprocess.py:243`.
2. Star-import export analysis on the POSIX subprocess path.
3. `math.ceil` in selectors.
4. `sys.flags.optimize` in subprocess.
5. Selection of the POSIX branch around the Windows-only `msvcrt.open_osfhandle`.
6. `grp.getgrnam` in subprocess.
7. `io.TextIOWrapper` in subprocess.
8. `fcntl.fcntl` in subprocess.
9. `sys.__stdout__` in subprocess.
10. The first-class `builtins` module in subprocess.
11. `time.sleep` in subprocess.

## Django utilities, logging and sockets

12. Import of `functools.total_ordering`.
13. Local import of `django.utils.deprecation.RemovedInDjango50Warning`.
14. The builtin `_string` module.
15. `str.capitalize` in the target `string` module.
16. `traceback.print_exception` in logging.
17. `traceback.print_stack` in logging.
18. `io.StringIO` in logging.
19. The `_condition` receiver in `concurrent.futures._base`.
20. First-class iterator `__next__` in `heapq`.
21. The builtin `_socket` module on Linux.
22. Import of `enum.IntFlag` in `socket`.
23. `_convert_` over the socket constants.
24. Rebinding `socket` to the source-defined subclass.
25. Rebinding the imported `getaddrinfo` name to the source function.

## Asyncio and futures

26. `inspect.iscoroutinefunction` in `asyncio.coroutines`.
27. Import of the `_contextvars` extension.
28. `inspect.unwrap` in `asyncio.format_helpers`.
29. `inspect.isfunction` in the same helper.
30. `functools.partialmethod` in the same helper.
31. `traceback.StackSummary.extract` in the same helper.
32. The local `concurrent` receiver in `_set_concurrent_future_state`.
33. Import of `_asyncio.Future` in `asyncio.futures`.
34. Saving the original `Future` class and rebinding the public name to the accelerator.

## SSL, encodings and binary data

35. The guarded `ssl` import and lookup of `ssl.SSLWantReadError` in `asyncio.sslproto`.
36. Import of `enum._simple_enum` for the stdlib’s TLS integer enums.
37. Loading the `_ssl` extension’s target constants.
38. Import of `_ssl._SSLContext`.
39. Import of `_ssl.MemoryBIO`.
40. Import of `_ssl.SSLSession`.
41. Import of `SSLCertVerificationError` with its SSL and value-error ancestry.
42. Import of `_ssl.txt2obj` for OpenSSL object identifiers.
43. Import of `_ssl.RAND_status` and its companion random functions.
44. The pinned Linux `_ssl.RAND_pseudo_bytes` export.
45. `_convert_` over the SSL extension’s constants.
46. The builtin `binascii` dependency of `base64`.
47. The first-class `int.from_bytes` method in the Base32 implementation.
48. `struct.Struct` in the Base85 implementation.
49. `_ssl.get_default_verify_paths` in `ssl`.
50. `os.path.isfile` while choosing the CA file.
51. `super(SSLContext, SSLContext).options.__set__` at `ssl.py:624`.

52. Local import of `time.strptime` in `ssl.cert_time_to_seconds`.

## Typing and asyncio task inspection

53. The `collections.defaultdict` re-export needed by `typing`.
54. The `arg.__origin__` read in `typing._type_check`.
55. The `t.__unpacked__` read in `typing._eval_type`.
56. The slotted `__forward_arg__` attribute in `typing.ForwardRef`.
57. `stdlib_re.Pattern` while constructing the aliases in `typing`.
58. `linecache.checkcache(filename)` in `asyncio.base_tasks._task_print_stack`.
59. `traceback.print_list(extracted_list, file=file)` in the same helper.
60. `traceback.format_exception_only(exc.__class__, exc)` for failed tasks.

## Task scheduling and event loop setup

61. `_asyncio.Task` in `asyncio.tasks`.
62. `inspect.isawaitable` in `asyncio.tasks`.
63. `itertools.zip_longest` in `asyncio.base_events._interleave_addrinfos`.
64. `time.get_clock_info` when reading the monotonic clock resolution.
65. `sys.get_asyncgen_hooks` in `BaseEventLoop.run_forever`.

## Executor imports and compression

66. Attribute lookup for `concurrent.futures.ThreadPoolExecutor` in `asyncio.base_events`. The linker compiles the package’s lazy export hook and follows its function-local relative imports.
67. The guarded `_shutil.rmtree` binding in Debian’s `tempfile` module. The imported source initializes inside the original try block, so its ImportError reaches the fallback.
68. `re.sub` in `fnmatch.translate` for escaping set operators inside a bracket expression.
69. `io.DEFAULT_BUFFER_SIZE` in `_compression`, read from the target interpreter at build time.
70. The `_bz2` extension imported by `bz2`. Incremental compression and decompression use libbz2.
71. `io.BufferedReader` in `BZ2File.__init__`. The reader buffers calls to a raw binary stream.
72. The `_lzma` extension in `lzma.py`. Compiled calls use liblzma for integrity checks and filter metadata.
73. `LZMACompressor` in the star import from `_lzma`. The encoder and decoder support XZ, LZMA-alone, and raw filter chains.
74. `os.path.samestat` in `shutil._samefile`, comparing inode and device.
75. `os.path.samefile` in the same helper, comparing filesystem metadata.
76. The guarded `os.lchmod` read in `shutil.copymode` on Linux. A missing attribute inside its feature check resolves through the runtime module namespace.

77. `os.path.basename` in `shutil`. The native POSIX path split preserves empty tails and the input string or bytes type.

78. The Windows-only `stat.IO_REPARSE_TAG_MOUNT_POINT` read inside the `os.name` guard in `shutil._copytree`. The condition retains its original evaluation order.

## Archive headers, path handling, and multiprocessing

79. `struct.unpack_from` and `sum` in the original `tarfile.calc_chksums`. Signed and unsigned header bytes, padding, offsets and short buffers have native checks.
80. Guarded zlib imports and ZIP CRC calculation using `zlib.crc32` or `binascii.crc32`.
81. POSIX `splitext`, `splitdrive`, `realpath`, `expanduser`, and `relpath` in archive and path dependencies.
82. Target `_imp` metadata, linked `importlib.import_module`, and `importlib.util.cache_from_source`.
83. `operator.attrgetter`, `int.bit_length`, ASCII predicates, Unicode normalization, and regex matching in URL and address helpers.
84. Runtime construction of `functools.lru_cache` wrappers and `io.BytesIO` for archive and path dependencies.
85. The math functions and constants, `filterfalse`, `accumulate`, and `time.perf_counter` imported by `random`.
86. The native `_random.Random` core, including integer seeds, multiword bit draws, and state save/restore.
87. The second `sys as _sys` import in Debian's `tempfile`, the `O_BINARY` module-level feature guard, and the protected read of `os.chflags`.
88. Linux `_multiprocessing` import, target flags and `sem_unlink`. The legacy `atexit._exithandlers` fallback now stays behind the feature check in `multiprocessing.util`.
89. The Linux CPython 3.11 `_posixsubprocess.fork_exec` calling convention used by `spawnv_passfds`. Tests verify descriptor inheritance, wait status and the exec-error pipe.
90. Function-local `from package import child` for source submodules, encountered at `from test import support` in multiprocessing's cleanup routine.

91. Imports from a package that publishes names with `globals().update`, as `multiprocessing` does for `AuthenticationError` and `BufferTooShort`.

92. `from multiprocessing.context import reduction` across a circular dependency. The linker reserves the imported name and publishes the module value when the relative import executes.

## Hashing, authentication and multiprocessing

93. `_hashopenssl.compare_digest` in `hmac`. The native result and exception text match CPython across 49 combinations of strings, bytes, bytearrays and an integer.
94. `_hashopenssl.openssl_sha256` and the digest constructors imported by `hashlib`. The Linux backend supports incremental updates, state copies, fixed-length digests and SHAKE output.
95. The fallback constructors in `_sha1`, `_md5`, `_sha256`, `_sha512`, `_sha3` and `_blake2`. The BLAKE2 differential covers keyed hashing, parameterized trees and block boundaries.
96. The guarded `_hashlib` binding used by `hashlib.__hash_new` and the imported `pbkdf2_hmac` and `scrypt` functions.
97. `_hashopenssl.hmac_new` in `hmac.py`. Native HMAC supports streaming, copying and one-shot digests.
98. `xmlrpclib.dumps` in `multiprocessing.connection`. A function-local import declared global now publishes the module when the import executes.
99. `_winapi.ERROR_BROKEN_PIPE` in the Windows-only implementation of `multiprocessing.connection.wait`. The Linux build selects the POSIX implementation from the target's platform metadata.
100. `signal.__dict__.items()` in `multiprocessing.process`. A source module's dictionary now resolves to its runtime namespace.

101. `doctest.testmod` in `difflib._test`. An import inside a function can look up attributes published later by a module involved in a cycle.
102. `readline.get_completer` in `cmd.Cmd.cmdloop`. Native comparisons cover completer registration and removal, key binding, delimiters, and editing the GNU Readline buffer.
103. `from inspect import CO_GENERATOR, CO_COROUTINE, CO_ASYNC_GENERATOR` in `bdb`. Flag values come from the target interpreter.
104. `Breakpoint.bplist` in `Bdb`. Method bodies can read class bindings declared later in their module.
105. `from opcode import *` in `dis`. The CPython 3.11 adapter materializes the target's opcode tables and export list. Native `stack_effect` matches the target over the opcode range, operand edge cases and all three jump modes.
106. `sys.last_traceback` in `dis.distb`. The lookup observes the live module namespace and raises `AttributeError` until a traceback has been published.

107. `sys.__excepthook__` in `code.InteractiveInterpreter`. The default and active exception hook start with the same identity. Replacing the active hook leaves the saved hook callable.
108. `traceback.format_exception` in `code.showtraceback`. Formatting returns individual lines and handles limit, explicit traceback, chained exceptions and suppression.
109. `os.path.lexists` in `glob`. A dangling symlink and a symlink loop both have directory entries even when following them fails.
110. `object.__setattr__` in `dataclasses._dataclass_setstate`. The wrapper bypasses the instance's override when restoring a field.
111. `re.findall` in `pprint`. Native string matching handles empty matches, multiple groups and unmatched optional groups.

112. Built-in `__repr__` descriptors in `pprint._safe_repr`, including the identity comparisons for `int`, `dict`, `list` and `tuple`.
113. `from token import *` in `tokenize`. The build resolves the target export list and compiles the dictionary comprehension that populates `tok_name` from the module's globals in insertion order.
114. `itertools.permutations` and `itertools.product` used to generate string prefixes. The native iterators consume each input pool once and generate output tuples on demand.
115. `sys.stdin.readline` passed as a callable in `tokenize.main`. Size-limited text reads count characters and binary reads count bytes.
116. `_tokenize.TokenizerIter` in `_generate_tokens_from_c_tokenizer`. Native token tuples were compared with CPython on complete sources for Django's initializer and version module, and the target's `tarfile.py` and `tokenize.py`.

117. `inspect.findsource` in pdb. Source positions for linked functions, methods, classes, frames and modules were checked against CPython.
118. `inspect.getblock` in pdb. The native tokenizer identifies decorated definitions, lambda bodies and trailing indented comments.
119. Importlib bootstrap globals and the recursive import lock, including unbalanced release.
120. BuiltinImporter can call `_imp.create_builtin` and `exec_builtin`. Differential tests cover the sys singleton, unknown names and independent two-phase errno modules. Other dynamically constructed builtin modules still need individual support.
121. Frozen package metadata in `_imp.find_frozen` and `is_frozen_package`, including aliases. Marshalled data retrieval remains unsupported.
122. `sys._stdlib_dir` in importlib, using the target interpreter's configured value.
123. `_imp.get_frozen_object` returns native code descriptors for the target's frozen modules. The Linux test compares filenames, flags, names, first lines and free variables. Execution of marshalled input is outside this implementation.
124. `sys.meta_path` in the bootstrap finder. Dynamic import uses the native program's linked-module finder and supports user-supplied finders. A custom loader test checks circular lookup, cache reuse and rollback after an exception.
125. The frozen importlib bootstrap alias resolves to the target's installed Python source. Both full Linux entries advance into `importlib._bootstrap_external`. Execution of that full module is still unverified.

126. The builtin `_warnings` exports link to the installed `warnings.py` fallback. The package now reaches `marshal`. Compiling the complete standalone warnings implementation still exposes lowering errors.
127. CPython 3.11 `marshal.loads` and `dumps` of native data values. The cross-reader test includes large integers, nested containers, shared lists, sets and malformed input. Marshalled Python code objects and cyclic containers remain outside the supported subset.
128. Method bodies on explicit `object` subclasses now see globals assigned after their class definition, including `_current_process._identity`. Function definitions referenced by earlier functions use a slot populated when the definition executes.
129. `threading._HAVE_THREAD_NATIVE_ID` in multiprocessing. The target's `_thread.get_native_id` selects the installed branch and returns the kernel thread ID on Linux.
130. `_io.FileIO` in the atomic writer. The native raw stream uses the existing descriptor backend, handles binary read/write modes and preserves ownership across borrowed descriptor closes.
131. `_imp._fix_co_filename` in the source loader. Renaming a compiled function updates nested code objects that still share the original filename and leaves independently renamed children alone.
132. Windows registry references in the external bootstrap. Linux selects the installed POSIX branches and defers lookup of an inactive registry global until a Windows-specific method is called.
133. `_imp.source_hash` for the Linux 3.11 target. Native SipHash-1-3 was compared to CPython for four keys and 26 payload lengths each.
134. `sys.dont_write_bytecode` is initialized from the target startup flag. Both Linux entry points subsequently reached `functools.singledispatch` in `importlib.resources._common`.
135. `functools.singledispatch` in `importlib.resources._common.as_file` links with a mutable registry and dispatch by nominal method resolution order. The [dispatch test](../tests/generic_dispatch.py) exercises inherited registrations and fallback.
136. The resource-opening expression in `importlib.resources._legacy` can call a method on the result of `/`. The dispatch test exercises a user-defined path division operator.
137. The external import bootstrap can consult `sys.path_importer_cache` and `sys.path_hooks`. Both 4.2.27 Linux entry points then reach the builtin `_csv` dependency of `importlib.metadata`.

Related stream checks also cover `_io.open_code` and incremental newline decoding across CR/LF chunk boundaries. The explicit registration, marshal, file and bootstrap tests compare with the same target interpreter.

## Django 5.2.15

Both entry points use the installed package from the lockfile. The focused checks compile a separate Rust binary and compare its output with CPython.

138. `LazyObject.__lt__`, `__gt__`, and `__ne__` accept first-class comparison operators. The [proxy test](../tests/django_lazy_operators.py) uses the installed `new_method_proxy` and class assignments, including indexing, mutation, deletion and containment.
139. `SimpleLazyObject.__add__` accepts `operator.add`. Native addition dispatches forward and reflected methods, including a subclass override. The proxy test exercises this alongside built-in addition.
140. `django.utils.module_loading` can import `importlib.util.find_spec`. The [import tests](../tests/linked_imports.py) exercise relative names, cached specifications, package paths, and a custom finder without executing its loader.
141. `importlib.metadata` reaches the installed `csv.py` and links its `_csv` imports. The [CSV tests](../tests/csv_records.py) exercise streaming reads, escaped and quoted fields, dialect registration, writer output, field limits and catchable errors.
142. `email.charset` can access `email.base64mime` and `email.quoprimime` during recursive package linking.
143. `email.header` can use `re.split` with captures. The [email codec tests](../tests/email_codecs.py) include optional captures, Unicode, flags, empty matches and a split limit.
144. `email._parseaddr` can convert a local time tuple with `time.mktime`. The [time tests](../tests/native_time.py) cover timezone transitions, normalized dates, and the valid Unix timestamp -1.
145. `email.message` can decode uuencoded payload lines with `binascii.a2b_uu`. Tests cover lengths 0–45, both zero encodings, short lines and malformed input.
146. `email.generator` can format the envelope date with `time.ctime`. Native output was compared under UTC and a daylight-saving timezone.

147. `email.contentmanager` can bind `email.message.Message` during a circular dotted import. The linked-import test exercises a handler registered against a class defined after the local import was linked.
148. `email.contentmanager.set_bytes_content` reaches `binascii.b2a_qp`. The email codec checks compare quoted-printable encoding and decoding, header and binary modes, mixed newline styles and line wrapping.
149. `importlib.abc` can inspect `exc.name` in its guarded import of the frozen bootstrap module. The handler test checks a failure in a dotted module initializer and the name on a missing submodule error.

150. `importlib.metadata.Sectioned.read` links the `str.strip` descriptor. The [iterator checks](../tests/generic_dispatch.py) exercise it through lazy map and filter, including multiple input iterables and a predicate that raises an exception.

151. `importlib.metadata.Distribution._read_files_egginfo` passes a bound string-literal `format` method to `map`. The iterator test compares the resulting quoted filenames with CPython.

152. The bare `import os.path` in `pkgutil` binds the root `os` module on the Linux target. Both entry points next reached `importlib.util.spec_from_loader`.

153. `pkgutil._get_spec` links `importlib.util.spec_from_loader`. The linked-import test checks loader origin, filename, package search paths and parent.
154. `pkgutil.read_code` links `importlib.util.MAGIC_NUMBER` using the target interpreter's four bytes.
155. `pkgutil.read_code` links `marshal.load`. The native data-record tests check consecutive reads, trailing bytes and premature EOF. Loading Python code objects remains unsupported.
156. `pkgutil._iter_file_finder_modules` links `inspect.getmodulename`. The native inspection test checks suffixes for the target platform, dotted names and unrecognized files.

157. `pkgutil.ImpImporter.find_module` reads the module global assigned inside `_import_imp`. The native test checks a read before assignment and another after a function publishes the module.

158. `platform.libc_ver` can read `sys.executable`. Linked programs initialize it to their own executable path. The Linux test checks it against the path of the binary it launched.

159. `platform.win32_edition` links the nested `winreg` and `_winreg` fallback containing `OpenKeyEx`. Native execution checks that missing imports reach the handler and that a fallback supplied through `sys.modules` reaches the success branch.

160. `platform._java_getprop` links `from java.lang import System`. Missing roots are resolved when the function runs. The linked-import test compares missing, cached and dotted imports with CPython.

161. `platform._sys_version` can unpack the target’s `sys._git` tuple. The test also exercises the guarded lookup of `_mercurial`, which is absent on this Linux target.

162. `sysconfig._getuserbase` links `sys._framework`. The target metadata test compares install prefixes, ABI and platform directory fields with the CPython used for the build.

163. `sysconfig.get_config_vars` links the guarded `sys.winver.replace()` call. The native comparison exercises the `AttributeError` fallback on Linux.

164. `_bootsubprocess.Popen.wait` links `os._exit` through the target `os.py`’s explicit private re-export from `posix`. Both full builds advanced into `pydoc`.

165. `pydoc._findclass` links `inspect.isclass`. Native execution agrees with CPython for user classes, built-in types, functions, bound methods, modules and instances.

166. `pydoc._finddoc` links `inspect.isbuiltin`. The native comparison distinguishes built-in callables and bound list methods from user functions, Python methods and types.

167. `pydoc._finddoc` links `inspect.ismethoddescriptor` and the related member and data descriptor predicates.

168. `pydoc._getowndoc` links an explicit `object.__getattribute__` call. Both entry points next reached `inspect.cleandoc`.

169. `pydoc._getdoc` links `inspect.cleandoc`. The compiled Linux cases match CPython on empty and whitespace-only strings, mixed indentation, Unicode text, tabs, carriage returns and trailing blank lines.

170. `pydoc.getdoc` links `inspect.getcomments`. The Linux comparison covers module headers, comments preceding a class and method, unindented functions, and objects without source.

171. `pydoc.isdata` links `inspect.isroutine`. The comparison covers Python functions, bound methods, builtins, descriptors, and method wrappers.

172. `pydoc.isdata` links `inspect.istraceback` and `inspect.iscode`. The test distinguishes an exception, its live traceback, a function and its code object.

173. `pydoc.allmethods` links `inspect.getmembers`. Native comparisons cover sorting and duplicate names from a custom `__dir__`, descriptor access, missing names, inherited type inspection and module predicates.

174. `pydoc` links `inspect.classify_class_attrs`. The native test checks inherited attributes, properties, static and class methods, defining classes, tuple unpacking, and named record fields.

175. `pydoc.importfile` links `importlib.util.spec_from_file_location`. Native tests compare explicit loaders, automatic suffix selection, package paths, and unknown extensions. Default loaders execute only modules linked into the binary.

176. `pydoc` links `inspect.getabsfile`. Native comparisons verify absolute source paths and defining modules for linked modules, classes, functions, methods, code and frames.

177. `pydoc.HTMLDoc` can store a method bound to an earlier class-body variable (`_repr_instance.repr`). A native test calls the alias through a different instance and checks the original receiver.

178. `pydoc` links `inspect.getclasstree`. The native run compares nested, sorted trees for a diamond hierarchy, repeated input and both `unique` settings.

179. `pydoc` links `inspect.isasyncgenfunction`. The native comparison checks the distinction between ordinary coroutines and async generators, awaits a coroutine inside a generator, yields twice, and catches exhaustion.

180. `pdb` can save, replace, and restore `sys.displayhook`. A native comparison checks the default hook, `None`, `builtins._`, and importing the rebound hook.

181. `pdb` links `sys.call_tracing`. The Linux trace-hook fixture matches CPython 3.11 for call results, argument validation, and trace events both inside and outside a callback.

182. `pdb` links `os.path.isabs` through the POSIX adapter. Native tests cover relative paths, POSIX roots, byte paths, a path-like object and invalid input.

183. `pdb._run` can import the running entry module as `__main__`. The compiled fixture reads an early value during a circular import and a later value after initialization, and verifies identity with `sys.modules['__main__']`.

184. `importlib._bootstrap_external` links `_imp.create_dynamic` and `_imp.exec_dynamic`. The Linux differential test loads the linked `_contextvars` replacement into two distinct modules and checks the creation and execution phases. Other shared libraries still require their own native replacement.

185. `pydoc` links `inspect.getattr_static`. Native tests retrieve properties and static methods without invoking them, inspect instance and module attributes, and check missing attributes and explicit defaults.

186. `pydoc` can pass the unbound `str.lower` method as a sort key. The native comparison checks stable ordering with equal keys and non-ASCII text.

187. `pydoc` links `type.__subclasses__(object)`. Native tests compare the target's ordered builtin classes and the direct subclasses of compiled classes, including multiple inheritance.

188. `pydoc.Helper.__repr__` links `inspect.stack`. A native comparison checks caller order, frame identity through its code, tuple fields, context sizes 0/1/3, and line and column ranges for a multiline call.

189. `pydoc.Helper` can import `pydoc_data.topics` inside a protected function branch. Native tests verify package and child initialization order, alias identity, and repeated and untaken imports.

190. The target's `from enum import StrEnum` in `http` now resolves. A native test verifies scalar string enums, aliases, type relationships, text operations and dictionary lookup. This check covers scalar declarations, while `HTTPMethod` also defines its own constructor and representation.

191. `http.client.HTTPConnection._is_textIO` can use `io.TextIOBase`. The native test checks text versus binary streams, subclass relationships, abstract stream properties and unsupported reads.

192. `socketserver` links `traceback.print_exc`. The native fixture compares output during and outside an exception handler, with explicit file and limit, and checks `format_exc`.

193. `webbrowser` links `pwd.getpwuid`, backed by the target's account database. The Linux fixture compares name and numeric lookups and missing or out-of-range UIDs, including the current process UID.

194. `unittest.util` imports `os.path.commonprefix`. Native tests compare Unicode strings, bytes, path-like objects, list and tuple components, empty input, and mixed-type errors.

195. `unittest.result` links `traceback.TracebackException`. A native test compares ordinary exception snapshots, captured locals and formatted output after the handler exits. Exception-group formatting is still outside this implementation.

196. `unittest.case` links `traceback.clear_frames`. The native fixture verifies an executing handler keeps its locals while the completed inner frame releases them.

197. `unittest.loader` links `functools.cmp_to_key`. Native tests cover comparator-driven sorting, all six comparisons, mutable wrapped objects and invalid comparison operands.

198. Function-local `import os.path` in `unittest.load_tests` resolves the Linux `posixpath` alias. Both full probes advance. Focused native tests check module registry identity and conditional and unconditional aliased imports.

199. `unittest.async_case` can refer to a future `asyncio.Runner` star re-export through a circular import. The native fixture checks that the target class is unavailable before the star import executes and is the provider's original class afterward.

200. `unittest.main` can publish the callable imported from its same-named submodule. The Linux fixture verifies package and aliased imports return the exported class, while `sys.modules` retains the submodule.

201. `multiprocessing.reduction` can register `type(int.__add__)` and `type(list.append)`. Native tests recover both descriptors from their owner and name, call them, and verify the integer descriptor returns `NotImplemented` for a float.

202. `multiprocessing.managers` links the target `array` module. The Linux native fixture compares every target typecode, file-descriptor byte layout, simple slicing, bounds on integer conversion, misaligned input, and `struct.unpack_from` on an array.

203. `multiprocessing.managers` can import `get_spawning_popen` from the partially linked context module. A function reached by a local import reads the exported callable when the import executes. The linked-import fixture checks an aliased import in this cycle.

204. `multiprocessing.pool` resolves `queue.Empty` and the target's `_queue.SimpleQueue`. Native FIFO and empty-queue tests cover nonblocking reads, timed expiry, negative timeouts, and the imported-class `is None` fallback.

205. `multiprocessing.synchronize` imports the target `SemLock.SEM_VALUE_MAX` and semaphore type. A generated executable opens a CPython-created POSIX semaphore by name, takes it, and unlinks it. The parent observes the acquisition. Linux tests also cover timed expiry, recursive ownership, and rebuilding an inherited handle.

206. Methods can read attributes of an object published later by a module in an import cycle, including `context._default_context.get_context()`. A Linux differential test calls a method through the late-bound object.

207. Qualified fields guarded by `sys.platform` comparisons are looked up when the branch runs. `multiprocessing.spawn` passes its Windows-only `reduction.duplicate` reference on Linux. Native fixtures cover a skipped lookup and `AttributeError` on an entered branch.

208. `multiprocessing.spawn` links `reduction.pickle.load` to the target stdlib's pure-Python pickle implementation. Both graph walks advance past this reference. Native pickle round-trip execution is still unverified, and this fallback does not expose protocol 5 out-of-band buffers.

209. `multiprocessing.process.ORIGINAL_DIR` is published after the module-level `try` assigns the working directory or its `except` assigns `None`. Linux native tests cover both outcomes and importing the resulting fields.

210. `multiprocessing.resource_tracker` loads `_multiprocessing.sem_unlink` and `_posixshmem.shm_unlink` inside its POSIX branch. A native Linux test creates and unlinks a shared-memory object, while CPython verifies that its open descriptor survives unlink and its name disappears.

211. `multiprocessing.synchronize` can look up `context.assert_spawning` through a partially initialized module. The linked-import test verifies a later function is absent during initialization and callable after its definition executes.

212. `multiprocessing.heap` now links `mmap.PAGESIZE` and the native `mmap` type. Linux comparisons cover anonymous, file-backed, read-only, and copy-on-write mappings, shared writes observed through the original file descriptor, nonzero offsets, slicing, flush, and close.

The locally generated reports `out/linux-django-import/report.json` and `out/linux-django-hello/report.json` record the first remaining diagnostic for each entry point. The resolver's total unresolved-import count also includes platform-conditional imports.

Native comparisons are in [tar headers](../tests/tarfile_headers.py), [linked imports](../tests/linked_imports.py), [URL components](../tests/url_components.py), [path selectors](../tests/path_selectors.py), [random primitives](../tests/random_primitives.py), [native hashes and HMAC](../tests/hash_backend.py), and [multiprocessing extensions](../tests/multiprocessing_extension.py).
