use std::sync::Arc;

use multiversx_chain_vm_executor::Executor;
use multiversx_chain_vm_executor_wasmer::new_traits::WasmerProdExecutor;

use multiversx_chain_vm::host::runtime::RuntimeWeakRef;

// Wasmer 2.2 (this crate) and Wasmer 7 (`wasmer-experimental`) must never be linked into the same
// binary: it crashes on some operating systems.
const _: () = assert!(
    !multiversx_chain_vm::executor_impl::WASMER_EXPERIMENTAL,
    "multiversx-chain-vm-wasmer-prod cannot be compiled together with the `wasmer-experimental` feature of multiversx-chain-vm / multiversx-sc-scenario"
);

/// Creates a new Wasmer 2.2 executor for a given runtime reference.
///
/// The runtime is handed over as-is: `RuntimeWeakRef` implements `ExecutorRuntime`, the same
/// one the Wasmer 6 executor is built from. The adapters this used to need — one wrapping the
/// runtime, one wrapping the instance state to add `set_early_exit` — are gone: the executor
/// stashes the early exit itself and asks the runtime only for the breakpoint mapping.
pub fn new_prod_executor(runtime_ref: RuntimeWeakRef) -> Box<dyn Executor + Send + Sync> {
    Box::new(WasmerProdExecutor::new(Arc::new(runtime_ref)))
}
