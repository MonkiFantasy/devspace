# Devspace Migration Demo

这是一个验证项目，不是真正产品。目标是快速验证：一个已有 Linux 开发环境能否被描述、重建，并把必要数据迁移到另一台 Linux/VPS。

## First demo scope

第一版只做路线 A：

- `flake.nix` 提供基础运行环境和工具，例如 Rust、git、vim、node/npm。
- `apps/*.toml` 描述应用级 CLI，例如 Codex 怎么安装、哪些目录需要 review。
- `devspace plan` 只打印 dry-run 计划，不执行安装、不复制文件、不启用服务。

暂时不做：

- 新 sandbox 实现
- 完整 secrets 迁移
- 自动 systemd service enable
- npm 包 Nix 化
- 全量 home/rootfs 迁移

## Config shape

主配置尽量简单：

```toml
name = "ai-agent-devspace"

apps = [
  "apps/devspace.toml",
  "apps/vim.toml",
  "apps/codex.toml",
]
```

应用配置也保持最小：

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

## Route A model

```text
flake.nix
  base tools:
  - rust/cargo
  - git
  - vim
  - node/npm

apps/*.toml
  app-level tools:
  - @openai/codex@0.142.5
  - later: opencode, hapi, claude-code, gemini-cli

app dirs
  migration review targets:
  - ~/.codex
  - ~/.vimrc
  - ~/.vim
```

For npm CLIs, the plan uses a user-owned prefix instead of `/usr/local`:

```bash
npm install -g --prefix "$HOME/.local/devspace/npm-global" @openai/codex@0.142.5
export PATH="$HOME/.local/devspace/npm-global/bin:$PATH"
```


## Import from existing environment

Generate app TOML files from current global npm packages:

```bash
cargo run -- import-npm-global
```

This creates missing `apps/*.toml` files and appends them to `workspace.toml`.
It does not overwrite existing app profiles.
Review generated `[dirs].paths` before using `rsync-plan`.

## Bootstrap sync

This demo can sync itself to the target container with `apps/devspace.toml`:

```bash
cargo run -- rsync-plan --ssh-port 2222 user@vps:/home/user
```

The generated command copies this project to:

```text
/home/user/dev-workspace/
```

and excludes Rust build output:

```text
target/
```

## Demo commands

```bash
cargo run -- check
cargo run -- plan
cargo run -- install-plan
cargo run -- service-plan --connection vps
cargo run -- inventory
cargo run -- import-npm-global
cargo run -- rsync-plan --ssh-port 2222 user@vps:/home/user
cargo run -- compare --ssh-port 2222 user@vps:/home/user
```

With Nix:

```bash
nix develop
cargo run -- plan
```

## Systemd service plan

Generate dry-run/review commands for app systemd units:

```bash
cargo run -- service-plan --connection vps
```

The command copies unit files to their absolute target paths, such as:

```text
/etc/systemd/system/hapi-hub.service
/etc/systemd/system/cloudflared.service
```

Review unit files before applying them. They may contain secrets in `Environment=` lines.

## Connection profiles

Private connection profiles can be stored locally under `connections/`:

```toml
user = "root"
host = "example.com"
port = 2222
base = "/root"
```

Real `connections/*.toml` files are ignored by Git. Only `connections/example.toml` is tracked.

Use them with:

```bash
cargo run -- rsync-plan --connection vps
cargo run -- compare --connection vps
```

## Compare migration status

From the source/client container, compare local app data paths with the target/server container:

```bash
cargo run -- compare --ssh-port 2222 user@vps:/home/user
```

Statuses:

- `migrated`: local path exists and remote path exists.
- `missing-remote`: local path exists but remote path does not.
- `missing-local`: neither side has the path, usually a wrong/unused candidate.
- `remote-only`: remote has the path but local does not.

This only checks path existence. It does not prove contents are identical. It batches remote checks through one SSH command, so password auth should normally prompt once.

## VPS test idea

1. Push this repo.
2. Clone it on the VPS.
3. Install Nix on the VPS if needed.
4. Run `nix develop`.
5. Run `cargo run -- plan`.
6. Run `cargo run -- install-plan` and manually try the printed npm install command.
7. Generate rsync dry-run commands with `cargo run -- rsync-plan --ssh-port 2222 user@vps:/home/user`.
8. Review commands before removing `--dry-run`.

## Docs

- `docs/flakes.md`: how this project uses flakes and cross-architecture limits.
- `docs/app-profiles.md`: minimal app config format.
- `docs/existing-env-migration.md`: importing an existing non-flake environment.
- `docs/sandbox-roadmap.md`: current droidspaces boundary and future sandbox options.
