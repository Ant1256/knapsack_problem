use rand::RngExt;

pub struct ItemGenerator {}

use super::{Item, IdGenerator};

impl ItemGenerator {
    pub fn generate(how_many: usize, max_included_value: u32, max_included_weight: u32, value_round: u32, weight_round: u32) -> Vec<Item> {
        let mut rng = rand::rng();
        let mut the_id_gen = IdGenerator::new();
        let mut res: Vec<Item> = Vec::new();
        let mut ith_value: u32;
        let mut ith_weight: u32;
        for _ in 0..how_many {
            ith_value = (rng.random_range(value_round..=max_included_value) / value_round) * value_round;
            ith_weight = (rng.random_range(weight_round..=max_included_weight) / weight_round) * weight_round;
            res.push(Item::new(&mut the_id_gen, ith_weight, ith_value));
        }
        res
    }
}

