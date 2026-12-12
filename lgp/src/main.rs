use std::thread;
use std::time::SystemTime;

use env::{Environment, cartpole::CartPole, pcgrng::PCGRng};
use ordered_float::OrderedFloat;
use rand::rngs::StdRng;
use rand::{SeedableRng, TryRng};

use crate::{
    interpretor::Machine,
    mutation::{Mutator, UniformMutation},
    progamme::Programme,
    selector::{Selector, Truncation},
};

pub mod interpretor;
pub mod mutation;
pub mod progamme;
pub mod selector;
pub mod storage;

//Nombre de générations
const NB_GENERATIONS: usize = 10;
//Nombre de la population
const NB_POPULATION: usize = 10;
//SEED utilisé pour le RNG, seed=0 => on prends le system::now comme base
const SEED: u64 = 0;
//Le nombre de threads ainsi que le traitement par chunks du multi-threading
const NB_THREADS: usize = 10;
const THREAD_PROG_CHUNKS: usize = NB_POPULATION / NB_THREADS;

fn prog_action(curr_prog: &mut Programme, mut rng: &mut PCGRng) {
    let mut env = CartPole::default();
    env.reset(&mut rng);
    let mut total_reward = 0.0;

    //Reset the score of the program between generations
    curr_prog.score = 0.;

    //Init the machine (that hold the registers) and the program
    let mut machine = Machine {
        r: [0., 0., 0., 0.],
        i: [0., 0., 0., 0.],
    };

    //The first action is random
    let mut action: f32 = (rng.next_u32() % 4) as f32;
    loop {
        let (curr_state, reward, done) = env.step(action, &mut rng);

        machine.i = curr_state; //Copy the inputs
        machine.executer_programme(curr_prog);

        action = machine.r[0];

        total_reward += reward;
        if done {
            break;
        }
    }

    curr_prog.score += total_reward;
}

fn run_evolution(seed: u64) -> [Programme; NB_POPULATION] {
    let mut init_rng = StdRng::seed_from_u64(seed);

    //Init the population
    let mut population: [Programme; NB_POPULATION] =
        std::array::from_fn(|i| Programme::new_random(&mut init_rng, i));

    //Select the method of selection & mutation
    let mut selection_method = Truncation { portion: 0.5 };
    let mut mutator = UniformMutation {
        taux: 0.1,
        rng: StdRng::seed_from_u64(SEED),
    };

    //Init the env and the cart
    let mut rng: PCGRng = PCGRng::seed(SEED);

    //Todo: 2 boulces NB_GEN * NB_POP
    for curr_gen in 0..NB_GENERATIONS {
        //Evolution is Action -> Selection -> Mutation (repopulation) -> .

        //ACTION: One generation loop

        //Divide in chunks the programms and associates for each of them an rng value

        //get the rand values
        // population.len().div_ceil(THREAD_PROG_CHUNKS) is for not forgetting the reminder
        let chunk_rand_state: Vec<u64> = (0..population.len().div_ceil(THREAD_PROG_CHUNKS))
            .map(|_| rng.try_next_u64().unwrap())
            .collect();

        //Create scope threads
        thread::scope(|s| {
            for (tid, (chunk, initstate)) in population
                .chunks_mut(THREAD_PROG_CHUNKS) //Divide the population in rand value
                .zip(chunk_rand_state) //Add the u64 rand state
                .enumerate()
            //Add the tid
            {
                //Spawn the thread
                s.spawn(move || {
                    let mut local_rng = PCGRng::srandom_r(initstate, tid as u64);

                    for curr_prog in chunk {
                        prog_action(curr_prog, &mut local_rng);
                    }
                });
            }
        });

        if curr_gen == NB_GENERATIONS - 1 {
            continue;
        }

        //SELECTION
        let selected = match selection_method.select(&mut population) {
            Ok(pop_select) => pop_select,
            Err(error) => panic!("Problem selecting the population: {:?}", error),
        };
        //REPOPULATION / MUTATION
        let nb_pop_after_select = selected.len();

        //Copy the bests programs
        for i in 0..nb_pop_after_select {
            population[i] = selected[i % nb_pop_after_select].clone();
        }

        //Mutate the best of the best
        for i in nb_pop_after_select..NB_POPULATION {
            let mut clone = population[i % nb_pop_after_select].clone();
            mutator.mutate(&mut clone).unwrap();
            clone.last_gen = curr_gen;
            population[i] = clone;
        }
    }

    //Sort the population
    population.sort_by_key(|p| OrderedFloat(p.score));
    population.reverse();

    //Save
    storage::sauvegarder_generation(&population[..], "derniere_generation.json")
        .expect("Erreur lors de la sauvegarde");

    //Print the 10 bests
    for item in population.iter().take(10) {
        println!("{}", item);
    }
    population
}

fn main() {
    if SEED != 0 {
        run_evolution(SEED);
        return;
    }

    //SEED == 0, lets take UNIX epoch as seed
    let now = SystemTime::now();

    match now.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(elapsed) => {
            run_evolution(elapsed.as_secs());
        }
        Err(e) => {
            // the system clock went backwards!
            println!("Great Scott! {e:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_determinism() {
        let pop1 = run_evolution(1);
        let pop2 = run_evolution(1);

        for (p1, p2) in pop1.iter().zip(pop2.iter()) {
            //assert_eq!(p1.nom, p2.nom); //The name is NOT Deterministic
            assert_eq!(p1.prog64, p2.prog64);
            assert_eq!(p1.score, p2.score);
        }
    }
}
