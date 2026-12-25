// since 1.82, edition 2015

#[unsafe(no_mangle)]
pub extern "C" fn aa1() {}
#[unsafe(export_name = "bb1")]
pub extern "C" fn bb() {}
#[unsafe(link_section = ".mine")]
pub static X: u8 = 1;
