#![no_std]
#![no_main]
#[macro_use]
mod console;
mod lang_items;
mod sbi;
use core::arch::global_asm;
use crate::sbi::shutdown;
global_asm!(include_str!("entry.asm"));
fn main() {
    //println!("Hello, world!");
}
macro_rules! linker_symbol_addr{    //找到符号的地址,一个宏
    ($symbol:path) =>{        //path很方便，用crate::module::symbol 也很快
        ($symbol as *const()).addr()     //以只读形式载入，addr获取指针地址方法
    };
}

#[unsafe(no_mangle)]
pub fn rust_main() -> !{
    println!("hello,world!");
    info!("this is a colored output");
    panic!("shutdown");
    loop{}
}

fn clear_bss(){
    unsafe extern "C"{
        safe fn sbss();
        safe fn ebss();
    }
    (linker_symbol_addr!(sbss)..linker_symbol_addr!(ebss)).for_each(|a| {
        unsafe { (a as *mut u8).write_volatile(0) }
    });
}

