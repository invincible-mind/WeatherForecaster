extern crate chrono;
use chrono::{Duration, Local};
use std::io;

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    println!("Enter an address within the United States, including town and zip code, excluding any punctuation.");
    println!("Example: 123 Main St Boston MA 02116");
    println!("Address: ");
    let mut address = String::new();

    io::stdin()
        .read_line(&mut address)
        .expect("Failed to read line");

    let address_trimmed = address.trim();
    let address_replaced = address_trimmed.replace(" ", "+");
    let coordinates = weather_application::get_coordinates(address_replaced).await?;
    let x = coordinates.0;
    let y = coordinates.1;

    let right_now = Local::now();
    let twelve_hours = right_now + Duration::hours(12);

    let noaa_url_handler = tokio::spawn(weather_application::noaa_hourly_avg_fetch(
        y.to_string(),
        x.to_string(),
        right_now,
        twelve_hours,
    ));
    let weatherapi_handler = tokio::spawn(weather_application::weatherapi_hourly_avg_fetch(
        y.to_string(),
        x.to_string(),
        right_now,
        twelve_hours,
    ));
    let open_meteo_handler = tokio::spawn(weather_application::open_meteo_hourly_avg_fetch(
        y.to_string(),
        x.to_string(),
        right_now,
        twelve_hours,
    ));
    let url_response_handler =
        tokio::join!(noaa_url_handler, weatherapi_handler, open_meteo_handler);

    let mut collected = [
        url_response_handler.0.unwrap().unwrap(),
        url_response_handler.1.unwrap().unwrap(),
        url_response_handler.2.unwrap().unwrap(),
    ];

    println!();

    collected.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = collected.get(1).unwrap();
    println!(
        "The median average temperature from the stations polled is {:.2}\u{00B0}F",
        median
    );

    Ok(())
}
