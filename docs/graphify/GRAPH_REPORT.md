# Graph Report - Code-Prüfer  (2026-12-30)

## Corpus Check
- 157 files · ~297,111 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 25 file(s) not represented in the graph (top: .jsonl 13, (none) 5, .css 2)

## Summary
- 4627 nodes · 11125 edges · 185 communities (165 shown, 20 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 719 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- pipeline.rs
- template.rs
- sources_import.rs
- images.rs
- engine.rs
- docker_integration.rs
- pdf_guard.rs
- prompt_tolerance.rs
- RunnerError
- generate
- podman_setup.rs
- variation.rs
- prompts.rs
- .new
- api.ts
- llama.rs
- eta.rs
- ocr_fix.rs
- runner/mod.rs
- lib.rs
- LanguageConfig
- compare.rs
- DocsError
- package.json
- multi_file.rs
- prepare.rs
- java.rs
- AiError
- models.rs
- api_tests.rs
- CodeEditor.tsx
- docker.rs
- deploy
- AiPanel.tsx
- cleanup.rs
- pdf.rs
- win.rs
- Änderungsprotokoll
- applog.rs
- steps
- monitor
- podman_path
- build-site.mjs
- run
- picker.rs
- app_update.rs
- LlamaClient
- SettingsDialog.tsx
- block_on
- layout.rs
- mac.rs
- ai_integration.rs
- check
- probe_loop
- ChatRequest
- ki_bench.rs
- steps
- import_for
- languages.rs
- check_scenarios
- start_server
- serialize
- release
- super
- ocr/mod.rs
- worker.rs
- ensure_running_with
- gguf.rs
- steps
- ChatMessage
- steps
- Code-Prüfer
- ResultsPanel.tsx
- api_task.rs
- proc_guard.rs
- steps
- docs_worker.rs
- selected_model
- no_input.rs
- Output
- Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker
- images
- env
- with
- run_check
- sources.rs
- ModelSetup.tsx
- react
- TestCaseEditor.tsx
- start_locked
- signpath-stage.mjs
- build-site.test.mjs
- CatalogModel
- compilerOptions
- py_loader.py
- Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)
- docx.rs
- download
- part_set
- solution_messages
- updater.mjs
- env
- .chat_n_once
- api_multi_solution_messages
- api_hints.rs
- with_recovery
- evaluate.py
- CONTRIBUTING.md
- image_bundle.rs
- App-Updater
- api_model
- Docker
- site-screenshots.mjs
- supervise
- Einrichtung – Schritt für Schritt
- mockBackend.ts
- class_only_task
- repair_with
- try_host
- tauri.conf.json
- check-site-links.mjs
- Warum warnt Windows bzw. macOS beim Installieren?
- ApiReference
- RuntimeFault
- bundle
- Event
- Design-System „Code-Prüfer“
- describe_error
- steps
- classify
- .solution_request
- WireError
- 6. Bausteine
- updates
- env
- bundle-windows
- pr
- outputs
- outputs
- download_and_install
- .create
- .value
- StepOutput
- TestStatus
- run
- resources
- instance_id
- api_task_kind
- child_main
- Failure
- resources
- run_solution
- KI-Benchmark
- default.json
- MockSession
- not_podman
- artifact-manifest.sh
- export-image-archives.sh
- sha256_file
- Code signing policy
- fetch-llama-server.sh
- numbers_match
- Reference
- pin-models.sh
- release-stage.sh
- VariationState
- RetryPolicy
- RestartingLlm
- fetch-podman-installer.sh
- fetch-model.sh
- Role
- TaskKind
- check-version-unreleased.sh
- install-signer.sh
- pr-head-check.sh
- release-notes.sh
- signpath-round.sh
- InFlight<'_, P>
- code-pruefer

## God Nodes (most connected - your core abstractions)
1. `AiError` - 163 edges
2. `generate()` - 114 edges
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
- `Release process` --references--> `release()`  [INFERRED]
  docs/CODE_SIGNING_POLICY.md → scripts/build-site.test.mjs
- `7. Erster echter Release` --references--> `release()`  [INFERRED]
  docs/RELEASE_SIGNING.md → scripts/build-site.test.mjs
- `Fehlerbilder` --references--> `release()`  [INFERRED]
  docs/RELEASE_SIGNING.md → scripts/build-site.test.mjs
- `2. GitHub einrichten` --references--> `release()`  [INFERRED]
  docs/UPDATER.md → scripts/build-site.test.mjs

## Import Cycles
- 1-file cycle: `src-tauri/src/proc_guard.rs -> src-tauri/src/proc_guard.rs`
- 2-file cycle: `src-tauri/src/runner/languages.rs -> src-tauri/src/runner/project.rs -> src-tauri/src/runner/languages.rs`
- 2-file cycle: `src-tauri/src/runner/docker.rs -> src-tauri/src/runner/mod.rs -> src-tauri/src/runner/docker.rs`
- 2-file cycle: `src-tauri/src/runner/mod.rs -> src-tauri/src/runner/project.rs -> src-tauri/src/runner/mod.rs`

## Communities (185 total, 20 thin omitted)

### Community 0 - "pipeline.rs"
Cohesion: 0.02
Nodes (136): Alternative, API_TASK_REASON, as_stdin(), cap_for_method_demo(), CHARS_PER_TOKEN, CHECK_SECONDS, clean_inputs(), close_enough() (+128 more)

### Community 1 - "template.rs"
Cohesion: 0.06
Nodes (85): runtime_fault_texts(), accept_templates(), block_template(), check_output(), compatible(), contains_token(), Declared, declared_placeholder_tokens() (+77 more)

### Community 2 - "sources_import.rs"
Cohesion: 0.06
Nodes (70): BUILD_DIRS, choose_language(), Class, BuildDir, Ignore, Skip, Source, classify() (+62 more)

### Community 3 - "images.rs"
Cohesion: 0.07
Nodes (62): ImageIdentity, inspect_identity(), tag_image(), arch_mapping(), archive_path(), archive_path_selection(), ArchiveDigests, bundle_dir() (+54 more)

### Community 4 - "engine.rs"
Cohesion: 0.05
Nodes (66): acknowledge_migration(), choice_serializes_for_frontend(), ChoiceSource, Config, Default, Registry, CONFIG_DIR, config_dir() (+58 more)

### Community 5 - "docker_integration.rs"
Cohesion: 0.07
Nodes (64): environment, needs, outputs, runs-on, strategy, strategy, arch, file_arch (+56 more)

### Community 6 - "pdf_guard.rs"
Cohesion: 0.07
Nodes (59): account(), ascii85(), bomb_pdf(), Bounded, bounded_decoders(), check(), check_document(), check_raw() (+51 more)

### Community 7 - "prompt_tolerance.rs"
Cohesion: 0.06
Nodes (64): Clause, clauses(), End, fits(), is_var(), JOINT_WORDS, lim(), Limits (+56 more)

### Community 8 - "RunnerError"
Cohesion: 0.07
Nodes (44): ExecOutput, kill_outcome(), pull_image(), PullProgress, Sandbox, check_limits(), collect_outputs(), collect_outputs_checks_limits_before_engine_access() (+36 more)

### Community 9 - "generate"
Cohesion: 0.07
Nodes (42): all_crash_input_is_invalid_not_dropped(), alternatives(), alternatives_list_the_minority_outputs(), api_task_result(), Attempt, Attempt<S>, chars(), close_all() (+34 more)

### Community 10 - "podman_setup.rs"
Cohesion: 0.05
Nodes (61): bundled_installer(), cli_exit_code(), cli_exit_codes(), decode_wsl_output(), elevated_script(), elevated_script_checks_the_copy_and_installs_for_all_users(), encode_ps(), EXIT_BAD_HASH (+53 more)

### Community 11 - "variation.rs"
Cohesion: 0.05
Nodes (57): assignment_target(), ch(), Change, code_mask(), collapse_ws(), describe(), explain_messages(), explain_schema() (+49 more)

### Community 12 - "prompts.rs"
Cohesion: 0.05
Nodes (59): API_SOLUTION_RULES, Block, class_name_from_task(), class_name_from_task_sheet(), CODE_STOP, COMMON_SYSTEM, extract_blocks(), extract_code() (+51 more)

### Community 13 - ".new"
Cohesion: 0.14
Nodes (58): clear_majority_skips_repairs(), constant_output_without_input_hint_is_only_yellow(), cut_off_inputs_answer_is_salvaged_without_second_request(), cutting_run(), failed_structure_step_still_requests_inputs(), failing_forced_empty_input_is_only_dropped(), first_round_is_one_request_with_n_answers(), generate_with() (+50 more)

### Community 14 - "api.ts"
Cohesion: 0.08
Nodes (55): acknowledgeEngineNotice(), aiStatus(), applyVariation(), cancelVariations(), checkForUpdate(), checkVariations(), ConfidenceLevel, DiffKind (+47 more)

### Community 15 - "llama.rs"
Cohesion: 0.04
Nodes (52): API_KEY_ENV, api_keys_are_random_hex(), CACHE_RAM_MIB, CONNECT_TIMEOUT, CTX_PER_SLOT, CTX_SIZE, exit_explanations(), EXIT_WAIT (+44 more)

### Community 16 - "eta.rs"
Cohesion: 0.07
Nodes (40): answers_of_one_request_are_combined(), BLEND_TOKENS, covered_seconds(), default_speeds(), defaults_are_the_slow_assumption(), eta_range(), EtaRange, format_range() (+32 more)

### Community 17 - "ocr_fix.rs"
Cohesion: 0.07
Nodes (49): added_lines_and_content_are_rejected(), Answer, apply_fixes(), check(), confusable(), CONFUSABLE, edit_distance(), edit_distance_counts_characters() (+41 more)

### Community 18 - "runner/mod.rs"
Cohesion: 0.08
Nodes (47): ends_with_newline(), ai_prompt_tolerance_respects_forbidden_newline(), ai_template_check_uses_cleaned_output(), ai_test_tolerates_prompt(), apply_template_check(), apply_template_check_to(), bad_files_are_rejected_before_engine_access(), block_on() (+39 more)

### Community 19 - "lib.rs"
Cohesion: 0.05
Nodes (31): acknowledge_engine_notice(), AI_EVENT, ai_status(), check_for_update(), check_variations(), delete_model(), DOCS_EVENT, download_model() (+23 more)

### Community 20 - "LanguageConfig"
Cohesion: 0.09
Nodes (46): FILES_PLACEHOLDER, LanguageConfig, START_PLACEHOLDER, default_run_cmd(), default_run_command_starts_the_default_name(), BuildPlan, expand(), files() (+38 more)

### Community 21 - "compare.rs"
Cohesion: 0.06
Nodes (39): capped_buffer_cut_utf8_is_lossy_not_panicking(), capped_buffer_exact_limit_not_truncated(), capped_buffer_truncates(), CappedBuffer, CompareMode, Float, Lines, Tokens (+31 more)

### Community 22 - "DocsError"
Cohesion: 0.07
Nodes (45): data_url(), detect(), detect_checks_extension_and_content(), DocsError, Invalid, Mismatch, OcrUnavailable, Read (+37 more)

### Community 23 - "package.json"
Cohesion: 0.05
Nodes (47): dependencies, monaco-editor@0.58.0, @monaco-editor/react@4.7.0, react@19.3.1, react-dom@19.3.1, @tauri-apps/plugin-opener@2.7.3, devDependencies, marked@18.4.1 (+39 more)

### Community 24 - "multi_file.rs"
Cohesion: 0.07
Nodes (48): bare_word(), blocks_closed(), closed_blocks(), expected_files(), extract_files(), ExtractedFiles, file_blocks(), file_name() (+40 more)

### Community 25 - "prepare.rs"
Cohesion: 0.07
Nodes (41): BORDER_COLUMN_SHARE, border_columns(), choose_scale(), content_bounds(), content_bounds_crop_with_margin(), CONTENT_THRESHOLD, contrast_is_stretched(), CROP_MARGIN (+33 more)

### Community 26 - "java.rs"
Cohesion: 0.09
Nodes (46): accepts_parameter_variants(), analyze(), choose_main(), DEFAULT_CLASS, finds_main_in_any_class(), folder(), has(), ignores_comments_and_strings() (+38 more)

### Community 27 - "AiError"
Cohesion: 0.08
Nodes (17): StartFailure, Error, KvQuant, AiError, Cancelled, Http, Other, RuntimeMissing (+9 more)

### Community 28 - "models.rs"
Cohesion: 0.06
Nodes (38): ai_available(), CATALOG, CATALOG_JSON, CHUNK, CONFIG_DIR, CONFIG_FILE, CONFIG_LOCK, DATA_DIR (+30 more)

### Community 29 - "api_tests.rs"
Cohesion: 0.09
Nodes (43): a_shortened_program_keeps_the_result_yellow(), accessors(), ACTION_PREFIXES, action_statement(), add_accessors(), ApiEvidence, complete_free_demo(), confidence_rule_of_issue_59() (+35 more)

### Community 30 - "CodeEditor.tsx"
Cohesion: 0.10
Nodes (40): JAVA, PY, SourceFile, SourcePickKind, SourcesInfo, clamp(), CodeEditor(), maxHeight() (+32 more)

### Community 31 - "docker.rs"
Cohesion: 0.05
Nodes (25): CountingReader, ENV, FSIZE_LIMIT, insecure_host_warning(), INSTANCE_LABEL, kill_outcome_accepts_only_a_clean_sandbox(), kill_run(), KILL_SCRIPT (+17 more)

### Community 32 - "deploy"
Cohesion: 0.05
Nodes (43): if, name, permissions, runs-on, steps, concurrency, cancel-in-progress, group (+35 more)

### Community 33 - "AiPanel.tsx"
Cohesion: 0.08
Nodes (41): AiProgress, AiStatus, applyOcrFixes(), cancelAi(), CANCELLED, GenerateResult, generateTests(), ImportResult (+33 more)

### Community 34 - "cleanup.rs"
Cohesion: 0.11
Nodes (37): app_repos_are_own_registry(), broken_tags_kept(), classify(), CleanupReport, core(), current_with_pre_release(), dev_and_foreign_never_removed(), higher_versions_kept() (+29 more)

### Community 35 - "pdf.rs"
Cohesion: 0.09
Nodes (24): MAX_PAGES, damaged(), extract(), gaps_inside_a_string_become_spaces(), garbage_gives_german_error(), guard_enabled(), guarded(), INNER_GAP_EMS (+16 more)

### Community 36 - "win.rs"
Cohesion: 0.09
Nodes (15): Apartment, bytes_from_stream(), decode(), engine(), LANGUAGE_HINT, load_pdf(), max_dimension(), max_image_dimension() (+7 more)

### Community 37 - "Änderungsprotokoll"
Cohesion: 0.05
Nodes (39): [1.0.0] - 2026-11-03, [1.0.1] - 2026-11-04, [1.0.2] - 2026-11-06, [1.0.3] - 2026-11-07, [1.1.0] - 2026-11-16, [1.1.1] - 2026-11-16, [1.1.2] - 2026-11-26, [1.2.0] - 2026-12-08 (+31 more)

### Community 38 - "applog.rs"
Cohesion: 0.10
Nodes (28): add_secret(), DIR, events_are_written_redacted_with_timestamp(), failed_rotation_stops_writing_instead_of_growing(), FILE, FILE_NAME, file_rotates_and_keeps_one_old_generation(), home_dir() (+20 more)

### Community 39 - "steps"
Cohesion: 0.05
Nodes (37): permissions, runs-on, steps, strategy, concurrency, cancel-in-progress, group, ACTOR (+29 more)

### Community 40 - "monitor"
Cohesion: 0.09
Nodes (30): classify(), crash_explanations(), exit(), exit_status_beats_hang_verdict_beats_transport_error(), ExitInfo, ExitReason, Hung, Natural (+22 more)

### Community 41 - "podman_path"
Cohesion: 0.10
Nodes (28): ensure_running(), failed_commands_are_described(), launch(), machine_selection_prefers_default(), output_detail(), pick_machine(), podman_info_summary(), podman_path() (+20 more)

### Community 42 - "build-site.mjs"
Cohesion: 0.11
Nodes (33): ALLOWED_SCHEMES, ASSET_PATTERNS, breadcrumbJsonLd(), build(), checkSitemapText(), DOC_BY_SRC, docBody(), DOCS (+25 more)

### Community 43 - "run"
Cohesion: 0.08
Nodes (25): AiGate, AiProgress, CutInputsLlm, CuttingLlm, gate_waits_for_release(), InFlight, LastProgress, MeteredLlm (+17 more)

### Community 44 - "picker.rs"
Cohesion: 0.12
Nodes (28): pick_files(), dialog_filters(), dialog_spec(), drops_never_push_out_other_selections(), Entry, MAX_ENTRIES, MAX_SOURCE_ENTRIES, Picked (+20 more)

### Community 45 - "app_update.rs"
Cohesion: 0.08
Nodes (20): check_error_text(), CHECK_LOCK, CHECK_TIMEOUT, clean_notes(), CONFIG_DIR, CONFIG_FILE, CONFIGURED, configured() (+12 more)

### Community 46 - "LlamaClient"
Cohesion: 0.12
Nodes (22): BusyGuard, cancel_stops_a_request_with_n_answers(), client_restarts_once_and_repeats_the_step(), client_without_restart_reports_the_fault(), endpoint(), fake_server(), free_port(), free_port_is_nonzero() (+14 more)

### Community 47 - "SettingsDialog.tsx"
Cohesion: 0.12
Nodes (29): DockerStatus, ENGINE_NAME, EngineChoice, PodmanOutdated, UpdateInfo, UpdateInterval, EngineNotices(), EngineSettings() (+21 more)

### Community 48 - "block_on"
Cohesion: 0.18
Nodes (30): block_on(), cancel_while_solutions_are_written(), cancellation_stops_the_flow(), class_task_gets_test_programs(), class_task_without_compiling_solution_or_programs_is_red(), container_error_while_solutions_are_written_is_reported(), Counters, generate_with_llm() (+22 more)

### Community 49 - "layout.rs"
Cohesion: 0.14
Nodes (26): CW, empty_input_gives_empty_text(), group_lines(), INDENT_CLUSTER_CHARS, indentations(), LH, Line, lower_quartile() (+18 more)

### Community 50 - "mac.rs"
Cohesion: 0.10
Nodes (11): load_pdf(), pdf_error(), recognize_data(), recognize_image(), recognize_pdf_pages(), render_page(), render_pdf_preview(), restore() (+3 more)

### Community 51 - "ai_integration.rs"
Cohesion: 0.13
Nodes (21): cli(), engine_running(), kill_server_later(), killed_runtime_is_restarted_once_per_step(), llama_server_answers_with_json_schema(), llama_server_hardening(), local(), lost_connection_to_a_healthy_runtime_does_not_restart_it() (+13 more)

### Community 52 - "check"
Cohesion: 0.10
Nodes (27): Walker, Availability, Available, availability(), NotConfigured, Portable, check(), due_rules() (+19 more)

### Community 53 - "probe_loop"
Cohesion: 0.11
Nodes (25): at(), Endpoint, FAST, HealthTracker, http_hang_needs_120_s_and_4_failed_probes(), inference_hang_only_while_busy(), parse_slots(), probe_health() (+17 more)

### Community 54 - "ChatRequest"
Cohesion: 0.16
Nodes (13): ChatRequest, ChatResponse, Llm, MockLlm, AnswerFn, CutInputsLlm<F>, CuttingLlm<F>, Indexed (+5 more)

### Community 55 - "ki_bench.rs"
Cohesion: 0.13
Nodes (9): BenchLlm, done_runs(), env(), env_num(), ki_bench(), load_tasks(), repo_root(), request_kind() (+1 more)

### Community 56 - "steps"
Cohesion: 0.08
Nodes (29): concurrency, cancel-in-progress, group, runs-on, steps, jobs, frontend, rust (+21 more)

### Community 57 - "import_for"
Cohesion: 0.14
Nodes (24): shutdown(), hex(), check_gguf_file(), content_range_and_percent(), content_range_start(), copy_to_part(), download_file(), download_resumes_verifies_and_renames() (+16 more)

### Community 58 - "languages.rs"
Cohesion: 0.10
Nodes (20): list_languages(), DEV_OVERRIDES, EntryError, EntryPoint, FILE_PLACEHOLDER, fixed_entry(), get(), IMAGE_REGISTRY (+12 more)

### Community 59 - "check_scenarios"
Cohesion: 0.20
Nodes (12): ask(), check(), check_inner(), check_inputs(), check_scenarios(), Ctx, json_request(), preview() (+4 more)

### Community 60 - "start_server"
Cohesion: 0.10
Nodes (23): api_key_in_environment_and_foreign_llama_variables_removed(), args_for_log(), ChatTemplate, BuiltinChatml, FromModel, config(), context_exceeded(), context_grows_with_slots() (+15 more)

### Community 61 - "serialize"
Cohesion: 0.12
Nodes (23): classify(), detect(), detect_engine(), DockerStatus, NotInstalled, NotRunning, Ok, ok_status() (+15 more)

### Community 62 - "release"
Cohesion: 0.10
Nodes (28): Abbruch nach der Abnahme, Ablauf, Abnehmen oder ablehnen, Grenzen, Integrität der Artefakte zwischen den Jobs, KI-Modellkatalog: Pins per Pull Request, Nötige GitHub-Einstellungen (einmalig), QAS-Lauf starten (+20 more)

### Community 63 - "super"
Cohesion: 0.12
Nodes (18): Runtime, cancel_all(), cancel_kind(), cancel_kind_only_hits_that_kind(), cancel_where(), hex_is_lowercase(), NEXT_OP, Operation (+10 more)

### Community 64 - "ocr/mod.rs"
Cohesion: 0.12
Nodes (23): AVAILABLE, check_image_dimensions(), chunk(), crc32(), decoder_limits_are_recognized(), image_size_is_checked_from_the_header(), is_limit_error(), MAX_IMAGE_PIXELS (+15 more)

### Community 65 - "worker.rs"
Cohesion: 0.10
Nodes (16): ChildGuard, EXIT_GRACE, MAX_HEADER_BYTES, MAX_OUTPUT_BYTES, MEMORY_LIMIT, MIB, PHASE_TIMEOUT, read_request() (+8 more)

### Community 66 - "ensure_running_with"
Cohesion: 0.12
Nodes (11): EngineOps, ensure(), ensure_running_is_a_no_op_when_engine_answers(), ensure_running_reports_launch_errors_and_timeouts(), ensure_running_starts_podman_and_refreshes_its_endpoint(), ensure_running_waits_for_a_start_in_progress(), ensure_running_with(), messages_are_german_and_actionable() (+3 more)

### Community 67 - "gguf.rs"
Cohesion: 0.13
Nodes (18): ARRAY, Builder, check_header(), implausible_headers_are_refused(), MAX_ARRAY_LEN, MAX_DIMS, MAX_KEY_BYTES, MAX_KV (+10 more)

### Community 68 - "steps"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, BASE, GH_REPO, GH_TOKEN, jobs, pin (+16 more)

### Community 69 - "ChatMessage"
Cohesion: 0.17
Nodes (22): ChatMessage, all_steps_share_the_same_prefix(), answer_sentence(), input_ignored_repair_messages(), input_ignored_repair_messages_in(), more_programs_messages(), no_input_prompt_forbids_reading(), no_input_repair_messages() (+14 more)

### Community 70 - "steps"
Cohesion: 0.08
Nodes (23): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, pull-request, name (+15 more)

### Community 71 - "Code-Prüfer"
Cohesion: 0.08
Nodes (24): 10. Weiterentwickeln und Lizenz, 1. Was ist der Code-Prüfer?, 2. Was du brauchst (Systemvoraussetzungen), 3. Installation Schritt für Schritt, 4. Erster Start, 5. So funktioniert das Programm, 6. Bedienung Schritt für Schritt, 7. Häufige Probleme und Lösungen (+16 more)

### Community 72 - "ResultsPanel.tsx"
Cohesion: 0.16
Nodes (21): DiffLine, RunReport, StepOutput, TestResult, TestStatus, VariationResult, DiffView(), PREFIX (+13 more)

### Community 73 - "api_task.rs"
Cohesion: 0.10
Nodes (23): api_class_name(), BACKWARDS, class_names_of_api_tasks(), CLASS_PARTS, declaration_word(), FREE_DEMO, FREE_DEMO_PHRASES, MEMBER_PARTS (+15 more)

### Community 74 - "proc_guard.rs"
Cohesion: 0.10
Nodes (6): System, ADDRESS_SPACE_SLACK, KillJob, MEMORY_POLL, resident_bytes(), resident_memory_of_this_process()

### Community 75 - "steps"
Cohesion: 0.09
Nodes (22): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, publish, name (+14 more)

### Community 76 - "docs_worker.rs"
Cohesion: 0.23
Nodes (20): bomb_pdf(), bomb_pdf_is_rejected_by_the_checks(), config(), errors_of_the_import_keep_their_wording(), flooding_and_garbage_output(), hanging_worker_is_killed(), import_err(), memory_limit_of_the_worker() (+12 more)

### Community 77 - "selected_model"
Cohesion: 0.18
Nodes (22): AiConfig, config_roundtrip_and_tolerance(), file_len(), imported_path(), ImportedModel, parse_config(), read_config_from(), repair_selection() (+14 more)

### Community 78 - "no_input.rs"
Cohesion: 0.15
Nodes (22): BANK_ACCOUNT, CONTEXT_WORDS, default_or_example_value(), DEFAULT_STEMS, default_values_of_attributes_are_no_fixed_values(), EXAMPLE_WORDS, fixed_values_need_a_real_number_and_a_variable_word(), has_fixed_value_hint() (+14 more)

### Community 79 - "Output"
Cohesion: 0.18
Nodes (6): CompileOutcome, MockSession, Prepared, Session, Output, RepairOps

### Community 80 - "Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker"
Cohesion: 0.09
Nodes (21): 10. Verteilung und Paketierung, 11. Grenzen des Ansatzes (offen kommunizieren), 12. Vor der Entscheidung zu erledigen (Validierungsplan), 13. Quellen (Auswahl), 1. Projektziel und harte Anforderungen, 2. Zentrale Designentscheidung (wichtigste Best Practice), 3. Empfohlene Pipeline pro Aufgabe, 4. Modellauswahl (+13 more)

### Community 81 - "images"
Cohesion: 0.10
Nodes (21): needs, outputs, permissions, runs-on, permissions, concurrency, cancel-in-progress, group (+13 more)

### Community 82 - "env"
Cohesion: 0.09
Nodes (22): ACTOR, ARCHIVE_JAVA, ARCHIVE_PYTHON, CATALOG_MANIFEST, EVENT_PR, EVENT_SHA, GH_REPO, GH_TOKEN (+14 more)

### Community 83 - "with"
Cohesion: 0.09
Nodes (22): with, api-token, artifact-configuration-slug, compression-level, github-artifact-id, if-no-files-found, merge-multiple, name (+14 more)

### Community 84 - "run_check"
Cohesion: 0.23
Nodes (21): block_on(), correct_code_is_ok(), different_replacement_counts_skip_the_scenario(), ineffective_scenario_is_skipped(), inputs_case_compares_with_the_reference(), is_explain(), is_scenarios(), llm() (+13 more)

### Community 85 - "sources.rs"
Cohesion: 0.22
Nodes (19): normalize_newlines(), clean_content(), dangerous_or_odd_paths_are_rejected(), err(), files(), files_are_cleaned(), java(), limits_and_duplicates() (+11 more)

### Community 86 - "ModelSetup.tsx"
Cohesion: 0.18
Nodes (19): deleteModel(), downloadModel(), formatGb(), importModel(), ModelInfo, ModelsProgress, onModelsProgress(), openLogDir() (+11 more)

### Community 87 - "react"
Cohesion: 0.16
Nodes (17): react, formatMb(), installUpdate(), UpdateOffer, Modal(), Props, panelId(), Props (+9 more)

### Community 88 - "TestCaseEditor.tsx"
Cohesion: 0.17
Nodes (18): AlternativeOutput, CompareMode, MAX_TOLERANCE, TestCase, CompareModeSelect(), Kind, parseTolerance(), Props (+10 more)

### Community 89 - "start_locked"
Cohesion: 0.25
Nodes (15): available_memory(), batch_thread_count(), batch_threads_are_the_physical_cores(), ensure_running(), Instance, recover(), Running, server_path() (+7 more)

### Community 90 - "signpath-stage.mjs"
Cohesion: 0.26
Nodes (17): Ablauf im Workflow, Warum so (Abwägung), apply(), args, classify(), env(), fail(), handle() (+9 more)

### Community 91 - "build-site.test.mjs"
Cohesion: 0.15
Nodes (15): assetNames(), checkHref(), checkTokens(), decodeEntities(), downloads(), excerpt(), findUnfinished(), makeSlugger() (+7 more)

### Community 92 - "CatalogModel"
Cohesion: 0.17
Nodes (18): catalog_installed(), CatalogFile, CatalogModel, CatalogRoot, download_url(), effective_files_keep_one_variant(), hash_matching_uses_pinned_catalog_only(), imported_id() (+10 more)

### Community 93 - "compilerOptions"
Cohesion: 0.11
Nodes (18): compilerOptions, allowImportingTsExtensions, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+10 more)

### Community 94 - "py_loader.py"
Cohesion: 0.14
Nodes (4): Fallback, load(), main(), note()

### Community 95 - "Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)"
Cohesion: 0.11
Nodes (18): 10. Release-Workflow, 11. Konventionen, 12. Eine neue Programmiersprache hinzufügen, 13. Ein neues KI-Modell hinzufügen, 14. Beitragsablauf (Branch und Pull Request), 16. Weitere Dokumente, 17. Website (GitHub Pages), 1. Architektur (+10 more)

### Community 96 - "docx.rs"
Cohesion: 0.21
Nodes (14): body(), document_text(), DOCUMENT_XML, docx(), DocxText, extract(), images_are_reported(), invalid() (+6 more)

### Community 97 - "download"
Cohesion: 0.30
Nodes (15): AiStatus, catalog(), config_dir(), delete(), download(), effective_files(), import_for_unpinned_entry_attributes_unverified_files(), init() (+7 more)

### Community 98 - "part_set"
Cohesion: 0.13
Nodes (17): allowed_url(), bundled_catalog_is_valid(), http_client(), only_hugging_face_hosts_are_allowed(), parse_catalog(), part_set(), part_sets(), PartSet (+9 more)

### Community 99 - "solution_messages"
Cohesion: 0.15
Nodes (14): FileLayout, context_separator(), java_input_rule(), language_rules(), multi_language_rules(), multi_solution_messages(), push_layout(), push_solution_context() (+6 more)

### Community 100 - "updater.mjs"
Cohesion: 0.22
Nodes (14): RFC-8410, b64(), blake2b512(), [cmd, ...rest], cmdConfig(), cmdManifest(), cmdVerify(), ED25519_SPKI_PREFIX (+6 more)

### Community 101 - "env"
Cohesion: 0.12
Nodes (17): env, AMD64_JAVA, AMD64_PYTHON, BUNDLE_ARTIFACT, BUNDLE_STAGE, DIGESTS_JAVA, DIGESTS_PYTHON, HAS_SIGNPATH_TOKEN (+9 more)

### Community 102 - ".chat_n_once"
Cohesion: 0.24
Nodes (12): assemble_answer(), completion_body(), completion_body_n(), full_prompt(), parse_answers(), parse_cached_prompt_tokens(), parse_completion(), parse_completions() (+4 more)

### Community 103 - "api_multi_solution_messages"
Cohesion: 0.18
Nodes (17): remaining_time_counts_only_uncached_prompt_tokens(), api_context_lines(), api_language_rules(), api_multi_language_rules(), api_multi_solution_messages(), api_prompts_name_class_and_signatures(), api_solution_messages(), ApiContext (+9 more)

### Community 104 - "api_hints.rs"
Cohesion: 0.24
Nodes (15): args(), constructor_and_method_arguments(), detail(), java(), java_message(), javac(), missing_method_on_object(), missing_static_method_and_class() (+7 more)

### Community 105 - "with_recovery"
Cohesion: 0.20
Nodes (11): concurrent_steps_share_a_failed_restart(), concurrent_steps_share_one_restart(), crash(), one_fault_one_restart_two_attempts(), RecoveryGate, restart_budget_is_per_step(), Scripted, second_fault_in_the_same_step_is_final() (+3 more)

### Community 106 - "evaluate.py"
Cohesion: 0.24
Nodes (8): fmt(), label_of(), load_runs(), load_tasks(), main(), mean(), print_compare(), print_table()

### Community 107 - "CONTRIBUTING.md"
Cohesion: 0.23
Nodes (5): Privacy policy, Sicherheit, Sicherheitslücke melden, Unterstützte Versionen, Was als Sicherheitslücke gilt

### Community 108 - "image_bundle.rs"
Cohesion: 0.25
Nodes (11): bundle_dir(), cli(), DEV_IMAGE, image_id(), load_via_app(), loads_image_from_bundled_archive(), rmi(), save_gz() (+3 more)

### Community 109 - "App-Updater"
Cohesion: 0.13
Nodes (16): 15. Sicherheit, 1. Schlüssel erzeugen (lokal, nie in CI), 2. GitHub einrichten, 3. Erstes Release mit Updater, App-Updater, Der Dialog, Echtes Update unter Windows/macOS (empfohlen vor dem ersten produktiven Einsatz), Einrichtung durch Bernhard (einmalig) (+8 more)

### Community 110 - "api_model"
Cohesion: 0.23
Nodes (16): api_model(), blocks(), class_task_in_a_language_without_test_programs_is_reported(), class_task_repairs_every_failed_solution(), disagreeing_solution_makes_test_programs_yellow(), invalid_paths_and_two_mains_are_repaired(), is_api_solution(), is_programs() (+8 more)

### Community 111 - "Docker"
Cohesion: 0.17
Nodes (14): discovered_podman_host(), ensure_podman_pipe(), shutdown_background(), candidate_hosts(), connect_policy(), connect_quick(), docker_host_env_overrides_candidates(), engine_arch() (+6 more)

### Community 112 - "site-screenshots.mjs"
Cohesion: 0.15
Nodes (9): capture(), { chromium }, IMG, require, ROOT, settle(), SMALLER, toWebp() (+1 more)

### Community 113 - "supervise"
Cohesion: 0.28
Nodes (10): DocsError, import(), missing_worker_binary_is_an_error(), run(), RunError, Failed, Start, start_error() (+2 more)

### Community 114 - "Einrichtung – Schritt für Schritt"
Cohesion: 0.14
Nodes (14): 1. Voraussetzungen im Repository (erledigt), 2. MFA einschalten, 3. Antrag bei der SignPath Foundation, 4. SignPath einrichten (nach der Zusage), 5. GitHub einrichten, 6. Testlauf mit Test-Signing (= QAS-Lauf), 7. Erster echter Release, Einrichtung – Schritt für Schritt (+6 more)

### Community 115 - "mockBackend.ts"
Cohesion: 0.19
Nodes (13): @tauri-apps/api@2.13.0, @tauri-apps/api, InstallProgress, RunRequest, VariationRequest, AI, IMPORTED, IMPORTED_SOURCES (+5 more)

### Community 116 - "class_only_task"
Cohesion: 0.21
Nodes (14): backwards_is_a_method_demo_task(), backwards_is_a_program(), bank_account_is_class_only(), class_and_io_tasks_are_no_method_demo_tasks(), class_only_task(), classes_with_output_or_input_are_programs(), english_class_tasks_are_recognised(), has_console_input_hint() (+6 more)

### Community 117 - "repair_with"
Cohesion: 0.23
Nodes (8): repair_falls_back_to_rootful_but_never_drops_limits(), repair_recreates_the_machine_and_probes(), repair_sim(), repair_with(), Repaired, Recreated, Rootful, SimRepair

### Community 118 - "try_host"
Cohesion: 0.23
Nodes (11): AttemptError, Timeout, Unreachable, connect_gives_up_with_reason(), connect_retries_with_backoff_until_engine_answers(), connect_with(), failure_reason(), hosts() (+3 more)

### Community 119 - "tauri.conf.json"
Cohesion: 0.14
Nodes (13): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+5 more)

### Community 120 - "check-site-links.mjs"
Cohesion: 0.17
Nodes (10): CSP, UNFINISHED_MARK, decode(), errors, htmlFiles, idCache, idsOf(), OUT (+2 more)

### Community 121 - "Warum warnt Windows bzw. macOS beim Installieren?"
Cohesion: 0.17
Nodes (12): 1. Kurz erklärt: Was ist eine Signatur?, 2. Warum ist der Code-Prüfer nicht signiert?, 3. Windows: Schritt für Schritt, 4. macOS: Schritt für Schritt, 5. Echtheit prüfen, 6. Quellen, Fehlalarm des Virenschutzes melden, Inhalt (+4 more)

### Community 123 - "RuntimeFault"
Cohesion: 0.18
Nodes (7): RuntimeFailure, RuntimeFault, ConnectionLost, Crashed, Hung, Stopped, Unreachable

### Community 124 - "bundle"
Cohesion: 0.17
Nodes (12): bundle, active, icon, resources, targets, windows, displayLanguageSelector, installerHooks (+4 more)

### Community 125 - "Event"
Cohesion: 0.20
Nodes (9): Event, Eof, Message, Overflow, Message, Done, Failed, Progress (+1 more)

### Community 126 - "Design-System „Code-Prüfer“"
Cohesion: 0.18
Nodes (10): 1. Leitlinien, 2. Typografie, 3. Abstände (4/8-px-Raster), 4. Radius, Größen, Bewegung, 5. Farbrollen, 7. Layout, 8. Begründung, Breakpoints (+2 more)

### Community 127 - "describe_error"
Cohesion: 0.24
Nodes (10): describe_error(), engine_errors_are_described_in_german_with_cause(), error_chain(), error_chain_lists_causes_once(), io_error_kind(), is_limits_error(), limits_message(), missing_cgroup_controllers_are_recognised() (+2 more)

### Community 128 - "steps"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, id, if, name, run (+3 more)

### Community 129 - "classify"
Cohesion: 0.20
Nodes (6): check_tasks(), classify(), matches(), normalize(), summarize(), task_kind()

### Community 130 - ".solution_request"
Cohesion: 0.20
Nodes (10): code_prefill(), comment_marker(), common_system_prompt_is_unchanged(), fence(), files_prefill(), files_rule(), multi_file_prompts(), shared_prefix() (+2 more)

### Community 131 - "WireError"
Cohesion: 0.42
Nodes (9): errors_cross_the_process_boundary(), Invalid, WireError, Invalid, Mismatch, OcrUnavailable, TooLarge, TooManyPages (+1 more)

### Community 132 - "6. Bausteine"
Cohesion: 0.20
Nodes (10): 6. Bausteine, Badges, Buttons, Dialoge (Einstellungen, KI-Modell, Update), Diff und unsichtbare Zeichen, Eingaben, Hinweise unter der Kopfzeile, Kopfzeile (+2 more)

### Community 133 - "updates"
Cohesion: 0.20
Nodes (9): default-days, interval, updates, cooldown, directories, directory, package-ecosystem, schedule (+1 more)

### Community 134 - "env"
Cohesion: 0.20
Nodes (10): env, FILE_ARCH, HAS_APPLE_CERT, LLAMA_PLATFORM, OUTPUT_KEY, QAS_IMAGE_TAG, REPO, TARGET (+2 more)

### Community 135 - "bundle-windows"
Cohesion: 0.20
Nodes (10): environment, needs, outputs, permissions, runs-on, bundle-windows, installer, signed (+2 more)

### Community 136 - "pr"
Cohesion: 0.20
Nodes (10): pr, on, pull_request, workflow_dispatch, description, required, type, branches (+2 more)

### Community 137 - "outputs"
Cohesion: 0.20
Nodes (10): version, catalog, pr, qas_tag, registry, sha, version, if (+2 more)

### Community 138 - "outputs"
Cohesion: 0.22
Nodes (9): outputs, amd64_java, amd64_python, arm64_java, arm64_python, digests_java, digests_python, image_java (+1 more)

### Community 139 - "download_and_install"
Cohesion: 0.22
Nodes (5): download_and_install(), InstallProgress, Download, Installing, install_update()

### Community 140 - ".create"
Cohesion: 0.25
Nodes (4): active(), at_most_three_sandboxes_at_once(), multi_sandbox_lock(), sandbox_slots()

### Community 142 - "StepOutput"
Cohesion: 0.44
Nodes (4): Ctx<'_, E>, output_for(), shown_output(), step()

### Community 143 - "TestStatus"
Cohesion: 0.22
Nodes (9): TestStatus, ApiMismatch, Error, Failed, FormatMismatch, Passed, RuntimeError, Timeout (+1 more)

### Community 144 - "run"
Cohesion: 0.25
Nodes (6): init_resource_dir(), init(), init(), on_drag_drop(), run(), init_bundle_dir()

### Community 145 - "resources"
Cohesion: 0.25
Nodes (7): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, resources/podman/*, $schema

### Community 146 - "instance_id"
Cohesion: 0.38
Nodes (6): instance_id(), is_orphan(), orphan_rules(), sandbox_config(), sandbox_config_is_hardened(), sandboxes_carry_instance_label()

### Community 147 - "api_task_kind"
Cohesion: 0.33
Nodes (7): api_task_kind(), ApiKind, ClassOnly, MethodDemo, benchmark_tasks_keep_their_kind(), class_task_with_a_free_demo_main_gets_test_programs(), free_demo_class_task()

### Community 148 - "child_main"
Cohesion: 0.38
Nodes (7): skip_guard_for_self_test(), child_main(), misbehave(), run_if_requested(), send(), serve(), limit_current_process()

### Community 149 - "Failure"
Cohesion: 0.38
Nodes (7): Failure, Crashed, Memory, failure_message(), failure_messages_are_german(), Protocol, Timeout

### Community 150 - "resources"
Cohesion: 0.29
Nodes (6): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, $schema

### Community 152 - "KI-Benchmark"
Cohesion: 0.33
Nodes (5): Auswertung, Bekannte Grenzen, KI-Benchmark, Lauf, Vorbereitung (Linux)

### Community 153 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 154 - "MockSession"
Cohesion: 0.47
Nodes (3): Counters, MockExec, MockSession

### Community 155 - "not_podman"
Cohesion: 0.53
Nodes (5): is_podman(), not_podman(), only_podman_is_accepted(), product_name(), version()

### Community 156 - "artifact-manifest.sh"
Cohesion: 0.60
Nodes (3): die(), manifest(), artifact-manifest.sh script

### Community 157 - "export-image-archives.sh"
Cohesion: 0.70
Nodes (4): image_ids_of(), platform_digest(), export-image-archives.sh script, sha256_of()

### Community 158 - "sha256_file"
Cohesion: 0.40
Nodes (3): CountingReader<R>, file_hash_is_sha256_hex(), sha256_file()

### Community 159 - "Code signing policy"
Cohesion: 0.50
Nodes (4): Code signing policy, Release process, Team roles, What is signed

### Community 160 - "fetch-llama-server.sh"
Cohesion: 0.83
Nodes (3): fetch-llama-server.sh script, sha256_of(), unzip_to()

### Community 161 - "numbers_match"
Cohesion: 0.50
Nodes (3): close(), numbers(), numbers_match()

### Community 163 - "pin-models.sh"
Cohesion: 1.00
Nodes (3): files_at(), get(), pin-models.sh script

### Community 164 - "release-stage.sh"
Cohesion: 0.83
Nodes (3): contained(), published(), release-stage.sh script

### Community 165 - "VariationState"
Cohesion: 0.50
Nodes (4): VariationState, Failed, Ok, Skipped

### Community 166 - "RetryPolicy"
Cohesion: 0.50
Nodes (4): CONNECT_POLICY, FAST, QUICK_POLICY, RetryPolicy

### Community 170 - "Role"
Cohesion: 0.67
Nodes (3): Role, Assistant, User

### Community 171 - "TaskKind"
Cohesion: 0.67
Nodes (3): TaskKind, Api, Program

## Knowledge Gaps
- **156 isolated node(s):** `RFC-8410`, `code-pruefer`, `ClassOnly`, `MethodDemo`, `Comma` (+151 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1346 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `images` connect `images` to `steps`, `docker_integration.rs`, `env`, `outputs`, `image_bundle.rs`, `lib.rs`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `AiError` (e.g. with `check_variations()` and `delete_model()`) actually correct?**
  _`AiError` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `RFC-8410`, `code-pruefer`, `ClassOnly` to the rest of the system?**
  _156 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `pipeline.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.020871327254305978 - nodes in this community are weakly interconnected._
- **Why does `AiError` connect `AiError` to `pipeline.rs`, `generate`, `variation.rs`, `.new`, `StepOutput`, `llama.rs`, `eta.rs`, `ocr_fix.rs`, `lib.rs`, `MockSession`, `models.rs`, `run`, `LlamaClient`, `block_on`, `probe_loop`, `ChatRequest`, `import_for`, `check_scenarios`, `super`, `selected_model`, `Output`, `run_check`, `start_locked`, `download`, `part_set`, `.chat_n_once`, `with_recovery`, `api_model`, `RuntimeFault`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `RunnerError` (e.g. with `.handle()` and `.fail()`) actually correct?**
  _`RunnerError` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `template.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.057967313585291114 - nodes in this community are weakly interconnected._