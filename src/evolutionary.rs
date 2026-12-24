use std::cmp::min;

mod individual;
mod hyperparams;

pub use individual::Individual;
pub use hyperparams::Hyperparameters;
use super::{Item, Knapsack, greedy_approximation};
use crate::{RandomGenStrategy, UniformGenStrategy, TestGenStrategy};

pub fn genetic_algorithm(all_items: &Vec<Item>, max_weight: u32, hp: &Hyperparameters, logs: bool) -> Knapsack {
    let mut the_random_gen_strategy = UniformGenStrategy::new();
    let start_knapsack = greedy_approximation(all_items, max_weight);
    let start = Individual::from(&start_knapsack);
    let mut current_max: Individual = start.clone();
    let mut current_max_val = current_max.genes().total_value();
    let mut population: Vec<Individual> = vec![start];
    for iter_num in 0..=hp.total_iterations() {
        let mut next_generation: Vec<Individual> = Vec::new();
        for indiv in &population {
            next_generation.append(&mut indiv.make_children(hp, all_items, &mut the_random_gen_strategy));
        }
        population.extend(next_generation);
        for indiv in &population {
            if indiv.genes().total_value() > current_max_val {
                current_max = indiv.clone();
                current_max_val = indiv.genes().total_value();
                println!("Nouveau maximum : {}", current_max_val);
            }
        }
        population = shrink_population(&population, hp.max_individuals(), &mut the_random_gen_strategy);
        if logs {
            if iter_num % 100 == 0 {
                println!("-----------------------------------------------");
                println!("");
                println!("Generation {}", iter_num);
                mode(&population).genes().show(&all_items);
                println!("");
            }
        }
    }
    current_max.genes().clone()
}

fn shrink_population<Strat: RandomGenStrategy>(population: &Vec<Individual>, max_amount: usize, rd_gen_strat: &mut Strat) -> Vec<Individual> {
    rd_gen_strat.shuffle(population)[..min(max_amount, population.len())].to_vec()
}

fn mode(population: &Vec<Individual>) -> Individual {
    if population.len() == 0 {
        panic!("Population must contain at least an individual.");
    }
    let mut count: Vec<(&Individual, u32)> = Vec::new();
    let mut found: bool;
    for indiv in population {
        found = false;
        for c_indiv in &mut count {
            if indiv == c_indiv.0 {
                *c_indiv = (c_indiv.0, c_indiv.1 + 1);
                found = true;
            }
        }
        if !found {
            count.push((&indiv, 1));
        }
    }
    let max_key: Option<(&Individual, u32)> = count.iter().fold(None, |best, (indiv, val)| match best {
        None => Some((indiv, *val)),
        Some(thing) if *val > thing.1 => Some((indiv, *val)),
        other => other,
    });
    max_key.unwrap().0.clone()
}


