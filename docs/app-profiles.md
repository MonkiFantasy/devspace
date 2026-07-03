# App profiles

This is a demo project, so app profiles should stay small.

`workspace.toml` only names the workspace and references app files:

```toml
name = "ai-agent-devspace"

apps = [
  "apps/devspace.toml",
  "apps/vim.toml",
  "apps/codex.toml",
]
```

Each app profile has three required parts:

```toml
[app]
name = "codex"

[install]
method = "npm-global"
package = "@openai/codex"
version = "0.142.5"

[dirs]
paths = [
  "~/.codex",
]
```

## Required fields

- `[app].name`: app/tool name.
- `[install].method`: install strategy, currently `npm-global` or `system-package`.
- `[install].package`: package name for that method.
- `[install].version`: optional version; useful for npm packages.
- `[dirs].paths`: directories/files to review before migration.

## Demo rule

The profile only says what to review. It does not mean every directory is safe to copy.


## Optional directory fields

For bootstrap/project sync, an app can override the target path and exclude build outputs:

```toml
[dirs]
paths = ["/root/playground/dev-workspace/"]
target = "dev-workspace/"
exclude = ["target/"]
```


## Install method: binary-url

Use `binary-url` for tools installed by downloading a standalone binary.

For architecture-specific binaries, prefer `[install.urls]`:

```toml
[install]
method = "binary-url"
package = "cloudflared"
target = "/usr/local/bin/cloudflared"

[install.urls]
x86_64 = "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64"
aarch64 = "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-arm64"
```

`install-plan` detects the architecture of the machine where it runs with `uname -m`, then picks the matching URL. Run `install-plan` on the target/server environment when generating install commands for that environment.

A single `url = "..."` still works as a fallback for tools that do not need per-architecture URLs.
