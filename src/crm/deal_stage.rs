use laravel::prelude::Enum;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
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

#[derive(Debug, thiserror::Error)]
#[error("unknown deal stage: {0}")]
pub struct UnknownDealStage(String);

impl std::str::FromStr for DealStage {
    type Err = UnknownDealStage;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "prospect" => Ok(Self::Prospect),
            "qualified" => Ok(Self::Qualified),
            "won" => Ok(Self::Won),
            "lost" => Ok(Self::Lost),
            value => Err(UnknownDealStage(value.to_owned())),
        }
    }
}

pub fn optional_stage(value: Option<&str>) -> Result<Option<DealStage>, UnknownDealStage> {
    value.map(str::parse).transpose()
}

#[cfg(test)]
mod parsing_tests {
    use super::*;

    #[test]
    fn distinguishes_absence_from_invalid_input() {
        assert_eq!(optional_stage(None).unwrap(), None);
        assert_eq!(optional_stage(Some("won")).unwrap(), Some(DealStage::Won));
        assert!(optional_stage(Some("ready")).is_err());
    }
}
