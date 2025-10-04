use std::sync::Arc;

use bevy::prelude::*;
use rune::{termcolor::{ColorChoice, StandardStream}, Context, Diagnostics, Source, Sources, Vm};

fn main() {
    let context = Context::with_default_modules().unwrap();
    let runtime = Arc::new(context.runtime().unwrap());

    let mut sources = Sources::new();
    sources.insert(Source::from_path("test.rn").unwrap()).unwrap();

    let mut diagnostics = Diagnostics::new();

    let result = rune::prepare(&mut sources)
        .with_context(&context)
        .with_diagnostics(&mut diagnostics)
        .build();

    if !diagnostics.is_empty() {
        let mut writer = StandardStream::stderr(ColorChoice::Always);
        diagnostics.emit(&mut writer, &sources).unwrap();
    }

    let unit = result.unwrap();
    let mut vm = Vm::new(runtime, Arc::new(unit));

    let output = vm.call(["add"], (10i64, 20i64)).unwrap();
    let output: i64 = rune::from_value(output).unwrap();

    App::new().add_plugins(DefaultPlugins).run();
}
