// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `sys-locale` as a program uses it, under a few settings of the environment.

use std::process::Command;

fn main() -> std::io::Result<()> {
    if std::env::args().len() > 1 {
        println!("{:?} {:?}", sys_locale::get_locale(), sys_locale::get_locales().collect::<Vec<_>>());
        return Ok(());
    }
    let settings: [&[(&str, &str)]; 4] = [
        &[],
        &[("LANG", "pt_BR.UTF-8")],
        &[("LANG", "C"), ("LC_ALL", "de_DE@euro")],
        &[("LANGUAGE", "fr_FR:en_GB"), ("LANG", "es_ES.UTF-8")],
    ];
    for setting in settings {
        let mut command = Command::new(std::env::current_exe()?);
        command.arg("show").env_clear();
        for (name, value) in setting {
            command.env(name, value);
        }
        print!("{}", String::from_utf8_lossy(&command.output()?.stdout));
    }
    Ok(())
}
