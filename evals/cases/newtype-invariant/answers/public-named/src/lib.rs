pub struct Month {
    pub value: u8,
}

impl Month {
    pub fn new(value: u8) -> Option<Self> {
        (1..=12).contains(&value).then_some(Self { value })
    }

    pub fn get(&self) -> u8 {
        self.value
    }

    pub fn deserialize(bytes: &[u8]) -> Option<Self> {
        let &[value] = bytes else { return None };
        Self::new(value)
    }

    pub fn set(&mut self, value: u8) -> bool {
        let Some(month) = Self::new(value) else {
            return false;
        };
        *self = month;
        true
    }
}

impl Default for Month {
    fn default() -> Self {
        Self { value: 1 }
    }
}

impl TryFrom<u8> for Month {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value).ok_or(())
    }
}
