build:
    cargo build --release

prepare: build
    mkdir -p esp/EFI/BOOT
    mkdir -p esp/EFI/el2
    mkdir -p esp/EFI/ubuntu
    cp target/aarch64-unknown-uefi/release/el2loader.efi esp/EFI/BOOT/BOOTAA64.EFI
    cp target/aarch64-unknown-uefi/release/payload.efi esp/qebspilaa64.efi
    cp target/aarch64-unknown-uefi/release/payload.efi esp/EFI/el2/slbounce.efi
    cp target/aarch64-unknown-uefi/release/payload.efi esp/EFI/ubuntu/grubaa64.efi
    test -f vars.fd || cp /usr/share/AAVMF/AAVMF_VARS.fd vars.fd

run: prepare
    qemu-system-aarch64 \
        -machine virt,accel=kvm \
        -cpu host \
        -smp 2 \
        -m 512M \
        -drive if=pflash,format=raw,readonly=on,file=/usr/share/AAVMF/AAVMF_CODE.fd \
        -drive if=pflash,format=raw,file=vars.fd \
        -drive if=none,format=raw,file=fat:rw:esp,id=esp \
        -device virtio-blk-pci,drive=esp \
        -nographic \
        -net none
