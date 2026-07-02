# Sandbox roadmap

## Current version

First demo target: use an existing Linux environment/container, such as droidspaces, as the sandbox boundary.

The project focuses on migration pain:

- reproducible tools from `flake.nix`
- portable data selection from `workspace.toml` / `.dataignore`
- dry-run plans before copying anything

## Threat model

Main concern: an AI agent may receive malicious instructions and then damage or exfiltrate the real user environment.

Important boundaries:

- Do not mount the real home directory wholesale.
- Do not expose `~/.ssh` by default.
- Do not expose browser profiles, password managers, or host credentials.
- Avoid host Docker socket access unless explicitly needed.
- Prefer dry-run plans before destructive actions.

## Possible later sandbox backends

These are future options, not first-version requirements:

1. Existing droidspaces container
   - Lowest effort for the current phone workflow.
   - Good enough for demo and migration logic.

2. Bubblewrap / bwrap
   - Lightweight Linux process sandbox.
   - Good for restricting filesystem views.

3. systemd-nspawn
   - Stronger container-like boundary on systemd Linux hosts.

4. Rootless Podman / Docker
   - Familiar container workflow.
   - Rootfs still architecture-specific; use flake/config to recreate it.

5. MicroVMs such as Firecracker
   - Stronger isolation.
   - More operational complexity.

## First safe rule

The agent should only see:

- the workspace repo
- an isolated sandbox home
- explicitly mounted safe data paths

Everything else should be absent by default.
