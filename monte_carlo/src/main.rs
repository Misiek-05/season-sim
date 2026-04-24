mod struct_file;
mod csv_reader;
mod functions;

use functions::{points, distribution_of_results, random_results};
use csv_reader::{result_csv_reader, fixture_csv_reader, team_csv_reader};
use struct_file::{ResultStruct, TeamStruct, FixtureStruct};
use std::error::Error;
use std::collections::HashMap;

use crate::struct_file::FinalResultsStruct;

fn main() -> Result<(), Box<dyn Error>> {
    let mut results: Vec<ResultStruct> = result_csv_reader()?;
    let mut fixtures: Vec<FixtureStruct> = fixture_csv_reader()?;
    let mut teams: HashMap<String, TeamStruct> = team_csv_reader()?;
    let mut N: i32 = 100000;
    let mut final_results: HashMap<String, FinalResultsStruct> = HashMap::new();  

    for (team_name, _team_struct) in &teams {
        let tmp = FinalResultsStruct {
            team_name: team_name.clone(),
            points: 0.0,
            goals_for: 0.0, 
            goals_against: 0.0
        };

        final_results.insert(team_name.clone(), tmp);
    }

    let distribution_of_results: HashMap<String, f32> = distribution_of_results(&results);
    for (score, prob) in &distribution_of_results {
        println!("{}, {}", score, prob);
    }
    
    for i in 1..N {
        let mut teams_clone = teams.clone();
        let mut results_clone = results.clone();

        random_results(&fixtures, &distribution_of_results, &mut results_clone);
        points(&mut teams_clone, &results_clone);

        
        let mut table: Vec<&TeamStruct> = Vec::new();
        for (_name, team) in &teams_clone {
            table.push(team);
        }
    
        table.sort_by(|a, b| b.points.cmp(&a.points).then_with(|| b.goal_diffrence().cmp(&a.goal_diffrence())));
        for (idx, team) in table.iter().enumerate() {
            let team_name = &team.team_name;
            if let Some(final_stats) = final_results.get_mut(team_name) {
                final_stats.points += team.points as f32;
                final_stats.goals_for += team.goals_for as f32;
                final_stats.goals_against += team.goals_against as f32;
            }
        }
    }

    for team in final_results.values_mut() {
        team.count_probability(N);
    }

    let mut table: Vec<&FinalResultsStruct> = final_results.values().collect();
    table.sort_by(|a, b| b.points.partial_cmp(&a.points).unwrap().then_with(|| b.goal_diffrence().partial_cmp(&a.goal_diffrence()).unwrap()));

    for (idx, team) in table.iter().enumerate() {
        print!("{}. {} - {:.2} points, {:.2} goal diffrence \n" , idx + 1, team.team_name, team.points, team.goal_diffrence());
    }

    Ok(())
}
