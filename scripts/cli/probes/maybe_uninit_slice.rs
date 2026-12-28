// since 1.93, edition 2015

use std::mem::MaybeUninit;

pub fn copy_init<'a>(buf: &'a mut [MaybeUninit<u8>], src: &[u8]) -> &'a [u8] {
    buf.write_copy_of_slice(src)
}

pub fn clone_init<'a>(buf: &'a mut [MaybeUninit<String>], src: &[String]) -> &'a mut [String] {
    buf.write_clone_of_slice(src)
}

pub unsafe fn assume_all(buf: &mut [MaybeUninit<String>]) -> usize {
    let len = unsafe { buf.assume_init_ref().len() };
    let first_len = unsafe { buf.assume_init_mut().first_mut().map_or(0, |s| s.len()) };
    unsafe { buf.assume_init_drop() };
    len + first_len
}
