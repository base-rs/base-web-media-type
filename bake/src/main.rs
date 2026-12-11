// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

fn main() -> std::process::ExitCode {
    bake::main()
}

mod registry;

#[path = "bake_generated_tasks/mod.rs"]
mod bake_generated_tasks;
