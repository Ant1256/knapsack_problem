mod knapsack;
mod greedy_approximation;
mod evolutionary;

use self::knapsack::{Knapsack, Item, ItemGenerator, IdGenerator};
use self::greedy_approximation::greedy_approximation;
use self::evolutionary::{Hyperparameters, genetic_algorithm};

fn main() {
    // Items generated
    let max_value: u32 = 200;
    let max_weight: u32 = 2000;
    let mut the_id_gen = IdGenerator::new();
    let mut all_items: Vec<Item> = ItemGenerator::generate(&mut the_id_gen, 30, max_value, max_weight, 5, 10);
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
