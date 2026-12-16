//! Names of the items generated for an interface.
//!
//! These functions return the Rust identifiers that [`generate`](crate::generate) uses for the generated
//! items. They can be used by code that needs to refer to these items, for example a build script that
//! writes additional code next to the generated one.

use super::GenOpts;
use super::types::{make_camel, make_snake};

/// Returns the interface name without the prefix given in `opts.skipprefix`, if any.
pub (super) fn short_name<'a>(interface: &'a str, opts: &GenOpts) -> &'a str {
    if let Some(p) = &opts.skipprefix {
        if interface.len() > p.len() && interface.starts_with(p.as_str()) {
            return &interface[p.len()..];
        }
    }
    interface
}

pub (super) fn trait_name(shortname: &str) -> String {
    make_camel(shortname)
}

pub (super) fn signal_struct(shortname: &str, signal: &str) -> String {
    format!("{}{}", make_camel(shortname), make_camel(signal))
}

pub (super) fn register_fn(shortname: &str) -> String {
    format!("register_{}", make_snake(shortname, false))
}

/// Name of the trait generated for the D-Bus interface `interface`.
///
/// ```
/// let opts = dbus_codegen::GenOpts { skipprefix: Some("com.example.".into()), ..Default::default() };
/// assert_eq!(dbus_codegen::interface_trait_name("com.example.Foo", &opts), "Foo");
/// ```
pub fn interface_trait_name(interface: &str, opts: &GenOpts) -> String {
    trait_name(short_name(interface, opts))
}

/// Name of the struct generated for the signal `signal` of the D-Bus interface `interface`.
///
/// ```
/// let opts = dbus_codegen::GenOpts::default();
/// assert_eq!(dbus_codegen::signal_struct_name("com.example.Foo", "Changed", &opts), "ComExampleFooChanged");
/// ```
pub fn signal_struct_name(interface: &str, signal: &str, opts: &GenOpts) -> String {
    signal_struct(short_name(interface, opts), signal)
}

/// Name of the function generated to register the D-Bus interface `interface` in `dbus-crossroads`.
///
/// This function is only generated when `opts.crossroads` is set.
///
/// ```
/// let opts = dbus_codegen::GenOpts::default();
/// assert_eq!(dbus_codegen::crossroads_register_fn_name("com.example.Foo", &opts), "register_com_example_foo");
/// ```
pub fn crossroads_register_fn_name(interface: &str, opts: &GenOpts) -> String {
    register_fn(short_name(interface, opts))
}
