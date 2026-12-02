#[derive(Debug, PartialEq, Eq)]
pub struct ContactName(String);

impl ContactName {
    pub fn new(name: String) -> Self {
        Self(name)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn trim_in_place(&mut self) {
        self.0 = self.0.trim().to_owned();
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_can_be_read_then_edited_then_moved() {
        let mut name = ContactName::new("  Ada Nguyen  ".to_owned());
        assert_eq!(name.as_str(), "  Ada Nguyen  ");
        name.trim_in_place();
        assert_eq!(name.as_str(), "Ada Nguyen");
        assert_eq!(name.into_string(), "Ada Nguyen");
    }
}
