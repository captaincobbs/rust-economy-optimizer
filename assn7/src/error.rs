use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum EconomyError {
    InvalidQuantity(f64),
    InsufficientResources {
        resource: String,
        required: f64,
        available: f64,
    },
    UnknownResource(String),
    UnknownProducer(String),
    ConfigurationRead(String),
    ConfigurationParse(String),
    InvalidArgument(String),
    InvalidDefinition(String),
}

impl fmt::Display for EconomyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidQuantity(value) => {
                write!(formatter, "Invalid quantity: {value}")
            }
            Self::InsufficientResources {
                resource,
                required,
                available,
            } => {
                write!(
                    formatter,
                    "Insufficient {resource}: requires {required}, has {available}"
                )
            }
            Self::ConfigurationRead(message) => {
                write!(formatter, "Could not read configuration: {message}")
            }
            Self::ConfigurationParse(message) => {
                write!(formatter, "Could not parse configuration: {message}")
            }
            Self::InvalidArgument(message) => {
                write!(formatter, "Invalid argument: {message}")
            }
            Self::InvalidDefinition(message) => {
                write!(formatter, "Invalid definition: {message}")
            }
            Self::UnknownProducer(producer) => {
                write!(formatter, "Unknown producer: {producer}")
            }
            Self::UnknownResource(resource) => {
                write!(formatter, "Unknown resource: {resource}")
            }
        }
    }
}

impl Error for EconomyError {}
