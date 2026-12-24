mod knapsack;
mod greedy_approximation;
mod evolutionary;
mod random_strategies;

use self::knapsack::{Knapsack, Item, ItemGenerator, IdGenerator};
use self::greedy_approximation::greedy_approximation;
use self::evolutionary::{Hyperparameters, genetic_algorithm};
use self::random_strategies::{RandomGenStrategy, UniformGenStrategy, TestGenStrategy};

fn main() {
    // Items generated
    let max_value: u32 = 200;
    let max_weight: u32 = 2000;
    let mut the_id_gen = IdGenerator::new();
    let mut the_random_gen_strat_item = UniformGenStrategy::new();
    let all_items: Vec<Item> = ItemGenerator::generate(&mut the_id_gen, &mut the_random_gen_strat_item, 30, max_value, max_weight, 5, 10);
    println!("{:?}", all_items);
    println!("");

    // Greedy Algo
    let greedy: Knapsack = greedy_approximation(&all_items, max_weight);
    println!("Sac à dos construit avec l'algorithme glouton :");
    greedy.show(&all_items);
    println!("");

    // Genetic algo
    let mut hyperparams = Hyperparameters::new(&all_items);
    hyperparams.change_total_iterations(2000);
    println!("Algorithme génétique avec logs : ");
    let genetic: Knapsack = genetic_algorithm(&all_items, max_weight, &hyperparams, true);
    println!("");
    println!("Sac à dos construit avec l'algorithme génétique : ");
    println!("");
    genetic.show(&all_items);
}
