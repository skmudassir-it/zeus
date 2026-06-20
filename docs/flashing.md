# Flashing Guide

## Supported Methods

### 1. Browser Flash (Easiest)

Flash firmware directly from your browser — no tools needed.

1. Build the firmware: `cargo build --release`
2. Go to https://espressif.github.io/esp-launchpad/
3. Connect your board via USB
4. Select the `.bin` file from `target/xtensa-esp32s3-none-elf/release/`
5. Click Flash

### 2. espflash (Recommended)

```bash
# Install
cargo install espflash

# Flash + monitor
espflash flash --monitor target/xtensa-esp32s3-none-elf/release/zeus

# Custom baud rate
espflash flash --baud 115200 --monitor target/xtensa-esp32s3-none-elf/release/zeus
```

### 3. cargo run

```bash
cargo run --release
```

### 4. esptool.py (Manual)

```bash
pip install esptool

esptool.py --chip esp32s3 --port /dev/ttyUSB0 --baud 921600 \
  write_flash 0x10000 target/xtensa-esp32s3-none-elf/release/zeus.bin
```

## Board-Specific Instructions

### M5Stack CoreS3

1. Connect USB-C to the bottom port (labeled "USB")
2. No need to hold any buttons — CoreS3 has USB-to-UART built in
3. Flash: `cargo run --release --features board-m5stack-core-s3`

### ESP32-S3-BOX

1. Connect USB-C
2. If flash fails: hold BOOT (top button), press RESET, release BOOT
3. Flash: `cargo run --release --features board-esp32-s3-box`

### ESP32-S3-DevKitC

1. Connect USB to UART port
2. Hold BOOT, press EN, release BOOT
3. Flash: `cargo run --release`

## Partition Table

Create `partitions.csv` for custom flash layout:

```csv
# Name,   Type, SubType, Offset,  Size,    Flags
nvs,      data, nvs,     0x9000,  0x6000,
phy_init, data, phy,     0xf000,  0x1000,
factory,  app,  factory, 0x10000, 0x400000,
storage,  data, littlefs,        0xB00000,
```

## Troubleshooting

### "Failed to connect to ESP32"

- Check USB cable (must support data, not just power)
- Try different USB port
- On Linux: `sudo chmod 666 /dev/ttyUSB0`
- Hold BOOT button while connecting

### "Flash size mismatch"

Add to `.cargo/config.toml`:
```toml
[env]
ESPFLASH_FLASH_SIZE = "16MB"
```

### "Board not in download mode"

Manual download mode:
1. Hold BOOT button
2. Press and release RESET
3. Release BOOT
4. Flash within 5 seconds
