---
name: start-stack
description: Start, stop, restart, or measure the local PsalmOpen release app on macOS, including its virtual audience window and WebKit helpers.
---

# PsalmOpen release stack

From the current PsalmOpen worktree, run the matching command in the shell
tool and report the actual result:

- Start: `python3 scripts/stack.py start`
- Stop: `python3 scripts/stack.py stop`
- Restart: `python3 scripts/stack.py restart`
- Measure: `python3 scripts/stack.py stats`

Use the release app, never `pnpm dev` or a persistent server. The helper owns
build reuse, duplicate detection, and graceful shutdown. The audience output
is the Virtual Audience Display; physical projectors are outside this workflow.
For statistics, report the sample duration and whether WebKit helpers were
attributed. Do not claim the RSS sum is exclusive memory or that CPU measures
battery power. Do not use a force quit if a graceful stop fails.
