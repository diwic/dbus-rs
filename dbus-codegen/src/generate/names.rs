//! Names of the generated items: the rules which turn D-Bus names into Rust identifiers.
//!
//! The public functions return the Rust identifiers that [`generate`](crate::generate) uses for the items
//! generated for an interface. They can be used by code that needs to refer to these items, for example a
//! build script that writes additional code next to the generated one.

use super::GenOpts;
use super::types::Intf;

const RUST_KEYWORDS: [&str; 57] = [
    "as",
    "break",
    "const",
    "continue",
    "crate",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "fn",
    "for",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "return",
    "Self",
    "self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "type",
    "union",
    "unsafe",
    "use",
    "where",
    "while",

    "abstract",
    "alignof",
    "async",
    "await",
    "become",
    "box",
    "do",
    "final",
    "macro",
    "offsetof",
    "override",
    "priv",
    "proc",
    "pure",
    "sizeof",
    "try",
    "typeof",
    "unsized",
    "virtual",
    "yield",
];


pub (super) fn make_camel(s: &str) -> String {
    let mut ucase = true;
    let mut r: String = s.chars().filter_map(|c| match c {
        'a'..='z' | 'A'..='Z' | '0'..='9' => {
            let cc = if ucase { c.to_uppercase().next() } else { Some(c) };
            ucase = false;
            cc
        }
        _ => { ucase = true; None }
    }).collect();
    if RUST_KEYWORDS.iter().any(|i| i == &r) { r.push('_') };
    r
}


pub (super) fn make_snake(s: &str, keyword_check: bool) -> String {
    let mut lcase = false;
    let mut r = String::new();
    for c in s.chars() {
        match c {
             'a'..='z' | '0'..='9' => {
                  r.push(c);
                  lcase = true;
             }
             'A'..='Z' => {
                  if lcase { r.push('_'); }
                  lcase = false;
                  r.push(c.to_lowercase().next().unwrap());
             }
             _ => {
                  if lcase { r.push('_'); }
                  lcase = false;
             }
        }
    }
    if r.len() < 2 { r.push('_'); } // Don't interfere with variable names like 'm' and 'i'
    if keyword_check && RUST_KEYWORDS.iter().any(|i| i == &r) { r.push('_') };
    r
}

pub (super) fn make_fn_name(intf: &Intf, name: &str) -> String {
    let mut r = make_snake(name, true);
    loop {
        if intf.methods.iter().any(|x| x.fn_name == r) ||
            intf.props.iter().any(|x| x.get_fn_name == r || x.set_fn_name == r) {
            r.push('_');
        } else { return r };
    }
}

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

pub (super) fn name_const(shortname: &str) -> String {
    format!("{}_NAME", make_snake(shortname, false).to_uppercase())
}

pub (super) fn props_struct(shortname: &str) -> String {
    format!("{}Properties", make_camel(shortname))
}

pub (super) fn tree_server_fn(shortname: &str) -> String {
    format!("{}_server", make_snake(shortname, false))
}

/// Name of the trait generated for the D-Bus interface `interface`.
///
/// A name which would be a Rust keyword gets a `_` suffix, as for all the generated names.
///
/// ```
/// let opts = dbus_codegen::GenOpts { skipprefix: Some("com.example.".into()), ..Default::default() };
/// assert_eq!(dbus_codegen::interface_trait_name("com.example.Foo", &opts), "Foo");
/// assert_eq!(dbus_codegen::interface_trait_name("com.example.Self", &opts), "Self_");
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
