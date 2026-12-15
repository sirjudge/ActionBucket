use crate::game::fighter::{Fighter, FighterStats};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use std::error::Error;
use std::io;

#[cfg(test)]
pub const FIGHTER_TOML_STRING: &str = r#"
[action_bucket1]
character_id = 1
base_damage = 10
base_weight = 100
base_speed_multiplier = 4
lives_remaining = 0
health_percent = 0
sprite_path="sprites/PompadourBucket.png"
display_name = "Pompadour Bucket"

[action_bucket2]
character_id = 2
base_damage = 20
base_weight = 200
lives_remaining = 0
health_percent = 0
base_speed_multiplier = 3
sprite_path="sprites/bucket_2.png"
display_name = "Bucket 2"

[action_bucket3]
character_id = 3
base_damage = 30
base_weight = 300
lives_remaining = 0
health_percent = 0
base_speed_multiplier = 2
sprite_path="sprites/bucket_3.png"
display_name = "Bucket 3"

[action_bucket4]
character_id = 4
base_damage = 40
base_weight = 400
lives_remaining = 0
health_percent = 0
base_speed_multiplier = 1
sprite_path="sprites/bucket_4.png"
display_name = "Bucket 4"
"#;

#[derive(Debug, serde::Deserialize, bevy::asset::Asset, bevy::reflect::TypePath)]
pub struct FighterData {
    pub action_bucket1: FighterStats,
    pub action_bucket2: FighterStats,
    pub action_bucket3: FighterStats,
    pub action_bucket4: FighterStats,
}

pub fn load_fighter_data_string() -> Result<String, io::Error> {
    // `asset_server.load(...)` returns a `Handle<T>`, not the file contents, and
    // loading happens asynchronously. This function is synchronous, so it has to
    // read the file directly with `std::fs`.
    //
    // Bevy asset paths are relative to the `assets/` directory, but `std::fs`
    // paths are relative to the process working directory. Anchor the path to
    // the crate root so this works no matter where the game is launched from.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/data/fighter_list.toml"
    );

    match std::fs::read_to_string(path) {
        Ok(toml_string) => Ok(toml_string),
        Err(error) => {
            error!(
                "Error occurred trying to read fighter_list.toml at {}: {:?}",
                path, error
            );
            Err(error)
        }
    }
}

pub fn get_fighter_data_from_toml(toml_string: &str) -> Result<FighterData, Box<dyn Error>> {
    match toml::from_str::<FighterData>(toml_string) {
        Ok(fighter_data) => Ok(fighter_data),
        Err(error) => {
            error!("Error occurred parsing given toml_string:{:?}", error);
            Err(Box::new(error))
        }
    }
}

pub fn get_fighter_data() -> FighterData {
    if let Ok(fighter_data_string) = load_fighter_data_string() {
        if let Ok(fighter_data) = get_fighter_data_from_toml(&fighter_data_string) {
            fighter_data
        } else {
            panic!("Could not extract fighter data from toml string");
        }
    } else {
        panic!("Could not extract fighter data string");
    }
}

// fighter: get_fighter_list()[&3i16].clone(),
pub fn get_fighter_by_id(id: i16) -> Fighter {
    let fighter_list = get_fighter_list();
    fighter_list[&id].clone()
}
pub fn get_fighter_list() -> HashMap<i16, Fighter>{
    let data = get_fighter_data();
    let mut fighter_list: HashMap<i16, Fighter> = HashMap::new();
    
    let bucket_1_id = data.action_bucket1.character_id;
    let bucket_1 = Fighter {
        fighter_stats: data.action_bucket1,
    };
    fighter_list.insert(bucket_1_id, bucket_1);

    let bucket_2_id = data.action_bucket2.character_id;
    let bucket_2 = Fighter {
        fighter_stats: data.action_bucket2,
    };
    fighter_list.insert(bucket_2_id, bucket_2);

    let bucket_3_id = data.action_bucket3.character_id;
    let bucket_3 = Fighter {
        fighter_stats: data.action_bucket3,
    };
   fighter_list.insert(bucket_3_id, bucket_3);

    let bucket_4_id = data.action_bucket4.character_id;
    let bucket_4 = Fighter {
        fighter_stats: data.action_bucket4,
    };
   fighter_list.insert(bucket_4_id, bucket_4);
   
   fighter_list
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn bundled_toml_file_loads_and_parses_successfully() {
        let toml_string = load_fighter_data_string()
            .expect("assets/data/fighter_list.toml should be readable");
        let fighter_data = get_fighter_data_from_toml(&toml_string)
            .expect("assets/data/fighter_list.toml should contain valid fighter data");

        assert_eq!(fighter_data.action_bucket1.character_id, 1);
        assert_eq!(fighter_data.action_bucket4.character_id, 4);
    }

    #[test]
    fn hardcoded_toml_string_parses_successfully() {
        let fighter_data = get_fighter_data_from_toml(FIGHTER_TOML_STRING);
        match fighter_data {
            Ok(_) => (),
            Err(error) => {
                panic!("Hardocded data should have parsed but did not:{:?}", error);
            }
        }
    }

    #[test]
    fn valid_toml_parses_successfully() {
        let toml_string = r#"
[action_bucket1]
character_id = 1
base_damage = 10
base_weight = 100
base_speed_multiplier = 4
lives_remaining = 0
health_percent = 0
sprite_path="sprites/PompadourBucket.png"
display_name = "Pompadour Bucket"

[action_bucket2]
character_id = 2
base_damage = 20
base_weight = 200
lives_remaining = 0
health_percent = 0
base_speed_multiplier = 3
sprite_path="sprites/PompadourBucket.png"
display_name = "Pompadour Bucket"

[action_bucket3]
character_id = 3
base_damage = 30
base_weight = 300
lives_remaining = 0
health_percent = 0
base_speed_multiplier = 2
sprite_path="sprites/PompadourBucket.png"
display_name = "Pompadour Bucket"

[action_bucket4]
character_id = 4
base_damage = 40
base_weight = 400
lives_remaining = 0
health_percent = 0
base_speed_multiplier = 1
sprite_path="sprites/PompadourBucket.png"
display_name = "Pompadour Bucket"
        "#;
        let fighter_data = get_fighter_data_from_toml(toml_string);
        match fighter_data {
            Ok(data) => {
                assert_eq!(data.action_bucket1.character_id, 1);
                assert_eq!(data.action_bucket1.base_damage, 10);
                assert_eq!(data.action_bucket1.base_weight, 100.0);
                assert_eq!(data.action_bucket1.base_speed_multiplier, 4);
                assert_eq!(data.action_bucket1.display_name,"Pompadour Bucket");
                assert_eq!(data.action_bucket1.sprite_path,"sprites/PompadourBucket.png");

                assert_eq!(data.action_bucket2.character_id, 2);
                assert_eq!(data.action_bucket2.base_damage, 20);
                assert_eq!(data.action_bucket2.base_weight, 200.0);
                assert_eq!(data.action_bucket2.base_speed_multiplier, 3);
                assert_eq!(data.action_bucket2.display_name,"Pompadour Bucket");
                assert_eq!(data.action_bucket2.sprite_path,"sprites/PompadourBucket.png");

                assert_eq!(data.action_bucket3.character_id, 3);
                assert_eq!(data.action_bucket3.base_damage, 30);
                assert_eq!(data.action_bucket3.base_weight, 300.0);
                assert_eq!(data.action_bucket3.base_speed_multiplier, 2);
                assert_eq!(data.action_bucket3.display_name,"Pompadour Bucket");
                assert_eq!(data.action_bucket3.sprite_path,"sprites/PompadourBucket.png");

                assert_eq!(data.action_bucket4.character_id, 4);
                assert_eq!(data.action_bucket4.base_damage, 40);
                assert_eq!(data.action_bucket4.base_weight, 400.0);
                assert_eq!(data.action_bucket4.base_speed_multiplier, 1);
                assert_eq!(data.action_bucket4.display_name,"Pompadour Bucket");
                assert_eq!(data.action_bucket4.sprite_path,"sprites/PompadourBucket.png");
            }
            Err(error) => {
                panic!("Error orcurred during fighter toml data parsing{:?}", error);
            }
        }
    }
}
