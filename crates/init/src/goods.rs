use serde::{Deserialize, Serialize};
use shared::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(transparent)]
pub struct GoodName(pub String);
impl GoodName {
    pub fn name(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct Good {
    pub name: GoodName,
    pub good_type: GoodType,
    pub base_price: Price<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum GoodType {
    RawMaterial,
    RefinedProduct,
    FinalGood,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Goods {
    pub goods: Vec<Good>,
}