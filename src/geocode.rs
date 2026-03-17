extern crate serde;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct AddressResult {
    result: AddressMatches,
}

#[derive(Deserialize, Debug)]
pub struct AddressMatches {
    #[serde(rename = "addressMatches")]
    address_matches: Vec<AddressMatch>,
}

#[derive(Deserialize, Debug)]
pub struct AddressMatch {
    coordinates: Coordinates,
}

#[derive(Deserialize, Debug)]
pub struct Coordinates {
    x: f64,
    y: f64,
}

impl AddressResult {
    pub fn get_result(&self) -> &AddressMatches {
        &self.result
    }
}

impl AddressMatches {
    pub fn get_matches(&self) -> &Vec<AddressMatch> {
        &self.address_matches
    }
}

impl AddressMatch {
    pub fn get_coordinates(&self) -> &Coordinates {
        &self.coordinates
    }
}

impl Coordinates {
    pub fn get_x(&self) -> f64 {
        self.x
    }

    pub fn get_y(&self) -> f64 {
        self.y
    }
}
