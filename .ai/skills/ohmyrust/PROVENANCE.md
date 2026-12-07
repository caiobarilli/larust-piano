# Proveniência e escopo do skill `ohmyrust` (cópia do projeto)

- Origem: https://github.com/agnogad/ohmyrust (MIT), versão 0.1.0, commit clonado em 07/12/2026.
- Instalação global para o OpenCode: `~/.config/opencode/skills/ohmyrust` (bundle completo).
- Esta cópia é a consolidação aprovada pelo Maintainer (EXEC 013) e contém APENAS:
  SKILL.md, scripts/{ohmyrust.mjs, audit.mjs, doctor.mjs, clean.mjs} e as referências
  agent-pitfalls, idiomatic-and-lints, build-and-cache, fast-iteration, crate-stack,
  project-templates.
- Descartados por governança (não constam aqui):
  - `scaffold.mjs`/`init.mjs`/`gate.mjs` e `references/porting-to-rust.md`
    (init --apply conflita com `deny.toml`/`[workspace.lints]` próprios do projeto);
  - rota GUI `rune` — incompatível com `DEC-01` (egui/eframe), ver ADR 0006.
- NÃO execute scripts ausentes nesta cópia; use a instalação global
  (`~/tools/ohmyrust/skills/ohmyrust/scripts/`) quando precisar de `gate`.
