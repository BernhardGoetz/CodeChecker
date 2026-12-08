# Graph Report - Code-Prüfer  (2026-12-08)

## Corpus Check
- 155 files · ~282,201 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 25 file(s) not represented in the graph (top: .jsonl 13, (none) 5, .css 2)

## Summary
- 4397 nodes · 10477 edges · 170 communities (152 shown, 18 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 691 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- pipeline.rs
- docker.rs
- template.rs
- sources_import.rs
- images.rs
- ai_integration.rs
- .new
- generate
- docker_integration.rs
- pdf_guard.rs
- podman_setup.rs
- AiError
- runner/mod.rs
- models.rs
- app_update.rs
- ocr_fix.rs
- multi_file.rs
- compare.rs
- api.ts
- eta.rs
- evaluate.py
- gguf.rs
- lib.rs
- DocsError
- prepare.rs
- engine.rs
- variation.rs
- DockerBanner.tsx
- deploy
- cleanup.rs
- prompts.rs
- win.rs
- CodeEditor.tsx
- prompt_tolerance.rs
- pdf.rs
- steps
- picker.rs
- package.json
- api_task.rs
- llama.rs
- RunnerError
- mockBackend.ts
- build-site.mjs
- Änderungsprotokoll
- java.rs
- import_for
- status
- check_scenarios
- layout.rs
- podman_path
- LanguageConfig
- StepOutput
- api_tests.rs
- steps
- ChatRequest
- mac.rs
- serialize
- Progress
- ocr/mod.rs
- Stored
- worker.rs
- super
- ai/mod.rs
- OcrFixPanel.tsx
- steps
- catalog
- ensure_running_with
- steps
- Code-Prüfer
- ResultsPanel.tsx
- limits.rs
- proc_guard.rs
- steps
- docs_worker.rs
- ChatMessage
- no_input.rs
- sources.rs
- project.rs
- Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker
- images
- env
- with
- run_check
- release
- 6. Bausteine
- start_server
- docx.rs
- supervise
- try_host
- TestCaseEditor.tsx
- LlamaClient
- signpath-stage.mjs
- build-site.test.mjs
- .calls
- compilerOptions
- Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)
- ModelSetup.tsx
- AiPanel.tsx
- python.rs
- updater.mjs
- env
- api_hints.rs
- App-Updater
- substitute
- repair_with
- site-screenshots.mjs
- StepOutput
- CONTRIBUTING.md
- Einrichtung – Schritt für Schritt
- api_multi_solution_messages
- tauri.conf.json
- download_and_install
- check-site-links.mjs
- ensure_running
- Warum warnt Windows bzw. macOS beim Installieren?
- MockLlm
- bundle
- Event
- Release mit QAS-Stufe und Abnahme
- steps
- multi_solution_messages
- WireError
- updates
- env
- bundle-windows
- pr
- outputs
- .solution_request
- run
- outputs
- Endpoint
- TestStatus
- Tabs.tsx
- completion_body
- fixed_values_block
- solution_messages
- resources
- MockSession
- inputs_messages
- Failure
- resources
- KI-Benchmark
- default.json
- context_grows_with_slots
- part_set
- artifact-manifest.sh
- export-image-archives.sh
- AiGate
- pin-models.sh
- release-stage.sh
- VariationState
- fetch-llama-server.sh
- fetch-podman-installer.sh
- fetch-model.sh
- locate_server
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
3. `RunnerError` - 90 edges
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
- `Abbruch nach der Abnahme` --references--> `release()`  [INFERRED]
  docs/RELEASE_QAS.md → scripts/build-site.test.mjs
- `Grenzen` --references--> `release()`  [INFERRED]
  docs/RELEASE_QAS.md → scripts/build-site.test.mjs
- `Nötige GitHub-Einstellungen (einmalig)` --references--> `release()`  [INFERRED]
  docs/RELEASE_QAS.md → scripts/build-site.test.mjs
- `Was nach der Abnahme passiert` --references--> `release()`  [INFERRED]
  docs/RELEASE_QAS.md → scripts/build-site.test.mjs

## Import Cycles
- 1-file cycle: `src-tauri/src/proc_guard.rs -> src-tauri/src/proc_guard.rs`
- 2-file cycle: `src-tauri/src/runner/languages.rs -> src-tauri/src/runner/project.rs -> src-tauri/src/runner/languages.rs`
- 2-file cycle: `src-tauri/src/runner/docker.rs -> src-tauri/src/runner/mod.rs -> src-tauri/src/runner/docker.rs`
- 2-file cycle: `src-tauri/src/runner/mod.rs -> src-tauri/src/runner/project.rs -> src-tauri/src/runner/mod.rs`

## Communities (170 total, 18 thin omitted)

### Community 0 - "pipeline.rs"
Cohesion: 0.02
Nodes (133): API_TASK_REASON, as_stdin(), cap_for_method_demo(), CHARS_PER_TOKEN, CHECK_SECONDS, clean_inputs(), close_enough(), CLOSE_TIMEOUT (+125 more)

### Community 1 - "docker.rs"
Cohesion: 0.03
Nodes (63): discovered_podman_host(), ensure_podman_pipe(), active(), at_most_three_sandboxes_at_once(), candidate_hosts(), connect_policy(), CONNECT_POLICY, connect_quick() (+55 more)

### Community 2 - "template.rs"
Cohesion: 0.06
Nodes (82): accept_templates(), block_template(), check_output(), compatible(), contains_token(), Declared, declared_placeholders(), detect_templates() (+74 more)

### Community 3 - "sources_import.rs"
Cohesion: 0.06
Nodes (70): BUILD_DIRS, choose_language(), Class, BuildDir, Ignore, Skip, Source, classify() (+62 more)

### Community 4 - "images.rs"
Cohesion: 0.07
Nodes (62): ImageIdentity, inspect_identity(), tag_image(), arch_mapping(), archive_path(), archive_path_selection(), ArchiveDigests, bundle_dir() (+54 more)

### Community 5 - "ai_integration.rs"
Cohesion: 0.05
Nodes (39): cli(), engine_running(), llama_server_answers_with_json_schema(), llama_server_hardening(), local(), model(), pipeline_on_sample_tasks(), pipeline_survives_engine_restart() (+31 more)

### Community 6 - ".new"
Cohesion: 0.13
Nodes (74): block_on(), cancel_while_solutions_are_written(), cancellation_stops_the_flow(), class_task_without_compiling_solution_or_programs_is_red(), clear_majority_skips_repairs(), constant_output_without_input_hint_is_only_yellow(), container_error_while_solutions_are_written_is_reported(), cut_off_inputs_answer_is_salvaged_without_second_request() (+66 more)

### Community 7 - "generate"
Cohesion: 0.06
Nodes (44): AiProgress, api_task_result(), Attempt, Attempt<S>, class_task_in_a_language_without_test_programs_is_reported(), close_all(), compiler_text(), first_fatal() (+36 more)

### Community 8 - "docker_integration.rs"
Cohesion: 0.07
Nodes (64): environment, needs, outputs, runs-on, strategy, strategy, arch, file_arch (+56 more)

### Community 9 - "pdf_guard.rs"
Cohesion: 0.07
Nodes (59): account(), ascii85(), bomb_pdf(), Bounded, bounded_decoders(), check(), check_document(), check_raw() (+51 more)

### Community 10 - "podman_setup.rs"
Cohesion: 0.05
Nodes (65): bundled_installer(), cli_exit_code(), cli_exit_codes(), decode_wsl_output(), elevated_script(), elevated_script_checks_the_copy_and_installs_for_all_users(), encode_ps(), EXIT_BAD_HASH (+57 more)

### Community 11 - "AiError"
Cohesion: 0.07
Nodes (22): AiError, Cancelled, Http, Other, RuntimeMissing, Start, cancellable(), CompileOutcome (+14 more)

### Community 12 - "runner/mod.rs"
Cohesion: 0.08
Nodes (55): ends_with_newline(), STDIN_FILE, ai_prompt_tolerance_respects_forbidden_newline(), ai_template_check_uses_cleaned_output(), ai_test_tolerates_prompt(), apply_template_check(), apply_template_check_to(), bad_files_are_rejected_before_engine_access() (+47 more)

### Community 13 - "models.rs"
Cohesion: 0.05
Nodes (52): ai_available(), AiStatus, CATALOG, CATALOG_JSON, CHUNK, CONFIG_DIR, CONFIG_FILE, CONFIG_LOCK (+44 more)

### Community 14 - "app_update.rs"
Cohesion: 0.06
Nodes (44): Walker, Availability, Available, availability(), NotConfigured, Portable, check(), CHECK_LOCK (+36 more)

### Community 15 - "ocr_fix.rs"
Cohesion: 0.07
Nodes (49): added_lines_and_content_are_rejected(), Answer, apply_fixes(), check(), confusable(), CONFUSABLE, edit_distance(), edit_distance_counts_characters() (+41 more)

### Community 16 - "multi_file.rs"
Cohesion: 0.07
Nodes (50): bare_word(), blocks_closed(), closed_blocks(), expected_files(), extract_files(), ExtractedFiles, file_blocks(), file_name() (+42 more)

### Community 17 - "compare.rs"
Cohesion: 0.06
Nodes (39): capped_buffer_cut_utf8_is_lossy_not_panicking(), capped_buffer_exact_limit_not_truncated(), capped_buffer_truncates(), CappedBuffer, CompareMode, Float, Lines, Tokens (+31 more)

### Community 18 - "api.ts"
Cohesion: 0.08
Nodes (53): acknowledgeEngineNotice(), aiStatus(), applyVariation(), cancelVariations(), checkForUpdate(), checkVariations(), ConfidenceLevel, DiffKind (+45 more)

### Community 19 - "eta.rs"
Cohesion: 0.07
Nodes (39): answers_of_one_request_are_combined(), BLEND_TOKENS, covered_seconds(), default_speeds(), defaults_are_the_slow_assumption(), eta_range(), EtaRange, format_range() (+31 more)

### Community 20 - "evaluate.py"
Cohesion: 0.07
Nodes (21): ApiReference, check_tasks(), classify(), close(), fmt(), java_test_source(), label_of(), load_runs() (+13 more)

### Community 21 - "gguf.rs"
Cohesion: 0.06
Nodes (24): ARRAY, Builder, check_header(), implausible_headers_are_refused(), MAX_ARRAY_LEN, MAX_DIMS, MAX_KEY_BYTES, MAX_KV (+16 more)

### Community 22 - "lib.rs"
Cohesion: 0.05
Nodes (27): acknowledge_engine_notice(), AI_EVENT, ai_status(), check_for_update(), check_variations(), DOCS_EVENT, ENGINE_EVENT, generate_tests() (+19 more)

### Community 23 - "DocsError"
Cohesion: 0.08
Nodes (44): data_url(), detect(), detect_checks_extension_and_content(), DocsError, Invalid, Mismatch, OcrUnavailable, Read (+36 more)

### Community 24 - "prepare.rs"
Cohesion: 0.07
Nodes (41): BORDER_COLUMN_SHARE, border_columns(), choose_scale(), content_bounds(), content_bounds_crop_with_margin(), CONTENT_THRESHOLD, contrast_is_stretched(), CROP_MARGIN (+33 more)

### Community 25 - "engine.rs"
Cohesion: 0.06
Nodes (40): CONFIG_DIR, CONFIG_FILE, ConfigFile, CREATE_NO_WINDOW, DEFAULT_MACHINE, DOWNLOAD_URL, ENGINE_NAME, FAST (+32 more)

### Community 26 - "variation.rs"
Cohesion: 0.06
Nodes (40): assignment_target(), collapse_ws(), explain_messages(), explain_schema(), EXPLAIN_SYSTEM, EXPLAIN_TEMPERATURE, ExplainAnswer, explanation_quote_must_be_in_the_code() (+32 more)

### Community 27 - "DockerBanner.tsx"
Cohesion: 0.09
Nodes (39): react, DockerStatus, ENGINE_NAME, EngineChoice, formatMb(), installUpdate(), PodmanOutdated, UpdateInfo (+31 more)

### Community 28 - "deploy"
Cohesion: 0.05
Nodes (43): if, name, permissions, runs-on, steps, concurrency, cancel-in-progress, group (+35 more)

### Community 29 - "cleanup.rs"
Cohesion: 0.11
Nodes (38): app_repos_are_own_registry(), broken_tags_kept(), classify(), CleanupReport, core(), current_with_pre_release(), dev_and_foreign_never_removed(), higher_versions_kept() (+30 more)

### Community 30 - "prompts.rs"
Cohesion: 0.06
Nodes (43): API_SOLUTION_RULES, Block, class_name_from_task(), class_name_from_task_sheet(), CODE_STOP, COMMON_SYSTEM, extract_blocks(), extract_code() (+35 more)

### Community 31 - "win.rs"
Cohesion: 0.09
Nodes (17): Apartment, bytes_from_stream(), decode(), engine(), image_error(), LANGUAGE_HINT, load_pdf(), max_dimension() (+9 more)

### Community 32 - "CodeEditor.tsx"
Cohesion: 0.11
Nodes (37): JAVA, PY, LanguageInfo, SourceFile, SourcePickKind, SourcesInfo, clamp(), CodeEditor() (+29 more)

### Community 33 - "prompt_tolerance.rs"
Cohesion: 0.11
Nodes (40): analyze(), budget_counts_tokens(), exact_lines_mode(), has_result_stem(), INF, is_keyword_line(), is_prompt_fragment(), java_print_prompts_before_scanner() (+32 more)

### Community 34 - "pdf.rs"
Cohesion: 0.09
Nodes (24): MAX_PAGES, damaged(), extract(), gaps_inside_a_string_become_spaces(), garbage_gives_german_error(), guard_enabled(), guarded(), INNER_GAP_EMS (+16 more)

### Community 35 - "steps"
Cohesion: 0.05
Nodes (37): permissions, runs-on, steps, strategy, concurrency, cancel-in-progress, group, ACTOR (+29 more)

### Community 36 - "picker.rs"
Cohesion: 0.11
Nodes (29): import_sources(), pick_files(), dialog_filters(), dialog_spec(), drops_never_push_out_other_selections(), Entry, MAX_ENTRIES, MAX_SOURCE_ENTRIES (+21 more)

### Community 37 - "package.json"
Cohesion: 0.07
Nodes (35): devDependencies, marked@18.4.0, @tauri-apps/cli@2.12.6, @types/node@26.6.11, @types/react@19.3.3, @types/react-dom@19.3.0, typescript@7.0.2, vite@8.4.0 (+27 more)

### Community 38 - "api_task.rs"
Cohesion: 0.10
Nodes (36): api_class_name(), api_task_kind(), BACKWARDS, backwards_is_a_method_demo_task(), backwards_is_a_program(), bank_account_is_class_only(), benchmark_tasks_keep_their_kind(), class_and_io_tasks_are_no_method_demo_tasks() (+28 more)

### Community 39 - "llama.rs"
Cohesion: 0.07
Nodes (29): API_KEY_ENV, api_keys_are_random_hex(), CACHE_RAM_MIB, CTX_PER_SLOT, CTX_SIZE, exit_explanations(), explain_exit(), HEALTH_INTERVAL (+21 more)

### Community 40 - "RunnerError"
Cohesion: 0.10
Nodes (21): ExecOutput, kill_outcome(), kill_outcome_accepts_only_a_clean_sandbox(), kill_run(), Sandbox, language(), memory_limit_applied(), memory_limit_must_be_the_sandbox_limit() (+13 more)

### Community 41 - "mockBackend.ts"
Cohesion: 0.08
Nodes (30): dependencies, monaco-editor@0.58.0, @monaco-editor/react@4.7.0, react@19.3.1, react-dom@19.3.1, @tauri-apps/api@2.12.5, @tauri-apps/plugin-opener@2.7.3, monaco-editor (+22 more)

### Community 42 - "build-site.mjs"
Cohesion: 0.11
Nodes (33): ALLOWED_SCHEMES, ASSET_PATTERNS, breadcrumbJsonLd(), build(), checkSitemapText(), DOC_BY_SRC, docBody(), DOCS (+25 more)

### Community 43 - "Änderungsprotokoll"
Cohesion: 0.06
Nodes (33): [1.0.0] - 2026-11-03, [1.0.1] - 2026-11-04, [1.0.2] - 2026-11-06, [1.0.3] - 2026-11-07, [1.1.0] - 2026-11-16, [1.1.1] - 2026-11-16, [1.1.2] - 2026-11-26, [1.2.0] - 2026-12-08 (+25 more)

### Community 44 - "java.rs"
Cohesion: 0.15
Nodes (30): accepts_parameter_variants(), analyze(), choose_main(), DEFAULT_CLASS, finds_main_in_any_class(), folder(), has(), ignores_comments_and_strings() (+22 more)

### Community 45 - "import_for"
Cohesion: 0.13
Nodes (26): shutdown(), hex(), allowed_url(), check_gguf_file(), content_range_and_percent(), content_range_start(), copy_to_part(), download() (+18 more)

### Community 46 - "status"
Cohesion: 0.19
Nodes (30): AiConfig, config_dir(), config_roundtrip_and_tolerance(), delete(), file_len(), import_for_unpinned_entry_attributes_unverified_files(), imported_path(), ImportedModel (+22 more)

### Community 47 - "check_scenarios"
Cohesion: 0.18
Nodes (15): ask(), check(), check_inner(), check_inputs(), check_scenarios(), Ctx, json_request(), outcome() (+7 more)

### Community 48 - "layout.rs"
Cohesion: 0.14
Nodes (26): CW, empty_input_gives_empty_text(), group_lines(), INDENT_CLUSTER_CHARS, indentations(), LH, Line, lower_quartile() (+18 more)

### Community 49 - "podman_path"
Cohesion: 0.11
Nodes (23): ensure_running(), failed_commands_are_described(), launch(), machine_selection_prefers_default(), output_detail(), pick_machine(), podman_info_summary(), podman_path() (+15 more)

### Community 50 - "LanguageConfig"
Cohesion: 0.12
Nodes (22): DEV_OVERRIDES, EntryError, EntryPoint, FILE_PLACEHOLDER, fixed_entry(), get(), IMAGE_REGISTRY, IMAGE_TAG (+14 more)

### Community 51 - "StepOutput"
Cohesion: 0.12
Nodes (28): all_crash_input_is_invalid_not_dropped(), Alternative, alternatives(), alternatives_list_the_minority_outputs(), fits_templates(), GeneratedTest, ignored_samples(), ignoring_input() (+20 more)

### Community 52 - "api_tests.rs"
Cohesion: 0.14
Nodes (26): ApiKind, ClassOnly, MethodDemo, ApiEvidence, confidence_rule_of_issue_59(), crash(), decide_api_confidence(), discard_disagree_and_crash() (+18 more)

### Community 53 - "steps"
Cohesion: 0.08
Nodes (29): concurrency, cancel-in-progress, group, runs-on, steps, jobs, frontend, rust (+21 more)

### Community 54 - "ChatRequest"
Cohesion: 0.17
Nodes (13): ChatRequest, ChatResponse, Llm, MockLlm, AnswerFn, CutInputsLlm<F>, CuttingLlm<F>, Indexed (+5 more)

### Community 55 - "mac.rs"
Cohesion: 0.11
Nodes (9): load_pdf(), recognize_data(), recognize_image(), recognize_pdf_pages(), render_page(), render_pdf_preview(), restore(), SCALE (+1 more)

### Community 56 - "serialize"
Cohesion: 0.12
Nodes (23): classify(), detect(), detect_engine(), DockerStatus, NotInstalled, NotRunning, Ok, ok_status() (+15 more)

### Community 57 - "Progress"
Cohesion: 0.15
Nodes (17): check_limits(), collect_outputs(), CollectedOutputs, compile_in_sandbox(), Compiled, message_output(), ProgramRun, Progress (+9 more)

### Community 58 - "ocr/mod.rs"
Cohesion: 0.12
Nodes (24): AVAILABLE, check_image_dimensions(), chunk(), crc32(), decoder_limits_are_recognized(), image_size_is_checked_from_the_header(), is_limit_error(), MAX_IMAGE_PIXELS (+16 more)

### Community 59 - "Stored"
Cohesion: 0.11
Nodes (26): acknowledge_migration(), choice_serializes_for_frontend(), ChoiceSource, Config, Default, Registry, config_dir(), config_file_roundtrip() (+18 more)

### Community 60 - "worker.rs"
Cohesion: 0.10
Nodes (20): skip_guard_for_self_test(), child_main(), EXIT_GRACE, MAX_HEADER_BYTES, MAX_OUTPUT_BYTES, MEMORY_LIMIT, MIB, misbehave() (+12 more)

### Community 61 - "super"
Cohesion: 0.14
Nodes (21): FILES_PLACEHOLDER, Context, DIR, java(), JAVA_CLASS, java_commands(), java_context_collects_packages(), java_other_class_names_and_errors() (+13 more)

### Community 62 - "ai/mod.rs"
Cohesion: 0.13
Nodes (16): cancel_all(), cancel_kind(), cancel_kind_only_hits_that_kind(), cancel_where(), hex_is_lowercase(), NEXT_OP, Operation, OperationKind (+8 more)

### Community 63 - "OcrFixPanel.tsx"
Cohesion: 0.13
Nodes (24): AiProgress, AiStatus, applyOcrFixes(), cancelAi(), CANCELLED, ImportResult, importTaskDocument(), OcrFix (+16 more)

### Community 64 - "steps"
Cohesion: 0.08
Nodes (24): concurrency, cancel-in-progress, group, BASE, GH_REPO, GH_TOKEN, jobs, pin (+16 more)

### Community 65 - "catalog"
Cohesion: 0.15
Nodes (22): bundled_catalog_is_valid(), catalog(), catalog_installed(), CatalogFile, CatalogModel, CatalogRoot, download_url(), effective_files() (+14 more)

### Community 66 - "ensure_running_with"
Cohesion: 0.13
Nodes (11): EngineOps, ensure(), ensure_running_is_a_no_op_when_engine_answers(), ensure_running_reports_launch_errors_and_timeouts(), ensure_running_starts_podman_and_refreshes_its_endpoint(), ensure_running_waits_for_a_start_in_progress(), ensure_running_with(), messages_are_german_and_actionable() (+3 more)

### Community 67 - "steps"
Cohesion: 0.08
Nodes (23): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, pull-request, name (+15 more)

### Community 68 - "Code-Prüfer"
Cohesion: 0.08
Nodes (24): 10. Weiterentwickeln und Lizenz, 1. Was ist der Code-Prüfer?, 2. Was du brauchst (Systemvoraussetzungen), 3. Installation Schritt für Schritt, 4. Erster Start, 5. So funktioniert das Programm, 6. Bedienung Schritt für Schritt, 7. Häufige Probleme und Lösungen (+16 more)

### Community 69 - "ResultsPanel.tsx"
Cohesion: 0.16
Nodes (21): DiffLine, RunReport, StepOutput, TestResult, TestStatus, VariationResult, DiffView(), PREFIX (+13 more)

### Community 70 - "limits.rs"
Cohesion: 0.21
Nodes (20): Clause, clauses(), End, fits(), is_var(), JOINT_WORDS, lim(), Limits (+12 more)

### Community 71 - "proc_guard.rs"
Cohesion: 0.10
Nodes (6): System, ADDRESS_SPACE_SLACK, KillJob, MEMORY_POLL, resident_bytes(), resident_memory_of_this_process()

### Community 72 - "steps"
Cohesion: 0.09
Nodes (22): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, jobs, publish, name (+14 more)

### Community 73 - "docs_worker.rs"
Cohesion: 0.23
Nodes (20): bomb_pdf(), bomb_pdf_is_rejected_by_the_checks(), config(), errors_of_the_import_keep_their_wording(), flooding_and_garbage_output(), hanging_worker_is_killed(), import_err(), memory_limit_of_the_worker() (+12 more)

### Community 74 - "ChatMessage"
Cohesion: 0.17
Nodes (20): ChatMessage, chars(), remaining_time_counts_only_uncached_prompt_tokens(), all_steps_share_the_same_prefix(), answer_sentence(), input_ignored_repair_messages_in(), no_input_repair_messages(), no_input_repair_messages_in() (+12 more)

### Community 75 - "no_input.rs"
Cohesion: 0.15
Nodes (22): BANK_ACCOUNT, CONTEXT_WORDS, default_or_example_value(), DEFAULT_STEMS, default_values_of_attributes_are_no_fixed_values(), EXAMPLE_WORDS, fixed_values_need_a_real_number_and_a_variable_word(), has_fixed_value_hint() (+14 more)

### Community 76 - "sources.rs"
Cohesion: 0.20
Nodes (20): normalize_newlines(), MAX_INPUT_BYTES, clean_content(), dangerous_or_odd_paths_are_rejected(), err(), files(), files_are_cleaned(), java() (+12 more)

### Community 77 - "project.rs"
Cohesion: 0.23
Nodes (20): BuildPlan, expand(), files(), inspect(), inspect_reports_without_engine(), java(), JAVA, java_file_names_and_warnings() (+12 more)

### Community 78 - "Entscheidungsgrundlage: Lokale Offline-KI für einen Programmieraufgaben-Checker"
Cohesion: 0.09
Nodes (21): 10. Verteilung und Paketierung, 11. Grenzen des Ansatzes (offen kommunizieren), 12. Vor der Entscheidung zu erledigen (Validierungsplan), 13. Quellen (Auswahl), 1. Projektziel und harte Anforderungen, 2. Zentrale Designentscheidung (wichtigste Best Practice), 3. Empfohlene Pipeline pro Aufgabe, 4. Modellauswahl (+13 more)

### Community 79 - "images"
Cohesion: 0.10
Nodes (21): needs, outputs, permissions, runs-on, permissions, concurrency, cancel-in-progress, group (+13 more)

### Community 80 - "env"
Cohesion: 0.09
Nodes (22): ACTOR, ARCHIVE_JAVA, ARCHIVE_PYTHON, CATALOG_MANIFEST, EVENT_PR, EVENT_SHA, GH_REPO, GH_TOKEN (+14 more)

### Community 81 - "with"
Cohesion: 0.09
Nodes (22): with, api-token, artifact-configuration-slug, compression-level, github-artifact-id, if-no-files-found, merge-multiple, name (+14 more)

### Community 82 - "run_check"
Cohesion: 0.23
Nodes (21): block_on(), correct_code_is_ok(), different_replacement_counts_skip_the_scenario(), ineffective_scenario_is_skipped(), inputs_case_compares_with_the_reference(), is_explain(), is_scenarios(), llm() (+13 more)

### Community 83 - "release"
Cohesion: 0.13
Nodes (21): Code signing policy, Release process, Team roles, What is signed, 0. Überblick, 1. Einmalige Vorbereitung, 2. Erster Testlauf (QAS ohne Freigabe), 3. Erste echte Veröffentlichung (+13 more)

### Community 84 - "6. Bausteine"
Cohesion: 0.10
Nodes (20): 1. Leitlinien, 2. Typografie, 3. Abstände (4/8-px-Raster), 4. Radius, Größen, Bewegung, 5. Farbrollen, 6. Bausteine, 7. Layout, 8. Begründung (+12 more)

### Community 85 - "start_server"
Cohesion: 0.13
Nodes (18): api_key_in_environment_and_foreign_llama_variables_removed(), ChatTemplate, BuiltinChatml, FromModel, config(), pid_file(), remove_pid_file(), server_args() (+10 more)

### Community 86 - "docx.rs"
Cohesion: 0.18
Nodes (14): body(), document_text(), DOCUMENT_XML, docx(), DocxText, extract(), images_are_reported(), invalid() (+6 more)

### Community 87 - "supervise"
Cohesion: 0.20
Nodes (13): ChildGuard, DocsError, import(), missing_worker_binary_is_an_error(), run(), RunError, Failed, Start (+5 more)

### Community 88 - "try_host"
Cohesion: 0.16
Nodes (16): AttemptError, Timeout, Unreachable, connect_gives_up_with_reason(), connect_retries_with_backoff_until_engine_answers(), connect_with(), failure_reason(), hosts() (+8 more)

### Community 89 - "TestCaseEditor.tsx"
Cohesion: 0.17
Nodes (18): AlternativeOutput, CompareMode, MAX_TOLERANCE, TestCase, CompareModeSelect(), Kind, parseTolerance(), Props (+10 more)

### Community 90 - "LlamaClient"
Cohesion: 0.19
Nodes (12): assemble_answer(), cancel_stops_a_request_with_n_answers(), full_prompt(), LlamaClient, local_http(), parse_answers(), parse_cached_prompt_tokens(), parse_completion() (+4 more)

### Community 91 - "signpath-stage.mjs"
Cohesion: 0.26
Nodes (17): Ablauf im Workflow, Warum so (Abwägung), apply(), args, classify(), env(), fail(), handle() (+9 more)

### Community 92 - "build-site.test.mjs"
Cohesion: 0.15
Nodes (15): assetNames(), checkHref(), checkTokens(), decodeEntities(), downloads(), excerpt(), findUnfinished(), makeSlugger() (+7 more)

### Community 93 - ".calls"
Cohesion: 0.24
Nodes (17): api_model(), blocks(), class_task_gets_test_programs(), class_task_repairs_every_failed_solution(), disagreeing_solution_makes_test_programs_yellow(), invalid_paths_and_two_mains_are_repaired(), is_api_solution(), is_programs() (+9 more)

### Community 94 - "compilerOptions"
Cohesion: 0.11
Nodes (18): compilerOptions, allowImportingTsExtensions, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+10 more)

### Community 95 - "Mitmachen beim Code-Prüfer (für Entwicklerinnen und Entwickler)"
Cohesion: 0.11
Nodes (18): 10. Release-Workflow, 11. Konventionen, 12. Eine neue Programmiersprache hinzufügen, 13. Ein neues KI-Modell hinzufügen, 14. Beitragsablauf (Branch und Pull Request), 16. Weitere Dokumente, 17. Website (GitHub Pages), 1. Architektur (+10 more)

### Community 96 - "ModelSetup.tsx"
Cohesion: 0.20
Nodes (17): deleteModel(), downloadModel(), formatGb(), importModel(), ModelInfo, ModelsProgress, onModelsProgress(), PickedFiles (+9 more)

### Community 97 - "AiPanel.tsx"
Cohesion: 0.19
Nodes (17): GenerateResult, generateTests(), onAiProgress(), OutputTemplate, AiPanel(), disagreeing(), formatDuration(), LEVEL_HINT (+9 more)

### Community 98 - "python.rs"
Cohesion: 0.23
Nodes (16): python_project(), auto_start(), DEFAULT_START, has_main_guard(), in_root(), is_importable(), main_guard_variants(), module_name() (+8 more)

### Community 99 - "updater.mjs"
Cohesion: 0.22
Nodes (14): RFC-8410, b64(), blake2b512(), [cmd, ...rest], cmdConfig(), cmdManifest(), cmdVerify(), ED25519_SPKI_PREFIX (+6 more)

### Community 100 - "env"
Cohesion: 0.12
Nodes (17): env, AMD64_JAVA, AMD64_PYTHON, BUNDLE_ARTIFACT, BUNDLE_STAGE, DIGESTS_JAVA, DIGESTS_PYTHON, HAS_SIGNPATH_TOKEN (+9 more)

### Community 101 - "api_hints.rs"
Cohesion: 0.24
Nodes (15): args(), constructor_and_method_arguments(), detail(), java(), java_message(), javac(), missing_method_on_object(), missing_static_method_and_class() (+7 more)

### Community 102 - "App-Updater"
Cohesion: 0.13
Nodes (16): 15. Sicherheit, 1. Schlüssel erzeugen (lokal, nie in CI), 2. GitHub einrichten, 3. Erstes Release mit Updater, App-Updater, Der Dialog, Echtes Update unter Windows/macOS (empfohlen vor dem ersten produktiven Einsatz), Einrichtung durch Bernhard (einmalig) (+8 more)

### Community 103 - "substitute"
Cohesion: 0.19
Nodes (15): ch(), Change, code_mask(), describe(), fields_negative_literals_and_for_heads(), java_class_name_survives_substitution(), java_replaces_declarations_and_keeps_comments_and_strings(), literals_in_text_need_whole_numbers() (+7 more)

### Community 104 - "repair_with"
Cohesion: 0.21
Nodes (8): repair_falls_back_to_rootful_but_never_drops_limits(), repair_recreates_the_machine_and_probes(), repair_sim(), repair_with(), Repaired, Recreated, Rootful, SimRepair

### Community 105 - "site-screenshots.mjs"
Cohesion: 0.15
Nodes (9): capture(), { chromium }, IMG, require, ROOT, settle(), SMALLER, toWebp() (+1 more)

### Community 106 - "StepOutput"
Cohesion: 0.23
Nodes (8): Ctx<'_, E>, output_for(), shown_output(), step(), Verdict, Differs, Same, Unclear

### Community 107 - "CONTRIBUTING.md"
Cohesion: 0.27
Nodes (4): Sicherheit, Sicherheitslücke melden, Unterstützte Versionen, Was als Sicherheitslücke gilt

### Community 108 - "Einrichtung – Schritt für Schritt"
Cohesion: 0.14
Nodes (14): 1. Voraussetzungen im Repository (erledigt), 2. MFA einschalten, 3. Antrag bei der SignPath Foundation, 4. SignPath einrichten (nach der Zusage), 5. GitHub einrichten, 6. Testlauf mit Test-Signing (= QAS-Lauf), 7. Erster echter Release, Einrichtung – Schritt für Schritt (+6 more)

### Community 109 - "api_multi_solution_messages"
Cohesion: 0.24
Nodes (14): api_context_lines(), api_language_rules(), api_multi_language_rules(), api_multi_solution_messages(), api_prompts_name_class_and_signatures(), api_solution_messages(), ApiContext, compares_grades() (+6 more)

### Community 110 - "tauri.conf.json"
Cohesion: 0.14
Nodes (13): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+5 more)

### Community 111 - "download_and_install"
Cohesion: 0.17
Nodes (8): check_error_text(), download_and_install(), error_texts_are_german(), install_error_text(), InstallProgress, Download, Installing, install_update()

### Community 112 - "check-site-links.mjs"
Cohesion: 0.17
Nodes (10): CSP, UNFINISHED_MARK, decode(), errors, htmlFiles, idCache, idsOf(), OUT (+2 more)

### Community 113 - "ensure_running"
Cohesion: 0.21
Nodes (12): available_memory(), batch_thread_count(), batch_threads_are_the_physical_cores(), ensure_running(), free_port(), free_port_is_nonzero(), kv_cache_is_quantized_only_when_memory_is_short(), kv_quant_needed() (+4 more)

### Community 114 - "Warum warnt Windows bzw. macOS beim Installieren?"
Cohesion: 0.17
Nodes (12): 1. Kurz erklärt: Was ist eine Signatur?, 2. Warum ist der Code-Prüfer nicht signiert?, 3. Windows: Schritt für Schritt, 4. macOS: Schritt für Schritt, 5. Echtheit prüfen, 6. Quellen, Fehlalarm des Virenschutzes melden, Inhalt (+4 more)

### Community 115 - "MockLlm"
Cohesion: 0.27
Nodes (11): CutInputsLlm, CuttingLlm, MeteredLlm, MockLlm, qas_structure(), reading_solutions_fail_without_repair_round(), time_llm(), time_req() (+3 more)

### Community 116 - "bundle"
Cohesion: 0.17
Nodes (12): bundle, active, icon, resources, targets, windows, displayLanguageSelector, installerHooks (+4 more)

### Community 117 - "Event"
Cohesion: 0.20
Nodes (9): Event, Eof, Message, Overflow, Message, Done, Failed, Progress (+1 more)

### Community 118 - "Release mit QAS-Stufe und Abnahme"
Cohesion: 0.18
Nodes (11): Abbruch nach der Abnahme, Ablauf, Abnehmen oder ablehnen, Grenzen, Integrität der Artefakte zwischen den Jobs, KI-Modellkatalog: Pins per Pull Request, Nötige GitHub-Einstellungen (einmalig), QAS-Lauf starten (+3 more)

### Community 119 - "steps"
Cohesion: 0.40
Nodes (11): steps, steps, steps, steps, id, if, name, run (+3 more)

### Community 120 - "multi_solution_messages"
Cohesion: 0.22
Nodes (10): context_separator(), java_input_rule(), language_rules(), multi_language_rules(), multi_solution_messages(), push_layout(), push_solution_context(), python_input_rule() (+2 more)

### Community 121 - "WireError"
Cohesion: 0.42
Nodes (9): errors_cross_the_process_boundary(), Invalid, WireError, Invalid, Mismatch, OcrUnavailable, TooLarge, TooManyPages (+1 more)

### Community 122 - "updates"
Cohesion: 0.20
Nodes (9): default-days, interval, updates, cooldown, directories, directory, package-ecosystem, schedule (+1 more)

### Community 123 - "env"
Cohesion: 0.20
Nodes (10): env, FILE_ARCH, HAS_APPLE_CERT, LLAMA_PLATFORM, OUTPUT_KEY, QAS_IMAGE_TAG, REPO, TARGET (+2 more)

### Community 124 - "bundle-windows"
Cohesion: 0.20
Nodes (10): environment, needs, outputs, permissions, runs-on, bundle-windows, installer, signed (+2 more)

### Community 125 - "pr"
Cohesion: 0.20
Nodes (10): pr, on, pull_request, workflow_dispatch, description, required, type, branches (+2 more)

### Community 126 - "outputs"
Cohesion: 0.20
Nodes (10): version, catalog, pr, qas_tag, registry, sha, version, if (+2 more)

### Community 127 - ".solution_request"
Cohesion: 0.22
Nodes (9): code_prefill(), comment_marker(), common_system_prompt_is_unchanged(), fence(), files_prefill(), files_rule(), multi_file_prompts(), shared_prefix() (+1 more)

### Community 128 - "run"
Cohesion: 0.22
Nodes (7): init_resource_dir(), init(), init(), on_drag_drop(), run(), init(), init_bundle_dir()

### Community 129 - "outputs"
Cohesion: 0.22
Nodes (9): outputs, amd64_java, amd64_python, arm64_java, arm64_python, digests_java, digests_python, image_java (+1 more)

### Community 130 - "Endpoint"
Cohesion: 0.28
Nodes (6): Endpoint, fake_server(), Running, SERVER, Started, verify_identity()

### Community 131 - "TestStatus"
Cohesion: 0.22
Nodes (9): TestStatus, ApiMismatch, Error, Failed, FormatMismatch, Passed, RuntimeError, Timeout (+1 more)

### Community 132 - "Tabs.tsx"
Cohesion: 0.39
Nodes (7): panelId(), Props, StatusTone, TabBar(), TabDef, tabId(), TabPanel()

### Community 133 - "completion_body"
Cohesion: 0.36
Nodes (7): completion_body(), completion_body_n(), identity_check_needs_our_alias(), is_our_server(), random_alias(), request_bodies(), template_body()

### Community 134 - "fixed_values_block"
Cohesion: 0.32
Nodes (8): fixed_values_block(), fixed_values_need_number_and_unit(), fixed_values_of_other_sheets(), fixed_values_of_the_time_sheet(), lines_outside_format_blocks(), plain_number(), time_unit(), trim_trailing()

### Community 135 - "solution_messages"
Cohesion: 0.29
Nodes (8): input_ignored_repair_messages(), no_input_prompt_forbids_reading(), single_file_prompt_texts(), single_file_prompts_are_unchanged(), solution_messages(), solution_prompt_uses_class_from_task(), solutions_get_no_comments_rule_instead_of_comment_duty(), steps_rule_and_fixed_values_only_without_input()

### Community 136 - "resources"
Cohesion: 0.25
Nodes (7): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, resources/podman/*, $schema

### Community 137 - "MockSession"
Cohesion: 0.38
Nodes (4): Executor, Counters, MockExec, MockSession

### Community 138 - "inputs_messages"
Cohesion: 0.38
Nodes (6): inputs_messages(), inputs_prompt_contains_format_examples_constraints(), inputs_schema(), InputsContext, prompts_contain_task_and_rules(), structure_schema()

### Community 139 - "Failure"
Cohesion: 0.38
Nodes (7): Failure, Crashed, Memory, failure_message(), failure_messages_are_german(), Protocol, Timeout

### Community 140 - "resources"
Cohesion: 0.29
Nodes (6): bundle, resources, resources/images/image-digests.json, resources/images/*.tar.gz, resources/llama/*, $schema

### Community 141 - "KI-Benchmark"
Cohesion: 0.33
Nodes (5): Auswertung, Bekannte Grenzen, KI-Benchmark, Lauf, Vorbereitung (Linux)

### Community 142 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 143 - "context_grows_with_slots"
Cohesion: 0.33
Nodes (5): context_exceeded(), context_grows_with_slots(), ctx_size(), kv_quant_unsupported(), server_slots()

### Community 144 - "part_set"
Cohesion: 0.47
Nodes (6): part_set(), part_sets(), PartSet, Complete, Invalid, Missing

### Community 145 - "artifact-manifest.sh"
Cohesion: 0.60
Nodes (3): die(), manifest(), artifact-manifest.sh script

### Community 146 - "export-image-archives.sh"
Cohesion: 0.70
Nodes (4): image_ids_of(), platform_digest(), export-image-archives.sh script, sha256_of()

### Community 148 - "pin-models.sh"
Cohesion: 1.00
Nodes (3): files_at(), get(), pin-models.sh script

### Community 149 - "release-stage.sh"
Cohesion: 0.83
Nodes (3): contained(), published(), release-stage.sh script

### Community 150 - "VariationState"
Cohesion: 0.50
Nodes (4): VariationState, Failed, Ok, Skipped

### Community 154 - "locate_server"
Cohesion: 1.00
Nodes (3): locate_server(), locate_server_prefers_allowed_override(), server_binary_name()

### Community 155 - "Role"
Cohesion: 0.67
Nodes (3): Role, Assistant, User

## Knowledge Gaps
- **139 isolated node(s):** `RFC-8410`, `code-pruefer`, `ClassOnly`, `MethodDemo`, `Comma` (+134 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1296 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `images` connect `images` to `outputs`, `ai_integration.rs`, `docker_integration.rs`, `lib.rs`, `steps`, `env`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `AiError` (e.g. with `check_variations()` and `delete_model()`) actually correct?**
  _`AiError` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `RFC-8410`, `code-pruefer`, `ClassOnly` to the rest of the system?**
  _139 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `pipeline.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.02126309108219613 - nodes in this community are weakly interconnected._
- **Why does `AiError` connect `AiError` to `pipeline.rs`, `Endpoint`, `completion_body`, `.new`, `generate`, `MockSession`, `models.rs`, `ocr_fix.rs`, `eta.rs`, `lib.rs`, `locate_server`, `variation.rs`, `llama.rs`, `import_for`, `status`, `check_scenarios`, `ChatRequest`, `ai/mod.rs`, `run_check`, `start_server`, `LlamaClient`, `.calls`, `StepOutput`, `ensure_running`, `MockLlm`?**
  _High betweenness centrality (0.055) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `RunnerError` (e.g. with `.handle()` and `.fail()`) actually correct?**
  _`RunnerError` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `docker.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03431708991077557 - nodes in this community are weakly interconnected._