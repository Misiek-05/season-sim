use crate::struct_file::{FinalResultsStruct};

use csv::Writer;
use std::error::Error;

pub fn final_data_csv_writer(table: &Vec<&FinalResultsStruct>) -> Result<(), Box<dyn Error>> {
    let mut wtr = Writer::from_path("results.csv")?;
    wtr.write_record(&["team_name", "points", "goals_for", "goals_against", "placement", "champion", "top2", "top4", "top5", "relegation"])?;
    for team in table {
        let team_name = &team.team_name;
        let points = &team.points.to_string();
        let goals_for = &team.goals_for.to_string();
        let goals_against = &team.goals_against.to_string();
        let placement = &team.placement.to_string();
        let champion = &team.champion.to_string();
        let top2 = &team.top2.to_string();
        let top4 = &team.top4.to_string();
        let top5 = &team.top5.to_string();
        let relegation = &team.relegation.to_string();
        wtr.write_record(&[team_name, points, goals_for, goals_against, placement, champion, top2, top4, top5, relegation])?;
    }

    wtr.flush()?;
    Ok(())
}