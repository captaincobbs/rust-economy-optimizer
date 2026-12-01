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
            Self::UnknownResource(resource) => {
                write!(formatter, "Unknown resource: {resource}")
            }
        }
    }
}

impl Error for EconomyError {}
