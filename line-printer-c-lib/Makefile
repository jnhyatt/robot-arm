include ../avrdude.mk

SRC = src/lp_uart.c
OBJ = target/lp_uart.o
LIB = target/libline_printer_c.a

CFLAGS = -mmcu=$(MCU) -DF_CPU=16000000UL -Os -Isrc

all: $(LIB)

target:
	mkdir -p target

$(OBJ): $(SRC) | target
	avr-gcc $(CFLAGS) -c -o $@ $<

$(LIB): $(OBJ)
	avr-ar rcs $@ $<

clean:
	rm -rf target

.PHONY: all clean
