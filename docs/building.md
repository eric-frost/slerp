# Building Slerp

For prebuilt packages, see [Getting started](getting-started.md).  To build from source, install Rust 1.93 or later with Cargo, a C and C++ toolchain and libclang.  Run the commands from the repository root.

```sh
git clone https://github.com/eric-frost/slerp.git
cd slerp
rustc --version
```

## Linux

On Debian or Ubuntu, install the native build dependencies.  The distribution's Rust package may be older than the required version.

```sh
sudo apt install g++ libclang-dev libwayland-dev libxkbcommon-dev pkg-config
cargo build --locked --release
local/target/release/slerp --help
```

The [Cargo configuration](../.cargo/config.toml) puts build output in `local/target`.  Run `local/target/release/slerp view model.glb` with a local model to test the viewer.  The viewer and 3D thumbnails require a Vulkan driver.

### Desktop installation

For a packaged installation, run `tools/build-linux.sh --no-qt tar` and follow the [tar archive instructions](getting-started.md#linux) using the archive in `local/dist`.  To install by hand, copy the files below under `/usr/local`.  For GNOME Files, use `/usr`.

| Source | Destination under the prefix |
|---|---|
| `local/target/release/slerp` | `bin/` |
| `data/slerp.thumbnailer` | `share/thumbnailers/` |
| `data/slerp.xml` | `share/mime/packages/` |
| `data/slerp.desktop` | `share/applications/` |
| `data/slerp.svg` | `share/icons/hicolor/scalable/apps/` |

Refresh the caches using the selected prefix.  For example, for `/usr/local` run the following commands.

```sh
sudo update-mime-database /usr/local/share/mime
sudo update-desktop-database /usr/local/share/applications
```

For Dolphin, [enable thumbnails](getting-started.md#dolphin) as the desktop user.  The [Qt 6 image plugin](qt-plugin.md#building-the-plugin) has a separate build.

## Windows

The release build uses Linux and a rustup toolchain.  On Ubuntu, install MinGW and add the Windows target.

```sh
sudo apt install gcc g++-mingw-w64-x86-64-posix binutils-mingw-w64-x86-64 \
  libclang-dev zip
rustup target add x86_64-pc-windows-gnu
tools/build-windows.sh
```

The output is `local/dist/Slerp-windows-x64.zip`.  The [release workflow](../.github/workflows/release.yml) builds the installer on Windows with [Inno Setup](../packaging/windows/slerp.iss) and runs [installation tests](../tools/test-windows-installer.ps1).

## macOS

On an Apple Silicon Mac, install Apple's Command Line Tools with `xcode-select --install`.  Run `tools/macos-app.sh` to build the app, Quick Look extension, ZIP and disk image in `local/dist`.

`tools/macos-app.sh install` installs a development copy in `~/Applications`.  Use `tools/macos-app.sh uninstall` to remove that copy.

From Linux, `SLERP_MAC=user@host tools/build-macos.sh` runs the build over SSH.  Both computers need the same source tree at the same path.  See [platform integration](platforms.md).

## Cargo features

The default build includes the viewer and the `heic`, `avif` and `jxl` image decoders.  HEIC uses the system's libheif.  The optional `avif-asm` feature requires NASM on x86.

```sh
cargo build --release --no-default-features
cargo build --release --no-default-features --features viewer,avif
```

The first command omits the viewer and optional image decoders.  The second includes the viewer and AVIF.

## Tests

```sh
cargo test --workspace
```

Some tests skip missing samples.  [Download test assets](../tools/README.md) with Deno before running those tests.  For example, `deno run -A tools/fetch-test-assets.ts gltf` downloads the glTF samples into `local/assets`.  Omit the category to download the full corpus.

## Generated files

After editing the [format table](../crates/formats/src/table.rs), update the desktop integration files, the tables in [Supported formats](formats.md) and the website index.

```sh
cargo run -- formats --write
cargo run --manifest-path tools/format-list/Cargo.toml
cargo test -p slerp-formats
```

Edit format notes outside the `format-list` markers.  Update the matching [README category](../README.md#supported-formats) by hand.  To check for stale output without rewriting files, run the following commands.

```sh
cargo run -- formats --check
cargo run --manifest-path tools/format-list/Cargo.toml -- --check
```

After changing dependencies, run `deno run -A tools/third-party.ts` to update [third-party notices](../THIRD-PARTY.md).  The [development tools](../tools/README.md) cover sample images, packaging and release checks.

[Architecture](../ARCHITECTURE.md) | [README](../README.md)
