#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DealStage {
    Prospect,
    Qualified,
    Won,
    Lost,
}

impl DealStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prospect => "prospect",
            Self::Qualified => "qualified",
            Self::Won => "won",
            Self::Lost => "lost",
        }
    }

    pub fn is_closed(self) -> bool {
        matches!(self, Self::Won | Self::Lost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_names_and_terminal_states_are_explicit() {
        assert_eq!(DealStage::Qualified.as_str(), "qualified");
        assert!(!DealStage::Prospect.is_closed());
        assert!(DealStage::Won.is_closed());
        assert!(DealStage::Lost.is_closed());
    }
}
