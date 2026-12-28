// since 1.84, edition 2015

use std::ptr;

pub fn provenance(p: *const u32, m: *mut u32) -> (*const u32, *mut u32) {
    let a = p.addr();
    let p2 = p.with_addr(a).map_addr(|addr| addr & !1);
    let m2 = m.with_addr(m.addr()).map_addr(|addr| addr & !1);
    let _ = ptr::without_provenance::<u32>(0x10);
    let _ = ptr::without_provenance_mut::<u32>(0x10);
    let exposed = p2.expose_provenance();
    let exposed_mut = m2.expose_provenance();
    (
        ptr::with_exposed_provenance(exposed),
        ptr::with_exposed_provenance_mut(exposed_mut),
    )
}
