include ../avrdude.mk

AVRDUDE_FLAGS = -c $(PROGRAMMER) -p $(MCU) -P $(PORT) -b $(BAUD)

C_LIB_DIR    = ../line-printer-c-lib/target
RUST_LIB_DIR = ../target/atmega1284p/release

SRC = src/main.c
OBJ = ../target/main.o
ELF = ../target/main.elf
HEX = ../target/main.hex

CFLAGS = -mmcu=$(MCU) -DF_CPU=16000000UL -Os -Isrc

all: $(HEX)

$(OBJ): $(SRC)
	avr-gcc $(CFLAGS) -c -o $@ $<

# Link order: Rust lib (references C lib symbols) before C lib so the linker
# resolves undefined Rust->C references from the C lib that follows.
$(ELF): $(OBJ)
	avr-gcc -mmcu=$(MCU) -o $@ $(OBJ) \
		-L$(RUST_LIB_DIR) -lline_printer_rs \
		-L$(C_LIB_DIR)    -lline_printer_c

$(HEX): $(ELF)
	avr-objcopy -O ihex -R .eeprom $< $@

flash: $(HEX)
	avrdude $(AVRDUDE_FLAGS) -D -U flash:w:$(HEX):i

clean:
	rm -f ../target/main.o ../target/main.elf ../target/main.hex

.PHONY: all flash clean
