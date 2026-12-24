//! A module whose vocation is to generate items
//!
//! Provides an item generator that returns a vector of items generated randomly and evenly thanks to the generate method
//! The generate method takes six arguments :
//! - the_id_gen : a mutable reference to an id generator
//! - how_many : how many items get to be generated
//! - max_included_value : maximum value of an item to be generated (this value included)
//! - max_included_weight : maximum weight of an item to be generated (this weight included)
//! - value_round : all values generated are rounded to a multiple of value_round
//! - weight_round : all weights generated are rounded to a multiple of weight_round 

use crate::RandomGenStrategy;
use super::{Item, IdGenerator};

pub struct ItemGenerator {}

impl ItemGenerator {
    pub fn generate<Strat: RandomGenStrategy>(the_id_gen: &mut IdGenerator, the_random_gen_strat: &mut Strat, how_many: usize, max_included_value: u32, max_included_weight: u32, value_round: u32, weight_round: u32) -> Vec<Item> {
        let mut res: Vec<Item> = Vec::new();
        let mut ith_value: u32;
        let mut ith_weight: u32;
        for _ in 0..how_many {
            ith_value = (the_random_gen_strat.random_range(value_round..=max_included_value) / value_round) * value_round;
            ith_weight = (the_random_gen_strat.random_range(weight_round..=max_included_weight) / weight_round) * weight_round;
            res.push(Item::new(the_id_gen, ith_weight, ith_value));
        }
        res
    }
}

