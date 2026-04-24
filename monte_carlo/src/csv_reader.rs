use crate::struct_file::{ResultStruct, TeamStruct, FixtureStruct};

use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use csv::Reader;
use std::error::Error;

pub fn result_csv_reader() -> Result<Vec<ResultStruct>, Box<dyn Error>> {
    let mut results: Vec<ResultStruct> = Vec::new();
    let file_path = Path::new("results_premier_league.csv");
    let file = File::open(file_path)?;
    let mut reader = Reader::from_reader(file);

    for result in reader.records() {
        let record = result?;

        let home_team = record.get(0).unwrap_or_default();
        let away_team = record.get(1).unwrap_or_default();
        let home_goals = record.get(2).unwrap_or_default();
        let away_goals = record.get(3).unwrap_or_default();
        
        let home_goals_parsed: i32 = home_goals.parse().unwrap_or(0);
        let away_goals_parsed: i32 = away_goals.parse().unwrap_or(0);

        let result_of_match = ResultStruct {
            home_team : home_team.to_string(),
            away_team : away_team.to_string(),
            home_goals : home_goals_parsed,
            away_goals : away_goals_parsed
        };

        results.push(result_of_match);
    }

    Ok(results)
}

pub fn fixture_csv_reader() -> Result<Vec<FixtureStruct>, Box<dyn Error>> {
    let mut fixtures: Vec<FixtureStruct> = Vec::new();
    let file_path = Path::new("fixtures_premier_league.csv");
    let file = File::open(file_path)?;
    let mut reader = Reader::from_reader(file);

    for fixture in reader.records() {
        let record = fixture?;

        let home_team = record.get(0).unwrap_or_default();
        let away_team = record.get(1).unwrap_or_default();

        let fixture_of_match = FixtureStruct {
            home_team : home_team.to_string(),
            away_team : away_team.to_string()
        };

        fixtures.push(fixture_of_match);
    }

    Ok(fixtures)
}

pub fn team_csv_reader() -> Result<HashMap<String, TeamStruct>, Box<dyn Error>> {
    let mut teams: HashMap<String, TeamStruct> = HashMap::new();
    let file_path = Path::new("teams_premier_league.csv");
    let file = File::open(file_path)?;
    let mut reader = Reader::from_reader(file);

    for team_name in reader.records() {
        let record = team_name?;
        let team_name = record.get(0).unwrap_or_default();
        
        let tmp = TeamStruct {
            team_name: team_name.to_string(),
            points: 0,
            goals_for: 0,
            goals_against: 0
        };

        teams.insert(team_name.to_string(),tmp);
    }

    Ok(teams)
}