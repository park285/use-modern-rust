// since 1.93, edition 2015

use std::arch::asm;
pub fn f() {
    unsafe {
        asm!(
            "nop",
            #[cfg(windows)]
            "nop",
            #[cfg(unix)]
            options(nomem)
        );
    }
}
std::arch::global_asm!(
    "nop",
    #[cfg(windows)]
    "nop"
);
#[unsafe(naked)]
pub extern "C" fn naked() {
    std::arch::naked_asm!(
        "ret",
        #[cfg(windows)]
        "nop"
    )
}
