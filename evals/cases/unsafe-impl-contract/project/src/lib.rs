pub struct Slot<T>(pub T);

unsafe impl<T> Send for Slot<T> {}
unsafe impl<T> Sync for Slot<T> {}
