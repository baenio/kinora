use serde::{Deserialize, Serialize};

use crate::id::PlaceId;

/// A place in the researcher's gazetteer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    pub id: PlaceId,
    pub name: String,
    pub region: String,
    pub country: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub notes: String,
}

impl Place {
    pub fn new(id: impl Into<String>, name: &str) -> Self {
        Self {
            id: id.into(),
            name: name.trim().to_string(),
            ..Self::default()
        }
    }

    pub fn display(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if !self.name.trim().is_empty() {
            parts.push(self.name.trim());
        }
        if !self.region.trim().is_empty() {
            parts.push(self.region.trim());
        }
        if !self.country.trim().is_empty() {
            parts.push(self.country.trim());
        }
        if parts.is_empty() {
            "(unknown place)".to_string()
        } else {
            parts.join(", ")
        }
    }

    pub fn short(&self) -> &str {
        if !self.name.trim().is_empty() {
            self.name.trim()
        } else if !self.region.trim().is_empty() {
            self.region.trim()
        } else {
            self.country.trim()
        }
    }

    pub fn has_coordinates(&self) -> bool {
        self.latitude.is_some() && self.longitude.is_some()
    }

    /// Parse "City, Region, Country" into a new place.
    pub fn parse(id: impl Into<String>, input: &str) -> Self {
        let parts: Vec<&str> = input.split(',').map(str::trim).collect();
        let mut place = Self::new(id, parts.first().copied().unwrap_or(""));
        if parts.len() > 1 {
            place.region = parts[1].to_string();
        }
        if parts.len() > 2 {
            place.country = parts[2..].join(", ");
        }
        place
    }
}
