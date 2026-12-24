//! Individual that is part of a complex evolutionary process
//!
//! Provides an individual that contains a knapsack filled with items. It can reproduce itself.
//! An individual has genes that are represented by a Knapsack
//! A gene of an individual is considered to be a basic element of a Knapsack : an Item.

use libm::exp;

use crate::{Knapsack, Item};
use super::{Hyperparameters, RandomGenStrategy};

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

    fn modify_random_gene<Strat: RandomGenStrategy>(&mut self, all_items: &Vec<Item>, rd_gen_strat: &mut Strat) {
        let addable_items = self.genes.addable_items(all_items);
        let withdrawable_items = self.genes.withdrawable_items(all_items);

        if addable_items.len() + withdrawable_items.len() == 0 {
            return;
        }
        
        else if addable_items.len() == 0 {
            self.genes.withdraw_item(&withdrawable_items[rd_gen_strat.random_range(0..withdrawable_items.len())]);
        }
        
        else if withdrawable_items.len() == 0 {
            self.genes.add_item(&addable_items[rd_gen_strat.random_range(0..addable_items.len())]);
        } 
        
        else {
            match rd_gen_strat.random_range(0..=1) {
                0 => {
                    self.genes.add_item(&addable_items[rd_gen_strat.random_range(0..addable_items.len())]);
                },
                _other => {
                    self.genes.withdraw_item(&withdrawable_items[rd_gen_strat.random_range(0..withdrawable_items.len())]);
                },
            }
        }
    }

    fn make_child<Strat: RandomGenStrategy>(&self, hp: &Hyperparameters, all_items: &Vec<Item>, rd_gen_strat: &mut Strat) -> Self {
        let mut res = self.clone();
        while rd_gen_strat.random_range(0..hp.mut_chance()) == 0 {
            res.modify_random_gene(all_items, rd_gen_strat);
        };
        res
    }

    pub fn make_children<Strat: RandomGenStrategy>(&self, hp: &Hyperparameters, all_items: &Vec<Item>, rd_gen_strat: &mut Strat) -> Vec<Self> {
        let mut res = Vec::new();
        let coef: f64 = ((exp(hp.growth_factor() * self.genes.total_value() as f64 / hp.max_total_value() as f64) - 1.0) / (exp(hp.growth_factor()) - 1.0)) * hp.max_children() as f64;
        let int_coef = coef as u32;
        let last_child_proba = coef - (int_coef as f64);
        for _ in 0..int_coef {
            res.push(self.make_child(hp, all_items, rd_gen_strat));
        }
        if rd_gen_strat.random_range(0.0..1.0) < last_child_proba {
            res.push(self.make_child(hp, all_items, rd_gen_strat));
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
    use super::{*, super::TestGenStrategy};
    use crate::IdGenerator;

    fn build_all_items(id_gen: &mut IdGenerator) -> Vec<Item> {
        let an_item = Item::new(id_gen, 200, 10);
        let another_item = Item::new(id_gen, 500, 20);
        vec![an_item, another_item]
    }

    fn base_indiv(id_gen: &mut IdGenerator) -> Individual {
        let an_item = Item::new(id_gen, 300, 5);
        let mut the_knapsack = Knapsack::new(2000);
        the_knapsack.add_item(&an_item);
        return Individual::from(&the_knapsack);
    }

    #[test]
    fn test_clone_and_eq() {
        let mut the_id_gen = IdGenerator::new();
        let the_indiv = base_indiv(&mut the_id_gen);
        let the_clone = the_indiv.clone();
        assert_eq!(the_indiv, the_clone);
    }

    #[test]
    fn test_from() {
        let mut the_id_gen = IdGenerator::new();
        let all_items = build_all_items(&mut the_id_gen);
        let mut the_knapsack = Knapsack::new(2000);
        the_knapsack.add_item(&all_items[0]);
        let the_indiv = Individual::from(&the_knapsack);
        assert_eq!(the_indiv.genes(), &the_knapsack);
    }

    #[test]
    fn test_modify_random_gene() {
        let mut the_random_gen_strat = TestGenStrategy::new();
        let mut the_id_gen = IdGenerator::new();
        let mut indiv = base_indiv(&mut the_id_gen);
        let all_items = build_all_items(&mut the_id_gen);
        indiv.modify_random_gene(&all_items, &mut the_random_gen_strat);
        assert_eq!(indiv.genes().configuration().len(), 2);
        assert!(indiv.genes().configuration().contains(&0));
        assert!(indiv.genes().configuration().contains(&1));
    }
}
