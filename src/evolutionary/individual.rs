//! Individual that is part of a complex evolutionary process
//!
//! Provides an individual that contains a knapsack filled with items. It can reproduce itself.
//! An individual has genes that are represented by a Knapsack
//! A gene of an individual is considered to be a basic element of a Knapsack : an Item.

use rand::RngExt;
use libm::exp;

use super::super::knapsack::{Knapsack, Item};
use super::Hyperparameters;

#[derive(Debug)]
pub struct Individual {
    genes: Knapsack,
}

impl Clone for Individual {
    fn clone(&self) -> Self {
        Self {
            genes: self.genes.clone(),
        }
    }
}

impl PartialEq for Individual {
    fn eq(&self, other: &Self) -> bool {
        return self.genes == other.genes;
    }
}

impl Eq for Individual {}

impl Individual {
    pub fn from(base: &Knapsack) -> Self {
        Self {
            genes: base.clone(),
        }
    }

    fn modify_random_gene(&mut self, all_items: &Vec<Item>) {
        let mut rng = rand::rng();
        let addable_items = self.genes.addable_items(all_items);
        let withdrawable_items = self.genes.withdrawable_items(all_items);

        if addable_items.len() + withdrawable_items.len() == 0 {
            return;
        }
        
        else if addable_items.len() == 0 {
            self.genes.withdraw_item(&withdrawable_items[rng.random_range(0..withdrawable_items.len())]);
        }
        
        else if withdrawable_items.len() == 0 {
            self.genes.add_item(&addable_items[rng.random_range(0..addable_items.len())]);
        } 
        
        else {
            match rng.random_range(0..=1) {
                0 => {
                    self.genes.add_item(&addable_items[rng.random_range(0..addable_items.len())]);
                },
                _other => {
                    self.genes.withdraw_item(&withdrawable_items[rng.random_range(0..withdrawable_items.len())]);
                },
            }
        }
    }

    fn make_child(&self, hp: &Hyperparameters, all_items: &Vec<Item>) -> Self {
        let mut rng = rand::rng();
        let mut res = self.clone();
        while rng.random_range(0..hp.mut_chance()) == 0 {
            res.modify_random_gene(all_items);
        };
        res
    }

    pub fn make_children(&self, hp: &Hyperparameters, all_items: &Vec<Item>) -> Vec<Self> {
        let mut res = Vec::new();
        let coef: f64 = ((exp(hp.growth_factor() * self.genes.total_value() as f64 / hp.max_total_value() as f64) - 1.0) / (exp(hp.growth_factor()) - 1.0)) * hp.max_children() as f64;
        let mut rng = rand::rng();
        let int_coef = coef as u32;
        let last_child_proba = coef - (int_coef as f64);
        for _ in 0..int_coef {
            res.push(self.make_child(hp, all_items));
        }
        if rng.random_range(0.0..1.0) < last_child_proba {
            res.push(self.make_child(hp, all_items));
        }
        res
    }

    // Getters

    pub fn genes(&self) -> &Knapsack {
        & self.genes
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::IdGenerator;

    fn base_indiv() -> Individual {
        let mut id_gen = IdGenerator::new();
        let an_item = Item::new(&mut id_gen, 200, 10);
        let all_items = vec![an_item];
        let mut the_knapsack = Knapsack::new(2000);
        the_knapsack.add_item(&all_items[0]);
        return Individual::from(&the_knapsack);
    }

    #[test]
    fn test_from() {
        let mut id_gen = IdGenerator::new();
        let an_item = Item::new(&mut id_gen, 200, 10);
        let all_items = vec![an_item];
        let mut the_knapsack = Knapsack::new(2000);
        the_knapsack.add_item(&all_items[0]);
        let the_indiv = Individual::from(&the_knapsack);
        assert_eq!(the_indiv.genes(), &the_knapsack);
    }
}
