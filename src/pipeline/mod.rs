// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
pub mod processor;
pub mod runner;
pub mod stages;

pub use processor::{Processor, ProcessorResult};
pub use runner::PipelineRunner;
