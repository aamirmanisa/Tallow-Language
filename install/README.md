# install/

`install.sh` puts the compiler on this machine.

```sh
./install.sh --prefix ~/.local          # or: curl … | sh
./install.sh                 # latest release
./install.sh --from tallow-linux-aarch64-1.7.0.tar.gz
```

## What it installs, and why two files

| file | role |
|---|---|
| `tallow` | the compiler |
| `libtallow.a` | the runtime archive every compiled program links against |

They are installed into the same directory **always**. A compiler without its
runtime archive compiles programs that fail to link, and the failure appears
only when a program calls a runtime symbol — not when it starts. The installer
refuses an archive that lacks either file, then proves the pair by compiling a
program that needs a runtime symbol and running it.

## While no release exists

The script fetches `tallow-<os>-<arch>-<version>.tar.gz` plus its `.sha256`
from the engine repository's releases. Until a release is published it names the
asset, the URL and the platform, and exits **2** without installing anything. It
never installs bytes it could not fetch and verify.

## How the download is verified

1. **Checksum.** `<asset>.sha256` must exist and match. A missing checksum stops
   the install (exit 3; `TALLOW_ALLOW_UNVERIFIED=1` overrides).
2. **Signature / provenance.** The checksum is served by the same host as the
   archive, so it proves integrity, not origin. Every release archive is also
   signed keylessly with Sigstore in `aamirmanisa/tallowsphere`'s
   `release.yml` (`<asset>.sigstore.json`) and carries a GitHub build-provenance
   attestation. `install.sh` uses whichever verifier the machine has:

   | available | check | on failure |
   |---|---|---|
   | `cosign` | `cosign verify-blob --bundle <asset>.sigstore.json`, issuer `https://token.actions.githubusercontent.com`, identity `https://github.com/aamirmanisa/tallowsphere/.github/workflows/release.yml@refs/tags/v*` | exit 4, nothing installed |
   | `gh` (logged in) | `gh attestation verify <asset> --repo aamirmanisa/tallowsphere --signer-workflow aamirmanisa/tallowsphere/.github/workflows/release.yml` | exit 4, nothing installed |
   | neither | a notice; the checksum alone decides | — |

   A verifier that is present but finds **no** signature fails closed as well,
   so deleting the bundle cannot downgrade the check. `TALLOW_VERIFY=require`
   also fails when no verifier is installed; `TALLOW_VERIFY=checksum` skips the
   signature step on purpose (needed with cosign for releases up to v1.7.3, which
   predate the bundle; `gh` verifies those through their attestation).

   For `--from <archive>`, the signature is checked when `<archive>.sigstore.json`
   sits beside it (or always with `TALLOW_VERIFY=require`).

## Building from source instead

```sh
git clone https://github.com/aamirmanisa/tallowsphere
cd tallowsphere
cargo build --profile release --bin tallow --lib
```

Both artifacts are needed: `--bin` produces the compiler, `--lib` produces
`libtallow.a`. Copy them together.

## Platforms

`linux-aarch64`, `linux-x86_64`, `macos-aarch64`, `macos-x86_64`, `windows`
(`.zip`, keep `tallow.exe` beside `tallow.lib`). Linux builds require glibc
2.39 or newer — the compiler links against symbols up to `GLIBC_2.39`.
