// Generator results with their estimated strength. No vault is needed.

use super::AppError;
use crate::generator::{self, Config};
use zeroize::Zeroizing;

pub struct Generated {
    pub value: Zeroizing<String>,
    pub bits: f64,
    pub label: &'static str,
}

impl Generated {
    fn new(value: Zeroizing<String>, bits: f64) -> Self {
        Self {
            value,
            bits,
            label: generator::strength_label(bits),
        }
    }
}

pub fn generate_password(config: &Config) -> Result<Generated, AppError> {
    let pool = generator::pool_size(config).map_err(AppError::invalid)?;
    let value = generator::generate(config).map_err(AppError::invalid)?;
    Ok(Generated::new(
        value,
        generator::entropy_bits(pool, config.length),
    ))
}

pub fn generate_pin(length: usize) -> Result<Generated, AppError> {
    let value = generator::generate_pin(length).map_err(AppError::invalid)?;
    Ok(Generated::new(value, generator::entropy_bits(10, length)))
}
