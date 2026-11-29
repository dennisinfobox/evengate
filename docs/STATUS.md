# Status

Last updated: 2026-11-29

**Phase:** Month 2 closed; `docs/spec.md` §13 is fully settled. The remaining product questions are recorded in place with their ADRs: local Ollama per role (13.1, ADR-0030), Docker (13.2, ADR-0003), a local bare remote (13.3, ADR-0004), one repository per produced project (13.4, ADR-0031), terminal `git diff` review through v1 (13.5, ADR-0032), and a private repository until Month 6 (13.7, ADR-0033). Spec is v0.24.

**Done since last handoff:**
- `evengate` runs against local Ollama, model per role via `EVENGATE_MODEL_PLANNER|EXECUTOR|REVIEWER`; the reference executor is `qwen2.5-coder:14b` and the reviewer inherits it unless overridden; no hosted provider or dollar budget is wired in.
- Produced projects get one repository each; Evengate stays separate and `tasks/*/project/` stays disposable. v0's local bare remote remains the offline stand-in; hosting replaces only the remote URL.
- Review stays terminal `git diff` through v1; no diff viewer, TUI, or web UI will be built.
- The repository stays private, unpublished, and unnamed until the Month 6 review.
- §13.2 and §13.3 now also carry their existing ADR pointers, so the section reads as settled throughout.

**In flight:** nothing.

**Next:**
1. Month 3+ comfort, first slice: add `ev new <spec.md>` so one command creates `tasks/<slug>/` from a spec and starts the task. Today the spec must already live in its task directory for `ev run`; multi-repo (ADR-0031) makes the per-project checkout the follow-on step.
2. Then the task queue (`tasks/queue.jsonl`) and template selection by project type (§11).

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
