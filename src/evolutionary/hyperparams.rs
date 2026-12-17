//! Hyperparameters for a genetic algorithm
//!
//! Provides a struct that holds four parameters that greatly influences the progress of the genetic algorithm.
//!
//! The four parameters are :
//! max_children : the maximum amount of children that can indivual can do, the more an individual has value in his knapsack the more he will do children
//! It is set to 20 by default. It cannot be 0.
//! growth_factor : the growth factor of the exponential curve that defines how many children an indicidual can procucen, if it is low the curve will be flat, if it is high the curve will be more vetical.
//! It is set to 1 by default. It cannot take null or negative values.
//! max_total_value : the maximum theoretical value that could take the knapsack.
//! By default, it is the sum of the value of all objects given. It cannot be 0.
//! mut_chance : the reciprocal of the chance for an individual to mutate during his creation. In other words an individual has 1 / mut_chance to mutate. Thus, the more it is ellevated, the less mutations are likely to appear.
//! mut_chance has a default value of 10 and cannot be 0.
//! total_iterations : the number of generations the genetic algorithm will emulate. The higher it is the more the final solution has chances to be the global optimum. But if it is high it will also take more time.
//! It is set to 10_000 by default and cannot be zero.
//! max_individuals : the number of maximum individuals of population can take. If a population exceeds this number it will shrink randomly until it reaches this number.
//! There are two reasons for that : 
//! Firstly the fact that an unlimited amount of individuals evoloving all together costs alot of computer ressources.
//! Secondly we don't want an optimum who appears at gen 100_000 to be drowned in billions of other individuals and take millions of other generations to be the most represented individual in the population.
//! max_individuals is 2000 by default and cannot be zero.

use super::super::knapsack::Item;

pub struct Hyperparameters {
    max_children: u32,
    growth_factor: f64,
    max_total_value: u32,
    mut_chance: usize,
    total_iterations: usize,
    max_individuals: usize,
}

impl Hyperparameters {
    pub fn new(all_items: &Vec<Item>) -> Self {
        Self {
            max_children: 20,
            growth_factor: 1.0,
            max_total_value: sum_of_values(all_items),
            mut_chance: 10,
            total_iterations: 10_000,
            max_individuals: 2000,
        }
    }

    // Getters

    pub fn max_children(&self) -> u32 {
        self.max_children
    }

    pub fn growth_factor(&self) -> f64 {
        self.growth_factor
    }

    pub fn max_total_value(&self) -> u32 {
        self.max_total_value
    }

    pub fn mut_chance(&self) -> usize {
        self.mut_chance
    }

    pub fn total_iterations(&self) -> usize {
        self.total_iterations
    }

    pub fn max_individuals(&self) -> usize {
        self.max_individuals
    }

    // Setters

    #[allow(dead_code)]
    pub fn change_max_children(&mut self, new_val: u32) {
        if new_val == 0 {
            panic!("The maximum amount of children cannot be zero.");
        }
        self.max_children = new_val;
    }

    #[allow(dead_code)]
    pub fn change_growth_factor(&mut self, new_val: f64) {
        if new_val <= 0.0 {
            panic!("The groth factor must be strictly positive.");
        }
        self.growth_factor = new_val;
    }

    #[allow(dead_code)]
    pub fn change_max_total_value(&mut self, new_val: u32) {
        if new_val == 0 {
            panic!("The maximum total value cannot be zero.");
        }
        self.max_total_value = new_val;
    }

    #[allow(dead_code)]
    pub fn change_mut_chance(&mut self, new_val: usize) {
        if new_val == 0 {
            panic!("The mut chance cannot be zero.");
        }
        self.mut_chance = new_val;
    }

    #[allow(dead_code)]
    pub fn change_total_iterations(&mut self, new_val: usize) {
        if new_val == 0 {
            panic!("The total iterations number cannot be zero.");
        }
        self.total_iterations = new_val;
    }

    #[allow(dead_code)]
    pub fn change_max_individuals(&mut self, new_val: usize) {
        if new_val == 0 {
            panic!("The maximum individuals amount cannot be zero.");
        }
        self.max_individuals = new_val;
    }
}

fn sum_of_values(all_items: &Vec<Item>) -> u32 {
    let mut res: u32 = 0;
    for item in all_items {
        res += item.value();
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::knapsack::IdGenerator;

    fn base_hps() -> Hyperparameters {
        let mut id_gen = IdGenerator::new();
        let all_items = vec![Item::new(&mut id_gen, 60, 3), Item::new(&mut id_gen, 60, 4), Item::new(&mut id_gen, 60, 3)];
        let hp = Hyperparameters::new(&all_items);
        return hp;
    }

    #[test]
    fn test_new() {
        let mut id_gen = IdGenerator::new();
        let all_items = vec![Item::new(&mut id_gen, 60, 5), Item::new(&mut id_gen, 60, 5), Item::new(&mut id_gen, 60, 10)];
        let hp = Hyperparameters::new(&all_items);
        assert_eq!(hp.max_children(), 20);
        assert_eq!(hp.growth_factor(), 1.0);
        assert_eq!(hp.max_total_value(), 20);
        assert_eq!(hp.mut_chance(), 10);
        assert_eq!(hp.total_iterations(), 10_000);
        assert_eq!(hp.max_individuals(), 2000);
    }

    #[test]
    fn test_change_max_children() {
        let mut hp = base_hps();
        hp.change_max_children(60);
        assert_eq!(hp.max_children(), 60);
    }

    #[test]
    #[should_panic]
    fn test_invalid_change_max_children() {
        let mut hp = base_hps();
        hp.change_max_children(0);
    }

    #[test]
    fn test_change_growth_factor() {
        let mut hp = base_hps();
        hp.change_growth_factor(2.35);
        assert_eq!(hp.growth_factor(), 2.35);
    }

    #[test]
    #[should_panic]
    fn test_invalid_change_growth_factor() {
        let mut hp = base_hps();
        hp.change_growth_factor(0.0);
    }

    #[test]
    fn test_change_max_total_value() {
        let mut hp = base_hps();
        hp.change_max_total_value(30);
        assert_eq!(hp.max_total_value(), 30);
    }

    #[test]
    #[should_panic]
    fn test_invalid_change_max_total_value() {
        let mut hp = base_hps();
        hp.change_max_total_value(0);
    }

    #[test]
    fn test_change_mut_chance() {
        let mut hp = base_hps();
        hp.change_mut_chance(3);
        assert_eq!(hp.mut_chance(), 3);
    }

    #[test]
    #[should_panic]
    fn test_invalid_change_mut_chance() {
        let mut hp = base_hps();
        hp.change_mut_chance(0);
    }

    #[test]
    fn test_change_total_iterations() {
        let mut hp = base_hps();
        hp.change_total_iterations(20_000);
        assert_eq!(hp.total_iterations(), 20_000);
    }

    #[test]
    #[should_panic]
    fn test_invalid_change_total_iterations() {
        let mut hp = base_hps();
        hp.change_total_iterations(0);
    }

    #[test]
    fn test_change_max_individuals() {
        let mut hp = base_hps();
        hp.change_max_individuals(100);
        assert_eq!(hp.max_individuals(), 100);
    }

    #[test]
    #[should_panic]
    fn test_invalid_change_max_individuals() {
        let mut hp = base_hps();
        hp.change_max_individuals(0);
    }

    #[test]
    fn test_sum_of_values() {
        let mut id_gen = IdGenerator::new();
        let all_items = vec![Item::new(&mut id_gen, 100, 10), Item::new(&mut id_gen, 60, 15), Item::new(&mut id_gen, 60, 15)];
        assert_eq!(sum_of_values(&all_items), 40);
    }
}
