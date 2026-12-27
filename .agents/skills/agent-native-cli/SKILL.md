---
name: agent-native-cli
description: Design CLI commands, stable --json output contracts, deterministic exit codes, read-only-first local MCP adapters, and lean progressive-disclosure SKILL.md files. Use when adding CLI subcommands, JSON schemas, MCP servers, or agent skills for Tallow ecosystem tools.
---

# Agent-Native CLI

Make every CLI equally effortless for humans in a terminal and automated agents operating over structured output—without expanding the attack surface or bloating context windows.

## When to Trigger

- Adding or changing CLI subcommands, flags, stdout/stderr formatting, or exit codes.
- Wrapping a CLI in a local MCP server.
- Authoring or reviewing a `SKILL.md` file intended for AI coding agents.

## CLI Output & Error Contract

1. **Deterministic `--json` mode**: Every read, query, status, and doctor command supports `--json` returning a stable, versioned schema (`schema_version`, sorted keys where helpful, explicit nulls—no ANSI escapes or spinner bytes on stdout).
2. **Separate streams**: Structured data goes to `stdout`; progress bars, warnings, and diagnostics go to `stderr`.
3. **Meaningful exit codes**: Document distinct nonzero codes (e.g., usage/flag error vs. missing file vs. verification/integrity failure vs. policy refusal).
4. **Non-interactive safety**: Never block waiting for stdin prompts when `--json` or `--non-interactive` is set; fail loudly with an actionable error instead.
5. **Capability discovery**: Expose compiled features honestly (e.g., `doctor --capabilities --json` listing whether native codegen, `decimal`, `fs.cdc_offsets`, or `zk`/`fhe` are present).

## Read-Only-First Local MCP Wrapper

- Wrap the existing CLI binary rather than duplicating business logic in a second codebase.
- Expose **read-only** query/report/verify tools by default.
- Require explicit opt-in flags + human confirmation for any mutating, deleting, or egress tool (aligns with `doc-sanitize-and-anti-injection`).
- Never bind MCP transports to public interfaces; default to stdio.

## Progressive-Disclosure `SKILL.md` Standard

- Keep YAML frontmatter minimal (`name`, `description` with clear triggers; ~30–50 tokens).
- Target body length strictly **under 1,000 words (~1,500 tokens)** so loading a skill stays cheap.
- Lead with concrete rules, checklists, and anti-patterns—zero filler, zero emoji-per-bullet fluff.
- Scan third-party or newly authored skills with static analyzers (e.g., `SkillSpector`) before distributing.

## Checklist

1. [ ] Every read/query command produces valid, ANSI-free JSON under `--json`.
2. [ ] Diagnostics/logs write strictly to `stderr`.
3. [ ] Non-interactive mode never hangs on prompts.
4. [ ] Exit codes are documented and tested for failure paths.
5. [ ] MCP adapter is stdio-only, read-only by default, and delegates to the CLI.
6. [ ] Bundled `SKILL.md` has valid YAML frontmatter and stays under 1,000 words.
