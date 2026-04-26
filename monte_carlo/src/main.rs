mod struct_file;
mod csv_reader;
mod csv_writer;
mod functions;


use functions::{points, distribution_of_results, random_results};
use csv_reader::{result_csv_reader, fixture_csv_reader, team_csv_reader};
use csv_writer::{final_data_csv_writer};
use struct_file::{ResultStruct, TeamStruct, FixtureStruct};

use std::error::Error;
use std::collections::HashMap;

use crate::struct_file::FinalResultsStruct;

fn main() -> Result<(), Box<dyn Error>> {
    let result_path: String = "results_ekstraklasa.csv".to_string();
    let result_distribution_path: String = "results_distribution.csv".to_string();
    let fixtures_path: String = "fixtures_ekstraklasa.csv".to_string();
    let teams_path: String = "teams_ekstraklasa.csv".to_string();
    const N: i32 = 100000;

    let results: Vec<ResultStruct> = result_csv_reader(result_path)?;
    let results_distribution: Vec<ResultStruct> = result_csv_reader(result_distribution_path)?;
    let fixtures: Vec<FixtureStruct> = fixture_csv_reader(fixtures_path)?;
    let teams: HashMap<String, TeamStruct> = team_csv_reader(teams_path)?;

    let mut final_results: HashMap<String, FinalResultsStruct> = HashMap::new();  
    let distribution_of_results: HashMap<String, f32> = distribution_of_results(&results_distribution);

    // for dist in &distribution_of_results {
    //     print!("{} - {:.4} \n", dist.0, dist.1);
    // }

    for (team_name, _team_struct) in &teams { 
        let tmp = FinalResultsStruct {
            team_name: team_name.clone(),
            points: 0.0,
            goals_for: 0.0, 
            goals_against: 0.0,
            champion: 0.0,
            placement: 0.0,
            top2: 0.0,
            top4: 0.0,
            top5: 0.0,
            relegation: 0.0
        };

        final_results.insert(team_name.clone(), tmp);
    }

    
    
    for i in 1..N {
        let mut teams_clone = teams.clone();
        let mut results_clone = results.clone();

        random_results(&fixtures, &distribution_of_results, &mut results_clone);
        points(&mut teams_clone, &results_clone);

        let mut table: Vec<&TeamStruct> = Vec::new();
        for (name, team) in &mut teams_clone {
            if name == "Lechia Gdańsk" {
                team.points -= 5;
            }

            table.push(team);
        }
        
        table.sort_by(|a, b| b.points.cmp(&a.points).then_with(|| b.goal_diffrence().cmp(&a.goal_diffrence())));
        
        for (idx, team) in table.iter().enumerate() {
            let team_name = &team.team_name;

            if let Some(final_stats) = final_results.get_mut(team_name) {
                final_stats.points = final_stats.points + team.points as f32;
                final_stats.goals_for += team.goals_for as f32;
                final_stats.goals_against += team.goals_against as f32;
                final_stats.placement = final_stats.placement + idx as f32 + 1.0 ;
                if idx == 0 { final_stats.champion += 1.0; }
                if idx < 2 { final_stats.top2 += 1.0; }
                if idx < 4 { final_stats.top4 += 1.0; }
                if idx < 5 { final_stats.top5 += 1.0; }
                if idx >= 15 { final_stats.relegation += 1.0; }
            }
        }
    }

    for team in final_results.values_mut() {
        team.count_probability(N);
    }

    let mut table: Vec<&FinalResultsStruct> = final_results.values().collect();
    table.sort_by(|a, b| b.points.partial_cmp(&a.points).unwrap().then_with(|| b.goal_diffrence().partial_cmp(&a.goal_diffrence()).unwrap()));

    for (idx, team) in table.iter().enumerate() {
        print!("{}. {} - {:.2} points, goal diffrence: {:.2}, \n average placement: {:.2}, \n champion: {:.2}% times, \n top2: {:.2}%, \n top4: {:.2}%, \n top5: {:.2}% \n relegation: {:.2}% \n",
            idx + 1, team.team_name, team.points, team.goal_diffrence(), team.placement, team.champion, team.top2, team.top4, team.top5, team.relegation );
    }

    let _ = final_data_csv_writer(&table);

    Ok(())
}
