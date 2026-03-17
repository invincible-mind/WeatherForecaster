extern crate serde;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct ForecastHours {
    hourly: ForecastHour,
}

#[derive(Deserialize, Debug)]
pub struct ForecastHour {
    time: Vec<String>,
    temperature_2m: Vec<f64>,
}

impl ForecastHours {
    pub fn get_forecast_hourly(&self) -> &ForecastHour {
        &self.hourly
    }
}

impl ForecastHour {
    pub fn get_time_temperature_pairs(&self) -> Vec<(String, f64)> {
        self.time
            .iter()
            .cloned()
            .zip(self.temperature_2m.iter().cloned())
            .collect()
    }
}
