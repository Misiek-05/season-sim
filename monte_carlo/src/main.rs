mod struct_file;
mod csv_reader;
mod functions;

use functions::{starting_points};
use csv_reader::{result_csv_reader, fixture_csv_reader, team_csv_reader};
use struct_file::{ResultStruct, TeamStruct, FixtureStruct};
use std::error::Error;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn Error>> {
    let mut results: Vec<ResultStruct> = result_csv_reader()?;
    let mut fixtures: Vec<FixtureStruct> = fixture_csv_reader()?;
    let mut teams: HashMap<String, TeamStruct> = team_csv_reader()?;

    for (i, team) in teams.iter().enumerate() {
        print!("{}. {} \n", i + 1, team.0);
    } 

    for (i, result) in results.iter().enumerate() {
        print!("Result {}: Home Team: {}, Away Team: {}, Home Goals: {}, Away Goals: {} \n", 
            i + 1, result.home_team, result.away_team, result.home_goals, result.away_goals);
    }

    for (i, fixture) in fixtures.iter().enumerate() {
        print!("Fixture {}: Home Team: {}, Away Team: {} \n", 
            i + 1, fixture.home_team, fixture.away_team);
    }

    starting_points(&mut teams, results);
    let mut table: Vec<&TeamStruct> = Vec::new();
    for (_name, team) in &teams {
        table.push(team);
    }

    table.sort_by(|a, b| b.points.cmp(&a.points).then_with(|| b.goal_diffrence().cmp(&a.goal_diffrence())));
    for (idx, team) in table.iter().enumerate() {
        print!("{}. {} - {} points, {} goal diffrence \n" , idx + 1, team.team_name, team.points, team.goal_diffrence());
    }
    



    Ok(())
}
