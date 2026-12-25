build:
    cargo build --release

prepare: build
    mkdir -p esp/EFI/BOOT
    cp target/aarch64-unknown-uefi/release/el2loader.efi esp/EFI/BOOT/BOOTAA64.EFI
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
