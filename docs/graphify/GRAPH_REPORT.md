# Graph Report - Code-Prüfer  (2026-12-08)

## Corpus Check
- 155 files · ~279,391 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 25 file(s) not represented in the graph (top: .jsonl 13, (none) 5, .css 2)

## Summary
- 4380 nodes · 10444 edges · 171 communities (152 shown, 19 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 690 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- pipeline.rs
- template.rs
- sources_import.rs
- docker.rs
- images.rs
- podman_setup.rs
- .new
- ai_integration.rs
- engine.rs
- docker_integration.rs
- pdf_guard.rs
- runner/mod.rs
- models.rs
- api.ts
- ocr_fix.rs
- compare.rs
- eta.rs
- multi_file.rs
- generate
- evaluate.py
- gguf.rs
- DocsError
- lib.rs
- prepare.rs
- AiError
- variation.rs
- deploy
- cleanup.rs
- TestCaseEditor.tsx
- prompts.rs
- CodeEditor.tsx
- pdf.rs
- win.rs
- prompt_tolerance.rs
- picker.rs
- RunnerError
- steps
- api_task.rs
- llama.rs
- Progress
- app_update.rs
- status
- CatalogModel
- mac.rs
- SettingsDialog.tsx
- java.rs
- check_scenarios
- layout.rs
- Änderungsprotokoll
- release
- build-site.mjs
- ChatRequest
- StepOutput
- podman_path
- with
- mockBackend.ts
- languages.rs
- worker.rs
- supervise
- api_tests.rs
- import_for
- LanguageConfig
- package.json
- OcrFixPanel.tsx
- tauri.conf.json
- steps
- ocr/mod.rs
- check
- super
- sources.rs
- steps
- Code-Prüfer
- limits.rs
- proc_guard.rs
- steps
- docs_worker.rs
- ChatMessage
- no_input.rs
- project.rs
- Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker
- env
- with
- run_check
- serialize
- 6. Bausteine
- signpath-stage.mjs
- Output
- docx.rs
- Sandbox
- LlamaClient
- compilerOptions
- Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)
- updater.mjs
- CompileOutcome
- ModelSetup.tsx
- AiPanel.tsx
- ensure_running_with
- env
- build-site.test.mjs
- api_hints.rs
- python.rs
- App-Updater
- DockerBanner.tsx
- substitute
- start_server
- api_model
- MockLlm
- bundle-windows
- repair_with
- site-screenshots.mjs
- StepOutput
- CONTRIBUTING.md
- Einrichtung – Schritt für Schritt
- build-windows
- ensure_running
- api_multi_solution_messages
- download_and_install
- ChatTemplate
- Event
- Warum warnt Windows bzw. macOS beim Installieren?
- check-site-links.mjs
- Phase
- steps
- multi_solution_messages
- WireError
- updates
- env
- pr
- outputs
- scripts
- .solution_request
- run
- bundle-macos
- TestStatus
- Tabs.tsx
- fixed_values_block
- solution_messages
- resources
- MockSession
- inputs_messages
- resources
- KI-Benchmark
- default.json
- artifact-manifest.sh
- export-image-archives.sh
- context_grows_with_slots
- parse_completion
- AiGate
- pin-models.sh
- release-stage.sh
- fake_server
- VariationState
- fetch-llama-server.sh
- fetch-podman-installer.sh
- fetch-model.sh
- ApiKind
- Role
- Privacy Policy.md
- check-version-unreleased.sh
- install-signer.sh
- pr-head-check.sh
- release-notes.sh
- signpath-round.sh
- InFlight<'_, P>
- code-pruefer

## God Nodes (most connected - your core abstractions)
1. `AiError` - 145 edges
2. `generate()` - 111 edges
3. `RunnerError` - 87 edges
4. `LanguageConfig` - 69 edges
5. `App()` - 62 edges
6. `DocsError` - 60 edges
7. `ChatRequest` - 57 edges
8. `generate_with()` - 51 edges
9. `req()` - 48 edges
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

## Communities (171 total, 19 thin omitted)

### Community 0 - "pipeline.rs"
Cohesion: 0.02
Nodes (133): API_TASK_REASON, as_stdin(), cap_for_method_demo(), CHARS_PER_TOKEN, CHECK_SECONDS, clean_inputs(), close_enough(), CLOSE_TIMEOUT (+125 more)

### Community 1 - "template.rs"
Cohesion: 0.06
Nodes (83): accept_templates(), block_template(), check_output(), compatible(), contains_token(), Declared, declared_placeholders(), detect_templates() (+75 more)

### Community 2 - "sources_import.rs"
Cohesion: 0.06
Nodes (70): BUILD_DIRS, choose_language(), Class, BuildDir, Ignore, Skip, Source, classify() (+62 more)

### Community 3 - "docker.rs"
Cohesion: 0.04
Nodes (58): discovered_podman_host(), AttemptError, Timeout, Unreachable, candidate_hosts(), connect_gives_up_with_reason(), CONNECT_POLICY, connect_retries_with_backoff_until_engine_answers() (+50 more)

### Community 4 - "images.rs"
Cohesion: 0.07
Nodes (61): engine_arch(), ImageIdentity, arch_mapping(), archive_path(), archive_path_selection(), ArchiveDigests, bundle_dir(), BUNDLE_DIR (+53 more)

### Community 5 - "podman_setup.rs"
Cohesion: 0.05
Nodes (71): install_podman(), bundled_installer(), cli_exit_code(), cli_exit_codes(), decode_wsl_output(), elevated_script(), elevated_script_checks_the_copy_and_installs_for_all_users(), encode_ps() (+63 more)

### Community 6 - ".new"
Cohesion: 0.13
Nodes (72): block_on(), cancel_while_solutions_are_written(), cancellation_stops_the_flow(), class_task_gets_test_programs(), class_task_without_compiling_solution_or_programs_is_red(), clear_majority_skips_repairs(), constant_output_without_input_hint_is_only_yellow(), container_error_while_solutions_are_written_is_reported() (+64 more)

### Community 7 - "ai_integration.rs"
Cohesion: 0.05
Nodes (39): cli(), engine_running(), llama_server_answers_with_json_schema(), llama_server_hardening(), local(), model(), pipeline_on_sample_tasks(), pipeline_survives_engine_restart() (+31 more)

### Community 8 - "engine.rs"
Cohesion: 0.04
Nodes (69): acknowledge_migration(), choice_serializes_for_frontend(), ChoiceSource, Config, Default, Registry, CONFIG_DIR, config_dir() (+61 more)

### Community 9 - "docker_integration.rs"
Cohesion: 0.06
Nodes (67): strategy, needs, outputs, runs-on, strategy, arch, file_arch, llama (+59 more)

### Community 10 - "pdf_guard.rs"
Cohesion: 0.07
Nodes (58): account(), ascii85(), bomb_pdf(), Bounded, bounded_decoders(), check(), check_document(), check_raw() (+50 more)

### Community 11 - "runner/mod.rs"
Cohesion: 0.08
Nodes (53): STDIN_FILE, ai_prompt_tolerance_respects_forbidden_newline(), ai_template_check_uses_cleaned_output(), ai_test_tolerates_prompt(), apply_template_check(), apply_template_check_to(), bad_files_are_rejected_before_engine_access(), block_on() (+45 more)

### Community 12 - "models.rs"
Cohesion: 0.05
Nodes (52): ai_available(), AiStatus, CATALOG, CATALOG_JSON, CHUNK, CONFIG_DIR, CONFIG_FILE, CONFIG_LOCK (+44 more)

### Community 13 - "api.ts"
Cohesion: 0.08
Nodes (55): acknowledgeEngineNotice(), aiStatus(), applyVariation(), cancelVariations(), checkForUpdate(), checkVariations(), ConfidenceLevel, DiffKind (+47 more)

### Community 14 - "ocr_fix.rs"
Cohesion: 0.07
Nodes (49): added_lines_and_content_are_rejected(), Answer, apply_fixes(), check(), confusable(), CONFUSABLE, edit_distance(), edit_distance_counts_characters() (+41 more)

### Community 15 - "compare.rs"
Cohesion: 0.06
Nodes (41): capped_buffer_cut_utf8_is_lossy_not_panicking(), capped_buffer_exact_limit_not_truncated(), capped_buffer_truncates(), CappedBuffer, CompareMode, Float, Lines, Tokens (+33 more)

### Community 16 - "eta.rs"
Cohesion: 0.07
Nodes (39): answers_of_one_request_are_combined(), BLEND_TOKENS, covered_seconds(), default_speeds(), defaults_are_the_slow_assumption(), eta_range(), EtaRange, format_range() (+31 more)

### Community 17 - "multi_file.rs"
Cohesion: 0.07
Nodes (49): bare_word(), blocks_closed(), closed_blocks(), expected_files(), extract_files(), ExtractedFiles, file_blocks(), file_name() (+41 more)

### Community 18 - "generate"
Cohesion: 0.09
Nodes (27): api_task_result(), Attempt, Attempt<S>, class_task_in_a_language_without_test_programs_is_reported(), close_all(), compiler_text(), first_fatal(), generate() (+19 more)

### Community 19 - "evaluate.py"
Cohesion: 0.07
Nodes (21): ApiReference, check_tasks(), classify(), close(), fmt(), java_test_source(), label_of(), load_runs() (+13 more)

### Community 20 - "gguf.rs"
Cohesion: 0.06
Nodes (24): ARRAY, Builder, check_header(), implausible_headers_are_refused(), MAX_ARRAY_LEN, MAX_DIMS, MAX_KEY_BYTES, MAX_KV (+16 more)

### Community 21 - "DocsError"
Cohesion: 0.08
Nodes (44): data_url(), detect(), detect_checks_extension_and_content(), DocsError, Invalid, Mismatch, OcrUnavailable, Read (+36 more)

### Community 22 - "lib.rs"
Cohesion: 0.05
Nodes (25): acknowledge_engine_notice(), AI_EVENT, ai_status(), check_for_update(), check_variations(), DOCS_EVENT, ENGINE_EVENT, generate_tests() (+17 more)

### Community 23 - "prepare.rs"
Cohesion: 0.07
Nodes (41): BORDER_COLUMN_SHARE, border_columns(), choose_scale(), content_bounds(), content_bounds_crop_with_margin(), CONTENT_THRESHOLD, contrast_is_stretched(), CROP_MARGIN (+33 more)

### Community 24 - "AiError"
Cohesion: 0.09
Nodes (21): server_path(), warm_up(), AiError, Cancelled, Http, Other, RuntimeMissing, Start (+13 more)

### Community 25 - "variation.rs"
Cohesion: 0.06
Nodes (40): assignment_target(), collapse_ws(), explain_messages(), explain_schema(), EXPLAIN_SYSTEM, EXPLAIN_TEMPERATURE, ExplainAnswer, explanation_quote_must_be_in_the_code() (+32 more)

### Community 26 - "deploy"
Cohesion: 0.05
Nodes (43): if, name, permissions, runs-on, steps, concurrency, cancel-in-progress, group (+35 more)

### Community 27 - "cleanup.rs"
Cohesion: 0.11
Nodes (38): app_repos_are_own_registry(), broken_tags_kept(), classify(), CleanupReport, core(), current_with_pre_release(), dev_and_foreign_never_removed(), higher_versions_kept() (+30 more)

### Community 28 - "TestCaseEditor.tsx"
Cohesion: 0.09
Nodes (39): AlternativeOutput, CompareMode, DiffLine, MAX_TOLERANCE, RunReport, StepOutput, TestCase, TestResult (+31 more)

### Community 29 - "prompts.rs"
Cohesion: 0.06
Nodes (43): API_SOLUTION_RULES, Block, class_name_from_task(), class_name_from_task_sheet(), CODE_STOP, COMMON_SYSTEM, extract_blocks(), extract_code() (+35 more)

### Community 30 - "CodeEditor.tsx"
Cohesion: 0.10
Nodes (37): JAVA, PY, SourceFile, SourcePickKind, SourcesInfo, clamp(), CodeEditor(), maxHeight() (+29 more)

### Community 31 - "pdf.rs"
Cohesion: 0.09
Nodes (24): damaged(), extract(), gaps_inside_a_string_become_spaces(), garbage_gives_german_error(), guard_enabled(), guarded(), hostile_pdfs_are_rejected_before_extraction(), INNER_GAP_EMS (+16 more)

### Community 32 - "win.rs"
Cohesion: 0.09
Nodes (16): Apartment, bytes_from_stream(), decode(), engine(), LANGUAGE_HINT, load_pdf(), max_dimension(), max_image_dimension() (+8 more)

### Community 33 - "prompt_tolerance.rs"
Cohesion: 0.11
Nodes (39): analyze(), budget_counts_tokens(), exact_lines_mode(), has_result_stem(), INF, is_keyword_line(), is_prompt_fragment(), java_print_prompts_before_scanner() (+31 more)

### Community 34 - "picker.rs"
Cohesion: 0.10
Nodes (29): import_sources(), pick_files(), dialog_filters(), dialog_spec(), drops_never_push_out_other_selections(), Entry, MAX_ENTRIES, MAX_SOURCE_ENTRIES (+21 more)

### Community 35 - "RunnerError"
Cohesion: 0.09
Nodes (28): prepare_images(), shutdown_background(), connect(), connect_policy(), connect_quick(), CountingReader<R>, file_hash_is_sha256_hex(), image_exists() (+20 more)

### Community 36 - "steps"
Cohesion: 0.05
Nodes (37): permissions, runs-on, steps, strategy, concurrency, cancel-in-progress, group, ACTOR (+29 more)

### Community 37 - "api_task.rs"
Cohesion: 0.10
Nodes (36): api_class_name(), api_task_kind(), BACKWARDS, backwards_is_a_method_demo_task(), backwards_is_a_program(), bank_account_is_class_only(), benchmark_tasks_keep_their_kind(), class_and_io_tasks_are_no_method_demo_tasks() (+28 more)

### Community 38 - "llama.rs"
Cohesion: 0.07
Nodes (30): API_KEY_ENV, CACHE_RAM_MIB, CTX_PER_SLOT, CTX_SIZE, exit_explanations(), explain_exit(), HEALTH_INTERVAL, HEALTH_TIMEOUT (+22 more)

### Community 39 - "Progress"
Cohesion: 0.12
Nodes (23): check_limits(), collect_outputs(), CollectedOutputs, compile_in_sandbox(), compile_out(), Compiled, message_output(), prepare() (+15 more)

### Community 40 - "app_update.rs"
Cohesion: 0.08
Nodes (23): Availability, Available, availability(), NotConfigured, Portable, CHECK_LOCK, CHECK_TIMEOUT, clean_notes() (+15 more)

### Community 41 - "status"
Cohesion: 0.17
Nodes (32): AiConfig, catalog(), config_dir(), config_roundtrip_and_tolerance(), delete(), file_len(), import_for_unpinned_entry_attributes_unverified_files(), imported_path() (+24 more)

### Community 42 - "CatalogModel"
Cohesion: 0.10
Nodes (30): allowed_url(), bundled_catalog_is_valid(), catalog_installed(), CatalogFile, CatalogModel, CatalogRoot, download_url(), effective_files() (+22 more)

### Community 43 - "mac.rs"
Cohesion: 0.09
Nodes (13): load_pdf(), pdf_error(), recognize_data(), recognize_image(), recognize_pdf_pages(), render_page(), render_pdf_preview(), restore() (+5 more)

### Community 44 - "SettingsDialog.tsx"
Cohesion: 0.12
Nodes (27): react, formatMb(), installUpdate(), UpdateInfo, UpdateInterval, UpdateOffer, EngineSettings(), Modal() (+19 more)

### Community 45 - "java.rs"
Cohesion: 0.15
Nodes (30): accepts_parameter_variants(), analyze(), choose_main(), DEFAULT_CLASS, finds_main_in_any_class(), folder(), has(), ignores_comments_and_strings() (+22 more)

### Community 46 - "check_scenarios"
Cohesion: 0.18
Nodes (15): ask(), check(), check_inner(), check_inputs(), check_scenarios(), Ctx, json_request(), outcome() (+7 more)

### Community 47 - "layout.rs"
Cohesion: 0.14
Nodes (26): CW, empty_input_gives_empty_text(), group_lines(), INDENT_CLUSTER_CHARS, indentations(), LH, Line, lower_quartile() (+18 more)

### Community 48 - "Änderungsprotokoll"
Cohesion: 0.06
Nodes (31): [1.0.0] - 2026-11-03, [1.0.1] - 2026-11-04, [1.0.2] - 2026-11-06, [1.0.3] - 2026-11-07, [1.1.0] - 2026-11-16, [1.1.1] - 2026-11-16, [1.1.2] - 2026-11-26, Behoben (+23 more)

### Community 49 - "release"
Cohesion: 0.09
Nodes (31): Code signing policy, Release process, Team roles, What is signed, Abbruch nach der Abnahme, Ablauf, Abnehmen oder ablehnen, Grenzen (+23 more)

### Community 50 - "build-site.mjs"
Cohesion: 0.12
Nodes (28): ALLOWED_SCHEMES, ASSET_PATTERNS, breadcrumbJsonLd(), build(), DOC_BY_SRC, docBody(), DOCS, docsIndexBody() (+20 more)

### Community 51 - "ChatRequest"
Cohesion: 0.17
Nodes (13): ChatRequest, ChatResponse, Llm, MockLlm, AnswerFn, CutInputsLlm<F>, CuttingLlm<F>, Indexed (+5 more)

### Community 52 - "StepOutput"
Cohesion: 0.12
Nodes (27): all_crash_input_is_invalid_not_dropped(), Alternative, alternatives(), alternatives_list_the_minority_outputs(), fits_templates(), GeneratedTest, ignored_samples(), ignoring_input() (+19 more)

### Community 53 - "podman_path"
Cohesion: 0.13
Nodes (21): launch(), output_detail(), pick_machine(), podman_info_summary(), podman_path(), podman_start_steps(), podman_version(), RealOps (+13 more)

### Community 54 - "with"
Cohesion: 0.08
Nodes (28): concurrency, cancel-in-progress, group, runs-on, steps, jobs, frontend, rust (+20 more)

### Community 55 - "mockBackend.ts"
Cohesion: 0.09
Nodes (25): dependencies, monaco-editor@0.57.0, @monaco-editor/react@4.7.0, react@19.3.1, react-dom@19.3.1, @tauri-apps/api@2.12.5, @tauri-apps/plugin-opener@2.7.3, monaco-editor (+17 more)

### Community 56 - "languages.rs"
Cohesion: 0.11
Nodes (20): DEV_OVERRIDES, EntryError, EntryPoint, FILE_PLACEHOLDER, fixed_entry(), get(), IMAGE_REGISTRY, IMAGE_TAG (+12 more)

### Community 57 - "worker.rs"
Cohesion: 0.10
Nodes (21): MAX_FILE_BYTES, skip_guard_for_self_test(), child_main(), EXIT_GRACE, MAX_HEADER_BYTES, MAX_OUTPUT_BYTES, MEMORY_LIMIT, MIB (+13 more)

### Community 58 - "supervise"
Cohesion: 0.14
Nodes (20): ChildGuard, DocsError, Failure, Crashed, Memory, failure_message(), failure_messages_are_german(), Protocol (+12 more)

### Community 59 - "api_tests.rs"
Cohesion: 0.16
Nodes (23): ApiEvidence, confidence_rule_of_issue_59(), crash(), decide_api_confidence(), discard_disagree_and_crash(), every_failed_solution_is_repaired(), evidence(), GREEN_MIN_TESTS (+15 more)

### Community 60 - "import_for"
Cohesion: 0.18
Nodes (22): shutdown(), hex(), check_gguf_file(), copy_to_part(), download(), download_file(), download_resumes_verifies_and_renames(), ensure_ai_available() (+14 more)

### Community 61 - "LanguageConfig"
Cohesion: 0.15
Nodes (22): FILES_PLACEHOLDER, LanguageConfig, START_PLACEHOLDER, DIR, java(), JAVA_CLASS, java_commands(), java_context_collects_packages() (+14 more)

### Community 62 - "package.json"
Cohesion: 0.10
Nodes (25): devDependencies, marked@18.2.1, @tauri-apps/cli@2.12.6, @types/node@26.6.6, @types/react@19.3.0, @types/react-dom@19.3.0, typescript@7.0.2, vite@8.3.8 (+17 more)

### Community 63 - "OcrFixPanel.tsx"
Cohesion: 0.13
Nodes (24): AiProgress, AiStatus, applyOcrFixes(), cancelAi(), CANCELLED, ImportResult, importTaskDocument(), OcrFix (+16 more)

### Community 64 - "tauri.conf.json"
Cohesion: 0.08
Nodes (25): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+17 more)

### Community 65 - "steps"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, BASE, GH_REPO, GH_TOKEN, jobs, pin (+16 more)

### Community 66 - "ocr/mod.rs"
Cohesion: 0.14
Nodes (21): AVAILABLE, check_image_dimensions(), chunk(), crc32(), decoder_limits_are_recognized(), image_size_is_checked_from_the_header(), is_limit_error(), MAX_IMAGE_PIXELS (+13 more)

### Community 67 - "check"
Cohesion: 0.13
Nodes (21): Walker, check(), due_rules(), endpoint(), info(), Interval, Daily, Never (+13 more)

### Community 68 - "super"
Cohesion: 0.14
Nodes (15): cancel_all(), cancel_kind(), cancel_kind_only_hits_that_kind(), cancel_where(), hex_is_lowercase(), NEXT_OP, Operation, OperationKind (+7 more)

### Community 69 - "sources.rs"
Cohesion: 0.18
Nodes (22): normalize_newlines(), default_run_cmd(), default_run_command_starts_the_default_name(), MAX_INPUT_BYTES, clean_content(), dangerous_or_odd_paths_are_rejected(), err(), files() (+14 more)

### Community 70 - "steps"
Cohesion: 0.08
Nodes (23): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, pull-request, name (+15 more)

### Community 71 - "Code-Prüfer"
Cohesion: 0.08
Nodes (24): 10. Weiterentwickeln und Lizenz, 1. Was ist der Code-Prüfer?, 2. Was du brauchst (Systemvoraussetzungen), 3. Installation Schritt für Schritt, 4. Erster Start, 5. So funktioniert das Programm, 6. Bedienung Schritt für Schritt, 7. Häufige Probleme und Lösungen (+16 more)

### Community 72 - "limits.rs"
Cohesion: 0.21
Nodes (20): Clause, clauses(), End, fits(), is_var(), JOINT_WORDS, lim(), Limits (+12 more)

### Community 73 - "proc_guard.rs"
Cohesion: 0.10
Nodes (6): System, ADDRESS_SPACE_SLACK, KillJob, MEMORY_POLL, resident_bytes(), resident_memory_of_this_process()

### Community 74 - "steps"
Cohesion: 0.09
Nodes (22): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, publish, name (+14 more)

### Community 75 - "docs_worker.rs"
Cohesion: 0.23
Nodes (20): bomb_pdf(), bomb_pdf_is_rejected_by_the_checks(), config(), errors_of_the_import_keep_their_wording(), flooding_and_garbage_output(), hanging_worker_is_killed(), import_err(), memory_limit_of_the_worker() (+12 more)

### Community 76 - "ChatMessage"
Cohesion: 0.17
Nodes (20): ChatMessage, chars(), remaining_time_counts_only_uncached_prompt_tokens(), all_steps_share_the_same_prefix(), answer_sentence(), input_ignored_repair_messages_in(), no_input_repair_messages(), no_input_repair_messages_in() (+12 more)

### Community 77 - "no_input.rs"
Cohesion: 0.15
Nodes (22): BANK_ACCOUNT, CONTEXT_WORDS, default_or_example_value(), DEFAULT_STEMS, default_values_of_attributes_are_no_fixed_values(), EXAMPLE_WORDS, fixed_values_need_a_real_number_and_a_variable_word(), has_fixed_value_hint() (+14 more)

### Community 78 - "project.rs"
Cohesion: 0.23
Nodes (20): BuildPlan, expand(), files(), inspect(), inspect_reports_without_engine(), java(), JAVA, java_file_names_and_warnings() (+12 more)

### Community 79 - "Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker"
Cohesion: 0.09
Nodes (21): 10. Verteilung und Paketierung, 11. Grenzen des Ansatzes (offen kommunizieren), 12. Vor der Entscheidung zu erledigen (Validierungsplan), 13. Quellen (Auswahl), 1. Projektziel und harte Anforderungen, 2. Zentrale Designentscheidung (wichtigste Best Practice), 3. Empfohlene Pipeline pro Aufgabe, 4. Modellauswahl (+13 more)

### Community 80 - "env"
Cohesion: 0.09
Nodes (22): ACTOR, ARCHIVE_JAVA, ARCHIVE_PYTHON, CATALOG_MANIFEST, EVENT_PR, EVENT_SHA, GH_REPO, GH_TOKEN (+14 more)

### Community 81 - "with"
Cohesion: 0.09
Nodes (22): with, api-token, artifact-configuration-slug, compression-level, github-artifact-id, if-no-files-found, merge-multiple, name (+14 more)

### Community 82 - "run_check"
Cohesion: 0.23
Nodes (21): block_on(), correct_code_is_ok(), different_replacement_counts_skip_the_scenario(), ineffective_scenario_is_skipped(), inputs_case_compares_with_the_reference(), is_explain(), is_scenarios(), llm() (+13 more)

### Community 83 - "serialize"
Cohesion: 0.17
Nodes (16): classify(), detect(), detect_engine(), DockerStatus, NotInstalled, NotRunning, Ok, ok_status() (+8 more)

### Community 84 - "6. Bausteine"
Cohesion: 0.10
Nodes (20): 1. Leitlinien, 2. Typografie, 3. Abstände (4/8-px-Raster), 4. Radius, Größen, Bewegung, 5. Farbrollen, 6. Bausteine, 7. Layout, 8. Begründung (+12 more)

### Community 85 - "signpath-stage.mjs"
Cohesion: 0.24
Nodes (18): Ablauf im Workflow, Warum so (Abwägung), 6. Wo liegt was, apply(), args, classify(), env(), fail() (+10 more)

### Community 86 - "Output"
Cohesion: 0.16
Nodes (4): Session, Output, EngineOps, RepairOps

### Community 87 - "docx.rs"
Cohesion: 0.19
Nodes (14): body(), document_text(), DOCUMENT_XML, docx(), DocxText, extract(), images_are_reported(), invalid() (+6 more)

### Community 88 - "Sandbox"
Cohesion: 0.17
Nodes (6): active(), at_most_three_sandboxes_at_once(), ExecOutput, multi_sandbox_lock(), Sandbox, sandbox_slots()

### Community 89 - "LlamaClient"
Cohesion: 0.22
Nodes (10): assemble_answer(), cancel_stops_a_request_with_n_answers(), completion_body(), completion_body_n(), full_prompt(), LlamaClient, prefill_and_stop_make_a_complete_code_block(), request_bodies() (+2 more)

### Community 90 - "compilerOptions"
Cohesion: 0.11
Nodes (18): compilerOptions, allowImportingTsExtensions, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+10 more)

### Community 91 - "Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)"
Cohesion: 0.11
Nodes (18): 10. Release-Workflow, 11. Konventionen, 12. Eine neue Programmiersprache hinzufügen, 13. Ein neues KI-Modell hinzufügen, 14. Beitragsablauf (Branch und Pull Request), 16. Weitere Dokumente, 17. Website (GitHub Pages), 1. Architektur (+10 more)

### Community 92 - "updater.mjs"
Cohesion: 0.20
Nodes (14): RFC-8410, b64(), blake2b512(), [cmd, ...rest], cmdConfig(), cmdManifest(), cmdVerify(), ED25519_SPKI_PREFIX (+6 more)

### Community 93 - "CompileOutcome"
Cohesion: 0.18
Nodes (8): CompileOutcome, Counters, InFlight, MockExec, MockSession, Run, Shared, P

### Community 94 - "ModelSetup.tsx"
Cohesion: 0.20
Nodes (17): deleteModel(), downloadModel(), formatGb(), importModel(), ModelInfo, ModelsProgress, onModelsProgress(), PickedFiles (+9 more)

### Community 95 - "AiPanel.tsx"
Cohesion: 0.19
Nodes (17): GenerateResult, generateTests(), onAiProgress(), OutputTemplate, AiPanel(), disagreeing(), formatDuration(), LEVEL_HINT (+9 more)

### Community 96 - "ensure_running_with"
Cohesion: 0.20
Nodes (10): ensure(), ensure_running_is_a_no_op_when_engine_answers(), ensure_running_reports_launch_errors_and_timeouts(), ensure_running_starts_podman_and_refreshes_its_endpoint(), ensure_running_waits_for_a_start_in_progress(), ensure_running_with(), messages_are_german_and_actionable(), missing_podman_is_reported_without_start_or_connection_details() (+2 more)

### Community 97 - "env"
Cohesion: 0.12
Nodes (17): env, AMD64_JAVA, AMD64_PYTHON, BUNDLE_ARTIFACT, BUNDLE_STAGE, DIGESTS_JAVA, DIGESTS_PYTHON, HAS_SIGNPATH_TOKEN (+9 more)

### Community 98 - "build-site.test.mjs"
Cohesion: 0.17
Nodes (15): assetNames(), checkHref(), checkTokens(), decodeEntities(), downloads(), excerpt(), findUnfinished(), makeSlugger() (+7 more)

### Community 99 - "api_hints.rs"
Cohesion: 0.24
Nodes (15): args(), constructor_and_method_arguments(), detail(), java(), java_message(), javac(), missing_method_on_object(), missing_static_method_and_class() (+7 more)

### Community 100 - "python.rs"
Cohesion: 0.24
Nodes (15): python_project(), auto_start(), DEFAULT_START, has_main_guard(), in_root(), is_importable(), main_guard_variants(), module_name() (+7 more)

### Community 101 - "App-Updater"
Cohesion: 0.13
Nodes (16): 15. Sicherheit, 1. Schlüssel erzeugen (lokal, nie in CI), 2. GitHub einrichten, 3. Erstes Release mit Updater, App-Updater, Der Dialog, Echtes Update unter Windows/macOS (empfohlen vor dem ersten produktiven Einsatz), Einrichtung durch Bernhard (einmalig) (+8 more)

### Community 102 - "DockerBanner.tsx"
Cohesion: 0.21
Nodes (15): DockerStatus, ENGINE_NAME, EngineChoice, PodmanOutdated, EngineNotices(), EngineState, ExtLink(), ImagesState (+7 more)

### Community 103 - "substitute"
Cohesion: 0.19
Nodes (15): ch(), Change, code_mask(), describe(), fields_negative_literals_and_for_heads(), java_class_name_survives_substitution(), java_replaces_declarations_and_keeps_comments_and_strings(), literals_in_text_need_whole_numbers() (+7 more)

### Community 104 - "start_server"
Cohesion: 0.17
Nodes (13): Endpoint, local_http(), pid_file(), remove_pid_file(), Running, start_server(), Started, StartFailure (+5 more)

### Community 105 - "api_model"
Cohesion: 0.26
Nodes (16): api_model(), blocks(), class_task_repairs_every_failed_solution(), disagreeing_solution_makes_test_programs_yellow(), invalid_paths_and_two_mains_are_repaired(), is_api_solution(), is_programs(), java_req() (+8 more)

### Community 106 - "MockLlm"
Cohesion: 0.21
Nodes (15): CutInputsLlm, CuttingLlm, java_program(), MeteredLlm, MockLlm, qas_decimal_output_fails_integer_placeholder(), qas_req(), qas_split_template_yields_real_values() (+7 more)

### Community 107 - "bundle-windows"
Cohesion: 0.13
Nodes (14): environment, needs, outputs, runs-on, concurrency, cancel-in-progress, group, jobs (+6 more)

### Community 108 - "repair_with"
Cohesion: 0.21
Nodes (8): repair_falls_back_to_rootful_but_never_drops_limits(), repair_recreates_the_machine_and_probes(), repair_sim(), repair_with(), Repaired, Recreated, Rootful, SimRepair

### Community 109 - "site-screenshots.mjs"
Cohesion: 0.15
Nodes (9): capture(), { chromium }, IMG, require, ROOT, settle(), SMALLER, toWebp() (+1 more)

### Community 110 - "StepOutput"
Cohesion: 0.23
Nodes (8): Ctx<'_, E>, output_for(), shown_output(), step(), Verdict, Differs, Same, Unclear

### Community 111 - "CONTRIBUTING.md"
Cohesion: 0.27
Nodes (4): Sicherheit, Sicherheitslücke melden, Unterstützte Versionen, Was als Sicherheitslücke gilt

### Community 112 - "Einrichtung – Schritt für Schritt"
Cohesion: 0.14
Nodes (14): 1. Voraussetzungen im Repository (erledigt), 2. MFA einschalten, 3. Antrag bei der SignPath Foundation, 4. SignPath einrichten (nach der Zusage), 5. GitHub einrichten, 6. Testlauf mit Test-Signing (= QAS-Lauf), 7. Erster echter Release, Einrichtung – Schritt für Schritt (+6 more)

### Community 113 - "build-windows"
Cohesion: 0.14
Nodes (14): needs, outputs, permissions, runs-on, permissions, permissions, permissions, build-windows (+6 more)

### Community 114 - "ensure_running"
Cohesion: 0.16
Nodes (14): api_keys_are_random_hex(), available_memory(), batch_thread_count(), batch_threads_are_the_physical_cores(), ensure_running(), free_port(), free_port_is_nonzero(), identity_check_needs_our_alias() (+6 more)

### Community 115 - "api_multi_solution_messages"
Cohesion: 0.24
Nodes (14): api_context_lines(), api_language_rules(), api_multi_language_rules(), api_multi_solution_messages(), api_prompts_name_class_and_signatures(), api_solution_messages(), ApiContext, compares_grades() (+6 more)

### Community 116 - "download_and_install"
Cohesion: 0.17
Nodes (8): check_error_text(), download_and_install(), error_texts_are_german(), install_error_text(), InstallProgress, Download, Installing, install_update()

### Community 117 - "ChatTemplate"
Cohesion: 0.21
Nodes (11): api_key_in_environment_and_foreign_llama_variables_removed(), ChatTemplate, BuiltinChatml, FromModel, config(), ctx_size(), server_args(), server_args_bind_localhost_with_key() (+3 more)

### Community 118 - "Event"
Cohesion: 0.18
Nodes (9): Event, Eof, Message, Overflow, Message, Done, Failed, Progress (+1 more)

### Community 119 - "Warum warnt Windows bzw. macOS beim Installieren?"
Cohesion: 0.17
Nodes (12): 1. Kurz erklärt: Was ist eine Signatur?, 2. Warum ist der Code-Prüfer nicht signiert?, 3. Windows: Schritt für Schritt, 4. macOS: Schritt für Schritt, 5. Echtheit prüfen, 6. Quellen, Fehlalarm des Virenschutzes melden, Inhalt (+4 more)

### Community 120 - "check-site-links.mjs"
Cohesion: 0.18
Nodes (10): CSP, UNFINISHED_MARK, decode(), errors, htmlFiles, idCache, idsOf(), OUT (+2 more)

### Community 121 - "Phase"
Cohesion: 0.18
Nodes (11): AiProgress, LastProgress, Phase, Correction, Engine, Inputs, Majority, Model (+3 more)

### Community 122 - "steps"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, id, if, name, run (+3 more)

### Community 123 - "multi_solution_messages"
Cohesion: 0.22
Nodes (10): context_separator(), java_input_rule(), language_rules(), multi_language_rules(), multi_solution_messages(), push_layout(), push_solution_context(), python_input_rule() (+2 more)

### Community 124 - "WireError"
Cohesion: 0.42
Nodes (9): errors_cross_the_process_boundary(), Invalid, WireError, Invalid, Mismatch, OcrUnavailable, TooLarge, TooManyPages (+1 more)

### Community 125 - "updates"
Cohesion: 0.20
Nodes (9): default-days, interval, updates, cooldown, directories, directory, package-ecosystem, schedule (+1 more)

### Community 126 - "env"
Cohesion: 0.20
Nodes (10): env, FILE_ARCH, HAS_APPLE_CERT, LLAMA_PLATFORM, OUTPUT_KEY, QAS_IMAGE_TAG, REPO, TARGET (+2 more)

### Community 127 - "pr"
Cohesion: 0.20
Nodes (10): pr, on, pull_request, workflow_dispatch, description, required, type, branches (+2 more)

### Community 128 - "outputs"
Cohesion: 0.20
Nodes (10): version, catalog, pr, qas_tag, registry, sha, version, if (+2 more)

### Community 129 - "scripts"
Cohesion: 0.20
Nodes (10): scripts, build, build:site, check:site, dev, preview, tauri, test:site (+2 more)

### Community 130 - ".solution_request"
Cohesion: 0.22
Nodes (9): code_prefill(), comment_marker(), common_system_prompt_is_unchanged(), fence(), files_prefill(), files_rule(), multi_file_prompts(), shared_prefix() (+1 more)

### Community 131 - "run"
Cohesion: 0.22
Nodes (7): init_resource_dir(), init(), init(), on_drag_drop(), run(), init(), init_bundle_dir()

### Community 132 - "bundle-macos"
Cohesion: 0.22
Nodes (9): environment, needs, outputs, runs-on, bundle-macos, dmg_macos_arm64, dmg_macos_x64, updater_macos_arm64 (+1 more)

### Community 133 - "TestStatus"
Cohesion: 0.22
Nodes (9): TestStatus, ApiMismatch, Error, Failed, FormatMismatch, Passed, RuntimeError, Timeout (+1 more)

### Community 134 - "Tabs.tsx"
Cohesion: 0.39
Nodes (7): panelId(), Props, StatusTone, TabBar(), TabDef, tabId(), TabPanel()

### Community 135 - "fixed_values_block"
Cohesion: 0.32
Nodes (8): fixed_values_block(), fixed_values_need_number_and_unit(), fixed_values_of_other_sheets(), fixed_values_of_the_time_sheet(), lines_outside_format_blocks(), plain_number(), time_unit(), trim_trailing()

### Community 136 - "solution_messages"
Cohesion: 0.29
Nodes (8): input_ignored_repair_messages(), no_input_prompt_forbids_reading(), single_file_prompt_texts(), single_file_prompts_are_unchanged(), solution_messages(), solution_prompt_uses_class_from_task(), solutions_get_no_comments_rule_instead_of_comment_duty(), steps_rule_and_fixed_values_only_without_input()

### Community 137 - "resources"
Cohesion: 0.25
Nodes (7): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, resources/podman/*, $schema

### Community 138 - "MockSession"
Cohesion: 0.38
Nodes (4): Executor, Counters, MockExec, MockSession

### Community 139 - "inputs_messages"
Cohesion: 0.38
Nodes (6): inputs_messages(), inputs_prompt_contains_format_examples_constraints(), inputs_schema(), InputsContext, prompts_contain_task_and_rules(), structure_schema()

### Community 140 - "resources"
Cohesion: 0.29
Nodes (6): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, $schema

### Community 141 - "KI-Benchmark"
Cohesion: 0.33
Nodes (5): Auswertung, Bekannte Grenzen, KI-Benchmark, Lauf, Vorbereitung (Linux)

### Community 142 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 143 - "artifact-manifest.sh"
Cohesion: 0.60
Nodes (3): die(), manifest(), artifact-manifest.sh script

### Community 144 - "export-image-archives.sh"
Cohesion: 0.70
Nodes (4): image_ids_of(), platform_digest(), export-image-archives.sh script, sha256_of()

### Community 145 - "context_grows_with_slots"
Cohesion: 0.40
Nodes (4): context_exceeded(), context_grows_with_slots(), kv_quant_unsupported(), server_slots()

### Community 146 - "parse_completion"
Cohesion: 0.60
Nodes (5): parse_answers(), parse_cached_prompt_tokens(), parse_completion(), parse_completions(), parse_template()

### Community 148 - "pin-models.sh"
Cohesion: 1.00
Nodes (3): files_at(), get(), pin-models.sh script

### Community 149 - "release-stage.sh"
Cohesion: 0.83
Nodes (3): contained(), published(), release-stage.sh script

### Community 151 - "VariationState"
Cohesion: 0.50
Nodes (4): VariationState, Failed, Ok, Skipped

### Community 155 - "ApiKind"
Cohesion: 0.67
Nodes (3): ApiKind, ClassOnly, MethodDemo

### Community 156 - "Role"
Cohesion: 0.67
Nodes (3): Role, Assistant, User

## Knowledge Gaps
- **138 isolated node(s):** `RFC-8410`, `code-pruefer`, `ClassOnly`, `MethodDemo`, `Comma` (+133 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1286 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `images` connect `docker_integration.rs` to `ai_integration.rs`, `bundle-windows`, `build-windows`, `lib.rs`, `steps`, `env`?**
  _High betweenness centrality (0.060) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `AiError` (e.g. with `check_variations()` and `delete_model()`) actually correct?**
  _`AiError` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `RFC-8410`, `code-pruefer`, `ClassOnly` to the rest of the system?**
  _138 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `pipeline.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.02126309108219613 - nodes in this community are weakly interconnected._
- **Why does `AiError` connect `AiError` to `pipeline.rs`, `.new`, `MockSession`, `models.rs`, `ocr_fix.rs`, `eta.rs`, `parse_completion`, `generate`, `lib.rs`, `variation.rs`, `llama.rs`, `status`, `CatalogModel`, `check_scenarios`, `ChatRequest`, `import_for`, `super`, `run_check`, `Output`, `LlamaClient`, `CompileOutcome`, `start_server`, `api_model`, `MockLlm`, `StepOutput`, `ensure_running`?**
  _High betweenness centrality (0.056) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `RunnerError` (e.g. with `.handle()` and `.fail()`) actually correct?**
  _`RunnerError` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `template.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05854049719326383 - nodes in this community are weakly interconnected._