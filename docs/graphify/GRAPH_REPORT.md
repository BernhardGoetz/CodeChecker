# Graph Report - Code-Prüfer  (2026-12-19)

## Corpus Check
- 157 files · ~294,321 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 25 file(s) not represented in the graph (top: .jsonl 13, (none) 5, .css 2)

## Summary
- 4598 nodes · 11068 edges · 189 communities (169 shown, 20 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 714 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- pipeline.rs
- template.rs
- images.rs
- llama.rs
- RunnerError
- docker_integration.rs
- pdf_guard.rs
- podman_setup.rs
- super
- AiError
- models.rs
- runner/mod.rs
- ai_integration.rs
- .new
- LanguageConfig
- ocr_fix.rs
- prompts.rs
- api.ts
- variation.rs
- compare.rs
- DocsError
- package.json
- prepare.rs
- StepOutput
- engine.rs
- CodeEditor.tsx
- deploy
- cleanup.rs
- AiPanel.tsx
- docker.rs
- lib.rs
- prompt_tolerance.rs
- pdf.rs
- win.rs
- eta.rs
- steps
- LlamaClient
- multi_file.rs
- api_task.rs
- check_scenarios
- build-site.mjs
- ChatMessage
- status
- generate
- podman_path
- worker.rs
- Änderungsprotokoll
- SettingsDialog.tsx
- layout.rs
- monitor
- mac.rs
- release
- run
- ChatRequest
- Stored
- api_tests.rs
- steps
- import_for
- CatalogModel
- app_update.rs
- serialize
- start_locked
- solution_messages
- picker.rs
- ocr/mod.rs
- project.rs
- ai/mod.rs
- applog.rs
- steps
- sources_import.rs
- steps
- Code-Prüfer
- ResultsPanel.tsx
- limits.rs
- .generate_api
- proc_guard.rs
- steps
- docs_worker.rs
- no_input.rs
- sources.rs
- java.rs
- Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker
- images
- env
- with
- .health
- run_check
- supervise
- from_zip
- 6. Bausteine
- ModelSetup.tsx
- docx.rs
- signpath-stage.mjs
- react
- TestCaseEditor.tsx
- with_recovery
- build-site.test.mjs
- compilerOptions
- py_loader.py
- Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)
- updater.mjs
- ensure_running_with
- env
- Output
- evaluate.py
- image_bundle.rs
- App-Updater
- .calls
- .work
- import
- CONTRIBUTING.md
- Collector
- repair_with
- site-screenshots.mjs
- Einrichtung – Schritt für Schritt
- PickKind
- mockBackend.ts
- set_interval
- StepOutput
- try_host
- tauri.conf.json
- free_port
- extract_files
- RotatingFile
- Warum warnt Windows bzw. macOS beim Installieren?
- ApiReference
- check-site-links.mjs
- RuntimeFault
- bundle
- Event
- describe_error
- steps
- classify
- WireError
- updates
- env
- bundle-windows
- pr
- outputs
- check
- outputs
- .create
- JavaProgram
- TestStatus
- resources
- instance_id
- Endpoint
- Interval
- classify
- resources
- run_solution
- KI-Benchmark
- default.json
- run
- MockLlm
- MockSession
- Availability
- not_podman
- [1.2.0] - 2026-12-08
- artifact-manifest.sh
- export-image-archives.sh
- sha256_file
- fetch-llama-server.sh
- numbers_match
- Reference
- pin-models.sh
- release-stage.sh
- FileLayout
- language_rules
- VariationState
- check_error_text
- RetryPolicy
- on_drag_drop
- fetch-podman-installer.sh
- fetch-model.sh
- candidate_hosts
- check-version-unreleased.sh
- install-signer.sh
- pr-head-check.sh
- release-notes.sh
- signpath-round.sh
- InFlight<'_, P>
- code-pruefer

## God Nodes (most connected - your core abstractions)
1. `AiError` - 163 edges
2. `generate()` - 113 edges
3. `RunnerError` - 90 edges
4. `LanguageConfig` - 69 edges
5. `App()` - 62 edges
6. `ChatRequest` - 60 edges
7. `DocsError` - 60 edges
8. `generate_with()` - 52 edges
9. `req()` - 50 edges
10. `scripted()` - 42 edges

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

## Communities (189 total, 20 thin omitted)

### Community 0 - "pipeline.rs"
Cohesion: 0.02
Nodes (134): API_TASK_REASON, as_stdin(), cap_for_method_demo(), CHARS_PER_TOKEN, CHECK_SECONDS, clean_inputs(), close_all(), close_enough() (+126 more)

### Community 1 - "template.rs"
Cohesion: 0.06
Nodes (85): runtime_fault_texts(), accept_templates(), block_template(), check_output(), compatible(), contains_token(), Declared, declared_placeholder_tokens() (+77 more)

### Community 2 - "images.rs"
Cohesion: 0.07
Nodes (63): engine_arch(), ImageIdentity, inspect_identity(), tag_image(), arch_mapping(), archive_path(), archive_path_selection(), ArchiveDigests (+55 more)

### Community 3 - "llama.rs"
Cohesion: 0.04
Nodes (74): API_KEY_ENV, api_key_in_environment_and_foreign_llama_variables_removed(), api_keys_are_random_hex(), args_for_log(), batch_thread_count(), batch_threads_are_the_physical_cores(), CACHE_RAM_MIB, ChatTemplate (+66 more)

### Community 4 - "RunnerError"
Cohesion: 0.06
Nodes (51): prepare_images(), spawn_cleanup(), update_images(), connect(), connect_policy(), connect_quick(), ExecOutput, image_exists() (+43 more)

### Community 5 - "docker_integration.rs"
Cohesion: 0.07
Nodes (64): environment, needs, outputs, runs-on, strategy, strategy, arch, file_arch (+56 more)

### Community 6 - "pdf_guard.rs"
Cohesion: 0.07
Nodes (59): account(), ascii85(), bomb_pdf(), Bounded, bounded_decoders(), check(), check_document(), check_raw() (+51 more)

### Community 7 - "podman_setup.rs"
Cohesion: 0.05
Nodes (65): bundled_installer(), cli_exit_code(), cli_exit_codes(), decode_wsl_output(), elevated_script(), elevated_script_checks_the_copy_and_installs_for_all_users(), encode_ps(), EXIT_BAD_HASH (+57 more)

### Community 8 - "super"
Cohesion: 0.05
Nodes (50): ARRAY, Builder, check_header(), implausible_headers_are_refused(), MAX_ARRAY_LEN, MAX_DIMS, MAX_KEY_BYTES, MAX_KV (+42 more)

### Community 9 - "AiError"
Cohesion: 0.07
Nodes (24): StartFailure, Error, KvQuant, AiError, Cancelled, Http, Other, RuntimeMissing (+16 more)

### Community 10 - "models.rs"
Cohesion: 0.05
Nodes (52): ai_available(), AiStatus, CATALOG, CATALOG_JSON, CHUNK, CONFIG_DIR, CONFIG_FILE, CONFIG_LOCK (+44 more)

### Community 11 - "runner/mod.rs"
Cohesion: 0.07
Nodes (51): ends_with_newline(), ai_prompt_tolerance_respects_forbidden_newline(), ai_template_check_uses_cleaned_output(), ai_test_tolerates_prompt(), apply_template_check(), apply_template_check_to(), bad_files_are_rejected_before_engine_access(), block_on() (+43 more)

### Community 12 - "ai_integration.rs"
Cohesion: 0.07
Nodes (32): cli(), engine_running(), kill_server_later(), killed_runtime_is_restarted_once_per_step(), llama_server_answers_with_json_schema(), llama_server_hardening(), local(), lost_connection_to_a_healthy_runtime_does_not_restart_it() (+24 more)

### Community 13 - ".new"
Cohesion: 0.13
Nodes (61): clear_majority_skips_repairs(), constant_output_without_input_hint_is_only_yellow(), cut_off_inputs_answer_is_salvaged_without_second_request(), failed_structure_step_still_requests_inputs(), failing_forced_empty_input_is_only_dropped(), first_round_is_one_request_with_n_answers(), generate_with(), green_with_examples_and_clear_majority() (+53 more)

### Community 14 - "LanguageConfig"
Cohesion: 0.07
Nodes (46): list_languages(), DEV_OVERRIDES, EntryError, EntryPoint, FILE_PLACEHOLDER, FILES_PLACEHOLDER, fixed_entry(), get() (+38 more)

### Community 15 - "ocr_fix.rs"
Cohesion: 0.06
Nodes (50): added_lines_and_content_are_rejected(), Answer, apply_fixes(), check(), confusable(), CONFUSABLE, edit_distance(), edit_distance_counts_characters() (+42 more)

### Community 16 - "prompts.rs"
Cohesion: 0.05
Nodes (58): API_SOLUTION_RULES, Block, class_name_from_task(), class_name_from_task_sheet(), CODE_STOP, COMMON_SYSTEM, context_separator(), extract_blocks() (+50 more)

### Community 17 - "api.ts"
Cohesion: 0.08
Nodes (55): acknowledgeEngineNotice(), aiStatus(), applyVariation(), cancelVariations(), checkForUpdate(), checkVariations(), ConfidenceLevel, DiffKind (+47 more)

### Community 18 - "variation.rs"
Cohesion: 0.06
Nodes (51): assignment_target(), ch(), Change, code_mask(), collapse_ws(), describe(), explain_messages(), EXPLAIN_SYSTEM (+43 more)

### Community 19 - "compare.rs"
Cohesion: 0.06
Nodes (39): capped_buffer_cut_utf8_is_lossy_not_panicking(), capped_buffer_exact_limit_not_truncated(), capped_buffer_truncates(), CappedBuffer, CompareMode, Float, Lines, Tokens (+31 more)

### Community 20 - "DocsError"
Cohesion: 0.07
Nodes (45): data_url(), detect(), detect_checks_extension_and_content(), DocsError, Invalid, Mismatch, OcrUnavailable, Read (+37 more)

### Community 21 - "package.json"
Cohesion: 0.05
Nodes (47): dependencies, monaco-editor@0.58.0, @monaco-editor/react@4.7.0, react@19.3.1, react-dom@19.3.1, @tauri-apps/plugin-opener@2.7.3, devDependencies, marked@18.4.0 (+39 more)

### Community 22 - "prepare.rs"
Cohesion: 0.07
Nodes (41): BORDER_COLUMN_SHARE, border_columns(), choose_scale(), content_bounds(), content_bounds_crop_with_margin(), CONTENT_THRESHOLD, contrast_is_stretched(), CROP_MARGIN (+33 more)

### Community 23 - "StepOutput"
Cohesion: 0.08
Nodes (40): all_crash_input_is_invalid_not_dropped(), Alternative, alternatives(), alternatives_list_the_minority_outputs(), Attempt, compiler_text(), first_fatal(), fits_templates() (+32 more)

### Community 24 - "engine.rs"
Cohesion: 0.06
Nodes (40): CONFIG_DIR, CONFIG_FILE, ConfigFile, CREATE_NO_WINDOW, DEFAULT_MACHINE, DOWNLOAD_URL, ENGINE_NAME, FAST (+32 more)

### Community 25 - "CodeEditor.tsx"
Cohesion: 0.10
Nodes (40): JAVA, PY, SourceFile, SourcePickKind, SourcesInfo, clamp(), CodeEditor(), maxHeight() (+32 more)

### Community 26 - "deploy"
Cohesion: 0.05
Nodes (43): if, name, permissions, runs-on, steps, concurrency, cancel-in-progress, group (+35 more)

### Community 27 - "cleanup.rs"
Cohesion: 0.11
Nodes (38): app_repos_are_own_registry(), broken_tags_kept(), classify(), CleanupReport, core(), current_with_pre_release(), dev_and_foreign_never_removed(), higher_versions_kept() (+30 more)

### Community 28 - "AiPanel.tsx"
Cohesion: 0.08
Nodes (41): AiProgress, AiStatus, applyOcrFixes(), cancelAi(), CANCELLED, GenerateResult, generateTests(), ImportResult (+33 more)

### Community 29 - "docker.rs"
Cohesion: 0.05
Nodes (24): CountingReader, ENV, FSIZE_LIMIT, insecure_host_warning(), INSTANCE_LABEL, kill_outcome_accepts_only_a_clean_sandbox(), kill_run(), KILL_SCRIPT (+16 more)

### Community 30 - "lib.rs"
Cohesion: 0.06
Nodes (20): AI_EVENT, ai_status(), check_for_update(), check_variations(), DOCS_EVENT, ENGINE_EVENT, generate_tests(), IMAGES_EVENT (+12 more)

### Community 31 - "prompt_tolerance.rs"
Cohesion: 0.11
Nodes (40): analyze(), budget_counts_tokens(), exact_lines_mode(), has_result_stem(), INF, is_keyword_line(), is_prompt_fragment(), java_print_prompts_before_scanner() (+32 more)

### Community 32 - "pdf.rs"
Cohesion: 0.09
Nodes (24): MAX_PAGES, damaged(), extract(), gaps_inside_a_string_become_spaces(), garbage_gives_german_error(), guard_enabled(), guarded(), INNER_GAP_EMS (+16 more)

### Community 33 - "win.rs"
Cohesion: 0.09
Nodes (15): Apartment, bytes_from_stream(), decode(), engine(), LANGUAGE_HINT, load_pdf(), max_dimension(), max_image_dimension() (+7 more)

### Community 34 - "eta.rs"
Cohesion: 0.10
Nodes (29): answers_of_one_request_are_combined(), BLEND_TOKENS, covered_seconds(), default_speeds(), defaults_are_the_slow_assumption(), eta_range(), EtaRange, format_range() (+21 more)

### Community 35 - "steps"
Cohesion: 0.05
Nodes (37): permissions, runs-on, steps, strategy, concurrency, cancel-in-progress, group, ACTOR (+29 more)

### Community 36 - "LlamaClient"
Cohesion: 0.11
Nodes (25): assemble_answer(), cancel_stops_a_request_with_n_answers(), client_restarts_once_and_repeats_the_step(), client_without_restart_reports_the_fault(), completion_body(), completion_body_n(), endpoint(), fake_server() (+17 more)

### Community 37 - "multi_file.rs"
Cohesion: 0.08
Nodes (35): bare_word(), blocks_closed(), closed_blocks(), expected_files(), ExtractedFiles, file_blocks(), file_name(), FileBlock (+27 more)

### Community 38 - "api_task.rs"
Cohesion: 0.10
Nodes (36): api_class_name(), api_task_kind(), BACKWARDS, backwards_is_a_method_demo_task(), backwards_is_a_program(), bank_account_is_class_only(), benchmark_tasks_keep_their_kind(), class_and_io_tasks_are_no_method_demo_tasks() (+28 more)

### Community 39 - "check_scenarios"
Cohesion: 0.14
Nodes (19): ask(), check(), check_inner(), check_inputs(), check_scenarios(), Ctx, explain_schema(), json_request() (+11 more)

### Community 40 - "build-site.mjs"
Cohesion: 0.11
Nodes (33): ALLOWED_SCHEMES, ASSET_PATTERNS, breadcrumbJsonLd(), build(), checkSitemapText(), DOC_BY_SRC, docBody(), DOCS (+25 more)

### Community 41 - "ChatMessage"
Cohesion: 0.11
Nodes (31): ChatMessage, Role, Assistant, User, chars(), remaining_time_counts_only_uncached_prompt_tokens(), all_steps_share_the_same_prefix(), answer_sentence() (+23 more)

### Community 42 - "status"
Cohesion: 0.17
Nodes (32): AiConfig, catalog(), config_dir(), config_roundtrip_and_tolerance(), delete(), file_len(), import_for_unpinned_entry_attributes_unverified_files(), imported_path() (+24 more)

### Community 43 - "generate"
Cohesion: 0.20
Nodes (32): api_task_result(), block_on(), cancel_while_solutions_are_written(), cancellation_stops_the_flow(), class_task_gets_test_programs(), class_task_in_a_language_without_test_programs_is_reported(), class_task_without_compiling_solution_or_programs_is_red(), container_error_while_solutions_are_written_is_reported() (+24 more)

### Community 44 - "podman_path"
Cohesion: 0.11
Nodes (24): ensure_podman_pipe(), ensure_running(), failed_commands_are_described(), launch(), machine_selection_prefers_default(), output_detail(), pick_machine(), podman_info_summary() (+16 more)

### Community 45 - "worker.rs"
Cohesion: 0.09
Nodes (23): skip_guard_for_self_test(), child_main(), ChildGuard, EXIT_GRACE, MAX_HEADER_BYTES, MAX_OUTPUT_BYTES, MEMORY_LIMIT, MIB (+15 more)

### Community 46 - "Änderungsprotokoll"
Cohesion: 0.06
Nodes (32): [1.0.0] - 2026-11-03, [1.0.1] - 2026-11-04, [1.0.2] - 2026-11-06, [1.0.3] - 2026-11-07, [1.1.0] - 2026-11-16, [1.1.1] - 2026-11-16, [1.1.2] - 2026-11-26, [1.2.1] - 2026-12-13 (+24 more)

### Community 47 - "SettingsDialog.tsx"
Cohesion: 0.12
Nodes (29): DockerStatus, ENGINE_NAME, EngineChoice, PodmanOutdated, UpdateInfo, UpdateInterval, EngineNotices(), EngineSettings() (+21 more)

### Community 48 - "layout.rs"
Cohesion: 0.13
Nodes (27): CW, empty_input_gives_empty_text(), group_lines(), INDENT_CLUSTER_CHARS, indentations(), LH, Line, lower_quartile() (+19 more)

### Community 49 - "monitor"
Cohesion: 0.10
Nodes (26): classify(), crash_explanations(), exit(), exit_status_beats_hang_verdict_beats_transport_error(), ExitInfo, ExitReason, Hung, Natural (+18 more)

### Community 50 - "mac.rs"
Cohesion: 0.10
Nodes (11): load_pdf(), pdf_error(), recognize_data(), recognize_pdf_pages(), render_page(), render_pdf_preview(), restore(), SCALE (+3 more)

### Community 51 - "release"
Cohesion: 0.09
Nodes (31): Code signing policy, Release process, Team roles, What is signed, Abbruch nach der Abnahme, Ablauf, Abnehmen oder ablehnen, Grenzen (+23 more)

### Community 52 - "run"
Cohesion: 0.08
Nodes (21): AiGate, AiProgress, gate_waits_for_release(), GenerateRequest, InFlight, LastProgress, Phase, Correction (+13 more)

### Community 53 - "ChatRequest"
Cohesion: 0.16
Nodes (13): ChatRequest, ChatResponse, Llm, MockLlm, AnswerFn, CutInputsLlm<F>, CuttingLlm<F>, Indexed (+5 more)

### Community 54 - "Stored"
Cohesion: 0.10
Nodes (28): acknowledge_migration(), choice_serializes_for_frontend(), ChoiceSource, Config, Default, Registry, config_dir(), config_file_roundtrip() (+20 more)

### Community 55 - "api_tests.rs"
Cohesion: 0.14
Nodes (26): ApiKind, ClassOnly, MethodDemo, ApiEvidence, confidence_rule_of_issue_59(), crash(), decide_api_confidence(), discard_disagree_and_crash() (+18 more)

### Community 56 - "steps"
Cohesion: 0.08
Nodes (29): concurrency, cancel-in-progress, group, runs-on, steps, jobs, frontend, rust (+21 more)

### Community 57 - "import_for"
Cohesion: 0.15
Nodes (24): hex(), allowed_url(), check_gguf_file(), copy_to_part(), download(), download_file(), download_resumes_verifies_and_renames(), ensure_ai_available() (+16 more)

### Community 58 - "CatalogModel"
Cohesion: 0.11
Nodes (27): bundled_catalog_is_valid(), catalog_installed(), CatalogFile, CatalogModel, CatalogRoot, download_url(), effective_files(), installed_files() (+19 more)

### Community 59 - "app_update.rs"
Cohesion: 0.09
Nodes (17): CHECK_LOCK, CHECK_TIMEOUT, clean_notes(), CONFIG_DIR, CONFIG_FILE, CONFIGURED, configured(), configured_needs_a_non_empty_pubkey() (+9 more)

### Community 60 - "serialize"
Cohesion: 0.12
Nodes (23): classify(), detect(), detect_engine(), DockerStatus, NotInstalled, NotRunning, Ok, ok_status() (+15 more)

### Community 61 - "start_locked"
Cohesion: 0.18
Nodes (21): available_memory(), ensure_running(), Instance, local_http(), probe_health(), probe_http(), probe_loop(), recover() (+13 more)

### Community 62 - "solution_messages"
Cohesion: 0.13
Nodes (27): api_context_lines(), api_language_rules(), api_multi_language_rules(), api_multi_solution_messages(), api_prompts_name_class_and_signatures(), api_solution_messages(), ApiContext, code_prefill() (+19 more)

### Community 63 - "picker.rs"
Cohesion: 0.16
Nodes (18): pick_files(), dialog_filters(), dialog_spec(), drops_never_push_out_other_selections(), Entry, MAX_ENTRIES, MAX_SOURCE_ENTRIES, Picked (+10 more)

### Community 64 - "ocr/mod.rs"
Cohesion: 0.13
Nodes (22): AVAILABLE, check_image_dimensions(), chunk(), crc32(), decoder_limits_are_recognized(), image_size_is_checked_from_the_header(), is_limit_error(), MAX_IMAGE_PIXELS (+14 more)

### Community 65 - "project.rs"
Cohesion: 0.20
Nodes (22): BuildPlan, expand(), files(), inspect(), inspect_reports_without_engine(), java(), JAVA, java_file_names_and_warnings() (+14 more)

### Community 66 - "ai/mod.rs"
Cohesion: 0.13
Nodes (16): Runtime, cancel_kind(), cancel_kind_only_hits_that_kind(), cancel_where(), hex_is_lowercase(), NEXT_OP, Operation, OperationKind (+8 more)

### Community 67 - "applog.rs"
Cohesion: 0.13
Nodes (20): add_secret(), DIR, events_are_written_redacted_with_timestamp(), FILE_NAME, home_dir(), home_is_matched_case_insensitively_only_when_asked(), init(), log_dir() (+12 more)

### Community 68 - "steps"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, BASE, GH_REPO, GH_TOKEN, jobs, pin (+16 more)

### Community 69 - "sources_import.rs"
Cohesion: 0.12
Nodes (18): BUILD_DIRS, choose_language(), common_prefix(), decode(), finish(), ImportedSources, KONTO_JAVA, MAIN_JAVA (+10 more)

### Community 70 - "steps"
Cohesion: 0.08
Nodes (23): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, pull-request, name (+15 more)

### Community 71 - "Code-Prüfer"
Cohesion: 0.08
Nodes (24): 10. Weiterentwickeln und Lizenz, 1. Was ist der Code-Prüfer?, 2. Was du brauchst (Systemvoraussetzungen), 3. Installation Schritt für Schritt, 4. Erster Start, 5. So funktioniert das Programm, 6. Bedienung Schritt für Schritt, 7. Häufige Probleme und Lösungen (+16 more)

### Community 72 - "ResultsPanel.tsx"
Cohesion: 0.16
Nodes (21): DiffLine, RunReport, StepOutput, TestResult, TestStatus, VariationResult, DiffView(), PREFIX (+13 more)

### Community 73 - "limits.rs"
Cohesion: 0.21
Nodes (20): Clause, clauses(), End, fits(), is_var(), JOINT_WORDS, lim(), Limits (+12 more)

### Community 74 - ".generate_api"
Cohesion: 0.18
Nodes (3): Attempt<S>, parse_json(), Run<'_, L, E, P>

### Community 75 - "proc_guard.rs"
Cohesion: 0.10
Nodes (6): System, ADDRESS_SPACE_SLACK, KillJob, MEMORY_POLL, resident_bytes(), resident_memory_of_this_process()

### Community 76 - "steps"
Cohesion: 0.09
Nodes (22): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, publish, name (+14 more)

### Community 77 - "docs_worker.rs"
Cohesion: 0.23
Nodes (20): bomb_pdf(), bomb_pdf_is_rejected_by_the_checks(), config(), errors_of_the_import_keep_their_wording(), flooding_and_garbage_output(), hanging_worker_is_killed(), import_err(), memory_limit_of_the_worker() (+12 more)

### Community 78 - "no_input.rs"
Cohesion: 0.15
Nodes (22): BANK_ACCOUNT, CONTEXT_WORDS, default_or_example_value(), DEFAULT_STEMS, default_values_of_attributes_are_no_fixed_values(), EXAMPLE_WORDS, fixed_values_need_a_real_number_and_a_variable_word(), has_fixed_value_hint() (+14 more)

### Community 79 - "sources.rs"
Cohesion: 0.20
Nodes (20): normalize_newlines(), MAX_INPUT_BYTES, clean_content(), dangerous_or_odd_paths_are_rejected(), err(), files(), files_are_cleaned(), java() (+12 more)

### Community 80 - "java.rs"
Cohesion: 0.20
Nodes (22): accepts_parameter_variants(), analyze(), choose_main(), DEFAULT_CLASS, finds_main_in_any_class(), has(), ignores_comments_and_strings(), is_main_params() (+14 more)

### Community 81 - "Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker"
Cohesion: 0.09
Nodes (21): 10. Verteilung und Paketierung, 11. Grenzen des Ansatzes (offen kommunizieren), 12. Vor der Entscheidung zu erledigen (Validierungsplan), 13. Quellen (Auswahl), 1. Projektziel und harte Anforderungen, 2. Zentrale Designentscheidung (wichtigste Best Practice), 3. Empfohlene Pipeline pro Aufgabe, 4. Modellauswahl (+13 more)

### Community 82 - "images"
Cohesion: 0.10
Nodes (21): needs, outputs, permissions, runs-on, permissions, concurrency, cancel-in-progress, group (+13 more)

### Community 83 - "env"
Cohesion: 0.09
Nodes (22): ACTOR, ARCHIVE_JAVA, ARCHIVE_PYTHON, CATALOG_MANIFEST, EVENT_PR, EVENT_SHA, GH_REPO, GH_TOKEN (+14 more)

### Community 84 - "with"
Cohesion: 0.09
Nodes (22): with, api-token, artifact-configuration-slug, compression-level, github-artifact-id, if-no-files-found, merge-multiple, name (+14 more)

### Community 85 - ".health"
Cohesion: 0.14
Nodes (18): at(), FAST, HealthTracker, http_hang_needs_120_s_and_4_failed_probes(), inference_hang_only_while_busy(), parse_slots(), probe_slots(), REAL_TIMING (+10 more)

### Community 86 - "run_check"
Cohesion: 0.23
Nodes (21): block_on(), correct_code_is_ok(), different_replacement_counts_skip_the_scenario(), ineffective_scenario_is_skipped(), inputs_case_compares_with_the_reference(), is_explain(), is_scenarios(), llm() (+13 more)

### Community 87 - "supervise"
Cohesion: 0.18
Nodes (17): DocsError, Failure, Crashed, Memory, failure_message(), failure_messages_are_german(), Protocol, Timeout (+9 more)

### Community 88 - "from_zip"
Cohesion: 0.21
Nodes (22): encodings(), encrypted_entries_are_skipped(), from_zip(), java_package_folders_are_kept_and_src_folders_removed(), lying_declared_size_is_caught_while_reading(), mixed_languages_prefer_the_current_one(), not_a_zip_and_no_sources(), paths() (+14 more)

### Community 89 - "6. Bausteine"
Cohesion: 0.10
Nodes (20): 1. Leitlinien, 2. Typografie, 3. Abstände (4/8-px-Raster), 4. Radius, Größen, Bewegung, 5. Farbrollen, 6. Bausteine, 7. Layout, 8. Begründung (+12 more)

### Community 90 - "ModelSetup.tsx"
Cohesion: 0.18
Nodes (19): deleteModel(), downloadModel(), formatGb(), importModel(), ModelInfo, ModelsProgress, onModelsProgress(), openLogDir() (+11 more)

### Community 91 - "docx.rs"
Cohesion: 0.18
Nodes (14): body(), document_text(), DOCUMENT_XML, docx(), DocxText, extract(), images_are_reported(), invalid() (+6 more)

### Community 92 - "signpath-stage.mjs"
Cohesion: 0.24
Nodes (18): Ablauf im Workflow, Warum so (Abwägung), 6. Wo liegt was, apply(), args, classify(), env(), fail() (+10 more)

### Community 93 - "react"
Cohesion: 0.16
Nodes (17): react, formatMb(), installUpdate(), UpdateOffer, Modal(), Props, panelId(), Props (+9 more)

### Community 94 - "TestCaseEditor.tsx"
Cohesion: 0.17
Nodes (18): AlternativeOutput, CompareMode, MAX_TOLERANCE, TestCase, CompareModeSelect(), Kind, parseTolerance(), Props (+10 more)

### Community 95 - "with_recovery"
Cohesion: 0.16
Nodes (13): concurrent_steps_share_a_failed_restart(), concurrent_steps_share_one_restart(), crash(), Identity, one_fault_one_restart_two_attempts(), RecoveryGate, restart_budget_is_per_step(), Scripted (+5 more)

### Community 96 - "build-site.test.mjs"
Cohesion: 0.15
Nodes (15): assetNames(), checkHref(), checkTokens(), decodeEntities(), downloads(), excerpt(), findUnfinished(), makeSlugger() (+7 more)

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

### Community 101 - "ensure_running_with"
Cohesion: 0.20
Nodes (10): ensure(), ensure_running_is_a_no_op_when_engine_answers(), ensure_running_reports_launch_errors_and_timeouts(), ensure_running_starts_podman_and_refreshes_its_endpoint(), ensure_running_waits_for_a_start_in_progress(), ensure_running_with(), messages_are_german_and_actionable(), missing_podman_is_reported_without_start_or_connection_details() (+2 more)

### Community 102 - "env"
Cohesion: 0.12
Nodes (17): env, AMD64_JAVA, AMD64_PYTHON, BUNDLE_ARTIFACT, BUNDLE_STAGE, DIGESTS_JAVA, DIGESTS_PYTHON, HAS_SIGNPATH_TOKEN (+9 more)

### Community 103 - "Output"
Cohesion: 0.17
Nodes (3): Output, EngineOps, RepairOps

### Community 104 - "evaluate.py"
Cohesion: 0.24
Nodes (8): fmt(), label_of(), load_runs(), load_tasks(), main(), mean(), print_compare(), print_table()

### Community 105 - "image_bundle.rs"
Cohesion: 0.25
Nodes (11): bundle_dir(), cli(), DEV_IMAGE, image_id(), load_via_app(), loads_image_from_bundled_archive(), rmi(), save_gz() (+3 more)

### Community 106 - "App-Updater"
Cohesion: 0.13
Nodes (16): 15. Sicherheit, 1. Schlüssel erzeugen (lokal, nie in CI), 2. GitHub einrichten, 3. Erstes Release mit Updater, App-Updater, Der Dialog, Echtes Update unter Windows/macOS (empfohlen vor dem ersten produktiven Einsatz), Einrichtung durch Bernhard (einmalig) (+8 more)

### Community 107 - ".calls"
Cohesion: 0.27
Nodes (15): api_model(), blocks(), class_task_repairs_every_failed_solution(), disagreeing_solution_makes_test_programs_yellow(), invalid_paths_and_two_mains_are_repaired(), is_api_solution(), is_programs(), java_req() (+7 more)

### Community 108 - ".work"
Cohesion: 0.23
Nodes (10): Plan, plan(), remaining_work_of_test_programs(), remaining_work_per_step(), Step, Inputs, Majority, Repairs (+2 more)

### Community 109 - "import"
Cohesion: 0.23
Nodes (13): display_name(), folder_depth_limit_skips_only_the_deep_folder(), folder_import(), folder_limits(), folder_symlinks_are_not_followed(), import(), is_zip(), read_limited() (+5 more)

### Community 110 - "CONTRIBUTING.md"
Cohesion: 0.24
Nodes (5): Privacy policy, Sicherheit, Sicherheitslücke melden, Unterstützte Versionen, Was als Sicherheitslücke gilt

### Community 111 - "Collector"
Cohesion: 0.25
Nodes (10): Collector, is_link(), lower_extension(), Raw, read_zip_bytes(), take_file(), too_large(), too_many_files() (+2 more)

### Community 112 - "repair_with"
Cohesion: 0.21
Nodes (8): repair_falls_back_to_rootful_but_never_drops_limits(), repair_recreates_the_machine_and_probes(), repair_sim(), repair_with(), Repaired, Recreated, Rootful, SimRepair

### Community 113 - "site-screenshots.mjs"
Cohesion: 0.15
Nodes (9): capture(), { chromium }, IMG, require, ROOT, settle(), SMALLER, toWebp() (+1 more)

### Community 114 - "Einrichtung – Schritt für Schritt"
Cohesion: 0.14
Nodes (14): 1. Voraussetzungen im Repository (erledigt), 2. MFA einschalten, 3. Antrag bei der SignPath Foundation, 4. SignPath einrichten (nach der Zusage), 5. GitHub einrichten, 6. Testlauf mit Test-Signing (= QAS-Lauf), 7. Erster echter Release, Einrichtung – Schritt für Schritt (+6 more)

### Community 115 - "PickKind"
Cohesion: 0.14
Nodes (12): import_sources(), import_task_document(), PickKind, Dropped, Model, ModelParts, SourceFiles, SourceFolder (+4 more)

### Community 116 - "mockBackend.ts"
Cohesion: 0.19
Nodes (13): @tauri-apps/api@2.12.5, @tauri-apps/api, InstallProgress, RunRequest, VariationRequest, AI, IMPORTED, IMPORTED_SOURCES (+5 more)

### Community 117 - "set_interval"
Cohesion: 0.19
Nodes (10): Walker, download_and_install(), info(), InstallProgress, Download, Installing, set_interval(), UpdateInfo (+2 more)

### Community 118 - "StepOutput"
Cohesion: 0.25
Nodes (8): Ctx<'_, E>, output_for(), shown_output(), step(), Verdict, Differs, Same, Unclear

### Community 119 - "try_host"
Cohesion: 0.23
Nodes (11): AttemptError, Timeout, Unreachable, connect_gives_up_with_reason(), connect_retries_with_backoff_until_engine_answers(), connect_with(), failure_reason(), hosts() (+3 more)

### Community 120 - "tauri.conf.json"
Cohesion: 0.14
Nodes (13): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+5 more)

### Community 121 - "free_port"
Cohesion: 0.18
Nodes (11): BusyGuard, free_port(), free_port_is_nonzero(), keep_alive_server(), refused_connection_is_unreachable(), requests_to_the_runtime_never_reuse_idle_connections(), reuse_check_while_busy_relies_on_the_process_state(), transport_kind() (+3 more)

### Community 122 - "extract_files"
Cohesion: 0.28
Nodes (13): extract_files(), header_path(), java(), java_path(), java_paths_come_from_the_code_without_headers(), looks_like(), missing_closing_fence_and_sample_blocks(), programs_without_a_single_start_get_a_hint() (+5 more)

### Community 123 - "RotatingFile"
Cohesion: 0.28
Nodes (7): failed_rotation_stops_writing_instead_of_growing(), FILE, file_rotates_and_keeps_one_old_generation(), log_file(), RotatingFile, temp_dir(), unwritable_location_is_ignored()

### Community 124 - "Warum warnt Windows bzw. macOS beim Installieren?"
Cohesion: 0.17
Nodes (12): 1. Kurz erklärt: Was ist eine Signatur?, 2. Warum ist der Code-Prüfer nicht signiert?, 3. Windows: Schritt für Schritt, 4. macOS: Schritt für Schritt, 5. Echtheit prüfen, 6. Quellen, Fehlalarm des Virenschutzes melden, Inhalt (+4 more)

### Community 126 - "check-site-links.mjs"
Cohesion: 0.18
Nodes (10): CSP, UNFINISHED_MARK, decode(), errors, htmlFiles, idCache, idsOf(), OUT (+2 more)

### Community 127 - "RuntimeFault"
Cohesion: 0.18
Nodes (7): RuntimeFailure, RuntimeFault, ConnectionLost, Crashed, Hung, Stopped, Unreachable

### Community 128 - "bundle"
Cohesion: 0.17
Nodes (12): bundle, active, icon, resources, targets, windows, displayLanguageSelector, installerHooks (+4 more)

### Community 129 - "Event"
Cohesion: 0.20
Nodes (9): Event, Eof, Message, Overflow, Message, Done, Failed, Progress (+1 more)

### Community 130 - "describe_error"
Cohesion: 0.24
Nodes (10): describe_error(), engine_errors_are_described_in_german_with_cause(), error_chain(), error_chain_lists_causes_once(), io_error_kind(), is_limits_error(), limits_message(), missing_cgroup_controllers_are_recognised() (+2 more)

### Community 131 - "steps"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, id, if, name, run (+3 more)

### Community 132 - "classify"
Cohesion: 0.20
Nodes (6): check_tasks(), classify(), matches(), normalize(), summarize(), task_kind()

### Community 133 - "WireError"
Cohesion: 0.42
Nodes (9): errors_cross_the_process_boundary(), Invalid, WireError, Invalid, Mismatch, OcrUnavailable, TooLarge, TooManyPages (+1 more)

### Community 134 - "updates"
Cohesion: 0.20
Nodes (9): default-days, interval, updates, cooldown, directories, directory, package-ecosystem, schedule (+1 more)

### Community 135 - "env"
Cohesion: 0.20
Nodes (10): env, FILE_ARCH, HAS_APPLE_CERT, LLAMA_PLATFORM, OUTPUT_KEY, QAS_IMAGE_TAG, REPO, TARGET (+2 more)

### Community 136 - "bundle-windows"
Cohesion: 0.20
Nodes (10): environment, needs, outputs, permissions, runs-on, bundle-windows, installer, signed (+2 more)

### Community 137 - "pr"
Cohesion: 0.20
Nodes (10): pr, on, pull_request, workflow_dispatch, description, required, type, branches (+2 more)

### Community 138 - "outputs"
Cohesion: 0.20
Nodes (10): version, catalog, pr, qas_tag, registry, sha, version, if (+2 more)

### Community 139 - "check"
Cohesion: 0.29
Nodes (9): check(), endpoint(), now_secs(), read_stored(), Stored, stored(), stored_settings_roundtrip_and_defaults(), UpdateOffer (+1 more)

### Community 140 - "outputs"
Cohesion: 0.22
Nodes (9): outputs, amd64_java, amd64_python, arm64_java, arm64_python, digests_java, digests_python, image_java (+1 more)

### Community 141 - ".create"
Cohesion: 0.25
Nodes (4): active(), at_most_three_sandboxes_at_once(), multi_sandbox_lock(), sandbox_slots()

### Community 142 - "JavaProgram"
Cohesion: 0.33
Nodes (7): folder(), JavaFile, JavaProgram, main_candidates(), multi_file_helpers(), package_warning(), target_path()

### Community 143 - "TestStatus"
Cohesion: 0.22
Nodes (9): TestStatus, ApiMismatch, Error, Failed, FormatMismatch, Passed, RuntimeError, Timeout (+1 more)

### Community 144 - "resources"
Cohesion: 0.25
Nodes (7): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, resources/podman/*, $schema

### Community 145 - "instance_id"
Cohesion: 0.38
Nodes (6): instance_id(), is_orphan(), orphan_rules(), sandbox_config(), sandbox_config_is_hardened(), sandboxes_carry_instance_label()

### Community 146 - "Endpoint"
Cohesion: 0.33
Nodes (6): Endpoint, identity_check_needs_our_alias(), is_our_server(), random_alias(), Started, verify_identity()

### Community 147 - "Interval"
Cohesion: 0.33
Nodes (6): due_rules(), Interval, Daily, Never, Weekly, is_due()

### Community 148 - "classify"
Cohesion: 0.43
Nodes (7): Class, BuildDir, Ignore, Skip, Source, classify(), is_system_name()

### Community 149 - "resources"
Cohesion: 0.29
Nodes (6): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, $schema

### Community 151 - "KI-Benchmark"
Cohesion: 0.33
Nodes (5): Auswertung, Bekannte Grenzen, KI-Benchmark, Lauf, Vorbereitung (Linux)

### Community 152 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 153 - "run"
Cohesion: 0.33
Nodes (6): init_resource_dir(), init(), init(), run(), init(), init_bundle_dir()

### Community 154 - "MockLlm"
Cohesion: 0.60
Nodes (5): CutInputsLlm, CuttingLlm, MeteredLlm, MockLlm, TimedLlm

### Community 155 - "MockSession"
Cohesion: 0.47
Nodes (3): Counters, MockExec, MockSession

### Community 156 - "Availability"
Cohesion: 0.33
Nodes (6): Availability, Available, availability(), NotConfigured, Portable, is_portable()

### Community 157 - "not_podman"
Cohesion: 0.53
Nodes (5): is_podman(), not_podman(), only_podman_is_accepted(), product_name(), version()

### Community 158 - "[1.2.0] - 2026-12-08"
Cohesion: 0.40
Nodes (5): [1.2.0] - 2026-12-08, Behoben, Bekannte Einschränkungen, Geändert, Hinzugefügt

### Community 159 - "artifact-manifest.sh"
Cohesion: 0.60
Nodes (3): die(), manifest(), artifact-manifest.sh script

### Community 160 - "export-image-archives.sh"
Cohesion: 0.70
Nodes (4): image_ids_of(), platform_digest(), export-image-archives.sh script, sha256_of()

### Community 161 - "sha256_file"
Cohesion: 0.40
Nodes (3): CountingReader<R>, file_hash_is_sha256_hex(), sha256_file()

### Community 162 - "fetch-llama-server.sh"
Cohesion: 0.83
Nodes (3): fetch-llama-server.sh script, sha256_of(), unzip_to()

### Community 163 - "numbers_match"
Cohesion: 0.50
Nodes (3): close(), numbers(), numbers_match()

### Community 165 - "pin-models.sh"
Cohesion: 1.00
Nodes (3): files_at(), get(), pin-models.sh script

### Community 166 - "release-stage.sh"
Cohesion: 0.83
Nodes (3): contained(), published(), release-stage.sh script

### Community 168 - "language_rules"
Cohesion: 0.67
Nodes (4): java_input_rule(), language_rules(), multi_language_rules(), python_input_rule()

### Community 169 - "VariationState"
Cohesion: 0.50
Nodes (4): VariationState, Failed, Ok, Skipped

### Community 170 - "check_error_text"
Cohesion: 0.67
Nodes (3): check_error_text(), error_texts_are_german(), install_error_text()

### Community 171 - "RetryPolicy"
Cohesion: 0.50
Nodes (4): CONNECT_POLICY, FAST, QUICK_POLICY, RetryPolicy

### Community 175 - "candidate_hosts"
Cohesion: 0.67
Nodes (3): discovered_podman_host(), candidate_hosts(), docker_host_env_overrides_candidates()

## Knowledge Gaps
- **156 isolated node(s):** `RFC-8410`, `code-pruefer`, `ClassOnly`, `MethodDemo`, `Comma` (+151 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1339 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `images` connect `images` to `steps`, `docker_integration.rs`, `env`, `image_bundle.rs`, `outputs`, `lib.rs`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `AiError` (e.g. with `check_variations()` and `delete_model()`) actually correct?**
  _`AiError` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `RFC-8410`, `code-pruefer`, `ClassOnly` to the rest of the system?**
  _156 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `pipeline.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.021051518036602136 - nodes in this community are weakly interconnected._
- **Why does `AiError` connect `AiError` to `pipeline.rs`, `llama.rs`, `models.rs`, `.new`, `ocr_fix.rs`, `Endpoint`, `variation.rs`, `StepOutput`, `MockSession`, `lib.rs`, `eta.rs`, `LlamaClient`, `check_scenarios`, `status`, `generate`, `run`, `ChatRequest`, `import_for`, `start_locked`, `ai/mod.rs`, `.generate_api`, `run_check`, `with_recovery`, `Output`, `.calls`, `StepOutput`, `free_port`, `RuntimeFault`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `RunnerError` (e.g. with `.handle()` and `.fail()`) actually correct?**
  _`RunnerError` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `template.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.057967313585291114 - nodes in this community are weakly interconnected._