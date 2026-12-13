# Graph Report - Code-Prüfer  (2026-12-13)

## Corpus Check
- 157 files · ~294,140 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 25 file(s) not represented in the graph (top: .jsonl 13, (none) 5, .css 2)

## Summary
- 4597 nodes · 11066 edges · 177 communities (159 shown, 18 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 714 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- pipeline.rs
- sources_import.rs
- docker.rs
- podman_setup.rs
- docker_integration.rs
- engine.rs
- Output
- llama.rs
- .new
- runner/mod.rs
- LanguageConfig
- eta.rs
- api.ts
- prompts.rs
- ocr_fix.rs
- lib.rs
- DocsError
- variation.rs
- evaluate.py
- gguf.rs
- package.json
- images.rs
- multi_file.rs
- prepare.rs
- models.rs
- compare.rs
- CodeEditor.tsx
- deploy
- AiPanel.tsx
- generate
- cleanup.rs
- ai/mod.rs
- AiError
- prompt_tolerance.rs
- pdf.rs
- win.rs
- applog.rs
- monitor
- steps
- RunnerError
- status
- Progress
- picker.rs
- api_task.rs
- check_scenarios
- ai_integration.rs
- app_update.rs
- build-site.mjs
- podman_path
- pdf_guard.rs
- LlamaClient
- java.rs
- template.rs
- worker.rs
- SettingsDialog.tsx
- mac.rs
- Änderungsprotokoll
- release
- layout.rs
- steps
- catalog
- .generate_api
- ki_bench.rs
- ChatMessage
- api_tests.rs
- ocr/mod.rs
- start_server
- steps
- check
- check_output
- ensure_running_with
- Verify
- steps
- Code-Prüfer
- ResultsPanel.tsx
- limits.rs
- proc_guard.rs
- steps
- import_for
- docs_worker.rs
- no_input.rs
- sources.rs
- project.rs
- Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker
- images
- env
- with
- api_multi_solution_messages
- run_check
- supervise
- 6. Bausteine
- .chat
- ModelSetup.tsx
- .health
- super
- react
- TestCaseEditor.tsx
- try_host
- with_recovery
- signpath-stage.mjs
- build-site.test.mjs
- compilerOptions
- Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)
- Sandbox
- python.rs
- updater.mjs
- env
- repair_with
- .chat_n_once
- CONTRIBUTING.md
- image_bundle.rs
- App-Updater
- docker_detect.rs
- OutputTemplate
- site-screenshots.mjs
- solution_messages
- check
- placeholder_kind
- Einrichtung – Schritt für Schritt
- mockBackend.ts
- StepOutput
- tauri.conf.json
- download_and_install
- check-site-links.mjs
- Warum warnt Windows bzw. macOS beim Installieren?
- RuntimeFault
- MockLlm
- bundle
- Event
- check_document
- steps
- WireError
- updates
- env
- bundle-windows
- pr
- outputs
- run
- Phase
- decoded_size
- outputs
- TestStatus
- http_client
- CappedBuffer
- resources
- resources
- KI-Benchmark
- default.json
- part_set
- MockSession
- [1.2.0] - 2026-12-08
- artifact-manifest.sh
- export-image-archives.sh
- AiGate
- pin-models.sh
- release-stage.sh
- VariationState
- fetch-llama-server.sh
- fetch-podman-installer.sh
- fetch-model.sh
- ApiKind
- Role
- SelectedModel
- TestSource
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

## Communities (177 total, 18 thin omitted)

### Community 0 - "pipeline.rs"
Cohesion: 0.02
Nodes (169): all_crash_input_is_invalid_not_dropped(), Alternative, alternatives(), alternatives_list_the_minority_outputs(), API_TASK_REASON, as_stdin(), cap_for_method_demo(), chars() (+161 more)

### Community 1 - "sources_import.rs"
Cohesion: 0.06
Nodes (70): BUILD_DIRS, choose_language(), Class, BuildDir, Ignore, Skip, Source, classify() (+62 more)

### Community 2 - "docker.rs"
Cohesion: 0.04
Nodes (52): discovered_podman_host(), at_most_three_sandboxes_at_once(), candidate_hosts(), CONNECT_POLICY, CountingReader, CountingReader<R>, describe_error(), docker_host_env_overrides_candidates() (+44 more)

### Community 3 - "podman_setup.rs"
Cohesion: 0.05
Nodes (71): install_podman(), bundled_installer(), cli_exit_code(), cli_exit_codes(), decode_wsl_output(), elevated_script(), elevated_script_checks_the_copy_and_installs_for_all_users(), encode_ps() (+63 more)

### Community 4 - "docker_integration.rs"
Cohesion: 0.07
Nodes (64): environment, needs, outputs, runs-on, strategy, strategy, arch, file_arch (+56 more)

### Community 5 - "engine.rs"
Cohesion: 0.05
Nodes (65): acknowledge_migration(), choice_serializes_for_frontend(), ChoiceSource, Config, Default, Registry, CONFIG_DIR, config_dir() (+57 more)

### Community 6 - "Output"
Cohesion: 0.06
Nodes (23): cancellable(), CompileOutcome, Connection, Counters, engine_progress_text(), ExecInner, Executor, InFlight (+15 more)

### Community 7 - "llama.rs"
Cohesion: 0.04
Nodes (60): API_KEY_ENV, api_keys_are_random_hex(), available_memory(), batch_thread_count(), batch_threads_are_the_physical_cores(), CACHE_RAM_MIB, CONNECT_TIMEOUT, context_exceeded() (+52 more)

### Community 8 - ".new"
Cohesion: 0.13
Nodes (62): cancellation_stops_the_flow(), clear_majority_skips_repairs(), constant_output_without_input_hint_is_only_yellow(), cut_off_inputs_answer_is_salvaged_without_second_request(), failed_structure_step_still_requests_inputs(), failing_forced_empty_input_is_only_dropped(), first_round_is_one_request_with_n_answers(), generate_with() (+54 more)

### Community 9 - "runner/mod.rs"
Cohesion: 0.08
Nodes (52): ends_with_newline(), ai_prompt_tolerance_respects_forbidden_newline(), ai_template_check_uses_cleaned_output(), ai_test_tolerates_prompt(), apply_template_check(), apply_template_check_to(), bad_files_are_rejected_before_engine_access(), block_on() (+44 more)

### Community 10 - "LanguageConfig"
Cohesion: 0.07
Nodes (44): list_languages(), DEV_OVERRIDES, EntryError, EntryPoint, FILE_PLACEHOLDER, FILES_PLACEHOLDER, fixed_entry(), get() (+36 more)

### Community 11 - "eta.rs"
Cohesion: 0.07
Nodes (40): answers_of_one_request_are_combined(), BLEND_TOKENS, covered_seconds(), default_speeds(), defaults_are_the_slow_assumption(), eta_range(), EtaRange, format_range() (+32 more)

### Community 12 - "api.ts"
Cohesion: 0.08
Nodes (55): acknowledgeEngineNotice(), aiStatus(), applyVariation(), cancelVariations(), checkForUpdate(), checkVariations(), ConfidenceLevel, DiffKind (+47 more)

### Community 13 - "prompts.rs"
Cohesion: 0.05
Nodes (58): API_SOLUTION_RULES, Block, class_name_from_task(), class_name_from_task_sheet(), CODE_STOP, COMMON_SYSTEM, common_system_prompt_is_unchanged(), extract_blocks() (+50 more)

### Community 14 - "ocr_fix.rs"
Cohesion: 0.07
Nodes (49): added_lines_and_content_are_rejected(), Answer, apply_fixes(), check(), confusable(), CONFUSABLE, edit_distance(), edit_distance_counts_characters() (+41 more)

### Community 15 - "lib.rs"
Cohesion: 0.05
Nodes (30): start(), acknowledge_engine_notice(), AI_EVENT, ai_status(), check_for_update(), check_variations(), delete_model(), docker_status() (+22 more)

### Community 16 - "DocsError"
Cohesion: 0.07
Nodes (46): data_url(), detect(), detect_checks_extension_and_content(), DocsError, Invalid, Mismatch, OcrUnavailable, Read (+38 more)

### Community 17 - "variation.rs"
Cohesion: 0.06
Nodes (51): assignment_target(), ch(), Change, code_mask(), collapse_ws(), describe(), explain_messages(), EXPLAIN_SYSTEM (+43 more)

### Community 18 - "evaluate.py"
Cohesion: 0.07
Nodes (21): ApiReference, check_tasks(), classify(), close(), fmt(), java_test_source(), label_of(), load_runs() (+13 more)

### Community 19 - "gguf.rs"
Cohesion: 0.06
Nodes (24): ARRAY, Builder, check_header(), implausible_headers_are_refused(), MAX_ARRAY_LEN, MAX_DIMS, MAX_KEY_BYTES, MAX_KV (+16 more)

### Community 20 - "package.json"
Cohesion: 0.05
Nodes (47): dependencies, monaco-editor@0.58.0, @monaco-editor/react@4.7.0, react@19.3.1, react-dom@19.3.1, @tauri-apps/plugin-opener@2.7.3, devDependencies, marked@18.4.0 (+39 more)

### Community 21 - "images.rs"
Cohesion: 0.09
Nodes (44): arch_mapping(), archive_path(), archive_path_selection(), ArchiveDigests, bundle_dir(), BUNDLE_DIR, BUNDLE_SUBDIR, bundled_archive() (+36 more)

### Community 22 - "multi_file.rs"
Cohesion: 0.07
Nodes (48): bare_word(), blocks_closed(), closed_blocks(), expected_files(), extract_files(), ExtractedFiles, file_blocks(), file_name() (+40 more)

### Community 23 - "prepare.rs"
Cohesion: 0.07
Nodes (41): BORDER_COLUMN_SHARE, border_columns(), choose_scale(), content_bounds(), content_bounds_crop_with_margin(), CONTENT_THRESHOLD, contrast_is_stretched(), CROP_MARGIN (+33 more)

### Community 24 - "models.rs"
Cohesion: 0.06
Nodes (39): ai_available(), CATALOG, CATALOG_JSON, CHUNK, CONFIG_DIR, CONFIG_FILE, CONFIG_LOCK, content_range_and_percent() (+31 more)

### Community 25 - "compare.rs"
Cohesion: 0.07
Nodes (35): CompareMode, Float, Lines, Tokens, crlf_and_cr_become_lf(), diff_handles_empty_sides(), diff_marks_missing_and_extra_lines(), diff_of_equal_texts_is_all_equal() (+27 more)

### Community 26 - "CodeEditor.tsx"
Cohesion: 0.10
Nodes (40): JAVA, PY, SourceFile, SourcePickKind, SourcesInfo, clamp(), CodeEditor(), maxHeight() (+32 more)

### Community 27 - "deploy"
Cohesion: 0.05
Nodes (43): if, name, permissions, runs-on, steps, concurrency, cancel-in-progress, group (+35 more)

### Community 28 - "AiPanel.tsx"
Cohesion: 0.08
Nodes (41): AiProgress, AiStatus, applyOcrFixes(), cancelAi(), CANCELLED, GenerateResult, generateTests(), ImportResult (+33 more)

### Community 29 - "generate"
Cohesion: 0.15
Nodes (40): AiProgress, api_model(), api_task_result(), block_on(), blocks(), cancel_while_solutions_are_written(), class_task_gets_test_programs(), class_task_in_a_language_without_test_programs_is_reported() (+32 more)

### Community 30 - "cleanup.rs"
Cohesion: 0.11
Nodes (37): app_repos_are_own_registry(), broken_tags_kept(), classify(), CleanupReport, core(), current_with_pre_release(), dev_and_foreign_never_removed(), higher_versions_kept() (+29 more)

### Community 31 - "ai/mod.rs"
Cohesion: 0.08
Nodes (31): Runtime, cancel_kind(), cancel_kind_only_hits_that_kind(), cancel_where(), hex_is_lowercase(), NEXT_OP, Operation, OperationKind (+23 more)

### Community 32 - "AiError"
Cohesion: 0.11
Nodes (20): ChatRequest, ChatResponse, Llm, AiError, Cancelled, Http, Other, RuntimeMissing (+12 more)

### Community 33 - "prompt_tolerance.rs"
Cohesion: 0.11
Nodes (40): analyze(), budget_counts_tokens(), exact_lines_mode(), has_result_stem(), INF, is_keyword_line(), is_prompt_fragment(), java_print_prompts_before_scanner() (+32 more)

### Community 34 - "pdf.rs"
Cohesion: 0.09
Nodes (24): MAX_PAGES, damaged(), extract(), gaps_inside_a_string_become_spaces(), garbage_gives_german_error(), guard_enabled(), guarded(), INNER_GAP_EMS (+16 more)

### Community 35 - "win.rs"
Cohesion: 0.09
Nodes (15): Apartment, bytes_from_stream(), decode(), engine(), LANGUAGE_HINT, load_pdf(), max_dimension(), max_image_dimension() (+7 more)

### Community 36 - "applog.rs"
Cohesion: 0.10
Nodes (27): add_secret(), DIR, events_are_written_redacted_with_timestamp(), failed_rotation_stops_writing_instead_of_growing(), FILE, FILE_NAME, file_rotates_and_keeps_one_old_generation(), home_dir() (+19 more)

### Community 37 - "monitor"
Cohesion: 0.08
Nodes (33): classify(), crash_explanations(), exit(), exit_status_beats_hang_verdict_beats_transport_error(), ExitInfo, ExitReason, Hung, Natural (+25 more)

### Community 38 - "steps"
Cohesion: 0.05
Nodes (37): permissions, runs-on, steps, strategy, concurrency, cancel-in-progress, group, ACTOR (+29 more)

### Community 39 - "RunnerError"
Cohesion: 0.09
Nodes (28): prepare_images(), spawn_cleanup(), update_images(), connect(), connect_policy(), connect_quick(), engine_arch(), image_exists() (+20 more)

### Community 40 - "status"
Cohesion: 0.15
Nodes (36): AiConfig, AiStatus, config_dir(), config_roundtrip_and_tolerance(), delete(), file_len(), import_for_unpinned_entry_attributes_unverified_files(), imported_path() (+28 more)

### Community 41 - "Progress"
Cohesion: 0.11
Nodes (25): PullProgress, check_limits(), collect_outputs(), collect_outputs_checks_limits_before_engine_access(), CollectedOutputs, compile_in_sandbox(), Compiled, memory_limit_applied() (+17 more)

### Community 42 - "picker.rs"
Cohesion: 0.11
Nodes (28): pick_files(), dialog_filters(), dialog_spec(), drops_never_push_out_other_selections(), Entry, MAX_ENTRIES, MAX_SOURCE_ENTRIES, Picked (+20 more)

### Community 43 - "api_task.rs"
Cohesion: 0.10
Nodes (36): api_class_name(), api_task_kind(), BACKWARDS, backwards_is_a_method_demo_task(), backwards_is_a_program(), bank_account_is_class_only(), benchmark_tasks_keep_their_kind(), class_and_io_tasks_are_no_method_demo_tasks() (+28 more)

### Community 44 - "check_scenarios"
Cohesion: 0.14
Nodes (19): ask(), check(), check_inner(), check_inputs(), check_scenarios(), Ctx, explain_schema(), json_request() (+11 more)

### Community 45 - "ai_integration.rs"
Cohesion: 0.12
Nodes (23): cli(), engine_running(), kill_server_later(), killed_runtime_is_restarted_once_per_step(), llama_server_answers_with_json_schema(), llama_server_hardening(), local(), lost_connection_to_a_healthy_runtime_does_not_restart_it() (+15 more)

### Community 46 - "app_update.rs"
Cohesion: 0.08
Nodes (23): Availability, Available, availability(), NotConfigured, Portable, CHECK_LOCK, CHECK_TIMEOUT, clean_notes() (+15 more)

### Community 47 - "build-site.mjs"
Cohesion: 0.11
Nodes (33): ALLOWED_SCHEMES, ASSET_PATTERNS, breadcrumbJsonLd(), build(), checkSitemapText(), DOC_BY_SRC, docBody(), DOCS (+25 more)

### Community 48 - "podman_path"
Cohesion: 0.10
Nodes (25): ensure_running(), failed_commands_are_described(), launch(), machine_selection_prefers_default(), output_detail(), pick_machine(), podman_info_summary(), podman_path() (+17 more)

### Community 49 - "pdf_guard.rs"
Cohesion: 0.13
Nodes (31): account(), check_raw(), do_operands_are_found(), Filter, Ascii85, Flate, filter_from_name(), Lzw (+23 more)

### Community 50 - "LlamaClient"
Cohesion: 0.16
Nodes (22): Endpoint, ensure_running(), Instance, LlamaClient, probe_health(), probe_http(), probe_loop(), probe_slots() (+14 more)

### Community 51 - "java.rs"
Cohesion: 0.14
Nodes (31): accepts_parameter_variants(), analyze(), choose_main(), DEFAULT_CLASS, finds_main_in_any_class(), folder(), has(), ignores_comments_and_strings() (+23 more)

### Community 52 - "template.rs"
Cohesion: 0.10
Nodes (33): accept_templates(), Declared, declared_placeholder_tokens(), declared_placeholders(), detect_templates(), detects_placeholder_block_after_intro(), EXAMPLE_GAP, EXAMPLE_INTROS (+25 more)

### Community 53 - "worker.rs"
Cohesion: 0.09
Nodes (23): skip_guard_for_self_test(), child_main(), ChildGuard, EXIT_GRACE, MAX_HEADER_BYTES, MAX_OUTPUT_BYTES, MEMORY_LIMIT, MIB (+15 more)

### Community 54 - "SettingsDialog.tsx"
Cohesion: 0.12
Nodes (29): DockerStatus, ENGINE_NAME, EngineChoice, PodmanOutdated, UpdateInfo, UpdateInterval, EngineNotices(), EngineSettings() (+21 more)

### Community 55 - "mac.rs"
Cohesion: 0.10
Nodes (12): load_pdf(), pdf_error(), recognize_data(), recognize_image(), recognize_pdf_pages(), render_page(), render_pdf_preview(), restore() (+4 more)

### Community 56 - "Änderungsprotokoll"
Cohesion: 0.06
Nodes (32): [1.0.0] - 2026-11-03, [1.0.1] - 2026-11-04, [1.0.2] - 2026-11-06, [1.0.3] - 2026-11-07, [1.1.0] - 2026-11-16, [1.1.1] - 2026-11-16, [1.1.2] - 2026-11-26, [1.2.1] - 2026-12-13 (+24 more)

### Community 57 - "release"
Cohesion: 0.08
Nodes (32): Code signing policy, Release process, Team roles, What is signed, Abbruch nach der Abnahme, Ablauf, Abnehmen oder ablehnen, Grenzen (+24 more)

### Community 58 - "layout.rs"
Cohesion: 0.14
Nodes (26): CW, empty_input_gives_empty_text(), group_lines(), INDENT_CLUSTER_CHARS, indentations(), LH, Line, lower_quartile() (+18 more)

### Community 59 - "steps"
Cohesion: 0.08
Nodes (29): concurrency, cancel-in-progress, group, runs-on, steps, jobs, frontend, rust (+21 more)

### Community 60 - "catalog"
Cohesion: 0.12
Nodes (28): bundled_catalog_is_valid(), catalog(), catalog_installed(), CatalogFile, CatalogModel, CatalogRoot, effective_files(), effective_files_keep_one_variant() (+20 more)

### Community 61 - ".generate_api"
Cohesion: 0.14
Nodes (6): Attempt, Attempt<S>, close_all(), first_fatal(), parse_json(), Run<'_, L, E, P>

### Community 62 - "ki_bench.rs"
Cohesion: 0.14
Nodes (9): BenchLlm, done_runs(), env(), env_num(), ki_bench(), load_tasks(), repo_root(), request_kind() (+1 more)

### Community 63 - "ChatMessage"
Cohesion: 0.15
Nodes (25): ChatMessage, all_steps_share_the_same_prefix(), answer_sentence(), api_prompts_name_class_and_signatures(), comment_marker(), input_ignored_repair_messages(), input_ignored_repair_messages_in(), more_programs_messages() (+17 more)

### Community 64 - "api_tests.rs"
Cohesion: 0.16
Nodes (23): ApiEvidence, confidence_rule_of_issue_59(), crash(), decide_api_confidence(), discard_disagree_and_crash(), every_failed_solution_is_repaired(), evidence(), GREEN_MIN_TESTS (+15 more)

### Community 65 - "ocr/mod.rs"
Cohesion: 0.13
Nodes (22): AVAILABLE, check_image_dimensions(), chunk(), crc32(), decoder_limits_are_recognized(), image_size_is_checked_from_the_header(), is_limit_error(), MAX_IMAGE_PIXELS (+14 more)

### Community 66 - "start_server"
Cohesion: 0.11
Nodes (21): api_key_in_environment_and_foreign_llama_variables_removed(), args_for_log(), ChatTemplate, BuiltinChatml, FromModel, config(), ctx_size(), drain_lines() (+13 more)

### Community 67 - "steps"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, BASE, GH_REPO, GH_TOKEN, jobs, pin (+16 more)

### Community 68 - "check"
Cohesion: 0.13
Nodes (21): Walker, check(), due_rules(), endpoint(), info(), Interval, Daily, Never (+13 more)

### Community 69 - "check_output"
Cohesion: 0.15
Nodes (25): runtime_fault_texts(), templates_contradicting_an_example_are_dropped(), check_output(), example_sentences_are_no_templates(), line_matches(), line_matches_with(), lines(), long_lines_are_fast() (+17 more)

### Community 70 - "ensure_running_with"
Cohesion: 0.13
Nodes (11): EngineOps, ensure(), ensure_running_is_a_no_op_when_engine_answers(), ensure_running_reports_launch_errors_and_timeouts(), ensure_running_starts_podman_and_refreshes_its_endpoint(), ensure_running_waits_for_a_start_in_progress(), ensure_running_with(), messages_are_german_and_actionable() (+3 more)

### Community 71 - "Verify"
Cohesion: 0.21
Nodes (14): bundle_for(), check(), EngineStore, ensure_image(), execute(), ImagesReport, load_checked(), normalize_id() (+6 more)

### Community 72 - "steps"
Cohesion: 0.08
Nodes (23): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, pull-request, name (+15 more)

### Community 73 - "Code-Prüfer"
Cohesion: 0.08
Nodes (24): 10. Weiterentwickeln und Lizenz, 1. Was ist der Code-Prüfer?, 2. Was du brauchst (Systemvoraussetzungen), 3. Installation Schritt für Schritt, 4. Erster Start, 5. So funktioniert das Programm, 6. Bedienung Schritt für Schritt, 7. Häufige Probleme und Lösungen (+16 more)

### Community 74 - "ResultsPanel.tsx"
Cohesion: 0.16
Nodes (21): DiffLine, RunReport, StepOutput, TestResult, TestStatus, VariationResult, DiffView(), PREFIX (+13 more)

### Community 75 - "limits.rs"
Cohesion: 0.21
Nodes (20): Clause, clauses(), End, fits(), is_var(), JOINT_WORDS, lim(), Limits (+12 more)

### Community 76 - "proc_guard.rs"
Cohesion: 0.10
Nodes (6): System, ADDRESS_SPACE_SLACK, KillJob, MEMORY_POLL, resident_bytes(), resident_memory_of_this_process()

### Community 77 - "steps"
Cohesion: 0.09
Nodes (22): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, publish, name (+14 more)

### Community 78 - "import_for"
Cohesion: 0.21
Nodes (19): hex(), check_gguf_file(), copy_to_part(), download(), download_file(), download_resumes_verifies_and_renames(), ensure_ai_available(), gib() (+11 more)

### Community 79 - "docs_worker.rs"
Cohesion: 0.23
Nodes (20): bomb_pdf(), bomb_pdf_is_rejected_by_the_checks(), config(), errors_of_the_import_keep_their_wording(), flooding_and_garbage_output(), hanging_worker_is_killed(), import_err(), memory_limit_of_the_worker() (+12 more)

### Community 80 - "no_input.rs"
Cohesion: 0.15
Nodes (22): BANK_ACCOUNT, CONTEXT_WORDS, default_or_example_value(), DEFAULT_STEMS, default_values_of_attributes_are_no_fixed_values(), EXAMPLE_WORDS, fixed_values_need_a_real_number_and_a_variable_word(), has_fixed_value_hint() (+14 more)

### Community 81 - "sources.rs"
Cohesion: 0.20
Nodes (20): normalize_newlines(), MAX_INPUT_BYTES, clean_content(), dangerous_or_odd_paths_are_rejected(), err(), files(), files_are_cleaned(), java() (+12 more)

### Community 82 - "project.rs"
Cohesion: 0.23
Nodes (20): BuildPlan, expand(), files(), inspect(), inspect_reports_without_engine(), java(), JAVA, java_file_names_and_warnings() (+12 more)

### Community 83 - "Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker"
Cohesion: 0.09
Nodes (21): 10. Verteilung und Paketierung, 11. Grenzen des Ansatzes (offen kommunizieren), 12. Vor der Entscheidung zu erledigen (Validierungsplan), 13. Quellen (Auswahl), 1. Projektziel und harte Anforderungen, 2. Zentrale Designentscheidung (wichtigste Best Practice), 3. Empfohlene Pipeline pro Aufgabe, 4. Modellauswahl (+13 more)

### Community 84 - "images"
Cohesion: 0.10
Nodes (21): needs, outputs, permissions, runs-on, permissions, concurrency, cancel-in-progress, group (+13 more)

### Community 85 - "env"
Cohesion: 0.09
Nodes (22): ACTOR, ARCHIVE_JAVA, ARCHIVE_PYTHON, CATALOG_MANIFEST, EVENT_PR, EVENT_SHA, GH_REPO, GH_TOKEN (+14 more)

### Community 86 - "with"
Cohesion: 0.09
Nodes (22): with, api-token, artifact-configuration-slug, compression-level, github-artifact-id, if-no-files-found, merge-multiple, name (+14 more)

### Community 87 - "api_multi_solution_messages"
Cohesion: 0.15
Nodes (19): FileLayout, api_context_lines(), api_language_rules(), api_multi_language_rules(), api_multi_solution_messages(), api_solution_messages(), ApiContext, code_prefill() (+11 more)

### Community 88 - "run_check"
Cohesion: 0.23
Nodes (21): block_on(), correct_code_is_ok(), different_replacement_counts_skip_the_scenario(), ineffective_scenario_is_skipped(), inputs_case_compares_with_the_reference(), is_explain(), is_scenarios(), llm() (+13 more)

### Community 89 - "supervise"
Cohesion: 0.18
Nodes (17): DocsError, Failure, Crashed, Memory, failure_message(), failure_messages_are_german(), Protocol, Timeout (+9 more)

### Community 90 - "6. Bausteine"
Cohesion: 0.10
Nodes (20): 1. Leitlinien, 2. Typografie, 3. Abstände (4/8-px-Raster), 4. Radius, Größen, Bewegung, 5. Farbrollen, 6. Bausteine, 7. Layout, 8. Begründung (+12 more)

### Community 91 - ".chat"
Cohesion: 0.17
Nodes (15): BusyGuard, cancel_stops_a_request_with_n_answers(), client_restarts_once_and_repeats_the_step(), client_without_restart_reports_the_fault(), endpoint(), fake_server(), keep_alive_server(), local_http() (+7 more)

### Community 92 - "ModelSetup.tsx"
Cohesion: 0.18
Nodes (19): deleteModel(), downloadModel(), formatGb(), importModel(), ModelInfo, ModelsProgress, onModelsProgress(), openLogDir() (+11 more)

### Community 93 - ".health"
Cohesion: 0.14
Nodes (17): at(), FAST, HealthTracker, http_hang_needs_120_s_and_4_failed_probes(), inference_hang_only_while_busy(), parse_slots(), REAL_TIMING, slot() (+9 more)

### Community 94 - "super"
Cohesion: 0.18
Nodes (14): body(), document_text(), DOCUMENT_XML, docx(), DocxText, extract(), images_are_reported(), invalid() (+6 more)

### Community 95 - "react"
Cohesion: 0.16
Nodes (17): react, formatMb(), installUpdate(), UpdateOffer, Modal(), Props, panelId(), Props (+9 more)

### Community 96 - "TestCaseEditor.tsx"
Cohesion: 0.17
Nodes (18): AlternativeOutput, CompareMode, MAX_TOLERANCE, TestCase, CompareModeSelect(), Kind, parseTolerance(), Props (+10 more)

### Community 97 - "try_host"
Cohesion: 0.16
Nodes (16): AttemptError, Timeout, Unreachable, connect_gives_up_with_reason(), connect_retries_with_backoff_until_engine_answers(), connect_with(), failure_reason(), hosts() (+8 more)

### Community 98 - "with_recovery"
Cohesion: 0.16
Nodes (13): concurrent_steps_share_a_failed_restart(), concurrent_steps_share_one_restart(), crash(), Identity, one_fault_one_restart_two_attempts(), RecoveryGate, restart_budget_is_per_step(), Scripted (+5 more)

### Community 99 - "signpath-stage.mjs"
Cohesion: 0.26
Nodes (17): Ablauf im Workflow, Warum so (Abwägung), apply(), args, classify(), env(), fail(), handle() (+9 more)

### Community 100 - "build-site.test.mjs"
Cohesion: 0.15
Nodes (15): assetNames(), checkHref(), checkTokens(), decodeEntities(), downloads(), excerpt(), findUnfinished(), makeSlugger() (+7 more)

### Community 101 - "compilerOptions"
Cohesion: 0.11
Nodes (18): compilerOptions, allowImportingTsExtensions, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+10 more)

### Community 102 - "Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)"
Cohesion: 0.11
Nodes (18): 10. Release-Workflow, 11. Konventionen, 12. Eine neue Programmiersprache hinzufügen, 13. Ein neues KI-Modell hinzufügen, 14. Beitragsablauf (Branch und Pull Request), 16. Weitere Dokumente, 17. Website (GitHub Pages), 1. Architektur (+10 more)

### Community 103 - "Sandbox"
Cohesion: 0.22
Nodes (6): active(), ExecOutput, kill_outcome(), kill_outcome_accepts_only_a_clean_sandbox(), kill_run(), Sandbox

### Community 104 - "python.rs"
Cohesion: 0.23
Nodes (16): python_project(), auto_start(), DEFAULT_START, has_main_guard(), in_root(), is_importable(), main_guard_variants(), module_name() (+8 more)

### Community 105 - "updater.mjs"
Cohesion: 0.22
Nodes (14): RFC-8410, b64(), blake2b512(), [cmd, ...rest], cmdConfig(), cmdManifest(), cmdVerify(), ED25519_SPKI_PREFIX (+6 more)

### Community 106 - "env"
Cohesion: 0.12
Nodes (17): env, AMD64_JAVA, AMD64_PYTHON, BUNDLE_ARTIFACT, BUNDLE_STAGE, DIGESTS_JAVA, DIGESTS_PYTHON, HAS_SIGNPATH_TOKEN (+9 more)

### Community 107 - "repair_with"
Cohesion: 0.18
Nodes (9): PODMAN_PIPE, repair_falls_back_to_rootful_but_never_drops_limits(), repair_recreates_the_machine_and_probes(), repair_sim(), repair_with(), Repaired, Recreated, Rootful (+1 more)

### Community 108 - ".chat_n_once"
Cohesion: 0.24
Nodes (12): assemble_answer(), completion_body(), completion_body_n(), full_prompt(), parse_answers(), parse_cached_prompt_tokens(), parse_completion(), parse_completions() (+4 more)

### Community 109 - "CONTRIBUTING.md"
Cohesion: 0.23
Nodes (5): Privacy policy, Sicherheit, Sicherheitslücke melden, Unterstützte Versionen, Was als Sicherheitslücke gilt

### Community 110 - "image_bundle.rs"
Cohesion: 0.25
Nodes (11): bundle_dir(), cli(), DEV_IMAGE, image_id(), load_via_app(), loads_image_from_bundled_archive(), rmi(), save_gz() (+3 more)

### Community 111 - "App-Updater"
Cohesion: 0.13
Nodes (16): 15. Sicherheit, 1. Schlüssel erzeugen (lokal, nie in CI), 2. GitHub einrichten, 3. Erstes Release mit Updater, App-Updater, Der Dialog, Echtes Update unter Windows/macOS (empfohlen vor dem ersten produktiven Einsatz), Einrichtung durch Bernhard (einmalig) (+8 more)

### Community 112 - "docker_detect.rs"
Cohesion: 0.24
Nodes (13): classify(), detect(), detect_engine(), DockerStatus, NotInstalled, NotRunning, Ok, ok_status() (+5 more)

### Community 113 - "OutputTemplate"
Cohesion: 0.23
Nodes (15): block_template(), compatible(), contains_token(), is_ellipsis_line(), joining_keeps_fixed_text_and_prefers_the_block_after_an_intro(), line_starts(), merge_chains(), OutputTemplate (+7 more)

### Community 114 - "site-screenshots.mjs"
Cohesion: 0.15
Nodes (9): capture(), { chromium }, IMG, require, ROOT, settle(), SMALLER, toWebp() (+1 more)

### Community 115 - "solution_messages"
Cohesion: 0.17
Nodes (13): context_separator(), inputs_messages(), inputs_prompt_contains_format_examples_constraints(), inputs_schema(), InputsContext, prompts_contain_task_and_rules(), push_solution_context(), solution_messages() (+5 more)

### Community 116 - "check"
Cohesion: 0.26
Nodes (15): bomb_pdf(), check(), decompression_bomb_is_rejected(), deflate(), forms_pdf(), inherited_resources_without_recursion_are_fine(), load(), nesting_depth_and_fan_out() (+7 more)

### Community 117 - "placeholder_kind"
Cohesion: 0.18
Nodes (13): is_integer(), match_from(), placeholder_kind(), placeholder_kinds(), PlaceholderKind, Decimal, Integer, Text (+5 more)

### Community 118 - "Einrichtung – Schritt für Schritt"
Cohesion: 0.14
Nodes (14): 1. Voraussetzungen im Repository (erledigt), 2. MFA einschalten, 3. Antrag bei der SignPath Foundation, 4. SignPath einrichten (nach der Zusage), 5. GitHub einrichten, 6. Testlauf mit Test-Signing (= QAS-Lauf), 7. Erster echter Release, Einrichtung – Schritt für Schritt (+6 more)

### Community 119 - "mockBackend.ts"
Cohesion: 0.19
Nodes (13): @tauri-apps/api@2.12.5, @tauri-apps/api, InstallProgress, RunRequest, VariationRequest, AI, IMPORTED, IMPORTED_SOURCES (+5 more)

### Community 120 - "StepOutput"
Cohesion: 0.25
Nodes (8): Ctx<'_, E>, output_for(), shown_output(), step(), Verdict, Differs, Same, Unclear

### Community 121 - "tauri.conf.json"
Cohesion: 0.14
Nodes (13): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+5 more)

### Community 122 - "download_and_install"
Cohesion: 0.17
Nodes (8): check_error_text(), download_and_install(), error_texts_are_german(), install_error_text(), InstallProgress, Download, Installing, install_update()

### Community 123 - "check-site-links.mjs"
Cohesion: 0.17
Nodes (10): CSP, UNFINISHED_MARK, decode(), errors, htmlFiles, idCache, idsOf(), OUT (+2 more)

### Community 124 - "Warum warnt Windows bzw. macOS beim Installieren?"
Cohesion: 0.17
Nodes (12): 1. Kurz erklärt: Was ist eine Signatur?, 2. Warum ist der Code-Prüfer nicht signiert?, 3. Windows: Schritt für Schritt, 4. macOS: Schritt für Schritt, 5. Echtheit prüfen, 6. Quellen, Fehlalarm des Virenschutzes melden, Inhalt (+4 more)

### Community 125 - "RuntimeFault"
Cohesion: 0.18
Nodes (7): RuntimeFailure, RuntimeFault, ConnectionLost, Crashed, Hung, Stopped, Unreachable

### Community 126 - "MockLlm"
Cohesion: 0.27
Nodes (11): CutInputsLlm, CuttingLlm, MeteredLlm, MockLlm, qas_structure(), reading_solutions_fail_without_repair_round(), time_llm(), time_req() (+3 more)

### Community 127 - "bundle"
Cohesion: 0.17
Nodes (12): bundle, active, icon, resources, targets, windows, displayLanguageSelector, installerHooks (+4 more)

### Community 128 - "Event"
Cohesion: 0.20
Nodes (9): Event, Eof, Message, Overflow, Message, Done, Failed, Progress (+1 more)

### Community 129 - "check_document"
Cohesion: 0.33
Nodes (6): check_document(), deref(), dict_entry(), page_resources(), Walk, Walk<'a>

### Community 130 - "steps"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, id, if, name, run (+3 more)

### Community 131 - "WireError"
Cohesion: 0.42
Nodes (9): errors_cross_the_process_boundary(), Invalid, WireError, Invalid, Mismatch, OcrUnavailable, TooLarge, TooManyPages (+1 more)

### Community 132 - "updates"
Cohesion: 0.20
Nodes (9): default-days, interval, updates, cooldown, directories, directory, package-ecosystem, schedule (+1 more)

### Community 133 - "env"
Cohesion: 0.20
Nodes (10): env, FILE_ARCH, HAS_APPLE_CERT, LLAMA_PLATFORM, OUTPUT_KEY, QAS_IMAGE_TAG, REPO, TARGET (+2 more)

### Community 134 - "bundle-windows"
Cohesion: 0.20
Nodes (10): environment, needs, outputs, permissions, runs-on, bundle-windows, installer, signed (+2 more)

### Community 135 - "pr"
Cohesion: 0.20
Nodes (10): pr, on, pull_request, workflow_dispatch, description, required, type, branches (+2 more)

### Community 136 - "outputs"
Cohesion: 0.20
Nodes (10): version, catalog, pr, qas_tag, registry, sha, version, if (+2 more)

### Community 137 - "run"
Cohesion: 0.22
Nodes (10): init_resource_dir(), shutdown(), cancel_all(), init(), init(), cancel_ai(), run(), shutdown_background() (+2 more)

### Community 138 - "Phase"
Cohesion: 0.20
Nodes (10): LastProgress, Phase, Correction, Engine, Inputs, Majority, Model, Solutions (+2 more)

### Community 139 - "decoded_size"
Cohesion: 0.38
Nodes (7): ascii85(), Bounded, bounded_decoders(), decoded_size(), Exceeded, flate(), lzw()

### Community 140 - "outputs"
Cohesion: 0.22
Nodes (9): outputs, amd64_java, amd64_python, arm64_java, arm64_python, digests_java, digests_python, image_java (+1 more)

### Community 141 - "TestStatus"
Cohesion: 0.22
Nodes (9): TestStatus, ApiMismatch, Error, Failed, FormatMismatch, Passed, RuntimeError, Timeout (+1 more)

### Community 142 - "http_client"
Cohesion: 0.25
Nodes (5): allowed_url(), download_url(), http_client(), only_hugging_face_hosts_are_allowed(), serve()

### Community 143 - "CappedBuffer"
Cohesion: 0.36
Nodes (4): capped_buffer_cut_utf8_is_lossy_not_panicking(), capped_buffer_exact_limit_not_truncated(), capped_buffer_truncates(), CappedBuffer

### Community 144 - "resources"
Cohesion: 0.25
Nodes (7): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, resources/podman/*, $schema

### Community 145 - "resources"
Cohesion: 0.29
Nodes (6): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, $schema

### Community 146 - "KI-Benchmark"
Cohesion: 0.33
Nodes (5): Auswertung, Bekannte Grenzen, KI-Benchmark, Lauf, Vorbereitung (Linux)

### Community 147 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 148 - "part_set"
Cohesion: 0.47
Nodes (6): part_set(), part_sets(), PartSet, Complete, Invalid, Missing

### Community 149 - "MockSession"
Cohesion: 0.47
Nodes (3): Counters, MockExec, MockSession

### Community 150 - "[1.2.0] - 2026-12-08"
Cohesion: 0.40
Nodes (5): [1.2.0] - 2026-12-08, Behoben, Bekannte Einschränkungen, Geändert, Hinzugefügt

### Community 151 - "artifact-manifest.sh"
Cohesion: 0.60
Nodes (3): die(), manifest(), artifact-manifest.sh script

### Community 152 - "export-image-archives.sh"
Cohesion: 0.70
Nodes (4): image_ids_of(), platform_digest(), export-image-archives.sh script, sha256_of()

### Community 154 - "pin-models.sh"
Cohesion: 1.00
Nodes (3): files_at(), get(), pin-models.sh script

### Community 155 - "release-stage.sh"
Cohesion: 0.83
Nodes (3): contained(), published(), release-stage.sh script

### Community 156 - "VariationState"
Cohesion: 0.50
Nodes (4): VariationState, Failed, Ok, Skipped

### Community 160 - "ApiKind"
Cohesion: 0.67
Nodes (3): ApiKind, ClassOnly, MethodDemo

### Community 161 - "Role"
Cohesion: 0.67
Nodes (3): Role, Assistant, User

### Community 163 - "TestSource"
Cohesion: 0.67
Nodes (3): TestSource, Generated, Sheet

## Knowledge Gaps
- **156 isolated node(s):** `RFC-8410`, `code-pruefer`, `ClassOnly`, `MethodDemo`, `Comma` (+151 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1339 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `images` connect `images` to `steps`, `docker_integration.rs`, `env`, `outputs`, `image_bundle.rs`, `lib.rs`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `AiError` (e.g. with `check_variations()` and `delete_model()`) actually correct?**
  _`AiError` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `RFC-8410`, `code-pruefer`, `ClassOnly` to the rest of the system?**
  _156 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `pipeline.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.01958445797501726 - nodes in this community are weakly interconnected._
- **Why does `AiError` connect `AiError` to `pipeline.rs`, `Output`, `llama.rs`, `.new`, `eta.rs`, `http_client`, `ocr_fix.rs`, `lib.rs`, `variation.rs`, `MockSession`, `models.rs`, `generate`, `ai/mod.rs`, `monitor`, `status`, `check_scenarios`, `LlamaClient`, `.generate_api`, `start_server`, `import_for`, `run_check`, `.chat`, `with_recovery`, `.chat_n_once`, `StepOutput`, `RuntimeFault`, `MockLlm`?**
  _High betweenness centrality (0.057) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `RunnerError` (e.g. with `.handle()` and `.fail()`) actually correct?**
  _`RunnerError` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `sources_import.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06253585771658061 - nodes in this community are weakly interconnected._