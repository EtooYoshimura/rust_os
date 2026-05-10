#![no_std]
#![no_main]

use core::fmt;
use core::fmt::Write;
use core::panic::PanicInfo;
use core::ptr::{read_volatile, write_volatile};
use spin::Mutex;

const BUFFER_WIDTH: usize = 80;
const BUFFER_HEIGHT: usize = 25;
const VGA_BUFFER_ADDRESS: usize = 0xb8000;

#[repr(C)]
#[derive(Clone, Copy)]
struct ScreenChar {
    ascii_character: u8,
    color_code: u8,
}

struct Writer {
    column_position: usize,
    row_position: usize,
    color_code: u8,
}

static WRITER: Mutex<Writer> = Mutex::new(Writer {
    column_position: 0,
    row_position: 0,
    color_code: 0x0f, // white on black
});

impl Writer {
    fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.column_position >= BUFFER_WIDTH {
                    self.new_line();
                }

                self.write_screen_char(
                    self.row_position,
                    self.column_position,
                    byte,
                    self.color_code,
                );

                self.column_position += 1;
            }
        }
    }

    fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                0x20..=0x7e | b'\n' => self.write_byte(byte),
                _ => self.write_byte(0xfe),
            }
        }
    }

    fn new_line(&mut self) {
        self.column_position = 0;

        if self.row_position < BUFFER_HEIGHT - 1 {
            self.row_position += 1;
        } else {
            self.scroll_up();
            self.clear_row(BUFFER_HEIGHT - 1);
        }
    }

    fn scroll_up(&mut self) {
        for row in 1..BUFFER_HEIGHT {
            for col in 0..BUFFER_WIDTH {
                let character = self.read_screen_char(row, col);
                self.write_screen_char_struct(row - 1, col, character);
            }
        }
    }

    fn clear_row(&mut self, row: usize) {
        let blank = ScreenChar {
            ascii_character: b' ',
            color_code: self.color_code,
        };

        for col in 0..BUFFER_WIDTH {
            self.write_screen_char_struct(row, col, blank);
        }
    }

    fn read_screen_char(&self, row: usize, col: usize) -> ScreenChar {
        let index = row * BUFFER_WIDTH + col;
        let ptr = (VGA_BUFFER_ADDRESS as *const ScreenChar).wrapping_add(index);

        unsafe { read_volatile(ptr) }
    }

    fn write_screen_char(&self, row: usize, col: usize, byte: u8, color_code: u8) {
        let character = ScreenChar {
            ascii_character: byte,
            color_code,
        };

        self.write_screen_char_struct(row, col, character);
    }

    fn write_screen_char_struct(&self, row: usize, col: usize, character: ScreenChar) {
        let index = row * BUFFER_WIDTH + col;
        let ptr = (VGA_BUFFER_ADDRESS as *mut ScreenChar).wrapping_add(index);

        unsafe {
            write_volatile(ptr, character);
        }
    }
}

impl Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    WRITER.lock().write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::_print(format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n");
    };
    ($fmt:expr) => {
        $crate::print!(concat!($fmt, "\n"));
    };
    ($fmt:expr, $($arg:tt)*) => {
        $crate::print!(concat!($fmt, "\n"), $($arg)*);
    };
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("Hello from Rust kernel!");
    println!("This is printf-like output.");
    println!("Number: {}", 42);
    println!("Hex address: {:#x}", 0xb8000);

    loop {}
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("Kernel panic: {}", info);

    loop {}
}
