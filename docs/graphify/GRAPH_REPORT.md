# Graph Report - Code-Prüfer  (2026-12-13)

## Corpus Check
- 157 files · ~292,059 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 25 file(s) not represented in the graph (top: .jsonl 13, (none) 5, .css 2)

## Summary
- 4577 nodes · 10994 edges · 176 communities (155 shown, 21 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 709 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- pipeline.rs
- docker.rs
- .new
- template.rs
- sources_import.rs
- images.rs
- llama.rs
- docker_integration.rs
- pdf_guard.rs
- podman_setup.rs
- runner/mod.rs
- api.ts
- Output
- generate
- LanguageConfig
- eta.rs
- ocr_fix.rs
- DocsError
- variation.rs
- compare.rs
- lib.rs
- prompts.rs
- models.rs
- prepare.rs
- multi_file.rs
- RunnerError
- AiError
- engine.rs
- deploy
- cleanup.rs
- CodeEditor.tsx
- pdf.rs
- win.rs
- prompt_tolerance.rs
- picker.rs
- monitor
- steps
- Änderungsprotokoll
- package.json
- api_task.rs
- check_scenarios
- build-site.mjs
- SettingsDialog.tsx
- probe_loop
- status
- ai_integration.rs
- app_update.rs
- layout.rs
- podman_path
- java.rs
- StepOutput
- mac.rs
- release
- mockBackend.ts
- check
- Stored
- steps
- all_steps_share_the_same_prefix
- applog.rs
- import_for
- worker.rs
- api_tests.rs
- ai/mod.rs
- ki_bench.rs
- super
- ocr/mod.rs
- ensure_running_with
- run
- CatalogModel
- steps
- OcrFixPanel.tsx
- Instance
- steps
- Code-Prüfer
- limits.rs
- no_input.rs
- steps
- docs_worker.rs
- docker_detect.rs
- sources.rs
- project.rs
- proc_guard.rs
- Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker
- images
- env
- with
- ResultsPanel.tsx
- run_check
- 6. Bausteine
- ModelSetup.tsx
- start_locked
- signpath-stage.mjs
- TestCaseEditor.tsx
- supervise
- build-site.test.mjs
- AiPanel.tsx
- solution_messages
- compilerOptions
- py_loader.py
- Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)
- updater.mjs
- docx.rs
- python.rs
- image_bundle.rs
- env
- api_hints.rs
- with_recovery
- evaluate.py
- App-Updater
- site-screenshots.mjs
- CONTRIBUTING.md
- Einrichtung – Schritt für Schritt
- Sandbox
- StepOutput
- repair_with
- tauri.conf.json
- Event
- Warum warnt Windows bzw. macOS beim Installieren?
- ApiReference
- react
- check-site-links.mjs
- RuntimeFault
- MockLlm
- bundle
- steps
- classify
- WireError
- updates
- env
- bundle-windows
- pr
- outputs
- run
- outputs
- download_and_install
- .value
- catalog
- TestStatus
- resources
- Failure
- resources
- run_solution
- KI-Benchmark
- default.json
- part_set
- prompts_contain_task_and_rules
- MockSession
- artifact-manifest.sh
- export-image-archives.sh
- numbers_match
- Reference
- pin-models.sh
- release-stage.sh
- Role
- StartFailure
- ConfidenceLevel
- language_rules
- VariationState
- fetch-llama-server.sh
- fetch-podman-installer.sh
- fetch-model.sh
- ApiKind
- Privacy Policy.md
- check-version-unreleased.sh
- install-signer.sh
- pr-head-check.sh
- release-notes.sh
- signpath-round.sh
- InFlight<'_, P>
- code-pruefer

## God Nodes (most connected - your core abstractions)
1. `AiError` - 163 edges
2. `generate()` - 112 edges
3. `RunnerError` - 90 edges
4. `LanguageConfig` - 69 edges
5. `App()` - 62 edges
6. `ChatRequest` - 60 edges
7. `DocsError` - 60 edges
8. `generate_with()` - 52 edges
9. `req()` - 49 edges
10. `scripted()` - 41 edges

## Surprising Connections (you probably didn't know these)
- `10. Release-Workflow` --references--> `release()`  [INFERRED]
  CONTRIBUTING.md → scripts/build-site.test.mjs
- `7. Erster echter Release` --references--> `release()`  [INFERRED]
  docs/RELEASE_SIGNING.md → scripts/build-site.test.mjs
- `Fehlerbilder` --references--> `release()`  [INFERRED]
  docs/RELEASE_SIGNING.md → scripts/build-site.test.mjs
- `2. GitHub einrichten` --references--> `release()`  [INFERRED]
  docs/UPDATER.md → scripts/build-site.test.mjs
- `Release-Workflow` --references--> `release()`  [INFERRED]
  docs/UPDATER.md → scripts/build-site.test.mjs

## Import Cycles
- 1-file cycle: `src-tauri/src/proc_guard.rs -> src-tauri/src/proc_guard.rs`
- 2-file cycle: `src-tauri/src/runner/languages.rs -> src-tauri/src/runner/project.rs -> src-tauri/src/runner/languages.rs`
- 2-file cycle: `src-tauri/src/runner/docker.rs -> src-tauri/src/runner/mod.rs -> src-tauri/src/runner/docker.rs`
- 2-file cycle: `src-tauri/src/runner/mod.rs -> src-tauri/src/runner/project.rs -> src-tauri/src/runner/mod.rs`

## Communities (176 total, 21 thin omitted)

### Community 0 - "pipeline.rs"
Cohesion: 0.02
Nodes (127): AnswerFn, API_TASK_REASON, as_stdin(), cap_for_method_demo(), CHARS_PER_TOKEN, CHECK_SECONDS, clean_inputs(), close_enough() (+119 more)

### Community 1 - "docker.rs"
Cohesion: 0.03
Nodes (79): discovered_podman_host(), shutdown_background(), active(), at_most_three_sandboxes_at_once(), AttemptError, Timeout, Unreachable, candidate_hosts() (+71 more)

### Community 2 - ".new"
Cohesion: 0.09
Nodes (96): api_model(), block_on(), blocks(), cancel_while_solutions_are_written(), cancellation_stops_the_flow(), class_task_gets_test_programs(), class_task_in_a_language_without_test_programs_is_reported(), class_task_repairs_every_failed_solution() (+88 more)

### Community 3 - "template.rs"
Cohesion: 0.06
Nodes (86): runtime_fault_texts(), templates_contradicting_an_example_are_dropped(), accept_templates(), block_template(), check_output(), compatible(), contains_token(), Declared (+78 more)

### Community 4 - "sources_import.rs"
Cohesion: 0.06
Nodes (70): BUILD_DIRS, choose_language(), Class, BuildDir, Ignore, Skip, Source, classify() (+62 more)

### Community 5 - "images.rs"
Cohesion: 0.07
Nodes (61): engine_arch(), ImageIdentity, arch_mapping(), archive_path(), archive_path_selection(), ArchiveDigests, bundle_dir(), BUNDLE_DIR (+53 more)

### Community 6 - "llama.rs"
Cohesion: 0.04
Nodes (70): API_KEY_ENV, api_key_in_environment_and_foreign_llama_variables_removed(), api_keys_are_random_hex(), args_for_log(), batch_thread_count(), batch_threads_are_the_physical_cores(), CACHE_RAM_MIB, ChatTemplate (+62 more)

### Community 7 - "docker_integration.rs"
Cohesion: 0.07
Nodes (64): environment, needs, outputs, runs-on, strategy, strategy, arch, file_arch (+56 more)

### Community 8 - "pdf_guard.rs"
Cohesion: 0.07
Nodes (58): account(), ascii85(), bomb_pdf(), Bounded, bounded_decoders(), check(), check_document(), check_raw() (+50 more)

### Community 9 - "podman_setup.rs"
Cohesion: 0.05
Nodes (65): bundled_installer(), cli_exit_code(), cli_exit_codes(), decode_wsl_output(), elevated_script(), elevated_script_checks_the_copy_and_installs_for_all_users(), encode_ps(), EXIT_BAD_HASH (+57 more)

### Community 10 - "runner/mod.rs"
Cohesion: 0.08
Nodes (56): ends_with_newline(), STDIN_FILE, ai_prompt_tolerance_respects_forbidden_newline(), ai_template_check_uses_cleaned_output(), ai_test_tolerates_prompt(), apply_template_check(), apply_template_check_to(), bad_files_are_rejected_before_engine_access() (+48 more)

### Community 11 - "api.ts"
Cohesion: 0.07
Nodes (62): acknowledgeEngineNotice(), aiStatus(), applyVariation(), cancelVariations(), checkForUpdate(), checkVariations(), ConfidenceLevel, DiffKind (+54 more)

### Community 12 - "Output"
Cohesion: 0.07
Nodes (18): cancellable(), CompileOutcome, Connection, Counters, engine_progress_text(), ExecInner, Executor, MockExec (+10 more)

### Community 13 - "generate"
Cohesion: 0.08
Nodes (37): ChatMessage, api_task_result(), Attempt, Attempt<S>, chars(), close_all(), compiler_text(), first_fatal() (+29 more)

### Community 14 - "LanguageConfig"
Cohesion: 0.07
Nodes (45): list_languages(), DEV_OVERRIDES, EntryError, EntryPoint, FILE_PLACEHOLDER, FILES_PLACEHOLDER, fixed_entry(), get() (+37 more)

### Community 15 - "eta.rs"
Cohesion: 0.07
Nodes (40): answers_of_one_request_are_combined(), BLEND_TOKENS, covered_seconds(), default_speeds(), defaults_are_the_slow_assumption(), eta_range(), EtaRange, format_range() (+32 more)

### Community 16 - "ocr_fix.rs"
Cohesion: 0.07
Nodes (49): added_lines_and_content_are_rejected(), Answer, apply_fixes(), check(), confusable(), CONFUSABLE, edit_distance(), edit_distance_counts_characters() (+41 more)

### Community 17 - "DocsError"
Cohesion: 0.07
Nodes (46): data_url(), detect(), detect_checks_extension_and_content(), DocsError, Invalid, Mismatch, OcrUnavailable, Read (+38 more)

### Community 18 - "variation.rs"
Cohesion: 0.06
Nodes (51): assignment_target(), ch(), Change, code_mask(), collapse_ws(), describe(), explain_messages(), EXPLAIN_SYSTEM (+43 more)

### Community 19 - "compare.rs"
Cohesion: 0.06
Nodes (39): capped_buffer_cut_utf8_is_lossy_not_panicking(), capped_buffer_exact_limit_not_truncated(), capped_buffer_truncates(), CappedBuffer, CompareMode, Float, Lines, Tokens (+31 more)

### Community 20 - "lib.rs"
Cohesion: 0.05
Nodes (30): log_dir(), start(), AI_EVENT, ai_status(), check_for_update(), check_variations(), delete_model(), docker_status() (+22 more)

### Community 21 - "prompts.rs"
Cohesion: 0.05
Nodes (52): API_SOLUTION_RULES, Block, class_name_from_task(), class_name_from_task_sheet(), CODE_STOP, COMMON_SYSTEM, extract_blocks(), extract_code() (+44 more)

### Community 22 - "models.rs"
Cohesion: 0.06
Nodes (42): ai_available(), AiStatus, CATALOG, CATALOG_JSON, CHUNK, CONFIG_DIR, CONFIG_FILE, CONFIG_LOCK (+34 more)

### Community 23 - "prepare.rs"
Cohesion: 0.07
Nodes (41): BORDER_COLUMN_SHARE, border_columns(), choose_scale(), content_bounds(), content_bounds_crop_with_margin(), CONTENT_THRESHOLD, contrast_is_stretched(), CROP_MARGIN (+33 more)

### Community 24 - "multi_file.rs"
Cohesion: 0.07
Nodes (48): bare_word(), blocks_closed(), closed_blocks(), expected_files(), extract_files(), ExtractedFiles, file_blocks(), file_name() (+40 more)

### Community 25 - "RunnerError"
Cohesion: 0.09
Nodes (34): prepare_images(), connect(), remove_orphans(), check_limits(), collect_outputs(), CollectedOutputs, compile_in_sandbox(), Compiled (+26 more)

### Community 26 - "AiError"
Cohesion: 0.10
Nodes (25): ChatRequest, ChatResponse, client_restarts_once_and_repeats_the_step(), client_without_restart_reports_the_fault(), endpoint(), fake_server(), Llm, plain_request() (+17 more)

### Community 27 - "engine.rs"
Cohesion: 0.06
Nodes (40): CONFIG_DIR, CONFIG_FILE, ConfigFile, CREATE_NO_WINDOW, DEFAULT_MACHINE, DOWNLOAD_URL, ENGINE_NAME, FAST (+32 more)

### Community 28 - "deploy"
Cohesion: 0.05
Nodes (43): if, name, permissions, runs-on, steps, concurrency, cancel-in-progress, group (+35 more)

### Community 29 - "cleanup.rs"
Cohesion: 0.11
Nodes (38): app_repos_are_own_registry(), broken_tags_kept(), classify(), CleanupReport, core(), current_with_pre_release(), dev_and_foreign_never_removed(), higher_versions_kept() (+30 more)

### Community 30 - "CodeEditor.tsx"
Cohesion: 0.10
Nodes (39): JAVA, PY, LanguageInfo, SourceFile, SourcePickKind, SourcesInfo, clamp(), CodeEditor() (+31 more)

### Community 31 - "pdf.rs"
Cohesion: 0.09
Nodes (25): MAX_PAGES, damaged(), extract(), gaps_inside_a_string_become_spaces(), garbage_gives_german_error(), guard_enabled(), guarded(), hostile_pdfs_are_rejected_before_extraction() (+17 more)

### Community 32 - "win.rs"
Cohesion: 0.09
Nodes (15): Apartment, bytes_from_stream(), decode(), engine(), LANGUAGE_HINT, load_pdf(), max_dimension(), max_image_dimension() (+7 more)

### Community 33 - "prompt_tolerance.rs"
Cohesion: 0.11
Nodes (39): analyze(), budget_counts_tokens(), exact_lines_mode(), has_result_stem(), INF, is_keyword_line(), is_prompt_fragment(), java_print_prompts_before_scanner() (+31 more)

### Community 34 - "picker.rs"
Cohesion: 0.10
Nodes (29): import_sources(), pick_files(), dialog_filters(), dialog_spec(), drops_never_push_out_other_selections(), Entry, MAX_ENTRIES, MAX_SOURCE_ENTRIES (+21 more)

### Community 35 - "monitor"
Cohesion: 0.08
Nodes (33): classify(), crash_explanations(), exit(), exit_status_beats_hang_verdict_beats_transport_error(), ExitInfo, ExitReason, Hung, Natural (+25 more)

### Community 36 - "steps"
Cohesion: 0.05
Nodes (37): permissions, runs-on, steps, strategy, concurrency, cancel-in-progress, group, ACTOR (+29 more)

### Community 37 - "Änderungsprotokoll"
Cohesion: 0.05
Nodes (37): [1.0.0] - 2026-11-03, [1.0.1] - 2026-11-04, [1.0.2] - 2026-11-06, [1.0.3] - 2026-11-07, [1.1.0] - 2026-11-16, [1.1.1] - 2026-11-16, [1.1.2] - 2026-11-26, [1.2.0] - 2026-12-08 (+29 more)

### Community 38 - "package.json"
Cohesion: 0.07
Nodes (35): devDependencies, marked@18.4.0, @tauri-apps/cli@2.12.6, @types/node@26.6.11, @types/react@19.3.3, @types/react-dom@19.3.0, typescript@7.0.2, vite@8.4.0 (+27 more)

### Community 39 - "api_task.rs"
Cohesion: 0.10
Nodes (36): api_class_name(), api_task_kind(), BACKWARDS, backwards_is_a_method_demo_task(), backwards_is_a_program(), bank_account_is_class_only(), benchmark_tasks_keep_their_kind(), class_and_io_tasks_are_no_method_demo_tasks() (+28 more)

### Community 40 - "check_scenarios"
Cohesion: 0.14
Nodes (19): ask(), check(), check_inner(), check_inputs(), check_scenarios(), Ctx, explain_schema(), json_request() (+11 more)

### Community 41 - "build-site.mjs"
Cohesion: 0.11
Nodes (33): ALLOWED_SCHEMES, ASSET_PATTERNS, breadcrumbJsonLd(), build(), checkSitemapText(), DOC_BY_SRC, docBody(), DOCS (+25 more)

### Community 42 - "SettingsDialog.tsx"
Cohesion: 0.11
Nodes (30): DockerStatus, ENGINE_NAME, EngineChoice, PodmanOutdated, UpdateInfo, UpdateInterval, EngineNotices(), EngineSettings() (+22 more)

### Community 43 - "probe_loop"
Cohesion: 0.10
Nodes (28): at(), Endpoint, FAST, HealthTracker, http_hang_needs_120_s_and_4_failed_probes(), identity_check_needs_our_alias(), inference_hang_only_while_busy(), is_our_server() (+20 more)

### Community 44 - "status"
Cohesion: 0.16
Nodes (32): AiConfig, config_dir(), config_roundtrip_and_tolerance(), delete(), file_len(), import_for_unpinned_entry_attributes_unverified_files(), imported_path(), ImportedModel (+24 more)

### Community 45 - "ai_integration.rs"
Cohesion: 0.12
Nodes (22): cli(), engine_running(), kill_server_later(), killed_runtime_is_restarted_once_per_step(), llama_server_answers_with_json_schema(), llama_server_hardening(), local(), model() (+14 more)

### Community 46 - "app_update.rs"
Cohesion: 0.08
Nodes (20): check_error_text(), CHECK_LOCK, CHECK_TIMEOUT, clean_notes(), CONFIG_DIR, CONFIG_FILE, CONFIGURED, configured() (+12 more)

### Community 47 - "layout.rs"
Cohesion: 0.13
Nodes (27): CW, empty_input_gives_empty_text(), group_lines(), INDENT_CLUSTER_CHARS, indentations(), LH, Line, lower_quartile() (+19 more)

### Community 48 - "podman_path"
Cohesion: 0.11
Nodes (23): ensure_podman_pipe(), failed_commands_are_described(), launch(), machine_selection_prefers_default(), output_detail(), pick_machine(), podman_info_summary(), podman_path() (+15 more)

### Community 49 - "java.rs"
Cohesion: 0.15
Nodes (30): accepts_parameter_variants(), analyze(), choose_main(), DEFAULT_CLASS, finds_main_in_any_class(), folder(), has(), ignores_comments_and_strings() (+22 more)

### Community 50 - "StepOutput"
Cohesion: 0.12
Nodes (28): all_crash_input_is_invalid_not_dropped(), Alternative, alternatives(), alternatives_list_the_minority_outputs(), fits_templates(), GeneratedTest, ignored_samples(), ignoring_input() (+20 more)

### Community 51 - "mac.rs"
Cohesion: 0.10
Nodes (11): load_pdf(), pdf_error(), recognize_data(), recognize_pdf_pages(), render_page(), render_pdf_preview(), restore(), SCALE (+3 more)

### Community 52 - "release"
Cohesion: 0.09
Nodes (31): Code signing policy, Release process, Team roles, What is signed, Abbruch nach der Abnahme, Ablauf, Abnehmen oder ablehnen, Grenzen (+23 more)

### Community 53 - "mockBackend.ts"
Cohesion: 0.08
Nodes (27): dependencies, monaco-editor@0.58.0, @monaco-editor/react@4.7.0, react@19.3.1, react-dom@19.3.1, @tauri-apps/api@2.12.5, @tauri-apps/plugin-opener@2.7.3, monaco-editor (+19 more)

### Community 54 - "check"
Cohesion: 0.10
Nodes (27): Walker, Availability, Available, availability(), NotConfigured, Portable, check(), due_rules() (+19 more)

### Community 55 - "Stored"
Cohesion: 0.10
Nodes (28): acknowledge_migration(), choice_serializes_for_frontend(), ChoiceSource, Config, Default, Registry, config_dir(), config_file_roundtrip() (+20 more)

### Community 56 - "steps"
Cohesion: 0.08
Nodes (29): concurrency, cancel-in-progress, group, runs-on, steps, jobs, frontend, rust (+21 more)

### Community 57 - "all_steps_share_the_same_prefix"
Cohesion: 0.12
Nodes (27): FileLayout, all_steps_share_the_same_prefix(), api_context_lines(), api_language_rules(), api_multi_language_rules(), api_multi_solution_messages(), api_prompts_name_class_and_signatures(), api_solution_messages() (+19 more)

### Community 58 - "applog.rs"
Cohesion: 0.12
Nodes (19): DIR, FILE, FILE_NAME, file_rotates_and_keeps_one_old_generation(), home_dir(), init(), log_file(), MAX_BYTES (+11 more)

### Community 59 - "import_for"
Cohesion: 0.16
Nodes (23): shutdown(), hex(), check_gguf_file(), copy_to_part(), download(), download_file(), download_resumes_verifies_and_renames(), ensure_ai_available() (+15 more)

### Community 60 - "worker.rs"
Cohesion: 0.10
Nodes (20): skip_guard_for_self_test(), child_main(), EXIT_GRACE, MAX_HEADER_BYTES, MAX_OUTPUT_BYTES, MEMORY_LIMIT, MIB, misbehave() (+12 more)

### Community 61 - "api_tests.rs"
Cohesion: 0.16
Nodes (24): ApiEvidence, confidence_rule_of_issue_59(), crash(), decide_api_confidence(), discard_disagree_and_crash(), every_failed_solution_is_repaired(), evidence(), GREEN_MIN_TESTS (+16 more)

### Community 62 - "ai/mod.rs"
Cohesion: 0.12
Nodes (18): Runtime, cancel_all(), cancel_kind(), cancel_kind_only_hits_that_kind(), cancel_where(), hex_is_lowercase(), NEXT_OP, Operation (+10 more)

### Community 63 - "ki_bench.rs"
Cohesion: 0.15
Nodes (9): BenchLlm, done_runs(), env(), env_num(), ki_bench(), load_tasks(), repo_root(), request_kind() (+1 more)

### Community 64 - "super"
Cohesion: 0.13
Nodes (18): ARRAY, Builder, check_header(), implausible_headers_are_refused(), MAX_ARRAY_LEN, MAX_DIMS, MAX_KEY_BYTES, MAX_KV (+10 more)

### Community 65 - "ocr/mod.rs"
Cohesion: 0.13
Nodes (22): AVAILABLE, check_image_dimensions(), chunk(), crc32(), decoder_limits_are_recognized(), image_size_is_checked_from_the_header(), is_limit_error(), MAX_IMAGE_PIXELS (+14 more)

### Community 66 - "ensure_running_with"
Cohesion: 0.12
Nodes (11): EngineOps, ensure(), ensure_running_is_a_no_op_when_engine_answers(), ensure_running_reports_launch_errors_and_timeouts(), ensure_running_starts_podman_and_refreshes_its_endpoint(), ensure_running_waits_for_a_start_in_progress(), ensure_running_with(), messages_are_german_and_actionable() (+3 more)

### Community 67 - "run"
Cohesion: 0.09
Nodes (18): AiGate, AiProgress, gate_waits_for_release(), InFlight, LastProgress, Phase, Correction, Engine (+10 more)

### Community 68 - "CatalogModel"
Cohesion: 0.13
Nodes (24): catalog_installed(), CatalogFile, CatalogModel, CatalogRoot, download_url(), effective_files(), effective_files_keep_one_variant(), hash_matching_uses_pinned_catalog_only() (+16 more)

### Community 69 - "steps"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, BASE, GH_REPO, GH_TOKEN, jobs, pin (+16 more)

### Community 70 - "OcrFixPanel.tsx"
Cohesion: 0.14
Nodes (23): AiProgress, AiStatus, applyOcrFixes(), CANCELLED, ImportResult, importTaskDocument(), OcrFix, onDocsProgress() (+15 more)

### Community 71 - "Instance"
Cohesion: 0.17
Nodes (15): assemble_answer(), BusyGuard, completion_body(), completion_body_n(), full_prompt(), Instance, LlamaClient, parse_answers() (+7 more)

### Community 72 - "steps"
Cohesion: 0.08
Nodes (23): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, pull-request, name (+15 more)

### Community 73 - "Code-Prüfer"
Cohesion: 0.08
Nodes (24): 10. Weiterentwickeln und Lizenz, 1. Was ist der Code-Prüfer?, 2. Was du brauchst (Systemvoraussetzungen), 3. Installation Schritt für Schritt, 4. Erster Start, 5. So funktioniert das Programm, 6. Bedienung Schritt für Schritt, 7. Häufige Probleme und Lösungen (+16 more)

### Community 74 - "limits.rs"
Cohesion: 0.21
Nodes (20): Clause, clauses(), End, fits(), is_var(), JOINT_WORDS, lim(), Limits (+12 more)

### Community 75 - "no_input.rs"
Cohesion: 0.14
Nodes (23): BANK_ACCOUNT, CONTEXT_WORDS, default_or_example_value(), DEFAULT_STEMS, default_values_of_attributes_are_no_fixed_values(), EXAMPLE_WORDS, fixed_values_need_a_real_number_and_a_variable_word(), has_fixed_value_hint() (+15 more)

### Community 76 - "steps"
Cohesion: 0.09
Nodes (22): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, publish, name (+14 more)

### Community 77 - "docs_worker.rs"
Cohesion: 0.23
Nodes (20): bomb_pdf(), bomb_pdf_is_rejected_by_the_checks(), config(), errors_of_the_import_keep_their_wording(), flooding_and_garbage_output(), hanging_worker_is_killed(), import_err(), memory_limit_of_the_worker() (+12 more)

### Community 78 - "docker_detect.rs"
Cohesion: 0.15
Nodes (20): classify(), detect(), detect_engine(), DockerStatus, NotInstalled, NotRunning, Ok, ok_status() (+12 more)

### Community 79 - "sources.rs"
Cohesion: 0.20
Nodes (20): normalize_newlines(), MAX_INPUT_BYTES, clean_content(), dangerous_or_odd_paths_are_rejected(), err(), files(), files_are_cleaned(), java() (+12 more)

### Community 80 - "project.rs"
Cohesion: 0.23
Nodes (20): BuildPlan, expand(), files(), inspect(), inspect_reports_without_engine(), java(), JAVA, java_file_names_and_warnings() (+12 more)

### Community 81 - "proc_guard.rs"
Cohesion: 0.11
Nodes (5): ADDRESS_SPACE_SLACK, KillJob, MEMORY_POLL, resident_bytes(), resident_memory_of_this_process()

### Community 82 - "Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker"
Cohesion: 0.09
Nodes (21): 10. Verteilung und Paketierung, 11. Grenzen des Ansatzes (offen kommunizieren), 12. Vor der Entscheidung zu erledigen (Validierungsplan), 13. Quellen (Auswahl), 1. Projektziel und harte Anforderungen, 2. Zentrale Designentscheidung (wichtigste Best Practice), 3. Empfohlene Pipeline pro Aufgabe, 4. Modellauswahl (+13 more)

### Community 83 - "images"
Cohesion: 0.10
Nodes (21): needs, outputs, permissions, runs-on, permissions, concurrency, cancel-in-progress, group (+13 more)

### Community 84 - "env"
Cohesion: 0.09
Nodes (22): ACTOR, ARCHIVE_JAVA, ARCHIVE_PYTHON, CATALOG_MANIFEST, EVENT_PR, EVENT_SHA, GH_REPO, GH_TOKEN (+14 more)

### Community 85 - "with"
Cohesion: 0.09
Nodes (22): with, api-token, artifact-configuration-slug, compression-level, github-artifact-id, if-no-files-found, merge-multiple, name (+14 more)

### Community 86 - "ResultsPanel.tsx"
Cohesion: 0.18
Nodes (19): DiffLine, StepOutput, TestResult, TestStatus, DiffView(), PREFIX, LABEL, Output() (+11 more)

### Community 87 - "run_check"
Cohesion: 0.23
Nodes (21): block_on(), correct_code_is_ok(), different_replacement_counts_skip_the_scenario(), ineffective_scenario_is_skipped(), inputs_case_compares_with_the_reference(), is_explain(), is_scenarios(), llm() (+13 more)

### Community 88 - "6. Bausteine"
Cohesion: 0.10
Nodes (20): 1. Leitlinien, 2. Typografie, 3. Abstände (4/8-px-Raster), 4. Radius, Größen, Bewegung, 5. Farbrollen, 6. Bausteine, 7. Layout, 8. Begründung (+12 more)

### Community 89 - "ModelSetup.tsx"
Cohesion: 0.18
Nodes (19): deleteModel(), downloadModel(), formatGb(), importModel(), ModelInfo, ModelsProgress, onModelsProgress(), openLogDir() (+11 more)

### Community 90 - "start_locked"
Cohesion: 0.20
Nodes (15): available_memory(), cancel_stops_a_request_with_n_answers(), ensure_running(), recover(), RecoverFn, Running, ServerSpec, start_locked() (+7 more)

### Community 91 - "signpath-stage.mjs"
Cohesion: 0.24
Nodes (18): Ablauf im Workflow, Warum so (Abwägung), 6. Wo liegt was, apply(), args, classify(), env(), fail() (+10 more)

### Community 92 - "TestCaseEditor.tsx"
Cohesion: 0.17
Nodes (18): AlternativeOutput, CompareMode, MAX_TOLERANCE, TestCase, CompareModeSelect(), Kind, parseTolerance(), Props (+10 more)

### Community 93 - "supervise"
Cohesion: 0.19
Nodes (13): ChildGuard, DocsError, import(), missing_worker_binary_is_an_error(), run(), RunError, Failed, Start (+5 more)

### Community 94 - "build-site.test.mjs"
Cohesion: 0.15
Nodes (15): assetNames(), checkHref(), checkTokens(), decodeEntities(), downloads(), excerpt(), findUnfinished(), makeSlugger() (+7 more)

### Community 95 - "AiPanel.tsx"
Cohesion: 0.18
Nodes (18): cancelAi(), GenerateResult, generateTests(), onAiProgress(), OutputTemplate, AiPanel(), disagreeing(), formatDuration() (+10 more)

### Community 96 - "solution_messages"
Cohesion: 0.13
Nodes (18): code_prefill(), comment_marker(), context_separator(), fence(), files_prefill(), input_ignored_repair_messages(), no_input_prompt_forbids_reading(), no_input_repair_messages() (+10 more)

### Community 97 - "compilerOptions"
Cohesion: 0.11
Nodes (18): compilerOptions, allowImportingTsExtensions, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+10 more)

### Community 98 - "py_loader.py"
Cohesion: 0.14
Nodes (4): Fallback, load(), main(), note()

### Community 99 - "Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)"
Cohesion: 0.11
Nodes (18): 10. Release-Workflow, 11. Konventionen, 12. Eine neue Programmiersprache hinzufügen, 13. Ein neues KI-Modell hinzufügen, 14. Beitragsablauf (Branch und Pull Request), 16. Weitere Dokumente, 17. Website (GitHub Pages), 1. Architektur (+10 more)

### Community 100 - "updater.mjs"
Cohesion: 0.20
Nodes (14): RFC-8410, b64(), blake2b512(), [cmd, ...rest], cmdConfig(), cmdManifest(), cmdVerify(), ED25519_SPKI_PREFIX (+6 more)

### Community 101 - "docx.rs"
Cohesion: 0.21
Nodes (14): body(), document_text(), DOCUMENT_XML, docx(), DocxText, extract(), images_are_reported(), invalid() (+6 more)

### Community 102 - "python.rs"
Cohesion: 0.23
Nodes (16): python_project(), auto_start(), DEFAULT_START, has_main_guard(), in_root(), is_importable(), main_guard_variants(), module_name() (+8 more)

### Community 103 - "image_bundle.rs"
Cohesion: 0.23
Nodes (11): bundle_dir(), cli(), DEV_IMAGE, image_id(), load_via_app(), loads_image_from_bundled_archive(), rmi(), save_gz() (+3 more)

### Community 104 - "env"
Cohesion: 0.12
Nodes (17): env, AMD64_JAVA, AMD64_PYTHON, BUNDLE_ARTIFACT, BUNDLE_STAGE, DIGESTS_JAVA, DIGESTS_PYTHON, HAS_SIGNPATH_TOKEN (+9 more)

### Community 105 - "api_hints.rs"
Cohesion: 0.24
Nodes (15): args(), constructor_and_method_arguments(), detail(), java(), java_message(), javac(), missing_method_on_object(), missing_static_method_and_class() (+7 more)

### Community 106 - "with_recovery"
Cohesion: 0.17
Nodes (10): concurrent_steps_share_one_restart(), crash(), Identity, one_fault_one_restart_two_attempts(), restart_budget_is_per_step(), Scripted, second_fault_in_the_same_step_is_final(), SERVER (+2 more)

### Community 107 - "evaluate.py"
Cohesion: 0.24
Nodes (8): fmt(), label_of(), load_runs(), load_tasks(), main(), mean(), print_compare(), print_table()

### Community 108 - "App-Updater"
Cohesion: 0.13
Nodes (16): 15. Sicherheit, 1. Schlüssel erzeugen (lokal, nie in CI), 2. GitHub einrichten, 3. Erstes Release mit Updater, App-Updater, Der Dialog, Echtes Update unter Windows/macOS (empfohlen vor dem ersten produktiven Einsatz), Einrichtung durch Bernhard (einmalig) (+8 more)

### Community 109 - "site-screenshots.mjs"
Cohesion: 0.15
Nodes (9): capture(), { chromium }, IMG, require, ROOT, settle(), SMALLER, toWebp() (+1 more)

### Community 110 - "CONTRIBUTING.md"
Cohesion: 0.27
Nodes (4): Sicherheit, Sicherheitslücke melden, Unterstützte Versionen, Was als Sicherheitslücke gilt

### Community 111 - "Einrichtung – Schritt für Schritt"
Cohesion: 0.14
Nodes (14): 1. Voraussetzungen im Repository (erledigt), 2. MFA einschalten, 3. Antrag bei der SignPath Foundation, 4. SignPath einrichten (nach der Zusage), 5. GitHub einrichten, 6. Testlauf mit Test-Signing (= QAS-Lauf), 7. Erster echter Release, Einrichtung – Schritt für Schritt (+6 more)

### Community 112 - "Sandbox"
Cohesion: 0.30
Nodes (5): ExecOutput, kill_outcome(), kill_outcome_accepts_only_a_clean_sandbox(), kill_run(), Sandbox

### Community 113 - "StepOutput"
Cohesion: 0.25
Nodes (8): Ctx<'_, E>, output_for(), shown_output(), step(), Verdict, Differs, Same, Unclear

### Community 114 - "repair_with"
Cohesion: 0.23
Nodes (8): repair_falls_back_to_rootful_but_never_drops_limits(), repair_recreates_the_machine_and_probes(), repair_sim(), repair_with(), Repaired, Recreated, Rootful, SimRepair

### Community 115 - "tauri.conf.json"
Cohesion: 0.14
Nodes (13): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+5 more)

### Community 116 - "Event"
Cohesion: 0.18
Nodes (9): Event, Eof, Message, Overflow, Message, Done, Failed, Progress (+1 more)

### Community 117 - "Warum warnt Windows bzw. macOS beim Installieren?"
Cohesion: 0.17
Nodes (12): 1. Kurz erklärt: Was ist eine Signatur?, 2. Warum ist der Code-Prüfer nicht signiert?, 3. Windows: Schritt für Schritt, 4. macOS: Schritt für Schritt, 5. Echtheit prüfen, 6. Quellen, Fehlalarm des Virenschutzes melden, Inhalt (+4 more)

### Community 119 - "react"
Cohesion: 0.27
Nodes (10): react, formatMb(), installUpdate(), UpdateOffer, Modal(), Props, Phase, progressLine() (+2 more)

### Community 120 - "check-site-links.mjs"
Cohesion: 0.18
Nodes (10): CSP, UNFINISHED_MARK, decode(), errors, htmlFiles, idCache, idsOf(), OUT (+2 more)

### Community 121 - "RuntimeFault"
Cohesion: 0.18
Nodes (7): RuntimeFailure, RuntimeFault, ConnectionLost, Crashed, Hung, Stopped, Unreachable

### Community 122 - "MockLlm"
Cohesion: 0.27
Nodes (11): CutInputsLlm, CuttingLlm, MeteredLlm, MockLlm, qas_structure(), reading_solutions_fail_without_repair_round(), time_llm(), time_req() (+3 more)

### Community 123 - "bundle"
Cohesion: 0.17
Nodes (12): bundle, active, icon, resources, targets, windows, displayLanguageSelector, installerHooks (+4 more)

### Community 124 - "steps"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, id, if, name, run (+3 more)

### Community 125 - "classify"
Cohesion: 0.20
Nodes (6): check_tasks(), classify(), matches(), normalize(), summarize(), task_kind()

### Community 126 - "WireError"
Cohesion: 0.42
Nodes (9): errors_cross_the_process_boundary(), Invalid, WireError, Invalid, Mismatch, OcrUnavailable, TooLarge, TooManyPages (+1 more)

### Community 127 - "updates"
Cohesion: 0.20
Nodes (9): default-days, interval, updates, cooldown, directories, directory, package-ecosystem, schedule (+1 more)

### Community 128 - "env"
Cohesion: 0.20
Nodes (10): env, FILE_ARCH, HAS_APPLE_CERT, LLAMA_PLATFORM, OUTPUT_KEY, QAS_IMAGE_TAG, REPO, TARGET (+2 more)

### Community 129 - "bundle-windows"
Cohesion: 0.20
Nodes (10): environment, needs, outputs, permissions, runs-on, bundle-windows, installer, signed (+2 more)

### Community 130 - "pr"
Cohesion: 0.20
Nodes (10): pr, on, pull_request, workflow_dispatch, description, required, type, branches (+2 more)

### Community 131 - "outputs"
Cohesion: 0.20
Nodes (10): version, catalog, pr, qas_tag, registry, sha, version, if (+2 more)

### Community 132 - "run"
Cohesion: 0.22
Nodes (7): init_resource_dir(), init(), init(), on_drag_drop(), run(), init(), init_bundle_dir()

### Community 133 - "outputs"
Cohesion: 0.22
Nodes (9): outputs, amd64_java, amd64_python, arm64_java, arm64_python, digests_java, digests_python, image_java (+1 more)

### Community 134 - "download_and_install"
Cohesion: 0.22
Nodes (5): download_and_install(), InstallProgress, Download, Installing, install_update()

### Community 136 - "catalog"
Cohesion: 0.28
Nodes (8): allowed_url(), bundled_catalog_is_valid(), catalog(), http_client(), only_hugging_face_hosts_are_allowed(), parse_catalog(), release_check_script_agrees_with_app(), unpinned_download_is_refused_before_network()

### Community 137 - "TestStatus"
Cohesion: 0.22
Nodes (9): TestStatus, ApiMismatch, Error, Failed, FormatMismatch, Passed, RuntimeError, Timeout (+1 more)

### Community 138 - "resources"
Cohesion: 0.25
Nodes (7): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, resources/podman/*, $schema

### Community 139 - "Failure"
Cohesion: 0.38
Nodes (7): Failure, Crashed, Memory, failure_message(), failure_messages_are_german(), Protocol, Timeout

### Community 140 - "resources"
Cohesion: 0.29
Nodes (6): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, $schema

### Community 142 - "KI-Benchmark"
Cohesion: 0.33
Nodes (5): Auswertung, Bekannte Grenzen, KI-Benchmark, Lauf, Vorbereitung (Linux)

### Community 143 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 144 - "part_set"
Cohesion: 0.47
Nodes (6): part_set(), part_sets(), PartSet, Complete, Invalid, Missing

### Community 145 - "prompts_contain_task_and_rules"
Cohesion: 0.40
Nodes (5): inputs_prompt_contains_format_examples_constraints(), inputs_schema(), prompts_contain_task_and_rules(), repair_messages(), structure_schema()

### Community 146 - "MockSession"
Cohesion: 0.47
Nodes (3): Counters, MockExec, MockSession

### Community 147 - "artifact-manifest.sh"
Cohesion: 0.60
Nodes (3): die(), manifest(), artifact-manifest.sh script

### Community 148 - "export-image-archives.sh"
Cohesion: 0.70
Nodes (4): image_ids_of(), platform_digest(), export-image-archives.sh script, sha256_of()

### Community 149 - "numbers_match"
Cohesion: 0.50
Nodes (3): close(), numbers(), numbers_match()

### Community 151 - "pin-models.sh"
Cohesion: 1.00
Nodes (3): files_at(), get(), pin-models.sh script

### Community 152 - "release-stage.sh"
Cohesion: 0.83
Nodes (3): contained(), published(), release-stage.sh script

### Community 153 - "Role"
Cohesion: 0.50
Nodes (4): Role, Assistant, System, User

### Community 154 - "StartFailure"
Cohesion: 0.50
Nodes (3): StartFailure, Error, KvQuant

### Community 155 - "ConfidenceLevel"
Cohesion: 0.50
Nodes (4): ConfidenceLevel, Green, Red, Yellow

### Community 156 - "language_rules"
Cohesion: 0.67
Nodes (4): java_input_rule(), language_rules(), multi_language_rules(), python_input_rule()

### Community 157 - "VariationState"
Cohesion: 0.50
Nodes (4): VariationState, Failed, Ok, Skipped

### Community 161 - "ApiKind"
Cohesion: 0.67
Nodes (3): ApiKind, ClassOnly, MethodDemo

## Knowledge Gaps
- **156 isolated node(s):** `RFC-8410`, `code-pruefer`, `ClassOnly`, `MethodDemo`, `Comma` (+151 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1337 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `images` connect `images` to `env`, `outputs`, `docker_integration.rs`, `image_bundle.rs`, `lib.rs`, `steps`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `AiError` (e.g. with `check_variations()` and `delete_model()`) actually correct?**
  _`AiError` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `RFC-8410`, `code-pruefer`, `ClassOnly` to the rest of the system?**
  _156 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `pipeline.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.02220680083275503 - nodes in this community are weakly interconnected._
- **Why does `AiError` connect `AiError` to `pipeline.rs`, `.new`, `llama.rs`, `catalog`, `Output`, `generate`, `eta.rs`, `ocr_fix.rs`, `variation.rs`, `MockSession`, `lib.rs`, `models.rs`, `StartFailure`, `monitor`, `check_scenarios`, `probe_loop`, `status`, `StepOutput`, `import_for`, `ai/mod.rs`, `run`, `Instance`, `run_check`, `start_locked`, `with_recovery`, `StepOutput`, `RuntimeFault`, `MockLlm`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `RunnerError` (e.g. with `.handle()` and `.fail()`) actually correct?**
  _`RunnerError` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `docker.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.030584707646176913 - nodes in this community are weakly interconnected._