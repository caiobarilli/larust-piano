---
name: diagnosing-bugs
description: Diagnosis loop for hard bugs and performance regressions in Rust, Laravel Rust, Docker, or Terraform. Use when the user says "diagnose"/"debug this", or reports something broken/throwing/failing/slow.
---

# Diagnosing Bugs

A six-phase discipline for hard bugs. Skip phases only when explicitly justified.

Before exploring, read `.ai/regras.md`, `.ai/fila.md`, `.ai/pitfalls.md`, and relevant ADRs in `.ai/adr/`.

## Phase 1 — Build a feedback loop

Build a **tight, deterministic, red-capable** command that reproduces the exact user symptom before hypothesising:

1. **Failing Rust test** (`cargo test <filter> -- --nocapture`) at the right seam.
2. **HTTP / curl probe** against the running app (`http://localhost:8000`).
3. **CLI invocation** (`laravel <command>`, `docker compose logs`, `terraform validate`).
4. **Captured trace / minimal harness** exercising the failing code path in isolation.
5. **Differential or `git bisect run` loop** if the regression appeared between commits.
6. **HITL bash script** (`scripts/hitl-loop.template.sh`) as last resort when human interaction is required.

Completion criterion: you have run **one command** at least once and observed it go **red** on the exact symptom. If you cannot build a loop, stop, list what you tried, and ask the Maintainer for the missing artifact or environment access.

## Phase 2 — Reproduce + minimise

Confirm the failure matches the user's symptom across repeated runs, then shrink inputs, config, and steps until every remaining element is load-bearing.

## Phase 3 — Hypothesise

Generate **3–5 ranked, falsifiable hypotheses** before testing any of them:
> "If `<X>` is the cause, then `<changing Y>` will make the bug disappear / `<changing Z>` will make it worse."

## Phase 4 — Instrument

Test one variable at a time:
- Use `RUST_BACKTRACE=1`, `LOG_LEVEL=debug` (`tracing`), `docker compose logs`, or targeted probes.
- Tag every temporary debug log with a unique prefix like `[DEBUG-a4f2]` so cleanup is a single `grep`.
- For performance regressions, measure first (timings, `docker stats`, profiler/benchmarks) before changing code.

## Phase 5 — Fix + regression test

Write the regression test **before** applying the fix whenever a real seam exists:
1. Turn the minimised repro into a failing test.
2. Watch it fail.
3. Apply the minimal root-cause fix.
4. Watch it pass, then re-run the original Phase 1 loop.

## Phase 6 — Cleanup + post-mortem

Before declaring done:
- [ ] Original repro no longer reproduces.
- [ ] Regression test passes (or absence of seam is documented).
- [ ] All `[DEBUG-...]` instrumentation removed.
- [ ] Throwaway artifacts deleted.
- [ ] State the proven root cause in the commit message and record non-obvious traps in `.ai/pitfalls.md`.
