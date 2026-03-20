#pragma once

#include <stdint.h>

void    lp_uart_init(void);
uint8_t lp_tx_str(const char *s, uint8_t max_len);
uint8_t lp_tx_u16(uint16_t n);
