# Migrating an existing non-flake environment

This is the bootstrap problem: the source environment was not created by this project yet.

First demo flow:

1. Run inventory on the old environment.
2. Convert useful findings into `workspace.toml` and `apps/*.toml`.
3. Use `flake.nix` to recreate base tools on the target environment.
4. Reinstall app-level CLIs from app profiles.
5. Review app directories before copying data.

## Generate app TOML from npm global packages

The first writable import command is:

```bash
cargo run -- import-npm-global
```

It reads:

```bash
npm -g list --depth=0 --json
```

Then it:

- creates missing `apps/*.toml` files
- appends those app files to `workspace.toml`
- skips existing app files

Review generated directories before migration because AI CLI directories may contain auth state.

## Global npm CLIs

Do not migrate global npm packages by copying `/usr/local/lib`.

Record package names and versions in app profiles:

```toml
[app]
name = "codex"

[install]
method = "npm-global"
package = "@openai/codex"
version = "0.142.5"

[dirs]
paths = ["~/.codex"]
```

The dry-run plan prints an install command like:

```bash
npm install -g --prefix "$HOME/.local/devspace/npm-global" @openai/codex@0.142.5
```

## Install command generation

On the target environment, generate install commands from app profiles:

```bash
cargo run -- install-plan
```

For `npm-global` apps, this prints commands such as:

```bash
npm install -g --prefix "$HOME/.local/devspace/npm-global" @openai/codex@0.142.5
```

`system-package` and `none` are skipped because they are handled by flakes/system setup or need no install.

## Data directories

`dirs.paths` means "review these paths", not "blindly copy these paths".

For AI-agent CLIs, auth state may live in the same directory as normal config. First demo should ask before copying or let the user migrate manually.

## systemd services

Systemd service migration is out of scope for the first demo.

Later, service profiles can describe:

- unit file
- executable
- config paths
- secret paths
- whether enabling is safe

## Rsync command generation

The first demo does not execute rsync automatically.

Generate dry-run commands from app profiles:

```bash
cargo run -- rsync-plan --ssh-port 2222 user@vps:/home/user
```

Example output:

```bash
rsync -avh --dry-run ~/.vimrc user@vps:/home/user/.vimrc
rsync -avh --dry-run ~/.vim user@vps:/home/user/.vim
```

Review every command before removing `--dry-run`.


## Compare migrated data

From the source/client environment, compare configured app data paths against the target/server environment:

```bash
cargo run -- compare --ssh-port 2222 user@vps:/home/user
```

The first version checks existence only:

- `migrated`: local and remote both exist
- `missing-remote`: local exists, remote missing
- `missing-local`: local missing, remote missing
- `remote-only`: local missing, remote exists

It does not compare hashes or file contents. Remote path checks are batched into one SSH command.
