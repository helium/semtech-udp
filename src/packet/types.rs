use serde::{Deserialize, Serialize};

pub use data_rate::*;

pub mod data_rate {
    use serde::{de, Deserialize, Deserializer, Serialize, Serializer};
    use std::cmp::PartialEq;
    use std::fmt::Display;
    use std::str::FromStr;
    use std::string::ToString;

    #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    pub enum DataRate {
        /// LoRa datarate: spreading factor and bandwidth. Wire form "SF7BW125".
        LoRa(lora_modulation::SpreadingFactor, lora_modulation::Bandwidth),
        /// FSK bit rate in bits per second. Wire form 50000.
        Fsk(u32),
    }

    impl Default for DataRate {
        fn default() -> Self {
            DataRate::LoRa(
                lora_modulation::SpreadingFactor::_7,
                lora_modulation::Bandwidth::_250KHz,
            )
        }
    }

    impl DataRate {
        pub fn new(
            sf: lora_modulation::SpreadingFactor,
            bw: lora_modulation::Bandwidth,
        ) -> DataRate {
            DataRate::LoRa(sf, bw)
        }
    }

    impl FromStr for DataRate {
        type Err = ParseError;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            // The FSK datarate is a bare bit rate on the wire.
            if let Ok(bitrate) = s.parse::<u32>() {
                return Ok(DataRate::Fsk(bitrate));
            }
            let (sf, bw) = if s.len() > 8 {
                (&s[..4], &s[4..])
            } else if s.len() > 3 {
                (&s[..3], &s[3..])
            } else {
                return Err(ParseError::InvalidSpreadingFactor);
            };

            Ok(DataRate::LoRa(
                SmtcSpreadingFactor::from_str(sf)?.into(),
                SmtcBandwidth::from_str(bw)?.into(),
            ))
        }
    }

    impl Display for DataRate {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                DataRate::LoRa(sf, bw) => {
                    let smtc_sf: SmtcSpreadingFactor = (*sf).into();
                    let smtc_bw: SmtcBandwidth = (*bw).into();
                    write!(f, "{smtc_sf}{smtc_bw}")
                }
                DataRate::Fsk(bitrate) => write!(f, "{bitrate}"),
            }
        }
    }

    impl Serialize for DataRate {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            match self {
                DataRate::LoRa(..) => serializer.serialize_str(&self.to_string()),
                DataRate::Fsk(bitrate) => serializer.serialize_u32(*bitrate),
            }
        }
    }

    impl<'de> Deserialize<'de> for DataRate {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            struct DataRateVisitor;

            impl<'de> de::Visitor<'de> for DataRateVisitor {
                type Value = DataRate;

                fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                    formatter.write_str("a LoRa datarate string or an FSK bitrate")
                }

                fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
                where
                    E: de::Error,
                {
                    DataRate::from_str(v).map_err(de::Error::custom)
                }

                fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
                where
                    E: de::Error,
                {
                    u32::try_from(v)
                        .map(DataRate::Fsk)
                        .map_err(de::Error::custom)
                }
            }

            deserializer.deserialize_any(DataRateVisitor)
        }
    }

    #[derive(Debug, Serialize, Deserialize, Copy, Clone, PartialEq, Eq)]
    /// A local representation of the spreading factor specifically for JSON serde.
    enum SmtcSpreadingFactor {
        SF5,
        SF6,
        SF7,
        SF8,
        SF9,
        SF10,
        SF11,
        SF12,
    }

    impl From<SmtcSpreadingFactor> for lora_modulation::SpreadingFactor {
        fn from(sf: SmtcSpreadingFactor) -> lora_modulation::SpreadingFactor {
            match sf {
                SmtcSpreadingFactor::SF5 => lora_modulation::SpreadingFactor::_5,
                SmtcSpreadingFactor::SF6 => lora_modulation::SpreadingFactor::_6,
                SmtcSpreadingFactor::SF7 => lora_modulation::SpreadingFactor::_7,
                SmtcSpreadingFactor::SF8 => lora_modulation::SpreadingFactor::_8,
                SmtcSpreadingFactor::SF9 => lora_modulation::SpreadingFactor::_9,
                SmtcSpreadingFactor::SF10 => lora_modulation::SpreadingFactor::_10,
                SmtcSpreadingFactor::SF11 => lora_modulation::SpreadingFactor::_11,
                SmtcSpreadingFactor::SF12 => lora_modulation::SpreadingFactor::_12,
            }
        }
    }

    impl From<lora_modulation::SpreadingFactor> for SmtcSpreadingFactor {
        fn from(sf: lora_modulation::SpreadingFactor) -> SmtcSpreadingFactor {
            match sf {
                lora_modulation::SpreadingFactor::_5 => SmtcSpreadingFactor::SF5,
                lora_modulation::SpreadingFactor::_6 => SmtcSpreadingFactor::SF6,
                lora_modulation::SpreadingFactor::_7 => SmtcSpreadingFactor::SF7,
                lora_modulation::SpreadingFactor::_8 => SmtcSpreadingFactor::SF8,
                lora_modulation::SpreadingFactor::_9 => SmtcSpreadingFactor::SF9,
                lora_modulation::SpreadingFactor::_10 => SmtcSpreadingFactor::SF10,
                lora_modulation::SpreadingFactor::_11 => SmtcSpreadingFactor::SF11,
                lora_modulation::SpreadingFactor::_12 => SmtcSpreadingFactor::SF12,
            }
        }
    }

    impl FromStr for SmtcSpreadingFactor {
        type Err = ParseError;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            match s {
                "SF5" => Ok(SmtcSpreadingFactor::SF5),
                "SF6" => Ok(SmtcSpreadingFactor::SF6),
                "SF7" => Ok(SmtcSpreadingFactor::SF7),
                "SF8" => Ok(SmtcSpreadingFactor::SF8),
                "SF9" => Ok(SmtcSpreadingFactor::SF9),
                "SF10" => Ok(SmtcSpreadingFactor::SF10),
                "SF11" => Ok(SmtcSpreadingFactor::SF11),
                "SF12" => Ok(SmtcSpreadingFactor::SF12),
                _ => Err(ParseError::InvalidSpreadingFactor),
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Copy, Clone, PartialEq, Eq)]
    /// A local representation of the bandwidth specifically for JSON serde.
    enum SmtcBandwidth {
        BW7,
        BW10,
        BW15,
        BW20,
        BW31,
        BW41,
        BW62,
        BW125,
        BW250,
        BW500,
    }

    impl From<SmtcBandwidth> for lora_modulation::Bandwidth {
        fn from(bw: SmtcBandwidth) -> lora_modulation::Bandwidth {
            match bw {
                SmtcBandwidth::BW7 => lora_modulation::Bandwidth::_7KHz,
                SmtcBandwidth::BW10 => lora_modulation::Bandwidth::_10KHz,
                SmtcBandwidth::BW15 => lora_modulation::Bandwidth::_15KHz,
                SmtcBandwidth::BW20 => lora_modulation::Bandwidth::_20KHz,
                SmtcBandwidth::BW31 => lora_modulation::Bandwidth::_31KHz,
                SmtcBandwidth::BW41 => lora_modulation::Bandwidth::_41KHz,
                SmtcBandwidth::BW62 => lora_modulation::Bandwidth::_62KHz,
                SmtcBandwidth::BW125 => lora_modulation::Bandwidth::_125KHz,
                SmtcBandwidth::BW250 => lora_modulation::Bandwidth::_250KHz,
                SmtcBandwidth::BW500 => lora_modulation::Bandwidth::_500KHz,
            }
        }
    }

    impl From<lora_modulation::Bandwidth> for SmtcBandwidth {
        fn from(bw: lora_modulation::Bandwidth) -> SmtcBandwidth {
            match bw {
                lora_modulation::Bandwidth::_7KHz => SmtcBandwidth::BW7,
                lora_modulation::Bandwidth::_10KHz => SmtcBandwidth::BW10,
                lora_modulation::Bandwidth::_15KHz => SmtcBandwidth::BW15,
                lora_modulation::Bandwidth::_20KHz => SmtcBandwidth::BW20,
                lora_modulation::Bandwidth::_31KHz => SmtcBandwidth::BW31,
                lora_modulation::Bandwidth::_41KHz => SmtcBandwidth::BW41,
                lora_modulation::Bandwidth::_62KHz => SmtcBandwidth::BW62,
                lora_modulation::Bandwidth::_125KHz => SmtcBandwidth::BW125,
                lora_modulation::Bandwidth::_250KHz => SmtcBandwidth::BW250,
                lora_modulation::Bandwidth::_500KHz => SmtcBandwidth::BW500,
            }
        }
    }

    impl FromStr for SmtcBandwidth {
        type Err = ParseError;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            match s {
                "BW7" => Ok(SmtcBandwidth::BW7),
                "BW10" => Ok(SmtcBandwidth::BW10),
                "BW15" => Ok(SmtcBandwidth::BW15),
                "BW20" => Ok(SmtcBandwidth::BW20),
                "BW31" => Ok(SmtcBandwidth::BW31),
                "BW41" => Ok(SmtcBandwidth::BW41),
                "BW62" => Ok(SmtcBandwidth::BW62),
                "BW125" => Ok(SmtcBandwidth::BW125),
                "BW250" => Ok(SmtcBandwidth::BW250),
                "BW500" => Ok(SmtcBandwidth::BW500),
                _ => Err(ParseError::InvalidBandwidth),
            }
        }
    }

    impl Display for SmtcBandwidth {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{self:?}")
        }
    }

    impl Display for SmtcSpreadingFactor {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{self:?}")
        }
    }

    use thiserror::Error;

    #[derive(Error, Debug)]
    pub enum ParseError {
        #[error("String with invalid Spreading Factor")]
        InvalidSpreadingFactor,
        #[error("String with invalid Bandwidth")]
        InvalidBandwidth,
    }

    #[cfg(test)]
    mod tests {
        // Note this useful idiom: importing names from outer (for mod tests) scope.
        use super::*;
        use lora_modulation::{Bandwidth, SpreadingFactor};
        #[test]
        fn test_to_string_sf7() {
            let datarate = DataRate::LoRa(SpreadingFactor::_7, Bandwidth::_500KHz);
            assert_eq!(datarate.to_string(), "SF7BW500")
        }

        #[test]
        fn test_to_string_sf10() {
            let datarate = DataRate::LoRa(SpreadingFactor::_10, Bandwidth::_125KHz);
            assert_eq!(datarate.to_string(), "SF10BW125")
        }

        #[test]
        fn test_from_str_sf10() {
            let datarate = DataRate::from_str("SF10BW125").unwrap();
            assert_eq!(
                datarate,
                DataRate::LoRa(SpreadingFactor::_10, Bandwidth::_125KHz)
            )
        }

        #[test]
        fn test_from_invalid_str() {
            let datarate = DataRate::from_str("SF7");
            assert!(datarate.is_err())
        }

        #[test]
        fn test_fsk_wire_form() {
            let datarate = DataRate::Fsk(50_000);
            assert_eq!(datarate.to_string(), "50000");
            let json = serde_json::to_string(&datarate).unwrap();
            assert_eq!(json, "50000");
            assert_eq!(serde_json::from_str::<DataRate>(&json).unwrap(), datarate);
            assert_eq!(DataRate::from_str("50000").unwrap(), datarate);
        }

        #[test]
        fn test_codr_wire_form() {
            use crate::packet::push_data::{RxPkV1, CRC};
            use crate::packet::types::Modulation;
            use lora_modulation::CodingRate;

            let rxpk = RxPkV1 {
                chan: 0,
                codr: None,
                data: vec![0; 4],
                datr: DataRate::Fsk(50_000),
                freq: 868.8,
                lsnr: 5.5,
                modu: Modulation::FSK,
                rfch: 0,
                rssi: -96,
                rssis: None,
                size: 4,
                stat: CRC::OK,
                tmst: 0,
                time: None,
            };
            let json = serde_json::to_string(&rxpk).unwrap();
            assert!(
                !json.contains("codr"),
                "FSK frames carry no coding rate: {json}"
            );

            // An absent codr field parses as no coding rate.
            let parsed: RxPkV1 = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed.codr, None, "absent codr must deserialize to None");

            let mut lora = rxpk.clone();
            lora.codr = Some(CodingRate::_4_5);
            lora.modu = Modulation::LORA;
            lora.datr = DataRate::new(SpreadingFactor::_7, Bandwidth::_125KHz);
            let json = serde_json::to_string(&lora).unwrap();
            assert!(json.contains("\"codr\":\"4/5\""), "{json}");

            // The legacy "OFF" marker still parses as no coding rate.
            let off = json.replace("\"codr\":\"4/5\"", "\"codr\":\"OFF\"");
            let parsed: RxPkV1 = serde_json::from_str(&off).unwrap();
            assert_eq!(parsed.codr, None);
        }

        #[test]
        fn test_fsk_txpk_missing_codr() {
            use crate::packet::{Down, Packet};

            let json = r#"{"txpk": {"imme": false, "tmst": 100, "rfch": 0, "powe": 14, "ipol": true, "datr": 50000, "freq": 868.1, "modu": "FSK", "prea": 5, "fdev": 25000, "size": 12, "data": "YAAAAAAALAA6MuF4"}}"#;
            let mut buf: Vec<u8> = vec![0x02, 0x00, 0x00, 0x03];
            buf.extend_from_slice(json.as_bytes());
            buf.push(0x00);

            match Packet::parse_downlink(&buf).unwrap() {
                Down::PullResp(pkt) => {
                    assert_eq!(
                        pkt.data.txpk.codr, None,
                        "absent codr must deserialize to None"
                    );
                    assert_eq!(pkt.data.txpk.datr, DataRate::Fsk(50_000));
                }
                other => panic!("unexpected down variant: {other:?}"),
            }
        }

        #[test]
        fn test_lora_wire_form() {
            let datarate = DataRate::new(SpreadingFactor::_7, Bandwidth::_125KHz);
            let json = serde_json::to_string(&datarate).unwrap();
            assert_eq!(json, "\"SF7BW125\"");
            assert_eq!(serde_json::from_str::<DataRate>(&json).unwrap(), datarate);
        }

        #[test]
        fn test_from_str_sf7() {
            let datarate = DataRate::from_str("SF7BW500").unwrap();
            assert_eq!(
                datarate,
                DataRate::LoRa(SpreadingFactor::_7, Bandwidth::_500KHz)
            )
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Copy, Clone)]
#[allow(clippy::upper_case_acronyms)]
/// A local representation of the coding rate specifically for JSON serde
enum SmtcCodingRate {
    #[serde(rename = "4/5")]
    _4_5,
    #[serde(rename = "4/6")]
    _4_6,
    #[serde(rename = "4/7")]
    _4_7,
    #[serde(rename = "4/8")]
    _4_8,
    OFF,
}

pub fn serialize_codr<S>(
    codr: &Option<lora_modulation::CodingRate>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let inner_cdr = match codr {
        None => SmtcCodingRate::OFF,
        Some(lora_modulation::CodingRate::_4_5) => SmtcCodingRate::_4_5,
        Some(lora_modulation::CodingRate::_4_6) => SmtcCodingRate::_4_6,
        Some(lora_modulation::CodingRate::_4_7) => SmtcCodingRate::_4_7,
        Some(lora_modulation::CodingRate::_4_8) => SmtcCodingRate::_4_8,
    };
    inner_cdr.serialize(serializer)
}

pub fn deserialize_codr<'de, D>(
    deserializer: D,
) -> Result<Option<lora_modulation::CodingRate>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let inner_cdr = SmtcCodingRate::deserialize(deserializer)?;
    Ok(match inner_cdr {
        SmtcCodingRate::OFF => None,
        SmtcCodingRate::_4_5 => Some(lora_modulation::CodingRate::_4_5),
        SmtcCodingRate::_4_6 => Some(lora_modulation::CodingRate::_4_6),
        SmtcCodingRate::_4_7 => Some(lora_modulation::CodingRate::_4_7),
        SmtcCodingRate::_4_8 => Some(lora_modulation::CodingRate::_4_8),
    })
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Modulation {
    LORA,
    FSK,
}

pub(crate) mod base64 {
    extern crate base64;
    use crate::packet::types::base64::base64::Engine;
    use serde::{de, Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        serializer.serialize_str(&b64)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = <&str>::deserialize(deserializer)?;
        base64::engine::general_purpose::STANDARD
            .decode(s)
            .map_err(de::Error::custom)
    }
}
