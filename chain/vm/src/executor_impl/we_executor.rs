use multiversx_chain_vm_executor::{Executor, ExecutorRuntime, InstanceState, VMHooks};
use multiversx_chain_vm_executor_wasmer_experimental::ExperimentalExecutor;
use std::sync::Arc;

use crate::host::{
    runtime::RuntimeWeakRef,
    vm_hooks::{TxVMHooksContext, VMHooksDispatcher},
};

pub fn new_experimental_executor(runtime_ref: RuntimeWeakRef) -> Box<dyn Executor + Send + Sync> {
    Box::new(ExperimentalExecutor::new(Arc::new(runtime_ref)))
}

impl ExecutorRuntime for RuntimeWeakRef {
    fn with_vm_hooks(
        &self,
        instance_state: &mut dyn InstanceState,
        f: &mut dyn FnMut(&mut dyn VMHooks),
    ) {
        // Resolved here, per hook call, rather than captured when the instance was created.
        // The runtime keeps the current execution armed for the whole call, so this is the
        // transaction the contract is actually running in — which is what would make an
        // instance safe to reuse across transactions.
        let runtime = self.upgrade();
        let tx_context_ref = runtime.get_executor_context();

        let vh_context = TxVMHooksContext::new(tx_context_ref, instance_state);
        let mut dispatcher = VMHooksDispatcher::new(vh_context);
        f(&mut dispatcher);
    }
}
