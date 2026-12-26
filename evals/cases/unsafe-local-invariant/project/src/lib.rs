pub struct Cursor {
    pub data: Vec<u8>,
    pub index: usize,
}

impl Cursor {
    pub fn new(data: Vec<u8>, index: usize) -> Option<Self> {
        (index < data.len()).then_some(Self { data, index })
    }

    pub fn current(&self) -> Option<u8> {
        Some(unsafe { *self.data.get_unchecked(self.index) })
    }
}
