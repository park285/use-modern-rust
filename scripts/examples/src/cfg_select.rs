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
