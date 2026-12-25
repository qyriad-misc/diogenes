//! The types of the generated ABI's callbacks, recovered from the vendored
//! C++ (0004 D2.6).
//!
//! Every registration function of the generated ABI takes its callback as a
//! bare `intptr_t slot`, and its body casts that back to a function pointer.
//! Handing it a function of any other type is undefined behaviour that no
//! compiler sees. So the type is read here from the cast itself (or from the
//! `using` alias the cast names), and `callback_signatures.rs` declares the
//! registration function with that type for its parameter. Rust then checks
//! every use. A pointer-sized integer and a function pointer are passed the
//! same way on every ABI Linux runs on, which is the assumption the generated
//! code makes too.
//!
//! This settles 0004 Deferred 1: the file is emitted, not written by hand.

use std::fmt::Write as _;

use super::wrappers::{SysCrate, WrapperFeature, Wrappers};
use super::{list_problems, read_text};
use crate::failure::CommandFailure;

/// A callback registration and what its slot really is.
#[derive(Debug, PartialEq, Eq)]
struct CallbackRegistration {
    /// `KJob_OnDoKill`
    function: String,
    /// The class whose object it registers on: `KJob`.
    class: String,
    /// `KJob_DoKill_Callback`, upstream's alias, or one made from the
    /// function's name where upstream has none (signals).
    alias: String,
    /// `bool (*)(KJob*)`, verbatim from the vendored unit.
    slot: String,
}

const HEADER: &str = "\
// Written by `cargo xtask kde-bindings --write` from the vendored units. Do not edit.
//
// The generated ABI takes every callback as `intptr_t` and casts it back. Each
// registration below is declared with the function type its C++ body really
// casts to, quoted above it (0004 D2.6). A registration that `wrappers.toml`
// does not list does not exist in Rust.

#![allow(unused_imports)] // which C types are used depends on the list

use std::ffi::{c_char, c_int};

use crate::bindings::*;
";

/// The whole text of `callback_signatures.rs`.
pub fn render(sys: &SysCrate, wrappers: &Wrappers) -> Result<String, CommandFailure> {
    let mut problems = Vec::new();
    let mut text = HEADER.to_owned();

    for wrapper in &wrappers.units {
        if wrapper.callbacks.is_empty() {
            continue;
        }
        let read = |extension| read_text(&sys.vendored().join(wrapper.file(extension)));
        let (cpp, hxx) = (read("cpp")?, read("hxx")?);

        for function in &wrapper.callbacks {
            let rendered = find_registration(function, &cpp, &hxx)
                .and_then(|registration| render_registration(&registration, wrapper.feature));
            match rendered {
                Ok(rendered) => text.push_str(&rendered),
                Err(problem) => problems.push(format!("{}: `{function}`: {problem}", wrapper.unit)),
            }
        }
    }

    if problems.is_empty() {
        return Ok(text);
    }
    Err(CommandFailure::CheckFailed {
        check: "reading callback signatures from the vendored units",
        findings: list_problems(&problems),
    })
}

fn find_registration(function: &str, cpp: &str, hxx: &str) -> Result<CallbackRegistration, String> {
    let opening = format!("void {function}(");
    let start = cpp
        .match_indices(&opening)
        .map(|(at, _)| at)
        .find(|&at| at == 0 || cpp.as_bytes()[at - 1] == b'\n')
        .ok_or("the unit has no such registration function")?;
    let definition = &cpp[start..];
    let definition = &definition[..definition.find("\n}").ok_or("its definition has no end")?];

    let parameters = &definition[opening.len()..definition.find(')').ok_or("its parameter list has no end")?];
    let class = parameters
        .strip_suffix(", intptr_t slot")
        .and_then(|this| this.strip_suffix("* self"))
        .ok_or_else(|| format!("its parameters are `{parameters}`, not an object and an `intptr_t slot`"))?;

    // `reinterpret_cast<TYPE>(slot)`, where TYPE holds no `>`.
    let cast_end = definition.find(">(slot)").ok_or("its body does not cast `slot`")?;
    let cast_start = definition[..cast_end].rfind("reinterpret_cast<").ok_or("its body does not cast `slot`")?;
    let cast = &definition[cast_start + "reinterpret_cast<".len()..cast_end];

    let (alias, slot) = match cast.rsplit_once("::") {
        // An override: `VirtualKJob::KJob_DoKill_Callback`, defined in the .hxx.
        Some((_, alias)) => {
            let using = format!("using {alias} = ");
            let after = hxx.find(&using).map(|at| &hxx[at + using.len()..]).ok_or_else(|| format!("the .hxx does not define `{alias}`"))?;
            (alias.to_owned(), &after[..after.find(';').ok_or("the alias has no end")?])
        }
        // A signal: the function type itself.
        None => (format!("{function}_Callback"), cast),
    };

    Ok(CallbackRegistration {
        function: function.to_owned(),
        class: class.to_owned(),
        alias,
        slot: slot.to_owned(),
    })
}

fn render_registration(registration: &CallbackRegistration, feature: WrapperFeature) -> Result<String, String> {
    let CallbackRegistration { function, class, alias, slot } = registration;

    let (returned, parameters) = slot
        .split_once(" (*)(")
        .and_then(|(returned, rest)| Some((returned, rest.strip_suffix(')')?)))
        .ok_or_else(|| format!("`{slot}` is not a function pointer type this command understands"))?;
    let parameters: Vec<String> = parameters.split(", ").filter(|text| !text.is_empty()).map(rust_type).collect::<Result<_, _>>()?;
    let result = match returned {
        "void" => String::new(),
        other => format!(" -> {}", rust_type(other)?),
    };
    let gate = match feature {
        WrapperFeature::Core => "",
        WrapperFeature::Gui => "#[cfg(feature = \"gui\")]\n",
    };

    let mut text = String::new();
    write!(
        text,
        "\n/// `{slot}`\n{gate}pub type {alias} = unsafe extern \"C\" fn({}){result};\n{gate}unsafe extern \"C\" {{\n    \
         /// Casts its slot to `{slot}`.\n    pub fn {function}(self_: *mut {class}, slot: {alias});\n}}\n",
        parameters.join(", ")
    )
    .expect("writing to a String cannot fail");
    Ok(text)
}

/// The few C++ parameter types the generated callbacks use. Anything else is
/// refused: guessing here would defeat the purpose.
fn rust_type(c: &str) -> Result<String, String> {
    if let Some(pointee) = c.strip_suffix('*') {
        let (qualifier, pointee) = match pointee.strip_prefix("const ") {
            Some(pointee) => ("*const", pointee),
            None => ("*mut", pointee),
        };
        return Ok(format!("{qualifier} {}", rust_type(pointee)?));
    }
    let named = match c {
        "bool" => "bool",
        "int" => "c_int",
        "char" => "c_char",
        class if class.starts_with(['Q', 'K']) && class.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_') => class,
        "libqt_string" => "libqt_string",
        "libqt_list" => "libqt_list",
        other => return Err(format!("no Rust type is known here for `{other}`; add it to `rust_type` in {}", file!())),
    };
    Ok(named.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CPP: &str = "\
#include <KJob>
void KJob_OnDoKill(KJob* self, intptr_t slot) {
    if (auto* vkjob = dynamic_cast<VirtualKJob*>(self))
        vkjob->kjob_dokill_callback = reinterpret_cast<VirtualKJob::KJob_DoKill_Callback>(slot);
}

void KJob_Connect_Finished(KJob* self, intptr_t slot) {
    void (*slotFunc)(KJob*, KJob*) = reinterpret_cast<void (*)(KJob*, KJob*)>(slot);
}
";
    const HXX: &str = "    using KJob_DoKill_Callback = bool (*)(KJob*);\n";

    #[test]
    fn an_override_takes_its_type_from_the_alias_its_cast_names() {
        let found = find_registration("KJob_OnDoKill", CPP, HXX).unwrap();
        assert_eq!((found.alias.as_str(), found.slot.as_str(), found.class.as_str()), ("KJob_DoKill_Callback", "bool (*)(KJob*)", "KJob"));

        let rendered = render_registration(&found, WrapperFeature::Core).unwrap();
        assert!(rendered.contains("pub type KJob_DoKill_Callback = unsafe extern \"C\" fn(*mut KJob) -> bool;"), "{rendered}");
    }

    #[test]
    fn a_signal_takes_its_type_from_the_cast() {
        let found = find_registration("KJob_Connect_Finished", CPP, HXX).unwrap();
        assert_eq!(found.slot, "void (*)(KJob*, KJob*)");
    }

    #[test]
    fn a_registration_the_unit_lacks_is_a_problem_and_not_a_guess() {
        let problem = find_registration("KJob_OnDoResume", CPP, HXX).unwrap_err();
        assert!(problem.contains("no such registration"), "{problem}");
    }

    #[test]
    fn an_unknown_parameter_type_is_refused() {
        assert_eq!(rust_type("const QModelIndex*").unwrap(), "*const QModelIndex");
        assert_eq!(rust_type("QAction**").unwrap(), "*mut *mut QAction");
        assert!(rust_type("long double").is_err());
    }
}
