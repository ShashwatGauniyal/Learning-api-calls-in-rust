use chrono::{NaiveDate,NaiveDateTime};
use serde::{Deserialize,Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::validators;

#[derive(Serialize,Deserialize,Debug,Clone,PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Game{
    pub id: u64,
    pub title: String,
    #[serde(with = "validators::validate_game_rating")]
    pub rating: u8,
    pub genre: Genre,
    pub description: Option<String>,
    pub release_date: NaiveDateTime,
}

#[derive(Serialize,Deserialize,Debug,Clone,PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Genre{
    RolePlaying,
    Shooter,
    Strategy,
}

#[derive(Deserialize,Debug,PartialEq)]
pub struct ListOptions{
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

// For presentation purposes keep mocked data in in-memory structure
// In real life scenario connection with regular database would be established

pub type Db = Arc<Mutex<Vec<Game>>>;

pub fn example_db() -> Db{
    Arc::new(Mutex::new(
        vec![
            Game {
                id: 1,
                title: String::from("The Witcher 3: Wild Hunt"),
                rating: 9, 
                genre: Genre::RolePlaying,
                description: Some(String::from("An open-world RPG set in a fantasy universe full of monsters and magic.")),
                release_date: NaiveDate::from_ymd_opt(2015,5,19).unwrap().and_hms_opt(0,0,0).unwrap(),
            },
            Game {
                id: 2,
                title: String::from("DOOM Eternal"),
                rating: 8,
                genre: Genre::Shooter,
                description: Some(String::from("A fast-paced first-person shooter where players battle demons from Hell.")),
                release_date: NaiveDate::from_ymd_opt(2020,3,20).unwrap().and_hms_opt(0,0,0).unwrap(),
            },
            Game {
                id: 3,
                title: String::from("Civilization VI"),
                rating: 9,
                genre: Genre::Strategy,
                description: Some(String::from("A turn-based strategy game where players build and expand their own civilization.")),
                release_date: NaiveDate::from_ymd_opt(2016,10,21).unwrap().and_hms_opt(0,0,0).unwrap(),
            },
        ]
    ))
}

#[cfg(test)]
mod tests{
    use super::*;

    use serde_json::error::Error;
    use serde_test::{assert_tokens,Token};

    #[test]
    fn game_serialize_correctly(){
        let game = Game{
            id: 1,
            title: String::from("Test Game"),
            rating: 8,
            genre: Genre::Shooter,
            description: None,
            release_date: NaiveDate::from_ymd_opt(2023,1,1).unwrap().and_hms_opt(0,0,0).unwrap(),
        };

        assert_tokens(
            &game,
            &[
                Token::Struct { name: "Game", len: 6 },
                Token::String("id"),
                Token::U64(1),
                Token::String("title"),
                Token::String("Test Game"),
                Token::String("rating"),
                Token::U8(8),
                Token::String("genre"),
                Token::UnitVariant { name: "Genre", variant: "SHOOTER" },
                Token::String("description"),
                Token::None,
                Token::String("releaseDate"),
                Token::Str("2023-01-01T00:00:00"),
                Token::StructEnd,
            ],
        );
    }

    #[test]
    fn game_deserialize_correctly(){
        let data = r#"{"id":3,"title":"Another game","rating":6,"genre":"STRATEGY","description":null,"releaseDate":"2016-03-11T00:00:00"}"#;
        let game: Game = serde_json::from_str(data).unwrap();
        let expected_game = Game{
            id: 3,
            title: String::from("Another game"),
            rating: 6,
            genre: Genre::Strategy,
            description: None,
            release_date: NaiveDate::from_ymd_opt(2016,3,11).unwrap().and_hms_opt(0,0,0).unwrap(),
        };

        assert_eq!(game,expected_game);
    }

    #[test]
    fn game_error_when_wron_rating_passed(){
        let data = r#"{"id":3,"title":"Another game","rating":120,"genre":"STRATEGY","description":null,"releaseDate":"2016-03-11T00:00:00"}"#;
        let err : Error = serde_json::from_str::<Game>(data).unwrap_err();

        assert_eq!(err.is_data(),true);
    }

    #[test]
    fn genre_serialize_correctly(){
        let genre = Genre::Shooter;
        assert_tokens(
            &genre,
            &[Token::UnitVariant{
                name: "Genre",
                variant: "SHOOTER",
            }],
        );

        let genre = Genre::RolePlaying;
        assert_tokens(
            &genre,
            &[Token::UnitVariant{
                name: "Genre",
                variant: "ROLE_PLAYING",
            }],
        );
        let genre = Genre::Strategy;
        assert_tokens(
            &genre,
            &[Token::UnitVariant{
                name: "Genre",
                variant: "STRATEGY",
            }],
        );
    }

    #[test]
    fn genre_deserialize_correctly(){
        let data = r#""SHOOTER""#;
        let genre: Genre = serde_json::from_str(data).unwrap();
        let expected_genre = Genre::Shooter;
        
        assert_eq!(genre,expected_genre);
        
        let data = r#""ROLE_PLAYING""#;
        let genre: Genre = serde_json::from_str(data).unwrap();
        let expected_genre = Genre::RolePlaying;
        
        assert_eq!(genre,expected_genre);
    }

    #[test]
    fn genre_error_when_wrong_rating_passed(){
        let data = r#""SPORT""#;
        let err : Error = serde_json::from_str::<Genre>(data).unwrap_err();
        assert_eq!(err.is_data(),true);
}
}