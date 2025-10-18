use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Rank {
    Champion,
    Hero,
    VipPlus,
    Vip,
    Other(String),
}