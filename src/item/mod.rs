use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub struct Controller {
    pub count: i32,
    pub current_count: i32,
    pub pages: i32,
    pub prev: Option<i32>,
    pub current: i32,
    pub next: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Item {
    Material {
        #[serde(rename = "internalName")]
        internal_name: String,
        identified: bool,
        requirements: LevelRequirement,
        craftable: Vec<Craftable>,
        icon: Icon,
        tier: i32,
    },
    Ingredient {
        #[serde(rename = "internalName")]
        internal_name: String,
        identified: bool,
        requirements: IngredientRequirement,
        identifications: HashMap<String, IdentificationRange>,
        icon: Icon,
        #[serde(rename = "consumableOnlyIDs")]
        consumable_only_identifications: ConsumableOnlyIdentifications,
        #[serde(rename = "ingredientPositionModifiers")]
        ingredient_position_modifier: IngredientPositionModifier,
        #[serde(rename = "itemOnlyIDs")]
        item_only_identifications: ItemOnlyIdentifications,
        tier: i32,
    },
    Armour {
        #[serde(rename = "internalName")]
        internal_name: String,
        identified: bool,
        armour_type: ArmourType,
        armour_material: String,
        #[serde(default)]
        restrictions: Option<String>,
        #[serde(rename = "dropRestriction")]
        drop_restriction: String,
        #[serde(default, rename = "dropMeta")]
        drop_meta: Option<DropMeta>,
        item_requirement: ItemRequirement,
        #[serde(rename = "majorIds")]
        major_ids: HashMap<String, String>,
        lore: Option<String>,
        identifications: HashMap<String, IdentificationRange>,
        base: HashMap<String, i32>,
        rarity: ItemRarity,
        #[serde(rename = "powderSlots")]
        powder_slots: i32,
        icon: Icon,
    },
    Weapon {
        #[serde(rename = "internalName")]
        internal_name: String,
        identified: bool,
        #[serde(rename = "weaponType")]
        weapon_type: WeaponType,
        #[serde(rename = "attackSpeed")]
        attack_speed: AttackSpeed,
        #[serde(rename = "averageDps")]
        average_dps: i32,
        #[serde(default)]
        restrictions: Option<String>,
        #[serde(rename = "dropRestriction")]
        drop_restriction: String,
        #[serde(default, rename = "dropMeta")]
        drop_meta: Option<DropMeta>,
        item_requirement: ItemRequirement,
        #[serde(rename = "majorIds")]
        major_ids: HashMap<String, String>,
        lore: Option<String>,
        identifications: HashMap<String, IdentificationRange>,
        base: HashMap<String, i32>,
        rarity: ItemRarity,
        #[serde(rename = "powderSlots")]
        powder_slots: i32,
        icon: Icon,
    },
    Tome {
        #[serde(rename = "internalName")]
        internal_name: String,
        #[serde(rename = "tomeType")]
        tome_type: TomeType,
        #[serde(default, rename = "raidReward")]
        raid_reward: bool,
        #[serde(default)]
        restrictions: Option<String>,
        #[serde(rename = "dropRestriction")]
        drop_restriction: String,
        requirement: LevelRequirement,
        #[serde(default, rename = "dropMeta")]
        drop_meta: Option<DropMeta>,
        icon: Icon,
        identifications: HashMap<String, IdentificationRange>,
        rarity: ItemRarity,
    },
    Accessory {
        #[serde(rename = "internalName")]
        internal_name: String,
        #[serde(rename = "accessoryType")]
        accessory_type: AccessoryType,
        #[serde(default)]
        restrictions: Option<String>,
        #[serde(rename = "dropRestriction")]
        drop_restriction: String,
        requirement: ItemRequirement,
        #[serde(default, rename = "dropMeta")]
        drop_meta: Option<DropMeta>,
        icon: Icon,
        #[serde(default)]
        lore: Option<String>,
        identifications: HashMap<String, IdentificationRange>,
        base: HashMap<String, i32>,
        rarity: ItemRarity,
    }
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub struct LevelRequirement {
    pub level: i32,
}

#[derive(Clone, Debug, PartialOrd, PartialEq, Serialize, Deserialize)]
pub struct IngredientRequirement {
    pub level: i32,
    pub skills: Vec<String>,
}

#[derive(Clone, Debug, PartialOrd, PartialEq, Serialize, Deserialize)]
pub struct ItemRequirement {
    pub level: i32,
    #[serde(default)]
    pub strength: i32,
    #[serde(default)]
    pub dexterity: i32,
    #[serde(default)]
    pub intelligence: i32,
    #[serde(default)]
    pub defence: i32,
    #[serde(default)]
    pub agility: i32,
    pub class: Option<Class>
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum Craftable {
    Rings,
    Bracelets,
    Necklaces,
    Spears,
    Daggers,
    Bows,
    Wands,
    Reliks,
    Boots,
    Leggings,
    Helmets,
    Chestplates,
    Food,
    Potions,
    Scrolls,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "format")]
pub enum Icon {
    Legacy {
        value: String,
    },
    Attribute {
        value: Attribute
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Attribute {
    pub id: String,
    #[serde(rename = "customModelData")]
    pub custom_model_data: CustomModelData,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomModelData {
    #[serde(rename = "rangeDispatch")]
    pub range_dispatch: Vec<i32>
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IdentificationRange {
    MinRawMax {
        min: i32,
        raw: i32,
        max: i32,
    },
    Set(i32)
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub struct IngredientPositionModifier {
    pub left: i32,
    pub right: i32,
    pub above: i32,
    pub under: i32,
    pub touching: i32,
    pub not_touching: i32,
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConsumableOnlyIdentifications {
    pub duration: i32,
    pub charges: i32,
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemOnlyIdentifications {
    pub durability_modifier: i32,
    pub strength_requirement: i32,
    pub dexterity_requirement: i32,
    pub intelligence_requirement: i32,
    pub defence_requirement: i32,
    pub agility_requirement: i32,
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum ArmourType {
    Boots,
    Helmet,
    Chestplate,
    Leggings,
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum WeaponType {
    Spears,
    Daggers,
    Bows,
    Wands,
    Reliks,
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum TomeType {
    WeaponTome,
    ExpertiseTime,
    MysticismTome,
    GuildTome,
    MarathonTome,
    ArmourTome,
    LootrunTome,
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum ItemRarity {
    Mythic,
    Fabled,
    Legendary,
    Rare,
    Set,
    Uncommon,
    Common,
    Normal
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum Class {
    Warrior,
    Mage,
    Shaman,
    Archer,
    Assassin,
}



#[derive(Clone, Debug, PartialOrd, PartialEq, Serialize, Deserialize)]
pub struct DropMeta {
    pub name: String,
    pub drop_type: DropType,
    pub coordinates: [i32; 3]
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum DropType {
    Quest,
    Raid,
    Lootrun,
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum AttackSpeed {
    SuperSlow,
    VerySlow,
    Slow,
    Normal,
    Fast,
    VeryFast,
    SuperFast
}

#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Serialize, Deserialize)]
pub enum AccessoryType {
    Bracelet,
    Necklace,
    Ring
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaginatedItems {
    pub controller: Controller,
    pub results: HashMap<String, Item>
}

pub type AllItems = HashMap<String, Item>;
