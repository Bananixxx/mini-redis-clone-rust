
pub struct Entry {
    r#type: String,
    value: String,
    ttl: u32,
    length: usize
}

impl Entry {
    pub fn new(r#type: String, value: String, ttl: u32) -> Self {
        let length = value.len();
        Self {
            r#type,
            value,
            ttl,
            length,
        }
    }

    pub fn get_type(&self) -> &str {
        &self.r#type
    }

    pub fn set_type(&mut self, r#type: String) {
        self.r#type = r#type;
    }

    pub fn get_value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: String) {
        self.length = value.len();
        self.value = value;
    }

    pub fn get_ttl(&self) -> u32 {
        self.ttl
    }

    pub fn set_ttl(&mut self, ttl: u32) {
        self.ttl = ttl;
    }

    pub fn get_length(&self) -> usize {
        self.length
    }
}