---
name: recon-plan
description: Discipline for research (RECON) and planning (PLAN) rounds. Use whenever gathering evidence, auditing repositories/tools, or proposing an implementation plan before coding.
---

# RECON + PLAN Discipline

1. **Read-only by default:** during RECON/PLAN, do not modify application code, pipelines, `.ai/`, or external reference repositories unless explicitly authorized.
2. **Label every claim by provenance:**
   - `[OBS]` — directly observed in local files, commands, or logs.
   - `[OFICIAL]` — verified in official documentation, releases, or upstream source code.
   - `[PROPOSTA]` — new engineering proposal awaiting Maintainer approval.
3. **Never invent:** if a command fails, a package lacks an audit report, or a version cannot be verified, report the gap explicitly (Truth FIRST).
4. **Separate decisions from proposals:** never treat proposed plans or Grill outputs as approved ADRs. End every PLAN with an explicit list of Maintainer decisions required before execution.
5. **Preserve simplicity:** prefer deterministic tools, official vendor sources, and minimal context overhead over speculative abstractions or unverified third-party bundles.
