use std::collections::HashMap;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::guild::Banner;
use crate::item::Class;
use crate::player::plumbing::{Character, Dungeons, Gamemode, Pvp, Raids};
use crate::utils::rank::Rank;
use crate::utils::visibility::ApiHideable;

#[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum LeaderboardRelatedType {
    Player,
    Guild,
    Gamemode,
}

#[derive(Clone, Debug, Hash, PartialOrd, PartialEq, Serialize, Deserialize)]
pub enum LeaderboardType {
    GuildLevel,
    GuildTerritories,
    GuildWars,
ProfessionsGlobalLevel,
CombatGlobalLevel,
TotalGlobalLevel,
PlayerContent,
CombatSoloLevel,
ProfessionsSoloLevel,
TotalSoloLevel,
GlobalPlayerContent,
WoodcuttingLevel,
MiningLevel,
FishingLevel,
FarmingLevel,
AlchemismLevel,
ArmouringLevel,
CookingLevel,
JewelingLevel,
ScribingLevel,
TailoringLevel,
WeaponsmithingLevel,
WoodworkingLevel,
HuntedContent,
GrootslangCompletion,
ColossusCompletion,
OrphionCompletion,
NamelessCompletion,
WarsCompletion,
CraftsmanContent,
HuicContent,
IronmanContent,
UltimateIronmanContent,
HardcoreLegacyLevel,
HardcoreContent,
HuichContent,
HicContent,
HichContent,
GrootslangSrPlayers,
NamelessSrPlayers,
ColossusSrGuilds,
ColossusSrPlayers,
NamelessSrGuilds,
OrphionSrPlayers,
GrootslangSrGuilds,
OrphionSrGuilds,
    Other(String)
}

impl LeaderboardType {
    pub fn associated_leaderboard_type(&self) -> LeaderboardRelatedType {
        match self {
            LeaderboardType::GuildLevel | LeaderboardType::GuildTerritories | LeaderboardType::GuildWars |
                LeaderboardType::ColossusSrGuilds |
            LeaderboardType::NamelessSrGuilds |
                    LeaderboardType::GrootslangSrGuilds |
                    LeaderboardType::OrphionSrGuilds  => LeaderboardRelatedType::Guild,


            LeaderboardType::ProfessionsGlobalLevel |
            LeaderboardType::CombatGlobalLevel |
            LeaderboardType::TotalGlobalLevel |
            LeaderboardType::GlobalPlayerContent |
            LeaderboardType::GrootslangCompletion |
            LeaderboardType::ColossusCompletion |
            LeaderboardType::OrphionCompletion |
            LeaderboardType::NamelessCompletion |
            LeaderboardType::WarsCompletion |
            LeaderboardType::GrootslangSrPlayers |
            LeaderboardType::NamelessSrPlayers |
            LeaderboardType::OrphionSrPlayers |
            LeaderboardType::ColossusSrPlayers  => LeaderboardRelatedType::Player,


            LeaderboardType::PlayerContent |
            LeaderboardType::CombatSoloLevel |
            LeaderboardType::ProfessionsSoloLevel |
            LeaderboardType::TotalSoloLevel |
            LeaderboardType::WoodcuttingLevel |
            LeaderboardType::MiningLevel |
            LeaderboardType::FishingLevel |
            LeaderboardType::FarmingLevel |
            LeaderboardType::AlchemismLevel |
            LeaderboardType::ArmouringLevel |
            LeaderboardType::CookingLevel |
            LeaderboardType::JewelingLevel |
            LeaderboardType::ScribingLevel |
            LeaderboardType::TailoringLevel |
            LeaderboardType::WeaponsmithingLevel |
            LeaderboardType::WoodworkingLevel |
            LeaderboardType::HuntedContent |
            LeaderboardType::CraftsmanContent |
            LeaderboardType::HuicContent |
            LeaderboardType::IronmanContent |
            LeaderboardType::UltimateIronmanContent |
            LeaderboardType::HardcoreLegacyLevel |
            LeaderboardType::HardcoreContent |
            LeaderboardType::HuichContent |
            LeaderboardType::HicContent |
            LeaderboardType::HichContent  => LeaderboardRelatedType::Gamemode,

            LeaderboardType::Other(entry) => {
                let lowercase = entry.to_lowercase();
                if lowercase.contains("guild") {
                    LeaderboardRelatedType::Guild
                } else if lowercase.contains("global") {
                    LeaderboardRelatedType::Player
                } else {
                    LeaderboardRelatedType::Gamemode
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GuildLeaderboardEntry {
    pub uuid: Uuid,
    pub name: String,
    pub prefix: String,
    pub xp: i64,
    pub territories: i32,
    pub wars: i32,
    pub level: i32,
    pub members: i32,
    pub created: DateTime<Utc>,
    pub banner: Banner,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LegacyRankColour {
    pub main: String,
    pub sub: String,
}

#[derive(Clone, Debug, PartialEq,Serialize, Deserialize)]
pub struct Metadata {
    pub playtime: f32,
    #[serde(rename = "totalLevel")]
    #[serde(default)]
    pub total_level: Option<i32>,
    #[serde(default)]
    pub xp: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerLeaderboardEntry {
    #[serde(rename = "metaScore")]
    pub meta_score: i64,
    #[serde(default)]
    pub name: ApiHideable<String>,
    #[serde(default)]
    pub uuid: ApiHideable<Uuid>,
    pub score: i64,
    #[serde(rename = "previousRanking")]
    pub previous_ranking: i32,
    pub metadata: Metadata,
    #[serde(default)]
    pub rank: ApiHideable<String>,
    #[serde(rename = "supportRank")]
    #[serde(default)]
    pub support_rank: ApiHideable<Rank>,
    #[serde(rename = "legacyRankColour")]
    #[serde(default)]
    pub legacy_rank_colour: ApiHideable<LegacyRankColour>,
    #[serde(rename = "rankBadge")]
    #[serde(default)]
    pub rank_badge: ApiHideable<String>,
    pub restricted: bool,
}


#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GamemodeLeaderboardEntry {
    #[serde(rename = "metaScore")]
    pub meta_score: i64,
    #[serde(default)]
    pub name: ApiHideable<String>,
    #[serde(default)]
    pub uuid: ApiHideable<Uuid>,
    pub score: i64,
    #[serde(rename = "previousRanking")]
    pub previous_ranking: i32,
    pub metadata: Metadata,
    #[serde(default)]
    pub rank: ApiHideable<String>,
    #[serde(rename = "supportRank")]
    #[serde(default)]
    pub support_rank: ApiHideable<Rank>,
    #[serde(rename = "legacyRankColour")]
    #[serde(default)]
    pub legacy_rank_colour: ApiHideable<LegacyRankColour>,
    #[serde(rename = "rankBadge")]
    #[serde(default)]
    pub rank_badge: ApiHideable<String>,
    #[serde(rename = "characterUuid")]
    #[serde(default)]
    pub character_uuid: ApiHideable<Uuid>,
    #[serde(rename = "characterType")]
    #[serde(default)]
    pub character_type: ApiHideable<Class>,
    #[serde(rename = "characterData")]
    #[serde(default)]
    pub character_data: ApiHideable<Character>,
    pub restricted: bool,
}

pub type PlayerRelatedLeaderboard = HashMap<i32, PlayerLeaderboardEntry>;
pub type GuildRelatedLeaderboard = HashMap<i32, GuildLeaderboardEntry>;
pub type GamemodeRelatedLeaderboard = HashMap<i32, GamemodeLeaderboardEntry>;


