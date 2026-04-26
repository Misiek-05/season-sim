#[derive(Clone)]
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

#[derive(Clone)]
pub struct ResultStruct {
    pub home_team : String,
    pub away_team : String,
    pub home_goals : i32,
    pub away_goals : i32
}

#[derive(Clone)]
pub struct FixtureStruct {
    pub home_team : String,
    pub away_team : String
}

#[derive(Clone)]
pub struct FinalResultsStruct {
    pub team_name: String,
    pub points: f32,
    pub goals_for: f32,
    pub goals_against: f32, 
    pub placement: f32,
    pub champion: f32,
    pub top2: f32,
    pub top4: f32,
    pub top5: f32,
    pub relegation: f32
}

impl FinalResultsStruct {
    pub fn count_probability(&mut self, N: i32) {
        self.points = self.points / N as f32;
        self.goals_for = self.goals_for / N as f32;
        self.goals_against = self.goals_against / N as f32;
        self.placement = self.placement / N as f32;
        self.champion = self.champion / N as f32;
        self.top2 = (self.top2 / N as f32) * 100.0;
        self.top4 = (self.top4 / N as f32) * 100.0;
        self.top5 = (self.top5 / N as f32) * 100.0;
        self.relegation = (self.relegation / N as f32) * 100.0;
    }

    pub fn goal_diffrence(&self) -> f32 {
        return self.goals_for - self.goals_against;
    }
}