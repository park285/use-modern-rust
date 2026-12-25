// since 1.81, edition 2015

#[expect(dead_code, reason = "x")]
fn a() {}
#[allow(dead_code, reason = "y")]
fn b() {}
