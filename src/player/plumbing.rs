use std::collections::HashMap;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::utils::visibility::ApiHideable;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  Restrictions {
    #[serde(rename = "mainAccess")]
    #[serde(default)]
    pub main_access: bool,
    #[serde(rename = "characterDataAccess")]
    #[serde(default)]
    pub character_data_access: bool,
    #[serde(rename = "characterBuildAccess")]
    #[serde(default)]
    pub character_build_access: bool,
    #[serde(rename = "onlineStatus")]
    #[serde(default)]
    pub online_status: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  FeaturedStats {
    #[serde(rename = "globalData.totalLevel")]
    pub global_data_total_level: i32,
    pub playtime: f32,
    #[serde(rename = "globalData.mobsKilled")]
    pub global_data_mobs_killed: i32,
    #[serde(rename = "globalData.chestsFound")]
    pub global_data_chests_found: i32,
    #[serde(rename = "globalData.completedQuests")]
    pub global_data_completed_quests: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  SkillPoints {
    pub strength: i32,
    pub dexterity: i32,
    pub intelligence: i32,
    pub defense: i32,
    pub agility: i32,
}


#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  ProfessionXp {
    pub level: i32,
    #[serde(rename = "xpPercent")]
    pub xp_percent: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  Professions {
    pub fishing: ProfessionXp,
    pub woodcutting: ProfessionXp,
    pub mining: ProfessionXp,
    pub farming: ProfessionXp,
    pub scribing: ProfessionXp,
    pub jeweling: ProfessionXp,
    pub alchemism: ProfessionXp,
    pub cooking: ProfessionXp,
    pub weaponsmithing: ProfessionXp,
    pub tailoring: ProfessionXp,
    pub woodworking: ProfessionXp,
    pub armouring: ProfessionXp,
}

#[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum Gamemode {
    Hunted,
    Ironman,
    UltimateIronman,
    Craftsman,
    Hardcore,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  Character {
    #[serde(rename = "type")]
    pub r#type: String,
    pub reskin: String,
    pub nickname: Option<String>,
    pub level: i32,
    pub xp: i32,
    #[serde(rename = "xpPercent")]
    pub xp_percent: i32,
    #[serde(rename = "totalLevel")]
    pub total_level: i32,
    #[serde(rename = "preEconomy")]
    pub pre_economy: Option<bool>,
    pub gamemode: Vec<Gamemode>,
    #[serde(rename = "contentCompletion")]
    pub content_completion: i32,
    pub wars: i32,
    pub playtime: f32,
    #[serde(rename = "mobsKilled")]
    pub mobs_killed: i32,
    #[serde(rename = "chestsFound")]
    pub chests_found: i32,
    #[serde(rename = "itemsIdentified")]
    pub items_identified: Option<i32>,
    #[serde(rename = "blocksWalked")]
    pub blocks_walked: i32,
    pub logins: i32,
    pub deaths: i32,
    pub discoveries: i32,
    pub pvp: Pvp,
    #[serde(rename = "skillPoints")]
    pub skill_points: ApiHideable<SkillPoints>,
    pub professions: Professions,
    pub dungeons: Dungeons,
    pub raids: Raids,
    #[serde(rename = "worldEvents")]
    pub world_events: i32,
    pub lootruns: i32,
    pub caves: i32,
    pub quests: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  Pvp {
    pub kills: i32,
    pub deaths: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  RaidCompletions {
    #[serde(rename = "The Canyon Colossus")]
    pub the_canyon_colossus: i32,
    #[serde(rename = "Orphion's Nexus of Light")]
    pub orphion_s_nexus_of_light: i32,
    #[serde(rename = "The Nameless Anomaly")]
    pub the_nameless_anomaly: i32,
    #[serde(rename = "Nest of the Grootslangs")]
    pub nest_of_the_grootslangs: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  Raids {
    pub total: i32,
    pub list: RaidCompletions,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  DungeonCompletions {
    #[serde(rename = "Decrepit Sewers")]
    pub decrepit_sewers: i32,
    #[serde(rename = "Infested Pit")]
    pub infested_pit: i32,
    #[serde(rename = "Underworld Crypt")]
    pub underworld_crypt: i32,
    #[serde(rename = "Timelost Sanctum")]
    pub timelost_sanctum: i32,
    #[serde(rename = "Sand-Swept Tomb")]
    pub sand_swept_tomb: i32,
    #[serde(rename = "Ice Barrows")]
    pub ice_barrows: i32,
    #[serde(rename = "Undergrowth Ruins")]
    pub undergrowth_ruins: i32,
    #[serde(rename = "Galleon's Graveyard")]
    pub galleon_s_graveyard: i32,
    #[serde(rename = "Corrupted Decrepit Sewers")]
    pub corrupted_decrepit_sewers: i32,
    #[serde(rename = "Corrupted Infested Pit")]
    pub corrupted_infested_pit: i32,
    #[serde(rename = "Corrupted Lost Sanctuary")]
    pub corrupted_lost_sanctuary: i32,
    #[serde(rename = "Corrupted Underworld Crypt")]
    pub corrupted_underworld_crypt: i32,
    #[serde(rename = "Corrupted Sand-Swept Tomb")]
    pub corrupted_sand_swept_tomb: i32,
    #[serde(rename = "Corrupted Ice Barrows")]
    pub corrupted_ice_barrows: i32,
    #[serde(rename = "Corrupted Undergrowth Ruins")]
    pub corrupted_undergrowth_ruins: i32,
    #[serde(rename = "Fallen Factory")]
    pub fallen_factory: i32,
    #[serde(rename = "Corrupted Galleon's Graveyard")]
    pub corrupted_galleon_s_graveyard: i32,
    #[serde(rename = "Eldritch Outlook")]
    pub eldritch_outlook: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dungeons {
    pub total: i32,
    pub list: DungeonCompletions,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  GlobalData {
    #[serde(rename = "contentCompletion")]
    pub content_completion: i32,
    pub wars: i32,
    #[serde(rename = "totalLevel")]
    pub total_level: i32,
    #[serde(rename = "mobsKilled")]
    pub mobs_killed: i32,
    #[serde(rename = "chestsFound")]
    pub chests_found: i32,
    pub dungeons: Dungeons,
    pub raids: Raids,
    #[serde(rename = "worldEvents")]
    pub world_events: i32,
    pub lootruns: i32,
    pub caves: i32,
    #[serde(rename = "completedQuests")]
    pub completed_quests: i32,
    pub pvp: Pvp,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  Rankings {
    #[serde(rename = "warsCompletion")]
    pub wars_completion: i32,
    #[serde(rename = "weaponsmithingLevel")]
    pub weaponsmithing_level: i32,
    #[serde(rename = "alchemismLevel")]
    pub alchemism_level: i32,
    #[serde(rename = "armouringLevel")]
    pub armouring_level: i32,
    #[serde(rename = "cookingLevel")]
    pub cooking_level: i32,
    #[serde(rename = "totalGlobalLevel")]
    pub total_global_level: i32,
    #[serde(rename = "playerContent")]
    pub player_content: i32,
    #[serde(rename = "totalSoloLevel")]
    pub total_solo_level: i32,
    #[serde(rename = "woodcuttingLevel")]
    pub woodcutting_level: i32,
    #[serde(rename = "miningLevel")]
    pub mining_level: i32,
    #[serde(rename = "tailoringLevel")]
    pub tailoring_level: i32,
    #[serde(rename = "jewelingLevel")]
    pub jeweling_level: i32,
    #[serde(rename = "combatSoloLevel")]
    pub combat_solo_level: i32,
    #[serde(rename = "fishingLevel")]
    pub fishing_level: i32,
    #[serde(rename = "farmingLevel")]
    pub farming_level: i32,
    #[serde(rename = "professionsSoloLevel")]
    pub professions_solo_level: i32,
    #[serde(rename = "scribingLevel")]
    pub scribing_level: i32,
    #[serde(rename = "combatGlobalLevel")]
    pub combat_global_level: i32,
    #[serde(rename = "woodworkingLevel")]
    pub woodworking_level: i32,
    #[serde(rename = "professionsGlobalLevel")]
    pub professions_global_level: i32,
    #[serde(rename = "grootslangCompletion")]
    pub grootslang_completion: i32,
    #[serde(rename = "grootslangSrPlayers")]
    pub grootslang_sr_players: i32,
    #[serde(rename = "globalPlayerContent")]
    pub global_player_content: i32,
    #[serde(rename = "orphionSrPlayers")]
    pub orphion_sr_players: i32,
    #[serde(rename = "orphionCompletion")]
    pub orphion_completion: i32,
    #[serde(rename = "namelessSrPlayers")]
    pub nameless_sr_players: i32,
    #[serde(rename = "namelessCompletion")]
    pub nameless_completion: i32,
    #[serde(rename = "colossusSrPlayers")]
    pub colossus_sr_players: i32,
    #[serde(rename = "colossusCompletion")]
    pub colossus_completion: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  Guild {
    pub uuid: Uuid,
    pub name: String,
    pub prefix: String,
    pub rank: String,
    #[serde(rename = "rankStars")]
    pub rank_stars: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  LegacyRankColour {
    pub main: String,
    pub sub: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  FullPlayer {
    #[serde(flatten)]
    pub main_stats: MainPlayer,
    pub characters: HashMap<Uuid, Character>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct  MainPlayer {
    pub username: String,
    pub online: bool,
    pub server: String,
    #[serde(rename = "activeCharacter")]
    pub active_character: Option<String>,
    pub nickname: Option<String>,
    pub uuid: Uuid,
    pub rank: String,
    #[serde(rename = "rankBadge")]
    pub rank_badge: String,
    #[serde(rename = "legacyRankColour")]
    pub legacy_rank_colour: LegacyRankColour,
    #[serde(rename = "shortenedRank")]
    pub shortened_rank: Option<String>,
    #[serde(rename = "supportRank")]
    pub support_rank: String,
    pub veteran: Option<bool>,
    #[serde(rename = "lastJoin")]
    pub last_join: DateTime<Utc>,
    pub guild: Guild,
    pub ranking: ApiHideable<Rankings>,
    #[serde(rename = "previousRanking")]
    pub previous_ranking: ApiHideable<Rankings>,
    #[serde(rename = "firstJoin")]
    pub first_join: Option<DateTime<Utc>>,
    pub playtime: Option<f32>,
    #[serde(rename = "globalData")]
    pub global_data: GlobalData,
    #[serde(rename = "featuredStats")]
    pub featured_stats: ApiHideable<FeaturedStats>,
    #[serde(rename = "forumLink")]
    #[serde(default)]
    pub forum_link: Option<i32>,
    pub wallpaper: String,
    pub avatar: String,
    pub restrictions: Restrictions,
}
