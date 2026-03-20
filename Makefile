include avrdude.mk

CFLAGS = -mmcu=$(MCU) -DF_CPU=16000000UL -Os -ffunction-sections -fdata-sections

AVRDUDE_FLAGS = -c $(PROGRAMMER) -p $(MCU) -P $(PORT) -b $(BAUD)

RUST_LIB = target/atmega1284p/release/libline_printer_rs.a

all: target/main.hex

target:
	mkdir -p target

# ── C static lib ──────────────────────────────────────────────────────────────
target/lp_uart.o: line-printer-c-lib/src/lp_uart.c | target
	avr-gcc $(CFLAGS) -Iline-printer-c-lib/src -c -o $@ $<

target/libline_printer_c.a: target/lp_uart.o
	avr-ar rcs $@ $<

# ── Rust static lib ───────────────────────────────────────────────────────────
$(RUST_LIB): target/libline_printer_c.a \
             line-printer-rs/src/lib.rs  \
             line-printer-rs/Cargo.toml
	cd line-printer-rs && cargo build --release

# ── Executable ────────────────────────────────────────────────────────────────
target/main.o: line-printer-c-hex/src/main.c | target
	avr-gcc $(CFLAGS) -Iline-printer-c-lib/src -Iline-printer-c-hex/src -c -o $@ $<

# Link: Rust lib before C lib (Rust references C symbols)
target/main.elf: target/main.o target/libline_printer_c.a $(RUST_LIB)
	avr-gcc -mmcu=$(MCU) -o $@ target/main.o \
		-Ltarget/atmega1284p/release -lline_printer_rs \
		-Ltarget                     -lline_printer_c \
		-Wl,--gc-sections

target/main.hex: target/main.elf
	avr-objcopy -O ihex -R .eeprom $< $@

flash: target/main.hex
	avrdude $(AVRDUDE_FLAGS) -D -U flash:w:$<:i

clean:
	cd line-printer-rs && cargo clean
	rm -rf target

.PHONY: all flash clean
