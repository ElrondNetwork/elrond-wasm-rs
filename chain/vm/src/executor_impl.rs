mod vm_executor_runtime;

/// Whether this build has the Wasmer 7 executor (feature `wasmer-experimental`).
///
/// Wasmer 7 and the Wasmer 2.2 of `multiversx-chain-vm-wasmer-prod` must never be linked into
/// the same binary: it crashes on some operating systems. `wasmer-prod` asserts on this at compile
/// time.
pub const WASMER_EXPERIMENTAL: bool = cfg!(feature = "wasmer-experimental");

#[cfg(feature = "wasmer-experimental")]
mod we_executor;
#[cfg(feature = "wasmer-experimental")]
pub use we_executor::new_experimental_executor;

#[cfg(not(feature = "wasmer-experimental"))]
mod we_executor_disabled;
#[cfg(not(feature = "wasmer-experimental"))]
pub use we_executor_disabled::new_experimental_executor;
