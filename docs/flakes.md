# How this project uses flakes

## Mental model

For this project, `flake.nix` is the immutable environment declaration.

It answers:

- Which tools should exist in the development shell?
- Which nixpkgs revision should provide them?
- Which CPU/OS system is this environment being built for?

It should not contain mutable user data such as SSH keys, project worktrees, cache files, or local tokens.

## Basic commands

```bash
nix develop
```

Enter the dev shell described by `flake.nix`.

```bash
nix flake update
```

Update `flake.lock`, meaning tool versions may move forward.

```bash
nix develop --system aarch64-linux
```

Ask Nix for a specific Linux architecture output when supported by your Nix setup and packages.

## Cross-architecture note

A rootfs is not portable across CPU architectures. An `aarch64` rootfs is not the same artifact as an `x86_64` rootfs.

A flake is different: it is a portable recipe. The same flake can describe outputs for multiple systems, for example:

- `aarch64-linux` for ARM Linux devices/containers
- `x86_64-linux` for ordinary AMD64 Linux machines

But this only works when the requested packages exist and build for that system.

So this project's philosophy is:

- Do not migrate a whole rootfs.
- Recreate the tool environment from `flake.nix`.
- Migrate only selected mutable data.
- Re-clone projects from repository URL lists when possible.

## First demo boundary

The first version assumes you already have two Linux environments, such as:

- old droidspaces container
- new droidspaces container
- another Linux box/container

This tool helps describe and move the dev workspace between them. It is not yet a new sandbox implementation.
