use multiversx_chain_vm_executor::Executor;
use multiversx_chain_vm_executor_wasmer_experimental::ExperimentalExecutor;
use std::sync::Arc;

use crate::host::runtime::RuntimeWeakRef;

pub fn new_experimental_executor(runtime_ref: RuntimeWeakRef) -> Box<dyn Executor + Send + Sync> {
    Box::new(ExperimentalExecutor::new(Arc::new(runtime_ref)))
}
