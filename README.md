# Reproducible Dev Workspace Demo

目标：做一个自己使用的技术验证 demo，把 AI agent 和常用开发工具放进一个可重建、可迁移、隔离的开发空间。

## 三层模型

1. **Reproducible 环境（immutable）**
   - 用 Nix flakes 描述工具链和启动脚本。
   - 目标是：环境坏了可以直接重建，不手动修机器。

2. **Portable 数据（mutable）**
   - 用类似 `.gitignore` 的规则维护需要迁移/备份的数据清单。
   - 代码、配置模板、说明文档进 Git；缓存、构建产物、本机状态不进 Git。

3. **Sandbox 用户环境**
   - 第一版暂时用 droidspaces / 现有 Linux 容器作为隔离边界。
   - 第一版不重新实现沙盒；先解决两个 Linux 环境之间的开发环境迁移。

## 当前定位

这个项目第一版不是“新的容器系统”，而是一个迁移/重建协调工具：

- `flake.nix`：重建 immutable 工具环境。
- `workspace.toml`：描述 workspace、工具意图、npm 全局 CLI、systemd service review list、数据迁移规则。
- `.dataignore`：排除不应该迁移的数据。
- Rust CLI：提供 `init`、`check`、`plan`、`inventory` 等安全的 dry-run / 只读流程。

## Existing environment migration

如果旧环境不是用这个项目创建的，先做 inventory：

```bash
cargo run -- inventory
```

然后把有用结果整理进：

```text
workspace.toml
```

当前思路：

- npm 全局 CLI：记录 `package@version`，在新环境重新安装，不复制 `/usr/local/lib`。
- vim：迁移 `~/.vimrc`、`~/.vim`，不默认使用 nvim。
- systemd services：只列入 review，不自动 enable。
- secrets：`~/.ssh`、`~/.gnupg`、`~/.cloudflared` 不进普通迁移流程。

## 当前决策

- `README.md` 应该被 Git 跟踪：它记录项目目标和设计决策，是可迁移知识的一部分。
- `.gitignore` 不应该忽略 `README.md`。
- 真实密钥不进 Git；用 `.env.example` 表示需要哪些变量。
- mutable 数据的迁移规则先放在 `.dataignore` 和 `workspace.toml`，后续可以再做同步脚本。
- 项目目录优先通过 Git 仓库 URL 列表重建，不直接迁移整个 `~/projects`。
- `~/.ssh`、`~/.gnupg` 等敏感数据不进入普通迁移流程。

## Demo commands

如果已有 Rust/Cargo：

```bash
cargo run -- init
cargo run -- check
cargo run -- plan
cargo run -- inventory
```

如果已有 Nix flakes：

```bash
nix develop
cargo run -- check
```

## Docs

- `docs/flakes.md`：这个项目如何使用 flakes，以及跨架构边界。
- `docs/sandbox-roadmap.md`：当前 droidspaces 边界和未来 sandbox 方向。
- `docs/existing-env-migration.md`：如何迁移一个原本不是 flakes 管理的旧环境。
