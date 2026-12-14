---
name: emulator-research
description: Use for offline inventory, comparing data builds, or recording evidence in Realm Revival emulator workspaces. Covers emu-research manifests, game-specific extraction adapters and local-only outputs.
---

# Emulator research

Read the target repository's handoff and AGENTS.md first. Identify the game, build and exact question. Treat review as read-only unless implementation was requested.

1. Read tools/research/profile.toml. Check the client build against the project's evidence notes. Use the actual build of the input when creating a manifest. Never infer a build from a directory name.
2. Locate emu-research through EMU_RESEARCH_DIR or a sibling checkout. Use the pinned revision in tools/research/README.md. Run emu-research doctor. Java and Ghidra are optional for file inventories.
3. For an inventory, choose an immutable data directory. Write a new manifest under research/manifests, outside the input. Compare manifests only for the same game and scope. Inspect added and removed paths and old/new TSV headers. A hash change by itself does not identify a gameplay change.
4. For TERA content differences, use the game's tera-datacenter diff after checking compatible sheet selections. For Dark Blood, use the project-specific dictionary exporters on a disposable working copy and compare the resulting curated TSVs. Keep the two formats separate.
5. Link a local evidence record to the manifest's relative file, SHA-256, game and build. Choose observed, reconstructed or hypothesis. State the supporting test or source, claim and remaining uncertainty. Run emu-research verify with the manifest and evidence. A valid link is not proof of the claim.
6. Keep inputs, traces, dumps, decompilations, absolute paths and generated manifests outside Git. Only publish original code, synthetic fixtures and project-permitted summaries. Check git status and reviewed diff before publication.

For commands and field names, use emu-research/README.md and schemas/evidence.json. For gameplay claims, distinguish offline checks from observed desktop behavior.
