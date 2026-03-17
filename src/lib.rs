//! A simple async weather application that polls various weather API endpoints
//!
//! author: Ashton Gabbeitt
//! date: 5/5/25
//!
//! created for CIS-4710 at VTSU

extern crate chrono;
extern crate reqwest;
extern crate serde;
use chrono::{DateTime, Local};
use reqwest::Error;
mod noaa;
use noaa::*;
mod weatherapi;
use weatherapi::*;
mod open_meteo;
use geocode::*;
mod geocode;

/// Gets the GPS coordinates (lat, long) for a given address string from the US Census.
///
/// ### Parameters
/// - address_string: the string containing the address, (contents separated by +)
///
/// ### Returns
/// - Ok((f64, f64)) containing the address GPS coordinates
/// - Err(_) if there was a problem returning the GPS coordinates
///
/// # Examples
///
/// ```
/// use weather_application::*;
/// #[tokio::main]
/// async fn main() {
///   let address = String::from("131+killington+ave+rutland+vt+05701");
///   let coords = get_coordinates(address).await;
///   assert_eq!(coords.unwrap(), (-72.959221277177, 43.607017171749));
/// }
/// ```
pub async fn get_coordinates(address_string: String) -> Result<(f64, f64), Error> {
    let request_url = format!("https://geocoding.geo.census.gov/geocoder/locations/onelineaddress?address={}&benchmark=4&format=json", address_string);
    let client = reqwest::Client::new();
    let response = client.get(request_url).send().await?;
    match response.error_for_status() {
        Ok(result) => {
            let url_response: AddressResult = result.json().await?;
            let coords = url_response
                .get_result()
                .get_matches()
                .first()
                .expect("Failed to get matches")
                .get_coordinates();
            Ok((coords.get_x(), coords.get_y()))
        }
        Err(e) => Err(e),
    }
}

/// Gets from the NOAA the average temperature over a period of time for the given GPS coordinates.
/// The period of time should start at a time earlier than the current, and should not have an end time more than 27 hours after the 00:00 time of the current date.
///
/// ### Parameters
/// - lat: the string containing the address latitude coordinate
/// - long: the string containing the address longitude coordinate
/// - in_time: the local time to start the time window
/// - end_time: the local time to end the time window
///
/// ### Returns
/// - Ok((f64)) containing the average temperature for the window
/// - Err(_) if there was a problem returning the GPS coordinates
///
/// # Examples
///
/// ```
/// use weather_application::*;
/// extern crate chrono;
/// use chrono::{Local, Duration};
/// use tokio_test::assert_ok;
///
/// #[tokio::main]
/// async fn main() {
///   let x = -72.959221277177;
///   let y = 43.607017171749;
///   let right_now =  Local::now();
///   let twelve_hours = right_now + Duration::hours(12);
///   let result = noaa_hourly_avg_fetch(y.to_string(), x.to_string(), right_now, twelve_hours).await;
///   assert_ok!(result);
/// }
/// ```
pub async fn noaa_hourly_avg_fetch(
    lat: String,
    long: String,
    in_time: DateTime<Local>,
    end_time: DateTime<Local>,
) -> Result<f64, Error> {
    let request_url = format!("https://api.weather.gov/points/{lat},{long}");
    let client = reqwest::Client::new();
    let response = client
        .get(request_url)
        .header("User-Agent", "weather-rust-app (akg07060@vermontstate.edu)")
        .send()
        .await?;
    match response.error_for_status() {
        Ok(r1) => {
            let url_response: ForecastURLResponse = r1.json().await?;
            let request_url2 = url_response
                .get_properties()
                .get_forecast_hourly_url()
                .to_string();
            let response2 = client
                .get(request_url2)
                .header("User-Agent", "weather-rust-app (akg07060@vermontstate.edu)")
                .send()
                .await?;
            match response2.error_for_status() {
                Ok(r2) => {
                    let url_response2: ForecastHourlyURLResponse = r2.json().await?;
                    let elapsed_hours: Vec<&ForecastPeriod> = url_response2
                        .get_properties()
                        .get_forecast_periods()
                        .iter()
                        .filter(move |&x| {
                            x.get_start_time().parse::<DateTime<Local>>().unwrap() >= in_time
                                && x.get_start_time().parse::<DateTime<Local>>().unwrap()
                                    <= end_time
                        })
                        .collect();
                    let avg = elapsed_hours
                        .iter()
                        .map(|x| x.get_temperature())
                        .sum::<i64>() as f64
                        / 12.0;

                    Ok(avg)
                }
                Err(e) => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}

/// Gets from WeatherAPI.com the average temperature over a period of time for the given GPS coordinates.
/// The period of time should start at a time earlier than the current, and should not have an end time more than 27 hours after the 00:00 time of the current date.
///
/// ### Parameters
/// - lat: the string containing the address latitude coordinate
/// - long: the string containing the address longitude coordinate
/// - in_time: the local time to start the time window
/// - end_time: the local time to end the time window
///
/// ### Returns
/// - Ok((f64)) containing the average temperature for the window
/// - Err(_) if there was a problem returning the GPS coordinates
///
/// # Examples
///
/// ```
/// use weather_application::*;
/// extern crate chrono;
/// use chrono::{Local, Duration};
/// use tokio_test::assert_ok;
///
/// #[tokio::main]
/// async fn main() {
///   let x = -72.959221277177;
///   let y = 43.607017171749;
///   let right_now =  Local::now();
///   let twelve_hours = right_now + Duration::hours(12);
///   let result = weatherapi_hourly_avg_fetch(y.to_string(), x.to_string(), right_now, twelve_hours).await;
///   assert_ok!(result);
/// }
/// ```
pub async fn weatherapi_hourly_avg_fetch(
    lat: String,
    long: String,
    in_time: DateTime<Local>,
    end_time: DateTime<Local>,
) -> Result<f64, Error> {
    let request_url = format!("http://api.weatherapi.com/v1/forecast.json?key=c751b09d59ef455082b164352251804&q={lat}, {long}&days=2&aqi=no&alerts=no");
    let client = reqwest::Client::new();
    let response = client.get(request_url).send().await?;
    match response.error_for_status() {
        Ok(result) => {
            let url_response: Forecast = result.json().await?;
            let elapsed_hours: Vec<&weatherapi::ForecastHour> = url_response
                .get_forecast()
                .get_forecast_day()
                .iter()
                .flat_map(|x| {
                    x.get_forecast_hours()
                        .iter()
                        .filter(move |x| x.get_time() >= in_time && x.get_time() <= end_time)
                })
                .collect();
            let avg = elapsed_hours.iter().map(|x| x.get_temp_f()).sum::<f64>() / 12.0;
            Ok(avg)
        }
        Err(e) => Err(e),
    }
}

/// Gets from Open-Meteo.com the average temperature over a period of time for the given GPS coordinates.
/// The period of time should start at a time earlier than the current, and should not have an end time more than 27 hours after the 00:00 time of the current date.
///
/// ### Parameters
/// - lat: the string containing the address latitude coordinate
/// - long: the string containing the address longitude coordinate
/// - in_time: the local time to start the time window
/// - end_time: the local time to end the time window
///
/// ### Returns
/// - Ok((f64)) containing the average temperature for the window
/// - Err(_) if there was a problem returning the GPS coordinates
///
/// # Examples
///
/// ```
/// use weather_application::*;
/// extern crate chrono;
/// use chrono::{Local, Duration};
/// use tokio_test::assert_ok;
///
/// #[tokio::main]
/// async fn main() {
///   let x = -72.959221277177;
///   let y = 43.607017171749;
///   let right_now =  Local::now();
///   let twelve_hours = right_now + Duration::hours(12);
///   let result = open_meteo_hourly_avg_fetch(y.to_string(), x.to_string(), right_now, twelve_hours).await;
///   assert_ok!(result);
/// }
/// ```
pub async fn open_meteo_hourly_avg_fetch(
    lat: String,
    long: String,
    in_time: DateTime<Local>,
    end_time: DateTime<Local>,
) -> Result<f64, Error> {
    let request_url = format!("https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={long}&daily=temperature_2m_max,temperature_2m_min&hourly=temperature_2m&timezone=auto&forecast_days=3&temperature_unit=fahrenheit");
    let client = reqwest::Client::new();
    let response = client.get(request_url).send().await?;
    match response.error_for_status() {
        Ok(result) => {
            let url_response: open_meteo::ForecastHours = result.json().await?;
            let pairs = url_response
                .get_forecast_hourly()
                .get_time_temperature_pairs();
            let elapsed_hours: Vec<(String, f64)> = pairs
                .iter()
                .filter(move |(x, _y)| {
                    let z = format!("{x}:00.0-04:00");
                    z.parse::<DateTime<Local>>().unwrap() >= in_time
                        && z.parse::<DateTime<Local>>().unwrap() <= end_time
                })
                .cloned()
                .collect();
            let avg = elapsed_hours.iter().map(|(_x, y)| y).sum::<f64>() / 12.0;

            Ok(avg)
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate chrono;
    use chrono::{Duration, Local};
    use tokio_test::assert_ok;

    #[tokio::test]
    async fn get_coords() {
        let address = String::from("131+killington+ave+rutland+vt+05701");
        let coords = get_coordinates(address).await;
        assert_eq!(coords.unwrap(), (-72.959221277177, 43.607017171749));
    }

    #[tokio::test]
    async fn get_noaa() {
        let x = -72.959221277177;
        let y = 43.607017171749;
        let right_now = Local::now();
        let twelve_hours = right_now + Duration::hours(12);
        let result =
            noaa_hourly_avg_fetch(y.to_string(), x.to_string(), right_now, twelve_hours).await;
        assert_ok!(result);
    }

    #[tokio::test]
    async fn get_weather_api() {
        let x = -72.959221277177;
        let y = 43.607017171749;
        let right_now = Local::now();
        let twelve_hours = right_now + Duration::hours(12);
        let result =
            weatherapi_hourly_avg_fetch(y.to_string(), x.to_string(), right_now, twelve_hours)
                .await;
        assert_ok!(result);
    }

    #[tokio::test]
    async fn get_open_meteo() {
        let x = -72.959221277177;
        let y = 43.607017171749;
        let right_now = Local::now();
        let twelve_hours = right_now + Duration::hours(12);
        let result =
            open_meteo_hourly_avg_fetch(y.to_string(), x.to_string(), right_now, twelve_hours)
                .await;
        assert_ok!(result);
    }
}
