use crate::struct_file::{ResultStruct, TeamStruct, FixtureStruct};

use std::collections::HashMap;
use rand::RngExt;

pub fn points(teams: &mut HashMap<String, TeamStruct>, results: &Vec<ResultStruct>) {
    for result in results {
        let (home_pts, away_pts) = if result.home_goals > result.away_goals {
            (3, 0)
        } else if result.away_goals > result.home_goals {
            (0, 3)
        } else {
            (1, 1)
        };

        if let Some(home) = teams.get_mut(&result.home_team) {
            home.points += home_pts;
            home.goals_for += result.home_goals;
            home.goals_against += result.away_goals;
        }

        if let Some(away) = teams.get_mut(&result.away_team) {
            away.points += away_pts;
            away.goals_for += result.away_goals;
            away.goals_against += result.home_goals;
        }
    }
}

pub fn distribution_of_results(results: &Vec<ResultStruct>) -> HashMap<String, f32>{
    let mut distribution: HashMap<String, f32> = HashMap::new();
    let mut count_of_each_result: HashMap<String, i32> = HashMap::new();  
    let total_matches = results.len() as f32;

    for result in results {
        let home_goals = result.home_goals;
        let away_goals = result.away_goals;        
        
        let word = format!("{}:{}", home_goals, away_goals);
        
        *count_of_each_result.entry(word).or_insert(0) += 1;
    }

    for (score, count) in count_of_each_result {
        let probability: f32 = count as f32 / total_matches;
        distribution.insert(score, probability);
    }
    return distribution;
}

pub fn random_results(fixtures: &Vec<FixtureStruct>, distribution_of_results: &HashMap<String, f32>, results: &mut Vec<ResultStruct>) {
    let mut rng = rand::rng();

    for fixture in fixtures {
        let mut sum_of_probs = 0.0;
        let random_number: f32 = rng.random_range(0.0 .. 1.0);
        for (score, probability) in distribution_of_results {
            if random_number < sum_of_probs {
                let parts: Vec<&str> = score.split(':').collect();

                let result = ResultStruct {
                    home_team: fixture.home_team.clone(),
                    away_team: fixture.away_team.clone(),
                    home_goals : parts[0].parse().unwrap_or(0),
                    away_goals : parts[1].parse().unwrap_or(0)
                };

                //print!("{} {} {} \n", fixture.home_team, score, fixture.away_team);
                results.push(result);
                break;
            } else {
                sum_of_probs += probability;
            }

        }
    } 
}