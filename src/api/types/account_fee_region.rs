pub use crate::prelude::*;

/// The region `percentage` and `fixed` describe: where a payment is processed, or where a payout is sent. `null` when they apply in every region.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AccountFeeRegion {
    Usa,
    Eu,
    Ca,
    Uk,
    Au,
    Co,
    Mx,
    Ke,
    Cl,
    Pe,
    Ar,
    Cr,
    Gt,
    Uy,
    Br,
    Ph,
    Ng,
    My,
    Do,
    Sv,
    Hn,
    Ec,
    Py,
    Bo,
    Za,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AccountFeeRegion {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Usa => serializer.serialize_str("usa"),
            Self::Eu => serializer.serialize_str("eu"),
            Self::Ca => serializer.serialize_str("ca"),
            Self::Uk => serializer.serialize_str("uk"),
            Self::Au => serializer.serialize_str("au"),
            Self::Co => serializer.serialize_str("co"),
            Self::Mx => serializer.serialize_str("mx"),
            Self::Ke => serializer.serialize_str("ke"),
            Self::Cl => serializer.serialize_str("cl"),
            Self::Pe => serializer.serialize_str("pe"),
            Self::Ar => serializer.serialize_str("ar"),
            Self::Cr => serializer.serialize_str("cr"),
            Self::Gt => serializer.serialize_str("gt"),
            Self::Uy => serializer.serialize_str("uy"),
            Self::Br => serializer.serialize_str("br"),
            Self::Ph => serializer.serialize_str("ph"),
            Self::Ng => serializer.serialize_str("ng"),
            Self::My => serializer.serialize_str("my"),
            Self::Do => serializer.serialize_str("do"),
            Self::Sv => serializer.serialize_str("sv"),
            Self::Hn => serializer.serialize_str("hn"),
            Self::Ec => serializer.serialize_str("ec"),
            Self::Py => serializer.serialize_str("py"),
            Self::Bo => serializer.serialize_str("bo"),
            Self::Za => serializer.serialize_str("za"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AccountFeeRegion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "usa" => Ok(Self::Usa),
            "eu" => Ok(Self::Eu),
            "ca" => Ok(Self::Ca),
            "uk" => Ok(Self::Uk),
            "au" => Ok(Self::Au),
            "co" => Ok(Self::Co),
            "mx" => Ok(Self::Mx),
            "ke" => Ok(Self::Ke),
            "cl" => Ok(Self::Cl),
            "pe" => Ok(Self::Pe),
            "ar" => Ok(Self::Ar),
            "cr" => Ok(Self::Cr),
            "gt" => Ok(Self::Gt),
            "uy" => Ok(Self::Uy),
            "br" => Ok(Self::Br),
            "ph" => Ok(Self::Ph),
            "ng" => Ok(Self::Ng),
            "my" => Ok(Self::My),
            "do" => Ok(Self::Do),
            "sv" => Ok(Self::Sv),
            "hn" => Ok(Self::Hn),
            "ec" => Ok(Self::Ec),
            "py" => Ok(Self::Py),
            "bo" => Ok(Self::Bo),
            "za" => Ok(Self::Za),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AccountFeeRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usa => write!(f, "usa"),
            Self::Eu => write!(f, "eu"),
            Self::Ca => write!(f, "ca"),
            Self::Uk => write!(f, "uk"),
            Self::Au => write!(f, "au"),
            Self::Co => write!(f, "co"),
            Self::Mx => write!(f, "mx"),
            Self::Ke => write!(f, "ke"),
            Self::Cl => write!(f, "cl"),
            Self::Pe => write!(f, "pe"),
            Self::Ar => write!(f, "ar"),
            Self::Cr => write!(f, "cr"),
            Self::Gt => write!(f, "gt"),
            Self::Uy => write!(f, "uy"),
            Self::Br => write!(f, "br"),
            Self::Ph => write!(f, "ph"),
            Self::Ng => write!(f, "ng"),
            Self::My => write!(f, "my"),
            Self::Do => write!(f, "do"),
            Self::Sv => write!(f, "sv"),
            Self::Hn => write!(f, "hn"),
            Self::Ec => write!(f, "ec"),
            Self::Py => write!(f, "py"),
            Self::Bo => write!(f, "bo"),
            Self::Za => write!(f, "za"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
