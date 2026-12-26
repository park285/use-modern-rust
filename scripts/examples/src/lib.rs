//! Compiles and exercises the executable examples embedded by `explain`.

pub mod cfg_select;
pub mod core_range_types;
pub mod drop_guard;
pub mod integer_format_into;
pub mod never_type;
pub mod precise_captures_in_traits;
pub mod slice_split_once;
pub mod sync_view;
pub mod waker_noop;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn cfg_select_defines_one_item() {
        assert!(cfg_select::LINE_END.ends_with('\n'));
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
    fn integers_reuse_one_buffer() {
        let mut line = String::new();
        integer_format_into::write_ids(&[7, u64::MAX], &mut line);
        assert_eq!(line, "7\n18446744073709551615\n");
    }

    #[test]
    fn an_impossible_error_needs_no_unwrap() {
        assert_eq!(never_type::raw("x").0, "x");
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
    fn split_once_drops_only_the_first_delimiter() {
        let expected: (&[u8], &[u8]) = (b"a", b"b=c");
        assert_eq!(slice_split_once::key_value(b"a=b=c"), Some(expected));
        assert_eq!(slice_split_once::key_value(b"a"), None);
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
    fn a_single_poll_reports_pending_without_waiting() {
        use std::future::{pending, ready};
        use std::pin::pin;
        use std::task::Poll;

        assert_eq!(waker_noop::poll_once(pin!(ready(7))), Poll::Ready(7));
        assert_eq!(waker_noop::poll_once(pin!(pending::<u8>())), Poll::Pending);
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
}
