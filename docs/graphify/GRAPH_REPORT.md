# Graph Report - Code-Prüfer  (2026-12-23)

## Corpus Check
- 157 files · ~296,978 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 25 file(s) not represented in the graph (top: .jsonl 13, (none) 5, .css 2)

## Summary
- 4625 nodes · 11123 edges · 183 communities (163 shown, 20 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 719 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- pipeline.rs
- docker.rs
- .new
- template.rs
- sources_import.rs
- images.rs
- AiError
- docker_integration.rs
- podman_setup.rs
- llama.rs
- engine.rs
- pdf_guard.rs
- generate
- runner/mod.rs
- ai_integration.rs
- RunnerError
- api.ts
- ocr_fix.rs
- lib.rs
- eta.rs
- variation.rs
- LanguageConfig
- DocsError
- models.rs
- package.json
- prepare.rs
- prompts.rs
- cleanup.rs
- CodeEditor.tsx
- deploy
- LlamaClient
- AiPanel.tsx
- pdf.rs
- win.rs
- monitor
- prompt_tolerance.rs
- steps
- applog.rs
- picker.rs
- check_scenarios
- podman_path
- build-site.mjs
- java.rs
- app_update.rs
- SettingsDialog.tsx
- layout.rs
- Änderungsprotokoll
- release
- multi_file.rs
- worker.rs
- check
- status
- steps
- mac.rs
- start_locked
- compare.rs
- ocr/mod.rs
- ChatResponse
- super
- import_for
- test_program.rs
- gguf.rs
- ensure_running_with
- api_tests.rs
- CatalogModel
- steps
- ChatMessage
- steps
- Code-Prüfer
- ResultsPanel.tsx
- api_task.rs
- limits.rs
- no_input.rs
- proc_guard.rs
- steps
- docs_worker.rs
- supervise
- project.rs
- Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker
- env
- with
- run_check
- serialize
- 6. Bausteine
- ModelSetup.tsx
- .health
- CompareMode
- api_multi_solution_messages
- react
- TestCaseEditor.tsx
- signpath-stage.mjs
- build-site.test.mjs
- Phase
- compilerOptions
- py_loader.py
- Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)
- docx.rs
- image_bundle.rs
- updater.mjs
- env
- api_hints.rs
- python.rs
- with_recovery
- evaluate.py
- CONTRIBUTING.md
- App-Updater
- bundle-windows
- site-screenshots.mjs
- solution_messages
- Einrichtung – Schritt für Schritt
- vote_programs
- build-windows
- mockBackend.ts
- class_only_task
- StepOutput
- repair_with
- tauri.conf.json
- check-site-links.mjs
- ChatTemplate
- extract_files
- Warum warnt Windows bzw. macOS beim Installieren?
- ApiReference
- RuntimeFault
- bundle
- Event
- steps
- classify
- WireError
- updates
- env
- pr
- outputs
- FileLayout
- run
- bundle-macos
- download_and_install
- TestStatus
- .value
- catalog
- fixed_values_block
- CappedBuffer
- resources
- api_task_kind
- ProgramOutcome
- resources
- run_solution
- KI-Benchmark
- default.json
- part_set
- MockLlm
- multi_file_prompts
- MockSession
- [1.2.0] - 2026-12-08
- artifact-manifest.sh
- export-image-archives.sh
- .is_pinned
- Confidence
- fetch-llama-server.sh
- numbers_match
- Reference
- pin-models.sh
- release-stage.sh
- StartFailure
- language_rules
- VariationState
- fetch-podman-installer.sh
- fetch-model.sh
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

## Communities (183 total, 20 thin omitted)

### Community 0 - "pipeline.rs"
Cohesion: 0.02
Nodes (129): AiGate, Alternative, API_TASK_REASON, as_stdin(), cap_for_method_demo(), CHARS_PER_TOKEN, CHECK_SECONDS, clean_inputs() (+121 more)

### Community 1 - "docker.rs"
Cohesion: 0.03
Nodes (83): discovered_podman_host(), ensure_podman_pipe(), shutdown_background(), active(), at_most_three_sandboxes_at_once(), AttemptError, Timeout, Unreachable (+75 more)

### Community 2 - ".new"
Cohesion: 0.09
Nodes (104): ChatRequest, api_model(), block_on(), blocks(), cancel_while_solutions_are_written(), cancellation_stops_the_flow(), class_task_gets_test_programs(), class_task_in_a_language_without_test_programs_is_reported() (+96 more)

### Community 3 - "template.rs"
Cohesion: 0.06
Nodes (86): runtime_fault_texts(), templates_contradicting_an_example_are_dropped(), accept_templates(), block_template(), check_output(), compatible(), contains_token(), Declared (+78 more)

### Community 4 - "sources_import.rs"
Cohesion: 0.06
Nodes (70): BUILD_DIRS, choose_language(), Class, BuildDir, Ignore, Skip, Source, classify() (+62 more)

### Community 5 - "images.rs"
Cohesion: 0.07
Nodes (61): ImageIdentity, inspect_identity(), tag_image(), arch_mapping(), archive_path(), archive_path_selection(), ArchiveDigests, bundle_dir() (+53 more)

### Community 6 - "AiError"
Cohesion: 0.06
Nodes (24): AiError, Cancelled, Http, Other, RuntimeMissing, Start, cancellable(), CompileOutcome (+16 more)

### Community 7 - "docker_integration.rs"
Cohesion: 0.06
Nodes (67): strategy, needs, outputs, runs-on, strategy, arch, file_arch, llama (+59 more)

### Community 8 - "podman_setup.rs"
Cohesion: 0.05
Nodes (69): install_podman(), bundled_installer(), cli_exit_code(), cli_exit_codes(), decode_wsl_output(), elevated_script(), elevated_script_checks_the_copy_and_installs_for_all_users(), encode_ps() (+61 more)

### Community 9 - "llama.rs"
Cohesion: 0.04
Nodes (65): API_KEY_ENV, api_keys_are_random_hex(), available_memory(), batch_thread_count(), batch_threads_are_the_physical_cores(), CACHE_RAM_MIB, CONNECT_TIMEOUT, context_exceeded() (+57 more)

### Community 10 - "engine.rs"
Cohesion: 0.05
Nodes (65): acknowledge_migration(), choice_serializes_for_frontend(), ChoiceSource, Config, Default, Registry, CONFIG_DIR, config_dir() (+57 more)

### Community 11 - "pdf_guard.rs"
Cohesion: 0.07
Nodes (59): account(), ascii85(), bomb_pdf(), Bounded, bounded_decoders(), check(), check_document(), check_raw() (+51 more)

### Community 12 - "generate"
Cohesion: 0.07
Nodes (42): all_crash_input_is_invalid_not_dropped(), alternatives_list_the_minority_outputs(), api_task_result(), Attempt, Attempt<S>, close_all(), compiler_text(), first_fatal() (+34 more)

### Community 13 - "runner/mod.rs"
Cohesion: 0.07
Nodes (54): ends_with_newline(), ai_prompt_tolerance_respects_forbidden_newline(), ai_template_check_uses_cleaned_output(), ai_test_tolerates_prompt(), apply_template_check(), apply_template_check_to(), bad_files_are_rejected_before_engine_access(), block_on() (+46 more)

### Community 14 - "ai_integration.rs"
Cohesion: 0.06
Nodes (32): cli(), engine_running(), kill_server_later(), killed_runtime_is_restarted_once_per_step(), llama_server_answers_with_json_schema(), llama_server_hardening(), local(), lost_connection_to_a_healthy_runtime_does_not_restart_it() (+24 more)

### Community 15 - "RunnerError"
Cohesion: 0.08
Nodes (36): prepare_images(), connect(), ExecOutput, kill_outcome(), Sandbox, check_limits(), collect_outputs(), CollectedOutputs (+28 more)

### Community 16 - "api.ts"
Cohesion: 0.08
Nodes (55): acknowledgeEngineNotice(), aiStatus(), applyVariation(), cancelVariations(), checkForUpdate(), checkVariations(), ConfidenceLevel, DiffKind (+47 more)

### Community 17 - "ocr_fix.rs"
Cohesion: 0.07
Nodes (49): added_lines_and_content_are_rejected(), Answer, apply_fixes(), check(), confusable(), CONFUSABLE, edit_distance(), edit_distance_counts_characters() (+41 more)

### Community 18 - "lib.rs"
Cohesion: 0.05
Nodes (31): log_dir(), acknowledge_engine_notice(), AI_EVENT, ai_status(), check_for_update(), check_variations(), delete_model(), DOCS_EVENT (+23 more)

### Community 19 - "eta.rs"
Cohesion: 0.07
Nodes (39): answers_of_one_request_are_combined(), BLEND_TOKENS, covered_seconds(), default_speeds(), defaults_are_the_slow_assumption(), eta_range(), EtaRange, format_range() (+31 more)

### Community 20 - "variation.rs"
Cohesion: 0.06
Nodes (51): assignment_target(), ch(), Change, code_mask(), collapse_ws(), describe(), explain_messages(), EXPLAIN_SYSTEM (+43 more)

### Community 21 - "LanguageConfig"
Cohesion: 0.08
Nodes (42): normalize_newlines(), DEV_OVERRIDES, EntryError, EntryPoint, FILE_PLACEHOLDER, fixed_entry(), get(), IMAGE_REGISTRY (+34 more)

### Community 22 - "DocsError"
Cohesion: 0.07
Nodes (44): data_url(), detect(), detect_checks_extension_and_content(), DocsError, Invalid, Mismatch, OcrUnavailable, Read (+36 more)

### Community 23 - "models.rs"
Cohesion: 0.06
Nodes (42): ai_available(), AiStatus, CATALOG, CATALOG_JSON, CHUNK, CONFIG_DIR, CONFIG_FILE, CONFIG_LOCK (+34 more)

### Community 24 - "package.json"
Cohesion: 0.05
Nodes (47): dependencies, monaco-editor@0.58.0, @monaco-editor/react@4.7.0, react@19.3.1, react-dom@19.3.1, @tauri-apps/plugin-opener@2.7.3, devDependencies, marked@18.4.1 (+39 more)

### Community 25 - "prepare.rs"
Cohesion: 0.07
Nodes (41): BORDER_COLUMN_SHARE, border_columns(), choose_scale(), content_bounds(), content_bounds_crop_with_margin(), CONTENT_THRESHOLD, contrast_is_stretched(), CROP_MARGIN (+33 more)

### Community 26 - "prompts.rs"
Cohesion: 0.05
Nodes (47): API_SOLUTION_RULES, Block, class_name_from_task(), class_name_from_task_sheet(), CODE_STOP, COMMON_SYSTEM, extract_blocks(), extract_code() (+39 more)

### Community 27 - "cleanup.rs"
Cohesion: 0.11
Nodes (39): app_repos_are_own_registry(), broken_tags_kept(), classify(), CleanupReport, core(), current_with_pre_release(), dev_and_foreign_never_removed(), higher_versions_kept() (+31 more)

### Community 28 - "CodeEditor.tsx"
Cohesion: 0.10
Nodes (40): JAVA, PY, SourceFile, SourcePickKind, SourcesInfo, clamp(), CodeEditor(), maxHeight() (+32 more)

### Community 29 - "deploy"
Cohesion: 0.05
Nodes (43): if, name, permissions, runs-on, steps, concurrency, cancel-in-progress, group (+35 more)

### Community 30 - "LlamaClient"
Cohesion: 0.10
Nodes (29): assemble_answer(), BusyGuard, cancel_stops_a_request_with_n_answers(), client_restarts_once_and_repeats_the_step(), client_without_restart_reports_the_fault(), completion_body(), completion_body_n(), endpoint() (+21 more)

### Community 31 - "AiPanel.tsx"
Cohesion: 0.08
Nodes (41): AiProgress, AiStatus, applyOcrFixes(), cancelAi(), CANCELLED, GenerateResult, generateTests(), ImportResult (+33 more)

### Community 32 - "pdf.rs"
Cohesion: 0.09
Nodes (25): MAX_PAGES, damaged(), extract(), gaps_inside_a_string_become_spaces(), garbage_gives_german_error(), guard_enabled(), guarded(), INNER_GAP_EMS (+17 more)

### Community 33 - "win.rs"
Cohesion: 0.09
Nodes (15): Apartment, bytes_from_stream(), decode(), engine(), LANGUAGE_HINT, load_pdf(), max_dimension(), max_image_dimension() (+7 more)

### Community 34 - "monitor"
Cohesion: 0.08
Nodes (34): classify(), crash_explanations(), exit(), exit_status_beats_hang_verdict_beats_transport_error(), ExitInfo, ExitReason, Hung, Natural (+26 more)

### Community 35 - "prompt_tolerance.rs"
Cohesion: 0.11
Nodes (39): analyze(), budget_counts_tokens(), exact_lines_mode(), has_result_stem(), INF, is_keyword_line(), is_prompt_fragment(), java_print_prompts_before_scanner() (+31 more)

### Community 36 - "steps"
Cohesion: 0.05
Nodes (37): permissions, runs-on, steps, strategy, concurrency, cancel-in-progress, group, ACTOR (+29 more)

### Community 37 - "applog.rs"
Cohesion: 0.11
Nodes (26): add_secret(), DIR, events_are_written_redacted_with_timestamp(), failed_rotation_stops_writing_instead_of_growing(), FILE, FILE_NAME, file_rotates_and_keeps_one_old_generation(), home_dir() (+18 more)

### Community 38 - "picker.rs"
Cohesion: 0.11
Nodes (29): import_sources(), pick_files(), dialog_filters(), dialog_spec(), drops_never_push_out_other_selections(), Entry, MAX_ENTRIES, MAX_SOURCE_ENTRIES (+21 more)

### Community 39 - "check_scenarios"
Cohesion: 0.14
Nodes (19): ask(), check(), check_inner(), check_inputs(), check_scenarios(), Ctx, explain_schema(), json_request() (+11 more)

### Community 40 - "podman_path"
Cohesion: 0.10
Nodes (27): ensure_running(), failed_commands_are_described(), launch(), machine_selection_prefers_default(), output_detail(), pick_machine(), podman_info_summary(), podman_path() (+19 more)

### Community 41 - "build-site.mjs"
Cohesion: 0.11
Nodes (33): ALLOWED_SCHEMES, ASSET_PATTERNS, breadcrumbJsonLd(), build(), checkSitemapText(), DOC_BY_SRC, docBody(), DOCS (+25 more)

### Community 42 - "java.rs"
Cohesion: 0.14
Nodes (31): accepts_parameter_variants(), analyze(), choose_main(), DEFAULT_CLASS, finds_main_in_any_class(), folder(), has(), ignores_comments_and_strings() (+23 more)

### Community 43 - "app_update.rs"
Cohesion: 0.08
Nodes (20): check_error_text(), CHECK_LOCK, CHECK_TIMEOUT, clean_notes(), CONFIG_DIR, CONFIG_FILE, CONFIGURED, configured() (+12 more)

### Community 44 - "SettingsDialog.tsx"
Cohesion: 0.12
Nodes (29): DockerStatus, ENGINE_NAME, EngineChoice, PodmanOutdated, UpdateInfo, UpdateInterval, EngineNotices(), EngineSettings() (+21 more)

### Community 45 - "layout.rs"
Cohesion: 0.13
Nodes (27): CW, empty_input_gives_empty_text(), group_lines(), INDENT_CLUSTER_CHARS, indentations(), LH, Line, lower_quartile() (+19 more)

### Community 46 - "Änderungsprotokoll"
Cohesion: 0.06
Nodes (32): [1.0.0] - 2026-11-03, [1.0.1] - 2026-11-04, [1.0.2] - 2026-11-06, [1.0.3] - 2026-11-07, [1.1.0] - 2026-11-16, [1.1.1] - 2026-11-16, [1.1.2] - 2026-11-26, [1.2.1] - 2026-12-13 (+24 more)

### Community 47 - "release"
Cohesion: 0.08
Nodes (32): Code signing policy, Release process, Team roles, What is signed, Abbruch nach der Abnahme, Ablauf, Abnehmen oder ablehnen, Grenzen (+24 more)

### Community 48 - "multi_file.rs"
Cohesion: 0.09
Nodes (31): bare_word(), blocks_closed(), closed_blocks(), expected_files(), file_blocks(), file_name(), FileBlock, java_classes_in_files_of_their_own() (+23 more)

### Community 49 - "worker.rs"
Cohesion: 0.09
Nodes (22): child_main(), ChildGuard, EXIT_GRACE, MAX_HEADER_BYTES, MAX_OUTPUT_BYTES, MEMORY_LIMIT, MIB, misbehave() (+14 more)

### Community 50 - "check"
Cohesion: 0.10
Nodes (27): Walker, Availability, Available, availability(), NotConfigured, Portable, check(), due_rules() (+19 more)

### Community 51 - "status"
Cohesion: 0.19
Nodes (29): AiConfig, config_dir(), config_roundtrip_and_tolerance(), delete(), import_for_unpinned_entry_attributes_unverified_files(), imported_path(), ImportedModel, models_dir() (+21 more)

### Community 52 - "steps"
Cohesion: 0.08
Nodes (29): concurrency, cancel-in-progress, group, runs-on, steps, jobs, frontend, rust (+21 more)

### Community 53 - "mac.rs"
Cohesion: 0.11
Nodes (9): load_pdf(), pdf_error(), recognize_data(), recognize_pdf_pages(), render_page(), render_pdf_preview(), restore(), SCALE (+1 more)

### Community 54 - "start_locked"
Cohesion: 0.19
Nodes (21): Endpoint, ensure_running(), Instance, probe_health(), probe_http(), probe_loop(), probe_slots(), recover() (+13 more)

### Community 55 - "compare.rs"
Cohesion: 0.10
Nodes (23): crlf_and_cr_become_lf(), diff_handles_empty_sides(), diff_marks_missing_and_extra_lines(), diff_of_equal_texts_is_all_equal(), diff_shows_a_missing_final_newline(), DiffKind, Actual, Equal (+15 more)

### Community 56 - "ocr/mod.rs"
Cohesion: 0.12
Nodes (24): AVAILABLE, check_image_dimensions(), chunk(), crc32(), decoder_limits_are_recognized(), image_size_is_checked_from_the_header(), is_limit_error(), MAX_IMAGE_PIXELS (+16 more)

### Community 57 - "ChatResponse"
Cohesion: 0.13
Nodes (12): ChatResponse, Llm, MockLlm, AnswerFn, CutInputsLlm<F>, CuttingLlm<F>, Indexed, MeteredLlm<F> (+4 more)

### Community 58 - "super"
Cohesion: 0.12
Nodes (18): Runtime, cancel_all(), cancel_kind(), cancel_kind_only_hits_that_kind(), cancel_where(), hex_is_lowercase(), NEXT_OP, Operation (+10 more)

### Community 59 - "import_for"
Cohesion: 0.18
Nodes (22): shutdown(), hex(), check_gguf_file(), copy_to_part(), download(), download_file(), download_resumes_verifies_and_renames(), ensure_ai_available() (+14 more)

### Community 60 - "test_program.rs"
Cohesion: 0.15
Nodes (23): FILES_PLACEHOLDER, START_PLACEHOLDER, Context, context(), DIR, java(), JAVA_CLASS, java_commands() (+15 more)

### Community 61 - "gguf.rs"
Cohesion: 0.13
Nodes (19): ARRAY, Builder, check_header(), implausible_headers_are_refused(), MAX_ARRAY_LEN, MAX_DIMS, MAX_KEY_BYTES, MAX_KV (+11 more)

### Community 62 - "ensure_running_with"
Cohesion: 0.12
Nodes (11): EngineOps, ensure(), ensure_running_is_a_no_op_when_engine_answers(), ensure_running_reports_launch_errors_and_timeouts(), ensure_running_starts_podman_and_refreshes_its_endpoint(), ensure_running_waits_for_a_start_in_progress(), ensure_running_with(), messages_are_german_and_actionable() (+3 more)

### Community 63 - "api_tests.rs"
Cohesion: 0.13
Nodes (24): accessors(), ACTION_PREFIXES, action_statement(), add_accessors(), complete_free_demo(), demo_program(), every_failed_solution_is_repaired(), field() (+16 more)

### Community 64 - "CatalogModel"
Cohesion: 0.13
Nodes (24): catalog_installed(), CatalogFile, CatalogModel, CatalogRoot, download_url(), effective_files(), effective_files_keep_one_variant(), hash_matching_uses_pinned_catalog_only() (+16 more)

### Community 65 - "steps"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, BASE, GH_REPO, GH_TOKEN, jobs, pin (+16 more)

### Community 66 - "ChatMessage"
Cohesion: 0.16
Nodes (22): ChatMessage, chars(), remaining_time_counts_only_uncached_prompt_tokens(), all_steps_share_the_same_prefix(), answer_sentence(), input_ignored_repair_messages(), input_ignored_repair_messages_in(), no_input_prompt_forbids_reading() (+14 more)

### Community 67 - "steps"
Cohesion: 0.08
Nodes (23): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, pull-request, name (+15 more)

### Community 68 - "Code-Prüfer"
Cohesion: 0.08
Nodes (24): 10. Weiterentwickeln und Lizenz, 1. Was ist der Code-Prüfer?, 2. Was du brauchst (Systemvoraussetzungen), 3. Installation Schritt für Schritt, 4. Erster Start, 5. So funktioniert das Programm, 6. Bedienung Schritt für Schritt, 7. Häufige Probleme und Lösungen (+16 more)

### Community 69 - "ResultsPanel.tsx"
Cohesion: 0.16
Nodes (21): DiffLine, RunReport, StepOutput, TestResult, TestStatus, VariationResult, DiffView(), PREFIX (+13 more)

### Community 70 - "api_task.rs"
Cohesion: 0.10
Nodes (23): api_class_name(), BACKWARDS, class_names_of_api_tasks(), CLASS_PARTS, declaration_word(), FREE_DEMO, FREE_DEMO_PHRASES, MEMBER_PARTS (+15 more)

### Community 71 - "limits.rs"
Cohesion: 0.21
Nodes (20): Clause, clauses(), End, fits(), is_var(), JOINT_WORDS, lim(), Limits (+12 more)

### Community 72 - "no_input.rs"
Cohesion: 0.14
Nodes (23): BANK_ACCOUNT, CONTEXT_WORDS, default_or_example_value(), DEFAULT_STEMS, default_values_of_attributes_are_no_fixed_values(), EXAMPLE_WORDS, fixed_values_need_a_real_number_and_a_variable_word(), has_fixed_value_hint() (+15 more)

### Community 73 - "proc_guard.rs"
Cohesion: 0.10
Nodes (6): System, ADDRESS_SPACE_SLACK, KillJob, MEMORY_POLL, resident_bytes(), resident_memory_of_this_process()

### Community 74 - "steps"
Cohesion: 0.09
Nodes (22): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, publish, name (+14 more)

### Community 75 - "docs_worker.rs"
Cohesion: 0.23
Nodes (20): bomb_pdf(), bomb_pdf_is_rejected_by_the_checks(), config(), errors_of_the_import_keep_their_wording(), flooding_and_garbage_output(), hanging_worker_is_killed(), import_err(), memory_limit_of_the_worker() (+12 more)

### Community 76 - "supervise"
Cohesion: 0.17
Nodes (18): import_file_isolated(), DocsError, Failure, Crashed, Memory, failure_message(), failure_messages_are_german(), Protocol (+10 more)

### Community 77 - "project.rs"
Cohesion: 0.23
Nodes (20): BuildPlan, expand(), files(), inspect(), inspect_reports_without_engine(), java(), JAVA, java_file_names_and_warnings() (+12 more)

### Community 78 - "Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker"
Cohesion: 0.09
Nodes (21): 10. Verteilung und Paketierung, 11. Grenzen des Ansatzes (offen kommunizieren), 12. Vor der Entscheidung zu erledigen (Validierungsplan), 13. Quellen (Auswahl), 1. Projektziel und harte Anforderungen, 2. Zentrale Designentscheidung (wichtigste Best Practice), 3. Empfohlene Pipeline pro Aufgabe, 4. Modellauswahl (+13 more)

### Community 79 - "env"
Cohesion: 0.09
Nodes (22): ACTOR, ARCHIVE_JAVA, ARCHIVE_PYTHON, CATALOG_MANIFEST, EVENT_PR, EVENT_SHA, GH_REPO, GH_TOKEN (+14 more)

### Community 80 - "with"
Cohesion: 0.09
Nodes (22): with, api-token, artifact-configuration-slug, compression-level, github-artifact-id, if-no-files-found, merge-multiple, name (+14 more)

### Community 81 - "run_check"
Cohesion: 0.23
Nodes (21): block_on(), correct_code_is_ok(), different_replacement_counts_skip_the_scenario(), ineffective_scenario_is_skipped(), inputs_case_compares_with_the_reference(), is_explain(), is_scenarios(), llm() (+13 more)

### Community 82 - "serialize"
Cohesion: 0.17
Nodes (16): classify(), detect(), detect_engine(), DockerStatus, NotInstalled, NotRunning, Ok, ok_status() (+8 more)

### Community 83 - "6. Bausteine"
Cohesion: 0.10
Nodes (20): 1. Leitlinien, 2. Typografie, 3. Abstände (4/8-px-Raster), 4. Radius, Größen, Bewegung, 5. Farbrollen, 6. Bausteine, 7. Layout, 8. Begründung (+12 more)

### Community 84 - "ModelSetup.tsx"
Cohesion: 0.18
Nodes (19): deleteModel(), downloadModel(), formatGb(), importModel(), ModelInfo, ModelsProgress, onModelsProgress(), openLogDir() (+11 more)

### Community 85 - ".health"
Cohesion: 0.14
Nodes (17): at(), FAST, HealthTracker, http_hang_needs_120_s_and_4_failed_probes(), inference_hang_only_while_busy(), parse_slots(), REAL_TIMING, slot() (+9 more)

### Community 86 - "CompareMode"
Cohesion: 0.13
Nodes (15): alternatives(), majority(), CompareMode, Float, Lines, Tokens, group_outputs(), grouping_normalizes_per_mode() (+7 more)

### Community 87 - "api_multi_solution_messages"
Cohesion: 0.17
Nodes (21): api_context_lines(), api_language_rules(), api_multi_language_rules(), api_multi_solution_messages(), api_prompts_name_class_and_signatures(), api_solution_messages(), ApiContext, code_prefill() (+13 more)

### Community 88 - "react"
Cohesion: 0.16
Nodes (17): react, formatMb(), installUpdate(), UpdateOffer, Modal(), Props, panelId(), Props (+9 more)

### Community 89 - "TestCaseEditor.tsx"
Cohesion: 0.17
Nodes (18): AlternativeOutput, CompareMode, MAX_TOLERANCE, TestCase, CompareModeSelect(), Kind, parseTolerance(), Props (+10 more)

### Community 90 - "signpath-stage.mjs"
Cohesion: 0.26
Nodes (17): Ablauf im Workflow, Warum so (Abwägung), apply(), args, classify(), env(), fail(), handle() (+9 more)

### Community 91 - "build-site.test.mjs"
Cohesion: 0.15
Nodes (15): assetNames(), checkHref(), checkTokens(), decodeEntities(), downloads(), excerpt(), findUnfinished(), makeSlugger() (+7 more)

### Community 92 - "Phase"
Cohesion: 0.12
Nodes (15): AiProgress, InFlight, LastProgress, Phase, Correction, Engine, Inputs, Majority (+7 more)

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

### Community 97 - "image_bundle.rs"
Cohesion: 0.23
Nodes (11): bundle_dir(), cli(), DEV_IMAGE, image_id(), load_via_app(), loads_image_from_bundled_archive(), rmi(), save_gz() (+3 more)

### Community 98 - "updater.mjs"
Cohesion: 0.22
Nodes (14): RFC-8410, b64(), blake2b512(), [cmd, ...rest], cmdConfig(), cmdManifest(), cmdVerify(), ED25519_SPKI_PREFIX (+6 more)

### Community 99 - "env"
Cohesion: 0.12
Nodes (17): env, AMD64_JAVA, AMD64_PYTHON, BUNDLE_ARTIFACT, BUNDLE_STAGE, DIGESTS_JAVA, DIGESTS_PYTHON, HAS_SIGNPATH_TOKEN (+9 more)

### Community 100 - "api_hints.rs"
Cohesion: 0.24
Nodes (15): args(), constructor_and_method_arguments(), detail(), java(), java_message(), javac(), missing_method_on_object(), missing_static_method_and_class() (+7 more)

### Community 101 - "python.rs"
Cohesion: 0.24
Nodes (15): python_project(), auto_start(), DEFAULT_START, has_main_guard(), in_root(), is_importable(), main_guard_variants(), module_name() (+7 more)

### Community 102 - "with_recovery"
Cohesion: 0.20
Nodes (11): concurrent_steps_share_a_failed_restart(), concurrent_steps_share_one_restart(), crash(), one_fault_one_restart_two_attempts(), RecoveryGate, restart_budget_is_per_step(), Scripted, second_fault_in_the_same_step_is_final() (+3 more)

### Community 103 - "evaluate.py"
Cohesion: 0.24
Nodes (8): fmt(), label_of(), load_runs(), load_tasks(), main(), mean(), print_compare(), print_table()

### Community 104 - "CONTRIBUTING.md"
Cohesion: 0.23
Nodes (5): Privacy policy, Sicherheit, Sicherheitslücke melden, Unterstützte Versionen, Was als Sicherheitslücke gilt

### Community 105 - "App-Updater"
Cohesion: 0.13
Nodes (16): 15. Sicherheit, 1. Schlüssel erzeugen (lokal, nie in CI), 2. GitHub einrichten, 3. Erstes Release mit Updater, App-Updater, Der Dialog, Echtes Update unter Windows/macOS (empfohlen vor dem ersten produktiven Einsatz), Einrichtung durch Bernhard (einmalig) (+8 more)

### Community 106 - "bundle-windows"
Cohesion: 0.13
Nodes (14): environment, needs, outputs, runs-on, concurrency, cancel-in-progress, group, jobs (+6 more)

### Community 107 - "site-screenshots.mjs"
Cohesion: 0.15
Nodes (9): capture(), { chromium }, IMG, require, ROOT, settle(), SMALLER, toWebp() (+1 more)

### Community 108 - "solution_messages"
Cohesion: 0.17
Nodes (13): context_separator(), inputs_messages(), inputs_prompt_contains_format_examples_constraints(), inputs_schema(), InputsContext, prompts_contain_task_and_rules(), push_solution_context(), solution_messages() (+5 more)

### Community 109 - "Einrichtung – Schritt für Schritt"
Cohesion: 0.14
Nodes (14): 1. Voraussetzungen im Repository (erledigt), 2. MFA einschalten, 3. Antrag bei der SignPath Foundation, 4. SignPath einrichten (nach der Zusage), 5. GitHub einrichten, 6. Testlauf mit Test-Signing (= QAS-Lauf), 7. Erster echter Release, Einrichtung – Schritt für Schritt (+6 more)

### Community 110 - "vote_programs"
Cohesion: 0.20
Nodes (13): a_shortened_program_keeps_the_result_yellow(), ApiEvidence, confidence_rule_of_issue_59(), decide_api_confidence(), evidence(), kind_note(), notes_name_the_kind(), programs() (+5 more)

### Community 111 - "build-windows"
Cohesion: 0.14
Nodes (14): needs, outputs, permissions, runs-on, permissions, permissions, permissions, build-windows (+6 more)

### Community 112 - "mockBackend.ts"
Cohesion: 0.19
Nodes (13): @tauri-apps/api@2.13.0, @tauri-apps/api, InstallProgress, RunRequest, VariationRequest, AI, IMPORTED, IMPORTED_SOURCES (+5 more)

### Community 113 - "class_only_task"
Cohesion: 0.21
Nodes (14): backwards_is_a_method_demo_task(), backwards_is_a_program(), bank_account_is_class_only(), class_and_io_tasks_are_no_method_demo_tasks(), class_only_task(), classes_with_output_or_input_are_programs(), english_class_tasks_are_recognised(), has_console_input_hint() (+6 more)

### Community 114 - "StepOutput"
Cohesion: 0.25
Nodes (8): Ctx<'_, E>, output_for(), shown_output(), step(), Verdict, Differs, Same, Unclear

### Community 115 - "repair_with"
Cohesion: 0.23
Nodes (8): repair_falls_back_to_rootful_but_never_drops_limits(), repair_recreates_the_machine_and_probes(), repair_sim(), repair_with(), Repaired, Recreated, Rootful, SimRepair

### Community 116 - "tauri.conf.json"
Cohesion: 0.14
Nodes (13): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+5 more)

### Community 117 - "check-site-links.mjs"
Cohesion: 0.17
Nodes (10): CSP, UNFINISHED_MARK, decode(), errors, htmlFiles, idCache, idsOf(), OUT (+2 more)

### Community 118 - "ChatTemplate"
Cohesion: 0.21
Nodes (12): api_key_in_environment_and_foreign_llama_variables_removed(), args_for_log(), ChatTemplate, BuiltinChatml, FromModel, config(), ctx_size(), server_args() (+4 more)

### Community 119 - "extract_files"
Cohesion: 0.28
Nodes (13): extract_files(), header_path(), java(), java_path(), java_paths_come_from_the_code_without_headers(), looks_like(), missing_closing_fence_and_sample_blocks(), programs_without_a_single_start_get_a_hint() (+5 more)

### Community 120 - "Warum warnt Windows bzw. macOS beim Installieren?"
Cohesion: 0.17
Nodes (12): 1. Kurz erklärt: Was ist eine Signatur?, 2. Warum ist der Code-Prüfer nicht signiert?, 3. Windows: Schritt für Schritt, 4. macOS: Schritt für Schritt, 5. Echtheit prüfen, 6. Quellen, Fehlalarm des Virenschutzes melden, Inhalt (+4 more)

### Community 122 - "RuntimeFault"
Cohesion: 0.18
Nodes (7): RuntimeFailure, RuntimeFault, ConnectionLost, Crashed, Hung, Stopped, Unreachable

### Community 123 - "bundle"
Cohesion: 0.17
Nodes (12): bundle, active, icon, resources, targets, windows, displayLanguageSelector, installerHooks (+4 more)

### Community 124 - "Event"
Cohesion: 0.20
Nodes (9): Event, Eof, Message, Overflow, Message, Done, Failed, Progress (+1 more)

### Community 125 - "steps"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, id, if, name, run (+3 more)

### Community 126 - "classify"
Cohesion: 0.20
Nodes (6): check_tasks(), classify(), matches(), normalize(), summarize(), task_kind()

### Community 127 - "WireError"
Cohesion: 0.42
Nodes (9): errors_cross_the_process_boundary(), Invalid, WireError, Invalid, Mismatch, OcrUnavailable, TooLarge, TooManyPages (+1 more)

### Community 128 - "updates"
Cohesion: 0.20
Nodes (9): default-days, interval, updates, cooldown, directories, directory, package-ecosystem, schedule (+1 more)

### Community 129 - "env"
Cohesion: 0.20
Nodes (10): env, FILE_ARCH, HAS_APPLE_CERT, LLAMA_PLATFORM, OUTPUT_KEY, QAS_IMAGE_TAG, REPO, TARGET (+2 more)

### Community 130 - "pr"
Cohesion: 0.20
Nodes (10): pr, on, pull_request, workflow_dispatch, description, required, type, branches (+2 more)

### Community 131 - "outputs"
Cohesion: 0.20
Nodes (10): version, catalog, pr, qas_tag, registry, sha, version, if (+2 more)

### Community 132 - "FileLayout"
Cohesion: 0.22
Nodes (5): ExtractedFiles, FileLayout, missing_files(), missing_files_reason(), named_files_must_all_be_there()

### Community 133 - "run"
Cohesion: 0.22
Nodes (7): init_resource_dir(), init(), init(), on_drag_drop(), run(), init(), init_bundle_dir()

### Community 134 - "bundle-macos"
Cohesion: 0.22
Nodes (9): environment, needs, outputs, runs-on, bundle-macos, dmg_macos_arm64, dmg_macos_x64, updater_macos_arm64 (+1 more)

### Community 135 - "download_and_install"
Cohesion: 0.22
Nodes (5): download_and_install(), InstallProgress, Download, Installing, install_update()

### Community 136 - "TestStatus"
Cohesion: 0.22
Nodes (9): TestStatus, ApiMismatch, Error, Failed, FormatMismatch, Passed, RuntimeError, Timeout (+1 more)

### Community 138 - "catalog"
Cohesion: 0.32
Nodes (7): allowed_url(), bundled_catalog_is_valid(), catalog(), http_client(), only_hugging_face_hosts_are_allowed(), parse_catalog(), release_check_script_agrees_with_app()

### Community 139 - "fixed_values_block"
Cohesion: 0.32
Nodes (8): fixed_values_block(), fixed_values_need_number_and_unit(), fixed_values_of_other_sheets(), fixed_values_of_the_time_sheet(), lines_outside_format_blocks(), plain_number(), time_unit(), trim_trailing()

### Community 140 - "CappedBuffer"
Cohesion: 0.36
Nodes (4): capped_buffer_cut_utf8_is_lossy_not_panicking(), capped_buffer_exact_limit_not_truncated(), capped_buffer_truncates(), CappedBuffer

### Community 141 - "resources"
Cohesion: 0.25
Nodes (7): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, resources/podman/*, $schema

### Community 142 - "api_task_kind"
Cohesion: 0.33
Nodes (7): api_task_kind(), ApiKind, ClassOnly, MethodDemo, benchmark_tasks_keep_their_kind(), class_task_with_a_free_demo_main_gets_test_programs(), free_demo_class_task()

### Community 143 - "ProgramOutcome"
Cohesion: 0.43
Nodes (6): crash(), discard_disagree_and_crash(), no_compile(), ok(), out(), ProgramOutcome

### Community 144 - "resources"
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

### Community 149 - "MockLlm"
Cohesion: 0.60
Nodes (5): CutInputsLlm, CuttingLlm, MeteredLlm, MockLlm, TimedLlm

### Community 150 - "multi_file_prompts"
Cohesion: 0.33
Nodes (6): comment_marker(), common_system_prompt_is_unchanged(), files_prefill(), multi_file_prompts(), shared_prefix(), task_block()

### Community 151 - "MockSession"
Cohesion: 0.47
Nodes (3): Counters, MockExec, MockSession

### Community 152 - "[1.2.0] - 2026-12-08"
Cohesion: 0.40
Nodes (5): [1.2.0] - 2026-12-08, Behoben, Bekannte Einschränkungen, Geändert, Hinzugefügt

### Community 153 - "artifact-manifest.sh"
Cohesion: 0.60
Nodes (3): die(), manifest(), artifact-manifest.sh script

### Community 154 - "export-image-archives.sh"
Cohesion: 0.70
Nodes (4): image_ids_of(), platform_digest(), export-image-archives.sh script, sha256_of()

### Community 155 - ".is_pinned"
Cohesion: 0.40
Nodes (4): file_names_are_plain(), is_hex(), safe_file_name(), unpinned_download_is_refused_before_network()

### Community 156 - "Confidence"
Cohesion: 0.40
Nodes (5): Confidence, ConfidenceLevel, Green, Red, Yellow

### Community 157 - "fetch-llama-server.sh"
Cohesion: 0.83
Nodes (3): fetch-llama-server.sh script, sha256_of(), unzip_to()

### Community 158 - "numbers_match"
Cohesion: 0.50
Nodes (3): close(), numbers(), numbers_match()

### Community 160 - "pin-models.sh"
Cohesion: 1.00
Nodes (3): files_at(), get(), pin-models.sh script

### Community 161 - "release-stage.sh"
Cohesion: 0.83
Nodes (3): contained(), published(), release-stage.sh script

### Community 162 - "StartFailure"
Cohesion: 0.50
Nodes (3): StartFailure, Error, KvQuant

### Community 163 - "language_rules"
Cohesion: 0.67
Nodes (4): java_input_rule(), language_rules(), multi_language_rules(), python_input_rule()

### Community 164 - "VariationState"
Cohesion: 0.50
Nodes (4): VariationState, Failed, Ok, Skipped

### Community 167 - "Role"
Cohesion: 0.67
Nodes (3): Role, Assistant, User

### Community 169 - "TestSource"
Cohesion: 0.67
Nodes (3): TestSource, Generated, Sheet

## Knowledge Gaps
- **156 isolated node(s):** `RFC-8410`, `code-pruefer`, `ClassOnly`, `MethodDemo`, `Comma` (+151 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1345 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `images` connect `docker_integration.rs` to `env`, `image_bundle.rs`, `bundle-windows`, `build-windows`, `lib.rs`, `steps`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `AiError` (e.g. with `check_variations()` and `delete_model()`) actually correct?**
  _`AiError` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `RFC-8410`, `code-pruefer`, `ClassOnly` to the rest of the system?**
  _156 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `pipeline.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.021468441391155002 - nodes in this community are weakly interconnected._
- **Why does `AiError` connect `AiError` to `pipeline.rs`, `.new`, `llama.rs`, `catalog`, `generate`, `ocr_fix.rs`, `lib.rs`, `eta.rs`, `variation.rs`, `models.rs`, `MockSession`, `LlamaClient`, `monitor`, `StartFailure`, `check_scenarios`, `status`, `start_locked`, `ChatResponse`, `super`, `import_for`, `run_check`, `with_recovery`, `StepOutput`, `RuntimeFault`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `RunnerError` (e.g. with `.handle()` and `.fail()`) actually correct?**
  _`RunnerError` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `docker.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.030061892130857647 - nodes in this community are weakly interconnected._