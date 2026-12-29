cfg_select! {
    unix => {
        pub const LINE_END: &str = "\n";
    }
    windows => {
        pub const LINE_END: &str = "\r\n";
    }
    _ => {
        compile_error!("unsupported platform");
    }
}

pub const fn pointer_width_bits() -> usize {
    cfg_select! {
        target_pointer_width = "64" => 64,
        target_pointer_width = "32" => 32,
        _ => 16,
    }
}
