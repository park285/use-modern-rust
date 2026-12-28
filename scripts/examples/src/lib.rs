//! Compiles and exercises the executable examples embedded by `explain`.

pub mod algebraic_float_ops;
pub mod assert_matches;
pub mod associated_type_bounds;
pub mod async_closures;
pub mod async_fn_in_trait;
pub mod cfg_select;
pub mod const_generic_inference;
pub mod core_error;
pub mod core_range_types;
pub mod diagnostic_on_unimplemented;
pub mod drop_guard;
pub mod exclusive_range_patterns;
pub mod extern_c_unwind;
pub mod file_lock;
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
pub mod optimize_attribute;
pub mod owned_lossy_utf8;
pub mod precise_captures_in_traits;
pub mod precise_impl_trait_captures;
pub mod raw_borrow_operators;
pub mod raw_pointer_layout;
pub mod slice_array_windows;
pub mod slice_as_chunks;
pub mod slice_split_once;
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
    use std::fs::OpenOptions;
    use std::path::Path;
    use std::sync::mpsc;

    #[test]
    fn algebraic_float_dot_product_accumulates_pairs() {
        let result = algebraic_float_ops::dot_product(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]);
        assert!((result - 32.0).abs() < 1e-6);
    }

    #[test]
    fn assert_matches_checks_variant_and_guard() {
        assert_matches::require_ready(&assert_matches::Event::Ready(3));
    }

    #[test]
    fn associated_type_bounds_formats_displayable_items() {
        assert_eq!(
            associated_type_bounds::format_all([1, 2, 3]),
            ["1", "2", "3"]
        );
    }

    #[test]
    fn async_closure_borrows_and_appends_twice() {
        use std::pin::pin;
        use std::task::Poll;

        let polled = waker_noop::poll_once(pin!(async_closures::append_tag(9)));
        assert_eq!(polled, Poll::Ready(vec![9, 9]));
    }

    #[test]
    fn async_fn_in_trait_advances_internal_counter() {
        use std::pin::pin;
        use std::task::Poll;

        let polled = waker_noop::poll_once(pin!(async_fn_in_trait::take_two(10)));
        assert_eq!(polled, Poll::Ready((10, 11)));
    }

    #[test]
    fn cfg_select_defines_one_item() {
        assert!(cfg_select::LINE_END.ends_with('\n'));
    }

    #[test]
    fn const_generic_inference_zeroes_header() {
        assert_eq!(const_generic_inference::zeroed_header(), [0, 0, 0, 0]);
    }

    #[test]
    fn core_error_works_as_std_error() {
        assert_eq!(core_error::non_empty("ok"), Ok("ok"));
        let error = core_error::non_empty("").expect_err("empty fails");
        let boxed: &dyn std::error::Error = &error;
        assert_eq!(boxed.to_string(), "input must not be empty");
    }

    #[test]
    fn core_range_types_are_copy_and_index_text() {
        let span = core_range_types::Span {
            bytes: (1..3).into(),
        };
        assert_eq!((span.text("abcd"), span.text("wxyz")), ("bc", "xy"));
        assert!(core_range_types::is_open_ended(2..));
        assert!(!core_range_types::is_open_ended(span.bytes));
    }

    #[test]
    fn diagnostic_on_unimplemented_trait_encodes_values() {
        use diagnostic_on_unimplemented::{Encode, Text};

        assert_eq!(Encode::<Text>::encode(&42u32), "42");
    }

    #[test]
    fn drop_guard_rolls_back_only_on_failure() {
        let mut nums = vec![1];
        assert!(drop_guard::push_all(&mut nums, &["2", "x"]).is_err());
        assert_eq!(nums, [1]);
        assert!(drop_guard::push_all(&mut nums, &["2", "3"]).is_ok());
        assert_eq!(nums, [1, 2, 3]);
    }

    #[test]
    fn exclusive_range_patterns_classify_half_open_bounds() {
        assert_eq!(exclusive_range_patterns::status_class(199), "info");
        assert_eq!(exclusive_range_patterns::status_class(200), "ok");
        assert_eq!(exclusive_range_patterns::status_class(299), "ok");
        assert_eq!(exclusive_range_patterns::status_class(300), "other");
    }

    #[test]
    fn extern_c_unwind_invokes_callback() {
        extern "C-unwind" fn double(x: i32) -> i32 {
            x * 2
        }

        assert_eq!(extern_c_unwind::run_callback(double, 21), 42);
    }

    #[test]
    fn file_lock_acquires_and_releases_without_blocking() {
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
        let observed = file_lock::with_exclusive_lock(&file, || {
            file_lock::with_exclusive_lock(&second, || ()).expect("try_lock on second handle")
        })
        .expect("lock and unlock");
        assert_eq!(observed, Some(None));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn get_disjoint_mut_updates_distinct_indices_and_rejects_overlap() {
        let mut values = [10, 20, 30];
        assert!(get_disjoint_mut::add_to_pair(&mut values, 0, 2, 5).is_ok());
        assert_eq!(values, [15, 20, 35]);
        assert!(get_disjoint_mut::add_to_pair(&mut values, 1, 1, 5).is_err());
    }

    #[test]
    fn if_let_guards_parse_and_filter_in_one_arm() {
        assert_eq!(if_let_guards::parse_positive_port(Some("8080")), Some(8080));
        assert_eq!(if_let_guards::parse_positive_port(Some("0")), None);
        assert_eq!(if_let_guards::parse_positive_port(Some("bad")), None);
        assert_eq!(if_let_guards::parse_positive_port(None), None);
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
    fn io_pipe_round_trips_bytes() {
        assert_eq!(io_pipe::round_trip(b"ping").expect("pipe io"), b"ping");
    }

    #[test]
    fn let_chains_parse_ordered_pairs() {
        assert_eq!(let_chains::parse_positive_pair("2: 5", true), Some((2, 5)));
        assert_eq!(let_chains::parse_positive_pair("5: 2", true), None);
        assert_eq!(let_chains::parse_positive_pair("5: 2", false), Some((5, 2)));
        assert_eq!(let_chains::parse_positive_pair("bad", false), None);
    }

    #[test]
    fn macro_expr_2021_keeps_underscore_arm_distinct() {
        assert_eq!(macro_expr_2021::pick(true, 9), 0);
        assert_eq!(macro_expr_2021::pick(false, 9), 9);
    }

    #[test]
    fn maybe_uninit_slice_copies_and_sums_prefix() {
        assert_eq!(maybe_uninit_slice::checksum_prefix(&[1, 2, 3, 4]), 10);
        assert_eq!(maybe_uninit_slice::checksum_prefix(&[2; 20]), 32);
    }

    #[test]
    fn nested_offset_of_matches_c_layout() {
        const { assert!(nested_offset_of::LENGTH_OFFSET >= 2) };
    }

    #[test]
    fn an_impossible_error_needs_no_unwrap() {
        assert_eq!(never_type::raw("x").0, "x");
    }

    #[test]
    fn optimize_attribute_formats_error_code() {
        assert_eq!(optimize_attribute::format_error_code(42), "E0042");
    }

    #[test]
    fn owned_lossy_utf8_replaces_invalid_bytes() {
        assert_eq!(
            owned_lossy_utf8::decode_lossy_line(vec![b'o', b'k', 0xff]),
            "ok\u{FFFD}"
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
    fn free_function_leaves_the_min_len_borrow_uncaptured() {
        let items = ["a", "abcd", "xyz"];
        let kept = {
            let min_len = 3;
            precise_impl_trait_captures::filtered(&items, &min_len)
        };
        assert_eq!(kept.collect::<Vec<_>>(), ["abcd", "xyz"]);
    }

    #[test]
    fn raw_borrow_reads_unaligned_packed_field() {
        let header = raw_borrow_operators::PackedHeader {
            version: 1,
            length: 0x1234_5678,
        };
        assert_eq!(raw_borrow_operators::read_length(&header), 0x1234_5678);
    }

    #[test]
    fn raw_pointer_layout_matches_slice_size_and_align() {
        let values = [1u32, 2, 3];
        // SAFETY: `&raw const values[..]` has valid slice metadata within `isize::MAX`.
        let layout = unsafe { raw_pointer_layout::slice_layout(&raw const values[..]) };
        assert_eq!(layout.size(), 12);
        assert_eq!(layout.align(), align_of::<u32>());
    }

    #[test]
    fn array_windows_checks_adjacent_pairs() {
        assert!(slice_array_windows::strictly_increasing(&[1, 3, 7]));
        assert!(!slice_array_windows::strictly_increasing(&[1, 3, 3]));
    }

    #[test]
    fn as_chunks_splits_fixed_chunks_and_remainder() {
        let bytes = [0, 0, 0, 2, 0, 0, 0, 5, 9, 8];
        let (total, remainder) = slice_as_chunks::sum_u32_be(&bytes);
        assert_eq!(total, 7);
        assert_eq!(remainder, &[9, 8]);
    }

    #[test]
    fn split_once_drops_only_the_first_delimiter() {
        let expected: (&[u8], &[u8]) = (b"a", b"b=c");
        assert_eq!(slice_split_once::key_value(b"a=b=c"), Some(expected));
        assert_eq!(slice_split_once::key_value(b"a"), None);
    }

    #[test]
    fn strict_integer_ops_multiplies_in_bounds() {
        assert_eq!(strict_integer_ops::grid_cells(3, 4), 12);
    }

    #[test]
    fn strict_provenance_round_trips_tag_and_dereferences() {
        let value = 99u32;
        let tagged = strict_provenance::tag_low_bit(&raw const value, true);
        let (clean, was_tagged) = strict_provenance::untag_low_bit(tagged);
        assert!(was_tagged);
        // SAFETY: `clean` retains `value`'s provenance and aligned address.
        assert_eq!(unsafe { *clean }, 99);
    }

    #[test]
    fn sync_view_makes_the_owner_sync() {
        const fn assert_sync<T: Sync>() {}
        const { assert_sync::<sync_view::Inbox>() };

        let (sender, receiver) = mpsc::channel();
        let mut inbox = sync_view::Inbox::new(receiver);
        sender.send(7).expect("receiver is alive");
        assert_eq!(inbox.receive(), Some(7));
        drop(sender);
        assert_eq!(inbox.receive(), None);
    }

    #[test]
    fn trait_upcasting_coerces_directly_to_supertrait() {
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
    }

    #[test]
    fn trim_prefix_suffix_handles_present_and_absent_affixes() {
        assert_eq!(trim_prefix_suffix::strip_optional_wrapper("(ok)"), "ok");
        assert_eq!(trim_prefix_suffix::strip_optional_wrapper("plain"), "plain");
        assert_eq!(
            trim_prefix_suffix::relative_path(Path::new("./src/lib.rs")),
            Path::new("src/lib.rs")
        );
    }

    #[test]
    fn unsafe_attributes_exports_callable_fn() {
        assert_eq!(unsafe_attributes::abi_version(), 1);
    }

    #[test]
    fn unsafe_extern_blocks_guards_c_abs_overflow() {
        assert_eq!(unsafe_extern_blocks::checked_c_abs(-5), Some(5));
        assert_eq!(unsafe_extern_blocks::checked_c_abs(i32::MIN), None);
    }

    #[test]
    fn a_single_poll_reports_pending_without_waiting() {
        use std::future::{pending, ready};
        use std::pin::pin;
        use std::task::Poll;

        assert_eq!(waker_noop::poll_once(pin!(ready(7))), Poll::Ready(7));
        assert_eq!(waker_noop::poll_once(pin!(pending::<u8>())), Poll::Pending);
    }
}
