use std::fs;

use env::{Environment, cartpole::CartPole, pcgrng::PCGRng};
use prog64::{
    interpretor::Machine,
    mutation::{Mutator, UniformMutation},
    progamme::Programme,
    selector::{Selector, Truncation},
    storage::{charger_generation, sauvegarder_generation},
};
use rand::SeedableRng;
use rand::rngs::StdRng;

fn mini_evolution(seed: u64) -> Vec<Programme> {
    let mut init_rng = StdRng::seed_from_u64(seed);
    let mut env_rng = PCGRng::seed(seed);
    let mut env = CartPole::default();
    let mut selection = Truncation { portion: 0.5 };
    let mut mutator = UniformMutation {
        taux: 0.1,
        rng: StdRng::seed_from_u64(seed),
    };

    let mut population = Vec::new();
    for i in 0..10 {
        population.push(Programme::new_random(&mut init_rng, i));
    }

    for curr_gen in 0..5 {
        for curr_prog in &mut population {
            env.reset(&mut env_rng);
            curr_prog.score = 0.;
            let mut machine = Machine {
                r: [0., 0., 0., 0.],
                i: [0., 0., 0., 0.],
            };
            let mut action = (env_rng.next_u32() % 4) as f32;
            loop {
                let (curr_state, reward, done) = env.step(action, &mut env_rng);
                machine.i = curr_state;
                machine.executer_programme(curr_prog);
                action = machine.r[0];
                curr_prog.score += reward;
                if done {
                    break;
                }
            }
        }

        if curr_gen < 4 {
            let selected = selection.select(&mut population).unwrap();
            let nb_elites = selected.len();
            for (i, prog) in selected.iter().enumerate() {
                population[i] = prog.clone();
            }
            for i in nb_elites..population.len() {
                let mut clone = population[i % nb_elites].clone();
                mutator.mutate(&mut clone).unwrap();
                clone.last_gen = curr_gen;
                population[i] = clone;
            }
        }
    }

    population
}

#[test]
fn test_integration_pipeline_complet_et_storage() {
    let chemin = "test_integration_tmp.json";
    let pop = mini_evolution(42);

    assert_eq!(pop.len(), 10);
    for p in &pop {
        assert!(p.score > 0.0);
    }

    sauvegarder_generation(&pop, chemin).unwrap();
    let pop_chargee = charger_generation(chemin).unwrap();
    let _ = fs::remove_file(chemin);

    assert_eq!(pop.len(), pop_chargee.len());
    for (p1, p2) in pop.iter().zip(pop_chargee.iter()) {
        assert_eq!(p1.nom, p2.nom);
        assert_eq!(p1.prog64, p2.prog64);
        assert_eq!(p1.score, p2.score);
    }
}

#[test]
fn test_integration_determinisme() {
    let pop1 = mini_evolution(123);
    let pop2 = mini_evolution(123);

    for (p1, p2) in pop1.iter().zip(pop2.iter()) {
        assert_eq!(p1.prog64, p2.prog64);
        assert_eq!(p1.score, p2.score);
    }
}
