extern crate chrono;
extern crate reqwest;
extern crate serde;
use chrono::{DateTime, Local};
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Forecast {
    forecast: ForecastDays,
}

#[derive(Deserialize, Debug)]
pub struct ForecastDays {
    #[serde(rename = "forecastday")]
    forecast_day: Vec<ForecastDay>,
}

#[derive(Deserialize, Debug)]
pub struct ForecastDay {
    hour: Vec<ForecastHour>,
}

#[derive(Deserialize, Debug)]
pub struct ForecastHour {
    time_epoch: u64,
    temp_f: f64,
}

impl Forecast {
    pub fn get_forecast(&self) -> &ForecastDays {
        &self.forecast
    }
}

impl ForecastDays {
    pub fn get_forecast_day(&self) -> &Vec<ForecastDay> {
        &self.forecast_day
    }
}

impl ForecastDay {
    pub fn get_forecast_hours(&self) -> &Vec<ForecastHour> {
        &self.hour
    }
}

impl ForecastHour {
    pub fn get_time(&self) -> DateTime<Local> {
        let time_utc =
            DateTime::from_timestamp(self.time_epoch as i64, 0).expect("invalid timestamp");
        let time_local: DateTime<Local> = time_utc.with_timezone(&Local);
        time_local
    }

    pub fn get_temp_f(&self) -> f64 {
        self.temp_f
    }
}
