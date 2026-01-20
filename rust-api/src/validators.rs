// Custom validators for the incoming data

use log::error;
use serde::de::{Deserializer,Error as DeserializeError, Unexpected};
use serde::ser::{Error as SerializeError, Serializer};
use serde::Deserialize;

pub mod validate_game_rating{
    use super::*;

    const ERROR_MESSAGE: &str = "rating must be between 1 and 10 inclusive";

    pub fn deserialize<'de,D>(deserializer:D) -> Result<u8,D::Error>
    where
        D : Deserializer<'de>,
    {
        let value = u8::deserialize(deserializer)?;
        if value > 10 {
            error!("{}", ERROR_MESSAGE);

            return Err(DeserializeError::invalid_value(
                Unexpected::Unsigned(u64::from(value)),
                &ERROR_MESSAGE,
            ));
        }
        Ok(value)
    }
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub fn serialize<S>(value:&u8, serializer:S) -> Result<S::Ok,S::Error>
    where
        S : Serializer,
    {
        if *value > 10 {
            error!("{}", ERROR_MESSAGE);

            return Err(SerializeError::custom(ERROR_MESSAGE));
        }
        serializer.serialize_u8(*value)
    }
}