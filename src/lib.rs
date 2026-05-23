#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

mod indic;
mod normalization;
mod register;
mod stem;
mod stop;

pub use indic::IndicNormalizationFilter;
pub use normalization::BengaliNormalizationFilter;
pub use register::register_all;
pub use stem::BengaliStemFilter;
pub use stop::BengaliStopFilter;
