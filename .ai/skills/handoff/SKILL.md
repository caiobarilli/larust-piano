---
name: handoff
description: Compact the current conversation into a handoff document for another agent to pick up.
argument-hint: "What will the next session be used for?"
disable-model-invocation: true
---

Write a handoff document summarising the current conversation so a fresh agent (AGY or OpenCode) can continue the work seamlessly. Save it to the OS temporary directory (`/tmp/`), NOT inside the repository workspace.

Include a "Suggested Skills" section listing the exact skills the next agent should load.

Do not duplicate content already captured in the repository's governance files — `.ai/regras.md` (roles and rules), `.ai/teto.md` (scope), `.ai/fila.md` (deliveries and status), `.ai/adr/` (approved decisions), and `.ai/pitfalls.md` (proven traps) — nor in git commits/diffs. Reference them by path instead of copying their content.

Redact any sensitive information (API keys, tokens, passwords, or PII).

If the user passed arguments, treat them as the focus for the next session and tailor the handoff accordingly.
