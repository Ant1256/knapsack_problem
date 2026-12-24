use std::ops::Bound::*;
use std::ops::RangeBounds;

use rand::{RngExt, seq::SliceRandom};
use rand::rngs::ThreadRng;
use rand::distr::uniform::{SampleUniform, SampleRange};

// use rand::* ?

use num_traits::identities::Zero;

pub trait RandomGenStrategy {
    fn random_range<T: SampleUniform + Zero + Copy, R: SampleRange<T> + RangeBounds<T>>(&mut self, plage: R) -> T;

    fn shuffle<T: Clone>(&mut self, the_vec: &Vec<T>) -> Vec<T>;
}

pub struct UniformGenStrategy {
    pub rng: ThreadRng,
}

impl RandomGenStrategy for UniformGenStrategy {
    fn random_range<T: SampleUniform, R: SampleRange<T> + RangeBounds<T>>(&mut self, plage: R) -> T {
        self.rng.random_range(plage)
    }

    fn shuffle<T: Clone>(&mut self, the_vec: &Vec<T>) -> Vec<T> {
        let mut the_clone = the_vec.clone();
        the_clone.shuffle(&mut self.rng);
        the_clone
    }
}

impl UniformGenStrategy {
    pub fn new() -> Self {
        Self {
            rng: rand::rng(),
        }
    }
}

pub struct TestGenStrategy {}

impl RandomGenStrategy for TestGenStrategy {
    fn random_range<T: SampleUniform + Zero + Copy, R: SampleRange<T> + RangeBounds<T>>(&mut self, plage: R) -> T {
        match plage.start_bound() {
            Unbounded => T::zero(),
            Included(res) => *res,
            Excluded(_) => T::zero(),
        }
    }

    fn shuffle<T: Clone>(&mut self, the_vec: &Vec<T>) -> Vec<T> {
        the_vec.clone()
    }
}

impl TestGenStrategy {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self {}
    }
}
