# NFS Mount Manager

A minimal GTK4/libadwaita GUI for mounting and unmounting NFS shares on Linux.

## Features

- Mount and unmount NFS shares with a polished GNOME-style interface
- Privilege elevation via `pkexec` — no need to run the app as root
- Optional mount options field (e.g. `vers=4,rw`)
- Live mount status indicator (reads `/proc/mounts`)
- History of up to 10 recent mounts, persisted across sessions

## Installation

### Desktop launcher (recommended)

Builds a release binary and installs a `.desktop` entry so the app appears in your application grid:

```sh
./install.sh
```

Requires GTK 4, libadwaita, and `pkg-config` for those libraries to be present on the host.
Make sure `~/.local/bin` is in your `PATH`.

### Flatpak

Builds and installs a sandboxed Flatpak (user install):

```sh
./packaging/build-flatpak.sh
```

The script will install the required GNOME SDK and Rust extension from Flathub on the first run, then vendor Cargo dependencies and build the app. Once installed:

```sh
flatpak run io.github.nfsmount
```

### Manual build

```sh
cargo build --release
./target/release/nfs-mount
```

## System dependencies

| Dependency | Package (Debian/Ubuntu) |
|---|---|
| GTK 4 | `libgtk-4-dev` |
| libadwaita ≥ 1.6 | `libadwaita-1-dev` |
| pkg-config | `pkg-config` |
| PolicyKit | `policykit-1` |
| NFS client | `nfs-common` |

## Usage

Fill in the **Remote** field (`host:/export/path`), the **Mount point**, and optional mount **Options**, then click **Mount**. The app will prompt for your password via `pkexec` to run the privileged `mount` command.

Click **Unmount** to unmount the path currently in the Mount point field. The status indicator updates automatically as you type or after each operation.

Recent mounts are saved and can be recalled from the **Recent** drop-down.

## History

Mount history is saved to `$XDG_CONFIG_HOME/nfs-mount/history` (typically `~/.config/nfs-mount/history`).

## License

GNU General Public License v3.0 — see [LICENSE](LICENSE).
