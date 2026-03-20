#include <avr/io.h>
#include <avr/interrupt.h>
#include <stdint.h>

#include "lp_uart.h"

/* ── UART TX ring buffer ─────────────────────────────── */
#define BAUD     9600UL
#define UBRR_VAL ((F_CPU / (16UL * BAUD)) - 1)

#define TX_BUF_SIZE 64
#define TX_BUF_MASK (TX_BUF_SIZE - 1)

static volatile uint8_t tx_buf[TX_BUF_SIZE];
static volatile uint8_t tx_head = 0;
static volatile uint8_t tx_tail = 0;

static uint8_t tx_enqueue(const uint8_t byte) {
    const uint8_t next = (tx_head + 1) & TX_BUF_MASK;
    if (next == tx_tail) return 0;      /* full: discard */
    tx_buf[tx_head] = byte;
    tx_head = next;
    UCSR0B |= (1 << UDRIE0);            /* arm UDRE interrupt */
    return 1;
}

ISR(USART0_UDRE_vect) {
    if (tx_head != tx_tail) {
        UDR0 = tx_buf[tx_tail];
        tx_tail = (tx_tail + 1) & TX_BUF_MASK;
    } else {
        UCSR0B &= ~(1 << UDRIE0);       /* disarm when drained */
    }
}

void lp_uart_init(void) {
    UBRR0H = (uint8_t)(UBRR_VAL >> 8);
    UBRR0L = (uint8_t)(UBRR_VAL);
    UCSR0B = (1 << TXEN0);             /* UDRIE0 armed on demand */
    UCSR0C = (1 << UCSZ01) | (1 << UCSZ00);
}

uint8_t lp_tx_str(const char *s, uint8_t max_len) {
    if (max_len == 0) return 0;
    uint8_t count = 0;
    while (max_len-- && *s) {
        if (!tx_enqueue((uint8_t)*s++)) break;
        count++;
    }
    return count;
}

uint8_t lp_tx_u16(uint16_t n) {
    char buf[6];
    uint8_t len = 0;
    if (n == 0) return tx_enqueue('0');
    while (n > 0) { buf[len++] = '0' + (n % 10); n /= 10; }
    uint8_t count = 0;
    while (len--) count += tx_enqueue((uint8_t)buf[len]);
    return count;
}
