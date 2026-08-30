# eos-liborbital

Read-only vendored mirror of [`liborbital`](https://gitlab.redox-os.org/redox-os/liborbital.git) for **E-OS**.

## What this repository is

A **type-B mirror**. It carries upstream Redox code and **no E-OS code of its own**. That distinction
is enforced, not merely stated: `scripts/eos-mirror-drift.sh` in the orchestrator measures which files
differ from upstream, and anything outside the wrapper set — `README*`, `LICENSE*`, `COPYING*`,
`.gitlab-ci.yml`, `.github/*`, `.gitignore` — reclassifies this repository as a type-C fork and fails
the check.

The reason is not bookkeeping. Code living in a repository described as a mirror is code nobody
audits or tests, because everyone assumes it came from upstream.

## How E-OS uses it

| | |
|---|---|
| Upstream | [`liborbital`](https://gitlab.redox-os.org/redox-os/liborbital.git) |
| Branch built by E-OS | `master` |
| Pinned revision | `76ba2e79ac16fbd7a37ef622108e6c60f10cebe2` |
| Recipe | [`recipes/libs/liborbital`](https://gitlab.com/e-os/e-os/-/blob/main/recipes/libs/liborbital/recipe.toml) |

The pinned revision above is **generated from the orchestrator's `repos.toml`**, which is the single
source of truth. It is regenerated rather than typed, because the previous hand-written READMEs across
these mirrors had drifted: on 2026-08-30 an audit found **fifteen of them stating a revision that no
longer matched the pin**, some by a single commit, all of them publicly wrong.

Verify the pin yourself, from the orchestrator:

```bash
bash scripts/eos-repos.sh pins --strict
```

## Do not edit this repository by hand

Synchronise with upstream through `scripts/sync-forks.sh` in the orchestrator. A manual change here is
divergence that must be re-applied at **every** subsequent sync — and nobody notices until it hurts.

If you need to change the code, the change belongs **upstream**:
<https://gitlab.redox-os.org/redox-os>.

## Reporting problems

| What | Where |
|---|---|
| A defect in this code | [upstream Redox](https://gitlab.redox-os.org/redox-os/liborbital.git) |
| A defect that only appears because of how **E-OS configures or builds** it | [E-OS](https://gitlab.com/e-os/e-os/-/blob/main/SECURITY.md) |
| A security issue, either way | **privately** — never a public issue. See [SECURITY](https://gitlab.com/e-os/e-os/-/blob/main/SECURITY.md) |

If you are unsure which applies, report it to E-OS. Sorting it out is our job, not yours.

## License

MIT, inherited from upstream with its original copyright notice preserved — that preservation
is an MIT obligation, which is why the text here is not normalised to match sibling repositories.

## Related

[`e-os/e-os`](https://gitlab.com/e-os/e-os) (orchestrator) ·
[CLAUDE.md §11–12](https://gitlab.com/e-os/e-os/-/blob/main/CLAUDE.md) (repository types and the rules for each)
