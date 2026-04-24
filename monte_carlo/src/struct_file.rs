pub struct TeamStruct {
    pub team_name: String,
    pub points: i32,
    pub goals_for: i32,
    pub goals_against: i32
}

impl TeamStruct {
    pub fn goal_diffrence(&self) -> i32 {
        return self.goals_for - self.goals_against;
    }
}

pub struct ResultStruct {
    pub home_team : String,
    pub away_team : String,
    pub home_goals : i32,
    pub away_goals : i32
}

pub struct FixtureStruct {
    pub home_team : String,
    pub away_team : String
}