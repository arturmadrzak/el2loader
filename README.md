# el2loader

A minimal UEFI chainloader written in Rust for booting Linux at EL2 on Qualcomm Snapdragon X platforms.

I started this project to learn Rust while solving a practical problem: replacing the EFI Shell and `startup.nsh` in my laptop's boot flow.

## Boot flow

```text
UEFI firmware
  └── el2loader.efi
        ├── qebspilaa64.efi
        ├── slbounce.efi
        └── grubaa64.efi
              └── Linux
```

The loader discovers its boot device automatically and loads the EFI images from the same filesystem. If any step fails, it stops and returns the corresponding EFI error.

## Dependencies

- [qebspil](https://github.com/arturmadrzak/qebspil) — remote processor initialization (my fork with patches not yet upstreamed to: [qebspil-upstream](https://github.com/TravMurav/qebspil))
- [slbounce](https://github.com/TravMurav/slbounce) — EL2 boot support.
- GRUB.

The loader itself is built using [uefi-rs](https://github.com/rust-osdev/uefi-rs).

## Building

Install the Rust toolchain with the AArch64 UEFI target:

```sh
rustup target add aarch64-unknown-uefi
```

Build the project:

```sh
just build
```

Alternatively, run `cargo build --release` directly.

The resulting binary is available at:

```text
target/aarch64-unknown-uefi/release/el2loader.efi
```

## Installation

The expected EFI System Partition (ESP) layout:

```text
ESP/
├── qebspilaa64.efi
├── tcblaunch.exe
├── firmware/
└── EFI/
    ├── el2/
    │   ├── el2loader.efi
    │   └── slbounce.efi
    └── ubuntu/
        └── grubaa64.efi
```

Copy `el2loader.efi` to the ESP and either run it from EFI Shell or register it as a UEFI boot entry.

The required drivers and firmware files must be provided separately.

## Testing

The chainloader can be tested in QEMU using dummy EFI payloads instead of the actual Qualcomm drivers:

```sh
just run
```

This builds the project, prepares a test ESP and starts QEMU.

The test environment assumes an AArch64 Linux host with KVM support, QEMU and AAVMF firmware.

Tested on physical hardware:

- Dell Latitude 7455 (Snapdragon X Elite).

## License

[BSD Zero Clause License (0BSD)](LICENSE).
