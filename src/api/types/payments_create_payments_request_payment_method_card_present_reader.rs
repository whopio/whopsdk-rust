pub use crate::prelude::*;

/// The reader that collects the payment. Use `tap_to_pay` for the phone or tablet itself. Use `bluetooth_reader` for a card reader paired over Bluetooth. Use `smart_reader` for an internet-connected reader paired with a code. Omit it when the point of sale doesn't know.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreatePaymentsRequestPaymentMethodCardPresentReader {
    TapToPay,
    BluetoothReader,
    SmartReader,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreatePaymentsRequestPaymentMethodCardPresentReader {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TapToPay => serializer.serialize_str("tap_to_pay"),
            Self::BluetoothReader => serializer.serialize_str("bluetooth_reader"),
            Self::SmartReader => serializer.serialize_str("smart_reader"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreatePaymentsRequestPaymentMethodCardPresentReader {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "tap_to_pay" => Ok(Self::TapToPay),
            "bluetooth_reader" => Ok(Self::BluetoothReader),
            "smart_reader" => Ok(Self::SmartReader),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreatePaymentsRequestPaymentMethodCardPresentReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TapToPay => write!(f, "tap_to_pay"),
            Self::BluetoothReader => write!(f, "bluetooth_reader"),
            Self::SmartReader => write!(f, "smart_reader"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
