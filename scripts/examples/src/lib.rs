//! Compiles and exercises the executable examples embedded by `explain`.

pub mod algebraic_float_ops;
pub mod allocator_api;
pub mod assert_matches;
pub mod associated_type_bounds;
pub mod async_closures;
pub mod async_fn_in_trait;
pub mod atomic_update;
pub mod c_string_literals;
pub mod cfg_attributes_in_asm;
pub mod cfg_select;
pub mod const_generic_inference;
pub mod core_error;
pub mod core_range_types;
pub mod cstr_display;
pub mod debug_closure_helpers;
pub mod diagnostic_on_unimplemented;
pub mod drop_guard;
pub mod exclusive_range_patterns;
pub mod extern_c_unwind;
pub mod file_create_new;
pub mod file_lock;
pub mod fmt_from_fn;
pub mod fs_exists;
pub mod get_disjoint_mut;
pub mod if_let_guards;
pub mod inline_const;
pub mod integer_format_into;
pub mod io_pipe;
pub mod let_chains;
pub mod lint_expect;
pub mod macro_expr_2021;
pub mod maybe_uninit_slice;
pub mod nested_offset_of;
pub mod never_type;
pub mod new_zeroed_alloc;
pub mod optimize_attribute;
pub mod owned_lossy_utf8;
pub mod path_absolute;
pub mod pointer_try_cast_aligned;
pub mod precise_captures_in_traits;
pub mod precise_impl_trait_captures;
pub mod raw_borrow_operators;
pub mod raw_pointer_layout;
pub mod rwlock_downgrade;
pub mod slice_array_windows;
pub mod slice_as_array;
pub mod slice_as_chunks;
pub mod slice_split_once;
pub mod split_at_checked;
pub mod std_lazy_cell_lock;
pub mod std_offset_of;
pub mod std_once_cell_lock;
pub mod strict_integer_ops;
pub mod strict_provenance;
pub mod sync_view;
pub mod trait_upcasting;
pub mod trim_prefix_suffix;
pub mod unsafe_attributes;
pub mod unsafe_extern_blocks;
pub mod waker_noop;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::fs::OpenOptions;
    use std::future::Future;
    use std::panic::{self, AssertUnwindSafe};
    use std::path::Path;
    use std::pin::pin;
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, RwLock, SyncView, mpsc};

    #[test]
    fn algebraic_float_dot_product_and_distance_accumulate_pairs() {
        let dot = algebraic_float_ops::dot_product(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]);
        assert!((dot - 32.0).abs() < 1e-6);
        let dist = algebraic_float_ops::squared_distance(&[1.0, 4.0], &[4.0, 8.0]);
        assert!((dist - 25.0).abs() < 1e-6);
    }

    #[test]
    fn allocator_api_tracks_live_bytes_across_vec_lifetime() {
        let live_bytes = AtomicUsize::new(0);
        {
            let alloc = allocator_api::CountingAlloc::new(&live_bytes);
            let values = allocator_api::collect_in(&[10, 20, 30], alloc);
            assert_eq!(values.as_slice(), &[10, 20, 30]);
            assert_eq!(live_bytes.load(Ordering::Relaxed), 12);
        }
        assert_eq!(live_bytes.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn assert_matches_checks_variant_and_guard() {
        let event = assert_matches::Event::Ready(3);
        assert_matches::require_ready(&event);
        assert_matches::debug_check_open(&event);
    }

    #[test]
    fn associated_type_bounds_formats_argument_and_return_iterators() {
        assert_eq!(
            associated_type_bounds::format_all([1, 2, 3]),
            ["1", "2", "3"]
        );
        let lines: Vec<String> = associated_type_bounds::non_empty_lines("a\n\nb\n")
            .map(|line| line.to_string())
            .collect();
        assert_eq!(lines, ["a", "b"]);
    }

    #[test]
    fn async_closure_lends_mutable_captures_across_calls() {
        use std::task::Poll;

        let polled =
            waker_noop::poll_once(pin!(async_closures::collect_prefixed("tag", &["a", "b"])));
        assert_eq!(
            polled,
            Poll::Ready(vec!["tag:a".to_owned(), "tag:b".to_owned()])
        );
    }

    #[test]
    fn async_fn_in_trait_supports_internal_async_and_public_send_futures() {
        use async_fn_in_trait::{MemoryStore, Store};
        use std::task::Poll;

        fn assert_send<F: Future + Send>(_: &F) {}

        let polled = waker_noop::poll_once(pin!(async_fn_in_trait::take_two(10)));
        assert_eq!(polled, Poll::Ready((10, 11)));

        let store = MemoryStore(42);
        let future = store.load("answer");
        assert_send(&future);
        assert_eq!(waker_noop::poll_once(pin!(future)), Poll::Ready(Some(42)));
        assert_eq!(
            waker_noop::poll_once(pin!(store.load(""))),
            Poll::Ready(None)
        );
    }

    #[test]
    fn atomic_update_tracks_high_water_and_bounded_slots() {
        let high_water = AtomicUsize::new(5);
        assert_eq!(atomic_update::record_max(&high_water, 3), 5);
        assert_eq!(atomic_update::record_max(&high_water, 9), 5);
        assert_eq!(high_water.load(Ordering::Acquire), 9);

        let active = AtomicUsize::new(1);
        assert_eq!(atomic_update::try_acquire_slot(&active, 2), Ok(1));
        assert_eq!(atomic_update::try_acquire_slot(&active, 2), Err(2));
    }

    #[test]
    fn c_string_literals_produce_static_cstr_values() {
        assert_eq!(c_string_literals::DEFAULT_LOCALE.to_str(), Ok("C.UTF-8"));
        assert_eq!(c_string_literals::ESCAPED_PATTERN.to_str(), Ok(r"^\d+"));
        assert_eq!(c_string_literals::default_locale_bytes(), b"C.UTF-8\0");
    }

    #[test]
    fn cfg_attributes_in_asm_executes_spin_hint() {
        cfg_attributes_in_asm::spin_hint();
    }

    #[test]
    fn cfg_select_covers_item_and_expression_positions() {
        assert!(cfg_select::LINE_END.ends_with('\n'));
        assert_eq!(cfg_select::pointer_width_bits(), usize::BITS as usize);
    }

    #[test]
    fn const_generic_inference_handles_arrays_and_turbofish() {
        assert_eq!(const_generic_inference::zeroed_header(), [0, 0, 0, 0]);
        assert_eq!(
            const_generic_inference::header_words([1, 2, 3, 4]),
            [1, 2, 3, 4]
        );
    }

    #[test]
    fn core_error_works_as_std_error() {
        assert_eq!(core_error::non_empty("ok"), Ok("ok"));
        let error = core_error::non_empty("").expect_err("empty fails");
        let boxed: &dyn std::error::Error = &error;
        assert_eq!(boxed.to_string(), "input must not be empty");
    }

    #[test]
    fn core_range_types_are_copy_iterable_and_index_text() {
        let span = core_range_types::Span {
            bytes: (1..3).into(),
        };
        assert_eq!((span.text("abcd"), span.text("wxyz")), ("bc", "xy"));
        assert_eq!((span.index_sum(), span.index_sum()), (3, 3));
        assert!(core_range_types::is_open_ended(2..));
        assert!(!core_range_types::is_open_ended(span.bytes));
        assert_eq!(core_range_types::inclusive_count((2..=5).into()), 4);
    }

    #[test]
    fn cstr_display_formats_valid_and_invalid_utf8_lossily() {
        assert_eq!(
            cstr_display::format_diagnostic("err", c"not found"),
            "err: not found"
        );
        assert_eq!(
            cstr_display::format_diagnostic("err", c"bad\xff"),
            "err: bad\u{FFFD}"
        );
    }

    #[test]
    fn debug_closure_helpers_redact_secrets_and_format_fields() {
        let creds = debug_closure_helpers::Credentials {
            account_id: 0x2a,
            secret_token: "super-secret-value".to_owned(),
            scopes: vec!["read".to_owned(), "write".to_owned()],
        };
        let rendered = format!("{creds:?}");
        assert!(rendered.contains("account_id: 0x0000002a"), "{rendered}");
        assert!(
            rendered.contains("secret_token: <redacted:18B>"),
            "{rendered}"
        );
        assert!(rendered.contains("scopes: [read, write]"), "{rendered}");
        assert!(!rendered.contains("super-secret-value"), "{rendered}");
    }

    #[test]
    fn diagnostic_on_unimplemented_trait_encodes_values() {
        use diagnostic_on_unimplemented::{Encode, Text};

        assert_eq!(Encode::<Text>::encode(&42u32), "42");
    }

    #[test]
    fn drop_guard_rolls_back_on_failure_and_returns_value_on_dismiss() {
        let mut nums = vec![1];
        assert!(drop_guard::push_all(&mut nums, &["2", "x"]).is_err());
        assert_eq!(nums, [1]);
        assert!(drop_guard::push_all(&mut nums, &["2", "3"]).is_ok());
        assert_eq!(nums, [1, 2, 3]);

        let mut aborted = Vec::new();
        assert!(drop_guard::build_or_cleanup(&["10", "bad"], |partial| aborted = partial).is_err());
        assert_eq!(aborted, [10]);

        let built = drop_guard::build_or_cleanup(&["10", "20"], |_| panic!("unexpected abort"))
            .expect("all values valid");
        assert_eq!(built, [10, 20]);
    }

    #[test]
    fn exclusive_range_patterns_classify_half_open_bounds() {
        assert_eq!(exclusive_range_patterns::status_class(199), "info");
        assert_eq!(exclusive_range_patterns::status_class(200), "ok");
        assert_eq!(exclusive_range_patterns::status_class(299), "ok");
        assert_eq!(exclusive_range_patterns::status_class(300), "other");
    }

    #[test]
    fn extern_c_unwind_allows_unwinding_while_extern_c_catches_panics() {
        extern "C-unwind" fn double(x: i32) -> i32 {
            x * 2
        }
        extern "C-unwind" fn fail(_: i32) -> i32 {
            panic!("unwind across C-unwind")
        }

        assert_eq!(extern_c_unwind::run_callback(double, 21), 42);
        assert!(panic::catch_unwind(|| extern_c_unwind::run_callback(fail, 1)).is_err());
        assert_eq!(extern_c_unwind::safe_c_entry(double, 21), 42);
        assert_eq!(extern_c_unwind::safe_c_entry(fail, 1), -1);
    }

    #[test]
    fn file_create_new_creates_once_and_refuses_overwrite() {
        let path = std::env::temp_dir().join(format!(
            "umr-file-create-new-example-{}.tmp",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);

        assert!(file_create_new::write_if_absent(&path, b"first").expect("initial create"));
        assert!(!file_create_new::write_if_absent(&path, b"second").expect("existing check"));
        assert_eq!(std::fs::read(&path).expect("read created file"), b"first");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn file_lock_supports_exclusive_shared_and_unwind_cleanup() {
        let path =
            std::env::temp_dir().join(format!("umr-file-lock-example-{}.lock", std::process::id()));
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(true)
            .open(&path)
            .expect("open temp lock file");
        let second = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .expect("open second handle");

        let exclusive_contention = file_lock::with_exclusive_lock(&file, || {
            file_lock::with_exclusive_lock(&second, || ()).expect("try_lock on second handle")
        })
        .expect("exclusive lock and unlock");
        assert_eq!(exclusive_contention, Some(None));

        let shared_access = file_lock::with_shared_lock(&file, || {
            let shared =
                file_lock::with_shared_lock(&second, || 7).expect("shared lock on second handle");
            let exclusive = file_lock::with_exclusive_lock(&second, || ())
                .expect("exclusive lock while shared");
            (shared, exclusive)
        })
        .expect("shared lock and unlock");
        assert_eq!(shared_access, Some((Some(7), None)));

        let panicked = panic::catch_unwind(AssertUnwindSafe(|| {
            let _ = file_lock::with_exclusive_lock(&file, || -> () {
                panic!("unwind while holding lock");
            });
        }));
        assert!(panicked.is_err());

        let reacquired =
            file_lock::with_exclusive_lock(&second, || 99).expect("lock released during unwind");
        assert_eq!(reacquired, Some(99));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn fmt_from_fn_formats_slice_lazily() {
        assert_eq!(fmt_from_fn::format_csv(&[1, 2, 3]), "[1, 2, 3]");
        assert_eq!(fmt_from_fn::format_csv(&[]), "[]");
    }

    #[test]
    fn fs_exists_reports_present_and_absent_paths() {
        let missing =
            std::env::temp_dir().join(format!("umr-fs-exists-missing-{}.tmp", std::process::id()));
        let _ = std::fs::remove_file(&missing);
        assert!(!fs_exists::config_present(&missing).expect("missing"));
        assert!(fs_exists::config_present(&std::env::temp_dir()).expect("temp dir"));
    }

    #[test]
    fn get_disjoint_mut_handles_slices_and_hash_maps() {
        let mut values = [10, 20, 30];
        assert!(get_disjoint_mut::add_to_pair(&mut values, 0, 2, 5).is_ok());
        assert_eq!(values, [15, 20, 35]);
        assert!(get_disjoint_mut::add_to_pair(&mut values, 1, 1, 5).is_err());

        let mut balances = HashMap::from([("alice", 100), ("bob", 25)]);
        assert!(get_disjoint_mut::transfer(
            &mut balances,
            "alice",
            "bob",
            40
        ));
        assert_eq!(balances["alice"], 60);
        assert_eq!(balances["bob"], 65);
        assert!(!get_disjoint_mut::transfer(
            &mut balances,
            "alice",
            "alice",
            10
        ));
        assert!(!get_disjoint_mut::transfer(
            &mut balances,
            "alice",
            "bob",
            999
        ));
        assert!(!get_disjoint_mut::transfer(
            &mut balances,
            "alice",
            "carol",
            10
        ));
    }

    #[test]
    fn if_let_guards_distinguish_valid_invalid_and_unset() {
        use if_let_guards::{PortSetting, parse_port_setting};

        assert_eq!(parse_port_setting(Some("8080")), PortSetting::Valid(8080));
        assert_eq!(parse_port_setting(Some("0")), PortSetting::Invalid);
        assert_eq!(parse_port_setting(Some("bad")), PortSetting::Invalid);
        assert_eq!(parse_port_setting(None), PortSetting::Unset);
    }

    #[test]
    fn inline_const_initializes_non_copy_array() {
        let slots: [Option<String>; 3] = inline_const::empty_slots();
        assert_eq!(slots, [None, None, None]);
    }

    #[test]
    fn integers_reuse_one_buffer() {
        let mut line = String::new();
        integer_format_into::write_ids(&[7, u64::MAX], &mut line);
        assert_eq!(line, "7\n18446744073709551615\n");
    }

    #[test]
    fn io_pipe_drains_large_payloads_and_configures_merged_stdio() {
        assert_eq!(io_pipe::round_trip(b"ping").expect("pipe io"), b"ping");
        let large = vec![0x5a; 256 * 1024];
        assert_eq!(io_pipe::round_trip(&large).expect("large pipe io"), large);

        let mut command = Command::new("example");
        let reader = io_pipe::redirect_merged_output(&mut command).expect("configure merged pipe");
        drop(reader);
    }

    #[test]
    fn let_chains_cover_if_and_while_forms() {
        assert_eq!(let_chains::parse_positive_pair("2: 5", true), Some((2, 5)));
        assert_eq!(let_chains::parse_positive_pair("5: 2", true), None);
        assert_eq!(let_chains::parse_positive_pair("5: 2", false), Some((5, 2)));
        assert_eq!(let_chains::parse_positive_pair("bad", false), None);

        let mut stack = vec![1, 4, 8, 6];
        assert_eq!(let_chains::pop_while_above(&mut stack, 5), 2);
        assert_eq!(stack, [1, 4]);
    }

    #[test]
    fn lint_expect_handles_events_with_expected_lint() {
        assert_eq!(lint_expect::handle_event(41, 99), 42);
    }

    #[test]
    fn macro_expr_2021_preserves_underscore_and_const_arms_after_expr() {
        assert_eq!(macro_expr_2021::pick(true, 9), 0);
        assert_eq!(macro_expr_2021::pick(false, 0), 3);
        assert_eq!(macro_expr_2021::pick(false, 9), 9);
    }

    #[test]
    fn maybe_uninit_slice_covers_copy_and_cloned_drop_safe_paths() {
        assert_eq!(maybe_uninit_slice::checksum_prefix(&[1, 2, 3, 4]), 10);
        assert_eq!(maybe_uninit_slice::checksum_prefix(&[2; 20]), 32);

        let words = vec!["alpha".to_owned(), "beta".to_owned(), "gamma".to_owned()];
        assert_eq!(
            maybe_uninit_slice::join_cloned_prefix(&words),
            "ALPHA,BETA,GAMMA"
        );
    }

    #[test]
    fn nested_offset_of_matches_c_layout() {
        const { assert!(nested_offset_of::LENGTH_OFFSET >= 2) };
    }

    #[test]
    fn never_type_and_infallible_unwrap_irrefutably() {
        assert_eq!(never_type::raw("x").0, "x");
        assert_eq!(
            never_type::unwrap_infallible(Ok::<_, std::convert::Infallible>(7)),
            7
        );
    }

    #[test]
    fn new_zeroed_alloc_initializes_zeroed_heap_slices() {
        let bytes = new_zeroed_alloc::zeroed_buffer(8);
        assert_eq!(&*bytes, &[0u8; 8]);
        let words = new_zeroed_alloc::shared_zeroed_words(4);
        assert_eq!(&*words, &[0u32; 4]);
    }

    #[test]
    fn optimize_attribute_runs_size_and_speed_functions() {
        assert_eq!(optimize_attribute::format_error_code(42), "E0042");
        assert_ne!(optimize_attribute::mix_checksum(b"rust"), 0);
    }

    #[test]
    fn owned_lossy_utf8_replaces_invalid_bytes_and_flags_errors() {
        assert_eq!(
            owned_lossy_utf8::decode_lossy_line(vec![b'o', b'k', 0xff]),
            "ok\u{FFFD}"
        );
        assert_eq!(
            owned_lossy_utf8::decode_and_flag_invalid(b"valid".to_vec()),
            ("valid".to_owned(), false)
        );
        assert_eq!(
            owned_lossy_utf8::decode_and_flag_invalid(vec![b'a', 0xff]),
            ("a\u{FFFD}".to_owned(), true)
        );
    }

    #[test]
    fn path_absolute_resolves_non_existent_relative_path() {
        let resolved = path_absolute::resolve_display_path(Path::new("nonexistent-dir/file.toml"))
            .expect("resolve relative path");
        assert!(resolved.is_absolute(), "{resolved:?}");
        assert!(resolved.ends_with("nonexistent-dir/file.toml"));
    }

    #[test]
    fn pointer_try_cast_aligned_rejects_unaligned_and_short_slices() {
        let aligned_words = [0x1122_3344u32, 0x5566_7788u32];
        // SAFETY: `aligned_words` is initialized and valid for `8` bytes.
        let bytes = unsafe {
            std::slice::from_raw_parts(
                (&raw const aligned_words).cast::<u8>(),
                size_of_val(&aligned_words),
            )
        };
        assert_eq!(
            pointer_try_cast_aligned::read_aligned_u32(bytes),
            Some(0x1122_3344)
        );
        assert_eq!(
            pointer_try_cast_aligned::read_aligned_u32(&bytes[1..]),
            None
        );
        assert_eq!(
            pointer_try_cast_aligned::read_aligned_u32(&bytes[..3]),
            None
        );
    }

    #[test]
    fn a_trait_method_leaves_the_limit_uncaptured() {
        use precise_captures_in_traits::Names;

        let names = vec!["ab".to_owned(), "c".to_owned()];
        let lengths = {
            let limit = 1;
            names.lengths(&limit)
        };
        assert_eq!(lengths.collect::<Vec<_>>(), [2]);
    }

    #[test]
    fn free_functions_control_lifetime_and_type_captures() {
        let items = ["a", "abcd", "xyz"];
        let kept = {
            let limit = 2;
            precise_impl_trait_captures::take_prefix(&items, &limit)
        };
        assert_eq!(kept.copied().collect::<Vec<_>>(), ["a", "abcd"]);

        let owned = {
            let limit = 3;
            precise_impl_trait_captures::count_up_to(&limit)
        };
        assert_eq!(owned.collect::<Vec<_>>(), [0, 1, 2]);
    }

    #[test]
    fn raw_borrow_reads_and_writes_unaligned_packed_field() {
        let mut header = raw_borrow_operators::PackedHeader {
            version: 1,
            length: 0x1234_5678,
        };
        assert_eq!(raw_borrow_operators::read_length(&header), 0x1234_5678);
        raw_borrow_operators::write_length(&mut header, 0x9abc_def0);
        assert_eq!(raw_borrow_operators::read_length(&header), 0x9abc_def0);
    }

    #[test]
    fn raw_pointer_layout_matches_slice_size_and_align() {
        let values = [1u32, 2, 3];
        let ptr = &raw const values[..];
        // SAFETY: `ptr` has valid slice metadata within `isize::MAX`.
        let layout = unsafe { raw_pointer_layout::slice_layout(ptr) };
        assert_eq!(layout.size(), 12);
        assert_eq!(layout.align(), align_of::<u32>());
        // SAFETY: `ptr` has valid slice metadata within `isize::MAX`.
        let (size, align) = unsafe { raw_pointer_layout::slice_size_and_align(ptr) };
        assert_eq!((size, align), (12, align_of::<u32>()));
    }

    #[test]
    fn rwlock_downgrade_preserves_update_and_allows_concurrent_readers() {
        let lock = RwLock::new(1u32);
        let read = rwlock_downgrade::update_and_hold_read(&lock, |value| *value = 42)
            .expect("lock not poisoned");
        let second_read = lock
            .try_read()
            .expect("shared reader allowed after downgrade");
        assert_eq!((*read, *second_read), (42, 42));
    }

    #[test]
    fn array_windows_checks_inferred_and_explicit_window_sizes() {
        assert!(slice_array_windows::strictly_increasing(&[1, 3, 7]));
        assert!(!slice_array_windows::strictly_increasing(&[1, 3, 3]));
        assert_eq!(slice_array_windows::local_peaks(&[1, 5, 2, 8, 3]), 2);
    }

    #[test]
    fn slice_as_array_matches_exact_length_only() {
        assert_eq!(
            slice_as_array::parse_ipv4(&[127, 0, 0, 1]),
            Some([127, 0, 0, 1])
        );
        assert_eq!(slice_as_array::parse_ipv4(&[127, 0, 0]), None);
        assert_eq!(slice_as_array::parse_ipv4(&[127, 0, 0, 1, 2]), None);

        let mut buf = [0x01, 0x02, 0x03, 0x04];
        assert!(slice_as_array::mask_header(&mut buf, 0xff));
        assert_eq!(buf, [0xfe, 0xfd, 0xfc, 0xfb]);
        assert!(!slice_as_array::mask_header(&mut buf[..3], 0xff));
    }

    #[test]
    fn as_chunks_splits_forward_mutable_and_reverse_chunks() {
        let bytes = [0, 0, 0, 2, 0, 0, 0, 5, 9, 8];
        let (total, remainder) = slice_as_chunks::sum_u32_be(&bytes);
        assert_eq!(total, 7);
        assert_eq!(remainder, &[9, 8]);

        let mut mutable = [1, 2, 3, 4, 5];
        let trailing = slice_as_chunks::swap_u16_pairs(&mut mutable);
        assert_eq!(trailing, &[5]);
        assert_eq!(mutable, [2, 1, 4, 3, 5]);

        let (leading, words) = slice_as_chunks::split_trailing_words(&bytes);
        assert_eq!(leading, &[0, 0]);
        assert_eq!(words, &[[0, 2, 0, 0], [0, 5, 9, 8]]);
    }

    #[test]
    fn split_once_and_rsplit_once_split_at_first_or_last_delimiter() {
        let expected_kv: (&[u8], &[u8]) = (b"a", b"b=c");
        assert_eq!(slice_split_once::key_value(b"a=b=c"), Some(expected_kv));
        assert_eq!(slice_split_once::key_value(b"a"), None);

        let expected_ext: (&[u8], &[u8]) = (b"archive.tar", b"gz");
        assert_eq!(
            slice_split_once::stem_and_ext(b"archive.tar.gz"),
            Some(expected_ext)
        );
        assert_eq!(slice_split_once::stem_and_ext(b"README"), None);
    }

    #[test]
    fn split_at_checked_rejects_out_of_bounds_and_mid_codepoint() {
        assert_eq!(
            split_at_checked::split_header(b"hdrbody", 3),
            Some((&b"hdr"[..], &b"body"[..]))
        );
        assert_eq!(split_at_checked::split_header(b"hi", 3), None);
        assert_eq!(
            split_at_checked::split_utf8_prefix("🦀ok", 4),
            Some(("🦀", "ok"))
        );
        assert_eq!(split_at_checked::split_utf8_prefix("🦀ok", 2), None);
    }

    #[test]
    fn std_lazy_cell_and_lock_initialize_on_first_use() {
        assert_eq!(std_lazy_cell_lock::default_hosts(), ["127.0.0.1", "::1"]);
        assert_eq!(std_lazy_cell_lock::local_formatted("items", 0), "");
        assert_eq!(std_lazy_cell_lock::local_formatted("items", 3), "items:3");
    }

    #[test]
    fn std_offset_of_computes_named_and_tuple_field_offsets() {
        const { assert!(std_offset_of::LENGTH_OFFSET >= 4) };
        const { assert!(std_offset_of::SECOND_OFFSET >= 2) };
    }

    #[test]
    fn std_once_cell_and_lock_initialize_once() {
        assert_eq!(
            std_once_cell_lock::init_instance_id("node-1".to_owned()),
            Ok(())
        );
        assert_eq!(
            std_once_cell_lock::init_instance_id("node-2".to_owned()),
            Err("node-2".to_owned())
        );
        assert_eq!(std_once_cell_lock::instance_id(), Some("node-1"));

        let cached = std_once_cell_lock::CachedLen::new("🦀a".to_owned());
        assert_eq!(cached.char_count(), 2);
        assert_eq!(cached.char_count(), 2);
    }

    #[test]
    fn strict_integer_ops_computes_in_bounds() {
        assert_eq!(strict_integer_ops::grid_offset(3, 4, 2), 14);
        assert_eq!(strict_integer_ops::remaining_capacity(10, 3), 7);
    }

    #[test]
    #[should_panic(expected = "attempt to multiply with overflow")]
    fn strict_integer_ops_panics_on_overflow() {
        let _ = strict_integer_ops::grid_offset(usize::MAX, 2, 0);
    }

    #[test]
    fn strict_provenance_round_trips_tag_and_exposes_sentinel() {
        assert_eq!(strict_provenance::TOMBSTONE.addr(), align_of::<u32>());

        let value = 99u32;
        let tagged = strict_provenance::tag_low_bit(&raw const value, true);
        let (clean, was_tagged) = strict_provenance::untag_low_bit(tagged);
        assert!(was_tagged);
        // SAFETY: `clean` retains `value`'s provenance and aligned address.
        assert_eq!(unsafe { *clean }, 99);
    }

    #[test]
    fn sync_view_makes_the_owner_sync_and_exposes_mut_pin_and_inner() {
        const fn assert_sync<T: Sync>() {}
        const { assert_sync::<sync_view::Inbox>() };

        let (sender, receiver) = mpsc::channel();
        let mut inbox = sync_view::Inbox::new("events".to_owned(), receiver);
        assert_eq!(inbox.name(), "events");
        sender.send(7).expect("receiver is alive");
        assert_eq!(inbox.receive(), Some(7));
        let inner = inbox.into_receiver();
        sender.send(8).expect("receiver is still alive");
        assert_eq!(inner.recv(), Ok(8));

        let mut pinned = pin!(SyncView::new(10u32));
        *sync_view::project_pinned(pinned.as_mut()) += 5;
        assert_eq!(*pinned.as_mut().as_pin_mut(), 15);
    }

    #[test]
    fn trait_upcasting_coerces_references_and_arcs_to_supertrait() {
        struct Worker;
        impl trait_upcasting::Named for Worker {
            fn name(&self) -> &str {
                "worker"
            }
        }
        impl trait_upcasting::Service for Worker {
            fn ready(&self) -> bool {
                true
            }
        }

        let worker = Worker;
        let service: &dyn trait_upcasting::Service = &worker;
        assert!(service.ready());
        assert_eq!(trait_upcasting::as_named(service).name(), "worker");

        let shared: Arc<dyn trait_upcasting::Service + Send + Sync> = Arc::new(Worker);
        assert_eq!(trait_upcasting::as_shared_named(shared).name(), "worker");
    }

    #[test]
    fn trim_prefix_suffix_handles_str_bytes_and_paths() {
        assert_eq!(trim_prefix_suffix::strip_optional_wrapper("(ok)"), "ok");
        assert_eq!(trim_prefix_suffix::strip_optional_wrapper("plain"), "plain");
        assert_eq!(trim_prefix_suffix::strip_crlf(b"hello\r\n"), b"hello");
        assert_eq!(trim_prefix_suffix::strip_crlf(b"hello\n"), b"hello\n");
        assert_eq!(
            trim_prefix_suffix::relative_path(Path::new("./src/lib.rs")),
            Path::new("src/lib.rs")
        );
    }

    #[test]
    fn unsafe_attributes_exports_callable_fns() {
        assert_eq!(unsafe_attributes::abi_version(), 1);
        assert_eq!(unsafe_attributes::umr_example_init_flags(), 0);
    }

    #[test]
    fn unsafe_extern_blocks_distinguishes_safe_and_unsafe_foreign_fns() {
        assert_eq!(unsafe_extern_blocks::fabs(-3.5), 3.5);
        assert_eq!(unsafe_extern_blocks::checked_c_abs(-5), Some(5));
        assert_eq!(unsafe_extern_blocks::checked_c_abs(i32::MIN), None);
    }

    #[test]
    fn a_single_poll_reports_pending_without_waiting() {
        use std::future::{pending, ready};
        use std::task::Poll;

        assert_eq!(waker_noop::poll_once(pin!(ready(7))), Poll::Ready(7));
        assert_eq!(waker_noop::poll_once(pin!(pending::<u8>())), Poll::Pending);
    }
}
