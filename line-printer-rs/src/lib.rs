#![no_std]

use arrayvec::ArrayVec;
use core::panic::PanicInfo;

static mut PRINT_LINES_STATE: PrintLinesState = PrintLinesState {
    current_number: 0,
    buffer: ArrayVec::new_const(),
};

unsafe extern "C" {
    pub fn lp_tx_str(s: *const u8, max_len: u8) -> u8;
    pub fn lp_tx_u16(n: u16) -> u8;
}

#[repr(C)]
pub struct PrintLinesState {
    pub current_number: u16,
    pub buffer: ArrayVec<u8, 32>,
}

#[no_mangle]
pub extern "C" fn lp_print_line() {
    // SAFETY: Never called from an interrupt and only accessed from this function, so no concurrent access.
    let state = unsafe { &mut *&raw mut PRINT_LINES_STATE };
    let bytes_written = unsafe { lp_tx_str(state.buffer.as_ptr(), state.buffer.len() as u8) };
    state.buffer.drain(..bytes_written as usize);
    loop {
        let mut num_buf = ArrayVec::<_, 5>::new_const();
        let mut n = state.current_number;
        if n == 0 {
            num_buf.push(b'0');
        } else {
            while n > 0 {
                num_buf.push(b'0' + (n % 10) as u8);
                n /= 10;
            }
        }
        if state.buffer.len() + num_buf.len() + 2 > state.buffer.capacity() {
            break;
        }
        state.buffer.extend(num_buf.into_iter().rev());
        state.buffer.extend([b'\r', b'\n']);
        state.current_number += 1;
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
