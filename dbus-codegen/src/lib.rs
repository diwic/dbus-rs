extern crate xml;

mod generate;

pub use crate::generate::{generate, GenOpts, ServerAccess, ConnectionType};
pub use crate::generate::{interface_trait_name, signal_struct_name, crossroads_register_fn_name};
