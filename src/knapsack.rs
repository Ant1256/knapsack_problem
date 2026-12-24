//! A Knapsack that contains several items who has a total weight and a total value

//! Provides an object that has a limit of weight and where algorithms we will develop try to increase its value as much as they can
//! Knapsacks are represented with four values
//! - A maximum weight (max_weight). The total weight of the items in the Knapsack can never go beyond that limit. Otherwise the Knapsack is not valid and must be instantly deleted.
//! - A total weight that represents the sum of the weights of all the items that a Knapsack contains.
//! - A total value that represents the sum of the values of all the items in a Knapsack. The goal of the algorithms provided in this project is to maximize this total_weight.
//! - A configuration that shows precisely which item is contained in the Knapsack.

use std::collections::HashSet;

mod item;
mod itemidgeneration;
mod itemgeneration;
pub use self::item::Item;
pub use self::itemidgeneration::IdGenerator;
pub use self::itemgeneration::ItemGenerator;

#[derive(Debug)]
pub struct Knapsack {
    max_weight: u32,
    total_weight: u32,
    total_value: u32,
    configuration: HashSet<usize>,
}

impl Clone for Knapsack {
    fn clone(&self) -> Self {
        Self {
            max_weight: self.max_weight,
            total_weight: self.total_weight,
            total_value: self.total_value,
            configuration: self.configuration.clone(),
        }
    }
}

impl PartialEq for Knapsack {
    fn eq(&self, other: &Self) -> bool {
        if self.max_weight != other.max_weight {
            return false;
        }
        self.configuration == other.configuration
    }
}

impl Eq for Knapsack {}

impl Knapsack {
    pub fn new(max_weight: u32) -> Self {
        Knapsack {
            max_weight,
            total_weight: 0,
            total_value: 0,
            configuration: HashSet::new(),
        }
    }

    pub fn show(&self, all_items: &Vec<Item>) {
        println!("Knapsack [Weight : {} / {} ; Value : {}]", self.total_weight, self.max_weight, self.total_value);
        for x in self.configuration.iter() {
            print!("\t");
            all_items[*x].show();
        }
    }

    pub fn add_item(&mut self, item: &Item) -> bool {
        if self.total_weight + item.weight() > self.max_weight {
            return false;
        }
        if self.configuration.insert(item.id()) {
            self.total_weight += item.weight();
            self.total_value += item.value();
            return true;
        }
        false
    }

    pub fn withdraw_item(&mut self, item: &Item) -> bool {
        if self.configuration.remove(&item.id()) {
            self.total_weight -= item.weight();
            self.total_value -= item.value();
            return true;
        }
        false
    }

    
    pub fn addable_items(&self, all_items: &Vec<Item>) -> Vec<Item> {
        let mut res: Vec<Item> = Vec::new();
        let mut clone = self.clone();
        for item in all_items {
            if clone.add_item(&item) {
                res.push(item.clone());
                clone.withdraw_item(&item);
            }
        }
        res
    }

    pub fn withdrawable_items(&self, all_items: &Vec<Item>) -> Vec<Item> {
        let mut res: Vec<Item> = Vec::new();
        let mut clone = self.clone();
        for item in all_items {
            if clone.withdraw_item(&item) {
                res.push(item.clone());
                clone.add_item(&item);
            }
        }
        res
    }

    // Getters

    pub fn total_value(&self) -> u32 {
        self.total_value
    }

    pub fn configuration(&self) -> &HashSet<usize> {
        & self.configuration
    }

}