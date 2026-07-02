# Migrating an existing non-flake environment

This is the bootstrap problem: the source environment was not created by this project yet.

The first migration flow should be:

1. Inventory the old environment.
2. Convert discovered tools/data/services into `workspace.toml`.
3. Recreate tools in the new environment.
4. Copy only selected safe data.
5. Review sensitive data and systemd services manually.

## Global npm CLIs

Do not migrate global npm packages by copying `/usr/local/lib`.

Instead, record package names and versions:

```toml
[npm.global]
packages = [
  "@openai/codex@0.142.5",
  "opencode-ai@1.17.11",
]
```

Then a later command can reinstall them with something equivalent to:

```bash
npm install -g @openai/codex@0.142.5 opencode-ai@1.17.11
```

Package installation is reproducible enough for a first demo if versions are pinned.
Runtime/auth data is separate and may live in config directories or credential stores.

## App data discovery

For each CLI, we should discover likely config/state locations, then ask the user before migrating them.

Examples:

- `~/.config/...`
- `~/.local/share/...`
- `~/.npmrc`
- tool-specific directories documented by each tool

The safe first implementation is interactive selection plus dry-run.

## systemd services

Systemd services should not be blindly migrated.

A service has at least three pieces:

1. unit file, such as `/etc/systemd/system/cloudflared.service`
2. referenced executable, such as `/usr/local/bin/cloudflared`
3. referenced config/secrets, such as tunnel credentials

Migration should inventory enabled services, then require review.

Good first target:

```toml
[services.systemd]
review = [
  "cloudflared.service",
  "hapi-hub.service",
]
```

Later, the tool can export unit files and print warnings for sensitive paths.
