pub use crate::prelude::*;

/// Where the device was when the event happened, as its location services report it. Send it only after the person allows location access. Whop sets the location of the IP address itself.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EventInputDeviceLocation {
    /// The radius around the point, in meters, that holds the true position, as the device estimates it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub accuracy_meters: Option<f64>,
    /// Degrees north of the equator.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub latitude: f64,
    /// Degrees east of the prime meridian.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub longitude: f64,
}

impl EventInputDeviceLocation {
    pub fn builder() -> EventInputDeviceLocationBuilder {
        <EventInputDeviceLocationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EventInputDeviceLocationBuilder {
    accuracy_meters: Option<f64>,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

impl EventInputDeviceLocationBuilder {
    pub fn accuracy_meters(mut self, value: f64) -> Self {
        self.accuracy_meters = Some(value);
        self
    }

    pub fn latitude(mut self, value: f64) -> Self {
        self.latitude = Some(value);
        self
    }

    pub fn longitude(mut self, value: f64) -> Self {
        self.longitude = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EventInputDeviceLocation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`latitude`](EventInputDeviceLocationBuilder::latitude)
    /// - [`longitude`](EventInputDeviceLocationBuilder::longitude)
    pub fn build(self) -> Result<EventInputDeviceLocation, BuildError> {
        Ok(EventInputDeviceLocation {
            accuracy_meters: self.accuracy_meters,
            latitude: self
                .latitude
                .ok_or_else(|| BuildError::missing_field("latitude"))?,
            longitude: self
                .longitude
                .ok_or_else(|| BuildError::missing_field("longitude"))?,
        })
    }
}
