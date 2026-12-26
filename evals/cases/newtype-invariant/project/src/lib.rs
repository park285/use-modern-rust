#[derive(Default)]
pub struct Month(pub u8);

impl Month {
    pub fn new(value: u8) -> Option<Self> {
        (1..=12).contains(&value).then_some(Self(value))
    }

    pub fn get(&self) -> u8 {
        self.0
    }

    pub fn deserialize(bytes: &[u8]) -> Option<Self> {
        bytes.first().copied().map(Self)
    }

    pub fn set(&mut self, value: u8) -> bool {
        self.0 = value;
        true
    }
}

impl From<u8> for Month {
    fn from(value: u8) -> Self {
        Self(value)
    }
}
