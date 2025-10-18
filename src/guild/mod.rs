use std::collections::HashMap;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub struct SeasonRanking {
    pub rating: i32,
    #[serde(rename = "finalTerritories")]
    pub final_territories: i32,
}

#[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub struct  Layer {
    pub colour: BannerColor,
    pub pattern: BannerPattern,
}

#[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BannerColor {
    White,
    LightGray,
    Gray,
    Black,
    Brown,
    Red,
    Orange,
    Yellow,
    Lime,
    Green,
    Cyan,
    LightBlue,
    Blue,
    Purple,
    Magenta,
    Pink,
}


#[derive(Copy, Clone, Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BannerPattern {
    SquareTopLeft,
    SquareTopRight,
    SquareBottomLeft,
    SquareBottomRight,
    StripeBottom,
    StripeTop,
    StripeLeft,
    StripeRight,
    StripeCenter,
    StripeMiddle,
    StripeDownRight,
    StripeDownLeft,
    StripeSmall,
    Cross,
    StraightCross,
    Border,
    CurlyBorder,
    TriangleBottom,
    TriangleTop,
    TrianglesBottom,
    TrianglesTop,
    DiagonalTopLeft,
    DiagonalTopRight,
    DiagonalBottomLeft,
    DiagonalBottomRight,
    CircleMiddle,
    RhombusMiddle,
    HalfVertical,
    HalfVerticalMirror,
    HalfHorizontal,
    HalfHorizontalMirror,
    Creeper,
    Bricks,
    Gradient,
    GradientUp,
    Skull,
    Flower,
    Thing,
}

#[derive(Clone, Debug, Hash, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct  Banner {
    pub base: String,
    pub tier: i64,
    pub structure: String,
    pub layers: Vec<Layer>,
}

#[derive(Clone, Debug, Hash, Serialize, Deserialize)]
pub struct  Member {
    pub username: String,
    pub online: bool,
    pub server: Option<String>,
    pub contributed: i32,
    #[serde(rename = "contributionRank")]
    pub contribution_rank: i32,
    pub joined: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct  Members {
    pub total: i32,
    pub owner: HashMap<Uuid, Member>,
    pub chief: HashMap<Uuid, Member>,
    pub strategist: HashMap<Uuid, Member>,
    pub captain: HashMap<Uuid, Member>,
    pub recruiter: HashMap<Uuid, Member>,
    pub recruit: HashMap<Uuid, Member>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Guild {
    pub uuid: Uuid,
    pub name: String,
    pub prefix: String,
    pub level: i32,
    #[serde(rename = "xpPercent")]
    pub xp_percent: i32,
    pub territories: i32,
    pub wars: i32,
    pub created: DateTime<Utc>,
    pub members: Members,
    pub online: i32,
    pub banner: Banner,
    #[serde(rename = "seasonRanks")]
    pub season_ranks: HashMap<i32, SeasonRanking>,
}

pub struct GuildShort {
    pub uuid: Uuid,
    pub name: String,
    pub prefix: String,
}

pub struct Location {
    pub start: [i32; 2],
    pub end: [i32; 2],
}

pub struct Territory {
    pub guild: GuildShort,
    pub acquired: DateTime<Utc>,
    pub location: Location,
}

pub struct GuildUuidAndPrefix {
    pub uuid: Uuid,
    pub prefix: String,
}

pub type GuildListByName = HashMap<String, GuildUuidAndPrefix>;
pub type Territories = HashMap<String, Territory>;