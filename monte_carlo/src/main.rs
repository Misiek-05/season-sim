use std::fs::File;
use std::path::Path;
use csv::Reader;
use std::error::Error;

struct TeamStruct {
    team_name: String,
    points: i32,
    goals_for: i32,
    goals_against: i32
}

struct ResultStruct {
    home_team : String,
    away_team : String,
    home_goals : i32,
    away_goals : i32
}

struct FixtureStruct {
    home_team : String,
    away_team : String
}


fn main() -> Result<(), Box<dyn Error>> {
    let mut results: Vec<ResultStruct> = Vec::new();
    let mut teams: Vec<TeamStruct> = Vec::new();
    let mut fixtures: Vec<FixtureStruct> = Vec::new();

    let mut file_path = Path::new("teams.csv");
    let mut file = File::open(file_path)?;
    let mut reader = Reader::from_reader(file);

    for result in reader.records() {
        let record = result?;
        let team_name = record.get(0).unwrap_or_default();
        
        let team = TeamStruct {
            team_name: team_name.to_string(),
            points: 0,
            goals_for: 0,
            goals_against: 0
        };

        teams.push(team);
    }

    file_path = Path::new("results.csv");
    file = File::open(file_path)?;
    reader = Reader::from_reader(file);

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

    file_path = Path::new("fixtures.csv");
    file = File::open(file_path)?;
    reader = Reader::from_reader(file);


    for fixture in reader.records() {
        let record = fixture?;

        let home_team = record.get(0).unwrap_or_default();
        let away_team = record.get(1).unwrap_or_default();
        
        let fixture = FixtureStruct {
            home_team : home_team.to_string(),
            away_team : away_team.to_string(),
        };

        fixtures.push(fixture);
    }

    for team in teams {
        print!("Team {} \n", team.team_name)
    } 

    let mut i = 1;
    for result in results {
        print!("Result {}: Home Team: {}, Away Team: {}, Home Goals: {}, Away Goals: {} \n", 
            i, result.home_team, result.away_team, result.home_goals, result.away_goals);
        i += 1;
    }

    i = 1;
    for fixture in fixtures {
        print!("Result {}: Home Team: {}, Away Team: {} \n", 
            i, fixture.home_team, fixture.away_team);
        i += 1;
    }


    Ok(())
}
