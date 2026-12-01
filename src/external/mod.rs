use std::{ffi::OsStr, fmt, process::Command};

pub mod nickel;

fn show_command(command: &Command) -> impl fmt::Display {
    fmt::from_fn(|f| {
        write!(f, "{}", show_arg(command.get_program()))?;
        for arg in command.get_args() {
            write!(f, " {}", show_arg(arg))?;
        }
        Ok(())
    })
}

fn show_arg(s: &OsStr) -> impl fmt::Display {
    let s = s.to_string_lossy();

    // If the argument doesn't contain any special characters, output it without quoting.
    let use_plain_value = s.chars().all(|c| match c {
        '%' | '+' | ',' | '-' | '.' | '/' | ':' | '@' | '_' => true,
        _ if c.is_alphanumeric() => true,
        _ => false,
    });

    fmt::from_fn(move |f| {
        if use_plain_value {
            f.write_str(&s)
        } else {
            write!(f, "{:?}", s)
        }
    })
}
