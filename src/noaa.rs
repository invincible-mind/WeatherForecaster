extern crate serde;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct ForecastURLResponse {
    properties: ForecastURL,
}

#[derive(Deserialize, Debug)]
pub struct ForecastURL {
    #[serde(rename = "forecastHourly")]
    forecast_hourly: String,
}

#[derive(Deserialize, Debug)]
pub struct ForecastHourlyURLResponse {
    properties: ForecastPeriods,
}

#[derive(Deserialize, Debug)]
pub struct ForecastPeriods {
    periods: Vec<ForecastPeriod>,
}

#[derive(Deserialize, Debug, Ord, Eq, PartialOrd, PartialEq)]
pub struct ForecastPeriod {
    temperature: i64,
    #[serde(rename = "startTime")]
    start_time: String,
}

impl ForecastURLResponse {
    pub fn get_properties(&self) -> &ForecastURL {
        &self.properties
    }
}

impl ForecastURL {
    pub fn get_forecast_hourly_url(&self) -> &String {
        &self.forecast_hourly
    }
}

impl ForecastHourlyURLResponse {
    pub fn get_properties(&self) -> &ForecastPeriods {
        &self.properties
    }
}

impl ForecastPeriods {
    pub fn get_forecast_periods(&self) -> &Vec<ForecastPeriod> {
        &self.periods
    }
}

impl ForecastPeriod {
    pub fn get_temperature(&self) -> i64 {
        self.temperature
    }
    pub fn get_start_time(&self) -> &String {
        &self.start_time
    }
}
