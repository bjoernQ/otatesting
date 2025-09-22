set TITLE=Firmware
cargo build --release
REM espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/firmware
espflash flash ./target/riscv32imac-unknown-none-elf/release/otatesting --partition-table partitions.csv

set TITLE=Test
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/test

set TITLE=OTA0
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota0

set TITLE=OTA1
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota1

set TITLE=OTA2
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota2

set TITLE=OTA3
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota3

set TITLE=OTA4
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota4

set TITLE=OTA5
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota5

set TITLE=OTA6
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota6

set TITLE=OTA7
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota7

set TITLE=OTA8
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota8

set TITLE=OTA9
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota9

set TITLE=OTA10
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota10

set TITLE=OTA11
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota11

set TITLE=OTA12
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota12

set TITLE=OTA13
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota13

set TITLE=OTA14
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota15

set TITLE=OTA15
cargo build --release
espflash save-image --chip=esp32c6 ./target/riscv32imac-unknown-none-elf/release/otatesting ./target/ota15

REM espflash write-bin 0x10000 target/firmware
espflash write-bin 0x50000 target/ota0
espflash write-bin 0x90000 target/ota1
espflash write-bin 0xd0000 target/ota2
espflash write-bin 0x110000 target/ota3
espflash write-bin 0x150000 target/ota4
espflash write-bin 0x190000 target/ota5
espflash write-bin 0x1d0000 target/ota6
espflash write-bin 0x210000 target/ota7
espflash write-bin 0x250000 target/ota8
espflash write-bin 0x290000 target/ota9
espflash write-bin 0x2d0000 target/ota10
espflash write-bin 0x310000 target/ota11
espflash write-bin 0x350000 target/ota12
espflash write-bin 0x390000 target/ota13
espflash write-bin 0x3d0000 target/ota14
espflash write-bin 0x410000 target/ota15
espflash write-bin 0x450000 target/test

espflash erase-parts otadata --partition-table=partitions.csv

espflash monitor --baud=115200
