// since 1.95, edition 2015

cfg_select! {
    unix => { pub fn f() -> u8 { 1 } }
    _ => { pub fn f() -> u8 { 2 } }
}
pub fn g() -> u8 {
    cfg_select! {unix=>{1} _=>{2}}
}
