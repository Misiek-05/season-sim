use crate::struct_file::{ResultStruct, TeamStruct, FixtureStruct};

use std::error::Error;
use std::collections::HashMap;

pub fn starting_points(teams: &mut HashMap<String, TeamStruct>, results: Vec<ResultStruct>) {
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

        // Modyfikujemy drużynę gości (osobny blok, brak konfliktu referencji)
        if let Some(away) = teams.get_mut(&result.away_team) {
            away.points += away_pts;
            away.goals_for += result.away_goals;
            away.goals_against += result.home_goals;
        }

    }

}