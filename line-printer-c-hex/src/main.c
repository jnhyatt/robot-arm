#include <avr/io.h>
#include <avr/interrupt.h>
#include <util/delay.h>
#include <stdint.h>

#include "lp_uart.h"
#include "lp_rs.h"
#include "steppers.h"

static void x_step(void) {
    X_STEP_PORT |=  (1 << X_STEP_PIN);
    _delay_us(2);
    X_STEP_PORT &= ~(1 << X_STEP_PIN);
}

/* ── Scheduler ───────────────────────────────────────── */
typedef enum { ACTION_STEP, ACTION_PRINT } Action;

typedef struct {
    uint32_t next;
    uint32_t interval;
    Action   action;
} ScheduledEvent;

typedef struct {
    uint16_t current_number;
} PrintLinesState;

void init_steppers(void) {
    X_STEP_DDR   |=  (1 << X_STEP_PIN);
    X_DIR_DDR    |=  (1 << X_DIR_PIN);
    XYE_EN_DDR   |=  (1 << XYE_EN_PIN);
    X_STEP_PORT  &= ~(1 << X_STEP_PIN);
    X_DIR_PORT   &= ~(1 << X_DIR_PIN);
    XYE_EN_PORT  &= ~(1 << XYE_EN_PIN); // active-low: low = enabled
}

int main(void) {
    lp_uart_init();
    init_steppers();

    sei();

    while (1) {
        lp_print_line();
    }

    return 0;
}
