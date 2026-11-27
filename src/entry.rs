
pub struct Entry {
    r#type: String,
    value: String,
    ttl: u32,
    length: usize
}

pub fn get_type(entry: &Entry) -> &str {
    &entry.r#type
}

pub fn set_type(entry: &mut Entry, type_: String) {
    entry.r#type = type_;
}

pub fn get_value(entry: &Entry) -> &str {
    &entry.value
}

pub fn set_value(entry: &mut Entry, value: String) {
    entry.value = value;
}

pub fn get_ttl(entry: &Entry) -> u32 {
    entry.ttl
}

pub fn set_ttl(entry: &mut Entry, ttl: u32) {
    entry.ttl = ttl;
}

pub fn get_length(entry: &Entry) -> usize {
    entry.length
}

pub fn set_length(entry: &mut Entry, length: usize) {
    entry.length = length;
}

pub fn create_entry(type_: String, value: String, ttl: u32) -> Entry {
    let length = value.len();
    Entry { r#type: type_, value, ttl, length }
}