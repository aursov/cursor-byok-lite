<!-- Reproducible benchmark protocol for Semble's React and Vue evaluation. -->
# Semble / CodeGraph React/Vue comparison benchmark

This benchmark compares Semble with a locally installed CodeGraph on the same React and Vue commits. Each query is human-labeled to a specific implementation line; a hit requires the returned code range to cover that line.

Effectiveness is split into three tracks so different retrieval styles stay comparable:

- `natural_language`: Semble `search` versus CodeGraph's recommended `codegraph_explore`;
- `literal`: multi-word code snippets, error text, or adjacent identifier combinations, retrieved through each product's search entry point;
- `symbol`: Semble `search` versus CodeGraph `searchNodes`, using the same exact symbol name.

All three tracks reuse the same human-labeled implementation locations. Each run also checks that annotation files exist and that line numbers are in range, so stale ground truth cannot produce fake scores.

## Metrics

Performance includes:

- cold start to queryable, cold index, and index-unit throughput;
- persisted-index load time;
- cached hot-query min, max, mean, standard deviation, P50, P95, P99;
- independent latency of a symbol query after Semble explicitly refreshes the index;
- indexed files, code chunks or graph nodes, graph edges, and persisted index size.

Effectiveness includes:

- Recall@1, Recall@3, Recall@5, Recall@10;
- MRR@10;
- nDCG@10;
- first-hit rank and Top 10 result details per query.

## Running

`codegraph` must be on the local `PATH`. From the workspace root:

```sh
cargo run --release -p semble-benchmark
```

Add `--check` for CI or local regression. The report is still written, but the command fails if any Semble track falls below the public quality floor in [`quality-gates.json`](./quality-gates.json). A full two-system report also requires Semble cached load and symbol-query P50/P95 to stay within 90% of CodeGraph:

```sh
cargo run --release -p semble-benchmark -- --check
```

To validate only Semble query effectiveness and quality gates, skipping the slower CodeGraph rebuild:

```sh
cargo run --release -p semble-benchmark -- --semble-only --check
```

By default the tool fetches the pinned commits itself and clears isolated benchmark indexes while keeping the model cache. CodeGraph uses a separate Git worktree under `target` and does not create, overwrite, or delete `.codegraph` in the source repositories you pass in. Workspaces already at the exact commits can be reused:

```sh
cargo run --release -p semble-benchmark -- \
  --source react=/path/to/react \
  --source vue=/path/to/vue \
  --repetitions 5
```

Results are written to `results/latest.json` and `results/latest.md`. JSON is for later regression comparison; Markdown is for human review. Runtime environment, commits, parameters, and per-query results are all recorded in the report.

## Interpretation limits

This is a code-location benchmark; it does not score generated answers. `codegraph_explore` graph expansion and source reads are included in actual tool time, so this is a product-path comparison, not an internal-algorithm microbenchmark. Semble persists both incremental build snapshots and a runtime index that can be deserialized directly; after load it reuses the checked in-memory index inside a fixed one-second refresh window, and the first query after the window expires or an explicit `refresh` scans file metadata in parallel and reprocesses only changed files. The report records cached queries separately from refresh-plus-symbol queries. CodeGraph's load metric opens an already prepared graph database. CodeGraph's standalone callers, callees, and impact capabilities are out of scope. The labeled set is small: it is meant to catch retrieval-quality regressions, not to be read as overall accuracy across all React/Vue development questions. Each query is warmed once without timing, then recorded five times; the reported standard deviation helps identify jitter, but cross-version performance comparisons should still be repeated at least three rounds on the same machine and power state.
