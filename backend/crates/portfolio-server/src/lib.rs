//! Application bootstrap, the equivalent of a `@SpringBootApplication` class:
//! load configuration, set up logging, wire the layers, run the server.

pub mod bootstrap;
pub mod settings;
pub mod telemetry;

pub use bootstrap::{build_app, run};
pub use settings::Settings;
